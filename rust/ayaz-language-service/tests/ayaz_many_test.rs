//! What the editor knows of many things: whom a name means, and what may stand where.

use ayaz_language_service::{AyazLanguageService, AyazMeaningKind};
use ayaz_lexer::AyazVocabulary;

/// The one page.
const FILE: &str = "a/b/Forest.ayaz";
/// What stands on it.
const PAGE: &str = include_str!("many.ayaz");

/// The page, as an editor sees it, with this line in the place of the one that ends so.
fn service(old: &str, new: &str) -> (AyazLanguageService, usize) {
    let at = PAGE.lines().position(|line| line.ends_with(old)).unwrap_or_default();
    let lines = PAGE.lines().enumerate();
    let lines: Vec<_> = lines.map(|(own, line)| if own == at { new } else { line }).collect();
    let page = lines.join("\n");
    let words = AyazVocabulary::standard();
    (AyazLanguageService::new([(FILE, page.as_str())], &words), at + 1)
}

/// What is proposed at the end of such a line.
fn proposed(old: &str, new: &str) -> Vec<String> {
    let (service, line) = service(old, new);
    let (_, all) = service.propose(FILE, line, new.chars().count() + 1);
    all.into_iter().map(|own| own.text).collect()
}

/// In which line the word was declared that stands here for the so-manieth time.
fn declared_at(word: &str, many: usize) -> Option<(usize, AyazMeaningKind)> {
    let (service, _) = service("?", "?");
    let line = |line: usize| PAGE.lines().nth(line - 1).unwrap_or_default();
    let is_it = |own: &&ayaz_language_service::AyazSpoken| {
        let rest = line(own.place.line).get(own.place.column - 1..).unwrap_or_default();
        rest.starts_with(word) && own.length == word.len()
    };
    let own = service.words(FILE).iter().filter(is_it).nth(many)?;
    let meaning = service.meaning(own.meaning?)?;
    Some((meaning.place.line, meaning.kind))
}

/// Every `wolf` means the one of its own `each`, of its own query or of its own `trigger`.
#[test]
fn a_name_means_the_nearest() {
    let lines_with = |word: &str| {
        let lines = PAGE.lines().enumerate();
        let lines = lines.filter(|(_, line)| line.contains(word)).map(|(at, _)| at + 1);
        lines.collect::<Vec<_>>()
    };
    let heads = lines_with("each wolf from").into_iter();
    // Once where it gets the name, and once inside.
    let twice: Vec<_> = heads.flat_map(|line| [line, line]).collect();
    let (field, subject) = (AyazMeaningKind::Field, AyazMeaningKind::Subject);
    let trigger = lines_with("pass wolf from").into_iter().next().unwrap_or_default();
    // In the page: `wolf` behind `fun many Wolf`, twice in the first `each`, and so on.
    let all: Vec<_> = (0..20).filter_map(|many| declared_at("wolf", many)).collect();
    let of = |kind| all.iter().filter(move |own| own.1 == kind).map(|own| own.0);
    assert_eq!(of(subject).collect::<Vec<_>>(), twice);
    assert_eq!(of(field).collect::<Vec<_>>(), [trigger; 3]);
    let chosen = lines_with("measure many").into_iter().next().unwrap_or_default();
    assert_eq!(declared_at("strongest", 1), Some((chosen, AyazMeaningKind::Measure)));
}

/// Behind `from` stands whoever has many, and behind the dot only what gives them.
#[test]
fn an_each_is_written_by_hand() {
    let line = "each wolf from forest.wolf()";
    assert_eq!(proposed(line, "      each wolf "), ["from"]);
    assert_eq!(proposed(line, "      each wolf from "), ["forest", "strongest"]);
    assert_eq!(proposed(line, "      each wolf from forest."), ["wolf()"]);
    let inside = proposed("wolf.howl()", "         ");
    assert!(inside.contains(&"wolf.$0".to_string()), "{inside:?}");
    let below = proposed("forest.rest()", "      ");
    assert!(!below.contains(&"wolf.$0".to_string()), "{below:?}");
}

/// In a `trigger` somebody is handed over, and behind `when` stands what happens to him.
#[test]
fn a_trigger_is_written_by_hand() {
    let line = "when wolf.died";
    assert!(proposed(line, "      ").contains(&"pass".to_string()));
    assert_eq!(proposed(line, "      pass wolf "), ["from"]);
    assert_eq!(proposed(line, "      pass wolf from "), ["forest", "strongest"]);
    assert_eq!(proposed(line, "      pass wolf from forest."), ["wolf()"]);
    assert_eq!(proposed(line, "      pass wolf from forest.wolf() "), ["when"]);
    assert_eq!(proposed(line, "      pass wolf from forest.wolf() when "), ["wolf"]);
    assert_eq!(proposed(line, "      pass wolf from forest.wolf() when wolf."), ["died"]);
    assert_eq!(proposed(line, "      wolf from forest.wolf() when wolf."), ["died"]);
}

/// A `measure many` has no `do`, and is put in order by a number.
#[test]
fn a_choice_is_written_by_hand() {
    let head = "measure many Wolf strongest";
    assert!(proposed(head, "measure ").contains(&"many".to_string()));
    let types = proposed(head, "measure many ");
    assert_eq!(types, ["Wolf", "Forest"]);
    assert!(proposed(head, "measure many Wolf ").is_empty());
    let lines = proposed("limit 1", "   ");
    assert!(!lines.contains(&"do".to_string()), "{lines:?}");
    let order = "order x.health() descend";
    assert_eq!(proposed(order, "   order "), ["x", "forest"]);
    assert_eq!(proposed(order, "   order x."), ["health()"]);
}
