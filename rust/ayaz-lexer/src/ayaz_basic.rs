/// The types that come with the language. Nobody has to declare them, and nobody may.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AyazBasic {
    /// A number.
    Number,
    /// How long something takes.
    Time,
    /// Words for people.
    Text,
    /// Yes or no.
    Bool,
    /// Any of them. It stands only where a command says what it takes.
    Any,
}

impl AyazBasic {
    /// All of them, for whoever goes through the list.
    pub const ALL: [Self; 5] = [Self::Number, Self::Time, Self::Text, Self::Bool, Self::Any];
}
