use crate::AyazName;
use crate::ayaz_sentence::AyazSentence;
use ayaz_lexer::{
    AyazBasic, AyazError, AyazKeyword, AyazMessage, AyazTokenKind, AyazUnit, ayaz_message,
    ayaz_phrase,
};
use std::fmt::{Display, Formatter, Result as Written};

/// Something that has a name already and is handed over with it: `gate`, or `watch.dead`, which is
/// what the script `watch` has given back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazReference {
    /// The name.
    pub name: AyazName,
    /// What is wanted of it, when it is a script that was started here.
    pub output: Option<AyazName>,
}

impl AyazReference {
    /// Reads one thing between the parentheses of a call. Only names stand there: a number says how
    /// much, and its name says what for.
    pub fn read(sentence: &mut AyazSentence) -> Result<Self, AyazError> {
        let words = sentence.vocabulary();
        let constant = words.spelling_of(AyazKeyword::Constant);
        match sentence.now().kind {
            AyazTokenKind::Number(_) => {
                let message = ayaz_message!(4059; "No bare number here. Give it a name with a \
                    constant ({constant})."; constant);
                return Err(sentence.error(message));
            }
            AyazTokenKind::Text => {
                let text = words.spelling_of(AyazBasic::Text);
                let message = ayaz_message!(4060; "No text here. Give it a name with a constant \
                    ({constant} {text})."; constant, text);
                return Err(sentence.error(message));
            }
            _ => {}
        }
        Self::read_name(sentence, ayaz_phrase!("No [fun:function] inside a function."))
    }

    /// Reads what a script is given, or what it hands on. `behind` is the word in front of it, for
    /// the mistakes.
    pub fn read_given(sentence: &mut AyazSentence, behind: &str) -> Result<Self, AyazError> {
        let what = match sentence.now().kind {
            AyazTokenKind::Number(_) => "number",
            AyazTokenKind::Text => "text",
            _ => return Self::read_name(sentence, ayaz_phrase!("No [fun:function] here.")),
        };
        let constant = sentence.vocabulary().spelling_of(AyazKeyword::Constant);
        Err(sentence.error(ayaz_message!(4061; "No bare {what} here. Give it a name with a \
            constant ({constant}), and write that name behind '{behind}'."; what => what,
            constant,
            behind)))
    }

    /// Reads a value: `short_rest`, or `watch.awake`. A `turn` behind it is left for whoever reads
    /// on; it is a unit and no value.
    pub fn read_value(sentence: &mut AyazSentence) -> Result<Self, AyazError> {
        let name = sentence.value_name()?;
        let has_output = sentence.next().kind == AyazTokenKind::Name && !Self::has_turn(sentence);
        if !has_output || !sentence.accept_sign(".") {
            return Ok(Self { name, output: None });
        }
        Ok(Self { name, output: Some(sentence.name("the name of an output")?) })
    }

    /// Whether `.turn` stands here, so that something is counted.
    pub fn has_turn(sentence: &AyazSentence) -> bool {
        let unit = sentence.vocabulary().unit_of(&sentence.next().text);
        sentence.now().is_sign(".") && sentence.next().is_word() && unit == Some(AyazUnit::Turn)
    }

    /// A name, and with a dot what is wanted of it. When a function stands here, it is said `why`
    /// it cannot.
    fn read_name(
        sentence: &mut AyazSentence,
        why: impl Into<AyazMessage>,
    ) -> Result<Self, AyazError> {
        let start = sentence.now();
        let name = sentence.name("a name")?;
        if !sentence.accept_sign(".") {
            return Ok(Self { name, output: None });
        }
        let output = sentence.name("the name of an output")?;
        if sentence.now().is_sign("(") {
            let measure = sentence.vocabulary().spelling_of(AyazKeyword::Measure);
            let message =
                ayaz_message!(4062; "{why} Give it a name with '{measure}'."; why => why, measure);
            return Err(start.place.error(message));
        }
        Ok(Self { name, output: Some(output) })
    }
}

impl Display for AyazReference {
    /// As it is written.
    fn fmt(&self, out: &mut Formatter) -> Written {
        match &self.output {
            Some(output) => write!(out, "{}.{output}", self.name),
            None => write!(out, "{}", self.name),
        }
    }
}
