use crate::ayaz_sentence::AyazSentence;
use crate::{AyazName, AyazWhen};
use ayaz_lexer::{AyazError, AyazLine, AyazVocabulary};

/// Something that happens to a thing: `event knocked`. Nobody says it to the door; the door tells
/// of it, and a script may wait for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazEvent {
    /// How it is called.
    pub name: AyazName,
    /// What it follows from. Without it the host tells of the event.
    pub when: Option<AyazWhen>,
}

impl AyazEvent {
    /// Reads the whole line, and puts it to the others. As soon as it has a name it is there, also
    /// when its `when` is wrong.
    pub fn read(
        line: &AyazLine,
        vocabulary: &AyazVocabulary,
        others: &mut Vec<Self>,
    ) -> Result<(), AyazError> {
        let mut sentence = AyazSentence::new(line, vocabulary);
        sentence.step();
        // Whoever writes a type in front of the name takes the event for a question.
        sentence.check_small()?;
        let name = Self::read_name(&mut sentence)?;
        let when = AyazWhen::read_of_event(&mut sentence);
        let (when, mistake) = AyazWhen::or_none(when);
        others.push(Self { name, when });
        mistake
    }

    /// The name, and nothing in parentheses behind it: they belong to what one says, an order or a
    /// question. An event is what one is told.
    pub fn read_name(sentence: &mut AyazSentence) -> Result<AyazName, AyazError> {
        let name = sentence.small_name("the name of the event")?;
        if !sentence.now().is_sign("(") {
            return Ok(name);
        }
        Err(sentence.error(if sentence.next().is_sign(")") {
            format!(
                "An event has no parentheses. It takes nothing, it only says that it happened: \
                 {name}"
            )
        } else {
            format!(
                "An event takes nothing, it only says that it happened: {name}. Let the one tell \
                 of it whom it is about, such as 'sand_gate.entered'."
            )
        }))
    }
}
