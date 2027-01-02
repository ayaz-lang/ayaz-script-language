use crate::ayaz_query_reader::AyazQueryReader;
use crate::ayaz_sentence::AyazSentence;
use crate::{AyazBlock, AyazCalculation, AyazName, AyazQuery};
use ayaz_lexer::{
    AyazAlphabet, AyazBasic, AyazError, AyazKeyword, AyazLine, AyazPlace, AyazTokenKind,
    AyazVocabulary, ayaz_message,
};

/// A value that is worked out again whenever something changes on which it hangs. Nobody has to
/// think of counting anew.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazMeasure {
    /// How it is called.
    pub name: AyazName,
    /// What it is: a number, a time, or yes or no.
    pub kind: AyazBasic,
    /// Where that stands.
    pub place: AyazPlace,
    /// Whether only its own page may use it.
    pub is_secret: bool,
    /// Where the value comes from.
    pub origin: AyazOrigin,
}

/// Where the value of a measure comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AyazOrigin {
    /// `measure Number all_fruit from apples + pears`
    Calculation(AyazCalculation),
    /// A block that begins with `select`.
    Query(Box<AyazQuery>),
    /// It is not known yet: somebody is still writing, or there is a mistake. The mistake is told,
    /// so nobody runs it, but an editor knows the name already.
    Unfinished,
}

impl AyazMeasure {
    /// Reads the block, or the one line that it is, and puts it to the others. As soon as it has a
    /// name it is there, also when a mistake follows.
    pub fn read(
        block: &AyazBlock,
        vocabulary: &AyazVocabulary,
        others: &mut Vec<Self>,
    ) -> Result<(), AyazError> {
        let line = &block.line;
        let mut sentence = AyazSentence::new(line, vocabulary);
        sentence.step();
        let place = sentence.now().place.clone();
        let kind = Self::read_kind(&mut sentence)?;
        let name = sentence.small_name("the name of the measure")?;
        let (is_secret, origin) = (line.secret.is_some(), AyazOrigin::Unfinished);
        let own = Self { name, kind, place, is_secret, origin };
        let origin = Self::read_origin(block, sentence);
        let (origin, mistake) = match origin {
            Ok(origin) => (origin, Ok(())),
            Err(mistake) => (AyazOrigin::Unfinished, Err(mistake)),
        };
        others.push(Self { origin, ..own });
        mistake
    }

    /// What stands behind the name.
    fn read_origin(block: &AyazBlock, mut sentence: AyazSentence) -> Result<AyazOrigin, AyazError> {
        let line = &block.line;
        if sentence.now().kind == AyazTokenKind::End {
            let mut query = AyazQueryReader::new(block, sentence.vocabulary());
            query.check_begin(line)?;
            Ok(AyazOrigin::Query(Box::new(query.read()?)))
        } else {
            Self::check_from(&mut sentence, line)?;
            let calculation = AyazCalculation::read(&mut sentence)?;
            sentence.close()?;
            Ok(AyazOrigin::Calculation(calculation))
        }
    }

    /// First it is said what it is, as with `const`, `def` and `fun`.
    fn read_kind(sentence: &mut AyazSentence) -> Result<AyazBasic, AyazError> {
        if let Some(kind @ (AyazBasic::Number | AyazBasic::Time | AyazBasic::Bool)) =
            sentence.basic()
        {
            sentence.step();
            return Ok(kind);
        }
        let (token, words) = (sentence.now(), sentence.vocabulary());
        let [number, time, truth] = [AyazBasic::Number, AyazBasic::Time, AyazBasic::Bool]
            .map(|basic| words.spelling_of(basic));
        if token.is_word() && !token.text.starts_with(AyazAlphabet::is_big) {
            let measure = words.spelling_of(AyazKeyword::Measure);
            return Err(sentence.error(ayaz_message!(4042; "Say first what it is, a {number}, a \
                {time} or a {truth}: {measure} {number} {name}"; number, time, truth, measure,
                name = token.text)));
        }
        Err(sentence.error(ayaz_message!(4043; "A measure is a {number}, a {time} or a {truth}.";
            number, time, truth)))
    }

    /// Between the name and the calculation stands `from`. It is worked out again and again, so the
    /// line says where it comes from, and not what it is.
    fn check_from(sentence: &mut AyazSentence, line: &AyazLine) -> Result<(), AyazError> {
        use AyazKeyword::{From, Select};
        let from = sentence.vocabulary().spelling_of(From);
        let words: Vec<_> = line.tokens.iter().take(3).map(|token| token.text.as_str()).collect();
        let front = words.join(" ");
        let token = sentence.now();
        if token.is_sign("=") || token.is_word_of("is") {
            return Err(sentence
                .error(ayaz_message!(4044; "Between the name and the calculation \
                stands '{from}': {front} {from} a + b."; from, front)));
        }
        if token.is_keyword(Select) {
            let message =
                ayaz_message!(4045; "A query begins in the next line, one step to the right.");
            return Err(sentence.error(message));
        }
        if !sentence.accept_keyword(From) {
            let text = token.place.text.split('#').next().unwrap_or_default();
            let count = token.place.column - 1;
            let rest: String = text.chars().skip(count).collect();
            return Err(sentence.error(ayaz_message!(4046; "Behind the name stands '{from}': \
                {front} {from} {rest}"; from, front, rest = rest.trim_end())));
        }
        if sentence.now().kind == AyazTokenKind::End {
            return Err(sentence.error(
                ayaz_message!(4047; "Behind '{from}' stands a question or a \
                calculation: {front} {from} a + b. A query begins in the next line, without \
                '{from}' behind the name."; from, front),
            ));
        }
        if sentence.now().is_keyword(Select) {
            return Err(sentence
                .error(ayaz_message!(4048; "A query begins in the next line, one \
                step to the right, without '{from}' behind the name."; from)));
        }
        Ok(())
    }
}
