use crate::ayaz_run::{AyazAwaited, AyazFrame, AyazWait};
use crate::{AyazMark, AyazRuntime};
use ayaz_analyzer::{
    AyazBoundAction, AyazBoundBlock, AyazBoundBranch, AyazBoundStatement, AyazWay,
};
use ayaz_lexer::AyazPlace;
use ayaz_parser::AyazResult;

/// A script goes from line to line.
///
/// It keeps in a list where it stands: the uppermost block goes on, and when it is through, the one
/// below it does. So it can stop in the middle of anything and go on from there, a moment later or
/// a day.
impl AyazRuntime {
    /// Goes on until the script has to wait. Nothing comes back when it is through.
    pub(crate) fn walk(&mut self, number: u64) -> Option<AyazWait> {
        // What it had waited for is told to the end, also when it has failed meanwhile.
        let mut is_first = true;
        let run = self.runs.get_mut(&number)?;
        let mut is_let = std::mem::take(&mut run.is_let);
        loop {
            let run = self.runs.get_mut(&number).filter(|run| !run.is_ending)?;
            if !std::mem::take(&mut is_first) && run.has_failed() {
                run.frames.clear();
                return None;
            }
            let holds = self.hold.is_held && !std::mem::take(&mut is_let);
            let frame = run.frames.pop()?;
            let line = Self::line_before(&frame).filter(|_| holds);
            let wait = if let Some(line) = line {
                run.frames.push(frame);
                self.held_before(number, &line)
            } else {
                self.go_frame(number, frame)
            };
            if wait.is_some() {
                return wait;
            }
        }
    }

    /// The line in front of which somebody can hold it here.
    fn line_before(frame: &AyazFrame) -> Option<AyazPlace> {
        match frame {
            AyazFrame::Block(block, at) => block.get(*at).map(|line| line.place.clone()),
            // The first question was reached with its line.
            AyazFrame::Branch(block, at, branch) if *branch > 0 => {
                Self::branch(block, *at, *branch).map(|own| own.0.clone())
            }
            // Before it goes round once more one sees where it stands.
            AyazFrame::Round(own) if own.done > 0 && !own.is_breathing => {
                own.block.get(own.at).map(|line| line.place.clone())
            }
            AyazFrame::Through(own) if own.has_begun => {
                own.block.get(own.at).map(|line| line.place.clone())
            }
            _ => None,
        }
    }

    /// Goes on with the uppermost block.
    fn go_frame(&mut self, number: u64, frame: AyazFrame) -> Option<AyazWait> {
        match frame {
            AyazFrame::Block(block, at) => {
                if at + 1 < block.len() {
                    self.enter(number, AyazFrame::Block(block.clone(), at + 1));
                }
                self.do_line(number, &block, at)
            }
            AyazFrame::Waited(line) => {
                self.step(number, AyazMark::Done, line, None);
                None
            }
            AyazFrame::Side(block, at, side) => self.after_side(number, &block, at, side),
            AyazFrame::Order(own) => self.after_order(number, *own),
            AyazFrame::Branch(block, at, branch) => {
                self.go_branch(number, &block, at, branch);
                None
            }
            AyazFrame::Round(own) => self.go_round(number, *own),
            AyazFrame::Through(own) => {
                self.go_through(number, *own);
                None
            }
            AyazFrame::Rest => self.go_rest(number),
        }
    }

    /// Before it is over, all that it has set going has to be over too.
    fn go_rest(&mut self, number: u64) -> Option<AyazWait> {
        let run = self.runs.get_mut(&number)?;
        if run.open == 0 || run.has_failed() {
            return None;
        }
        run.frames.push(AyazFrame::Rest);
        let first = self.open.iter().find(|own| own.run == number);
        if let Some(place) = first.map(|own| own.place.clone()) {
            run.place = place;
        }
        Some(AyazWait::Rest)
    }

    /// One of the questions of an `if`.
    fn branch(block: &AyazBoundBlock, at: usize, branch: usize) -> Option<&AyazBoundBranch> {
        match &block.get(at)?.action {
            AyazBoundAction::If(branches, _) => branches.get(branch),
            _ => None,
        }
    }

    /// Asks it. When it is not so, the next one has its turn, and behind the last one the `else`.
    fn go_branch(&mut self, number: u64, block: &AyazBoundBlock, at: usize, branch: usize) {
        let Some(own) = Self::branch(block, at, branch) else { return };
        let Some(is_so) = self.is_branch(number, branch, own) else { return };
        let otherwise = match block.get(at).map(|line| &line.action) {
            Some(AyazBoundAction::If(_, otherwise)) => otherwise.clone(),
            _ => return,
        };
        let next = match is_so {
            true => AyazFrame::Block(own.2.clone(), 0),
            false if Self::branch(block, at, branch + 1).is_some() => {
                AyazFrame::Branch(block.clone(), at, branch + 1)
            }
            false => AyazFrame::Block(otherwise, 0),
        };
        if !matches!(&next, AyazFrame::Block(inside, _) if inside.is_empty()) {
            self.enter(number, next);
        }
    }

    /// Somebody holds it in front of this line.
    fn held_before(&mut self, number: u64, place: &AyazPlace) -> Option<AyazWait> {
        self.wait_at(number, place, AyazWait::Held(place.line))
    }

