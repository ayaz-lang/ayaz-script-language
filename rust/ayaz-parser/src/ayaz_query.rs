use crate::{AyazCondition, AyazName, AyazSource};
use ayaz_lexer::{AyazMath, AyazPlace};

/// A measure that goes through many things or numbers, and says one thing about them:
///
/// ```text
/// measure Number hungry_count
///    select x                  each of them is called x here
///    from yard.guest()         these are they
///    where x.is_hungry()       only those for whom this is so
///    do count(x)               how many there are
/// end measure
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazQuery {
    /// What each of them is called inside of the query.
    pub subject: AyazName,
    /// Where they come from.
    pub source: AyazSource,
    /// Which of them count. Without it all do.
    pub filter: Option<AyazCondition>,
    /// How they are put in order, if they are.
    pub order: Option<(AyazOrder, AyazPlace)>,
    /// How many of them count at most.
    pub limit: Option<u32>,
    /// What is said about them, and where it stands.
    pub what: (AyazMath, AyazPlace),
}

/// In which order numbers stand before some of them are taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AyazOrder {
    /// The smallest first.
    Up,
    /// The biggest first.
    Down,
}
