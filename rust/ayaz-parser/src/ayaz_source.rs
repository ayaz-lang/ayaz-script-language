use crate::ayaz_sentence::AyazSentence;
use crate::{AyazCall, AyazOperand};
use ayaz_lexer::{AyazError, AyazKeyword, AyazTokenKind};

/// What a query goes through, one after the other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AyazSource {
    /// `from yard.guest()`: all that somebody has.
    Things(AyazCall),
    /// `from 1 to 10 step 2`: numbers.
    Range(Box<AyazRange>),
}

/// Numbers from one to another, in steps that are all of the same size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazRange {
    /// The first of them.
    pub from: AyazOperand,
    /// Not beyond this one.
    pub to: AyazOperand,
    /// How far from one to the next. Nobody has to say it; then it is one.
    pub step: Option<AyazOperand>,
}

impl AyazSource {
    /// Reads what stands behind `from`.
    pub fn read(sentence: &mut AyazSentence) -> Result<Self, AyazError> {
        if sentence.now().is_word() && sentence.next().is_sign(".") {
            return Ok(Self::Things(AyazCall::read(sentence)?));
        }
        let from = Self::read_number(sentence)?;
        sentence.expect_keyword(AyazKeyword::To)?;
        let to = Self::read_number(sentence)?;
        let has_step = sentence.accept_keyword(AyazKeyword::Step);
        let step = if has_step { Some(Self::read_number(sentence)?) } else { None };
        Ok(Self::Range(Box::new(AyazRange { from, to, step })))
    }

    /// In a query a number may stand as it is.
    fn read_number(sentence: &mut AyazSentence) -> Result<AyazOperand, AyazError> {
        if let AyazTokenKind::Number(number) = sentence.now().kind {
            let place = sentence.now().place.clone();
            sentence.step();
            return Ok(AyazOperand::Number(number, place));
        }
        Ok(AyazOperand::Name(sentence.value_name()?))
    }
}
