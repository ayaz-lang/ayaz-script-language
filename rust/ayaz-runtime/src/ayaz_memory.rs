use crate::{AyazFact, AyazThing};
use ayaz_analyzer::{AyazModel, AyazOfferId, AyazSymbolId};
use ayaz_lexer::AyazNumber;
use std::collections::{HashMap, HashSet};

/// The notebook: the host writes, and the scripts read. What nobody has written is not in it, and
/// nobody makes it up. In the literature it is the working memory.
#[derive(Debug, Clone, Default)]
pub(crate) struct AyazMemory {
    /// The answers. Yes is one, and no is zero.
    answers: HashMap<AyazFact, AyazNumber>,
    /// What was written about all things of a type. It counts for each that has no line of its own.
    of_all: HashMap<AyazOfferId, AyazNumber>,
    /// The things that somebody has.
    things: HashMap<AyazFact, Vec<AyazThing>>,
    /// Every thing that somebody has.
    known: HashMap<AyazThing, AyazKnown>,
    /// How many have come up to now.
    count: u64,
    /// How often it was written who is there.
    pub turns: u64,
}

/// A thing that somebody has.
#[derive(Debug, Clone)]
pub(crate) struct AyazKnown {
    /// Its type.
    pub kind: AyazSymbolId,
    /// As which one it has come.
    since: u64,
    /// How many have it.
    hands: usize,
    /// What was written about it. It is forgotten with it.
    facts: HashSet<AyazFact>,
}

impl AyazMemory {
    /// The answer to a question, if somebody has written it.
    pub fn answer(&self, fact: &AyazFact) -> Option<AyazNumber> {
        self.answers.get(fact).or_else(|| self.of_all.get(&fact.offer)).copied()
    }

    /// The answer that stands there for this one thing alone.
    pub fn own_answer(&self, fact: &AyazFact) -> Option<AyazNumber> {
        self.answers.get(fact).copied()
    }

    /// Writes an answer.
    pub fn write(&mut self, fact: &AyazFact, answer: AyazNumber) {
        self.answers.insert(fact.clone(), answer);
        for thing in std::iter::once(&fact.owner).chain(&fact.about) {
            if let Some(known) = self.known.get_mut(thing) {
                known.facts.insert(fact.clone());
            }
        }
    }

    /// The answer for all things of a type.
    pub fn answer_of_all(&self, offer: AyazOfferId) -> Option<AyazNumber> {
        self.of_all.get(&offer).copied()
    }

    /// Writes one answer for all things of a type.
    pub fn write_of_all(&mut self, offer: AyazOfferId, answer: AyazNumber) {
        self.of_all.insert(offer, answer);
    }

    /// The things that somebody has. Until it is written there are none.
    pub fn things(&self, fact: &AyazFact) -> &[AyazThing] {
        self.things.get(fact).map(Vec::as_slice).unwrap_or_default()
    }

    /// All things that somebody has.
    pub fn known(&self) -> impl Iterator<Item = &AyazThing> {
        self.known.keys()
    }

    /// As which one a thing has come. Nothing when nobody has it.
    pub fn since(&self, thing: &AyazThing) -> Option<u64> {
        self.known.get(thing).map(|known| known.since)
    }

    /// Which type a thing has. What stands on a page says it itself.
    pub fn kind_of(&self, model: &AyazModel, thing: &AyazThing) -> Option<AyazSymbolId> {
        match thing {
            AyazThing::Symbol(id) => model.symbol(*id)?.own.kind,
            AyazThing::Named(_) => self.known.get(thing).map(|known| known.kind),
        }
    }

    /// Writes who is there now. Whoever is in no hand any more is forgotten, and with him all that
    /// was written about him.
    pub fn write_things(
        &mut self,
        model: &AyazModel,
        fact: &AyazFact,
        kind: AyazSymbolId,
        now: Vec<AyazThing>,
    ) {
        self.turns += 1;
        let before = self.things.insert(fact.clone(), now.clone()).unwrap_or_default();
        for thing in now.iter().filter(|thing| !before.contains(thing)) {
            self.count += 1;
            let new = AyazKnown { kind, since: self.count, hands: 0, facts: HashSet::new() };
            let known = self.known.entry(thing.clone()).or_insert(new);
            known.hands += 1;
            // Whoever says it more exactly is believed.
            if model.line_of(kind).contains(&known.kind) {
                known.kind = kind;
            }
        }
        for thing in before.iter().filter(|thing| !now.contains(thing)) {
            let Some(known) = self.known.get_mut(thing) else { continue };
            known.hands -= 1;
            if known.hands > 0 {
                continue;
            }
            let gone = self.known.remove(thing).filter(|_| matches!(thing, AyazThing::Named(_)));
            for fact in gone.into_iter().flat_map(|known| known.facts) {
                self.answers.remove(&fact);
            }
        }
    }
}
