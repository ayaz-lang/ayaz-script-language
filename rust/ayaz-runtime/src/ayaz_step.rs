use ayaz_lexer::AyazNumber;
use ayaz_parser::AyazResult;

/// Something that the host should know, and that no script tells him.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AyazNews {
    /// A script is over.
    Ended {
        /// Its name.
        script: String,
        /// Whom it was about, when its `trigger` asks which one it was.
        about: Option<String>,
        /// How it went.
        result: AyazResult,
        /// Why, when it was not flawless.
        why: Vec<String>,
    },
    /// A `trigger` or a `wait until` needed something that nobody has written. Such a script sleeps
    /// on, because no answer is made up for it. It is told once.
    Missed(String),
    /// The time of a `repeat` is over, and it stands in the middle of its block.
    Late(String),
}

/// One step of a script while it runs, for whoever wants to watch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazStep {
    /// The number of the run. The same script may run more than once.
    pub run: u64,
    /// The whole address of the script.
    pub script: String,
    /// What happened.
    pub mark: AyazMark,
    /// In which line.
    pub line: usize,
    /// When, in seconds since the beginning.
    pub now: AyazNumber,
    /// Why it failed, which way was taken, or how a condition stands: `2 >= 3`.
    pub text: Option<String>,
    /// Whom it is about: the one to whom it has happened, when the script begins, or the one whose
    /// turn it is, in an `each`.
    pub who: Option<String>,
    /// When it goes on, if that is known.
    pub until: Option<AyazNumber>,
    /// Who has started this script. Without him it woke up by itself.
    pub parent: Option<u64>,
    /// How the script went, when it is over.
    pub result: Option<AyazResult>,
}

/// What can happen to a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AyazMark {
    /// The script begins.
    Began,
    /// The line is reached.
    Reached,
    /// It stands here.
    Waits,
    /// The command that is awaited here has told of something.
    Told,
    /// The time is over, and it goes on trying.
    Late,
    /// It is done.
    Done,
    /// It was not done.
    Flawed,
    /// It has failed.
    Failed,
    /// The script is over.
    Ended,
}
