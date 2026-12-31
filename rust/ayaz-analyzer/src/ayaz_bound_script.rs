use crate::{
    AyazBoundAbout, AyazBoundCall, AyazBoundCondition, AyazBoundEach, AyazBoundName, AyazSymbolId,
    AyazValueType,
};
use ayaz_lexer::AyazPlace;
use ayaz_parser::{AyazName, AyazResult};
use std::sync::Arc;

/// Several lines, one after the other. Whoever goes through them holds on to them, so they are
/// shared.
pub type AyazBoundBlock = Arc<[AyazBoundStatement]>;

/// What a script does, with all names found. This is what the runtime runs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AyazBoundScript {
    /// What wakes it up.
    pub trigger: Option<AyazBoundCondition>,
    /// Whom the `trigger` is about, when it listens to many. He is the first of the `locals`.
    pub about: Option<AyazBoundAbout>,
    /// Everything that has a name only in this script: first what it is given, and then what others
    /// hand on to it, and what each one of many is called.
    pub locals: Vec<AyazLocal>,
    /// What each input is when nobody gives it. There are as many as there are inputs.
    pub inputs: Vec<Option<AyazBoundName>>,
    /// What it does.
    pub work: AyazBoundBlock,
    /// What it hands on.
    pub outputs: Vec<AyazBoundName>,
    /// What is done at the end.
    pub finally: AyazBoundBlock,
    /// How long all of it may take, and where that stands.
    pub within: Option<(AyazBoundName, AyazPlace)>,
    /// What is surely done, and where it is promised.
    pub promises: Vec<(AyazBoundCall, AyazPlace)>,
    /// The scripts that it starts, in the order of the page.
    pub starts: Vec<AyazBoundStart>,
}

/// Something that has a name only in one script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazLocal {
    /// How it is called: `rest`, or `watch.awake`.
    pub name: AyazName,
    /// What it is.
    pub kind: AyazValueType,
    /// Whether anybody speaks of it.
    pub is_used: bool,
}

/// A script that is started here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazBoundStart {
    /// Which script.
    pub script: AyazSymbolId,
    /// The name that it has here.
    pub name: AyazName,
    /// Whether it runs beside this one.
    pub is_task: bool,
    /// What it is given, one for each of its inputs.
    pub given: Vec<Option<AyazBoundName>>,
    /// Where in `locals` that begins what it hands on.
    pub outputs: usize,
}

/// One thing that is done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazBoundStatement {
    /// Where it begins.
    pub place: AyazPlace,
    /// What is done.
    pub action: AyazBoundAction,
}

/// What can be done. It is the same as `AyazAction`, and a start is a number in
/// `AyazBoundScript::starts`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AyazBoundAction {
    /// Says something, and goes on.
    Call(AyazBoundCall),
    /// Does nothing for so long.
    WaitTime(AyazBoundName),
    /// Goes on when it is so.
    WaitUntil(Arc<AyazBoundCondition>),
    /// Says something, and goes on when it is done.
    AwaitCall {
        /// What is said.
        call: AyazBoundCall,
        /// How long it may take.
        within: Option<AyazBoundName>,
        /// What is done when something happens on the way: its names, and what then.
        on: Vec<AyazBoundTold>,
    },
    /// Goes on when a script is over. If it does not run yet, it is started.
    AwaitScript(usize, Vec<AyazBoundCase>),
    /// Starts a script that runs beside this one.
    Task(usize),
    /// What is done, depending on how the script itself went.
    On(Vec<AyazBoundCase>),
    /// The first question that is so decides what is done, and otherwise the last part is.
    If(Vec<AyazBoundBranch>, AyazBoundBlock),
    /// Again and again.
    Repeat(Box<AyazBoundRepeat>),
    /// Once for each of many.
    Each(Box<AyazBoundEach>),
}

/// A question: where it stands, what it asks, and what is done when it is so.
pub type AyazBoundBranch = (AyazPlace, AyazBoundCondition, AyazBoundBlock);

/// What is done when something happens on the way: its names, and what then.
pub type AyazBoundTold = (Vec<String>, AyazBoundBlock);

/// What is done when a script went in one of these ways.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazBoundCase {
    /// How it went.
    pub results: Vec<AyazResult>,
    /// What is done then.
    pub inside: AyazBoundBlock,
}

/// Again and again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazBoundRepeat {
    /// How often, or how often at most.
    pub turns: Option<AyazBoundName>,
    /// What has to be so before it is over.
    pub until: Option<AyazBoundCondition>,
    /// Where the question stands, when it stands below. Then it is asked only after a round.
    pub below: Option<AyazPlace>,
    /// How long it may take.
    pub within: Option<AyazBoundName>,
    /// What is done in each round.
    pub inside: AyazBoundBlock,
}

impl AyazBoundAction {
    /// The lines that stand inside of it, block by block.
    pub fn blocks(&self) -> Vec<&AyazBoundBlock> {
        match self {
            Self::AwaitCall { on, .. } => on.iter().map(|(_, inside)| inside).collect(),
            Self::AwaitScript(_, cases) | Self::On(cases) => {
                cases.iter().map(|case| &case.inside).collect()
            }
            Self::If(branches, otherwise) => {
                branches.iter().map(|(_, _, inside)| inside).chain([otherwise]).collect()
            }
            Self::Repeat(own) => vec![&own.inside],
            Self::Each(own) => vec![&own.inside],
            Self::Call(_) | Self::WaitTime(_) | Self::WaitUntil(_) | Self::Task(_) => Vec::new(),
        }
    }
}
