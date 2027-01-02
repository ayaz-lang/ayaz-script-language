use crate::AyazName;
use crate::ayaz_sentence::AyazSentence;
use ayaz_lexer::{AyazBasic, AyazError, AyazKeyword, ayaz_message, ayaz_phrase};

/// One thing that a function takes, or a script: in `fun serve(Guest whom)` it is a `Guest` with
/// the name `whom`. The name is for people. It says what the thing is good for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazParameter {
    /// The type that comes with the language, if it is one of these.
    pub basic: Option<AyazBasic>,
    /// The type as it is written.
    pub kind: AyazName,
    /// What it is called.
    pub name: AyazName,
}

impl AyazParameter {
    /// Reads the type and the name of something that a script takes or hands on. `part` is
    /// `input` or `output`.
    pub fn read_of_script(
        sentence: &mut AyazSentence,
        part: AyazKeyword,
    ) -> Result<Self, AyazError> {
        sentence.check_small()?;
        let basic = sentence.basic();
        if basic == Some(AyazBasic::Any) {
            let any = &sentence.now().text;
            let message =
                ayaz_message!(2019; "Say what it is; only a [fun:function] takes {any}."; any);
            return Err(sentence.error(message));
        }
        if sentence.now().is_keyword(AyazKeyword::Many) {
            let message =
                ayaz_message!(2020; "One thing in one line; many of them go only into a query.");
            return Err(sentence.error(message));
        }
        let kind = sentence.name("a type")?;
        let part = sentence.vocabulary().spelling_of(part);
        let name = sentence.small_name(&ayaz_phrase!("the name of the {part}"; part))?;
        Ok(Self { basic, kind, name })
    }

    /// Reads the type and the name. Numbers, times and texts are only for a command: a question is
    /// about things.
    pub fn read(sentence: &mut AyazSentence, is_command: bool) -> Result<Self, AyazError> {
        sentence.check_small()?;
        if sentence.now().is_keyword(AyazKeyword::Many) {
            return Err(sentence.error(
                ayaz_message!(2021; "A [fun:function] takes one thing at a time; many of \
                    them are only given back."),
            ));
        }
        // A yes or no is not taken by anybody. The analyzer says so, as of any type it does not
        // know.
        let basic = sentence.basic().filter(|&basic| basic != AyazBasic::Bool);
        if basic.is_some() && !is_command {
            return Err(sentence.error(ayaz_message!(2022; "A question is about things; only a \
                [fun:function] that does something takes {name}."; name = sentence.now().text)));
        }
        let kind = sentence.name("a type")?;
        let name = sentence.small_name("the name of what it takes")?;
        Ok(Self { basic, kind, name })
    }
}
