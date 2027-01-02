use crate::ayaz_condition_reader::AyazConditionReader;
use crate::ayaz_sentence::AyazSentence;
use crate::{AyazCondition, AyazConditionPlace, AyazEach, AyazEachSource, AyazName};
use ayaz_lexer::{AyazAlphabet, AyazError, AyazKeyword, AyazPlace, AyazTokenKind, ayaz_message};

/// Out of many, the one to whom something has happened. It stands in a `trigger`:
///
/// ```text
/// pass guard from night_guard                    somebody has come to those whom a measure chooses
/// pass wolf from forest.wolf() when wolf.died    something has happened to one of them
/// wolf from forest.wolf() when wolf.died         the same, and the script need not know to whom
/// ```
///
/// What stays so is chosen by a `measure many`, and nowhere else. An event is over in a moment, so
/// no measure can hold it; it stands behind `when`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazAbout {
    /// What he is called.
    pub name: AyazName,
    /// Where they come from.
    pub source: AyazEachSource,
    /// Whether he is handed over to the script. Then it runs once for each of them.
    pub is_passed: bool,
    /// Where the line begins.
    pub place: AyazPlace,
}

impl AyazAbout {
    /// Whether the line in a `trigger` is about one of many.
    pub(crate) fn is_there(sentence: &AyazSentence) -> bool {
        let (now, next) = (sentence.now(), sentence.next());
        now.is_keyword(AyazKeyword::Pass)
            || now.kind == AyazTokenKind::Name && next.is_keyword(AyazKeyword::From)
    }

    /// Reads the line. Without a `when` nothing is asked: whoever is one of them wakes the script
    /// up, and that is a condition in which nothing stands.
    pub(crate) fn read(sentence: &mut AyazSentence) -> Result<(AyazCondition, Self), AyazError> {
        let place = sentence.now().place.clone();
        let is_passed = sentence.accept_keyword(AyazKeyword::Pass);
        let (name, source) = AyazEach::read(sentence, AyazKeyword::Pass)?;
        let condition = if sentence.accept_keyword(AyazKeyword::When) {
            AyazConditionReader::new(sentence, AyazConditionPlace::Script).read()?
        } else {
            sentence.close()?;
            Self::check_when(sentence, &name, &source, is_passed)?;
            AyazCondition::All(Vec::new())
        };
        Ok((condition, Self { name, source, is_passed, place }))
    }

    /// Without a `when` there has to be a measure that chooses, and somebody who is handed over.
    fn check_when(
        sentence: &AyazSentence,
        name: &AyazName,
        source: &AyazEachSource,
        is_passed: bool,
    ) -> Result<(), AyazError> {
        let words = sentence.vocabulary();
        let [when, measure, many] = [AyazKeyword::When, AyazKeyword::Measure, AyazKeyword::Many]
            .map(|word| words.spelling_of(word));
        if let AyazEachSource::Things(call) = source {
            return Err(sentence.error(ayaz_message!(3001; "This says who, and not when. What \
                happens to him stands here: {when} {name}.died. What stays so is chosen by a \
                '{measure} {many}', and its name stands in the place of {call}."; when, name,
                measure, many, call)));
        }
        if !is_passed {
            let truth = words.spelling_of(ayaz_lexer::AyazBasic::Bool);
            return Err(sentence.error(
                ayaz_message!(3002; "Nobody is handed over here, so it is \
                only asked whether there is somebody. That is a '{measure} {truth}'. Or write \
                '{pass}' in front."; measure, truth,
                pass = words.spelling_of(AyazKeyword::Pass)),
            ));
        }
        Ok(())
    }

    /// A type and a name, as `input` has them, do not say whose they are.
    pub(crate) fn check_no_type(sentence: &AyazSentence) -> Result<(), AyazError> {
        let (kind, name) = (sentence.now(), sentence.next());
        let is_big =
            kind.kind == AyazTokenKind::Name && kind.text.starts_with(AyazAlphabet::is_big);
        if !is_big || name.kind != AyazTokenKind::Name {
            return Ok(());
        }
        let [pass, from, when] = [AyazKeyword::Pass, AyazKeyword::From, AyazKeyword::When]
            .map(|word| sentence.vocabulary().spelling_of(word));
        Err(sentence.error(ayaz_message!(3003; "Say whose they are: {pass} {name} {from} \
            castle.guard() {when} ... A type alone would mean every {kind} that there is, \
            wherever he may be."; pass, name = name.text, from, when, kind = kind.text)))
    }
}
