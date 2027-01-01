use crate::ayaz_run::AyazRun;
use crate::{AyazFact, AyazRuntime, AyazThing};
use ayaz_analyzer::{
    AyazBoundCall, AyazBoundCondition, AyazBoundMany, AyazBoundMeasure, AyazBoundName,
    AyazBoundSource, AyazBoundValue, AyazOfferKind, AyazSymbolId,
};
use ayaz_lexer::{AyazBasic, AyazNumber};
use std::collections::HashSet;
use std::sync::Arc;

/// One thing for which a script listens, such as `first_guard.is_dead()`, and how it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazAsk {
    /// How one says it.
    pub text: String,
    /// What the answer is. Something that happens has none.
    pub basic: Option<AyazBasic>,
    /// What was told last: a number, a time, and 1 or 0 for yes or no.
    pub is: Option<AyazNumber>,
    /// Whether the script cannot do without this answer, whichever way it goes.
    pub is_needed: bool,
    /// The answer that a `trigger` needs in the moment of its event. With another one the event
    /// passes by.
    pub wants: Option<bool>,
    /// About which one it is, in a `trigger` that asks which one it was.
    pub who: Option<String>,
}

/// At what a line of a script looks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazAsked {
    /// The whole address of the script.
    pub script: String,
    /// The run that was given these things. Without one it is the same each time.
    pub run: Option<u64>,
    /// The line.
    pub line: usize,
    /// All that it asks, by way of all measures between.
    pub asks: Vec<AyazAsk>,
}

