use crate::ayaz_order::AyazTicket;
use crate::{AyazArgument, AyazFact, AyazKey, AyazThing};
use ayaz_analyzer::{
    AyazBoundBlock, AyazBoundCall, AyazBoundCondition, AyazBoundName, AyazBoundScript, AyazSymbolId,
};
use ayaz_lexer::{AyazNumber, AyazPlace};
use ayaz_parser::AyazResult;
use std::sync::Arc;

/// One script that is running now.
#[derive(Debug, Clone)]
pub(crate) struct AyazRun {
    /// Which script.
    pub script: AyazSymbolId,
    /// What it does.
    pub body: Arc<AyazBoundScript>,
    /// How it went up to now.
    pub result: AyazResult,
    /// Why it is not flawless.
    pub why: Vec<String>,
    /// What the host has really done for it.
    pub did: Vec<AyazBoundCall>,
    /// What stands behind each of its own names, as far as it is known.
    pub given: Vec<Option<AyazArgument>>,
    /// What it hands on.
    pub output: Vec<AyazArgument>,
    /// Where it stands: the innermost block is the last one.
    pub frames: Vec<AyazFrame>,
    /// For what it waits.
    pub wait: Option<AyazWait>,
    /// The line where it waits.
    pub place: AyazPlace,
    /// On what it hangs while it stands at a `wait until`.
    pub keys: Vec<AyazKey>,
    /// When the wait is over, if it is one for a time.
    pub due: Option<AyazNumber>,
    /// The line in front of which it stands while somebody holds it.
    pub held_at: Option<usize>,
    /// Whether somebody has just let it go on from there.
    pub is_let: bool,
    /// Whether its work is through, and only `finally` is left.
    pub is_through: bool,
    /// Whether it is clearing away already.
    pub is_ending: bool,
    /// Whether its time is over.
    pub is_late: bool,
    /// How many of its commands are not over: those of `work` first, and then those of `finally`
    /// and the scripts that it has stopped.
    pub open: usize,
    /// When its time began.
    pub since: AyazNumber,
    /// When its time is over.
    pub end: Option<AyazNumber>,
    /// How often it went round in the same moment, and in which.
    pub rounds: (usize, Option<AyazNumber>),
    /// The scripts that it starts.
    pub sides: Vec<AyazSide>,
    /// Who has started it, and which of his sides it is.
    pub parent: Option<(u64, usize)>,
}

impl AyazRun {
    /// Stands in front of the first line.
    pub fn new(
        script: AyazSymbolId,
        body: Arc<AyazBoundScript>,
        given: Vec<Option<AyazArgument>>,
        parent: Option<(u64, usize)>,
        place: AyazPlace,
    ) -> Self {
        let mut own = Self {
            script,
            result: AyazResult::Flawless,
            why: Vec::new(),
            did: Vec::new(),
            given,
            output: Vec::new(),
            frames: vec![AyazFrame::Rest, AyazFrame::Block(body.work.clone(), 0)],
            wait: None,
            place,
            keys: Vec::new(),
            due: None,
            held_at: None,
            is_let: false,
            is_through: false,
            is_ending: false,
            is_late: false,
            open: 0,
            since: 0.into(),
            end: None,
            rounds: (0, None),
            sides: vec![AyazSide::default(); body.starts.len()],
            parent,
            body,
        };
        own.given.resize(own.body.locals.len(), None);
        own
    }

    /// It is not flawless any more. It never gets better again.
    pub fn worsen(&mut self, result: AyazResult, why: String) {
        self.result = self.result.max(result);
        self.why.push(why);
    }

    /// Whether it can go on no more.
    pub fn has_failed(&self) -> bool {
        self.result == AyazResult::Failed
    }
}

