//! Holds the parser against the reader in C#: both have to say the same, letter for letter.
//!
//! The album is written by the teacher:
//! `dotnet run --project csharp/Ayaz.Language.Tests -- photograph tops <album> 1500`, and
//! `photograph blocks <album> samples 1500`. With `AYAZ_TOPS` and `AYAZ_BLOCKS` other ones are
//! taken, such as bigger ones.

use ayaz_lexer::{AyazError, AyazLexer, AyazLine, AyazVocabulary};
use ayaz_parser::{AyazBlock, AyazPage, AyazParser, AyazUse};

#[test]
fn the_top_of_a_page_is_the_same() {
    compare("tops.txt", "AYAZ_TOPS", |photo| {
        let (file, page) = photo.split_once("\n|")?;
        Some(say(&round(file), &round(page)))
    });
}

#[test]
fn the_blocks_are_the_same() {
    compare("blocks.txt", "AYAZ_BLOCKS", |photo| Some(say_tree(&round(photo))));
}

/// Behind `=` and `|` stands what is asked, and below it what the teacher said.
fn compare(album: &str, other: &str, ours: impl Fn(&str) -> Option<String>) {
    let own = format!("{}/tests/{album}", env!("CARGO_MANIFEST_DIR"));
    let path = std::env::var(other).unwrap_or(own);
    let album = std::fs::read_to_string(&path).unwrap_or_default();
    let lines: Vec<_> = album.split_inclusive('\n').collect();
    let (mut count, mut wrong) = (0, Vec::new());
    for photo in lines.chunk_by(|_, next| !next.starts_with('=')) {
        let is_asked = |line: &&&str| line.starts_with(['=', '|']);
        let asked: String = photo.iter().take_while(is_asked).copied().collect();
        let said: String = photo.iter().skip_while(is_asked).copied().collect();
        let Some(ours) = ours(asked.trim_start_matches('=').trim_end_matches('\n')) else {
            continue;
        };
        count += 1;
        if ours != said {
            wrong.push(format!("{asked}  teacher:\n{said}  ours:\n{ours}"));
        }
    }
    println!("{count} pages, {} differ", wrong.len());
    assert!(count > 500, "There is no album at {path}");
    wrong.truncate(8);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

fn say_tree(source: &str) -> String {
    let vocabulary = AyazVocabulary::standard();
    let (lines, _) = AyazLexer::new("a.ayaz", source, &vocabulary).read();
    match AyazBlock::read(lines, &vocabulary) {
        (_, Some(mistake)) => say_mistake(&mistake),
        (blocks, None) => blocks.iter().map(|block| say_block(block, 0)).collect(),
    }
}

fn say_block(block: &AyazBlock, level: usize) -> String {
    let first = block.line.first();
    let until = |end: &&AyazLine| end.tokens.len() > 2;
    let asks = block.end.as_ref().filter(until).map(|end| end.first().place.line);
    let asks = asks.map(|line| format!(" asks in {line}")).unwrap_or_default();
    let line = format!(".{level} {} {}{asks}\n", first.place.line, flat(&first.text));
    let inside = block.inside.iter().map(|inner| say_block(inner, level + 1));
    line + &inside.collect::<String>()
}

fn say(file: &str, source: &str) -> String {
    let vocabulary = AyazVocabulary::standard();
    let (lines, _) = AyazLexer::new(file, source, &vocabulary).read();
    let (page, mistakes) = AyazParser::new(file, &vocabulary).read(lines);
    let page = page.as_ref().map(say_page).unwrap_or_default();
    // What stands inside of a type or a script is another album.
    let is_top = |mistake: &&AyazError| {
        let message = &mistake.message;
        !message.starts_with("Under a type stands") && !message.contains("the name of the script")
    };
    page + &mistakes.iter().filter(is_top).map(say_mistake).collect::<String>()
}

fn say_page(page: &AyazPage) -> String {
    let address = page.address.as_ref().map(ToString::to_string).unwrap_or_default();
    format!(".{address}\n{}", page.uses.iter().map(say_use).collect::<String>())
}

fn say_use(wish: &AyazUse) -> String {
    format!(".{}:{} {} {}\n", wish.place.line, wish.place.column, wish.address, wish.name)
}

fn say_mistake(mistake: &AyazError) -> String {
    format!("!{}\n", flat(&mistake.to_string()))
}

/// Everything on one line, as the teacher writes it.
fn flat(text: &str) -> String {
    text.replace('\\', "\\\\").replace('\n', "\\n")
}

/// The way back.
fn round(text: &str) -> String {
    let parts = text.split("\\\\").map(|part| part.replace("\\n", "\n").replace("\\r", "\r"));
    parts.collect::<Vec<_>>().join("\\")
}
