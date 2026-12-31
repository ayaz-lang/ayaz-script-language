//! Holds the sense of scripts against the reader in C#: whether every name is there, whether a
//! script that is awaited was started, whether a `repeat` rests, and so on.
//!
//! The album is the one of the parser. There, everything about the sense was set apart; here
//! nothing is. What the parser itself has found to be wrong was looked at there.

#[path = "shared/ayaz_better.rs"]
mod ayaz_better;

use ayaz_analyzer::AyazAnalyzer;
use ayaz_better::says_it_better;
use ayaz_lexer::{AyazLexer, AyazVocabulary};
use ayaz_parser::{AyazParser, AyazProject};

/// What the scripts of the album speak of.
const STAGE: &str = include_str!("stage.ayaz");

/// The mistakes of a page with these lines and the stage below them. Nothing comes back when their
/// form is wrong already.
fn mistakes_of(lines: &str) -> Option<Vec<String>> {
    let (words, file) = (AyazVocabulary::standard(), "a/b/A.ayaz");
    let text = format!("package @a.@b\n{lines}\n{STAGE}");
    let (lines, form) = AyazLexer::new(file, &text, &words).read();
    let (page, more) = AyazParser::new(file, &words).read(lines);
    if !form.is_empty() || !more.is_empty() {
        return None;
    }
    let (_, mistakes) = AyazAnalyzer::new(&AyazProject::new(page), &words).read();
    // Nobody speaks of most of what the stage declares.
    let all = mistakes.into_iter().filter(|own| !own.message.contains(" is never used."));
    Some(all.map(|own| format!("{}: {}", own.place.line, own.message)).collect())
}

#[test]
fn the_scripts_mean_the_same() {
    let own = format!("{}/../ayaz-parser/tests/scripts.txt", env!("CARGO_MANIFEST_DIR"));
    let path = std::env::var("AYAZ_SCRIPTS").unwrap_or(own);
    let album = std::fs::read_to_string(&path).unwrap_or_default();
    let lines: Vec<_> = album.lines().collect();
    let (mut clean, mut same, mut better, mut wrong) = (0, 0, 0, Vec::new());
    for photo in lines.chunk_by(|_, next| !next.starts_with('=')) {
        let [text, said] = photo else { continue };
        let text = text.strip_prefix('=').unwrap_or(text);
        let Some(ours) = mistakes_of(&text.replace("\\n", "\n")) else { continue };
        let ours = ours.first().map(String::as_str).unwrap_or_default();
        // That nothing is ever handed on, we say at the first line of the `output`, and he above
        // it.
        let is_handed_on = |text: &str| text.contains("Nothing is ever handed on:");
        // The mark may stand at another word of the line; that was looked at in the parser.
        let line = said.strip_prefix("!a/b/A.ayaz, line ").unwrap_or_default();
        let said = line.split("\\n").next().unwrap_or_default();
        if ours == said {
            *(if said.is_empty() { &mut clean } else { &mut same }) += 1;
        } else if says_it_better(said, ours) || is_handed_on(said) && is_handed_on(ours) {
            better += 1;
        } else {
            wrong.push(format!("{text}\n  teacher: {said}\n  ours:    {ours}"));
        }
    }
    println!("{clean} clean, {same} with a mistake, {better} better; {} differ", wrong.len());
    assert!(clean > 100 && same > 20, "There is no album at {path}");
    wrong.truncate(12);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// What is said about scripts that stand on several pages. The last one of them has the stage.
fn told(pages: &[(&str, &str)]) -> Vec<String> {
    let words = AyazVocabulary::standard();
    let pages = pages.iter().map(|(file, text)| {
        let (lines, form) = AyazLexer::new(file, text, &words).read();
        let (page, more) = AyazParser::new(file, &words).read(lines);
        assert!(form.is_empty() && more.is_empty(), "{form:?} {more:?}");
        page.unwrap_or_default()
    });
    let (_, mistakes) = AyazAnalyzer::new(&AyazProject::new(pages), &words).read();
    mistakes.into_iter().map(|own| format!("{}: {}", own.place.line, own.message)).collect()
}

/// A script that starts another one and waits for it.
fn starts(name: &str, other: &str) -> String {
    format!("script {name}\n   work\n      await {other} other\n   end work\nend script\n")
}

#[test]
fn nobody_starts_himself() {
    let circle = [starts("First", "Second"), starts("Second", "Third"), starts("Third", "Second")];
    let page = format!("package @a.@b\n{}", circle.concat());
    // The one outside of the circle is not told of.
    let said = ["14: 'Second' comes back to itself, by way of Second, Third."];
    assert_eq!(told(&[("a/b/A.ayaz", &page)]), said);

    let own = format!("package @a.@b\n{}", starts("First", "First"));
    let said =
        "4: A script does not start itself. What is done again and again stands in a 'repeat'.";
    assert_eq!(told(&[("a/b/A.ayaz", &own)]), [said]);
}

#[test]
fn whoever_wakes_up_by_himself_is_not_started() {
    let page = format!(
        "package @a.@b\n{}script Second\n   trigger\n      First failed\n   end trigger\n\
         \x20  work\n      wait short\n   end work\nend script\nconst Time short 2.second\n",
        starts("First", "Second")
    );
    let said = "4: 'Second' wakes up by itself, because it has a 'trigger'. Take that away to \
                start it here, or wait until it has ended: wait until Second flawless";
    assert_eq!(told(&[("a/b/A.ayaz", &page)]), [said]);
}

#[test]
fn work_goes_only_downwards() {
    let rest = "script Rest\n   work\n      wait short\n   end work\nend script\n\
                const Time short 2.second\n";
    let above = format!("package @a.@b\n{rest}");
    let below = format!("package @a.@b.c\nuse @a.@b.Rest\n{}", starts("Upwards", "Rest"));
    let said = told(&[("a/b/A.ayaz", &above), ("a/b/c/C.ayaz", &below)]);
    assert_eq!(said.len(), 1);
    assert!(said.iter().all(|own| own.starts_with("5: 'Rest' stands in @a.@b, and that does not")));

    let below = format!("package @a.@b.c\n{rest}");
    let above = format!("package @a.@b\nuse @a.@b.c.Rest\n{}", starts("Down", "Rest"));
    assert_eq!(told(&[("a/b/A.ayaz", &above), ("a/b/c/C.ayaz", &below)]), Vec::<String>::new());
}

#[test]
fn whoever_divides_asks_first() {
    let page = |question: &str| {
        let lines = format!(
            "script Share\n   work\n      if {question} then\n         gate.open()\n      end if\n\
             \x20  end work\nend script\nmeasure Number guests from four - two\n\
             measure Number share from four / guests"
        );
        mistakes_of(&lines).unwrap_or_default()
    };
    let said = "4: Here is divided by 'guests', and it can be zero. Ask that first, in this line: \
                guests <> 0 and ...";
    assert_eq!(page("share > two"), [said]);
    assert_eq!(page("share > two and guests <> 0"), [said]);
    assert_eq!(page("guests <> 0 and share > two"), Vec::<String>::new());
    assert_eq!(page("guests = 0 or share > two"), Vec::<String>::new());
    assert_eq!(page("guests > two and share > two"), Vec::<String>::new());
    assert_eq!(page("guests < two and share > two"), [said]);
}
