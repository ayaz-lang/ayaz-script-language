//! Looks after the numbers of the mistakes: `errors/en.txt` and the engine say the same.

use ayaz_lexer::{AyazKeyword, AyazMessage, AyazTongue, AyazVocabulary, ayaz_message};
use ayaz_rules::AyazRustFile;
use std::collections::{BTreeMap, BTreeSet};

const ENGLISH: &str = include_str!("../../../errors/en.txt");
const TURKISH: &str = include_str!("../../../errors/tr.txt");

/// The sentence behind each number in the engine, and where it stands.
fn said() -> Vec<(u16, String, String)> {
    told("ayaz_message!(", |part| {
        let (number, rest) = part.split_once(';')?;
        number.trim().parse().ok().filter(|own| *own > 0).map(|own| (own, text_in(rest)))
    })
}

/// What stands behind this word in the engine, and in which file.
fn told(word: &str, read: fn(&str) -> Option<(u16, String)>) -> Vec<(u16, String, String)> {
    let mut all = Vec::new();
    for page in AyazRustFile::all("rs").iter().filter(|page| page.is_engine()) {
        let code: String = page.code().map(|(_, line)| format!("{line}\n")).collect();
        for part in code.split(word).skip(1) {
            all.extend(read(part).map(|(number, text)| (number, text, page.name())));
        }
    }
    all
}

/// The first text in quotes. Where it goes on in the next line, that is one text.
fn text_in(code: &str) -> String {
    let (mut text, mut signs) = (String::new(), code.chars().skip_while(|sign| *sign != '"'));
    signs.next();
    while let Some(sign) = signs.next().filter(|sign| *sign != '"') {
        match (sign, if sign == '\\' { signs.next() } else { None }) {
            (_, Some('\n')) => {
                let rest = signs.clone().take_while(|sign| *sign == ' ').count();
                signs.by_ref().take(rest).for_each(drop);
            }
            (_, Some(other)) => text.push(other),
            (sign, None) => text.push(sign),
        }
    }
    text
}

/// What stands in the list. A number that stands there twice is told of.
fn list(all_lines: &str) -> BTreeMap<u16, String> {
    let mut all = BTreeMap::new();
    for line in all_lines.lines() {
        if line.is_empty() || line.starts_with(['#', '"']) {
            continue;
        }
        let (name, text) = line.split_once(' ').unwrap_or_default();
        let number = name.strip_prefix("AYAZ").filter(|own| own.len() == 4);
        let number = number.and_then(|own| own.parse().ok());
        assert!(number.is_some(), "no number with four digits: {line}");
        let before = all.insert(number.unwrap_or_default(), text.to_string());
        assert_eq!(before, None, "{name} stands there twice");
    }
    all
}

#[test]
fn each_number_says_one_thing_and_stands_in_the_list() {
    let (list, mut seen) = (list(ENGLISH), BTreeMap::new());
    for (number, text, file) in said() {
        assert_eq!(list.get(&number), Some(&text), "AYAZ{number:04} in {file}");
        seen.insert(number, text);
    }
    assert!(seen.len() > 300);
    for (number, text) in &list {
        assert!(seen.contains_key(number), "nobody says AYAZ{number:04}: {text}");
        let other = list.iter().find(|(own, same)| *own != number && *same == text);
        assert_eq!(other, None, "AYAZ{number:04} has the same sentence");
    }
}

/// The names of what comes into a sentence.
fn names(text: &str) -> BTreeSet<&str> {
    text.split('{').skip(1).filter_map(|own| own.split_once('}')).map(|(name, _)| name).collect()
}

#[test]
fn turkish_says_all_that_english_says() {
    let (english, turkish) = (list(ENGLISH), list(TURKISH));
    let numbers = |own: &BTreeMap<u16, String>| own.keys().copied().collect::<Vec<_>>();
    assert_eq!(numbers(&english), numbers(&turkish));
    for (number, text) in &english {
        let other = turkish.get(number).map(String::as_str).unwrap_or_default();
        // `is` and `are` are the only ones that Turkish does not need.
        let mut wanted = names(text);
        wanted.remove("is");
        assert_eq!(wanted, names(other), "AYAZ{number:04}");
    }
}

#[test]
fn turkish_knows_every_piece_of_a_sentence() {
    for (_, piece, file) in told("ayaz_phrase!(", |part| Some((0, text_in(part)))) {
        // One that is only a part, such as ` {why}`, says nothing by itself.
        let says = piece.split(['{', '}']).step_by(2).any(|own| own.trim().len() > 1);
        let is_there = TURKISH.contains(&format!("\"{piece}\" = \""));
        assert!(is_there || !says || file == "ayaz_message.rs", "{piece} in {file}");
    }
}

#[test]
fn a_word_of_the_language_is_one_of_the_standard() {
    let words = AyazVocabulary::standard();
    let all = ENGLISH.lines().chain(TURKISH.lines()).enumerate();
    for (at, line) in all.filter(|(_, line)| !line.starts_with('#')) {
        for part in line.split('[').skip(1) {
            let word = part.split_once(':').map(|own| own.0).unwrap_or_default();
            assert!(words.keyword_of(word).is_some(), "line {}: [{part}", at + 1);
            assert!(part.contains(']'), "line {}: [{part}", at + 1);
        }
    }
    // Somebody who writes the words in another way reads them so, too.
    let own = AyazTongue::turkish(&words.with(AyazKeyword::Type, "tip"));
    let message = ayaz_message!(2038; "Say who.");
    assert_eq!(own.say(&message), "Kim olduğunu yaz.");
    assert_eq!(own.say(&AyazMessage::from("a type")), "bir tip (tip)");
}
