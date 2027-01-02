use crate::ayaz_sentence::AyazSentence;
use crate::{AyazCall, AyazName, AyazStatement};
use ayaz_lexer::{
    AyazAlphabet, AyazError, AyazKeyword, AyazTokenKind, AyazUnit, ayaz_message, ayaz_phrase,
};

/// Does all of it once for each of many things, one after the other.
///
/// ```text
/// each wolf from forest.wolf()      all that somebody has
///    wolf.howl()
/// end each
///
/// each wolf from strongest_wolf     those that a `measure many` has chosen
///    ...
/// end each
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazEach {
    /// What each of them is called, and only in here.
    pub name: AyazName,
    /// Where they come from.
    pub source: AyazEachSource,
    /// What is done for every one of them.
    pub inside: Vec<AyazStatement>,
}

/// Where the things of an `each` come from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AyazEachSource {
    /// All that somebody has: `forest.wolf()`.
    Things(AyazCall),
    /// Those that a `measure many` has chosen: `strongest_wolf`.
    Choice(AyazName),
}

impl AyazEach {
    /// Reads the first line, behind its first word: the name, and where they come from. The word is
    /// `each`, or the `pass` of a `trigger`.
    pub(crate) fn read(
        sentence: &mut AyazSentence,
        word: AyazKeyword,
    ) -> Result<(AyazName, AyazEachSource), AyazError> {
        let words = sentence.vocabulary();
        let [each, from] = [word, AyazKeyword::From].map(|word| words.spelling_of(word));
        let is_type = sentence.now().text.starts_with(AyazAlphabet::is_big);
        if is_type && sentence.next().kind == AyazTokenKind::Name {
            return Err(sentence.error(ayaz_message!(3006; "What each of them is stands in its \
                '{many}' already. Here stands only its name: {each} {name} {from} ...";
                many = words.spelling_of(AyazKeyword::Many), each, name = sentence.next().text,
                from)));
        }
        let name = sentence.small_name("the name for each of them, such as wolf")?;
        if !sentence.accept_keyword(AyazKeyword::From) {
            return Err(sentence.error(
                ayaz_message!(3007; "Behind the name stands '{from}', and \
                then whose they are: {each} {name} {from} forest.wolf(). Here stands {found}.";
                from, each, name, found => sentence.describe()),
            ));
        }
        if let AyazTokenKind::Number(_) = sentence.now().kind {
            let [repeat, turn] =
                [words.spelling_of(AyazKeyword::Repeat), words.spelling_of(AyazUnit::Turn)];
            return Err(sentence.error(
                ayaz_message!(3008; "'{each}' goes through things, and not \
                through numbers. How often something is done says '{repeat}': {repeat} \
                push_count.{turn}"; each, repeat, turn),
            ));
        }
        let source = Self::read_source(sentence)?;
        Ok((name, source))
    }

    /// Somebody who has many, or the name of a measure that gives them.
    fn read_source(sentence: &mut AyazSentence) -> Result<AyazEachSource, AyazError> {
        if sentence.now().is_word() && sentence.next().is_sign(".") {
            return Ok(AyazEachSource::Things(AyazCall::read(sentence)?));
        }
        let measure = sentence.vocabulary().spelling_of(AyazKeyword::Measure);
        let what =
            ayaz_phrase!("somebody who has many, such as forest.wolf(), or a '{measure}'"; measure);
        Ok(AyazEachSource::Choice(sentence.name(&what)?))
    }
}
