//! Looks after the numbers of the mistakes: `errors/en.txt` and the engine say the same.

use ayaz_rules::AyazRustFile;
use std::collections::BTreeMap;

/// The sentence behind each number in the engine, and where it stands.
fn said() -> Vec<(u16, String, String)> {
    let mut all = Vec::new();
    for page in AyazRustFile::all("rs").iter().filter(|page| page.is_engine()) {
        let code: String = page.code().map(|(_, line)| format!("{line}\n")).collect();
        for part in code.split("ayaz_message!(").skip(1) {
            let Some((number, rest)) = part.split_once(';') else { continue };
            let Ok(number @ 1..) = number.trim().parse() else { continue };
            all.push((number, text_in(rest), page.name()));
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
fn list() -> BTreeMap<u16, String> {
    let mut all = BTreeMap::new();
    for line in include_str!("../../../errors/en.txt").lines() {
        if line.is_empty() || line.starts_with('#') {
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
    let (list, mut seen) = (list(), BTreeMap::new());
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
