//! A project with very many pages. Nobody waits long for it.

use ayaz_analyzer::AyazAnalyzer;
use ayaz_lexer::{AyazLexer, AyazVocabulary};
use ayaz_parser::{AyazParser, AyazProject};

/// A word of small letters for each number, because a name has no digits.
fn word(number: usize) -> String {
    number.to_string().bytes().map(|digit| char::from(digit - b'0' + b'a')).collect()
}

#[test]
fn a_big_project_is_read() {
    let words = AyazVocabulary::standard();
    let page = |number: usize| {
        // Each module needs ten of those before it.
        let uses = (number.saturating_sub(10)..number)
            .map(|n| format!("use @big.@m{}.Unit{}\n", word(n), word(n)));
        let text = format!(
            "package @big.@m{own}\n{}type Unit{own}\n   fun Bool is_there()\nend type",
            uses.collect::<String>(),
            own = word(number)
        );
        let file = format!("big/m{}/A.ayaz", word(number));
        let (lines, _) = AyazLexer::new(&file, &text, &words).read();
        let (page, mistakes) = AyazParser::new(&file, &words).read(lines);
        assert_eq!(mistakes, []);
        page.unwrap_or_default()
    };
    let project = AyazProject::new((0..2000).map(page));
    let (model, mut mistakes) = AyazAnalyzer::new(&project, &words).read();
    mistakes.retain(|own| !own.message.ends_with("is not used here."));
    assert_eq!(mistakes, []);
    assert_eq!(model.symbols().count(), 2000);
}
