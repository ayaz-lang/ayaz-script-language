use crate::ayaz_sight::{AyazSight, AyazSilence};
use crate::{AyazArgument, AyazArgumentValue, AyazKey, AyazNews, AyazRuntime, AyazThing};
use ayaz_analyzer::{AyazBoundMany, AyazSymbolId};
use std::borrow::Cow;
use std::collections::HashSet;

/// Somebody for whom a script looks, and whether he is one of those whom it is about. He may just
/// have gone.
type AyazCandidate = (Option<AyazThing>, bool);

/// Scripts whose `trigger` listens to many: `pass wolf from forest.wolf() when wolf.died`. Such a
/// script looks for each one of them and for nobody else.
impl AyazRuntime {
    /// Where those come from whom a script is about, if it is about somebody.
    fn source_of(&self, script: usize) -> Option<&AyazBoundMany> {
        self.model
            .scripts
            .get(self.tree.scripts.get(script)?)?
            .about
            .as_ref()
            .map(|own| &own.source)
    }

    /// Those whom a script is about now. When it is not known who they are, there is nobody, and it
    /// comes back what is missing.
    fn among(&self, source: &AyazBoundMany) -> (Cow<'_, [AyazThing]>, Option<String>) {
        match AyazSight::new(self).many(source) {
            Ok((_, all)) => (all, None),
            Err(AyazSilence(why)) => (Cow::Borrowed(&[]), Some(why)),
        }
    }

    /// Everybody out of whom those are chosen, also when nobody is chosen now.
    pub(crate) fn pool_of(&self, source: &AyazBoundMany) -> &[AyazThing] {
        let call = match source {
            AyazBoundMany::Things(call) => Some(call),
            AyazBoundMany::Choice(id) => self.model.choices.get(id).map(|own| &own.source),
        };
        let fact = call.and_then(|call| AyazSight::new(self).fact(call));
        fact.map(|fact| self.memory.things(&fact)).unwrap_or_default()
    }

    /// Whether a script is about this one.
    pub(crate) fn is_about(&mut self, script: usize, thing: &AyazThing) -> bool {
        let Some(source) = self.source_of(script) else { return false };
        let (all, missing) = self.among(source);
        let is_one = all.contains(thing);
        self.miss(missing);
        is_one
    }

    /// Whether a script runs for the one to whom it has happened, or for nobody in particular.
    pub(crate) fn is_passed(&self, script: AyazSymbolId) -> bool {
        let about = self.model.scripts.get(&script).and_then(|own| own.about.as_ref());
        about.is_some_and(|own| own.is_passed)
    }

    /// Tells once that something was never written.
    pub(crate) fn miss(&mut self, why: Option<String>) {
        let Some(why) = why else { return };
        if self.missed.insert(why.clone()) {
            self.tell_news(|| AyazNews::Missed(why));
        }
    }

    /// Somebody as a script knows him, by its own name for him.
    pub(crate) fn argument_of(&self, thing: &AyazThing) -> AyazArgument {
        let value = AyazArgumentValue::Thing(thing.clone());
        AyazArgument { name: self.name_of(thing).to_string(), value }
    }

    /// For whom a script has to look. One that is about nobody looks once. Without any news it
    /// looks for everybody, and otherwise only for those of whom something is new.
    pub(crate) fn candidates(
        &mut self,
        script: usize,
        changed: Option<&HashSet<AyazKey>>,
    ) -> Vec<AyazCandidate> {
        let Some(source) = self.source_of(script) else { return vec![(None, true)] };
        let few = changed.filter(|_| self.is_each_for_himself(source));
        let few = few.and_then(|changed| self.few(script, changed));
        let found = match few {
            Some(few) => {
                // One of whom something is missing stays as he was, and so do the others.
                let all = few.into_iter().map(|own| (own, self.is_one_of(source, own)));
                let missing = all.clone().find_map(|(_, is_one)| is_one.err());
                let known = all.filter_map(|(own, is_one)| Some((Some(own.clone()), is_one.ok()?)));
                (known.collect(), missing.map(|AyazSilence(why)| why))
            }
            None => self.everybody(script, source),
        };
        let (found, missing) = found;
        self.miss(missing);
        found
    }

    /// Those whom a script is about now, and those who were before and have gone.
    fn everybody(
        &self,
        script: usize,
        source: &AyazBoundMany,
    ) -> (Vec<AyazCandidate>, Option<String>) {
        let (among, missing) = self.among(source);
        if missing.is_some() {
            // Nobody knows who is chosen, so all stays as it was.
            return (Vec::new(), missing);
        }
        let here: HashSet<_> = among.iter().collect();
        let before = self.was_so.iter().filter(|(own, _)| *own == script);
        let gone = before.filter_map(|(_, own)| own.clone());
        let gone: Vec<_> = gone.filter(|own| !here.contains(own)).collect();
        let here = among.iter().map(|own| (Some(own.clone()), true));
        (here.chain(gone.into_iter().map(|own| (Some(own), false))).collect(), None)
    }

    /// Whether it hangs on nobody else that somebody is one of them. In an order it does.
    fn is_each_for_himself(&self, source: &AyazBoundMany) -> bool {
        let AyazBoundMany::Choice(id) = source else { return true };
        let choice = self.model.choices.get(id);
        choice.is_some_and(|own| own.order.is_none() && own.limit.is_none())
    }

    /// Whether he is one of them, when it hangs on nobody else.
    fn is_one_of(&self, source: &AyazBoundMany, thing: &AyazThing) -> Result<bool, AyazSilence> {
        let filter = match source {
            AyazBoundMany::Choice(id) => {
                self.model.choices.get(id).and_then(|own| own.filter.as_ref())
            }
            AyazBoundMany::Things(_) => None,
        };
        let sight = AyazSight { subject: Some(thing), ..AyazSight::new(self) };
        Ok(self.pool_of(source).contains(thing) && filter.map_or(Ok(true), |own| sight.is(own))?)
    }

    /// Those of whom something is new, when that is all that has changed for this script.
    fn few<'k>(&self, script: usize, changed: &'k HashSet<AyazKey>) -> Option<Vec<&'k AyazThing>> {
        let hangs_on = |key: &AyazKey| self.tree.waking(key).contains(&script);
        let mut found = Vec::new();
        for key in changed {
            // It hangs on something that is the same for all of them.
            if !matches!(key, AyazKey::Offer(_)) && hangs_on(key) {
                return None;
            }
            if let AyazKey::Fact(fact) = key
                && hangs_on(&AyazKey::Offer(fact.offer))
            {
                found.extend(std::iter::once(&fact.owner).chain(&fact.about));
            }
        }
        // What has changed lies in no order, and it must not matter.
        found.sort_by_key(|thing| match thing {
            AyazThing::Symbol(id) => (Some(*id), None),
            AyazThing::Named(_) => (None, self.memory.since(thing)),
        });
        found.dedup();
        Some(found)
    }

    /// Whether a script runs already for this one.
    pub(crate) fn is_busy_with(&self, script: AyazSymbolId, thing: &AyazThing) -> bool {
        self.busy.contains(&(script, thing.clone()))
    }

    /// Whom the run of a script is about.
    pub(crate) fn about_of(&self, run: u64) -> Option<&AyazThing> {
        let run = self.runs.get(&run)?;
        run.body
            .about
            .as_ref()
            .filter(|own| own.is_passed)
            .and(run.given.first()?.as_ref()?.thing())
    }
}