    /// Puts one more block on top.
    pub(crate) fn enter(&mut self, number: u64, frame: AyazFrame) {
        if let Some(run) = self.runs.get_mut(&number) {
            run.frames.push(frame);
        }
    }

    /// Stands at a line, and waits there.
    pub(crate) fn wait_at(
        &mut self,
        number: u64,
        place: &AyazPlace,
        wait: AyazWait,
    ) -> Option<AyazWait> {
        self.runs.get_mut(&number)?.place = place.clone();
        Some(wait)
    }

    /// One line. When the script has to wait at it, it is said for what.
    fn do_line(&mut self, number: u64, block: &AyazBoundBlock, at: usize) -> Option<AyazWait> {
        use AyazBoundAction::*;
        let AyazBoundStatement { place, action } = block.get(at)?;
        // These say themselves when they are reached.
        if !matches!(action, Call(_) | Repeat(_) | Each(_) | On(_)) {
            self.step(number, AyazMark::Reached, place.line, None);
        }
        match action {
            Call(call) => self.order(number, call, place),
            WaitTime(_) | WaitUntil(_) => return self.begin_wait(number, place, action),
            AwaitCall { .. } => self.await_order(number, block, at),
            Task(side) => {
                self.start_side(number, *side);
                if self.runs.get(&number).is_some_and(|run| !run.has_failed()) {
                    self.step(number, AyazMark::Done, place.line, None);
                }
            }
            AwaitScript(side, _) => self.await_side(number, block, at, *side),
            If(..) => self.enter(number, AyazFrame::Branch(block.clone(), at, 0)),
            Repeat(repeat) => {
                let round = self.begin_round(number, place, repeat, (block, at))?;
                self.enter(number, AyazFrame::Round(Box::new(round)));
            }
            Each(each) => {
                let through = self.begin_through(number, place, each, (block, at))?;
                self.enter(number, AyazFrame::Through(Box::new(through)));
            }
            // It stands only in `finally`, and that is done elsewhere.
            On(_) => {}
        }
        None
    }

    /// Stands at a `wait`, unless it is so already.
    fn begin_wait(
        &mut self,
        number: u64,
        place: &AyazPlace,
        action: &AyazBoundAction,
    ) -> Option<AyazWait> {
        self.enter(number, AyazFrame::Waited(place.line));
        let wait = match action {
            AyazBoundAction::WaitTime(time) => AyazWait::Time(*time),
            // What happens is over in its moment, so it cannot be there already.
            AyazBoundAction::WaitUntil(until)
                if until.has_moment() || !self.holds(until, Some(number)) =>
            {
                AyazWait::Until(until.clone())
            }
            _ => return None,
        };
        self.wait_at(number, place, wait)
    }

    /// Gives an order, and stays with it until it is over.
    fn await_order(&mut self, number: u64, block: &AyazBoundBlock, at: usize) {
        let Some(AyazBoundStatement { place, action }) = block.get(at) else { return };
        let AyazBoundAction::AwaitCall { call, within, on } = action else { return };
        let limit = within.map(|within| self.knows(number, place, within));
        // How long it may take is not known, and that has been said.
        let Ok(limit) = limit.map(|limit| limit.ok_or(())).transpose() else { return };
        let ticket = self.give(number, call, !on.is_empty());
        let due = limit.map(|limit| self.clock.after(limit));
        let (block, limit) = (block.clone(), limit.unwrap_or(0.into()));
        let own = AyazAwaited { block, at, ticket, due, limit };
        self.enter(number, AyazFrame::Order(Box::new(own)));
    }

    /// An awaited command: it may be over, it may have told of something, or its time may be over.
    fn after_order(&mut self, number: u64, own: AyazAwaited) -> Option<AyazWait> {
        let block = own.block.clone();
        let AyazBoundStatement { place, action } = block.get(own.at)?;
        let AyazBoundAction::AwaitCall { call, on, .. } = action else { return None };
        // First whether it is over, and then what it told: so nothing of it gets lost.
        let is_over = self.is_over(own.ticket);
        let mut told = self.underway.get_mut(&own.ticket).and_then(|own| own.told.as_mut());
        while let Some(told) = told.as_mut().and_then(|told| told.pop_front()) {
            // What nobody asked for is passed over.
            let case = on.iter().find(|(names, _)| names.contains(&told));
            let Some((names, inside)) = case else { continue };
            self.enter(number, AyazFrame::Order(Box::new(own)));
            let way = AyazWay::of_events(names, &self.vocabulary);
            self.step(number, AyazMark::Told, place.line, Some(way));
            // What comes meanwhile waits for its turn.
            self.enter(number, AyazFrame::Block(inside.clone(), 0));
            return None;
        }
        if is_over {
            let thing = self.thing_of(number, call);
            let end = self.vocabulary.clone();
            let way = (!on.is_empty()).then(|| AyazWay::of_end(&end));
            self.close(number, call, place, thing, own.ticket, AyazResult::Failed, way);
            return None;
        }
        if own.due.is_some_and(|due| due <= self.clock.now) {
            // It may still be done, but not in time. Whoever gave the order hears of it now.
            let why = format!("not done within {}", Self::lasting(own.limit));
            self.fail(number, place, place, why);
            return None;
        }
        let wait = AyazWait::Order(own.ticket, call.clone(), own.due);
        self.enter(number, AyazFrame::Order(Box::new(own)));
        self.wait_at(number, place, wait)
    }
}
