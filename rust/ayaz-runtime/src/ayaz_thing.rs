use ayaz_analyzer::{AyazOfferId, AyazSymbolId};
use ayaz_parser::AyazResult;
use std::sync::Arc;

/// Somebody or something of whom the host speaks.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AyazThing {
    /// It stands on a page, behind `def`.
    Symbol(AyazSymbolId),
    /// It came while everything runs, such as the seventh guard. Only the host knows its name.
    Named(Arc<str>),
}

/// One line that can stand in the notebook: who, what, and about whom. `door.is_near(gate)`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AyazFact {
    /// To whom it belongs.
    pub owner: AyazThing,
    /// The question that is answered, or the event that happens.
    pub offer: AyazOfferId,
    /// About whom.
    pub about: Vec<AyazThing>,
}

/// Something on which a condition or a measure hangs. When it changes, whoever hangs on it looks
/// again, and all the others sleep on.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AyazKey {
    /// One line of the notebook, or something that happens.
    Fact(AyazFact),
    /// All answers to one question, whoever gives them. A query asks so.
    Offer(AyazOfferId),
    /// The value of a measure.
    Measure(AyazSymbolId),
    /// A script is over, and went so.
    End(AyazSymbolId, AyazResult),
}
