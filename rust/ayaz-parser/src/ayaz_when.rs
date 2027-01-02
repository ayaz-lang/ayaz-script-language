use crate::ayaz_condition_reader::AyazConditionReader;
use crate::ayaz_sentence::AyazSentence;
use crate::{AyazCondition, AyazConditionPlace, AyazName, AyazResult};
use ayaz_lexer::{AyazError, AyazKeyword, AyazMessage, AyazTokenKind, ayaz_message};

/// What stands behind `when`: the condition under which a command can be given, or what an event
/// follows from.
///
/// ```text
/// fun open() when not is_locked()          only then it can be opened
/// event opened when open() flawless        it follows from the command
/// event lit when is_on()                   it follows when this becomes true
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazWhen {
    /// The command that has to be over, and how it has to have gone. Only an event has it.
    pub after: Option<(AyazName, Vec<AyazResult>)>,
    /// What has to be so.
    pub condition: Option<AyazCondition>,
}

impl AyazWhen {
    /// When it is wrong it is left out, and the mistake stands beside it. Whose it is has a name
    /// already, and an editor shall know that one.
    pub(crate) fn or_none(
        read: Result<Option<Self>, AyazError>,
    ) -> (Option<Self>, Result<(), AyazError>) {
        match read {
            Ok(when) => (when, Ok(())),
            Err(mistake) => (None, Err(mistake)),
        }
    }

    /// Behind a command. The line may also end without it.
    pub fn read(sentence: &mut AyazSentence) -> Result<Option<Self>, AyazError> {
        if !Self::is_there(sentence, "what has to be true")? {
            return Ok(None);
        }
        let mut reader = AyazConditionReader::new(sentence, AyazConditionPlace::Type);
        let condition = Some(reader.read()?);
        sentence.close()?;
        Ok(Some(Self { after: None, condition }))
    }

    /// Behind an event. There a command may stand first, and how it went.
    pub fn read_of_event(sentence: &mut AyazSentence) -> Result<Option<Self>, AyazError> {
        if !Self::is_there(sentence, "what it follows from")? {
            return Ok(None);
        }
        let mut reader = AyazConditionReader::new(sentence, AyazConditionPlace::Type);
        let first = reader.read_one()?;
        let is_call = matches!(first, AyazCondition::Call(_));
        let results = if is_call { reader.read_results()? } else { Vec::new() };
        let (AyazCondition::Call(call), false) = (&first, results.is_empty()) else {
            let condition = Some(reader.read_joined(first)?);
            sentence.close()?;
            return Ok(Some(Self { after: None, condition }));
        };
        let name = call.name.clone();
        if let Some(given) = call.arguments.iter().flatten().next() {
            return Err(given.name.place.error(ayaz_message!(2030; "What was given makes no \
                difference here, so nothing stands in the parentheses: {name}()."; name)));
        }
        let condition = Self::read_besides(sentence)?;
        sentence.close()?;
        Ok(Some(Self { after: Some((name, results)), condition }))
    }

    /// Whether the line goes on with `when`. If not, it ends here. `what` says to people what they
    /// forgot.
    fn is_there(
        sentence: &mut AyazSentence,
        what: impl Into<AyazMessage>,
    ) -> Result<bool, AyazError> {
        let place = &sentence.now().place;
        if !sentence.accept_keyword(AyazKeyword::When) {
            sentence.close()?;
            return Ok(false);
        }
        if sentence.now().kind == AyazTokenKind::End {
            let when = sentence.vocabulary().spelling_of(AyazKeyword::When);
            return Err(place
                .error(ayaz_message!(2031; "Behind '{when}' stands {what}, such as '{when} \
                    is_open()'."; when, what => what)));
        }
        Ok(true)
    }

    /// What has to be true besides, in the moment in which the command is over.
    fn read_besides(sentence: &mut AyazSentence) -> Result<Option<AyazCondition>, AyazError> {
        use AyazKeyword::{And, Or, Xor};
        let reader = AyazConditionReader::new(sentence, AyazConditionPlace::Type);
        if let Some(Or | Xor) = reader.join() {
            let message = ayaz_message!(2032; "An event follows from one command alone. Give it a \
                second event.");
            return Err(sentence.error(message));
        }
        if !sentence.accept_keyword(And) {
            return Ok(None);
        }
        let mut reader = AyazConditionReader::new(sentence, AyazConditionPlace::Type);
        let first = reader.read_one()?;
        if let Some(join @ (Or | Xor)) = reader.join() {
            let [and, other] = [And, join].map(|word| sentence.vocabulary().spelling_of(word));
            return Err(sentence.error(ayaz_message!(4008; "'{first}' and '{second}' stand here \
                together. Which one goes first? Say it with parentheses."; first = and,
                second = other)));
        }
        Ok(Some(reader.read_joined(first)?))
    }
}
