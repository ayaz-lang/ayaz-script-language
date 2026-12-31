use crate::{AyazCall, AyazName};
use ayaz_lexer::{AyazNumber, AyazPlace};

/// One side of a comparison.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AyazOperand {
    /// A number that is written there. In a script only zero is: every other one has a name.
    Number(AyazNumber, AyazPlace),
    /// A value with a name, such as `most_hay`.
    Name(AyazName),
    /// Something that somebody has to be asked, such as `horse.hunger()`.
    Call(AyazCall),
}

impl AyazOperand {
    /// Where it begins.
    pub fn place(&self) -> &AyazPlace {
        match self {
            Self::Number(_, place) => place,
            Self::Name(name) => &name.place,
            Self::Call(call) => call.place(),
        }
    }
}
