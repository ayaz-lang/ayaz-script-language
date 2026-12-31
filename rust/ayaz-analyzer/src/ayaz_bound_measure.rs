use crate::{AyazBoundCall, AyazBoundCondition, AyazBoundName, AyazBoundValue, AyazSymbolId};
use ayaz_lexer::{AyazMath, AyazNumber};
use ayaz_parser::{AyazOperation, AyazOrder};

/// How a measure is worked out, with all names found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AyazBoundMeasure {
    /// Out of others.
    Calculation(AyazBoundCalculation),
    /// By going through many.
    Query(Box<AyazBoundQuery>),
}

/// A calculation as a tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AyazBoundCalculation {
    /// One value.
    Value(AyazBoundValue),
    /// Several, and what is done with them.
    Join(AyazOperation, Vec<AyazBoundCalculation>),
}

/// A query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazBoundQuery {
    /// What it goes through.
    pub source: AyazBoundSource,
    /// Which of them count.
    pub filter: Option<AyazBoundCondition>,
    /// How they are put in order.
    pub order: Option<AyazOrder>,
    /// How many count at most.
    pub limit: Option<u32>,
    /// What is said about them.
    pub what: AyazMath,
}

/// What a query goes through.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AyazBoundSource {
    /// All that somebody has.
    Things(AyazBoundCall),
    /// Numbers from one to another, and how far it is from each to the next.
    Range(AyazBoundValue, AyazBoundValue, AyazNumber),
}

impl AyazBoundMeasure {
    /// Every value that is needed to work it out.
    pub fn values(&self) -> Vec<&AyazBoundValue> {
        let query = match self {
            Self::Calculation(calculation) => return calculation.values(),
            Self::Query(query) => query,
        };
        let filter = query.filter.iter().flat_map(AyazBoundCondition::values);
        match &query.source {
            AyazBoundSource::Things(_) => filter.collect(),
            AyazBoundSource::Range(from, to, _) => [from, to].into_iter().chain(filter).collect(),
        }
    }
}

impl AyazBoundMeasure {
    /// Whose things it goes through, if it does.
    pub fn source(&self) -> Option<&AyazBoundCall> {
        let Self::Query(query) = self else { return None };
        match &query.source {
            AyazBoundSource::Things(call) => Some(call),
            AyazBoundSource::Range(..) => None,
        }
    }

    /// Everybody by whom something is divided here.
    pub fn divisors(&self) -> Vec<AyazSymbolId> {
        match self {
            Self::Calculation(own) => own.divisors(),
            Self::Query(_) => Vec::new(),
        }
    }
}

impl AyazBoundCalculation {
    /// Everybody by whom something is divided here.
    fn divisors(&self) -> Vec<AyazSymbolId> {
        let Self::Join(operation, parts) = self else { return Vec::new() };
        let inside = parts.iter().flat_map(Self::divisors);
        let own = parts.iter().skip(1).filter_map(|part| match part {
            Self::Value(AyazBoundValue::Name(AyazBoundName::Symbol(id))) => Some(*id),
            _ => None,
        });
        inside.chain(own.filter(|_| operation.shares())).collect()
    }

    /// Every value in it.
    pub fn values(&self) -> Vec<&AyazBoundValue> {
        match self {
            Self::Value(value) => vec![value],
            Self::Join(_, parts) => parts.iter().flat_map(Self::values).collect(),
        }
    }
}
