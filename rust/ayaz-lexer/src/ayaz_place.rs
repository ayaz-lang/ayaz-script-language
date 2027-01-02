use crate::{AyazError, AyazMessage};
use std::sync::Arc;

/// Where something stands in a page. Line and column start at 1, as people count.
///
/// The column is counted as editors count it, in units of UTF-16: a letter is one, an emoji two.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AyazPlace {
    /// The page, as `castle/gate/Gate.ayaz`. All places of a page share this one text.
    pub file: Arc<str>,
    /// Which line of the page.
    pub line: usize,
    /// Which column of the line.
    pub column: usize,
    /// The whole line as it is written, to show it beside the mistake.
    pub text: Arc<str>,
}

impl AyazPlace {
    /// Says that something is wrong here. This is how all mistakes are made, so none is without a
    /// place.
    pub fn error(&self, message: impl Into<AyazMessage>) -> AyazError {
        let said = message.into();
        debug_assert!(said.code > 0, "a mistake without a number: {said}");
        AyazError { message: said.to_string(), said: Box::new(said), place: self.clone() }
    }
}
