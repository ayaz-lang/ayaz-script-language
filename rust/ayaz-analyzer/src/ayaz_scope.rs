use crate::AyazSymbolId;
use ayaz_lexer::AyazPlace;
use ayaz_parser::AyazAddress;
use std::collections::{HashMap, HashSet};

/// Which names one page sees: all of its own package, and those that it brings with `use`. The
/// literature calls it a scope.
#[derive(Debug, Clone, Default)]
pub struct AyazScope {
    /// The package of the page.
    pub package: Option<AyazAddress>,
    /// Whom each name means here.
    names: HashMap<String, AyazSymbolId>,
    /// The same in the order in which they came, so that a guess is always the same one.
    order: Vec<AyazSymbolId>,
    /// What comes from elsewhere, and where its `use` stands.
    pub uses: Vec<(String, AyazPlace)>,
    /// Those of them that somebody on this page speaks of.
    pub used: HashSet<String>,
}

impl AyazScope {
    /// Sees nothing yet.
    pub fn new(package: Option<AyazAddress>) -> Self {
        Self { package, ..Self::default() }
    }

    /// Adds a name. If it is there already, nothing changes, and the one who has it comes back.
    pub fn add(&mut self, name: &str, symbol: AyazSymbolId) -> Option<AyazSymbolId> {
        if let Some(&there) = self.names.get(name) {
            return Some(there);
        }
        self.names.insert(name.to_string(), symbol);
        self.order.push(symbol);
        None
    }

    /// Whom this name means here.
    pub fn get(&self, name: &str) -> Option<AyazSymbolId> {
        self.names.get(name).copied()
    }

    /// All that it sees, in the order in which they came.
    pub fn all(&self) -> &[AyazSymbolId] {
        &self.order
    }

    /// Whether the name comes from elsewhere.
    pub fn brings(&self, name: &str) -> bool {
        self.uses.iter().any(|(own, _)| own == name)
    }
}
