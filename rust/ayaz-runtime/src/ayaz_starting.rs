use crate::ayaz_run::{AyazFrame, AyazSide, AyazWait};
use crate::ayaz_sight::AyazSilence;
use crate::{AyazArgument, AyazArgumentValue, AyazMark, AyazRuntime};
use ayaz_analyzer::{AyazBoundAction, AyazBoundBlock, AyazBoundStart, AyazBoundStatement};
use ayaz_parser::AyazResult;

/// A script starts another one, awaits it, and stops it when it is over itself.
impl AyazRuntime {
    /// Starts a script, unless it runs already beside this one, and stays with it until it is over.
    pub(crate) fn await_side(
        &mut self,
        number: u64,
        block: &AyazBoundBlock,
        at: usize,
        side: usize,
    ) {
        let is_task = self.start_of(number, side).is_some_and(|own| own.is_task);
        if let Some(own) = self.side_of(Some((number, side))) {
            own.is_awaited = true;
        }
        if !is_task {
            self.start_side(number, side);
        }
        self.enter(number, AyazFrame::Side(block.clone(), at, side));
    }

    /// An awaited script: when it is over, one goes on by the way that belongs to how it went.
    pub(crate) fn after_side(
        &mut self,
        number: u64,
        block: &AyazBoundBlock,
        at: usize,
        side: usize,
    ) -> Option<AyazWait> {
        let AyazBoundStatement { place, action } = block.get(at)?;
        let AyazBoundAction::AwaitScript(_, cases) = action else { return None };
        let Some(result) = self.side_of(Some((number, side)))?.result else {
            self.enter(number, AyazFrame::Side(block.clone(), at, side));
            return self.wait_at(number, place, AyazWait::Side(side));
        };
        let case = cases.iter().find(|case| case.results.contains(&result));
        let mark = if case.is_some() { AyazMark::Done } else { Self::mark_of(result) };
        self.step(number, mark, place.line, self.way_of(cases, result));
        if let Some(case) = case {
            self.enter(number, AyazFrame::Block(case.inside.clone(), 0));
        } else if result != AyazResult::Flawless {
            let why = format!("{}: {}", Self::line_of(place), self.word_of(result));
            self.worsen(number, result, why);
        }
        None
    }

    /// The script that is started at this side.
    pub(crate) fn start_of(&self, run: u64, side: usize) -> Option<&AyazBoundStart> {
        self.runs.get(&run)?.body.starts.get(side)
    }

    /// One of the scripts that another one has started.
    pub(crate) fn side_of(&mut self, side: Option<(u64, usize)>) -> Option<&mut AyazSide> {
        let (run, side) = side?;
        self.runs.get_mut(&run)?.sides.get_mut(side)
    }

    /// Starts a script for another one. It does not know who has started it, or how.
    pub(crate) fn start_side(&mut self, number: u64, side: usize) {
        let Some(start) = self.start_of(number, side).cloned() else { return };
        if let Some(own) = self.side_of(Some((number, side))) {
            own.result = None;
        }
        let body = self.model.scripts.get(&start.script).cloned();
        let otherwise = body.map(|own| own.inputs.clone()).unwrap_or_default();
        let sight = self.sight_of(number);
        let given = start
            .given
            .iter()
            .zip(otherwise)
            .map(|(own, otherwise)| own.or(otherwise).map(|name| sight.take(name)).transpose());
        match given.collect::<Result<Vec<_>, _>>() {
            Ok(given) => self.begin(start.script, given, Some((number, side))),
            Err(AyazSilence(why)) => {
                // What is given is worked out by the script that gives it, so that one has failed;
                // the other never began.
                self.fail(number, &start.name.place, &start.name.place, why);
                if let Some(own) = self.side_of(Some((number, side))) {
                    (own.run, own.result) = (None, Some(AyazResult::Failed));
                }
            }
        }
    }

    /// A task that went wrong, and that nobody has awaited, counts for this script too.
    pub(crate) fn look_at_sides(&mut self, number: u64) {
        let Some(run) = self.runs.get(&number) else { return };
        let sides = run.sides.iter().zip(&run.body.starts);
        let gone = sides.filter(|(side, start)| start.is_task && !side.is_awaited);
        let gone = gone.filter_map(|(side, start)| Some((side.result?, start.name.text.clone())));
        let gone: Vec<_> = gone.filter(|(own, _)| *own != AyazResult::Flawless).collect();
        for (result, name) in gone {
            let why = format!("{name}: {}", self.word_of(result));
            self.worsen(number, AyazResult::Flawed, why);
        }
    }

    /// What runs beside a script never outlives it.
    pub(crate) fn stop_sides(&mut self, number: u64) {
        let count = self.runs.get(&number).map_or(0, |run| run.sides.len());
        for at in 0..count {
            let side = self.side_of(Some((number, at))).and_then(|side| side.run);
            let Some(still) = side.filter(|side| !self.is_ending(*side)) else { continue };
            // To be stopped is no failure: it did what it was there for. But what it leaves half
            // done has to be said.
            let half = self.open_of(still);
            if self.is_stopped {
                self.worsen(still, AyazResult::Failed, "the world stopped".to_string());
            } else if !half.is_empty() {
                let why = format!("stopped, and still open: {}", half.join("; "));
                self.worsen(still, AyazResult::Flawed, why);
            }
            self.end(still);
            if self.runs.contains_key(&still) {
                if let Some(side) = self.side_of(Some((number, at))) {
                    side.was_stopped = true;
                }
                if let Some(run) = self.runs.get_mut(&number) {
                    run.open += 1;
                }
            }
        }
    }

    /// The commands of a script that are not over, also the one that it awaits.
    pub(crate) fn open_of(&self, number: u64) -> Vec<String> {
        let run = self.runs.get(&number);
        let awaited = run.filter(|run| match &run.wait {
            Some(AyazWait::Order(ticket, ..)) => !self.is_over(*ticket),
            _ => false,
        });
        let open = self.open.iter().filter(|own| own.run == number && own.counts);
        let places = awaited.map(|run| &run.place).into_iter().chain(open.map(|own| &own.place));
        places.map(Self::line_of).collect()
    }

    /// Whoever awaits a script hears here how it went, and gets what it hands on. What nobody
    /// awaited is counted when the script ends that has started it.
    pub(crate) fn end_side(
        &mut self,
        (parent, at): (u64, usize),
        result: AyazResult,
        output: Vec<AyazArgument>,
    ) {
        let Some(run) = self.runs.get_mut(&parent) else { return };
        let Some(side) = run.sides.get_mut(at) else { return };
        side.result = Some(result);
        if run.is_ending {
            // It was stopped by its script, which waits only for what it still had to clear away.
            if side.was_stopped && run.open > 0 {
                run.open -= 1;
                self.conclude(parent);
            }
            return;
        }
        let first = run.body.starts.get(at).map_or(0, |start| start.outputs);
        for (number, mut value) in output.into_iter().enumerate() {
            let (local, slot) =
                (run.body.locals.get(first + number), run.given.get_mut(first + number));
            let (Some(local), Some(slot)) = (local, slot) else { continue };
            if !matches!(value.value, AyazArgumentValue::Thing(_)) {
                value.name = local.name.text.clone();
            }
            *slot = Some(value);
        }
    }
}
