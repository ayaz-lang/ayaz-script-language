use crate::{AyazArgument, AyazFact, AyazKey, AyazThing};
use ayaz_analyzer::{
    AyazBoundCall, AyazBoundCondition, AyazBoundMany, AyazBoundMeasure, AyazBoundName,
    AyazBoundSource, AyazBoundValue, AyazDeclaration, AyazModel, AyazOfferId, AyazSymbolId,
};
use std::collections::{HashMap, HashSet};

/// Who looks at what, worked out once and shared by all runtimes of a project.
///
/// A branch goes from what the host can change, by way of the measures, to the scripts. So when
/// something changes, only its own branch moves, and all the others sleep on.
#[derive(Debug, Clone, Default)]
pub struct AyazTree {
    /// All scripts, in the order of the house. The others speak of them by their number here.
    pub(crate) scripts: Vec<AyazSymbolId>,
    /// The scripts that look when this changes.
    waking: HashMap<AyazKey, Vec<usize>>,
    /// The scripts that wait for answers, and not for something that happens.
    pub(crate) asking: Vec<usize>,
    /// The measures whose value may be another one when this changes.
    measures: HashMap<AyazKey, Vec<AyazSymbolId>>,
    /// The measures that each one reads.
    pub(crate) needs: HashMap<AyazSymbolId, Vec<AyazSymbolId>>,
    /// The events that follow from the answer to a question.
    pub(crate) follows: HashMap<AyazOfferId, Vec<AyazOfferId>>,
    /// The events that follow from the end of a command.
    pub(crate) ends: HashMap<AyazOfferId, Vec<AyazOfferId>>,
}

impl AyazTree {
    /// Goes through everything once.
    pub fn new(model: &AyazModel) -> Self {
        let mut own = Self::default();
        own.add_measures(model);
        let scripts = model.symbols().filter(|(id, _)| model.scripts.contains_key(id));
        own.scripts = scripts.map(|(id, _)| id).collect();
        for (number, id) in own.scripts.clone().into_iter().enumerate() {
            let script = model.scripts.get(&id);
            if let Some(trigger) = script.and_then(|own| own.trigger.as_ref()) {
                let about = script.and_then(|own| Some(&own.about.as_ref()?.source));
                own.add_trigger(model, number, trigger, about);
            }
        }
        own.add_events(model);
        own
    }

    /// On what every measure hangs, however many others stand between. Whoever is read comes first,
    /// so his keys are known already.
    fn add_measures(&mut self, model: &AyazModel) {
        let mut roots: HashMap<AyazSymbolId, HashSet<AyazKey>> = HashMap::new();
        for id in &model.measure_order {
            let Some(measure) = model.measures.get(id) else { continue };
            let mut all = HashSet::new();
            for key in Self::keys_of_measure(model, measure) {
                match key {
                    AyazKey::Measure(below) => {
                        all.extend(roots.get(&below).cloned().unwrap_or_default())
                    }
                    _ => {
                        all.insert(key);
                    }
                }
            }
            for key in &all {
                self.measures.entry(key.clone()).or_default().push(*id);
            }
            roots.insert(*id, all);
            self.needs.insert(*id, model.needs_of(*id));
        }
    }

    /// With something in it that happens, only that wakes the script; the answers are asked then.
    fn add_trigger(
        &mut self,
        model: &AyazModel,
        number: usize,
        trigger: &AyazBoundCondition,
        about: Option<&AyazBoundMany>,
    ) {
        let has_moment = trigger.has_moment();
        let mut keys = Self::keys_of(model, trigger, &[]);
        // Whoever comes to them or goes may be the one for whom it is so.
        keys.extend(about.into_iter().flat_map(|many| Self::keys_of_many(model, many)));
        let is_moment = |key: &AyazKey| match key {
            AyazKey::End(..) => true,
            AyazKey::Fact(AyazFact { offer, .. }) | AyazKey::Offer(offer) => model.is_event(*offer),
            _ => false,
        };
        let keys: HashSet<_> =
            keys.into_iter().filter(|key| !has_moment || is_moment(key)).collect();
        if !has_moment && !keys.is_empty() {
            self.asking.push(number);
        }
        for key in keys {
            self.waking.entry(key).or_default().push(number);
        }
    }

    /// The events that nobody tells of, because they follow by themselves. Only those of which
    /// somebody speaks cost anything.
    fn add_events(&mut self, model: &AyazModel) {
        for (id, offer) in model.offers() {
            let is_wanted = offer.is_used && model.root(id) == id && model.is_event(id);
            let Some(when) = model.whens.get(&id).filter(|_| is_wanted) else { continue };
            if let Some((order, _)) = &when.after {
                self.ends.entry(*order).or_default().push(id);
                continue;
            }
            let Some(condition) = &when.condition else { continue };
            let keys: HashSet<_> = Self::keys_of(model, condition, &[]).into_iter().collect();
            for key in keys {
                if let AyazKey::Offer(question) = key {
                    self.follows.entry(question).or_default().push(id);
                }
            }
        }
    }

