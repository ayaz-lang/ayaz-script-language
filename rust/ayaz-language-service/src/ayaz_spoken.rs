use crate::{AyazMeaningId, AyazMeaningKind};
use ayaz_lexer::AyazPlace;

/// One word on a page that means something.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazSpoken {
    /// Where it stands.
    pub place: AyazPlace,
    /// How long it is, counted as editors count it.
    pub length: usize,
    /// What sort of word it is.
    pub kind: AyazMeaningKind,
    /// Whether it gets its name here.
    pub is_declaration: bool,
    /// What it stands for. A word that comes with the language has none.
    pub meaning: Option<AyazMeaningId>,
}
