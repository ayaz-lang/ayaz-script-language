use crate::{AyazFact, AyazRuntime, AyazThing};
use ayaz_analyzer::{
    AyazBoundAction, AyazBoundCall, AyazBoundChoice, AyazBoundCondition, AyazBoundMeasure,
    AyazBoundName, AyazBoundSource, AyazBoundStatement, AyazBoundValue, AyazModel, AyazOfferKind,
    AyazSymbolId, AyazValueType,
};
use ayaz_lexer::AyazBasic;

/// Something for which the scripts listen, so that a person knows what he can say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazListened {
    /// How one says it: `gate.knocked`, or `horse.hunger()`.
    pub text: String,
    /// What the answer is: yes or no, a number, a time. Something that happens has none.
    pub basic: Option<AyazBasic>,
}

/// Goes through a project and gathers what is asked in it.
struct AyazListening<'a> {
    /// The project.
    model: &'a AyazModel,
    /// What was found, each once.
    found: Vec<AyazListened>,
}

/// For whom the names may stand that mean nobody in particular: each one of a query, the one whose
/// `when` it is, and what a script is given.
#[derive(Clone, Copy)]
struct AyazStanding<'a> {
    /// The type of what a query goes through.
    subject: Option<AyazSymbolId>,
    /// The things whose event it is.
    own: &'a [AyazSymbolId],
    /// The types of what a script knows.
    locals: &'a [Option<AyazSymbolId>],
}

/// For nobody.
const NOBODY: AyazStanding = AyazStanding { subject: None, own: &[], locals: &[] };

impl AyazRuntime {
    /// Everything for which the scripts listen: first what the measures count, and then what the
    /// scripts ask, in the order of the house.
    pub fn listens(&self) -> Vec<AyazListened> {
        let mut own = AyazListening { model: &self.model, found: Vec::new() };
        for (id, _) in self.model.symbols() {
            if let Some(measure) = self.model.measures.get(&id) {
                own.measure(measure);
            }
            if let Some(choice) = self.model.choices.get(&id) {
                own.choice(choice);
            }
        }
        for id in &self.tree.scripts {
            own.script(*id);
        }
        own.found
    }

    /// Whoever may have many things gets every one that is written with a `def`. It is for trying
    /// out, when nobody else says who is there. It comes back what was asked, and who it is now.
    pub fn give_all(&mut self) -> Vec<(String, Vec<String>)> {
        let model = self.model.clone();
        let mut given = Vec::new();
        for query in model.sources() {
            let Some(AyazOfferKind::Many(kind)) = model.offer(query.offer).map(|own| own.kind)
            else {
                continue;
            };
            let AyazBoundName::Symbol(owner) = query.owner else { continue };
            let about = query.given.iter().filter_map(|name| match name {
                AyazBoundName::Symbol(id) => Some(AyazThing::Symbol(*id)),
                _ => None,
            });
            let owner = AyazThing::Symbol(owner);
            let fact = AyazFact { owner, offer: query.offer, about: about.collect() };
            let all = model.things_of(kind);
            let names = all.iter().map(|id| model.called(*id)).collect();
            let things = all.into_iter().map(AyazThing::Symbol).collect();
            self.memory.write_things(&model, &fact, kind, things);
            self.touch(&crate::AyazKey::Fact(fact.clone()));
            given.push((self.text_of(&fact), names));
        }
        given.sort();
        given.dedup();
        self.settle_if_started();
        given
    }
}

