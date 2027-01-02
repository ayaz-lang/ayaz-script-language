use crate::ayaz_sentence::AyazSentence;
use crate::{AyazParameter, AyazReference};
use ayaz_lexer::{AyazError, AyazKeyword, AyazTokenKind, ayaz_message};

/// Something that a script is given when it starts: `Time rest else short_rest`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazInput {
    /// Its type and its name.
    pub what: AyazParameter,
    /// What it is when nobody gives it. Without this it has to be given.
    pub otherwise: Option<AyazReference>,
}

impl AyazInput {
    /// Reads one line of `input`.
    pub fn read(mut sentence: AyazSentence) -> Result<Self, AyazError> {
        let what = AyazParameter::read_of_script(&mut sentence, AyazKeyword::Input)?;
        let words = sentence.vocabulary();
        let [otherwise, constant] =
            [AyazKeyword::Else, AyazKeyword::Constant].map(|word| words.spelling_of(word));
        if sentence.now().kind == AyazTokenKind::End {
            return Ok(Self { what, otherwise: None });
        }
        if !sentence.accept_keyword(AyazKeyword::Else) {
            let is_last = sentence.next().kind == AyazTokenKind::End;
            let value = match sentence.now() {
                word if word.is_word() && is_last => word.text.as_str(),
                _ => "and a name",
            };
            return Err(sentence.error(ayaz_message!(3009; "Behind '{name}' the line ends, or \
                '{otherwise}' says what it is when nothing is given: {kind} {name} {otherwise} \
                {value}"; name = what.name, otherwise, kind = what.kind, value)));
        }
        if sentence.now().kind == AyazTokenKind::End {
            return Err(sentence.error(
                ayaz_message!(3010; "Behind '{otherwise}' stands the name of a constant \
                    ({constant}), a measure or a [def:thing]: what it is when nothing is \
                    given.";
                otherwise, constant),
            ));
        }
        let otherwise = Some(AyazReference::read_given(&mut sentence, otherwise)?);
        sentence.close()?;
        Ok(Self { what, otherwise })
    }
}
