use crate::ayaz_sentence::AyazSentence;
use crate::ayaz_suggestion::AyazSuggestion;
use crate::{AyazName, AyazReference};
use ayaz_lexer::{AyazAlphabet, AyazError, AyazKeyword, AyazTokenKind, ayaz_message};

/// A script that another one starts: `GoTo way_home(who: horse, target: stable)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazStart {
    /// Which script.
    pub script: AyazName,
    /// The name that it has here. There may be two of the same script, and each has its own.
    pub name: AyazName,
    /// What it is given.
    pub given: Vec<AyazGiven>,
}

/// One thing that a script is given: `who: horse`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazGiven {
    /// Which input it is for. It has to be said, and when it is missing, the analyzer helps out: it
    /// knows the names of the inputs.
    pub input: Option<AyazName>,
    /// What is given.
    pub value: AyazReference,
}

impl AyazStart {
    /// Whether a script starts here, `GoTo way_home`, and not only a name stands here, `way_home`.
    /// A script is written big. Some alphabets have no big letters; there one sees it by the
    /// second name.
    pub fn is_there(sentence: &AyazSentence) -> bool {
        let is_name = sentence.now().kind == AyazTokenKind::Name;
        let has_name = sentence.next().kind == AyazTokenKind::Name;
        let first = sentence.now().text.chars().next().filter(|_| is_name);
        first.is_some_and(|first| {
            AyazAlphabet::is_big(first) || AyazAlphabet::begins_type(first) && has_name
        })
    }

    /// Reads it. `before` is the word in front, `await` or `task`, for the mistakes.
    pub fn read(sentence: &mut AyazSentence, before: AyazKeyword) -> Result<Self, AyazError> {
        let script = sentence.name("a script")?;
        if sentence.now().kind == AyazTokenKind::End {
            let word = sentence.vocabulary().spelling_of(before);
            return Err(sentence.error(
                ayaz_message!(3039; "Behind '{script}' stands the name it \
                has here, such as '{word} {script} {own}'."; script, word,
                own = AyazSuggestion::small(&script.text)),
            ));
        }
        let name = sentence.small_name("the name it has here")?;
        let given = Self::read_all_given(sentence, &script)?;
        let [within, ensure] = [AyazKeyword::Within, AyazKeyword::Ensure]
            .map(|word| sentence.vocabulary().spelling_of(word));
        if sentence.now().is_keyword(AyazKeyword::Within) {
            return Err(sentence.error(
                ayaz_message!(3040; "A script has no '{within}' behind it. \
                How long it may take stands in the '{ensure}' of '{script}'."; within, ensure,
                script),
            ));
        }
        Ok(Self { script, name, given })
    }

    /// What stands between the parentheses, if there are any. Each one is said by its name, so
    /// nobody has to know the order.
    fn read_all_given(
        sentence: &mut AyazSentence,
        script: &AyazName,
    ) -> Result<Vec<AyazGiven>, AyazError> {
        let mut all = Vec::new();
        if !sentence.now().is_sign("(") {
            return Ok(all);
        }
        if sentence.next().is_sign(")") {
            let message = ayaz_message!(3041; "Nothing is given, so no parentheses stand here.");
            return Err(sentence.error(message));
        }
        sentence.step();
        loop {
            all.push(Self::read_given(sentence, script)?);
            if !sentence.accept_sign(",") {
                break;
            }
        }
        sentence.expect_sign(")")?;
        Ok(all)
    }

    /// Reads `who: horse`.
    fn read_given(sentence: &mut AyazSentence, script: &AyazName) -> Result<AyazGiven, AyazError> {
        let token = sentence.now();
        if token.is_word() && sentence.next().is_sign(":") {
            let input = Some(AyazName::from(token));
            sentence.step();
            sentence.step();
            let value = AyazReference::read_given(sentence, &format!("{}:", token.text))?;
            return Ok(AyazGiven { input, value });
        }
        if token.kind != AyazTokenKind::Name {
            let input = sentence.vocabulary().spelling_of(AyazKeyword::Input);
            return Err(sentence
                .error(ayaz_message!(3042; "Say what it is, by the name from the \
                '{input}' of '{script}', such as 'target: stable'."; input, script)));
        }
        Ok(AyazGiven { input: None, value: AyazReference::read_given(sentence, "")? })
    }
}
