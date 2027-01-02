use crate::AyazName;
use crate::ayaz_sentence::AyazSentence;
use ayaz_lexer::{AyazAlphabet, AyazBasic, AyazError, AyazKeyword, AyazMessage, ayaz_message};

/// What a function gives back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AyazReturn {
    /// Nothing: then it is a command, and all the others are questions.
    Nothing,
    /// Yes or no, a number, or a time.
    Basic(AyazBasic),
    /// As many things of this type as there are.
    Many(AyazName),
}

impl AyazReturn {
    /// Reads what stands between `fun` and the name.
    pub fn read(sentence: &mut AyazSentence) -> Result<Self, AyazError> {
        sentence.check_small()?;
        if let Some(basic @ (AyazBasic::Bool | AyazBasic::Number | AyazBasic::Time)) =
            sentence.basic()
        {
            sentence.step();
            if basic == AyazBasic::Bool {
                Self::check_only_one(sentence)?;
            }
            return Ok(Self::Basic(basic));
        }
        if sentence.accept_keyword(AyazKeyword::Many) {
            sentence.check_small()?;
            if sentence.basic().is_some_and(|basic| basic != AyazBasic::Bool) {
                return Err(sentence.error(Self::what_there_is(sentence)));
            }
            return Ok(Self::Many(sentence.name("a type")?));
        }
        Self::check_only_one(sentence)?;
        Ok(Self::Nothing)
    }

    /// Here the name stands. Whoever writes one more type wants something
    /// that a function cannot give, such as one single lamp or a text.
    fn check_only_one(sentence: &AyazSentence) -> Result<(), AyazError> {
        sentence.check_small()?;
        let is_type = sentence.now().text.starts_with(AyazAlphabet::begins_type);
        let is_wrong = match sentence.basic() {
            Some(AyazBasic::Bool) | None => is_type && sentence.is_second_name(),
            Some(_) => true,
        };
        if !is_wrong {
            return Ok(());
        }
        Err(sentence.error(Self::what_there_is(sentence)))
    }

    /// Everything that a function can give, for whoever wants something else.
    fn what_there_is(sentence: &AyazSentence) -> AyazMessage {
        let [yes_or_no, number, time] = [AyazBasic::Bool, AyazBasic::Number, AyazBasic::Time]
            .map(|basic| sentence.vocabulary().spelling_of(basic));
        let many = sentence.vocabulary().spelling_of(AyazKeyword::Many);
        ayaz_message!(2023; "A [fun:function] gives back '{yes_or_no}', '{number}', '{time}', \
            '{many}' and a type, or nothing."; yes_or_no, number, time, many)
    }
}
