use ayaz_lexer::AyazNumber;

/// The sign between two numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AyazComparison {
    /// `=`
    Same,
    /// `<>`
    Other,
    /// `>`
    More,
    /// `<`
    Less,
    /// `>=`
    AtLeast,
    /// `<=`
    AtMost,
}

impl AyazComparison {
    /// Whether it is so, for these two numbers.
    pub fn holds(self, left: AyazNumber, right: AyazNumber) -> bool {
        match self {
            Self::Same => left == right,
            Self::Other => left != right,
            Self::More => left > right,
            Self::Less => left < right,
            Self::AtLeast => left >= right,
            Self::AtMost => left <= right,
        }
    }

    /// The comparison that this sign stands for. The signs are the same in every mother tongue, so
    /// they do not come from the vocabulary.
    pub fn of(sign: &str) -> Option<Self> {
        match sign {
            "=" => Some(Self::Same),
            "<>" => Some(Self::Other),
            ">" => Some(Self::More),
            "<" => Some(Self::Less),
            ">=" => Some(Self::AtLeast),
            "<=" => Some(Self::AtMost),
            _ => None,
        }
    }
}
