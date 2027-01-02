use crate::ayaz_run::{AyazFrame, AyazRound, AyazWait};
use crate::{AyazMark, AyazRuntime};
use ayaz_analyzer::{
    AyazBoundAction, AyazBoundBlock, AyazBoundRepeat, AyazBoundStatement, AyazWay,
};
use ayaz_lexer::{AyazKeyword, AyazNumber, AyazPlace};

/// Does something again and again: `repeat`.
impl AyazRuntime {
    /// Enters a `repeat`. How often and how long is asked once.
    pub(crate) fn begin_round(
        &mut self,
        number: u64,
        place: &AyazPlace,
        repeat: &AyazBoundRepeat,
        (block, at): (&AyazBoundBlock, usize),
    ) -> Option<AyazRound> {
        let turns = match repeat.turns {
            Some(turns) => self.knows(number, place, turns)?,
            None => 0.into(),
        };
        let within = match repeat.within {
            Some(within) => Some(self.knows(number, place, within)?),
            None => None,
        };
        if let Some(name) = repeat.turns {
            let (name, _) = self.name_and_basic(number, name);
            if let Some(why) = turns.is_no_count(&name) {
                self.fail(number, place, place, why.to_string());
                return None;
            }
        }
        let due = within.map(|within| self.clock.after(within));
        self.clock.rounds.extend(due.map(|due| (due, number, place.line)));
        let (block, within) = (block.clone(), within.unwrap_or(0.into()));
        Some(AyazRound { block, at, turns, within, due, done: 0, is_breathing: false })
    }

    /// A `repeat` has to say whether it goes round once more.
    pub(crate) fn go_round(&mut self, number: u64, mut own: AyazRound) -> Option<AyazWait> {
        let block = own.block.clone();
        let AyazBoundStatement { place, action } = block.get(own.at)?;
        let AyazBoundAction::Repeat(repeat) = action else { return None };
        if !std::mem::take(&mut own.is_breathing) {
            if !self.goes_round(number, repeat, &mut own, place) {
                if let Some(due) = own.due {
                    self.clock.rounds.remove(&(due, number, place.line));
                }
                return None;
            }
            // Whoever says how often gets as many. But the world does not stand still for it.
            let is_counted = repeat.turns.is_some() && repeat.until.is_none();
            let rounds = &mut self.runs.get_mut(&number)?.rounds.0;
            if is_counted && *rounds > Self::MOST {
                *rounds = 1;
                // Whoever goes step by step has a rest anyway.
                if !self.hold.is_held {
                    own.is_breathing = true;
                    self.enter(number, AyazFrame::Round(Box::new(own)));
                    return self.wait_at(number, place, AyazWait::Breath);
                }
            }
        }
        self.enter(number, AyazFrame::Round(Box::new(own)));
        self.enter(number, AyazFrame::Block(repeat.inside.clone(), 0));
        None
    }

    /// Whether it goes round once more. A number that nobody has told yet says nothing, so it goes
    /// on, as `wait until` does.
    pub(crate) fn goes_round(
        &mut self,
        number: u64,
        repeat: &AyazBoundRepeat,
        own: &mut AyazRound,
        place: &AyazPlace,
    ) -> bool {
        self.step(number, AyazMark::Reached, place.line, None);
        let below = repeat.below.as_ref();
        let done = AyazNumber::from(own.done);
        let has_turned = repeat.turns.is_some() && done >= own.turns;
        let is_done = match &repeat.until {
            // When the question stands below, the first round is done without asking.
            _ if below.is_some() && own.done == 0 => false,
            Some(until) => self.holds(until, Some(number)),
            None => has_turned,
        };
        let now = self.clock.now;
        let is_late = own.due.is_some_and(|due| if is_done { now > due } else { now >= due });
        let why = if is_late {
            Some(Self::why_late(repeat, own, is_done))
        } else if is_done {
            let way = AyazWay::of_repeat(repeat, false);
            self.step(number, AyazMark::Done, place.line, Some(way.to_string()));
            return false;
        } else if repeat.until.is_some() && has_turned {
            let many = if own.turns == 1.into() { "" } else { "s" };
            Some(format!("not so within {} turn{many}", own.turns.rounded(4)))
        } else {
            own.done += 1;
            self.goes_for_ever(number, repeat)
        };
        if let Some(why) = why {
            self.fail(number, place, below.unwrap_or(place), why);
            return false;
        }
        let way = AyazWay::of_repeat(repeat, true);
        self.step(number, AyazMark::Done, place.line, Some(way.to_string()));
        true
    }

    /// The time of a `repeat` was over before it was done.
    pub(crate) fn why_late(repeat: &AyazBoundRepeat, own: &AyazRound, is_done: bool) -> String {
        let within = Self::lasting(own.within);
        let turns = own.turns.rounded(4);
        match (&repeat.until, is_done) {
            (Some(_), _) => format!("not so within {within}"),
            (None, true) => format!("all {turns} turns, but not within {within}"),
            (None, false) => format!("{} of {turns} turns within {within}", own.done),
        }
    }

    /// What it waits for may be there already, each time. Then no time passes, and nobody else gets
    /// his turn.
    pub(crate) fn goes_for_ever(
        &mut self,
        number: u64,
        repeat: &AyazBoundRepeat,
    ) -> Option<String> {
        let now = Some(self.clock.now);
        let (rounds, moment) = &mut self.runs.get_mut(&number)?.rounds;
        *rounds = if *moment == now { *rounds + 1 } else { 1 };
        *moment = now;
        let is_counted = repeat.turns.is_some() && repeat.until.is_none();
        let wait = self.vocabulary.spelling_of(AyazKeyword::Wait);
        (*rounds > Self::MOST && !is_counted).then(|| {
            format!(
                "it goes round and round without any time passing. Put a '{wait}' with a time in \
                 it, or let the host do all of it with one command"
            )
        })
    }
}
