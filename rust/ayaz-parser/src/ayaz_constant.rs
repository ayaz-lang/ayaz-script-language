use crate::ayaz_sentence::AyazSentence;
use crate::ayaz_suggestion::AyazSuggestion;
use crate::{AyazName, AyazValue};
use ayaz_lexer::{
    AyazBasic, AyazError, AyazKeyword, AyazLine, AyazNumber, AyazTokenKind, AyazUnit,
    AyazVocabulary, ayaz_message, ayaz_phrase,
};

/// A value that never changes, with its name: `const Time short_rest 2.second`.
///
/// So a number stands in one place only, and its name says what it is good for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazConstant {
    /// How it is called.
    pub name: AyazName,
    /// What it holds.
    pub value: AyazValue,
    /// Whether only its own page may use it.
    pub is_secret: bool,
}

impl AyazConstant {
    /// Whether the value stands in the next line, one step to the right: a long text may do that.
    pub fn goes_on(line: &AyazLine, next: &AyazLine, vocabulary: &AyazVocabulary) -> bool {
        let kind = line.tokens.get(1).and_then(|kind| vocabulary.basic_of(&kind.text));
        line.tokens.len() == 3 && kind == Some(AyazBasic::Text) && next.depth == 1
    }

    /// Reads the line, and the `next` one if the value stands there.
    pub fn read(
        line: &AyazLine,
        next: Option<&AyazLine>,
        vocabulary: &AyazVocabulary,
    ) -> Result<Self, AyazError> {
        let mut sentence = AyazSentence::new(line, vocabulary);
        sentence.step();
        sentence.check_small()?;
        let basic = sentence.basic();
        if !matches!(basic, Some(AyazBasic::Number | AyazBasic::Time | AyazBasic::Text)) {
            return Err(sentence
                .error(ayaz_message!(4030; "A [const:constant] is a Number, a Time or a Text.")));
        }
        sentence.step();
        let name = sentence.small_name(ayaz_phrase!("the name of the [const:constant]"))?;
        Self::check_between(&sentence, line, &name)?;
        let value = match basic {
            Some(AyazBasic::Text) => {
                let sentence = next.map_or(sentence, |next| AyazSentence::new(next, vocabulary));
                AyazValue::Text(Self::read_text(sentence)?)
            }
            Some(AyazBasic::Time) => Self::read_time(sentence, &name)?,
            _ => Self::read_number(sentence, &name)?,
        };
        Ok(Self { name, value, is_secret: line.secret.is_some() })
    }

    /// Other languages write a sign between the name and the value.
    fn check_between(
        sentence: &AyazSentence,
        line: &AyazLine,
        name: &AyazName,
    ) -> Result<(), AyazError> {
        let is_between = sentence.now().is_sign("=") || sentence.now().is_word_of("is");
        let [Some(word), Some(kind)] = [line.tokens.first(), line.tokens.get(1)] else {
            return Ok(());
        };
        if !is_between {
            return Ok(());
        }
        Err(sentence.error(ayaz_message!(4031; "Nothing stands in between: {word} {kind} {name} \
            and then the value."; word = word.text, kind = kind.text, name)))
    }

    /// A text in quotes, with something in it.
    pub fn read_text(mut sentence: AyazSentence) -> Result<String, AyazError> {
        let token = sentence.now();
        if token.kind != AyazTokenKind::Text {
            let message = ayaz_message!(4032; "A text in quotes stands here, not {found}.";
                found => sentence.describe());
            return Err(sentence.error(message));
        }
        if token.text.trim().is_empty() {
            return Err(sentence.error(ayaz_message!(4033; "This text is empty.")));
        }
        sentence.step();
        sentence.close()?;
        Ok(token.text.clone())
    }

    /// The digits at the front of a number or a time.
    fn read_digits(sentence: &mut AyazSentence) -> Result<AyazNumber, AyazError> {
        let AyazTokenKind::Number(number) = sentence.now().kind else {
            let message = ayaz_message!(4034; "A number stands here, not {found}.";
                found => sentence.describe());
            return Err(sentence.error(message));
        };
        sentence.step();
        Ok(number)
    }