    /// The scripts that look when this changes.
    pub(crate) fn waking(&self, key: &AyazKey) -> &[usize] {
        self.waking.get(key).map(Vec::as_slice).unwrap_or_default()
    }

    /// The measures above it.
    pub(crate) fn above(&self, key: &AyazKey) -> &[AyazSymbolId] {
        self.measures.get(key).map(Vec::as_slice).unwrap_or_default()
    }

    /// On what a condition hangs. `given` is what the script knows that asks.
    pub(crate) fn keys_of(
        model: &AyazModel,
        condition: &AyazBoundCondition,
        given: &[Option<AyazArgument>],
    ) -> Vec<AyazKey> {
        use AyazBoundCondition::*;
        let of_all = |all: &[AyazBoundCondition]| {
            all.iter().flat_map(|one| Self::keys_of(model, one, given)).collect()
        };
        let of_value = |value| Self::key_of_value(model, value, given);
        match condition {
            Not(inside) => Self::keys_of(model, inside, given),
            All(all) | Any(all) => of_all(all),
            One(both) => of_all(both.as_slice()),
            Compare(left, _, right) => [left, right].into_iter().filter_map(of_value).collect(),
            Value(value) => of_value(value).into_iter().collect(),
            Happens(call) | Asks(call) => vec![Self::key_of_call(call, given)],
            Ends(script, results) => {
                results.iter().map(|result| AyazKey::End(*script, *result)).collect()
            }
        }
    }

    /// On what a measure hangs.
    fn keys_of_measure(model: &AyazModel, measure: &AyazBoundMeasure) -> Vec<AyazKey> {
        let query = match measure {
            AyazBoundMeasure::Calculation(own) => {
                let keys = own.values().into_iter();
                return keys.filter_map(|value| Self::key_of_value(model, value, &[])).collect();
            }
            AyazBoundMeasure::Query(query) => query,
        };
        let mut all: Vec<_> = match &query.source {
            AyazBoundSource::Things(call) => vec![Self::key_of_call(call, &[])],
            AyazBoundSource::Range(from, to, _) => {
                let both = [from, to].into_iter();
                both.filter_map(|value| Self::key_of_value(model, value, &[])).collect()
            }
        };
        if let Some(filter) = &query.filter {
            all.extend(Self::keys_of(model, filter, &[]));
        }
        all
    }

    /// On what it hangs who is among many.
    fn keys_of_many(model: &AyazModel, many: &AyazBoundMany) -> Vec<AyazKey> {
        let id = match many {
            AyazBoundMany::Things(call) => return vec![Self::key_of_call(call, &[])],
            AyazBoundMany::Choice(id) => id,
        };
        let Some(choice) = model.choices.get(id) else { return Vec::new() };
        let mut all = vec![Self::key_of_call(&choice.source, &[])];
        all.extend(choice.filter.iter().flat_map(|own| Self::keys_of(model, own, &[])));
        all.extend(choice.order.iter().map(|(_, call)| Self::key_of_call(call, &[])));
        all
    }

    /// On what a value hangs. A `const` never changes.
    fn key_of_value(
        model: &AyazModel,
        value: &AyazBoundValue,
        given: &[Option<AyazArgument>],
    ) -> Option<AyazKey> {
        match value {
            AyazBoundValue::Call(call) => Some(Self::key_of_call(call, given)),
            AyazBoundValue::Name(AyazBoundName::Symbol(id)) => {
                let declared = &model.symbol(*id)?.declaration;
                matches!(declared, AyazDeclaration::Measure(_)).then_some(AyazKey::Measure(*id))
            }
            _ => None,
        }
    }

    /// The line of the notebook. When it is asked about each of many, it is the whole question.
    fn key_of_call(call: &AyazBoundCall, given: &[Option<AyazArgument>]) -> AyazKey {
        let thing = |name: &AyazBoundName| match name {
            AyazBoundName::Symbol(id) => Some(AyazThing::Symbol(*id)),
            AyazBoundName::Local(at) => given.get(*at)?.as_ref()?.thing().cloned(),
            AyazBoundName::Subject | AyazBoundName::Own => None,
        };
        let about: Option<Vec<_>> = call.given.iter().map(thing).collect();
        match (thing(&call.owner), about) {
            (Some(owner), Some(about)) => {
                AyazKey::Fact(AyazFact { owner, offer: call.offer, about })
            }
            _ => AyazKey::Offer(call.offer),
        }
    }
}
