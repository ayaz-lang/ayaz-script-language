use crate::ayaz_run::AyazWait;
use crate::{AyazRefusal, AyazRuntime};
use ayaz_lexer::AyazNumber;
use std::collections::VecDeque;

/// Something that the host has said while the scripts were held.
type AyazAtDoor = Box<dyn FnOnce(&mut AyazRuntime) + Send>;

/// Whether somebody holds the scripts, to go through them step by step.
///
/// Only the scripts can be held. What the host does goes on, with its own clock; its news wait at
/// the door until it is their turn.
#[derive(Default)]
pub(crate) struct AyazHold {
    /// Whether the time of the scripts stands still.
    pub is_held: bool,
    /// Whether somebody wants one step, and it is not done yet.
    pub wants_step: bool,
    /// Whether somebody speaks by hand. He is heard at once, also while the scripts are held.
    pub is_speaking: bool,
    /// Those that stand in front of a line, in the order in which they came there.
    pub before: Vec<u64>,
    /// What waits at the door.
    pub door: VecDeque<AyazAtDoor>,
}

/// How the time of the scripts stands, for whoever shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazPace {
    /// Whether somebody holds them.
    pub is_held: bool,
    /// Whether time passes for them. While a step waits for work of the host, it does.
    pub flows: bool,
    /// Whether a step is wanted, and not done yet.
    pub wants_step: bool,
    /// How much waits at the door.
    pub door: usize,
    /// Who does the next step, and in which line.
    pub next: Option<(u64, usize)>,
}

/// Holds the scripts. It is for trying things out, and never for a game that others play.
impl AyazRuntime {
    /// How the time stands.
    pub fn pace(&self) -> AyazPace {
        let hold = &self.hold;
        let line = |run: &u64| Some((*run, self.runs.get(run)?.held_at?));
        AyazPace {
            is_held: hold.is_held,
            flows: !self.is_stopped && (!hold.is_held || hold.wants_step),
            wants_step: hold.wants_step,
            door: hold.door.len(),
            next: hold.before.first().and_then(line),
        }
    }

    /// From now on the time of the scripts stands still, and `advance` does not move it. Each of
    /// them stops in front of its next line.
    pub fn hold(&mut self) {
        self.hold.is_held = !self.is_stopped;
    }

    /// Everybody goes on, and what waited at the door comes in.
    pub fn go_on(&mut self) {
        if !self.hold.is_held {
            return;
        }
        (self.hold.is_held, self.hold.wants_step) = (false, false);
        self.is_settling = true;
        for run in self.hold.before.clone() {
            self.go(run);
        }
        self.is_settling = false;
        while !self.hold.is_held && !self.is_stopped {
            let Some(news) = self.hold.door.pop_front() else { break };
            news(self);
        }
        self.settle();
    }

    /// One line of one script, or else the next thing that happens. It is done at the next
    /// `advance`. Whoever is not held yet is held from now on.
    pub fn step_on(&mut self) {
        if self.hold.is_held { self.hold.wants_step = true } else { self.hold() }
    }

    /// Whether what the host says has to wait.
    pub(crate) fn is_at_the_door(&self) -> bool {
        self.hold.is_held && self.is_started && !self.is_settling && !self.hold.is_speaking
    }

    /// Lets it wait there.
    pub(crate) fn wait_at_the_door(&mut self, say: impl FnOnce(&mut Self) + Send + 'static) {
        self.hold.door.push_back(Box::new(say));
    }

    /// What is said by hand is heard at once.
    pub(crate) fn speak<T>(&mut self, say: impl FnOnce(&mut Self) -> T) -> T {
        let before = std::mem::replace(&mut self.hold.is_speaking, true);
        let answer = say(self);
        self.hold.is_speaking = before;
        answer
    }

    /// While they are held, `advance` comes here.
    pub(crate) fn advance_held(&mut self, time: AyazNumber) -> Result<(), AyazRefusal> {
        if self.hold.wants_step {
            self.creep(time);
        }
        self.ring();
        self.settle();
        Ok(())
    }

    /// Tries to do the step that somebody wants. The work of the host cannot be hurried; as long as
    /// it takes, the step waits, and time passes.
    fn creep(&mut self, time: AyazNumber) {
        let mut next = self.hold.before.first().or(self.breathing.first()).copied();
        if next.is_none() {
            while let Some(at) = self.open.iter().position(|own| self.is_over(own.ticket)) {
                self.close_open(at);
            }
            next = self.awaiting.iter().copied().find(|run| self.is_ready(*run));
        }
        if next.is_none()
            && let Some(news) = self.hold.door.pop_front()
        {
            self.hold.wants_step = false;
            self.speak(news);
            return;
        }
        if next.is_none() {
            let due = self.clock.timed.first().copied();
            let end = self.clock.after(time);
            if self.works_outside() && due.is_none_or(|(due, _)| due > end) {
                self.pass(end);
                return;
            }
            if let Some((due, run)) = due {
                self.pass_to(due);
                next = Some(run);
            }
        }
        self.hold.wants_step = false;
        let Some(next) = next else { return self.settle() };
        self.go_one(next);
        // A `wait` that keeps nobody else busy is one step, from its beginning to its end.
        let due = self.clock.timed.first().filter(|(_, run)| *run == next).copied();
        let Some((due, _)) = due else { return };
        if self.hold.before.is_empty() && !self.works_outside() {
            self.pass_to(due);
            self.go_one(next);
        }
    }

    /// The clock goes to this moment, if it is not there yet.
    fn pass_to(&mut self, due: AyazNumber) {
        if due > self.clock.now {
            self.pass(due);
        }
    }

    /// One script goes on, and then everything that follows from it.
    fn go_one(&mut self, run: u64) {
        self.is_settling = true;
        self.go(run);
        self.is_settling = false;
        self.settle();
    }

    /// Whether the host is busy with something for a script.
    fn works_outside(&self) -> bool {
        let is_order = |run: &u64| {
            let wait = self.runs.get(run).and_then(|run| run.wait.as_ref());
            matches!(wait, Some(AyazWait::Order(..)))
        };
        !self.open.is_empty() || self.awaiting.iter().any(is_order)
    }

    /// A script stands in front of a line, and somebody has to let it go on.
    pub(crate) fn stand_before(&mut self, number: u64, line: usize) {
        if let Some(run) = self.runs.get_mut(&number) {
            run.held_at = Some(line);
            run.wait = None;
            self.hold.before.push(number);
        }
    }

    /// The work is through. Whoever goes step by step sees how it went before `finally` is done.
    /// When there is nothing to see, the answer is no.
    pub(crate) fn stands_before_the_end(&mut self, number: u64) -> bool {
        let Some(run) = self.runs.get_mut(&number).filter(|_| self.hold.is_held) else {
            return false;
        };
        let line = run.body.finally.first().map(|line| line.place.line);
        let Some(line) = line.filter(|_| !run.is_through) else { return false };
        run.is_through = true;
        self.stand_before(number, line);
        true
    }
}
