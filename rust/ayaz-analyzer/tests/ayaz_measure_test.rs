//! Holds the names in conditions and measures against the reader in C#.
//!
//! The albums are those of the parser. There, everything about names was set apart; here nothing
//! is. What the parser itself has found to be wrong does not count here, because it was looked at
//! there.

#[path = "shared/ayaz_better.rs"]
mod ayaz_better;

use ayaz_analyzer::{AyazAnalyzer, AyazBinder, AyazModel, AyazValueType};
use ayaz_better::says_it_better;
use ayaz_lexer::{AyazBasic, AyazError, AyazLexer, AyazVocabulary};
use ayaz_parser::{AyazCondition, AyazConditionPlace, AyazParser, AyazProject};

/// What the conditions and the measures of the albums speak of.
const YARD: &str = include_str!("yard.ayaz");

/// How many are the same, and what is not.
#[derive(Default)]
struct AyazTally {
    /// Nothing is wrong.
    clean: usize,
    /// The same mistake.
    same: usize,
    /// Something was wrong with the form already.
    form: usize,
    /// We say it better.
    better: usize,
    /// What nobody can explain.
    wrong: Vec<String>,
}

impl AyazTally {
    /// Holds one answer against the one of the teacher. Without a mistake there is only a dot.
    fn add(&mut self, text: &str, said: &str, ours: Option<String>) {
        let Some(ours) = ours else {
            self.form += 1;
            return;
        };
        if said.starts_with('.') && ours == "." {
            self.clean += 1;
        } else if said == ours {
            self.same += 1;
        } else if says_it_better(said, &ours) {
            self.better += 1;
        } else {
            self.wrong.push(format!("{text}\n  teacher: {said}\n  ours:    {ours}"));
        }
    }

