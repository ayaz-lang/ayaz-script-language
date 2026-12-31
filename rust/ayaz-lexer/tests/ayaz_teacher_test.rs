//! Holds the lexer against the one in C#: both have to say the same, letter for letter.
//!
//! The album is written by the teacher:
//! `dotnet run --project csharp/Ayaz.Language.Tests -- photograph <album> samples 600`
//! With `AYAZ_ALBUM` another one is taken, such as a bigger one.

use ayaz_lexer::{AyazError, AyazLexer, AyazLine, AyazToken, AyazTokenKind, AyazVocabulary};

#[test]
fn says_the_same_as_the_teacher() {
    let own = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/teacher.txt").to_string();
    let path = std::env::var("AYAZ_ALBUM").unwrap_or(own);
    let album = std::fs::read_to_string(&path).unwrap_or_default();
    let (mut count, mut wrong) = (0, Vec::new());
    for photo in
        album.split_inclusive('\n').collect::<Vec<_>>().chunk_by(|_, b| !b.starts_with('='))
    {
        let photo = photo.concat();
        let Some((page, said)) = photo.strip_prefix('=').and_then(|p| p.split_once('\n')) else {
            continue;
        };
        count += 1;
        let ours = say(&round(page));
        if ours != said {
            wrong.push(format!("{page}\n  teacher: {said}  ours:    {ours}"));
        }
    }
    println!("{count} pages, {} differ", wrong.len());
    assert!(count > 500, "There is no album at {path}");
    wrong.truncate(12);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

fn say(page: &str) -> String {
    let (lines, mistakes) = AyazLexer::new("a.ayaz", page, &AyazVocabulary::standard()).read();
    let lines = lines.iter().map(say_line);
    lines.chain(mistakes.iter().map(say_mistake)).collect()
}

fn say_line(line: &AyazLine) -> String {
    let secret = line.secret.as_ref().map(|s| format!(" secret {}", say_place(s)));
    let tokens: String = line.tokens.iter().chain([&line.end]).map(say_token).collect();
    format!(".{}{}{tokens}\n", line.depth, secret.unwrap_or_default())
}

fn say_mistake(mistake: &AyazError) -> String {
    format!("!{}\n", flat(&mistake.to_string()))
}

fn say_place(token: &AyazToken) -> String {
    format!("{}:{}", token.place.line, token.place.column)
}

fn say_token(token: &AyazToken) -> String {
    let (kind, number) = match token.kind {
        AyazTokenKind::Keyword(_) => ("Keyword", String::new()),
        AyazTokenKind::Name => ("Name", String::new()),
        AyazTokenKind::Number(number) => ("Number", format!(" {number}")),
        AyazTokenKind::Text => ("Text", String::new()),
        AyazTokenKind::Sign => ("Sign", String::new()),
        AyazTokenKind::End => ("End", String::new()),
    };
    format!(" | {kind} {} {}{number}", say_place(token), flat(&token.text))
}

/// Everything on one line, as the teacher writes it.
fn flat(text: &str) -> String {
    let sign = |sign: char| match sign {
        '\\' => "\\\\".to_string(),
        '\n' => "\\n".to_string(),
        '\r' => "\\r".to_string(),
        '\0'..' ' | '\u{85}' | '\u{2028}' | '\u{2029}' | '\u{FEFF}' => {
            format!("\\u{{{:x}}}", u32::from(sign))
        }
        _ => sign.to_string(),
    };
    text.chars().map(sign).collect()
}

/// The way back.
fn round(text: &str) -> String {
    let (mut signs, mut page) = (text.chars(), String::new());
    while let Some(sign) = signs.next() {
        match (sign, if sign == '\\' { signs.next() } else { None }) {
            (_, Some('n')) => page.push('\n'),
            (_, Some('r')) => page.push('\r'),
            (_, Some('u')) => {
                let code: String = signs.by_ref().skip(1).take_while(|&c| c != '}').collect();
                page.extend(u32::from_str_radix(&code, 16).ok().and_then(char::from_u32));
            }
            (_, Some(other)) => page.push(other),
            (sign, None) => page.push(sign),
        }
    }
    page
}
