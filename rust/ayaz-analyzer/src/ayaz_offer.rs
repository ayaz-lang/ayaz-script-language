use crate::{AyazSymbolId, AyazValueType};
use ayaz_lexer::AyazBasic;
use ayaz_parser::{AyazName, AyazWhen};

/// Says which offer is meant, as `AyazSymbolId` does for a symbol.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AyazOfferId(pub(crate) usize);

/// Something that a type offers: a command, a question or an event. There is always somebody to
/// whom it belongs.
#[derive(Debug, Clone)]
pub struct AyazOffer {
    /// The type that says so.
    pub owner: AyazSymbolId,
    /// How it is called.
    pub name: AyazName,
    /// What it is.
    pub kind: AyazOfferKind,
    /// What it takes, in the order in which it is given.
    pub takes: Vec<AyazValueType>,
    /// What the host may tell of while a command is carried out.
    pub tells: Vec<AyazName>,
    /// Under which condition it can be said, or from what it follows.
    pub when: Option<AyazWhen>,
    /// Two traits of one type may ask for the same. Then it is only one, and this is the one that
    /// counts.
    pub same: Option<AyazOfferId>,
    /// Whether anybody speaks of it.
    pub is_used: bool,
}

/// What an offer is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AyazOfferKind {
    /// Something that the host does: `fun open()`
    Order,
    /// It is answered with yes or no, with a number or with a time: `fun Bool is_open()`
    Question(AyazBasic),
    /// It is answered with many things of a type: `fun many Lamp lamps()`
    Many(AyazSymbolId),
    /// Something that happens: `event knocked`
    Event,
}
