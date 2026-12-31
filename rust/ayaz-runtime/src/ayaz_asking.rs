use crate::ayaz_sight::AyazSilence;
use crate::{AyazMark, AyazRuntime};
use ayaz_analyzer::{AyazBoundBlock, AyazBoundBranch, AyazBoundCase, AyazBoundName, AyazWay};
use ayaz_lexer::{AyazBasic, AyazNumber, AyazPlace};
use ayaz_parser::AyazResult;

/// A script wants to know something: a number for a line, or which way it goes.
impl AyazRuntime {
    /// What a name is worth for a line. When nobody has told it, the script has failed.
    pub(crate) fn knows(
        &mut self,
        run: u64,
        place: &AyazPlace,
        name: AyazBoundName,
    ) -> Option<AyazNumber> {
        let sight = self.sight_of(run);
        let number = sight.take(name).map(|own| own.number());
        let number = number.and_then(|number| self.not_below_zero(run, name, number));
        number.map_err(|AyazSilence(why)| self.fail(run, place, place, why)).ok()
    }

    /// Nobody can wait for less than nothing, and to take it for zero would hide that something is
    /// wrong.
    pub(crate) fn not_below_zero(
        &self,
        run: u64,
        name: AyazBoundName,
        number: AyazNumber,
    ) -> Result<AyazNumber, AyazSilence> {
        let (text, basic) = self.name_and_basic(run, name);
        if basic != Some(AyazBasic::Time) || !number.is_below_zero() {
            return Ok(number);
        }
        Err(AyazSilence(format!("{text} is below zero, {}", Self::lasting(number))))
    }

    /// How a value is called in a script, and whether it is a number or a time.
    pub(crate) fn name_and_basic(
        &self,
        run: u64,
        name: AyazBoundName,
    ) -> (String, Option<AyazBasic>) {
        use ayaz_analyzer::AyazValueType::Basic;
        match name {
            AyazBoundName::Symbol(id) => {
                let basic = self.model.symbol(id).and_then(|own| own.declaration.basic());
                (self.model.name_of(id).to_string(), basic)
            }
            AyazBoundName::Local(at) => {
                let local = self.runs.get(&run).and_then(|run| run.body.locals.get(at));
                let basic = local.and_then(|own| match own.kind {
                    Basic(basic) => Some(basic),
                    _ => None,
                });
                (local.map(|own| own.name.text.clone()).unwrap_or_default(), basic)
            }
            AyazBoundName::Subject | AyazBoundName::Own => (String::new(), None),
        }
    }

    /// Which way an `if` goes in `finally`, where nobody is held. When its question has no answer
    /// it goes none, and the script has failed.
    pub(crate) fn way(
        &mut self,
        number: u64,
        branches: &[AyazBoundBranch],
        otherwise: &AyazBoundBlock,
    ) -> Option<AyazBoundBlock> {
        for (at, branch) in branches.iter().enumerate() {
            if self.is_branch(number, at, branch)? {
                return Some(branch.2.clone()).filter(|inside| !inside.is_empty());
            }
        }
        Some(otherwise.clone()).filter(|inside| !inside.is_empty())
    }

    /// Whether one of the questions of an `if` is so. When nobody can answer it, nothing comes
    /// back, and the script has failed.
    pub(crate) fn is_branch(
        &mut self,
        number: u64,
        at: usize,
        (own, condition, _): &AyazBoundBranch,
    ) -> Option<bool> {
        // The first question was reached with its line.
        if at > 0 {
            self.step(number, AyazMark::Reached, own.line, None);
        }
        let sight = self.sight_of(number);
        match sight.is(condition) {
            Ok(is_so) => {
                let way = AyazWay::of_question(is_so);
                self.step(number, AyazMark::Done, own.line, Some(way.to_string()));
                Some(is_so)
            }
            Err(AyazSilence(why)) => {
                self.fail(number, own, own, why);
                None
            }
        }
    }

    /// The way that belongs to a result, for whoever watches. Nothing when nobody asks for it.
    pub(crate) fn way_of(&self, cases: &[AyazBoundCase], result: AyazResult) -> Option<String> {
        AyazWay::of_result(cases, result, &self.vocabulary)
    }

    /// How long a `wait` takes.
    pub(crate) fn length_of(&mut self, run: u64, name: AyazBoundName) -> Option<AyazNumber> {
        let place = self.runs.get(&run)?.place.clone();
        self.knows(run, &place, name)
    }
}
