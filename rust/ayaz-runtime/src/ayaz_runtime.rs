//! The fourth part of the engine: it runs the scripts. The analyzer has found out what every
//! sentence means; here it happens.
//!
//! There are three of them who do it together, and a runtime has one of each:
//!
//! * the memory (`ayaz_memory.rs`) is the notebook. The host writes, and the scripts read;
//! * the scheduler (`ayaz_scheduler.rs`) says whose turn it is;
//! * the clock (`ayaz_clock.rs`) holds the time. It stands still until the host moves it.
//!
//! The host is the program around the scripts: a game, a robot, a page. It tells what happens, and
//! it does the work. This engine never looks outside by itself: it asks no clock, opens no file and
//! starts no thread.
//!
//! Whoever wants to read it all begins with `AyazThing`, `AyazArgument` and `AyazOrder`, then goes
//! to `ayaz_run.rs`, which says where a script stands, to `ayaz_scheduler.rs` and to
//! `ayaz_walk.rs`, where a script goes from line to line, and last to `ayaz_ending.rs`.

/// Something that is handed over.
mod ayaz_argument;
/// At what a script looks.
mod ayaz_asked;
/// The same, line by line.
mod ayaz_asked_line;
/// Asks for what a line needs.
mod ayaz_asking;
/// An empty notebook, and nobody has begun.
mod ayaz_beginning;
/// When something is due.
mod ayaz_clock;
/// How a script comes to its end.
mod ayaz_ending;
/// Finds out whom the host means.
mod ayaz_finding;
/// A `where` or the question of an `if`, for a drawing.
mod ayaz_gate;
/// `repeat`.
mod ayaz_going_round;
/// Goes through many things.
mod ayaz_going_through;
/// Somebody holds the scripts.
mod ayaz_holding;
/// The place from which the host speaks.
mod ayaz_home;
/// For what the scripts listen.
mod ayaz_listening;
/// Everybody looks at what is new.
mod ayaz_looking;
/// How the measures stand, for a drawing.
mod ayaz_measured;
/// Works out measures.
mod ayaz_measurement;
/// The notebook.
mod ayaz_memory;
/// Scripts that ask which one it was.
mod ayaz_naming;
/// Something that a script tells somebody to do.
mod ayaz_order;
/// Gives orders to the host, and hears how they went.
mod ayaz_ordering;
/// The way in for other threads.
mod ayaz_post;
/// How the questions of the scripts stand, for a drawing.
mod ayaz_questioned;
/// Scripts that wait for each other in a ring.
mod ayaz_ring;
/// One script that is running.
mod ayaz_run;
/// What a person writes.
mod ayaz_saying;
/// Who goes on, and when.
mod ayaz_scheduler;
/// Looks at the world in one moment.
mod ayaz_sight;
/// A script starts another one.
mod ayaz_starting;
/// What the host hears.
mod ayaz_step;
/// Somebody or something.
mod ayaz_thing;
/// Who looks at what.
mod ayaz_tree;
/// For what a script waits.
mod ayaz_waiting;
/// A script goes from line to line.
mod ayaz_walk;
/// Tells what happens.
mod ayaz_watching;
/// The host writes into the notebook.
mod ayaz_writing;

pub use ayaz_argument::{AyazArgument, AyazArgumentValue};
pub use ayaz_asked::{AyazAsk, AyazAsked};
pub use ayaz_gate::{AyazGate, AyazGateSign, AyazStand};
pub use ayaz_holding::AyazPace;
pub use ayaz_home::{AyazHome, AyazRefusal};
pub use ayaz_listening::AyazListened;
pub use ayaz_measured::{AyazMeasured, AyazMember};
pub use ayaz_order::{AyazOrder, AyazTicket, AyazWork, AyazWorker};
/// How a script went. It stands in the news, so whoever hears them needs it too.
pub use ayaz_parser::AyazResult;
pub use ayaz_post::AyazPost;
pub use ayaz_questioned::AyazQuestioned;
pub use ayaz_step::{AyazMark, AyazNews, AyazStep};
pub use ayaz_thing::{AyazFact, AyazKey, AyazThing};
pub use ayaz_tree::AyazTree;

use ayaz_analyzer::{AyazModel, AyazOfferId, AyazSymbolId};
use ayaz_clock::AyazClock;
use ayaz_holding::AyazHold;
use ayaz_lexer::{AyazNumber, AyazVocabulary};
use ayaz_memory::AyazMemory;
use ayaz_order::AyazUnderway;
use ayaz_run::{AyazOpen, AyazRun};
use ayaz_sight::AyazSilence;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::sync::Arc;

/// Whoever hears the news.
type AyazListener = Arc<dyn Fn(AyazNumber, &AyazNews) + Send + Sync>;
/// Whoever watches every step.
type AyazWatcher = Arc<dyn Fn(&AyazStep) + Send + Sync>;