    /// Nothing may be left that differs.
    fn close(self) {
        let Self { clean, same, form, better, mut wrong } = self;
        println!(
            "{clean} clean, {same} with a mistake, {form} with a wrong form, {better} said \
             better; {} differ",
            wrong.len()
        );
        assert!(clean > 20, "There is no album");
        wrong.truncate(12);
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}

/// An album of the parser, or another one.
fn album(own: &str, other: &str) -> String {
    let own = format!("{}/../ayaz-parser/tests/{own}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(std::env::var(other).unwrap_or(own)).unwrap_or_default()
}

/// Reads a project of one page. The mistakes are those of the parser, or else of the analyzer.
fn read(text: &str, words: &AyazVocabulary) -> (AyazModel, Vec<AyazError>, bool) {
    let file = "a/b/A.ayaz";
    let (lines, mut form) = AyazLexer::new(file, text, words).read();
    let (page, more) = AyazParser::new(file, words).read(lines);
    form.extend(more);
    let (model, mut mistakes) = AyazAnalyzer::new(&AyazProject::new(page), words).read();
    // Nobody speaks of most of what the albums declare.
    mistakes.retain(|own| !own.message.contains(" is never used."));
    if form.is_empty() { (model, mistakes, true) } else { (model, form, false) }
}

fn say(mistake: &AyazError) -> String {
    format!("!{}", mistake.to_string().replace('\n', "\\n"))
}

#[test]
fn the_conditions_mean_the_same() {
    let words = AyazVocabulary::standard();
    let (model, mistakes, _) = read(&format!("package @a.@b\n{YARD}"), &words);
    assert_eq!(mistakes, []);
    let album = album("conditions.txt", "AYAZ_CONDITIONS");
    let lines: Vec<_> = album.lines().collect();
    let (mut all, mut behind_when) = (AyazTally::default(), AyazTally::default());
    for photo in lines.chunk_by(|_, next| !next.starts_with('=')) {
        let [place, text, said] = photo else { continue };
        let place = place.trim_start_matches('=');
        let text = text.trim_start_matches('|');
        if ["command", "event"].contains(&place) {
            behind_when.add(&format!("{place} {text}"), said, bind_when(&words, place, text));
            continue;
        }
        all.add(&format!("{place} {text}"), said, bind(model.clone(), &words, place, text));
    }
    all.close();
    behind_when.close();
}

/// The same behind `when`. It stands in a type, so the whole page is read. The line is longer there
/// than in the album, so only the words count.
fn bind_when(words: &AyazVocabulary, place: &str, text: &str) -> Option<String> {
    let line = if place == "command" { "   fun open()" } else { "   event knocked" };
    let yard = YARD.replacen(line, &format!("{line} when {text}"), 1);
    let (_, mistakes, is_formed) = read(&format!("package @a.@b\n{yard}"), words);
    let own = mistakes.first().map_or(".".to_string(), |own| format!("!a.ayaz, {}", own.message));
    is_formed.then_some(own)
}

/// Finds the names in one condition. Nothing comes back when its form is wrong.
fn bind(mut model: AyazModel, words: &AyazVocabulary, place: &str, text: &str) -> Option<String> {
    let (lines, _) = AyazLexer::new("a.ayaz", text, words).read();
    let who =
        if place == "script" { AyazConditionPlace::Script } else { AyazConditionPlace::Query };
    let condition = AyazCondition::read(lines.first()?, words, who).ok()?;
    let lamp = model.at("@a.@b.Lamp").map(AyazValueType::Thing);
    let binder = AyazBinder::new(&mut model, words, 0);
    let mut binder = match (place, lamp) {
        ("query", Some(lamp)) => binder.with_subject("x", lamp),
        ("numbers", _) => binder.with_subject("n", AyazValueType::Basic(AyazBasic::Number)),
        _ => binder,
    };
    Some(binder.bind_condition(&condition).map_or_else(|own| say(&own), |_| ".".to_string()))
}

#[test]
fn the_measures_mean_the_same() {
    let words = AyazVocabulary::standard();
    let album = album("measures.txt", "AYAZ_MEASURES");
    let lines: Vec<_> = album.lines().collect();
    let mut all = AyazTally::default();
    for photo in lines.chunk_by(|_, next| !next.starts_with('=')) {
        let [text, said] = photo else { continue };
        let text = text.strip_prefix('=').unwrap_or(text);
        let page =
            format!("package @a.@b\n{}\n{YARD}const Number nine 9\n", text.replace("\\n", "\n"));
        let (_, mistakes, is_formed) = read(&page, &words);
        let ours = mistakes.first().map_or(".".to_string(), say);
        all.add(text, said, is_formed.then_some(ours));
    }
    all.close();
}

/// The mistakes of the analyzer on the page with the yard and these lines.
fn mistakes_of(lines: &str) -> Vec<String> {
    let words = AyazVocabulary::standard();
    let (_, mistakes, is_formed) = read(&format!("package @a.@b\n{YARD}{lines}"), &words);
    assert!(is_formed, "{mistakes:?}");
    mistakes.into_iter().map(|own| own.message).collect()
}

#[test]
fn a_measure_does_not_read_itself() {
    // Whoever only looks at the circle from outside is not told of.
    let circle = "measure Number a from b + two\nmeasure Number b from c + two\n\
                  measure Number c from b + two";
    assert_eq!(mistakes_of(circle), ["'b' reads itself, by way of b, c."]);
    let own = "measure Number a from a + two";
    assert_eq!(mistakes_of(own), ["'a' reads itself, by way of a."]);
}

#[test]
fn measures_can_build_on_each_other() {
    // Each one reads the one before twice. Whoever goes every way would never come to the end.
    let name = |number: usize| {
        let digits = number.to_string();
        digits.bytes().map(|digit| char::from(digit - b'0' + b'a')).collect::<String>()
    };
    let more = (1..5000).map(|own| {
        let last = name(own - 1);
        format!("measure Number m_{} from m_{last} + m_{last}\n", name(own))
    });
    let all = format!("measure Number m_a from two + two\n{}", more.collect::<String>());
    assert_eq!(mistakes_of(&all), Vec::<String>::new());
}

#[test]
fn a_range_has_an_end() {
    let query = |range: &str| {
        mistakes_of(&format!(
            "measure Number so_many\n   select n\n   from {range}\n   do count(n)\nend measure"
        ))
    };
    let too_many = ["A query looks at 100000 numbers at most."];
    assert_eq!(query("1 to 100000"), Vec::<String>::new());
    assert_eq!(query("1 to 100001"), too_many);
    assert_eq!(query("0 to 9999.9 step 0.1"), Vec::<String>::new());
    assert_eq!(query("0 to 10000 step 0.1"), too_many);
    assert_eq!(query("0 to 79228162514264337593543950335 step 0.0000000001"), too_many);
}
