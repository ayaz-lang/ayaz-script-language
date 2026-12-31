use crate::ayaz_run::AyazWait;
use crate::{AyazRefusal, AyazRuntime};
use ayaz_analyzer::{AyazOfferId, AyazOfferKind};
use ayaz_lexer::AyazNumber;
use ayaz_parser::AyazResult;
use std::time::Duration;

/// Says who goes on, and when.
impl AyazRuntime {
    /// How often one script may wake up without any time passing. It stops scripts that wake each
    /// other for ever.
    pub(crate) const MOST: usize = 1000;

    /// Begins to watch. It refuses when a command that a script gives has nobody who does it.
    pub fn start(&mut self) -> Result<(), AyazRefusal> {
        if self.is_started {
            return Err(AyazRefusal("The runtime has started already.".to_string()));
        }
        let missing = self.without_worker().into_iter().filter_map(|id| self.model.offer(id));
        let missing: Vec<_> = missing
            .map(|own| {
                let owner = self.model.symbol(own.owner).map(|own| own.address());
                format!("{}.{}", owner.unwrap_or_default(), own.name)
            })
            .collect();
        if !missing.is_empty() {
            return Err(AyazRefusal(format!("Nobody does {}.", missing.join(", "))));
        }
        self.is_started = true;
        // Whoever has missed something hears of it at once, also when nothing was told yet.
        (self.looks_at_all, self.has_moved) = (true, true);
        self.settle();
        Ok(())
    }

    /// Every function that a script calls, and that nobody does.
    pub(crate) fn without_worker(&self) -> Vec<AyazOfferId> {
        let orders = self.model.offers().filter(|(id, own)| {
            own.is_used && own.kind == AyazOfferKind::Order && self.model.root(*id) == *id
        });
        orders.map(|(id, _)| id).filter(|id| !self.workers.contains_key(id)).collect()
    }

    /// Whether it runs. Before the start one can only write into the notebook.
    pub(crate) fn check_running(&self) -> Result<(), AyazRefusal> {
        if self.is_started {
            return Ok(());
        }
        Err(AyazRefusal("The runtime has not started.".to_string()))
    }

    /// A time in seconds, as the runtime counts it.
    pub(crate) fn seconds(time: Duration) -> AyazNumber {
        // Nine digits stand behind the dot.
        let text = format!("{}.{:09}", time.as_secs(), time.subsec_nanos());
        AyazNumber::parse(&text).unwrap_or(AyazNumber::BIGGEST)
    }

    /// Time passes. Scripts that wait for a time go on in the order in which they are due.
    pub fn advance(&mut self, time: Duration) -> Result<(), AyazRefusal> {
        self.advance_by(Self::seconds(time))
    }

    /// The same with the seconds as a number.
    fn advance_by(&mut self, time: AyazNumber) -> Result<(), AyazRefusal> {
        self.check_running()?;
        while let Some(letter) = self.post.next() {
            letter(self);
        }
        if self.is_stopped {
            return Ok(());
        }
        if self.hold.is_held {
            return self.advance_held(time);
        }
        let end = self.clock.after(time);
        self.breathe();
        while let Some(due) = self.clock.soonest().filter(|due| *due <= end && !self.is_stopped) {
            if due > self.clock.now {
                self.pass(due);
                self.breathe();
            }
            // Whoever is ready in the last moment is in time.
            let next = self.clock.timed.first().filter(|(own, _)| *own <= due);
            let Some(&(_, run)) = next else {
                self.settle();
                self.ring();
                // Who hears of it does so in this moment, not in the next one.
                self.settle();
                continue;
            };
            self.is_settling = true;
            self.go(run);
            self.is_settling = false;
            self.settle();
        }
        if end > self.clock.now {
            self.pass(end);
            self.breathe();
        }
        self.settle();
        Ok(())
    }

    /// Goes to the next moment in which a script goes on by itself, however far away it is. When no
    /// script waits for a time, nothing happens, and `false` comes back.
    pub fn advance_to_next(&mut self) -> Result<bool, AyazRefusal> {
        let Some(next) = self.next().filter(|_| !self.is_stopped) else { return Ok(false) };
        self.advance_by(next)?;
        Ok(true)
    }