/// The scripts of a project, waiting. A game makes one for each player; then everything that a
/// script reads belongs to him.
///
/// ```
/// use ayaz_analyzer::AyazAnalyzer;
/// use ayaz_lexer::{AyazLexer, AyazVocabulary};
/// use ayaz_parser::{AyazParser, AyazProject};
/// use ayaz_runtime::{AyazNews, AyazRuntime, AyazWork};
///
/// let text = "package @my.@house
/// type Door
///    event knocked
///    fun open()
/// end type
/// def Door door
/// script LetIn
///    trigger
///       door.knocked
///    end trigger
///    work
///       await door.open()
///    end work
/// end script";
/// let words = AyazVocabulary::standard();
/// let (lines, _) = AyazLexer::new("my/house/House.ayaz", text, &words).read();
/// let (page, _) = AyazParser::new("my/house/House.ayaz", &words).read(lines);
/// let (model, mistakes) = AyazAnalyzer::new(&AyazProject::new(page), &words).read();
/// assert!(mistakes.is_empty());
///
/// let mut runtime = AyazRuntime::new(model.into(), words.into());
/// runtime.listen(|now, news| println!("{now} {news:?}"));
/// // From now on the host stands in the house, and says "door" to its door.
/// let house = "@my.@house";
/// runtime.at(house).on("Door.open", |_, order| {
///     assert_eq!(order.owner(), "door");
///     AyazWork::Done
/// }).unwrap();
/// runtime.start().unwrap();
/// runtime.at(house).fire("door.knocked").unwrap();
/// ```
pub struct AyazRuntime {
    /// All that the analyzer has found out.
    pub(crate) model: Arc<AyazModel>,
    /// How the words of the language are written here.
    pub(crate) vocabulary: Arc<AyazVocabulary>,
    /// Who looks at what.
    pub(crate) tree: Arc<AyazTree>,
    /// Who does which function.
    pub(crate) workers: HashMap<AyazOfferId, AyazWorker>,
    /// The notebook.
    pub(crate) memory: AyazMemory,
    /// What every measure is, until something changes on which it hangs.
    pub(crate) values: RefCell<HashMap<AyazSymbolId, Result<AyazNumber, AyazSilence>>>,
    /// The time.
    pub(crate) clock: AyazClock,
    /// All scripts that run, by the order in which they began.
    pub(crate) runs: BTreeMap<u64, AyazRun>,
    /// The number of the next one.
    pub(crate) next_run: u64,
    /// How often each script runs now.
    pub(crate) running: HashMap<AyazSymbolId, usize>,
    /// Those that wait for a command, for a script, or for all that is open.
    pub(crate) awaiting: BTreeSet<u64>,
    /// Those that stand at a `wait until`, by what they hang on.
    pub(crate) until: HashMap<AyazKey, BTreeSet<u64>>,
    /// Those that take a breath in the middle of many rounds.
    pub(crate) breathing: Vec<u64>,
    /// Those that have just begun to wait for the end of a script.
    pub(crate) newly_waiting: Vec<u64>,
    /// The scripts whose `trigger` was so when they looked last, and for whom, when they are about
    /// somebody.
    pub(crate) was_so: HashSet<(usize, Option<AyazThing>)>,
    /// The scripts that run for somebody now.
    pub(crate) busy: HashSet<(AyazSymbolId, AyazThing)>,
    /// Those who have come since everybody looked.
    pub(crate) newcomers: Vec<AyazThing>,
    /// Of each script: how often it woke up without any time passing, and for whom.
    pub(crate) wakes: HashMap<(usize, Option<AyazThing>), usize>,
    /// The commands that nobody awaits and that are not over.
    pub(crate) open: Vec<AyazOpen>,
    /// All commands that are on their way.
    pub(crate) underway: HashMap<AyazTicket, AyazUnderway>,
    /// The number of the next command.
    pub(crate) next_ticket: u64,
    /// What has happened and was not looked at yet.
    pub(crate) events: VecDeque<AyazKey>,
    /// What happens in this very moment.
    pub(crate) happened: Option<AyazKey>,
    /// What has changed since everybody looked.
    pub(crate) changed: HashSet<AyazKey>,
    /// Whether everybody has to look.
    pub(crate) looks_at_all: bool,
    /// What was missed already. It is told once.
    pub(crate) missed: HashSet<String>,
    /// Whether it has started.
    pub(crate) is_started: bool,
    /// Whether it is over.
    pub(crate) is_stopped: bool,
    /// Whether somebody goes through all that follows. Whoever speaks meanwhile is heard by him.
    pub(crate) is_settling: bool,
    /// Whether somebody holds the scripts.
    pub(crate) hold: AyazHold,
    /// Whether a script went on or something was said since somebody has asked.
    pub(crate) has_moved: bool,
    /// The letters from other threads.
    pub(crate) post: ayaz_post::AyazLetterbox,
    /// Whoever hears the news.
    pub(crate) listener: Option<AyazListener>,
    /// Whoever watches every step.
    pub(crate) watcher: Option<AyazWatcher>,
}

impl AyazRuntime {
    /// All that is known about the project.
    pub fn model(&self) -> &AyazModel {
        &self.model
    }

    /// Hears the news, and when it was: a script is over, or something was missed.
    pub fn listen(&mut self, listener: impl Fn(AyazNumber, &AyazNews) + Send + Sync + 'static) {
        self.listener = Some(Arc::new(listener));
    }

    /// Watches every single step. As long as nobody does, nothing is worked out for it.
    pub fn watch(&mut self, watcher: impl Fn(&AyazStep) + Send + Sync + 'static) {
        self.watcher = Some(Arc::new(watcher));
    }

    /// Stands in a package, such as `@my.game.@home`, and speaks from there. A short name means the
    /// one that lies in this package, and nobody else. `main.ayaz` is at home in `""`.
    pub fn at<'a>(&'a mut self, package: &'a str) -> AyazHome<'a> {
        AyazHome::new(self, package)
    }

    /// The way in for another thread. What is said there waits for the next `advance`.
    pub fn post(&self) -> AyazPost {
        self.post.address()
    }

    /// The seconds since the beginning.
    pub fn now(&self) -> AyazNumber {
        self.clock.now
    }

    /// Whether it was stopped.
    pub fn is_stopped(&self) -> bool {
        self.is_stopped
    }
}
