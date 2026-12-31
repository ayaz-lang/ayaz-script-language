use crate::ayaz_run::{AyazRun, AyazWait};
use crate::ayaz_sight::AyazSight;
use crate::{AyazArgument, AyazKey, AyazMark, AyazRuntime, AyazTree};
use ayaz_analyzer::{AyazBoundCondition, AyazSymbolId};
use ayaz_lexer::AyazNumber;
use std::collections::BTreeSet;

/// A script stands still, and writes down for what. So nobody has to ask it again and again.
impl AyazRuntime {
    /// The seconds until a script goes on by itself. Nothing comes back when none of them waits for
    /// a time.
    pub fn next(&self) -> Option<AyazNumber> {
        if !self.breathing.is_empty() {
            return Some(0.into());
        }
        let left = self.clock.soonest()?.minus(self.clock.now)?;
        Some(left.max(0.into()))
    }

    /// Whether that is over for which a script waits.
    pub(crate) fn is_ready(&self, number: u64) -> bool {
        let Some(run) = self.runs.get(&number) else { return false };
        match &run.wait {
            Some(AyazWait::Side(side)) => {
                run.sides.get(*side).is_some_and(|side| side.result.is_some())
            }
            Some(AyazWait::Rest) => run.open == 0 || run.has_failed(),
            Some(AyazWait::Order(ticket, ..)) => {
                let told = self.underway.get(ticket).and_then(|own| own.told.as_ref());
                self.is_over(*ticket) || told.is_some_and(|told| !told.is_empty())
            }
            _ => false,
        }
    }

    /// Lets a script go on up to its next wait, or to its end.
    pub(crate) fn go(&mut self, run: u64) {
        if self.is_stopped || self.is_ending(run) {
            return;
        }
        self.has_moved = true;
        self.leave(run);
        let wait = self.walk(run);
        // A command may have stopped everything, and with it this script.
        if self.is_ending(run) {
            return;
        }
        match wait {
            Some(AyazWait::Held(line)) => self.stand_before(run, line),
            Some(wait) => self.stand_still(run, wait),
            None if self.stands_before_the_end(run) => {}
            None => self.end(run),
        }
    }

    /// Writes down for what a script waits, so that somebody finds it.
    pub(crate) fn stand_still(&mut self, number: u64, wait: AyazWait) {
        let Some(line) = self.runs.get(&number).map(|run| run.place.line) else { return };
        let mut until = None;
        match &wait {
            AyazWait::Time(name) => {
                let Some(length) = self.length_of(number, *name) else {
                    self.end(number);
                    return;
                };
                until = Some(self.clock.after(length));
            }
            AyazWait::Order(_, _, due) => {
                until = *due;
                self.awaiting.insert(number);
            }
            AyazWait::Breath => self.breathing.push(number),
            AyazWait::Until(condition) => self.hang_on(number, condition),
            AyazWait::Side(_) => {
                self.newly_waiting.push(number);
                self.awaiting.insert(number);
            }
            AyazWait::Rest => {
                self.awaiting.insert(number);
            }
            // Whoever is held waits for nothing.
            AyazWait::Held(_) => return,
        }
        let is_shown = !matches!(wait, AyazWait::Breath | AyazWait::Until(_));
        if let Some(run) = self.runs.get_mut(&number) {
            run.due = until;
            run.wait = Some(wait);
        }
        self.clock.timed.extend(until.map(|due| (due, number)));
        if is_shown {
            self.step_until(number, AyazMark::Waits, line, until);
        } else {
            self.show_stand(number);
        }
    }

    /// Writes a script down at everything on which its condition hangs.
    fn hang_on(&mut self, number: u64, condition: &AyazBoundCondition) {
        let Some(run) = self.runs.get_mut(&number) else { return };
        run.keys = AyazTree::keys_of(&self.model, condition, &run.given);
        for key in &run.keys {
            self.until.entry(key.clone()).or_default().insert(number);
        }
        if condition.has_end() {
            self.newly_waiting.push(number);
        }
    }

    /// How a condition stands for which a script waits, for whoever watches.
    pub(crate) fn show_stand(&self, number: u64) {
        let Some(run) = self.runs.get(&number).filter(|_| self.watcher.is_some()) else { return };
        let Some(AyazWait::Until(condition)) = &run.wait else { return };
        let sight = AyazSight { given: &run.given, ..AyazSight::new(self) };
        self.step(number, AyazMark::Waits, run.place.line, sight.stand(condition));
    }

    /// A script waits no longer, for whatever it was.
    pub(crate) fn leave(&mut self, number: u64) {
        let Some(run) = self.runs.get_mut(&number) else { return };
        if let Some(due) = run.due.take() {
            self.clock.timed.remove(&(due, number));
        }
        for key in std::mem::take(&mut run.keys) {
            if let Some(found) = self.until.get_mut(&key) {
                found.remove(&number);
                if found.is_empty() {
                    self.until.remove(&key);
                }
            }
        }
        run.is_let = run.held_at.take().is_some();
        if run.is_let {
            self.hold.before.retain(|own| *own != number);
        }
        self.awaiting.remove(&number);
        self.breathing.retain(|own| *own != number);
    }

    /// Whether what a script waits for is so now.
    pub(crate) fn is_until(&mut self, run: u64) -> bool {
        let wait = self.runs.get(&run).and_then(|run| run.wait.as_ref());
        let Some(AyazWait::Until(condition)) = wait else { return false };
        let condition = condition.clone();
        self.holds(&condition, Some(run))
    }

    /// Whether a script is clearing away, or gone.
    pub(crate) fn is_ending(&self, run: u64) -> bool {
        self.runs.get(&run).is_none_or(|run| run.is_ending)
    }

    /// Those at a `wait until` whom one of these concerns.
    pub(crate) fn waiting<'k>(&self, keys: impl Iterator<Item = &'k AyazKey>) -> BTreeSet<u64> {
        keys.filter_map(|key| self.until.get(key)).flatten().copied().collect()
    }

    /// A script begins. Whoever starts it has said what it is given.
    pub(crate) fn begin(
        &mut self,
        script: AyazSymbolId,
        given: Vec<Option<AyazArgument>>,
        parent: Option<(u64, usize)>,
    ) {
        let Some(body) = self.model.scripts.get(&script).cloned() else { return };
        let Some(symbol) = self.model.symbol(script) else { return };
        let number = self.next_run;
        self.next_run += 1;
        let place = symbol.name().place.clone();
        self.runs.insert(number, AyazRun::new(script, body, given, parent, place));
        *self.running.entry(script).or_default() += 1;
        self.busy.extend(self.about_of(number).cloned().map(|thing| (script, thing)));
        if let Some(side) = self.side_of(parent) {
            side.run = Some(number);
        }
        self.step_began(number, parent);
        if self.begin_time(number) { self.go(number) } else { self.end(number) }
    }

    /// Begins to count the time that a script may take. It is read once.
    fn begin_time(&mut self, number: u64) -> bool {
        let within = self.runs.get(&number).and_then(|run| run.body.within.clone());
        let Some((name, place)) = within else { return true };
        let Some(length) = self.knows(number, &place, name) else { return false };
        let end = self.clock.after(length);
        self.clock.ends.insert((end, number));
        let now = self.clock.now;
        if let Some(run) = self.runs.get_mut(&number) {
            (run.since, run.end) = (now, Some(end));
        }
        true
    }
}
