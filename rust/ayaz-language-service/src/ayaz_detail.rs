use crate::ayaz_writing::AyazWriting;
use crate::{AyazMeaning, AyazMeaningId, AyazMeaningKind, AyazMeant};
use ayaz_analyzer::{AyazOfferId, AyazOfferKind, AyazValueType};
use ayaz_lexer::AyazKeyword;

/// The few words that stand beside a proposal.
impl AyazWriting<'_> {
    /// A few words about somebody.
    pub fn detail(&self, meaning: &AyazMeaning, id: AyazMeaningId) -> String {
        let model = &self.service.model;
        let short = |kind: AyazValueType| match kind {
            AyazValueType::Basic(basic) => self.basic(basic).to_string(),
            AyazValueType::Thing(id) => model.name_of(id).to_string(),
        };
        match meaning.meant {
            AyazMeant::Offer(id) => self.detail_of_offer(id, &short),
            AyazMeant::Start(script) => script.map(|id| model.name_of(id)).unwrap_or("").into(),
            _ if self.is(
                id,
                &[AyazMeaningKind::Type, AyazMeaningKind::Trait, AyazMeaningKind::Script],
            ) =>
            {
                meaning.package.clone()
            }
            _ => {
                let kind = self.service.type_of(id).map(AyazValueType::Thing);
                let kind = kind.or(self.value_of(id).map(AyazValueType::Basic));
                kind.map(short).unwrap_or_default()
            }
        }
    }

    /// A function or an event as it stands in its type.
    fn detail_of_offer(&self, id: AyazOfferId, short: &dyn Fn(AyazValueType) -> String) -> String {
        let Some(own) = self.service.model.offer(id) else { return String::new() };
        let function = self.word(AyazKeyword::Function);
        let when = own.when.as_ref().map(|when| when.to_text(&self.service.vocabulary));
        let when = when.map(|when| format!(" {} {when}", self.word(AyazKeyword::When)));
        let when = when.unwrap_or_default();
        let front = match own.kind {
            AyazOfferKind::Event => {
                return format!("{} {}{when}", self.word(AyazKeyword::Event), own.name);
            }
            AyazOfferKind::Order => function.to_string(),
            AyazOfferKind::Question(basic) => format!("{function} {}", self.basic(basic)),
            AyazOfferKind::Many(kind) => {
                let many = self.word(AyazKeyword::Many);
                format!("{function} {many} {}", short(AyazValueType::Thing(kind)))
            }
        };
        let takes: Vec<_> = own.takes.iter().map(|kind| short(*kind)).collect();
        format!("{front} {}({}){when}", own.name, takes.join(", "))
    }
}
