use crate::{AyazBasic, AyazKeyword, AyazMath, AyazUnit};

/// A word that the language brings along, whatever it is good for. Every one of them can be written
/// in another way, so the vocabulary keeps them all in one list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AyazWord {
    /// Nobody may take it for a name.
    Keyword(AyazKeyword),
    /// A type that nobody has to declare.
    Basic(AyazBasic),
    /// What a number counts.
    Unit(AyazUnit),
    /// What can be calculated.
    Math(AyazMath),
}

/// So one can say `AyazKeyword::Script` where a word is asked for.
impl From<AyazKeyword> for AyazWord {
    /// Puts it into the big list.
    fn from(keyword: AyazKeyword) -> Self {
        Self::Keyword(keyword)
    }
}

/// So one can say `AyazBasic::Number` where a word is asked for.
impl From<AyazBasic> for AyazWord {
    /// Puts it into the big list.
    fn from(basic: AyazBasic) -> Self {
        Self::Basic(basic)
    }
}

/// So one can say `AyazUnit::Second` where a word is asked for.
impl From<AyazUnit> for AyazWord {
    /// Puts it into the big list.
    fn from(unit: AyazUnit) -> Self {
        Self::Unit(unit)
    }
}

/// So one can say `AyazMath::Count` where a word is asked for.
impl From<AyazMath> for AyazWord {
    /// Puts it into the big list.
    fn from(math: AyazMath) -> Self {
        Self::Math(math)
    }
}
