use crate::AyazThing;
use ayaz_lexer::AyazNumber;
use std::fmt::{Display, Formatter, Result as Written};

/// Something that is handed over: to a command, to a script, or back from one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazArgument {
    /// How it is called where it comes from: `horse`, or `hay`.
    pub name: String,
    /// What it is.
    pub value: AyazArgumentValue,
}

/// What can be handed over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AyazArgumentValue {
    /// Somebody or something.
    Thing(AyazThing),
    /// A number.
    Number(AyazNumber),
    /// A time, in seconds.
    Time(AyazNumber),
    /// Yes or no.
    Truth(bool),
    /// A text.
    Text(String),
}

/// As people write it: `horse`, `"Come in!"`, `2.5`.
impl Display for AyazArgument {
    /// A number has four digits behind the dot at most.
    fn fmt(&self, out: &mut Formatter) -> Written {
        match &self.value {
            AyazArgumentValue::Text(text) => write!(out, "\"{text}\""),
            AyazArgumentValue::Number(number) | AyazArgumentValue::Time(number) => {
                out.write_str(&number.rounded(4))
            }
            AyazArgumentValue::Thing(_) | AyazArgumentValue::Truth(_) => out.write_str(&self.name),
        }
    }
}

impl AyazArgument {
    /// The number or the time. A thing and a text have none, and a yes counts one.
    pub fn number(&self) -> AyazNumber {
        match &self.value {
            AyazArgumentValue::Number(number) | AyazArgumentValue::Time(number) => *number,
            AyazArgumentValue::Truth(is_so) => u32::from(*is_so).into(),
            AyazArgumentValue::Thing(_) | AyazArgumentValue::Text(_) => 0.into(),
        }
    }

    /// The text, if it is one.
    pub fn text(&self) -> Option<&str> {
        match &self.value {
            AyazArgumentValue::Text(text) => Some(text),
            _ => None,
        }
    }

    /// The thing, if it is one.
    pub(crate) fn thing(&self) -> Option<&AyazThing> {
        match &self.value {
            AyazArgumentValue::Thing(thing) => Some(thing),
            _ => None,
        }
    }
}