/// A script that was started, seen from the one that has started it.
#[derive(Debug, Clone, Default)]
pub(crate) struct AyazSide {
    /// The number of its run, when it has begun.
    pub run: Option<u64>,
    /// How it went, when it is over.
    pub result: Option<AyazResult>,
    /// Whether somebody waits for it, or has.
    pub is_awaited: bool,
    /// Whether it was stopped, because the one that has started it was over.
    pub was_stopped: bool,
}

/// One block in which a script stands, and where in it. They lie on each other like plates: only
/// the uppermost goes on, and when it is through, the one below it does.
#[derive(Debug, Clone)]
pub(crate) enum AyazFrame {
    /// Lines, and which is the next.
    Block(AyazBoundBlock, usize),
    /// A wait is over, and that has still to be told of this line.
    Waited(usize),
    /// A script is awaited: the line, and which side it is.
    Side(AyazBoundBlock, usize, usize),
    /// The next question of an `if`: the line, and which question it is.
    Branch(AyazBoundBlock, usize, usize),
    /// A command is awaited.
    Order(Box<AyazAwaited>),
    /// Something is done again and again.
    Round(Box<AyazRound>),
    /// Something is done for each of many.
    Through(Box<AyazThrough>),
    /// Behind the last line: the commands that were given without `await` are not over yet.
    Rest,
}

/// A command that is awaited.
#[derive(Debug, Clone)]
pub(crate) struct AyazAwaited {
    /// The block in which it stands.
    pub block: AyazBoundBlock,
    /// In which line of it.
    pub at: usize,
    /// Which order it is.
    pub ticket: AyazTicket,
    /// By when it has to be over.
    pub due: Option<AyazNumber>,
    /// How long that is.
    pub limit: AyazNumber,
}

/// A `repeat` in which a script stands. How often and how long is asked once, at the beginning. So
/// the goal does not move while it goes round.
#[derive(Debug, Clone)]
pub(crate) struct AyazRound {
    /// The block in which it stands.
    pub block: AyazBoundBlock,
    /// In which line of it.
    pub at: usize,
    /// How often it has to go round.
    pub turns: AyazNumber,
    /// How long it may take.
    pub within: AyazNumber,
    /// When that is over.
    pub due: Option<AyazNumber>,
    /// How often it went round.
    pub done: u32,
    /// Whether it takes a breath, and the round begins after it.
    pub is_breathing: bool,
}

/// An `each` in which a script stands. Who is there is looked at once, at the beginning.
#[derive(Debug, Clone)]
pub(crate) struct AyazThrough {
    /// The block in which it stands.
    pub block: AyazBoundBlock,
    /// In which line of it.
    pub at: usize,
    /// Whose they are.
    pub source: AyazFact,
    /// Those whose turn is still to come, the last one first.
    pub left: Vec<AyazThing>,
    /// How often it had been written who is there, when it looked last.
    pub turns: u64,
    /// Whether one of them has had his turn already.
    pub has_begun: bool,
}

/// For what a script waits.
#[derive(Debug, Clone)]
pub(crate) enum AyazWait {
    /// For a time.
    Time(AyazBoundName),
    /// For something to be so, or to happen.
    Until(Arc<AyazBoundCondition>),
    /// It has gone round very often without any time passing, and lets the others have a turn.
    Breath,
    /// For a command, and by when it has to be over.
    Order(AyazTicket, AyazBoundCall, Option<AyazNumber>),
    /// For a script.
    Side(usize),
    /// For all commands that are still open.
    Rest,
    /// For nothing: somebody holds it in front of this line.
    Held(usize),
}

/// A command that nobody awaits, and that is not over.
#[derive(Debug, Clone)]
pub(crate) struct AyazOpen {
    /// Who has given it.
    pub run: u64,
    /// What was said.
    pub call: AyazBoundCall,
    /// Where.
    pub place: AyazPlace,
    /// To whom.
    pub thing: Option<AyazThing>,
    /// Which order it is.
    pub ticket: AyazTicket,
    /// Whether its script still wants to know how it went.
    pub counts: bool,
}
