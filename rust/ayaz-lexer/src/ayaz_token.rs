use crate::{AyazKeyword, AyazNumber, AyazPlace};

/// What a piece of a line can be. In `fun shine()` there is a keyword, a name, two signs and the
/// end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AyazTokenKind {
    /// A word that belongs to the language, and which one.
    Keyword(AyazKeyword),
    /// A word that somebody has chosen, such as `wolf`.
    Name,
    /// A number, and how much it is.
    Number(AyazNumber),
    /// What stands between two quotes.
    Text,
    /// Such as a dot, a parenthesis or `<=`.
    Sign,
    /// The end of the line. It stands in `AyazLine::end`, and never among the words.
    End,
}

/// One piece of a line: what it is, how it is written, and where it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazToken {
    /// What it is.
    pub kind: AyazTokenKind,
    /// How it is written. For a text, what stands between the quotes.
    pub text: String,
    /// Where it stands.
    pub place: AyazPlace,
}

impl AyazToken {
    /// Whether it is this word of the language, however it is written here.
    pub fn is_keyword(&self, keyword: AyazKeyword) -> bool {
        self.kind == AyazTokenKind::Keyword(keyword)
    }

    /// Which word of the language it is, if it is one.
    pub fn keyword(&self) -> Option<AyazKeyword> {
        match self.kind {
            AyazTokenKind::Keyword(keyword) => Some(keyword),
            _ => None,
        }
    }

    /// Whether it is a word, of the language or of somebody.
    pub fn is_word(&self) -> bool {
        matches!(self.kind, AyazTokenKind::Keyword(_) | AyazTokenKind::Name)
    }

    /// Whether somebody has written exactly this name.
    pub fn is_word_of(&self, text: &str) -> bool {
        self.is_word() && self.text == text
    }

    /// Whether it is this sign, such as `(`.
    pub fn is_sign(&self, sign: &str) -> bool {
        self.kind == AyazTokenKind::Sign && self.text == sign
    }
}
