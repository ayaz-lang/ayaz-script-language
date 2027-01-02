use crate::AyazVocabulary;
use std::fmt::{Display, Formatter, Result, Write};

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
/// assert_eq!(own.parts[1].1.to_string(), "the end of the line");
/// let own = ayaz_phrase!("a [const:constant]");
/// assert_eq!(own.to_string(), "a constant (const)");
/// assert_eq!(AyazMessage::from("[const:x]").to_string(), "[const:x]");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AyazMessage {
    /// Its number. A piece of a sentence has none.
    pub code: u16,
    /// The sentence in English, with the names of its parts: `Here ends '{kind}'.`
    pub english: String,
    /// Whether the engine has written it. Then `[const:constant]` stands for a word of the schema,
    /// and is read as `constant (const)`. What somebody has written in a script stays as it is.
    pub is_ours: bool,
    /// What stands in it, each with its name. It may be a piece of a sentence itself.
    pub parts: Vec<(&'static str, AyazMessage)>,
}

impl AyazMessage {
    /// What one looks for: `AYAZ2001`. It always has four digits. A piece has no name.
    pub fn name(&self) -> String {
        if self.code == 0 { String::new() } else { format!("AYAZ{:04}", self.code) }
    }

    /// Writes a sentence, and puts what it says about the parts to where their names stand. A word
    /// of the script has no parts, and is written as it is.
    pub(crate) fn fill(
        &self,
        sentence: &str,
        out: &mut impl Write,
        say: &impl Fn(&AyazMessage) -> String,
    ) -> Result {
        let mut rest = sentence;
        while let Some((before, after)) = rest.split_once('{').filter(|_| !self.parts.is_empty()) {
            let (name, behind) = after.split_once('}').unwrap_or((after, ""));
            out.write_str(before)?;
            match self.parts.iter().find(|(own, _)| *own == name) {
                Some((_, part)) => out.write_str(&say(part))?,
                None => write!(out, "{{{name}}}")?,
            }
            rest = behind;
        }
        out.write_str(rest)
    }

    /// The sentence in English, before its parts come into it.
    pub(crate) fn in_english(&self, words: Option<&AyazVocabulary>) -> String {
        if self.is_ours { Self::with_words(&self.english, words) } else { self.english.clone() }
    }

    /// `[const:constant]` becomes `constant (const)`. The sentence knows the word as the standard
    /// writes it, and it is shown as it is written by whoever reads it.
    pub(crate) fn with_words(text: &str, words: Option<&AyazVocabulary>) -> String {
        let (mut all, mut rest) = (String::new(), text);
        while let Some((before, (word, (name, behind)))) = rest.split_once('[').and_then(|own| {
            let (word, after) = own.1.split_once(':')?;
            Some((own.0, (word, after.split_once(']')?)))
        }) {
            let known = AyazVocabulary::STANDARD.iter().find(|(_, text)| *text == word);
            let own = known.zip(words).map(|((keyword, _), words)| words.spelling_of(*keyword));
            all.push_str(&format!("{before}{name} ({})", own.unwrap_or(word)));
            rest = behind;
        }
        all + rest
    }

    /// Whether nothing is said.
    pub fn is_empty(&self) -> bool {
        self.english.is_empty()
    }
}

/// The sentence in English.
impl Display for AyazMessage {
    fn fmt(&self, out: &mut Formatter) -> Result {
        // The list of the standard stands in the sentence already, so nobody has to be asked.
        self.fill(&self.in_english(None), out, &|part| part.to_string())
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
            is_ours: true,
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