impl AyazListening<'_> {
    /// So many ways to say one question are enough for one line.
    const MOST: usize = 1000;

    /// What a measure asks.
    fn measure(&mut self, measure: &AyazBoundMeasure) {
        let source = measure.source().and_then(|call| self.model.offer(call.offer));
        let subject = source.and_then(|own| match own.kind {
            AyazOfferKind::Many(kind) => Some(kind),
            _ => None,
        });
        let standing = AyazStanding { subject, ..NOBODY };
        match measure {
            AyazBoundMeasure::Calculation(own) => {
                own.values().into_iter().for_each(|value| self.value(value, standing));
            }
            AyazBoundMeasure::Query(query) => {
                if let AyazBoundSource::Range(from, to, _) = &query.source {
                    [from, to].into_iter().for_each(|value| self.value(value, standing));
                }
                query.filter.iter().for_each(|filter| self.condition(filter, standing));
            }
        }
    }

    /// What a measure asks that gives many things.
    fn choice(&mut self, choice: &AyazBoundChoice) {
        let subject = match self.model.offer(choice.source.offer).map(|own| own.kind) {
            Some(AyazOfferKind::Many(kind)) => Some(kind),
            _ => None,
        };
        let standing = AyazStanding { subject, ..NOBODY };
        choice.filter.iter().for_each(|filter| self.condition(filter, standing));
        choice.order.iter().for_each(|(_, call)| self.call(call, standing));
    }

    /// What a script asks.
    fn script(&mut self, id: AyazSymbolId) {
        let Some(script) = self.model.scripts.get(&id) else { return };
        let locals: Vec<_> = script
            .locals
            .iter()
            .map(|local| match local.kind {
                AyazValueType::Thing(kind) => Some(kind),
                AyazValueType::Basic(_) => None,
            })
            .collect();
        let standing = AyazStanding { locals: &locals, ..NOBODY };
        script.trigger.iter().for_each(|trigger| self.condition(trigger, standing));
        self.block(&script.work, standing);
        self.block(&script.finally, standing);
    }

    /// What is asked in some lines, and in those that stand in them.
    fn block(&mut self, block: &[AyazBoundStatement], standing: AyazStanding) {
        for AyazBoundStatement { action, .. } in block {
            match action {
                AyazBoundAction::WaitUntil(until) => self.condition(until, standing),
                AyazBoundAction::AwaitCall { on, .. } => {
                    on.iter().for_each(|(_, inside)| self.block(inside, standing));
                }
                AyazBoundAction::AwaitScript(_, cases) | AyazBoundAction::On(cases) => {
                    cases.iter().for_each(|case| self.block(&case.inside, standing));
                }
                AyazBoundAction::If(branches, otherwise) => {
                    for (_, condition, inside) in branches {
                        self.condition(condition, standing);
                        self.block(inside, standing);
                    }
                    self.block(otherwise, standing);
                }
                AyazBoundAction::Repeat(repeat) => {
                    repeat.until.iter().for_each(|until| self.condition(until, standing));
                    self.block(&repeat.inside, standing);
                }
                AyazBoundAction::Each(each) => self.block(&each.inside, standing),
                AyazBoundAction::Call(_)
                | AyazBoundAction::WaitTime(_)
                | AyazBoundAction::Task(_) => {}
            }
        }
    }

    /// What a condition asks.
    fn condition(&mut self, condition: &AyazBoundCondition, standing: AyazStanding) {
        use AyazBoundCondition::*;
        match condition {
            Not(inside) => self.condition(inside, standing),
            All(all) | Any(all) => all.iter().for_each(|one| self.condition(one, standing)),
            One(both) => both.iter().for_each(|one| self.condition(one, standing)),
            Compare(left, _, right) => {
                [left, right].into_iter().for_each(|value| self.value(value, standing));
            }
            Value(value) => self.value(value, standing),
            Happens(call) | Asks(call) => self.call(call, standing),
            Ends(..) => {}
        }
    }

    /// What somebody else knows. A `const` and a measure ask nobody here.
    fn value(&mut self, value: &AyazBoundValue, standing: AyazStanding) {
        if let AyazBoundValue::Call(call) = value {
            self.call(call, standing);
        }
    }

    /// Writes down one question, once for each that it may be about.
    fn call(&mut self, call: &AyazBoundCall, standing: AyazStanding) {
        let owners = self.who(call.owner, standing);
        // Nobody says such an event. One says that from which it follows.
        if let Some(when) = self.model.whens.get(&call.offer).filter(|_| self.is_event(call)) {
            let standing = AyazStanding { own: &owners, ..NOBODY };
            when.condition.iter().for_each(|condition| self.condition(condition, standing));
            return;
        }
        let Some(offer) = self.model.offer(call.offer) else { return };
        let mut all = vec![Vec::new()];
        for name in std::iter::once(&call.owner).chain(&call.given) {
            let who = self.who(*name, standing);
            let next = all.iter().flat_map(|front| {
                who.iter().map(move |id| front.iter().copied().chain([*id]).collect())
            });
            all = next.take(Self::MOST).collect();
        }
        for ids in all {
            let names: Vec<_> = ids.into_iter().map(|id| self.model.called(id)).collect();
            let Some((owner, about)) = names.split_first() else { continue };
            let text = match self.is_event(call) {
                true => format!("{owner}.{}", offer.name),
                false => format!("{owner}.{}({})", offer.name, about.join(", ")),
            };
            let listened = AyazListened { text, basic: self.model.basic_of(call.offer) };
            if !self.found.contains(&listened) {
                self.found.push(listened);
            }
        }
    }

    /// Whether it happens, and is not asked.
    fn is_event(&self, call: &AyazBoundCall) -> bool {
        self.model.is_event(call.offer)
    }

    /// Everybody who may be meant by a name.
    fn who(&self, name: AyazBoundName, standing: AyazStanding) -> Vec<AyazSymbolId> {
        let kind = match name {
            AyazBoundName::Symbol(id) => return vec![id],
            AyazBoundName::Own => return standing.own.to_vec(),
            AyazBoundName::Subject => standing.subject,
            AyazBoundName::Local(at) => standing.locals.get(at).copied().flatten(),
        };
        kind.map(|kind| self.model.things_of(kind)).unwrap_or_default()
    }
}
