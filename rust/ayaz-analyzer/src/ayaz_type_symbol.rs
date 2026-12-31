use crate::{AyazOfferId, AyazSymbolId};
use std::collections::HashMap;

/// What a type is and what it can do, as soon as its names are found. A thing has only a type.
#[derive(Debug, Clone, Default)]
pub struct AyazTypeSymbol {
    /// Of a type: the one that it is, too. Of a thing: its type.
    pub kind: Option<AyazSymbolId>,
    /// The traits that stand in the type itself.
    pub traits: Vec<AyazSymbolId>,
    /// What one can say to it, and what can happen to it, by the names. Here stands only what it
    /// says itself; `AyazModel::offer` knows the rest.
    pub offers: HashMap<String, AyazOfferId>,
}
