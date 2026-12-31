use crate::{AyazBoundCase, AyazBoundRepeat};
use ayaz_lexer::{AyazKeyword, AyazVocabulary};
use ayaz_parser::AyazResult;

/// How the ways are called on which a script can go on from a line. The runtime says which one was
/// taken, and a drawing shows them all; both ask here, so they can never speak of different ones.
pub struct AyazWay;

impl AyazWay {
    /// How a script can go.
    const RESULTS: [AyazResult; 3] = [AyazResult::Flawless, AyazResult::Flawed, AyazResult::Failed];

    /// The way behind a question.
    pub fn of_question(is_so: bool) -> &'static str {
        if is_so { "yes" } else { "no" }
    }

    /// The way behind a `repeat`. Its question is answered with yes or no; who only counts goes
    /// again, or is done.
    pub fn of_repeat(repeat: &AyazBoundRepeat, goes_again: bool) -> &'static str {
        match (&repeat.until, goes_again) {
            (Some(_), _) => Self::of_question(!goes_again),
            (None, true) => "again",
            (None, false) => "done",
        }
    }

    /// The way behind an `each`: it has somebody whose turn it is, or it is done.
    pub fn of_each(has_somebody: bool) -> &'static str {
        if has_somebody { "again" } else { "done" }
    }

    /// The results of which no `on` speaks.
    pub fn others(cases: &[AyazBoundCase]) -> Vec<AyazResult> {
        let is_other = |own: &AyazResult| cases.iter().all(|case| !case.results.contains(own));
        Self::RESULTS.into_iter().filter(is_other).collect()
    }

    /// The way that a result goes. Nothing when nobody asks for it.
    pub fn of_result(
        cases: &[AyazBoundCase],
        result: AyazResult,
        vocabulary: &AyazVocabulary,
    ) -> Option<String> {
        if cases.is_empty() {
            return None;
        }
        let case = cases.iter().find(|case| case.results.contains(&result));
        let results = case.map_or_else(|| Self::others(cases), |case| case.results.clone());
        Some(Self::of_results(&results, vocabulary))
    }

    /// `flawed or failed`
    pub fn of_results(results: &[AyazResult], vocabulary: &AyazVocabulary) -> String {
        let words = results.iter().map(|own| vocabulary.spelling_of(own.keyword()).to_string());
        Self::of_events(&words.collect::<Vec<_>>(), vocabulary)
    }

    /// Behind a command that may tell of something on its way: it is over. No event can be called
    /// like a word of the language, so nobody mixes them up.
    pub fn of_end(vocabulary: &AyazVocabulary) -> &str {
        vocabulary.spelling_of(AyazKeyword::End)
    }

    /// `bent or stuck`
    pub fn of_events(names: &[String], vocabulary: &AyazVocabulary) -> String {
        names.join(&format!(" {} ", vocabulary.spelling_of(AyazKeyword::Or)))
    }
}
