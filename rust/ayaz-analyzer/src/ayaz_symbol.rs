use crate::{AyazDeclaration, AyazTypeSymbol};
use ayaz_lexer::{AyazMessage, ayaz_message};
use ayaz_parser::{AyazAddress, AyazName};

/// Says which symbol is meant, as a number on a coat in the cloakroom. Whoever has it finds the
/// symbol in the `AyazModel`, and holds nothing in his hands meanwhile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AyazSymbolId(pub(crate) usize);

/// Somebody or something that has a name: a type, a thing, a value or a script. The literature
/// calls it a symbol.
///
/// Inside of a package one name is one symbol. Elsewhere there may be another one of the same name:
/// what tells them apart is the whole address.
#[derive(Debug, Clone)]
pub struct AyazSymbol {
    /// The package where it is at home. What stands in `main.ayaz` has none.
    pub package: Option<AyazAddress>,
    /// On which page it stands, counted from the front of the house.
    pub page: usize,
    /// What it was declared as.
    pub declaration: AyazDeclaration,
    /// Of a type: what it is and what it can do. Of a thing: which type it has.
    pub own: AyazTypeSymbol,
    /// Whether anybody speaks of it. What nobody needs can go.
    pub is_used: bool,
}

impl AyazSymbol {
    /// How it is called on its own page.
    pub fn name(&self) -> &AyazName {
        self.declaration.name()
    }

    /// Its name for the whole world: `@hunting.@weapon.bow`.
    pub fn address(&self) -> String {
        match &self.package {
            Some(package) => format!("{package}.{}", self.name()),
            None => self.name().text.clone(),
        }
    }

    /// Whether a page sees it without any `use`, when it lies in the same package.
    pub fn is_open_to(&self, page: usize) -> bool {
        !self.declaration.is_secret() || self.page == page
    }

    /// What to say to somebody who wants a secret of another page.
    pub fn is_secret(&self) -> AyazMessage {
        let package = self.package.as_ref().map(ToString::to_string).unwrap_or_default();
        ayaz_message!(2062; "'{name}' is a secret of its page in {package}. Only that page may \
            use it."; name = self.name(), package)
    }
}
