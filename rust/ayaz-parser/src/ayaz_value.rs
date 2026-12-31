use ayaz_lexer::AyazNumber;

/// What a `const` holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AyazValue {
    /// How many, or how much.
    Number(AyazNumber),
    /// How long, in seconds, whatever unit it was written with.
    Time(AyazNumber),
    /// Words for people.
    Text(String),
}
