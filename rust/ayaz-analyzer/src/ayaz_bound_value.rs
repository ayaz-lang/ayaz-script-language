use crate::{AyazOfferId, AyazSymbolId};
use ayaz_lexer::AyazNumber;

/// Whom or what a name means, as soon as it is found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AyazBoundName {
    /// Somebody in the project.
    Symbol(AyazSymbolId),
    /// In a query: each of those that it goes through, one after the other.
    Subject,
    /// Behind `when`: the one whose type it is.
    Own,
    /// In a script: something that it was given, or that another script has handed on to it. The
    /// number says which of `AyazBoundScript::locals`.
    Local(usize),
}

/// Somebody, and what is said to him, with all names found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazBoundCall {
    /// To whom it is said.
    pub owner: AyazBoundName,
    /// What is said.
    pub offer: AyazOfferId,
    /// What is handed over.
    pub given: Vec<AyazBoundName>,
}

/// A number, a time, or a yes or no: written there, with a name, or known to somebody.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AyazBoundValue {
    /// It is written there.
    Number(AyazNumber),
    /// A `const`, a `measure`, or the number at which a query is.
    Name(AyazBoundName),
    /// Somebody has to be asked.
    Call(AyazBoundCall),
}
