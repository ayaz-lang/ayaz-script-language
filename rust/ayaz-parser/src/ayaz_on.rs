use crate::ayaz_sentence::AyazSentence;
use crate::{AyazName, AyazResult, AyazStatement};
use ayaz_lexer::{AyazError, AyazKeyword, AyazMessage, AyazPlace, ayaz_message};

/// What is done in one case: `on flawed or failed`, and below it what then.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazOn {
    /// Where the `on` stands.
    pub place: AyazPlace,
    /// In which case.
    pub when: AyazCase,
    /// What is done then.
    pub inside: Vec<AyazStatement>,
}

/// The cases that there are. Any of those that are named is enough.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AyazCase {
    /// How a script went.
    Results(Vec<AyazResult>),
    /// What a command tells of while it goes, such as `bent`.
    Events(Vec<AyazName>),
}

impl AyazCase {
    /// Reads what stands behind `on`. With a `command` it is what this one tells of, and otherwise
    /// how a script went. In `known` are the words of the cases above; none may stand twice.
    pub fn read(
        sentence: &mut AyazSentence,
        command: Option<&AyazName>,
        known: &mut Vec<String>,
    ) -> Result<Self, AyazError> {
        let (mut results, mut events) = (Vec::new(), Vec::new());
        loop {
            let token = sentence.now();
            match (command, AyazResult::of(token.keyword())) {
                (None, Some(result)) => results.push(result),
                (Some(_), _) if token.is_word() && token.keyword().is_none() => {
                    events.push(AyazName::from(token));
                }
                _ => return Err(sentence.error(Self::what_there_is(sentence, command))),
            }
            if known.contains(&token.text) {
                return Err(sentence
                    .error(ayaz_message!(3005; "'{word}' stands here twice."; word = token.text)));
            }
            known.push(token.text.clone());
            sentence.step();
            if !sentence.accept_keyword(AyazKeyword::Or) {
                break;
            }
        }
        sentence.close()?;
        Ok(if command.is_some() { Self::Events(events) } else { Self::Results(results) })
    }

    /// What may stand behind `on`, for whoever writes something else.
    fn what_there_is(sentence: &AyazSentence, command: Option<&AyazName>) -> AyazMessage {
        use AyazKeyword::{Failed, Flawed, Flawless, On};
        let [on, flawless, flawed, failed] =
            [On, Flawless, Flawed, Failed].map(|word| sentence.vocabulary().spelling_of(word));
        let there = sentence.describe();
        match command {
            Some(name) => {
                ayaz_message!(3011; "Behind this '{on}' stands what '{name}' tells of on its way, \
                    not {there}."; on, name, there => there)
            }
            None => {
                ayaz_message!(3012; "Behind '{on}' stands {flawless}, {flawed} or {failed}, not \
                    {there}."; on, flawless, flawed, failed, there => there)
            }
        }
    }
}
