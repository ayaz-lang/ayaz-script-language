use ayaz_analyzer::{AyazOfferId, AyazSymbolId, AyazValueType};
use ayaz_lexer::AyazPlace;

/// What sort of word it is. An editor gives each of them a colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AyazMeaningKind {
    /// What something is.
    Type,
    /// What something can do.
    Trait,
    /// What one can say to it, or ask it.
    Function,
    /// What happens to it.
    Event,
    /// Written with a `def`.
    Thing,
    /// A value that stays.
    Constant,
    /// A value that is worked out.
    Measure,
    /// What is done.
    Script,
    /// A script that was started here, under the name that it has here.
    Start,
    /// What a script is given, or what it hands on.
    Field,
    /// What a function wants to know. Its name is only for people.
    Parameter,
    /// The one that a query is looking at.
    Subject,
    /// What a number counts.
    Unit,
    /// What can be calculated about many.
    Math,
    /// A type that comes with the language.
    Basic,
    /// A word of the language. No word on a page is one of these, because an editor knows them
    /// already; but they are proposed.
    Keyword,
    /// A part of an address. It is only proposed, too.
    Package,
}

/// Which meaning it is. Two words with the same number speak of the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AyazMeaningId(pub(crate) usize);

/// What a word stands for: one thing, one function, one input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazMeaning {
    /// What sort it is.
    pub kind: AyazMeaningKind,
    /// How it is called.
    pub name: String,
    /// Where it got its name.
    pub place: AyazPlace,
    /// The package in which that is, such as `@castle.@town`. In `main.ayaz` it is empty.
    pub package: String,
    /// The type or the script to which it belongs, or nothing.
    pub inside: String,
    /// Who it is.
    pub meant: AyazMeant,
}

/// Who a word means, for whoever wants to ask further.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AyazMeant {
    /// Somebody at the edge of a page.
    Symbol(AyazSymbolId),
    /// A function or an event of a type.
    Offer(AyazOfferId),
    /// What this function tells of on its way.
    Told(AyazOfferId),
    /// A script that was started here. When nobody knows it, there is none.
    Start(Option<AyazSymbolId>),
    /// Something that has a name only here, and what it is, as far as that is known.
    Local(Option<AyazValueType>),
}
