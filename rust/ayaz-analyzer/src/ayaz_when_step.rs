use crate::{AyazBinder, AyazBoundWhen, AyazModel, AyazOfferId, AyazOfferKind, AyazSymbolId};
use ayaz_lexer::{AyazError, AyazVocabulary, ayaz_message};
use ayaz_parser::{AyazProject, AyazSuggestion, AyazWhen};

/// The fourth step: what stands behind `when` in a type. For that everybody has to have said
/// already what he can do.
pub struct AyazWhenStep;

impl AyazWhenStep {
    /// Goes through all commands and events that have a `when`.
    pub fn run(
        model: &mut AyazModel,
        _: &AyazProject,
        vocabulary: &AyazVocabulary,
    ) -> Vec<AyazError> {
        let mut mistakes = Vec::new();
        for (id, owner, page, when) in model.all_when() {
            let is_event = model.offer(id).is_some_and(|own| own.kind == AyazOfferKind::Event);
            let mut binder = AyazBinder::new(model, vocabulary, page).with_own(owner);
            match binder.bind_when(&when, is_event) {
                Ok(bound) => {
                    model.whens.insert(id, bound);
                }
                Err(mistake) => mistakes.push(mistake),
            }
        }
        mistakes
    }
}

impl AyazModel {
    /// Every offer with a condition, whose it is, and on which page it stands.
    fn all_when(&self) -> Vec<(AyazOfferId, AyazSymbolId, usize, AyazWhen)> {
        let all = self.symbols().flat_map(|(owner, symbol)| {
            let offers = self.offers_of(owner);
            offers.into_iter().map(move |(_, offer)| (offer, owner, symbol.page))
        });
        let all = all
            .filter_map(|(id, owner, page)| Some((id, owner, page, self.offer(id)?.when.clone()?)));
        all.collect()
    }
}

impl AyazBinder<'_> {
    /// Finds the names behind `when`. An event may follow from a command.
    pub fn bind_when(
        &mut self,
        when: &AyazWhen,
        is_event: bool,
    ) -> Result<AyazBoundWhen, AyazError> {
        let after = match &when.after {
            Some((name, results)) => {
                let own = self.own.unwrap_or(AyazSymbolId(usize::MAX));
                let kind = self.model.name_of(own).to_string();
                let Some(offer) = self.model.offer_of(own, &name.text) else {
                    let line = self.model.line_of(own);
                    let known: Vec<_> =
                        line.iter().flat_map(|&up| self.model.offers_of(up)).collect();
                    let known = known.iter().map(|(own, _)| own.as_str());
                    let near = AyazSuggestion::near(&name.text, known);
                    return Err(name.place.error(ayaz_message!(2036; "'{kind}' has no \
                        '{name}'.{near}"; kind, name, near => near)));
                };
                let found = self.model.offer(offer).map(|own| own.kind);
                if !is_event || found != Some(AyazOfferKind::Order) {
                    return Err(name.place.error(ayaz_message!(2068; "How it went stands only \
                        behind a command, and '{kind}.{name}' is none."; kind, name)));
                }
                let mut results = results.clone();
                results.sort();
                Some((offer, results))
            }
            None => None,
        };
        let condition = when.condition.as_ref().map(|own| self.bind_condition(own)).transpose()?;
        Ok(AyazBoundWhen { after, condition })
    }
}
