use crate::AyazMeaningKind;

/// Something that may be written at a place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazProposal {
    /// What stands in the list.
    pub label: String,
    /// What is written when somebody takes it. At `$1`, `$2` and so on one goes on writing, and at
    /// last at `$0`.
    pub text: String,
    /// What sort of word it is.
    pub kind: AyazMeaningKind,
    /// A few words about it.
    pub detail: String,
    /// The line that has to stand at the top of the page for it, if one is missing there.
    pub needs: Option<String>,
}
