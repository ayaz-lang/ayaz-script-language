use crate::{AyazArgument, AyazRefusal, AyazRuntime};
use ayaz_analyzer::AyazOfferId;
use std::collections::VecDeque;
use std::sync::Arc;

/// Says which order is meant, for a host that needs a while. With it he says later that it is done.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AyazTicket(pub(crate) u64);

/// Something that a script tells somebody to do. The host does it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazOrder {
    /// Which order it is.
    pub ticket: AyazTicket,
    /// Which function. `AyazRuntime::model` knows its name and all about it.
    pub offer: AyazOfferId,
    /// What is handed over. The first one is who shall do it.
    pub given: Vec<AyazArgument>,
}

impl AyazOrder {
    /// The name of whoever shall do it.
    pub fn owner(&self) -> &str {
        self.given.first().map(|own| own.name.as_str()).unwrap_or_default()
    }
}

/// How the host has carried out an order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AyazWork {
    /// It is done.
    Done,
    /// It could not be done: the gate is stuck.
    NotDone,
    /// Something is broken, and this is why.
    Broken(String),
    /// It takes a while. `AyazRuntime::finish` says when it is over.
    Later,
}

impl From<Result<(), AyazRefusal>> for AyazWork {
    /// Whoever only writes into the notebook is done with it, unless he has written nonsense.
    fn from(said: Result<(), AyazRefusal>) -> Self {
        said.map_or_else(|AyazRefusal(why)| Self::Broken(why), |()| Self::Done)
    }
}

/// What the host does for one function. It may speak to the runtime meanwhile.
pub type AyazWorker = Arc<dyn Fn(&mut AyazRuntime, &AyazOrder) -> AyazWork + Send + Sync>;

/// How an order ended: done, not done, or broken and why.
pub(crate) type AyazOutcome = Result<bool, AyazBroken>;

/// Why an order is broken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AyazBroken {
    /// What to say to people.
    pub why: String,
    /// Whether it was never given at all, because something was not known.
    pub is_unsaid: bool,
}

/// An order that is on its way.
#[derive(Debug, Clone, Default)]
pub(crate) struct AyazUnderway {
    /// How it ended, as soon as it has.
    pub outcome: Option<AyazOutcome>,
    /// What was told on the way and nobody has looked at yet. Without anybody who listens there is
    /// no list.
    pub told: Option<VecDeque<String>>,
    /// What may be told.
    pub tells: Vec<String>,
    /// The function, for the mistakes.
    pub function: String,
}
