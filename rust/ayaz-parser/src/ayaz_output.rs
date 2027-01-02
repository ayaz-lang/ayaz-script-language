use crate::ayaz_sentence::AyazSentence;
use crate::{AyazParameter, AyazReference};
use ayaz_lexer::{AyazError, AyazKeyword, AyazTokenKind, ayaz_message};

/// Something that a script hands on when it is over: `Number awake from guard_awake`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazOutput {
    /// Its type, and the name under which others read it.
    pub what: AyazParameter,
    /// Where it comes from.
    pub origin: AyazReference,
}

impl AyazOutput {
    /// Reads one line of `output`.
    pub fn read(mut sentence: AyazSentence) -> Result<Self, AyazError> {
        let what = AyazParameter::read_of_script(&mut sentence, AyazKeyword::Output)?;
        let from = sentence.vocabulary().spelling_of(AyazKeyword::From);
        let (kind, name, token) = (&what.kind, &what.name, sentence.now());
        if token.kind == AyazTokenKind::End {
            return Err(sentence.error(ayaz_message!(3013; "Where '{name}' comes from stands \
                behind it: {kind} {name} {from} and the name of a [const:constant], a measure or \
                a [def:thing].";
                name, kind, from)));
        }
        if !sentence.accept_keyword(AyazKeyword::From) {
            let is_last = sentence.next().kind == AyazTokenKind::End;
            return Err(sentence.error(if token.is_word() && is_last {
                ayaz_message!(3014; "Between the name and its value stands '{from}': {kind} \
                    {name} {from} {rest}"; from, kind, name, rest = token.text)
            } else {
                ayaz_message!(3015; "Behind '{name}' stands '{from}', and where it comes from.";
                    name, from)
            }));
        }
        if sentence.now().kind == AyazTokenKind::End {
            return Err(sentence
                .error(ayaz_message!(3016; "Behind '{from}' stands the name of a \
                    [const:constant], a measure or a [def:thing]."; from)));
        }
        let origin = AyazReference::read_given(&mut sentence, from)?;
        sentence.close()?;
        Ok(Self { what, origin })
    }
}