    /// The clock goes on.
    pub(crate) fn pass(&mut self, now: AyazNumber) {
        self.clock.now = now;
        self.wakes.clear();
    }

    /// The host and everybody else have had their turn, so those that took a breath go on.
    fn breathe(&mut self) {
        if self.breathing.is_empty() {
            return;
        }
        self.is_settling = true;
        for run in std::mem::take(&mut self.breathing) {
            self.go(run);
        }
        self.is_settling = false;
        self.settle();
    }

    /// The end, for instance because the player left. Every script that runs fails, and still does
    /// its `finally`.
    pub fn stop(&mut self) {
        if !self.is_started || self.is_stopped {
            return;
        }
        self.is_stopped = true;
        (self.hold.is_held, self.hold.wants_step) = (false, false);
        self.hold.door.clear();
        let first = self.runs.iter().filter(|(_, run)| run.parent.is_none());
        let first: Vec<_> = first.map(|(number, _)| *number).collect();
        for run in first {
            self.worsen(run, AyazResult::Failed, "the world stopped".to_string());
            if self.is_ending(run) { self.conclude(run) } else { self.end(run) }
        }
        // Those that a script had stopped, and that were still clearing away.
        for run in self.runs.keys().copied().collect::<Vec<_>>() {
            self.conclude(run);
        }
    }

    /// Before the start nobody looks.
    pub(crate) fn settle_if_started(&mut self) {
        if self.is_started {
            self.settle();
        }
    }

    /// Lets everything happen that follows from what has changed, until nothing more does.
    pub(crate) fn settle(&mut self) {
        // A command may speak; the loop that runs already hears it.
        if self.is_settling {
            return;
        }
        self.is_settling = true;
        while !self.is_stopped && self.settle_once() {}
        self.is_settling = false;
    }

    /// The next thing that follows. When there is none any more, the answer is no.
    fn settle_once(&mut self) -> bool {
        if let Some(at) = self.over_and_open() {
            self.close_open(at);
        } else if let Some(run) = self.ready_to_go() {
            self.go(run);
        } else if !self.changed.is_empty() || self.looks_at_all {
            self.look();
        } else if let Some(happened) = self.events.pop_front() {
            self.hear(happened);
        } else if let Some(last) = self.newly_waiting.pop() {
            // Only now is it sure that nothing is on its way to one of them.
            self.break_ring(last);
        } else {
            return false;
        }
        true
    }

    /// An order that is over and that nobody awaits. While the scripts are held, it waits too.
    fn over_and_open(&self) -> Option<usize> {
        let is_over = self.open.iter().position(|own| self.is_over(own.ticket));
        is_over.filter(|_| !self.hold.is_held)
    }

    /// Whoever can go on. While the scripts are held, only he can who waits for another script.
    fn ready_to_go(&self) -> Option<u64> {
        let waits_for_script = |run: &u64| {
            let wait = self.runs.get(run).and_then(|run| run.wait.as_ref());
            matches!(wait, Some(AyazWait::Side(_)))
        };
        let mut all = self.awaiting.iter().copied();
        all.find(|run| self.is_ready(*run) && (!self.hold.is_held || waits_for_script(run)))
    }

    /// An order that nobody awaits is over.
    pub(crate) fn close_open(&mut self, at: usize) {
        let own = self.open.remove(at);
        // The script has given it up, but the gate opened all the same.
        if !own.counts || !self.runs.contains_key(&own.run) {
            let outcome = self.underway.remove(&own.ticket).and_then(|own| own.outcome);
            self.follow(&own.call, own.thing, &outcome.unwrap_or(Ok(false)));
            return;
        }
        let flawed = AyazResult::Flawed;
        self.close(own.run, &own.call, &own.place, own.thing, own.ticket, flawed, None);
        if let Some(run) = self.runs.get_mut(&own.run) {
            run.open = run.open.saturating_sub(1);
            if run.is_ending {
                self.conclude(own.run);
            }
        }
    }
}
