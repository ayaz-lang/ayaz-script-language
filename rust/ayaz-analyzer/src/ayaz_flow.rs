use ayaz_parser::{AyazAction, AyazBranch, AyazStatement};

/// Which ways lead through a script. Here nobody asks what a name means, only where one comes by.
/// The literature calls it control flow.
pub struct AyazFlow;

impl AyazFlow {
    /// Whether nobody comes out below: it ends in a `repeat` for ever, on every way.
    pub fn is_endless(all: &[AyazStatement]) -> bool {
        match all.last().map(|last| &last.action) {
            Some(AyazAction::Repeat(own)) => own.turns.is_none() && own.until.is_none(),
            Some(AyazAction::If(branches, otherwise)) => {
                Self::on_every_way(branches, otherwise, Self::is_endless)
            }
            _ => false,
        }
    }

    /// Whether everybody who goes through here has to wait at least once.
    pub fn rests(all: &[AyazStatement]) -> bool {
        use AyazAction::*;
        all.iter().any(|one| match &one.action {
            WaitTime(_)
            | WaitUntil(_)
            | AwaitCall { .. }
            | AwaitScript { .. }
            | AwaitTask { .. } => true,
            If(branches, otherwise) => Self::on_every_way(branches, otherwise, Self::rests),
            // What is inside of another `repeat` may be left out, unless that one has no end.
            Repeat(own) => own.turns.is_none() && own.until.is_none(),
            // Maybe there is nobody to go through.
            Call(_) | Task(_) | On(_) | Each(_) => false,
        })
    }

    /// Whether it is so in every branch, and also when none of the questions is so.
    fn on_every_way(
        branches: &[AyazBranch],
        otherwise: &[AyazStatement],
        is_so: fn(&[AyazStatement]) -> bool,
    ) -> bool {
        branches.iter().all(|branch| is_so(&branch.inside)) && is_so(otherwise)
    }
}
