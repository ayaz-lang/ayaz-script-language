//! The words of the language stand in `keywords/standard.json`, on the page with all words, and in
//! the engine. All three say the same.

use ayaz_host::{AyazJson, AyazJsonReader};
use ayaz_lexer::{AyazAlphabet, AyazVocabulary};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Result;
use std::path::PathBuf;

/// The folder with everything.
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The words of a list: the word of the standard, and what stands behind it.
fn words(text: &str) -> Vec<(String, AyazJson)> {
    match AyazJsonReader::read(text).unwrap_or_default().get("words") {
        AyazJson::Object(words) => words.clone(),
        _ => Vec::new(),
    }
}

#[test]
fn the_standard_and_the_engine_have_the_same_words() -> Result<()> {
    let standard = words(&std::fs::read_to_string(root().join("keywords/standard.json"))?);
    let page = std::fs::read_to_string(root().join("docs/words.md"))?;
    let engine = AyazVocabulary::standard();
    let mut keywords = BTreeSet::new();
    for (word, own) in &standard {
        let is_known = match own.get("kind").text() {
            "keyword" => {
                keywords.insert(word.as_str());
                engine.keyword_of(word).is_some()
            }
            "type" => engine.basic_of(word).is_some(),
            "unit" => engine.unit_of(word).is_some(),
            "calculation" => engine.math_of(word).is_some(),
            _ => false,
        };
        assert!(is_known, "the engine does not know '{word}'");
        let row = format!("| `{word}` | {} |", own.get("job").text());
        assert!(page.contains(&row), "docs/words.md says something else about '{word}'");
    }
    let wanted: BTreeSet<_> = AyazVocabulary::STANDARD.iter().map(|(_, word)| *word).collect();
    assert_eq!(keywords, wanted);
    assert_eq!(standard.len(), 70);
    Ok(())
}

/// What is wrong with a list of another community. Nothing comes back when it is good.
fn look(list: &str, standard: &[(String, AyazJson)]) -> Option<String> {
    let known: BTreeSet<_> = standard.iter().map(|(word, _)| word.as_str()).collect();
    let json = AyazJsonReader::read(list)?;
    if json.get("language").text().trim().is_empty() {
        return Some("it does not say its language".to_string());
    }
    let own = words(list);
    let own: BTreeMap<_, _> = own.iter().map(|(word, own)| (word.as_str(), own.text())).collect();
    if let Some(word) = own.keys().find(|word| !known.contains(*word)) {
        return Some(format!("'{word}' is not in the standard"));
    }
    if let Some(word) = known.iter().find(|word| !own.contains_key(*word)) {
        return Some(format!("'{word}' is missing"));
    }
    let mut seen = BTreeSet::new();
    if let Some(twice) = own.values().find(|own| !seen.insert(**own)) {
        return Some(format!("'{twice}' stands there twice"));
    }
    let is_letter = |own: char| own.is_alphabetic() || AyazAlphabet::is_inside_small(own);
    let is_word = |own: &str| {
        let parts = own.split('_');
        own.split('_').all(|part| !part.is_empty())
            && parts.flat_map(str::chars).all(|own| is_letter(own) && !own.is_numeric())
    };
    if let Some((word, _)) = own.iter().find(|(_, own)| !is_word(own)) {
        return Some(format!("the word for '{word}' is not written in one piece"));
    }
    let taken = own.iter().find(|(word, own)| *word != *own && known.contains(**own));
    taken.map(|(_, own)| format!("'{own}' has another job in the standard"))
}

#[test]
fn a_list_of_another_community_has_a_word_for_each() -> Result<()> {
    let standard = words(&std::fs::read_to_string(root().join("keywords/standard.json"))?);
    for entry in std::fs::read_dir(root().join("keywords"))? {
        let path = entry?.path();
        let is_list = path.extension().is_some_and(|own| own == "json");
        if is_list && !path.ends_with("standard.json") {
            let wrong = look(&std::fs::read_to_string(&path)?, &standard);
            assert_eq!(wrong, None, "{}", path.display());
        }
    }
    let list = |changes: &[(&str, &str)]| {
        let mut all: BTreeMap<_, _> = standard.iter().map(|(own, _)| (&**own, &**own)).collect();
        all.extend(changes.iter().copied());
        all.retain(|_, own| *own != "-");
        let all = all.into_iter().map(|(word, own)| (word.to_string(), own.into())).collect();
        let words = AyazJson::Object(all);
        look(&AyazJson::object([("language", "x".into()), ("words", words)]).to_string(), &standard)
    };
    assert_eq!(list(&[]), None);
    assert_eq!(list(&[("work", "iş"), ("script", "スクリプト"), ("until", "olana_kadar")]), None);
    for (changes, wanted) in [
        ([("work", "-"), ("job", "-")], "'work' is missing"),
        ([("job", "x"), ("do", "do")], "'job' is not in the standard"),
        ([("work", "x"), ("script", "x")], "'x' stands there twice"),
        ([("work", ""), ("do", "do")], "the word for 'work' is not written in one piece"),
        ([("work", "two words"), ("do", "do")], "the word for 'work' is not written in one piece"),
        ([("work", "script"), ("script", "x")], "'script' has another job in the standard"),
    ] {
        assert_eq!(list(&changes).as_deref(), Some(wanted));
    }
    Ok(())
}

/// The evening shows everything that the language can do.
#[test]
fn the_evening_uses_every_keyword() -> Result<()> {
    let folder = root().join("samples/evening/src/evening");
    let mut text = std::fs::read_to_string(folder.join("home/Evening.ayaz"))?;
    text += &std::fs::read_to_string(folder.join("world/World.ayaz"))?;
    let lines = text.lines().map(|line| line.split('#').next().unwrap_or_default());
    let is_end = |own: char| !own.is_alphanumeric() && own != '_';
    let used: BTreeSet<_> = lines.flat_map(|line| line.split(is_end)).collect();
    // `inject` is kept for later and means nothing yet.
    let wanted = AyazVocabulary::STANDARD.iter().map(|(_, word)| *word);
    let missing: Vec<_> = wanted.filter(|own| *own != "inject" && !used.contains(own)).collect();
    assert_eq!(missing, Vec::<&str>::new());
    Ok(())
}
