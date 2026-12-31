use crate::ayaz_json::AyazJson;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::Duration;

/// What comes from outside while a project runs.
#[derive(Debug, Clone, PartialEq)]
pub enum AyazHeard {
    /// Somebody has written a line on the keyboard.
    Written(String),
    /// Nobody writes there any more.
    End,
    /// Somebody has said something in the drawing.
    Said(String),
    /// He holds the scripts, or lets them go.
    Hold(bool),
    /// He wants one step.
    Step,
    /// He stops it all.
    Stop,
    /// The drawing is gone.
    Gone,
    /// The page in the browser has said something.
    Page(AyazJson),
    /// Whoever looked at the page has left.
    Left,
}

/// Hears the keyboard, the drawing and the page. Whoever waits for one of them can do nothing else
/// meanwhile, so each has a thread of its own, and here all of it comes together, one after the
/// other. Only whoever reads here ever touches the scripts.
pub struct AyazHearing {
    /// The way in.
    way_in: Sender<AyazHeard>,
    /// What has come.
    heard: Receiver<AyazHeard>,
}

impl Default for AyazHearing {
    /// Nobody speaks yet.
    fn default() -> Self {
        Self::new()
    }
}

impl AyazHearing {
    /// Nobody speaks yet.
    pub fn new() -> Self {
        let (way_in, heard) = channel();
        Self { way_in, heard }
    }

    /// A way in for one more who speaks.
    pub fn way_in(&self) -> Sender<AyazHeard> {
        self.way_in.clone()
    }

    /// The next thing that is said, or nothing when none has come in this time.
    pub fn next(&self, time: Duration) -> Option<AyazHeard> {
        match self.heard.recv_timeout(time) {
            Ok(heard) => Some(heard),
            Err(RecvTimeoutError::Timeout) => None,
            // It cannot be: one way in lies here.
            Err(RecvTimeoutError::Disconnected) => Some(AyazHeard::End),
        }
    }
}