    /// A number without a unit. Whoever writes one meant a time, or how often.
    fn read_number(mut sentence: AyazSentence, name: &AyazName) -> Result<AyazValue, AyazError> {
        let written = &sentence.now().text;
        let number = Self::read_digits(&mut sentence)?;
        let words = sentence.vocabulary();
        let unit = sentence.now().is_sign(".").then_some(sentence.next());
        let Some((unit, kind)) =
            unit.and_then(|unit| words.unit_of(&unit.text).map(|kind| (unit, kind)))
        else {
            sentence.close()?;
            return Ok(AyazValue::Number(number));
        };
        let constant = words.spelling_of(AyazKeyword::Constant);
        let text = &unit.text;
        Err(unit.place.error(if kind == AyazUnit::Turn {
            let number = words.spelling_of(AyazBasic::Number);
            let repeat = words.spelling_of(AyazKeyword::Repeat);
            ayaz_message!(4035; "The number stands alone, and '{text}' stands where it is used: \
                {constant} {number} {name} {written}, and then: {repeat} {name}.{text}"; text,
                constant, number, name, written, repeat)
        } else {
            let time = words.spelling_of(AyazBasic::Time);
            ayaz_message!(4036; "{written}.{text} is a time: {constant} {time} {name} \
                {written}.{text}"; written, text, constant, time, name)
        }))
    }

    /// A number with one unit behind it.
    fn read_time(mut sentence: AyazSentence, name: &AyazName) -> Result<AyazValue, AyazError> {
        let (first, words) = (sentence.now(), sentence.vocabulary());
        let number = Self::read_digits(&mut sentence)?;
        if !sentence.accept_sign(".") {
            let second = words.spelling_of(AyazUnit::Second);
            let message =
                ayaz_message!(4037; "A time is written with its unit, such as 5.{second}."; second);
            return Err(sentence.error(message));
        }
        let unit = Self::read_unit(&sentence, name, &first.text)?;
        sentence.step();
        let Some(seconds) = unit.in_seconds(number) else {
            return Err(first.place.error(ayaz_message!(1007; "This number is too big.")));
        };
        if matches!(sentence.now().kind, AyazTokenKind::Number(_)) {
            let [constant, measure, from] =
                [AyazKeyword::Constant, AyazKeyword::Measure, AyazKeyword::From]
                    .map(|keyword| words.spelling_of(keyword));
            let time = words.spelling_of(AyazBasic::Time);
            return Err(sentence.error(
                ayaz_message!(4038; "One time has one unit. Give each its own constant \
                    ({constant}), and add them: {measure} {time} all_of_it {from} one + \
                    other";
                constant, measure, time, from),
            ));
        }
        if seconds.is_below_zero() {
            return Err(first.place.error(ayaz_message!(4039; "A time is not below zero.")));
        }
        sentence.close()?;
        Ok(AyazValue::Time(seconds))
    }

    /// The unit that stands here. A turn is one too, but it is no time.
    fn read_unit(
        sentence: &AyazSentence,
        name: &AyazName,
        written: &str,
    ) -> Result<AyazUnit, AyazError> {
        let (token, words) = (sentence.now(), sentence.vocabulary());
        match words.unit_of(&token.text).filter(|_| token.is_word()) {
            Some(AyazUnit::Turn) => {
                let [constant, repeat] = [AyazKeyword::Constant, AyazKeyword::Repeat]
                    .map(|keyword| words.spelling_of(keyword));
                let (number, turn) = (words.spelling_of(AyazBasic::Number), &token.text);
                Err(sentence.error(ayaz_message!(4040; "A turn is no time, it says how often: \
                    {constant} {number} {name} {written}, and where it is used: {repeat} \
                    {name}.{turn}"; constant, number, name, written, repeat, turn)))
            }
            Some(unit) => Ok(unit),
            None => Err(sentence.error(ayaz_message!(4041; "A time says {units}.{near}";
                units => words.one_of(&AyazUnit::TIMES), near => AyazSuggestion::near(
                &token.text, AyazUnit::TIMES.map(|unit| words.spelling_of(unit)) )))),
        }
    }
}
