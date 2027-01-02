use crate::{AyazMessage, AyazPlace};
use std::fmt::{Display, Formatter, Result};

/// A mistake in a script: what is wrong, and where.
///
/// The engine never falls over a wrong script. It gives back one of these, and it is to teach:
/// whoever reads it knows what to write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazError {
    /// What is wrong and what to do about it, in words for somebody who is learning.
    pub message: String,
    /// The same with its number and its parts, for whoever says it in another language.
    pub said: Box<AyazMessage>,
    /// Where it stands, so that an editor can mark it.
    pub place: AyazPlace,
}

impl AyazError {
    /// The same as it is shown to people, with its number in front of the message:
    /// `ev.ayaz, line 1: AYAZ1010: A name starts with a letter.`
    pub fn numbered(&self) -> String {
        let message = format!("{}: {}", self.said.name(), self.message);
        Self { message, ..self.clone() }.to_string()
    }
}

/// Shows the message, the line of the script, and a mark under the place:
///
/// ```
/// # use ayaz_lexer::{AyazLexer, AyazVocabulary};
/// let (_, mistakes) = AyazLexer::new("ev.ayaz", "fun _open()",
/// &AyazVocabulary::standard()).read();
/// let shown = [
///     "ev.ayaz, line 1: A name starts with a letter.",
///     "",
///     "   fun _open()",
///     "       ^",
/// ];
/// assert_eq!(mistakes[0].to_string(), shown.join("\n"));
/// ```
impl Display for AyazError {
    /// A tab would move the mark away from its place, so it is shown as one space.
    fn fmt(&self, out: &mut Formatter) -> Result {
        let AyazPlace { file, line, column, text } = &self.place;
        let (text, space) = (text.replace('\t', " "), " ".repeat(column.saturating_sub(1)));
        write!(out, "{file}, line {line}: {}\n\n   {text}\n   {space}^", self.message)
    }
}

/// Lets a program in Rust treat it as it treats every other error.
impl std::error::Error for AyazError {}
