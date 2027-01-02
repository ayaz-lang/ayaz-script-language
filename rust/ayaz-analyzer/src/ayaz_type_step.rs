use crate::{AyazDeclaration, AyazModel, AyazSymbolId};
use ayaz_lexer::{AyazError, AyazKeyword, AyazMessage, AyazVocabulary, ayaz_message};
use ayaz_parser::{AyazName, AyazProject, AyazType};

/// The second step: which type each type extends, and which traits it has. That has to be known
/// before anybody asks what it can do.
pub struct AyazTypeStep<'a> {
    /// What is written down.
    model: &'a mut AyazModel,
    /// How the words of the language are written here.
    vocabulary: &'a AyazVocabulary,
    /// What was found to be wrong.
    mistakes: Vec<AyazError>,
}

impl<'a> AyazTypeStep<'a> {
    /// Finds the names, and looks whether they fit together.
    pub fn run(
        model: &'a mut AyazModel,
        _: &AyazProject,
        vocabulary: &'a AyazVocabulary,
    ) -> Vec<AyazError> {
        let mut own = Self { model, vocabulary, mistakes: Vec::new() };
        let types: Vec<_> = own
            .model
            .symbols()
            .filter_map(|(id, own)| Some((id, own.page, own.declaration.as_type()?.clone())))
            .collect();
        for (id, page, declared) in &types {
            own.find_names(*id, *page, declared);
        }
        let is_clean = own.mistakes.is_empty();
        for (id, _, declared) in &types {
            let found = own.check(*id).err().filter(|_| is_clean);
            own.mistakes.extend(found.map(|message| declared.name.place.error(message)));
        }
        own.mistakes
    }

    /// The names behind `extend` and `trait`.
    fn find_names(&mut self, id: AyazSymbolId, page: usize, declared: &AyazType) {
        if let Some(name) = &declared.extends {
            let found = self.find_type(page, name);
            let kind = self.keep(found);
            if let Some(symbol) = self.model.symbol_mut(id) {
                symbol.own.kind = kind;
            }
        }
        for name in &declared.traits {
            let found = self.find_trait(id, page, name, declared);
            let found = self.keep(found);
            if let Some(symbol) = self.model.symbol_mut(id) {
                symbol.own.traits.extend(found);
            }
        }
    }

    /// Takes what was found, and otherwise writes the mistake down.
    fn keep<T>(&mut self, found: Result<T, AyazError>) -> Option<T> {
        found.map_err(|mistake| self.mistakes.push(mistake)).ok()
    }

    /// The type behind `extend`.
    fn find_type(&mut self, page: usize, name: &AyazName) -> Result<AyazSymbolId, AyazError> {
        let id = self.model.find(page, name, "a type", |own| own.as_type().is_some())?;
        if !self.model.is_trait(id) {
            return Ok(id);
        }
        let word = self.vocabulary.spelling_of(AyazKeyword::Trait);
        Err(name.place.error(ayaz_message!(2063; "'{name}' is a trait. It stands under the type, \
            one step to the right: {word} {name}."; name, word)))
    }

    /// One of the traits below a type. Each stands there once.
    fn find_trait(
        &mut self,
        id: AyazSymbolId,
        page: usize,
        name: &AyazName,
        declared: &AyazType,
    ) -> Result<AyazSymbolId, AyazError> {
        let found = self.model.find(page, name, "a trait", |own| own.as_type().is_some())?;
        if !self.model.is_trait(found) {
            let [kind, extend] = [AyazKeyword::Type, AyazKeyword::Extend]
                .map(|word| self.vocabulary.spelling_of(word));
            return Err(name.place.error(ayaz_message!(2064; "'{name}' is a type, not a trait. \
                Behind the name of the type: {kind} {own} {extend} {name}."; name, kind,
                own = declared.name, extend)));
        }
        let own = self.model.symbol(id);
        if own.is_some_and(|own| own.own.traits.contains(&found)) {
            return Err(name
                .place
                .error(ayaz_message!(3005; "'{word}' stands here twice."; word = name)));
        }
        Ok(found)
    }

    /// Goes up from a type to all that it extends. Nobody may meet himself there, and nobody has a
    /// trait twice.
    fn check(&mut self, id: AyazSymbolId) -> Result<(), AyazMessage> {
        let mut way = vec![id];
        let mut next = self.model.symbol(id).and_then(|own| own.own.kind);
        while let Some(up) = next {
            if way.contains(&up) {
                let names: Vec<_> = way.iter().map(|&id| self.model.name_of(id)).collect();
                let message = ayaz_message!(2065; "'{name}' extends itself, by way of {way}.";
                    name = self.model.name_of(id), way = names.join(", "));
                // It has no end when one goes up, so that way is cut.
                if let Some(symbol) = self.model.symbol_mut(id) {
                    symbol.own.kind = None;
                }
                return Err(message);
            }
            way.push(up);
            next = self.model.symbol(up).and_then(|own| own.own.kind);
        }
        let traits = |id: AyazSymbolId| self.model.symbol(id).map(|own| own.own.traits.as_slice());
        for own in traits(id).unwrap_or_default() {
            let has = |up: &&AyazSymbolId| traits(**up).is_some_and(|all| all.contains(own));
            if let Some(&up) = way.iter().skip(1).find(has) {
                return Err(ayaz_message!(2066; "'{kind}' has the trait '{name}' already, from \
                        '{other}'."; kind = self.model.name_of(id),
                        name = self.model.name_of(*own), other = self.model.name_of(up)));
            }
        }
        Ok(())
    }
}

impl AyazModel {
    /// Whether it is a trait.
    pub fn is_trait(&self, id: AyazSymbolId) -> bool {
        let declared = self.symbol(id).map(|symbol| &symbol.declaration);
        matches!(declared, Some(AyazDeclaration::Type(own)) if own.is_trait)
    }

    /// How it is called on its own page.
    pub fn name_of(&self, id: AyazSymbolId) -> &str {
        self.symbol(id).map(|symbol| symbol.name().text.as_str()).unwrap_or_default()
    }
}
