use crate::ayaz_condition_reader::AyazConditionReader;
use crate::ayaz_sentence::AyazSentence;
use crate::{AyazCall, AyazComparison, AyazName, AyazOperand, AyazResult};
use ayaz_lexer::{AyazError, AyazLine, AyazPlace, AyazVocabulary};

/// Something that is so or not so, or that happens: what stands behind `if`, `until` and `where`,
/// and in a `trigger`.
///
/// It is a small tree again. `gate.is_dark() and (horse.sleeps() or guards > most)` is an `All`
/// with two inside, and the second of them is an `Any`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AyazCondition {
    /// `not`: the opposite.
    Not(Box<AyazCondition>),
    /// `and`: all of them.
    All(Vec<AyazCondition>),
    /// `or`: one of them is enough.
    Any(Vec<AyazCondition>),
    /// `xor`: one of the two, and not both.
    One(Box<[AyazCondition; 2]>),
    /// `horse.hunger() > most`: two numbers or two times.
    Compare(AyazOperand, AyazComparison, AyazOperand),
    /// `Night flawless or flawed`: a script is over, and went so.
    Ends(AyazName, Vec<AyazResult>),
    /// `door.is_open()`, a question, or `door.knocked`, something that happens.
    Call(AyazCall),
    /// `all_dark`: a value that is yes or no.
    Name(AyazName),
}

/// Who writes the condition. Not everybody may say the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AyazConditionPlace {
    /// A script. Every number but zero has a name.
    Script,
    /// A `measure`. There a number may stand as it is.
    Query,
    /// A type, behind `when`. It knows only itself, so it asks `is_open()` and not
    /// `door.is_open()`.
    Type,
}

impl AyazCondition {
    /// Where its first name or number stands.
    pub fn place(&self) -> Option<&AyazPlace> {
        match self {
            Self::Not(inside) => inside.place(),
            Self::All(all) | Self::Any(all) => all.first()?.place(),
            Self::One(both) => both.first()?.place(),
            Self::Compare(left, _, _) => Some(left.place()),
            Self::Ends(name, _) | Self::Name(name) => Some(&name.place),
            Self::Call(call) => Some(call.place()),
        }
    }

    /// Reads a line that is nothing but a condition, as in a `trigger`.
    pub fn read(
        line: &AyazLine,
        vocabulary: &AyazVocabulary,
        place: AyazConditionPlace,
    ) -> Result<Self, AyazError> {
        let mut sentence = AyazSentence::new(line, vocabulary);
        let condition = AyazConditionReader::new(&mut sentence, place).read()?;
        sentence.close()?;
        Ok(condition)
    }
}
