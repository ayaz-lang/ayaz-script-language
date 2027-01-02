use crate::ayaz_circle::AyazCircle;
use crate::{AyazBinder, AyazModel, AyazSymbolId};
use ayaz_lexer::{AyazError, AyazKeyword, AyazVocabulary, ayaz_message};
use ayaz_parser::{AyazProject, AyazScript};
use std::collections::HashMap;
use std::sync::Arc;

/// The last steps but one: what every script takes and hands on, what it does, and whom it starts.
pub struct AyazScriptStep;

impl AyazScriptStep {
    /// All scripts, with their pages.
    fn all(model: &AyazModel) -> Vec<(AyazSymbolId, usize, Arc<AyazScript>)> {
        let all = model.symbols();
        all.filter_map(|(id, own)| Some((id, own.page, own.declaration.as_script()?.clone())))
            .collect()
    }

    /// What every script takes and hands on. The others have to know it when they start it.
    pub fn run_fields(
        model: &mut AyazModel,
        _: &AyazProject,
        vocabulary: &AyazVocabulary,
    ) -> Vec<AyazError> {
        let mut mistakes = Vec::new();
        for (id, page, script) in Self::all(model) {
            match AyazBinder::new(model, vocabulary, page).bind_fields(&script) {
                Ok(fields) => {
                    model.fields.insert(id, fields);
                }
                Err(mistake) => mistakes.push(mistake),
            }
        }
        mistakes
    }

    /// What every script does.
    pub fn run(
        model: &mut AyazModel,
        _: &AyazProject,
        vocabulary: &AyazVocabulary,
    ) -> Vec<AyazError> {
        let mut mistakes = Vec::new();
        for (id, page, script) in Self::all(model) {
            match AyazBinder::new(model, vocabulary, page).bind_script(id, &script) {
                Ok(bound) => {
                    model.scripts.insert(id, bound.into());
                }
                Err(mistake) => mistakes.push(mistake),
            }
        }
        mistakes
    }

    /// Nobody starts somebody who wakes up by himself, and nobody starts himself, by way of
    /// whomever.
    pub fn run_starts(
        model: &mut AyazModel,
        _: &AyazProject,
        vocabulary: &AyazVocabulary,
    ) -> Vec<AyazError> {
        let all = Self::all(model);
        let mut mistakes = Vec::new();
        for (id, _, _) in &all {
            mistakes.extend(model.wakes_up(*id, vocabulary));
        }
        let needs = all.iter().filter_map(|(id, _, _)| {
            let starts = &model.scripts.get(id)?.starts;
            Some((*id, starts.iter().map(|own| own.script).collect::<Vec<_>>()))
        });
        let needs: HashMap<_, _> = needs.collect();
        let mut circle = AyazCircle::new(&needs);
        for (id, _, _) in &all {
            let found = circle.find(*id).and_then(|circle| model.comes_back(&circle));
            mistakes.extend(found);
        }
        mistakes
    }
}

impl AyazModel {
    /// Those whom a script starts though they wake up by themselves.
    fn wakes_up(&self, id: AyazSymbolId, vocabulary: &AyazVocabulary) -> Vec<AyazError> {
        use AyazKeyword::{Flawless, Trigger, Until, Wait};
        let [flawless, trigger, until, wait] =
            [Flawless, Trigger, Until, Wait].map(|word| vocabulary.spelling_of(word));
        let starts = self.scripts.get(&id).into_iter().flat_map(|own| &own.starts);
        let starts = starts.filter(|start| {
            self.scripts.get(&start.script).is_some_and(|own| own.trigger.is_some())
        });
        let mistakes = starts.map(|start| {
            let name = self.name_of(start.script);
            start.name.place.error(ayaz_message!(3075; "'{name}' wakes up by itself, because it \
                has a '{trigger}'. Take that away to start it here, or wait until it has ended: \
                {wait} {until} {name} {flawless}"; name, trigger, wait, until, flawless))
        });
        mistakes.collect()
    }

    /// Scripts that start each other in a circle. The last one of them starts the first one again.
    fn comes_back(&self, circle: &[AyazSymbolId]) -> Option<AyazError> {
        let (first, last) = (*circle.first()?, circle.last()?);
        let start = self.scripts.get(last)?.starts.iter().find(|own| own.script == first)?;
        let names: Vec<_> = circle.iter().map(|&id| self.name_of(id)).collect();
        Some(
            start.name.place.error(ayaz_message!(3076; "'{name}' comes back to itself, by way of \
            {way}."; name = self.name_of(first), way = names.join(", "))),
        )
    }
}
