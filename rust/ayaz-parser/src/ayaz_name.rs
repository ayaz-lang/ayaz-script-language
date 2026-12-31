use ayaz_lexer::{AyazPlace, AyazToken};
use std::fmt::{Display, Formatter, Result};

/// A word that somebody has chosen, and where it stands. Whether it is known, the analyzer asks.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AyazName {
    /// The word itself.
    pub text: String,
    /// Where it stands, for whoever has to say something about it.
    pub place: AyazPlace,
}

impl From<&AyazToken> for AyazName {
    /// Takes over what the lexer has found.
    fn from(token: &AyazToken) -> Self {
        Self { text: token.text.clone(), place: token.place.clone() }
    }
}

impl Display for AyazName {
    /// Only the word; the place is for the mistakes.
    fn fmt(&self, out: &mut Formatter) -> Result {
        out.write_str(&self.text)
    }
}
