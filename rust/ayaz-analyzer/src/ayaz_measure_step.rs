use crate::ayaz_circle::AyazCircle;
use crate::{AyazBinder, AyazBoundName, AyazBoundValue, AyazModel, AyazSymbolId};
use ayaz_lexer::{AyazError, AyazVocabulary, ayaz_message};
use ayaz_parser::AyazProject;
use std::collections::HashMap;

/// The fifth step: how every measure is worked out.
pub struct AyazMeasureStep;

impl AyazMeasureStep {
    /// Finds the names in every measure, and looks whether none of them needs itself.
    pub fn run(
        model: &mut AyazModel,
        _: &AyazProject,
        vocabulary: &AyazVocabulary,
    ) -> Vec<AyazError> {
        let mut mistakes = Vec::new();
        let all = model.symbols();
        let all =
            all.filter_map(|(id, own)| Some((id, own.page, own.declaration.as_measure()?.clone())));
        let all: Vec<_> = all.collect();
        for (id, page, measure) in &all {
            match AyazBinder::new(model, vocabulary, *page).bind_measure(measure) {
                Ok(bound) => {
                    model.measures.insert(*id, bound);
                }
                Err(mistake) => mistakes.push(mistake),
            }
        }
        if !mistakes.is_empty() {
            return mistakes;
        }
        let needs: HashMap<_, _> =
            all.iter().map(|(id, _, _)| (*id, model.needs_of(*id))).collect();
        let mut circle = AyazCircle::new(&needs);
        for (id, _, _) in &all {
            mistakes.extend(circle.find(*id).and_then(|circle| model.circle(&circle)));
        }
        // Whoever is read comes first, so what he divides by is known already.
        model.measure_order = circle.order;
        for id in model.measure_order.clone() {
            let divisors = AyazBinder::new(model, vocabulary, 0).divisors_of(id);
            model.divisors.insert(id, divisors);
        }
        mistakes.extend(Self::choices(model, vocabulary));
        mistakes
    }

    /// The measures that give things. Nobody reads them but an `each`, so they stand in no circle.
    fn choices(model: &mut AyazModel, vocabulary: &AyazVocabulary) -> Vec<AyazError> {
        let all = model.symbols();
        let all =
            all.filter_map(|(id, own)| Some((id, own.page, own.declaration.as_choice()?.clone())));
        let mut mistakes = Vec::new();
        for (id, page, choice) in all.collect::<Vec<_>>() {
            match AyazBinder::new(model, vocabulary, page).bind_choice(&choice) {
                Ok((bound, kind)) => {
                    model.choices.insert(id, bound);
                    if let Some(own) = model.symbol_mut(id) {
                        own.own.kind = Some(kind);
                    }
                }
                Err(mistake) => mistakes.push(mistake),
            }
        }
        mistakes
    }
}

impl AyazModel {
    /// The measures that another one reads.
    pub fn needs_of(&self, id: AyazSymbolId) -> Vec<AyazSymbolId> {
        let values = self.measures.get(&id).map(|own| own.values()).unwrap_or_default();
        let names = values.into_iter().filter_map(|value| match value {
            AyazBoundValue::Name(AyazBoundName::Symbol(id)) => Some(*id),
            _ => None,
        });
        names.filter(|id| self.measures.contains_key(id)).collect()
    }

    /// What to say about measures that need each other.
    fn circle(&self, circle: &[AyazSymbolId]) -> Option<AyazError> {
        let first = self.symbol(*circle.first()?)?.name();
        let names: Vec<_> = circle.iter().map(|&id| self.name_of(id)).collect();
        let message = ayaz_message!(4100; "'{first}' reads itself, by way of {way}."; first,
            way = names.join(", "));
        Some(first.place.error(message))
    }
}
