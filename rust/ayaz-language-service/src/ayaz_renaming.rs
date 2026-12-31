use crate::{AyazLanguageService, AyazMeaning, AyazMeaningId, AyazMeaningKind, AyazMeant};
use ayaz_analyzer::AyazSymbolId;
use ayaz_lexer::AyazAlphabet;

/// Gives something another name.
impl AyazLanguageService {
    /// Why it cannot have this name. Nothing comes back when it can; then the name is changed at
    /// every place of `AyazLanguageService::all_of`.
    pub fn why_not(&self, id: AyazMeaningId, name: &str) -> Option<String> {
        let meaning = self.meaning(id)?;
        if self.vocabulary.keyword_of(name).is_some() {
            return Some(format!("'{name}' is a keyword."));
        }
        if self.vocabulary.basic_of(name).is_some() {
            return Some(format!("'{name}' comes with the language."));
        }
        if let Some(why) = Self::is_wrong(meaning.kind, name) {
            return Some(why.to_string());
        }
        match meaning.meant {
            AyazMeant::Told(offer) => {
                let own = self.model.offer(offer)?;
                let is_taken = own.tells.iter().any(|tell| tell.text == name);
                is_taken.then(|| format!("'{}' tells of '{name}' already.", own.name))
            }
            AyazMeant::Offer(offer) => {
                // Everybody who has it would have two with one name.
                let types =
                    self.model.symbols().filter(|(_, own)| own.declaration.as_type().is_some());
                let has_it = |id: AyazSymbolId| {
                    let all = self.model.line_of(id).into_iter();
                    let mut all = all.flat_map(|up| self.model.offers_of(up));
                    all.any(|(_, own)| self.model.root(own) == offer)
                };
                let mut types = types.map(|(id, _)| id).filter(|id| has_it(*id));
                let is_taken = types.any(|id| self.model.offer_of(id, name).is_some());
                is_taken.then(|| format!("There is a '{name}' already."))
            }
            _ => self
                .is_taken(id, name)
                .then(|| format!("There is a '{name}' already. One name is one thing.")),
        }
    }

    /// How a name is written.
    fn is_wrong(kind: AyazMeaningKind, name: &str) -> Option<&'static str> {
        let is_big = matches!(
            kind,
            AyazMeaningKind::Type | AyazMeaningKind::Trait | AyazMeaningKind::Script
        );
        let is_clean = !AyazAlphabet::is_mixed(name);
        // An alphabet without big letters needs a sign between two words.
        let has_big = name.starts_with(AyazAlphabet::is_big);
        let is_inside = |sign| AyazAlphabet::is_inside(sign) || sign == '_' && !has_big;
        let is_small = |sign| AyazAlphabet::is_inside_small(sign) || sign == '_';
        if is_big {
            let is_right = name.starts_with(AyazAlphabet::begins_type) && is_clean;
            return (!is_right || !name.chars().all(is_inside)).then_some(
                "A type or a script is written in one piece and starts with a big letter, such as \
                 OldGiant.",
            );
        }
        let is_right = name.starts_with(AyazAlphabet::is_small) && is_clean;
        (!is_right || !name.chars().all(is_small))
            .then_some("A name has small letters and _ only, such as old_giant.")
    }

    /// Whether a page that speaks of it has somebody else with this name.
    fn is_taken(&self, id: AyazMeaningId, name: &str) -> bool {
        let is_local = |own: &AyazMeaning| {
            matches!(own.kind, AyazMeaningKind::Field | AyazMeaningKind::Start)
                || own.kind == AyazMeaningKind::Subject
        };
        let pages = self
            .pages
            .values()
            .filter(|page| page.words.iter().any(|word| word.meaning == Some(id)));
        pages.into_iter().any(|page| {
            let scope = page.number.and_then(|number| self.model.scopes.get(number));
            let declared = page.words.iter().filter(|word| word.is_declaration);
            let mut declared = declared.filter_map(|word| self.meaning(word.meaning?));
            scope.is_some_and(|scope| scope.get(name).is_some())
                || declared.any(|own| own.name == name && is_local(own))
        })
    }
}
