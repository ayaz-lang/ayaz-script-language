use crate::ayaz_calculation_reader::AyazCalculationReader;
use crate::ayaz_sentence::AyazSentence;
use crate::{AyazCall, AyazName, AyazOperation};
use ayaz_lexer::{AyazError, AyazPlace};

/// A number that is worked out of others, again and again while everything runs:
/// `(apples + pears) / guests`.
///
/// It is a tree, as a condition is. The one above is a `Divide` of two parts, and the first of them
/// is an `Add`.
///
/// ```
/// use ayaz_lexer::{AyazLexer, AyazVocabulary};
/// use ayaz_parser::{AyazCalculation, AyazOperation, AyazOrigin, AyazParser};
///
/// let words = AyazVocabulary::standard();
/// let text = "package @a.@b\nmeasure Number share from (apples + pears) / guests";
/// let (lines, _) = AyazLexer::new("a/b/A.ayaz", text, &words).read();
/// let (page, mistakes) = AyazParser::new("a/b/A.ayaz", &words).read(lines);
///
/// assert!(mistakes.is_empty());
/// let share = &page.unwrap().measures[0];
/// let AyazOrigin::Calculation(share) = &share.origin else { panic!() };
/// let AyazCalculation::Join(how, parts, _) = share else { panic!() };
/// assert_eq!(*how, AyazOperation::Divide);
/// assert!(matches!(parts[0], AyazCalculation::Join(AyazOperation::Add, _, _)));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AyazCalculation {
    /// A value with a name.
    Name(AyazName),
    /// A number that somebody knows, such as `horse.hunger()`.
    Call(AyazCall),
    /// Two parts or more, what is done with them, and where all of it begins.
    Join(AyazOperation, Vec<AyazCalculation>, AyazPlace),
}

impl AyazCalculation {
    /// Where it begins. When it stands in parentheses, it is the first of them.
    pub fn place(&self) -> &AyazPlace {
        match self {
            Self::Name(name) => &name.place,
            Self::Call(call) => call.place(),
            Self::Join(_, _, place) => place,
        }
    }

    /// Reads it from where the sentence stands. It does not close the line.
    pub fn read(sentence: &mut AyazSentence) -> Result<Self, AyazError> {
        AyazCalculationReader::new(sentence).read()
    }
}
