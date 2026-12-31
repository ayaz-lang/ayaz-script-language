//! One test for each rule of the README that a machine can look after.

use ayaz_lexer::AyazVocabulary;
use ayaz_rules::AyazRustFile;

fn check(wrong: Vec<String>) {
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn rule_1_what_is_ours_begins_with_ayaz() {
    let mut wrong = Vec::new();
    for page in AyazRustFile::all("rs") {
        let file = page.name();
        if !file.starts_with("ayaz_") {
            wrong.push(format!("the file {file}"));
        }
        for name in page.declared(&["struct", "enum", "trait", "union", "type"]) {
            // A trait of Rust can ask for a type by its own name. That one is not ours.
            if !name.starts_with("Ayaz") && !["Item", "Output", "Err"].contains(&name.as_str()) {
                wrong.push(format!("{name} in {file}"));
            }
        }
    }
    let packages = AyazRustFile::all("toml").into_iter().filter(|page| page.name() == "Cargo.toml");
    for line in packages.flat_map(|p| p.text.lines().map(str::to_string).collect::<Vec<_>>()) {
        if line.starts_with("name = ") && !line.starts_with("name = \"ayaz") {
            wrong.push(format!("the package {line}"));
        }
    }
    check(wrong);
}

#[test]
fn rule_2_nothing_is_too_long() {
    let mut wrong = Vec::new();
    for page in AyazRustFile::all("rs") {
        let (file, count) = (page.name(), page.text.lines().count());
        if count > 300 {
            wrong.push(format!("{file} has {count} lines"));
        }
        for (at, line) in page.text.lines().enumerate().filter(|(_, l)| l.chars().count() > 100) {
            wrong.push(format!("{file}, line {}: {} letters", at + 1, line.chars().count()));
        }
        for (at, count) in page.functions().into_iter().filter(|&(_, count)| count > 40) {
            wrong.push(format!("{file}, line {at}: a function with {count} lines"));
        }
    }
    check(wrong);
}

#[test]
fn rule_3_the_words_stand_in_one_file() {
    let mut wrong = Vec::new();
    for page in AyazRustFile::all("rs").iter().filter(|page| page.is_engine()) {
        if page.name() == "ayaz_vocabulary.rs" {
            continue;
        }
        for (at, line) in page.code() {
            for word in words() {
                if line.contains(&format!("\"{word}\"")) || line.contains(&format!("'{word}'")) {
                    wrong.push(format!("{}, line {at}: '{word}' is written by hand", page.name()));
                }
            }
        }
    }
    check(wrong);
}

/// Every word that the engine knows.
fn words() -> impl Iterator<Item = &'static str> {
    let keywords = AyazVocabulary::STANDARD.iter().map(|&(_, word)| word);
    let basics = AyazVocabulary::STANDARD_BASICS.iter().map(|&(_, word)| word);
    let units = AyazVocabulary::STANDARD_UNITS.iter().map(|&(_, word)| word);
    let maths = AyazVocabulary::STANDARD_MATHS.iter().map(|&(_, word)| word);
    keywords.chain(basics).chain(units).chain(maths)
}

#[test]
fn rule_3_the_words_are_those_of_the_standard() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../keywords/standard.json");
    let standard = std::fs::read_to_string(path).unwrap_or_default();
    let is_known = |line: &&str| {
        ["\"keyword\"", "\"type\",", "\"unit\"", "\"calculation\""]
            .iter()
            .any(|kind| line.contains(kind))
    };
    let mut theirs: Vec<_> =
        standard.lines().filter(is_known).filter_map(|l| l.split('"').nth(1)).collect();
    let mut ours: Vec<_> = words().collect();
    theirs.sort_unstable();
    ours.sort_unstable();
    assert_eq!(ours, theirs);
}

#[test]
fn rule_6_the_engine_does_not_look_outside() {
    let outside = ["std::fs", "std::net", "std::env", "std::process", "std::time::Instant"];
    let outside = outside.into_iter().chain(["SystemTime", "Instant::now", "println!", "print!"]);
    let outside: Vec<_> = outside.collect();
    let mut wrong = Vec::new();
    for page in AyazRustFile::all("rs").iter().filter(|page| page.is_engine()) {
        for (at, line) in page.code() {
            for door in outside.iter().filter(|&&door| line.contains(door)) {
                wrong.push(format!("{}, line {at}: {door}", page.name()));
            }
        }
    }
    check(wrong);
}

#[test]
fn rule_7_no_package_of_somebody_else() {
    let mut wrong = Vec::new();
    for page in AyazRustFile::all("toml") {
        let mut is_inside = false;
        for line in page.text.lines().filter(|line| !line.is_empty()) {
            if line.starts_with('[') {
                is_inside = line.contains("dependencies");
            } else if is_inside && !line.starts_with("ayaz-") {
                wrong.push(format!("{}: {line}", page.path.display()));
            }
        }
    }
    check(wrong);
}

/// Without this one, an engine that has no files would keep every rule.
#[test]
fn the_rules_have_something_to_look_at() {
    let engine = AyazRustFile::all("rs").iter().filter(|page| page.is_engine()).count();
    assert!(engine >= 10, "only {engine} files were found");
}
