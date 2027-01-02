use crate::ayaz_sentence::AyazSentence;
use crate::{AyazName, AyazReference};
use ayaz_lexer::{AyazError, AyazKeyword, AyazPlace, ayaz_message, ayaz_phrase};
use std::fmt::{Display, Formatter, Result as Written};

/// Somebody, and what is said to him: `door.open()`, `door.is_near(gate)`.
///
/// Without parentheses nothing is said. Then it is something that happens, `door.knocked`, or
/// something that a script has given back, `watch.dead`. Which of the two, the analyzer finds out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazCall {
    /// To whom it is said: `door`, or `search.found`, when another script has handed him on. Behind
    /// `when` a type speaks of itself, and then nobody stands here.
    pub owner: Option<Box<AyazReference>>,
    /// What is said.
    pub name: AyazName,
    /// What is handed over. There is an empty list for `()`, and none without parentheses.
    pub arguments: Option<Vec<AyazReference>>,
}

impl AyazCall {
    /// Where it begins.
    pub fn place(&self) -> &AyazPlace {
        &self.owner.as_ref().map_or(&self.name, |owner| &owner.name).place
    }

    /// Reads `door.is_near(gate)`.
    pub fn read(sentence: &mut AyazSentence) -> Result<Self, AyazError> {
        let word = sentence.vocabulary().spelling_of(AyazKeyword::Definition);
        let owner = sentence.name(&ayaz_phrase!("a name written with '{word}'"; word))?;
        sentence.expect_sign(".")?;
        let mut owner = AyazReference { name: owner, output: None };
        let mut name = sentence.name(ayaz_phrase!("the name of a [fun:function]"))?;
        // One more dot, so the first two belong together.
        if sentence.now().is_sign(".") && sentence.next().is_word() {
            sentence.accept_sign(".");
            let function = sentence.name(ayaz_phrase!("the name of a [fun:function]"))?;
            owner.output = Some(std::mem::replace(&mut name, function));
        }
        let arguments =
            if sentence.now().is_sign("(") { Some(Self::read_arguments(sentence)?) } else { None };
        Ok(Self { owner: Some(owner.into()), name, arguments })
    }

    /// Reads a line that tells somebody to do something, `door.open()`.
    pub fn read_order(sentence: &mut AyazSentence) -> Result<Self, AyazError> {
        if !sentence.now().is_word() || !sentence.next().is_sign(".") {
            let message = ayaz_message!(4018; "Here a [fun:function] is called, such as \
                first_guard.spawn().");
            return Err(sentence.error(message));
        }
        Self::read(sentence)
    }

    /// Reads `is_near(gate)`, as a type says it of itself.
    pub fn read_own(sentence: &mut AyazSentence) -> Result<Self, AyazError> {
        let name = sentence.name(ayaz_phrase!("the name of a [fun:function]"))?;
        Ok(Self { owner: None, name, arguments: Some(Self::read_arguments(sentence)?) })
    }

    /// What stands between the parentheses, with a comma between two of them.
    fn read_arguments(sentence: &mut AyazSentence) -> Result<Vec<AyazReference>, AyazError> {
        sentence.expect_sign("(")?;
        let mut arguments = Vec::new();
        while !sentence.accept_sign(")") {
            if !arguments.is_empty() {
                sentence.expect_sign(",")?;
            }
            arguments.push(AyazReference::read(sentence)?);
        }
        Ok(arguments)
    }
}

impl Display for AyazCall {
    /// As it is written: `door.is_near(gate)`.
    fn fmt(&self, out: &mut Formatter) -> Written {
        if let Some(owner) = &self.owner {
            write!(out, "{owner}.")?;
        }
        write!(out, "{}", self.name)?;
        let Some(arguments) = &self.arguments else { return Ok(()) };
        let names: Vec<_> = arguments.iter().map(ToString::to_string).collect();
        write!(out, "({})", names.join(", "))
    }
}
