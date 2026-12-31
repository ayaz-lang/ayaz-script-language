use ayaz_lexer::AyazKeyword;

/// How a script went, or a command that somebody waited for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AyazResult {
    /// Everything was done.
    Flawless,
    /// It went on to its end, but something on the way was not done.
    Flawed,
    /// It did not come to its end.
    Failed,
}

impl AyazResult {
    /// The result that this word says, if it says one.
    pub fn of(keyword: Option<AyazKeyword>) -> Option<Self> {
        match keyword? {
            AyazKeyword::Flawless => Some(Self::Flawless),
            AyazKeyword::Flawed => Some(Self::Flawed),
            AyazKeyword::Failed => Some(Self::Failed),
            _ => None,
        }
    }

    /// The word of the language that says it.
    pub fn keyword(self) -> AyazKeyword {
        match self {
            Self::Flawless => AyazKeyword::Flawless,
            Self::Flawed => AyazKeyword::Flawed,
            Self::Failed => AyazKeyword::Failed,
        }
    }
}
