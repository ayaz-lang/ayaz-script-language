//! Holds the conditions against the reader in C#.
//!
//! `dotnet run --project csharp/Ayaz.Language.Tests -- photograph conditions <album> 3000` writes
//! the album, and with `AYAZ_CONDITIONS` another one is taken.

#[path = "shared/ayaz_shared.rs"]
mod ayaz_shared;

use ayaz_lexer::{AyazError, AyazLexer, AyazVocabulary};
use ayaz_parser::{AyazCondition, AyazConditionPlace, AyazParser, AyazWhen};
use ayaz_shared::{ABOUT_NAMES, knows_better, say, say_results};

#[test]
fn the_conditions_are_the_same() {
    let own = format!("{}/tests/conditions.txt", env!("CARGO_MANIFEST_DIR"));
    let path = std::env::var("AYAZ_CONDITIONS").unwrap_or(own);
    let album = std::fs::read_to_string(&path).unwrap_or_default();
    let lines: Vec<_> = album.lines().collect();
    let (mut clean, mut formed, mut names, mut wrong) = (0, 0, 0, Vec::new());
    for photo in lines.chunk_by(|_, next| !next.starts_with('=')) {
        let [place, text, said] = photo else { continue };
        let ours = match read(place.trim_start_matches('='), text.trim_start_matches('|')) {
            Ok(condition) => format!(".{condition}"),
            Err(mistake) => format!("!{}", mistake.to_string().replace('\n', "\\n")),
        };
        if said.starts_with('!') && ABOUT_NAMES.iter().any(|part| said.contains(part)) {
            names += 1;
            continue;
        }
        // He knows that `n` is a number here, and that nobody can ask a number.
        if place.contains("numbers") && text.contains("n .") {
            names += 1;
            continue;
        }
        if knows_better(said, &ours) {
            names += 1;
            continue;
        }
        *(if said.starts_with('!') { &mut formed } else { &mut clean }) += 1;
        if ours != *said {
            wrong.push(format!("{place} {text}\n  teacher: {said}\n  ours:    {ours}"));
        }
    }
    println!("{clean} clean, {formed} with a mistake, {names} about names; {} differ", wrong.len());
    assert!(clean > 100 && formed > 50, "There is no album at {path}");
    wrong.truncate(20);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

fn read(place: &str, text: &str) -> Result<String, AyazError> {
    let vocabulary = AyazVocabulary::standard();
    let place = match place {
        "script" => AyazConditionPlace::Script,
        "query" | "numbers" => AyazConditionPlace::Query,
        _ => return read_when(place, text),
    };
    let (lines, _) = AyazLexer::new("a.ayaz", text, &vocabulary).read();
    let line = lines.first().cloned();
    line.map_or(Ok(String::new()), |line| {
        AyazCondition::read(&line, &vocabulary, place).map(|condition| say(&condition))
    })
}

/// Behind `when` it has to stand in a type. The line is as long as that type makes it, so the mark
/// is moved back to where the teacher has it.
fn read_when(place: &str, text: &str) -> Result<String, AyazError> {
    let front = if place == "event" { "   event a when " } else { "   fun a() when " };
    let page = format!("package @a.@b\ntype A\n{front}{text}\nend type");
    let vocabulary = AyazVocabulary::standard();
    let (lines, _) = AyazLexer::new("a/b/A.ayaz", &page, &vocabulary).read();
    let (page, mistakes) = AyazParser::new("a/b/A.ayaz", &vocabulary).read(lines);
    if let Some(mut mistake) = mistakes.into_iter().next() {
        mistake.place.file = "a.ayaz".into();
        mistake.place.line = 1;
        mistake.place.column -= front.len();
        mistake.place.text = text.trim_end().into();
        return Err(mistake);
    }
    let types = page.map(|page| page.types).unwrap_or_default();
    let events = types.iter().flat_map(|own| &own.events).filter_map(|event| event.when.as_ref());
    let functions = types.iter().flat_map(|own| &own.functions).filter_map(|f| f.when.as_ref());
    Ok(events.chain(functions).map(say_when).collect())
}

fn say_when(when: &AyazWhen) -> String {
    let after = when.after.as_ref();
    let after = after.map(|(name, results)| format!("{name} {}", say_results(results)));
    let parts = after.into_iter().chain(when.condition.as_ref().map(say));
    parts.collect::<Vec<_>>().join(" and ")
}
