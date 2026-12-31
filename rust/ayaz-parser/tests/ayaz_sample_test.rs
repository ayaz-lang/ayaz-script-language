//! Reads the real pages under `samples`. They run with the engine in C#, so there is nothing wrong
//! in them, and nothing of them may get lost.

use ayaz_lexer::{AyazLexer, AyazVocabulary};
use ayaz_parser::AyazParser;

#[test]
fn the_samples_are_read() {
    let pages = [
        ("evening/src", "evening/home/Evening.ayaz"),
        ("evening/src", "evening/world/World.ayaz"),
        ("blind/src", "blind/body/Body.ayaz"),
        ("blind/src", "blind/player/Player.ayaz"),
    ];
    let vocabulary = AyazVocabulary::standard();
    for (sample, file) in pages {
        let path = format!("{}/../../samples/{sample}/{file}", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        let (lines, wrong) = AyazLexer::new(file, &text, &vocabulary).read();
        let (page, mistakes) = AyazParser::new(file, &vocabulary).read(lines);
        let mistakes: Vec<_> = wrong.iter().chain(&mistakes).map(ToString::to_string).collect();
        assert!(mistakes.is_empty(), "{}", mistakes.join("\n"));

        let begins = |word: &str| {
            let is_one = |line: &&str| {
                line.strip_prefix("secret ").unwrap_or(line).starts_with(&format!("{word} "))
            };
            text.lines().filter(is_one).count()
        };
        let page = page.unwrap_or_default();
        assert_eq!(page.scripts.len(), begins("script"), "{file}");
        assert_eq!(page.measures.len() + page.choices.len(), begins("measure"), "{file}");
        assert_eq!(page.types.len(), begins("type") + begins("trait"), "{file}");
        assert!(page.scripts.len() + page.types.len() > 0, "There is no page at {path}");
    }
}
