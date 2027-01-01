use crate::AyazRuntime;
use crate::ayaz_gate::AyazGate;
use crate::ayaz_sight::AyazSight;
use ayaz_analyzer::{AyazBoundAction, AyazBoundBranch, AyazBoundStatement, AyazSymbolId};
use ayaz_lexer::AyazPlace;
use ayaz_parser::{AyazAction, AyazBranch, AyazStatement};

/// How the question of an `if` or an `else if` stands now, for whoever draws it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazQuestioned {
    /// The whole address of the script.
    pub script: String,
    /// The number of the run. A script that does not run has none, and then its own names stand for
    /// nobody.
    pub run: Option<u64>,
    /// Where the question stands.
    pub place: AyazPlace,
    /// Out of what it is made, and what comes out of each part. Each has one stand.
    pub gate: AyazGate,
}

impl AyazRuntime {
    /// The question of every `if`, as it stands now: once for each run of its script, or once when
    /// it does not run.
    pub fn questions(&self) -> Vec<AyazQuestioned> {
        let mut all = Vec::new();
        for id in &self.tree.scripts {
            let runs = self.runs.iter().filter(|(_, run)| run.script == *id);
            let mut runs: Vec<_> = runs.map(|(number, _)| Some(*number)).collect();
            if runs.is_empty() {
                runs.push(None);
            }
            runs.into_iter().for_each(|run| all.extend(self.questions_of(*id, run)));
        }
        all
    }

    /// Those of one script.
    fn questions_of(&self, id: AyazSymbolId, run: Option<u64>) -> Vec<AyazQuestioned> {
        let (Some(script), Some(symbol)) = (self.model.scripts.get(&id), self.model.symbol(id))
        else {
            return Vec::new();
        };
        let Some(own) = symbol.declaration.as_script() else { return Vec::new() };
        let sight = run.map_or_else(|| AyazSight::new(self), |run| self.sight_of(run));
        let mut both = Vec::new();
        Self::branches(&own.work, &script.work, &mut both);
        Self::branches(&own.finally, &script.finally, &mut both);
        let question = |(written, (place, meant, _)): (&AyazBranch, &AyazBoundBranch)| {
            let gate = sight.wire(&written.condition, meant, &[sight]);
            AyazQuestioned { script: symbol.address(), run, place: place.clone(), gate }
        };
        both.into_iter().map(question).collect()
    }

    /// Every question in these lines, as it is written and with all names found. The two blocks say
    /// the same.
    fn branches<'a>(
        written: &'a [AyazStatement],
        meant: &'a [AyazBoundStatement],
        all: &mut Vec<(&'a AyazBranch, &'a AyazBoundBranch)>,
    ) {
        for (written, meant) in written.iter().zip(meant) {
            if let (AyazAction::If(own, _), AyazBoundAction::If(bound, _)) =
                (&written.action, &meant.action)
            {
                all.extend(own.iter().zip(bound));
            }
            for (written, meant) in written.action.blocks().into_iter().zip(meant.action.blocks()) {
                Self::branches(written, meant, all);
            }
        }
    }
}