/// Something that is still to be looked through.
#[derive(Clone, Copy)]
pub(crate) enum AyazLook<'a> {
    /// A condition.
    Condition(&'a AyazBoundCondition),
    /// A value.
    Value(&'a AyazBoundValue),
    /// A name that may be a measure.
    Name(AyazBoundName),
    /// Somebody who is asked.
    Call(&'a AyazBoundCall),
    /// A command, and when it may be given.
    Order(&'a AyazBoundCall),
    /// Whom an `each` goes through.
    Many(&'a AyazBoundMany),
}

/// Finds everything that the host could say and that makes a difference to a line.
///
/// It keeps in a list what is still to be looked through, and goes nowhere twice. So no chain of
/// measures is too long.
pub(crate) struct AyazAsker<'a> {
    /// Who knows how everything stands.
    runtime: &'a AyazRuntime,
    /// The run whose names count.
    run: Option<&'a AyazRun>,
    /// Whether the script comes to this line for certain, before anything else can happen.
    pub is_sure: bool,
    /// Whether one of the names is known to this run alone.
    pub is_own: bool,
    /// What was found.
    pub found: Vec<AyazAsk>,
    /// For whom a name may stand of which no run knows yet: whom a `trigger` may be about.
    pub about: Arc<[AyazThing]>,
    /// The measures through which it went.
    had: HashSet<AyazSymbolId>,
}

impl<'a> AyazAsker<'a> {
    /// Has found nothing yet.
    pub fn new(runtime: &'a AyazRuntime, run: Option<&'a AyazRun>) -> Self {
        let (found, had) = (Vec::new(), HashSet::new());
        let about = Arc::from([]);
        Self { runtime, run, is_sure: false, is_own: false, found, about, had }
    }

    /// Looks through this, and through all that stands behind it.
    pub fn look(&mut self, first: AyazLook<'a>) {
        // With each stands whom a query goes through there.
        let mut open = vec![(first, self.about.clone())];
        while let Some((look, things)) = open.pop() {
            let mut next = Vec::new();
            match look {
                AyazLook::Condition(condition) => Self::parts(condition, &mut next),
                AyazLook::Value(AyazBoundValue::Call(call)) => next.push(AyazLook::Call(call)),
                AyazLook::Value(AyazBoundValue::Name(name)) => next.push(AyazLook::Name(*name)),
                AyazLook::Value(AyazBoundValue::Number(_)) => {}
                AyazLook::Name(AyazBoundName::Symbol(id)) => {
                    let more = self.measure(id, &mut next);
                    open.extend(next.into_iter().rev().map(|own| (own, more.clone())));
                    continue;
                }
                AyazLook::Name(_) => {}
                AyazLook::Call(call) => {
                    if let Some((when, owners)) = self.call(call, &things) {
                        open.push((AyazLook::Condition(when), owners));
                    }
                }
                AyazLook::Order(call) => {
                    let names = std::iter::once(&call.owner).chain(&call.given);
                    next.extend(names.map(|name| AyazLook::Name(*name)));
                    open.extend(self.allowed(call));
                }
                AyazLook::Many(many) => {
                    let more = self.many(many, &mut next);
                    open.extend(next.into_iter().rev().map(|own| (own, more.clone())));
                    continue;
                }
            }
            open.extend(next.into_iter().rev().map(|own| (own, things.clone())));
        }
    }

    /// What stands in a condition.
    fn parts(condition: &'a AyazBoundCondition, next: &mut Vec<AyazLook<'a>>) {
        use AyazBoundCondition::*;
        match condition {
            Not(inside) => next.push(AyazLook::Condition(inside)),
            All(all) | Any(all) => next.extend(all.iter().map(AyazLook::Condition)),
            One(both) => next.extend(both.iter().map(AyazLook::Condition)),
            Compare(left, _, right) => next.extend([left, right].map(AyazLook::Value)),
            Value(value) => next.push(AyazLook::Value(value)),
            Happens(call) | Asks(call) => next.push(AyazLook::Call(call)),
            Ends(..) => {}
        }
    }

    /// What a measure reads, and through whom it goes now.
    fn measure(&mut self, id: AyazSymbolId, next: &mut Vec<AyazLook<'a>>) -> Arc<[AyazThing]> {
        let nobody = Arc::from([]);
        let Some(measure) = self.runtime.model.measures.get(&id).filter(|_| self.had.insert(id))
        else {
            return nobody;
        };
        let query = match measure {
            AyazBoundMeasure::Calculation(own) => {
                next.extend(own.values().into_iter().map(AyazLook::Value));
                return nobody;
            }
            AyazBoundMeasure::Query(query) => query,
        };
        let things = match &query.source {
            AyazBoundSource::Range(from, to, _) => {
                next.extend([from, to].map(AyazLook::Value));
                nobody
            }
            AyazBoundSource::Things(call) => {
                let fact = self.facts(call, &[]).into_iter().next();
                fact.map_or(nobody, |fact| Arc::from(self.runtime.memory.things(&fact)))
            }
        };
        next.extend(query.filter.iter().map(AyazLook::Condition));
        things
    }

    /// What a `measure many` reads, and through whom it goes now. To go through all of them asks
    /// nothing of anybody.
    fn many(&self, many: &'a AyazBoundMany, next: &mut Vec<AyazLook<'a>>) -> Arc<[AyazThing]> {
        let AyazBoundMany::Choice(id) = many else { return Arc::from([]) };
        let Some(choice) = self.runtime.model.choices.get(id) else { return Arc::from([]) };
        next.extend(choice.filter.iter().map(AyazLook::Condition));
        next.extend(choice.order.iter().map(|(_, call)| AyazLook::Call(call)));
        let fact = self.facts(&choice.source, &[]).into_iter().next();
        fact.map_or(Arc::from([]), |fact| Arc::from(self.runtime.memory.things(&fact)))
    }

    /// Writes down a question. An event that follows by itself is not said, and so the condition
    /// comes back from which it follows, and of whom.
    fn call(
        &mut self,
        call: &AyazBoundCall,
        things: &[AyazThing],
    ) -> Option<(&'a AyazBoundCondition, Arc<[AyazThing]>)> {
        let is_local = |name: &AyazBoundName| matches!(name, AyazBoundName::Local(_));
        let is_open =
            |name: &AyazBoundName| matches!(name, AyazBoundName::Subject | AyazBoundName::Own);
        let names = || std::iter::once(&call.owner).chain(&call.given);
        if names().any(is_local) {
            // Whom a `trigger` is about is anybody, as long as nothing has happened.
            self.run.map(|_| ()).or((!self.about.is_empty()).then_some(()))?;
            self.is_own = true;
        }
        // Through whom a query goes is another matter.
        let is_each = names().any(|own| *own == AyazBoundName::Subject);
        let is_about = self.run.is_none() && self.is_own && !is_each;
        let model = &self.runtime.model;
        let facts = self.facts(call, things);
        if let Some(when) = model.whens.get(&call.offer).filter(|_| model.is_event(call.offer)) {
            let owners: Arc<[_]> = facts.into_iter().map(|own| own.owner).collect();
            return when.condition.as_ref().zip(Some(owners).filter(|own| !own.is_empty()));
        }
        let kind = model.offer(call.offer).map(|own| own.kind);
        let is_answer = matches!(kind, Some(AyazOfferKind::Question(_)));
        // A query may leave somebody out before it asks him.
        let is_needed = self.is_sure && is_answer && !names().any(is_open);
        for fact in facts {
            let text = self.runtime.said_of(&fact);
            let who = if is_about { self.who_of(&fact) } else { None };
            if let Some(known) = self.found.iter_mut().find(|own| own.text == text) {
                known.is_needed |= is_needed;
                continue;
            }
            let basic = model.basic_of(call.offer);
            let is = basic.and_then(|_| self.runtime.memory.answer(&fact));
            self.found.push(AyazAsk { text, basic, is, is_needed, wants: None, who });
        }
        None
    }

    /// The condition behind the `when` of a command, and of whom it is asked. A script's own name
    /// stands for nobody before it runs.
    fn allowed(&mut self, call: &AyazBoundCall) -> Option<(AyazLook<'a>, Arc<[AyazThing]>)> {
        let when = self.runtime.model.whens.get(&call.offer)?.condition.as_ref()?;
        let owner = self.facts(call, &[]).into_iter().next()?.owner;
        self.is_own |= matches!(call.owner, AyazBoundName::Local(_));
        Some((AyazLook::Condition(when), Arc::from([owner])))
    }

    /// About whom a line of the notebook is, of those whom a `trigger` may be about.
    fn who_of(&self, fact: &AyazFact) -> Option<String> {
        let mut all = std::iter::once(&fact.owner).chain(&fact.about);
        let who = all.find(|own| self.about.contains(own));
        who.map(|own| self.runtime.name_of(own).to_string())
    }

    /// The lines of the notebook that are meant: one, or one for each of many.
    fn facts(&self, call: &AyazBoundCall, things: &[AyazThing]) -> Vec<AyazFact> {
        let who = |name: &AyazBoundName, one: Option<&AyazThing>| match name {
            AyazBoundName::Symbol(id) => Some(AyazThing::Symbol(*id)),
            AyazBoundName::Local(at) => match self.run {
                Some(run) => run.given.get(*at)?.as_ref()?.thing().cloned(),
                None => one.cloned(),
            },
            AyazBoundName::Subject | AyazBoundName::Own => one.cloned(),
        };
        let fact = |one: Option<&AyazThing>| {
            let about: Option<Vec<_>> = call.given.iter().map(|name| who(name, one)).collect();
            Some(AyazFact { owner: who(&call.owner, one)?, offer: call.offer, about: about? })
        };
        if let Some(own) = fact(None) {
            return vec![own];
        }
        things.iter().filter_map(|thing| fact(Some(thing))).collect()
    }
}

impl AyazRuntime {
    /// A line of the notebook as a person says it: with short names, as long as they are clear.
    fn said_of(&self, fact: &AyazFact) -> String {
        let name = |thing: &AyazThing| match thing {
            AyazThing::Symbol(id) => self.model.called(*id),
            AyazThing::Named(name) => name.to_string(),
        };
        let offer = self.model.offer(fact.offer);
        let offer = offer.map(|own| own.name.text.as_str()).unwrap_or_default();
        let owner = name(&fact.owner);
        if self.model.is_event(fact.offer) {
            return format!("{owner}.{offer}");
        }
        let about: Vec<_> = fact.about.iter().map(name).collect();
        format!("{owner}.{offer}({})", about.join(", "))
    }
}
