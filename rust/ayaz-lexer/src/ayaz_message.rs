use std::fmt::{Display, Formatter, Result};

/// A sentence of the engine: its number, how it reads in English, and what stands in it.
///
/// The number is for good. Whoever wants the sentence in another language, or a page about it,
/// looks for the number, and puts the parts into the sentence that he finds there.
///
/// ```
/// use ayaz_lexer::{AyazMessage, ayaz_message, ayaz_phrase};
///
/// let found = ayaz_phrase!("the end of the line");
/// let own = ayaz_message!(1030; "'{sign}' stands here, not {found}."; sign = ')', found => found);
/// assert_eq!(own.to_string(), "')' stands here, not the end of the line.");
/// assert_eq!(own.name(), "AYAZ1030");
/// assert_eq!(own.parts[1].1, AyazMessage::from("the end of the line"));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AyazMessage {
    /// Its number. A piece of a sentence has none.
    pub code: u16,
    /// The sentence in English, with the names of its parts: `Here ends '{kind}'.`
    pub english: String,
    /// What stands in it, each with its name. It may be a piece of a sentence itself.
    pub parts: Vec<(&'static str, AyazMessage)>,
}

impl AyazMessage {
    /// What one looks for: `AYAZ2001`. It always has four digits. A piece has no name.
    pub fn name(&self) -> String {
        if self.code == 0 { String::new() } else { format!("AYAZ{:04}", self.code) }
    }

    /// Whether nothing is said.
    pub fn is_empty(&self) -> bool {
        self.english.is_empty()
    }
}

/// The sentence in English.
impl Display for AyazMessage {
    fn fmt(&self, out: &mut Formatter) -> Result {
        let mut rest = self.english.as_str();
        while let Some((before, after)) = rest.split_once('{').filter(|_| !self.parts.is_empty()) {
            let (name, behind) = after.split_once('}').unwrap_or((after, ""));
            write!(out, "{before}")?;
            match self.parts.iter().find(|(own, _)| *own == name) {
                Some((_, part)) => write!(out, "{part}")?,
                None => write!(out, "{{{name}}}")?,
            }
            rest = behind;
        }
        write!(out, "{rest}")
    }
}

/// A piece of a sentence, or a word of the script.
impl From<&str> for AyazMessage {
    fn from(text: &str) -> Self {
        Self { english: text.to_string(), ..Self::default() }
    }
}

/// The same once more.
impl From<&AyazMessage> for AyazMessage {
    fn from(own: &AyazMessage) -> Self {
        own.clone()
    }
}

/// A word of the script, or some of its code.
impl From<String> for AyazMessage {
    fn from(english: String) -> Self {
        Self { english, ..Self::default() }
    }
}

/// A sentence with its number. Behind it stands what comes into it: a word of the script with its
/// name alone, or with `=` and where it comes from, or with `=>` and a piece that has to be said in
/// another language too.
#[macro_export]
macro_rules! ayaz_message {
    ($code:literal; $english:literal $(; $($name:ident $(= $word:expr)? $(=> $part:expr)?),+)?) => {
        $crate::AyazMessage {
            code: $code,
            english: $english.to_string(),
            parts: vec![$($(
                (stringify!($name), $crate::ayaz_part!($name $(= $word)? $(=> $part)?))
            ),+)?],
        }
    };
}

/// A piece of a sentence. It has no number of its own.
#[macro_export]
macro_rules! ayaz_phrase {
    ($($all:tt)+) => {
        $crate::ayaz_message!(0; $($all)+)
    };
}

/// What stands in a sentence.
#[macro_export]
#[doc(hidden)]
macro_rules! ayaz_part {
    ($name:ident) => {
        $crate::AyazMessage::from($name.to_string())
    };
    ($name:ident = $word:expr) => {
        $crate::AyazMessage::from($word.to_string())
    };
    ($name:ident => $piece:expr) => {
        <_ as Into<$crate::AyazMessage>>::into($piece)
    };
}
