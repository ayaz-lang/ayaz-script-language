use crate::{AyazBoundCondition, AyazOfferId};
use ayaz_parser::AyazResult;

/// What stands behind `when`, with all names found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazBoundWhen {
    /// The command from which an event follows, and how it has to have gone.
    pub after: Option<(AyazOfferId, Vec<AyazResult>)>,
    /// What has to be so.
    pub condition: Option<AyazBoundCondition>,
}
