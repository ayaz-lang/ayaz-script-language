use crate::ayaz_sentence::AyazSentence;
use ayaz_lexer::{AyazError, ayaz_message};
use std::fmt::{Display, Formatter, Result as Written};

/// An address just as somebody has written it, so it may be wrong.
///
/// It has two `@`. In front of the second one stands the solution, and behind it the way inside:
///
/// ```text
/// @castle.server.@town.gate   as it has to be
/// @town.gate                  here the solution is missing
/// ```
pub struct AyazWrittenAddress {
    /// What stands in front of the second `@`, if there is one.
    pub solution: Option<String>,
    /// The words behind the last `@`. There is always one at least.
    pub words: Vec<String>,
}

impl AyazWrittenAddress {
    /// Reads it from the sentence, and stops behind its last word.
    pub fn read(sentence: &mut AyazSentence) -> Result<Self, AyazError> {
        if !sentence.accept_sign("@") {
            return Err(sentence.now().place.error(
                ayaz_message!(2033; "An address starts with @, \
                such as @castle.server.@town; here stands {found}.";
                found => sentence.describe()),
            ));
        }
        let words = Self::read_words(sentence)?;
        if !sentence.accept_sign("@") {
            return Ok(Self { solution: None, words });
        }
        Ok(Self { solution: Some(words.join(".")), words: Self::read_words(sentence)? })
    }

    /// Words with a dot between them. Behind a dot there can be the second `@`; then the solution
    /// ends there. A word of the language may stand here too: a folder can have the name `type`.
    fn read_words(sentence: &mut AyazSentence) -> Result<Vec<String>, AyazError> {
        let mut words = Vec::new();
        loop {
            let token = sentence.now();
            if token.is_sign("@") && !words.is_empty() {
                return Ok(words);
            }
            if !token.is_word() {
                return Err(token.place.error(ayaz_message!(2034; "Here stands the name of a \
                    package, not {found}."; found => sentence.describe())));
            }
            words.push(token.text.clone());
            sentence.step();
            if !sentence.accept_sign(".") {
                return Ok(words);
            }
        }
    }
}

/// Shows it as it was written.
impl Display for AyazWrittenAddress {
    /// The spaces that somebody may have put between the words are gone.
    fn fmt(&self, out: &mut Formatter) -> Written {
        if let Some(solution) = &self.solution {
            write!(out, "@{solution}.")?;
        }
        write!(out, "@{}", self.words.join("."))
    }
}
