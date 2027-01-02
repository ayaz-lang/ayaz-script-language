use crate::{AyazBasic, AyazKeyword, AyazMath, AyazMessage, AyazUnit, AyazWord, ayaz_phrase};
use std::collections::HashMap;

/// How the words of the language are written. This is the only place that knows it.
///
/// Another community writes them in another way: it changes the words it wants to change, and the
/// rest stays.
///
/// ```
/// use ayaz_lexer::{AyazKeyword, AyazVocabulary};
///
/// let words = AyazVocabulary::standard().with(AyazKeyword::Function, "fonk");
/// assert_eq!(words.keyword_of("fonk"), Some(AyazKeyword::Function));
/// assert_eq!(words.keyword_of("fun"), None);
/// ```
#[derive(Debug, Clone)]
pub struct AyazVocabulary {
    /// From the writing to the word: `fun` is the function.
    words: HashMap<String, AyazWord>,
    /// The way back, for what is told to people.
    spellings: HashMap<AyazWord, String>,
}

impl AyazVocabulary {
    /// The Ayaz Standard Keyword Schema; see `keywords/standard.json`.
    pub const STANDARD: [(AyazKeyword, &'static str); 52] = [
        (AyazKeyword::Package, "package"),
        (AyazKeyword::Use, "use"),
        (AyazKeyword::Secret, "secret"),
        (AyazKeyword::Type, "type"),
        (AyazKeyword::Extend, "extend"),
        (AyazKeyword::Trait, "trait"),
        (AyazKeyword::Definition, "def"),
        (AyazKeyword::Constant, "const"),
        (AyazKeyword::Function, "fun"),
        (AyazKeyword::Many, "many"),
        (AyazKeyword::Event, "event"),
        (AyazKeyword::When, "when"),
        (AyazKeyword::Measure, "measure"),
        (AyazKeyword::Script, "script"),
        (AyazKeyword::Intent, "intent"),
        (AyazKeyword::Trigger, "trigger"),
        (AyazKeyword::Pass, "pass"),
        (AyazKeyword::Limit, "limit"),
        (AyazKeyword::Input, "input"),
        (AyazKeyword::Inject, "inject"),
        (AyazKeyword::Task, "task"),
        (AyazKeyword::Work, "work"),
        (AyazKeyword::Do, "do"),
        (AyazKeyword::Output, "output"),
        (AyazKeyword::On, "on"),
        (AyazKeyword::Finally, "finally"),
        (AyazKeyword::Ensure, "ensure"),
        (AyazKeyword::Promise, "promise"),
        (AyazKeyword::End, "end"),
        (AyazKeyword::Wait, "wait"),
        (AyazKeyword::Until, "until"),
        (AyazKeyword::Await, "await"),
        (AyazKeyword::Repeat, "repeat"),
        (AyazKeyword::Each, "each"),
        (AyazKeyword::Within, "within"),
        (AyazKeyword::If, "if"),
        (AyazKeyword::Then, "then"),
        (AyazKeyword::Else, "else"),
        (AyazKeyword::And, "and"),
        (AyazKeyword::Or, "or"),
        (AyazKeyword::Xor, "xor"),
        (AyazKeyword::Not, "not"),
        (AyazKeyword::Select, "select"),
        (AyazKeyword::From, "from"),
        (AyazKeyword::To, "to"),
        (AyazKeyword::Step, "step"),
        (AyazKeyword::Where, "where"),
        (AyazKeyword::Order, "order"),
        (AyazKeyword::Descend, "descend"),
        (AyazKeyword::Flawless, "flawless"),
        (AyazKeyword::Flawed, "flawed"),
        (AyazKeyword::Failed, "failed"),
    ];

    /// The types that come with the language, from the same schema.
    pub const STANDARD_BASICS: [(AyazBasic, &'static str); 5] = [
        (AyazBasic::Number, "Number"),
        (AyazBasic::Time, "Time"),
        (AyazBasic::Text, "Text"),
        (AyazBasic::Bool, "Bool"),
        (AyazBasic::Any, "Any"),
    ];

    /// The units, from the same schema.
    pub const STANDARD_UNITS: [(AyazUnit, &'static str); 6] = [
        (AyazUnit::Millisecond, "millisecond"),
        (AyazUnit::Second, "second"),
        (AyazUnit::Minute, "minute"),
        (AyazUnit::Hour, "hour"),
        (AyazUnit::Day, "day"),
        (AyazUnit::Turn, "turn"),
    ];

    /// What can be calculated, from the same schema.
    pub const STANDARD_MATHS: [(AyazMath, &'static str); 7] = [
        (AyazMath::Count, "count"),
        (AyazMath::Exist, "exist"),
        (AyazMath::Sum, "sum"),
        (AyazMath::Average, "average"),
        (AyazMath::Min, "min"),
        (AyazMath::Max, "max"),
        (AyazMath::Mod, "mod"),
    ];

    /// The words that everybody has who does not bring his own.
    pub fn standard() -> Self {
        let empty = Self { words: HashMap::new(), spellings: HashMap::new() };
        let words = Self::STANDARD.iter().fold(empty, |all, &(word, text)| all.with(word, text));
        let words = Self::STANDARD_BASICS.iter().fold(words, |all, &(w, text)| all.with(w, text));
        let words = Self::STANDARD_UNITS.iter().fold(words, |all, &(w, text)| all.with(w, text));
        Self::STANDARD_MATHS.iter().fold(words, |all, &(word, text)| all.with(word, text))
    }

    /// The same words, but this one is written in another way.
    pub fn with(mut self, word: impl Into<AyazWord>, spelling: &str) -> Self {
        let word = word.into();
        if let Some(before) = self.spellings.insert(word, spelling.to_string()) {
            self.words.remove(&before);
        }
        self.words.insert(spelling.to_string(), word);
        self
    }

    /// Which word of the language this is. Nothing comes back for a name.
    pub fn keyword_of(&self, text: &str) -> Option<AyazKeyword> {
        match self.words.get(text) {
            Some(&AyazWord::Keyword(keyword)) => Some(keyword),
            _ => None,
        }
    }

    /// Which type of the language this is. Nothing comes back for a type that somebody made.
    pub fn basic_of(&self, text: &str) -> Option<AyazBasic> {
        match self.words.get(text) {
            Some(&AyazWord::Basic(basic)) => Some(basic),
            _ => None,
        }
    }

    /// Which unit this is. It is no keyword, so somebody may have a thing with the name `day`.
    pub fn unit_of(&self, text: &str) -> Option<AyazUnit> {
        match self.words.get(text) {
            Some(&AyazWord::Unit(unit)) => Some(unit),
            _ => None,
        }
    }

    /// Which calculation this is. It is no keyword either.
    pub fn math_of(&self, text: &str) -> Option<AyazMath> {
        match self.words.get(text) {
            Some(&AyazWord::Math(math)) => Some(math),
            _ => None,
        }
    }

    /// The type of the language that somebody meant who wrote it small: `Number` for `number`.
    pub fn basic_like(&self, text: &str) -> Option<&str> {
        let is_it = |spelling: &&str| spelling.to_lowercase() == text;
        AyazBasic::ALL.iter().map(|&basic| self.spelling_of(basic)).find(is_it)
    }

    /// How this word is written here. Every message that names a word asks for it.
    pub fn spelling_of(&self, word: impl Into<AyazWord>) -> &str {
        self.spellings.get(&word.into()).map(String::as_str).unwrap_or_default()
    }

    /// Says them one after the other, with an "or" for people in front of the last.
    pub fn one_of(&self, words: &[impl Into<AyazWord> + Copy]) -> AyazMessage {
        let words: Vec<_> = words.iter().map(|&word| self.spelling_of(word)).collect();
        match words.split_last() {
            Some((&last, [])) => last.into(),
            Some((last, others)) => ayaz_phrase!("{all} or {last}"; all = others.join(", "), last),
            None => AyazMessage::default(),
        }
    }
}
