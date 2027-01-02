use crate::ayaz_module_circle::AyazModuleCircle;
use crate::{AyazDeclaration, AyazModel, AyazScope};
use ayaz_lexer::{AyazError, AyazKeyword, AyazMessage, AyazVocabulary, ayaz_message};
use ayaz_parser::{AyazAddress, AyazPage, AyazProject, AyazSuggestion, AyazUse};

/// The first step: who is there, and who sees whom.
pub struct AyazNameStep<'a> {
    /// What is written down.
    model: &'a mut AyazModel,
    /// How the words of the language are written here.
    vocabulary: &'a AyazVocabulary,
    /// What was found to be wrong.
    mistakes: Vec<AyazError>,
}

impl<'a> AyazNameStep<'a> {
    /// Declares every name, and tells every page what it sees.
    pub fn run(
        model: &'a mut AyazModel,
        project: &AyazProject,
        vocabulary: &'a AyazVocabulary,
    ) -> Vec<AyazError> {
        let mut own = Self { model, vocabulary, mistakes: Vec::new() };
        let pages: Vec<_> = project.pages().collect();
        for (number, page) in pages.iter().enumerate() {
            own.declare(number, page);
        }
        let is_clean = own.mistakes.is_empty();
        for (number, page) in pages.iter().enumerate() {
            let scope = own.scope_of(number, page);
            own.model.scopes.push(scope);
        }
        own.mistakes.extend(AyazModuleCircle::find(&pages));
        // When two have the same name, nobody knows whom the others mean.
        if !is_clean {
            own.mistakes.retain(|mistake| mistake.message.ends_with(Self::ANOTHER_NAME));
        }
        own.mistakes
    }

    /// What to say when a name is taken.
    const ANOTHER_NAME: &'static str = "One name is one thing, so give one of them another name.";

    /// Writes down everything that stands on a page.
    fn declare(&mut self, number: usize, page: &AyazPage) {
        let package = page.address.as_ref();
        self.model.add_package(package);
        for declaration in AyazDeclaration::all_of(page) {
            let name = declaration.name().clone();
            if !self.model.declare(package, number, declaration) {
                let message = ayaz_message!(2049; "'{name}' is declared already. {advice}"; name,
                    advice => Self::ANOTHER_NAME);
                self.mistakes.push(name.place.error(message));
            }
        }
    }

    /// What a page sees: its own package without the secrets of the other pages, and what it brings
    /// with `use`.
    fn scope_of(&mut self, number: usize, page: &AyazPage) -> AyazScope {
        let package = page.address.as_ref();
        let mut scope = AyazScope::new(page.address.clone());
        let own = self.model.package(package).map(AyazScope::all).unwrap_or_default();
        for &id in own {
            if let Some(symbol) = self.model.symbol(id).filter(|own| own.is_open_to(number)) {
                scope.add(&symbol.name().text, id);
            }
        }
        for wish in &page.uses {
            if let Err(message) = self.bring(wish, &mut scope) {
                self.mistakes.push(wish.place.error(message));
            }
        }
        scope
    }

    /// One `use`: brings a name into the scope, or says why it cannot.
    fn bring(&self, wish: &AyazUse, scope: &mut AyazScope) -> Result<(), AyazMessage> {
        let (address, name) = (&wish.address, &wish.name);
        let word = self.vocabulary.spelling_of(AyazKeyword::Use);
        let found = self.model.package(Some(address)).and_then(|names| names.get(name));
        let mut below = address.clone();
        below.folders.push(name.clone());
        if found.is_none() && self.model.package(Some(&below)).is_some() {
            return Err(
                ayaz_message!(2050; "{below} is a package. Say what is wanted of it, one name in \
                    one line."; below),
            );
        }
        if scope.package.as_ref() == Some(address) {
            return Err(
                ayaz_message!(2051; "'{name}' stands in the same package; it is there without \
                    '{word}'."; name, word),
            );
        }
        let Some((id, symbol)) = found.and_then(|id| Some((id, self.model.symbol(id)?))) else {
            return Err(self.not_there(address, name));
        };
        if symbol.declaration.is_secret() {
            return Err(symbol.is_secret());
        }
        match scope.add(name, id) {
            Some(other) if other == id => {
                return Err(ayaz_message!(2052; "'{name}' is used already."; name));
            }
            Some(other) => {
                let other = self.model.symbol(other).map(|own| own.address()).unwrap_or_default();
                return Err(
                    ayaz_message!(2053; "There is a '{name}' here already, {other}. One name is \
                        one thing."; name, other),
                );
            }
            None => scope.uses.push((name.clone(), wish.place.clone())),
        }
        Ok(())
    }

    /// There is no such name in the package, or not even the package.
    fn not_there(&self, address: &AyazAddress, name: &str) -> AyazMessage {
        let Some(there) = self.model.package(Some(address)) else {
            let known: Vec<_> = self.model.packages().map(ToString::to_string).collect();
            let known = known.iter().map(String::as_str);
            let near = AyazSuggestion::near(&address.to_string(), known);
            return ayaz_message!(2054; "There is no package {address}.{near}"; address,
                near => near);
        };
        let known = there.all().iter().filter_map(|&id| self.model.symbol(id));
        let known = known.filter(|symbol| !symbol.declaration.is_secret());
        let near = AyazSuggestion::near(name, known.map(|own| own.name().text.as_str()));
        ayaz_message!(2055; "{address} has no '{name}'.{near}"; address, name, near => near)
    }
}
