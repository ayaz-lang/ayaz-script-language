use crate::{AyazBoundCall, AyazBoundValue, AyazSymbolId};
use ayaz_parser::{AyazComparison, AyazResult};

/// A condition in which every name is found. The literature calls it bound: `door` is no word any
/// more, it is this one door.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AyazBoundCondition {
    /// The opposite.
    Not(Box<AyazBoundCondition>),
    /// All of them.
    All(Vec<AyazBoundCondition>),
    /// One of them is enough.
    Any(Vec<AyazBoundCondition>),
    /// One of the two, and not both.
    One(Box<[AyazBoundCondition; 2]>),
    /// Two numbers or two times.
    Compare(AyazBoundValue, AyazComparison, AyazBoundValue),
    /// A script is over, and went so.
    Ends(AyazSymbolId, Vec<AyazResult>),
    /// Something happens.
    Happens(AyazBoundCall),
    /// Somebody is asked, and answers with yes or no.
    Asks(AyazBoundCall),
    /// A value that is yes or no.
    Value(AyazBoundValue),
}

impl AyazBoundCondition {
    /// Everything that is worked out or asked for it.
    pub fn values(&self) -> Vec<&AyazBoundValue> {
        match self {
            Self::Not(inside) => inside.values(),
            Self::All(all) | Self::Any(all) => Self::values_of(all),
            Self::One(both) => Self::values_of(both.as_slice()),
            Self::Compare(left, _, right) => vec![left, right],
            Self::Value(value) => vec![value],
            Self::Ends(..) | Self::Happens(_) | Self::Asks(_) => Vec::new(),
        }
    }

    /// The same for several.
    fn values_of(all: &[Self]) -> Vec<&AyazBoundValue> {
        all.iter().flat_map(Self::values).collect()
    }
}
