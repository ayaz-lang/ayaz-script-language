use crate::ayaz_home::AyazSaid;
use crate::ayaz_sight::AyazSight;
use crate::{AyazFact, AyazKey, AyazRuntime, AyazThing};
use ayaz_analyzer::{AyazOfferId, AyazSymbolId};
use ayaz_lexer::AyazNumber;

/// An event that hangs on an answer, of whom it is, and whether it was so before.
type AyazBefore = (AyazThing, AyazOfferId, bool);

/// The host writes into the notebook, and what follows from it is set going.
impl AyazRuntime {
    /// Something is not as it was: the measures above it are forgotten at once, and whoever hangs
    /// on it looks as soon as it is his turn.
    pub(crate) fn touch(&mut self, key: &AyazKey) {
        self.has_moved = true;
        self.changed.insert(key.clone());
        for measure in self.tree.above(key) {
            self.values.get_mut().remove(measure);
            self.changed.insert(AyazKey::Measure(*measure));
        }
    }

    /// Something has happened.
    pub(crate) fn happen(&mut self, fact: AyazFact) {
        if !self.is_stopped {
            self.events.push_back(AyazKey::Fact(fact));
            self.settle();
        }
    }

    /// The host says who is there now.
    pub(crate) fn write_things(&mut self, fact: AyazFact, kind: AyazSymbolId, now: Vec<AyazThing>) {
        if !self.is_stopped {
            let new = now.iter().filter(|thing| self.memory.since(thing).is_none());
            self.newcomers.extend(new.cloned());
            self.memory.write_things(&self.model, &fact, kind, now);
            self.touch(&AyazKey::Fact(fact));
            self.settle_if_started();
        }
    }

    /// Whether the notebook says so already.
    pub(crate) fn stands(&self, said: &AyazSaid, answer: AyazNumber) -> bool {
        let own = match said {
            AyazSaid::Fact(fact) => self.memory.own_answer(fact),
            AyazSaid::OfAll(offer) => self.memory.answer_of_all(*offer),
        };
        own == Some(answer)
    }

    /// The host writes one answer, for one or for all.
    pub(crate) fn write_said(&mut self, said: AyazSaid, answer: AyazNumber) {
        match said {
            _ if self.is_stopped => {}
            AyazSaid::Fact(fact) => self.write(&fact, answer),
            AyazSaid::OfAll(offer) => self.write_of_all(offer, answer),
        }
    }

    /// The host writes one answer into the notebook.
    pub(crate) fn write(&mut self, fact: &AyazFact, answer: AyazNumber) {
        if self.memory.own_answer(fact) != Some(answer) {
            let before = self.before(fact.offer, std::slice::from_ref(&fact.owner));
            self.memory.write(fact, answer);
            self.touch(&AyazKey::Fact(fact.clone()));
            self.touch(&AyazKey::Offer(fact.offer));
            self.rise(before);
        }
        // Also when it was so before: an order may be over, of which nobody has heard yet.
        self.settle_if_started();
    }

    /// The host writes one answer for all things of a type.
    pub(crate) fn write_of_all(&mut self, offer: AyazOfferId, answer: AyazNumber) {
        if self.memory.answer_of_all(offer) == Some(answer) {
            self.settle_if_started();
            return;
        }
        // An event that follows may follow for any of them.
        let symbols = self.model.symbols();
        let things = symbols.filter(|(_, own)| own.declaration.as_definition().is_some());
        let things = things.map(|(id, _)| AyazThing::Symbol(id));
        let mut things: Vec<_> = things.collect();
        let known = self.memory.known().filter(|own| matches!(own, AyazThing::Named(_)));
        things.extend(known.cloned());
        let before = self.before(offer, &things);
        self.memory.write_of_all(offer, answer);
        self.values.get_mut().clear();
        self.rise(before);
        (self.looks_at_all, self.has_moved) = (true, true);
        self.changed.extend(self.until.keys().cloned());
        self.settle_if_started();
    }

    /// The events that hang on this answer, and which of them are so now.
    fn before(&self, offer: AyazOfferId, things: &[AyazThing]) -> Vec<AyazBefore> {
        let events = self.tree.follows.get(&offer).filter(|_| self.is_started);
        let Some(events) = events else { return Vec::new() };
        let pairs = things.iter().flat_map(|thing| events.iter().map(move |event| (thing, *event)));
        let pairs = pairs.filter(|(thing, event)| self.has_event(thing, *event));
        pairs.map(|(thing, event)| (thing.clone(), event, self.is_now(event, thing))).collect()
    }

    /// What was not so and is now, has just happened.
    fn rise(&mut self, before: Vec<AyazBefore>) {
        for (owner, offer, was) in before {
            if !was && self.is_now(offer, &owner) {
                let fact = AyazFact { owner, offer, about: Vec::new() };
                self.events.push_back(AyazKey::Fact(fact));
            }
        }
    }

    /// Whether an event can happen to this thing.
    pub(crate) fn has_event(&self, thing: &AyazThing, event: AyazOfferId) -> bool {
        let kind = self.memory.kind_of(&self.model, thing);
        let owner = self.model.offer(event).map(|own| own.owner);
        kind.zip(owner).is_some_and(|(kind, owner)| self.model.line_of(kind).contains(&owner))
    }

    /// Whether what stands behind the `when` of an event is so now. What was never told makes
    /// nothing so.
    pub(crate) fn is_now(&self, event: AyazOfferId, thing: &AyazThing) -> bool {
        let when = self.model.whens.get(&event).and_then(|when| when.condition.as_ref());
        let sight = AyazSight { subject: Some(thing), ..AyazSight::new(self) };
        when.is_none_or(|when| sight.is(when).unwrap_or(false))
    }
}
