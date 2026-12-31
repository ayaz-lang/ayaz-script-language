use crate::ayaz_sight::{AyazSight, AyazSilence};
use crate::{AyazArgument, AyazKey, AyazNews, AyazRuntime, AyazThing};
use ayaz_analyzer::AyazBoundCondition;
use ayaz_parser::AyazResult;
use std::collections::BTreeSet;

/// Everybody looks at what is new, and whoever it concerns wakes up or goes on.
impl AyazRuntime {
    /// Something has changed. Everybody looks at the same moment before anybody acts, so the order
    /// of the scripts changes nothing.
    pub(crate) fn look(&mut self) {
        let changed = std::mem::take(&mut self.changed);
        let new = std::mem::take(&mut self.newcomers);
        let looks_at_all = std::mem::take(&mut self.looks_at_all);
        let tree = self.tree.clone();
        let scripts: BTreeSet<_> = if looks_at_all {
            tree.asking.iter().copied().collect()
        } else {
            changed.iter().flat_map(|key| tree.waking(key)).copied().collect()
        };
        let mut risen = Vec::new();
        for script in scripts {
            let news = if looks_at_all { None } else { Some(&changed) };
            for (about, is_among) in self.candidates(script, news) {
                // The host has not come to say anything about him yet, so nothing is missed.
                let is_new = about.as_ref().is_some_and(|own| !looks_at_all && new.contains(own));
                let is_so = is_among && self.is_trigger(script, about.as_ref(), is_new);
                if self.rises((script, about.clone()), is_so) {
                    risen.push((script, about));
                }
            }
        }
        let waiting = self.waiting(changed.iter());
        let ready: Vec<_> = waiting.iter().copied().filter(|run| self.is_until(*run)).collect();
        for run in waiting.iter().filter(|run| !ready.contains(run)) {
            self.show_stand(*run);
        }
        ready.into_iter().for_each(|run| self.go(run));
        risen.into_iter().for_each(|(script, about)| self.wake(script, about));
    }

    /// Something happens. Who hears it is settled before anybody acts on it.
    pub(crate) fn hear(&mut self, happened: AyazKey) {
        let tree = self.tree.clone();
        self.happened = Some(happened.clone());
        let mut woken: Vec<_> =
            tree.waking(&happened).iter().map(|script| (*script, None)).collect();
        if let AyazKey::Fact(fact) = &happened {
            // Those that ask to whom it has happened.
            let named = tree.waking(&AyazKey::Offer(fact.offer)).iter();
            for script in named {
                if self.is_about(*script, &fact.owner) {
                    woken.push((*script, Some(fact.owner.clone())));
                }
            }
            woken.sort_by_key(|(script, _)| *script);
        }
        woken.retain(|(script, about)| self.is_trigger(*script, about.as_ref(), false));
        let going = self.waiting(std::iter::once(&happened));
        let going: Vec<_> = going.into_iter().filter(|run| self.is_until(*run)).collect();
        self.happened = None;
        going.into_iter().for_each(|run| self.go(run));
        woken.into_iter().for_each(|(script, about)| self.wake(script, about));
    }

    /// Whether the `trigger` of a script is so now, for the one whom it is about.
    fn is_trigger(&mut self, script: usize, about: Option<&AyazThing>, is_new: bool) -> bool {
        let model = self.model.clone();
        let script = self.tree.scripts.get(script).and_then(|id| model.scripts.get(id));
        let Some(trigger) = script.and_then(|script| script.trigger.as_ref()) else { return false };
        let given: Vec<_> = about.into_iter().map(|thing| Some(self.argument_of(thing))).collect();
        if is_new {
            let sight = AyazSight { given: &given, ..AyazSight::new(self) };
            return sight.is(trigger).unwrap_or(false);
        }
        self.holds_for(trigger, &given)
    }

    /// A script that waits for an answer wakes up when it becomes so, and not while it stays so.
    fn rises(&mut self, key: (usize, Option<AyazThing>), is_so: bool) -> bool {
        if is_so {
            return self.was_so.insert(key);
        }
        self.was_so.remove(&key);
        false
    }

    /// Looks at a condition for which nobody can answer: when something in it was never told, it is
    /// not so yet.
    pub(crate) fn holds(&mut self, condition: &AyazBoundCondition, run: Option<u64>) -> bool {
        let run = run.and_then(|run| self.runs.get(&run));
        let given = run.map(|run| run.given.clone()).unwrap_or_default();
        self.holds_for(condition, &given)
    }

    /// The same for whoever knows these.
    fn holds_for(
        &mut self,
        condition: &AyazBoundCondition,
        given: &[Option<AyazArgument>],
    ) -> bool {
        let sight = AyazSight { given, ..AyazSight::new(self) };
        match sight.is(condition) {
            Ok(is_so) => is_so,
            Err(AyazSilence(why)) => {
                self.miss(Some(why));
                false
            }
        }
    }

    /// Wakes a script up. One script runs once at a time, and one that is about somebody runs once
    /// at a time for each.
    fn wake(&mut self, number: usize, about: Option<AyazThing>) {
        let Some(&script) = self.tree.scripts.get(number) else { return };
        let about = about.filter(|_| self.is_passed(script));
        let is_running = match &about {
            Some(thing) => self.is_busy_with(script, thing),
            None => self.running.contains_key(&script),
        };
        if self.is_stopped || is_running {
            return;
        }
        let wakes = self.wakes.entry((number, about.clone())).or_default();
        *wakes += 1;
        if *wakes > Self::MOST {
            if *wakes == Self::MOST + 1 {
                let name = self.model.name_of(script).to_string();
                let about = about.as_ref().map(|thing| self.name_of(thing).to_string());
                self.tell_news(|| AyazNews::Ended {
                    script: name,
                    about,
                    result: AyazResult::Failed,
                    why: vec!["it wakes up again and again without any time passing".to_string()],
                });
            }
            return;
        }
        let given = about.iter().map(|thing| Some(self.argument_of(thing))).collect();
        self.begin(script, given, None);
    }
}
