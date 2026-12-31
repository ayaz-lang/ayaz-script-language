use crate::{
    AyazBoundAction, AyazBoundBlock, AyazBoundCall, AyazBoundCondition, AyazBoundStatement,
    AyazSymbolId,
};
use ayaz_parser::AyazOrder;

/// Once for each of many things.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazBoundEach {
    /// Which of the `locals` of the script stands for the one whose turn it is.
    pub local: usize,
    /// Where they come from.
    pub source: AyazBoundMany,
    /// What is done for every one of them.
    pub inside: AyazBoundBlock,
}

/// One of many, to whom something has happened that wakes a script up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazBoundAbout {
    /// Where they come from.
    pub source: AyazBoundMany,
    /// Whether he is handed over to the script. Then it runs once for each of them.
    pub is_passed: bool,
}

/// Many things.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AyazBoundMany {
    /// All that somebody has.
    Things(AyazBoundCall),
    /// Those that a `measure many` chooses.
    Choice(AyazSymbolId),
}

/// Whom a `measure many` chooses, with all names found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazBoundChoice {
    /// Whose they are.
    pub source: AyazBoundCall,
    /// Which of them count.
    pub filter: Option<AyazBoundCondition>,
    /// By which number of theirs they are put in order.
    pub order: Option<(AyazOrder, AyazBoundCall)>,
    /// How many of them count at most.
    pub limit: Option<u32>,
}

impl AyazBoundEach {
    /// Everybody whose things are gone through in these lines, and in those that stand in them.
    pub(crate) fn sources_in<'a>(
        block: &'a [AyazBoundStatement],
        found: &mut Vec<&'a AyazBoundCall>,
    ) {
        for AyazBoundStatement { action, .. } in block {
            if let AyazBoundAction::Each(own) = action
                && let AyazBoundMany::Things(call) = &own.source
            {
                found.push(call);
            }
            action.blocks().into_iter().for_each(|inside| Self::sources_in(inside, found));
        }
    }
}
