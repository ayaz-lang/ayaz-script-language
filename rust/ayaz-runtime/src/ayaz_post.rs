use crate::{AyazRuntime, AyazTicket, AyazWork};
use std::sync::mpsc::{Receiver, Sender, channel};

/// Something that another thread wants to say.
type AyazLetter = Box<dyn FnOnce(&mut AyazRuntime) + Send>;

/// The one way in for another thread. A runtime belongs to one at a time; whoever works outside
/// writes a letter, and it waits for the next `AyazRuntime::advance`. They are opened in the order
/// in which they came.
///
/// When the runtime is gone, nobody opens them any more, and nothing happens.
#[derive(Debug, Clone)]
pub struct AyazPost(Sender<AyazLetter>);

impl AyazPost {
    /// Says something to the runtime, as soon as it opens the letter.
    pub fn later(&self, say: impl FnOnce(&mut AyazRuntime) + Send + 'static) {
        // Only a runtime that is gone does not take it, and then there is nobody to tell.
        let _ = self.0.send(Box::new(say));
    }

    /// An order is over.
    pub fn finish(&self, ticket: AyazTicket, work: AyazWork) {
        self.later(move |runtime| runtime.finish(ticket, work));
    }
}

/// Where the letters lie.
#[derive(Debug)]
pub(crate) struct AyazLetterbox {
    /// Whoever wants to write gets one of these.
    sender: Sender<AyazLetter>,
    /// What has come.
    letters: Receiver<AyazLetter>,
}

impl Default for AyazLetterbox {
    /// Empty.
    fn default() -> Self {
        let (sender, letters) = channel();
        Self { sender, letters }
    }
}

impl AyazLetterbox {
    /// Where one can write to.
    pub fn address(&self) -> AyazPost {
        AyazPost(self.sender.clone())
    }

    /// The next letter, if there is one.
    pub fn next(&self) -> Option<AyazLetter> {
        self.letters.try_recv().ok()
    }
}
