//! Plays every example on every page.

use ayaz_analyzer::AyazReading;
use ayaz_docs::{AyazExample, AyazPiece, AyazRulePage, AyazToldPage};
use ayaz_lexer::AyazVocabulary;
use std::io::Result;
use std::path::PathBuf;

/// A page of the repository.
fn page(name: &str) -> Result<String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::read_to_string(root.join(name)).map(|text| text.replace("\r\n", "\n"))
}

/// Nothing is wrong, and there was enough to look at.
fn check((played, wrong): (usize, Vec<String>), least: usize) {
    assert!(wrong.is_empty(), "{} are wrong:\n\n{}", wrong.len(), wrong.join("\n\n"));
    assert!(played >= least, "only {played} examples");
}

#[test]
fn every_rule_is_as_its_page_says() -> Result<()> {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/rules");
    let words = AyazVocabulary::standard();
    let (mut played, mut wrong) = (0, Vec::new());
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        let word = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        if word == "README" {
            continue;
        }
        if words.keyword_of(&word).is_none() {
            wrong.push(format!("no keyword is called {word}"));
        }
        let (many, more) = AyazRulePage::check(&word, &page(&format!("docs/rules/{word}.md"))?);
        played += many;
        wrong.extend(more);
    }
    wrong.sort();
    check((played, wrong), 295);
    Ok(())
}

#[test]
fn every_keyword_has_a_page() -> Result<()> {
    let index = page("docs/rules/README.md")?;
    let (_, index) = index.split_once("| Keyword | Page |").unwrap_or_default();
    let words = AyazVocabulary::STANDARD.map(|(_, word)| word);
    let missing = words.iter().filter(|word| !index.contains(&format!("`{word}`")));
    assert_eq!(missing.collect::<Vec<_>>(), Vec::<&&str>::new());
    Ok(())
}

#[test]
fn every_law_is_as_it_is_written() -> Result<()> {
    let law = AyazToldPage::new(&page("docs/law.md")?, include_str!("law.ayaz"), "gate.knocked");
    check(law.check(), 37);
    check(AyazToldPage::new(&page("docs/ship.md")?, "", "gate.knocked").check(), 9);
    Ok(())
}

#[test]
fn the_page_of_the_language_is_right() -> Result<()> {
    check(AyazToldPage::with_house(&page("docs/language.md")?, "door.knocked").check(), 25);
    Ok(())
}

/// Whoever begins copies what stands there, so all of it has to run.
#[test]
fn whoever_begins_can_copy_every_page() -> Result<()> {
    let words = AyazVocabulary::standard();
    let mut many = 0;
    for piece in AyazPiece::cut(&page("docs/start.md")?) {
        let AyazPiece::Block { text, .. } = piece else { continue };
        if text.starts_with("package ") {
            let reading = AyazReading::of([("first/home/Home.ayaz", text.as_str())], &words);
            assert!(reading.mistakes.is_empty(), "{:?}", reading.mistakes);
            many += 1;
        }
    }
    assert_eq!(many, 3);
    Ok(())
}

/// The pages that tell of one thing and show a whole script for it.
#[test]
fn whatever_else_is_shown_can_be_read() -> Result<()> {
    for (name, many) in [("notebook", 1), ("why-no-break", 2), ("why-no-run", 1)] {
        let own = page(&format!("docs/{name}.md"))?;
        check(AyazToldPage::new(&own, "", "door.knocked").check(), many);
    }
    Ok(())
}

/// Nobody looks after whoever looks after the pages, so here somebody does.
#[test]
fn a_page_that_is_wrong_is_found() {
    let house =
        "```ayaz\ntype Door\n   event knocked\n   fun open()\nend type\ndef Door door\n```\n";
    let right = "### wait.1\n\n```ayaz\ndoor.open()\n```\n\n```\n0.0  > door.knocked\n\
                 0.0  door.open()\n0.0  [Example flawless]\n```\n";
    let whole = format!("{house}\n{right}");
    assert_eq!(AyazRulePage::check("wait", &whole), (1, Vec::new()));
    let wrong = |from: &str, to: &str| AyazRulePage::check("wait", &whole.replace(from, to)).1;
    let said = |from: &str, to: &str| wrong(from, to).join("\n");
    assert!(
        said("0.0  door.open()", "1.0  door.open()").contains("and it is\n0.0  > door.knocked")
    );
    assert!(said("```ayaz\ndoor.open()", "```ayaz\ndoor.opne()").contains("'Door' has no 'opne'."));
    assert!(said("wait.1", "wait.2").contains("should be wait.1"));
    assert!(said("```ayaz\ndoor.open()\n```", "").contains("but not in which example"));
    assert!(said(right, "").contains("has no rule"));
    assert!(said(right, "### wait.1\n").contains("has no example"));
    let told = "## One\n```ayaz\ntype Door\n   evnt knocked\nend type\n```\n";
    assert_eq!(AyazToldPage::new(told, "", "door.knocked").check().1.len(), 1);
}

/// One can do with a thing that was handed on whatever one can do with the thing itself.
#[test]
fn whoever_is_handed_on_is_somebody() {
    let page = "type Door\n   event knocked\n   event slammed\n   fun Bool is_open()\n   \
                fun Number age()\n   fun open()\nend type\ndef Door door\nconst Number two 2\n\n\
                script Find\n   work\n      door.open()\n   end work\n   output\n      \
                Door found from door\n   end output\nend script\n\n\
                script Example\n   trigger\n      door.knocked\n   end trigger\n   work\n      \
                await Find search\n      \
                wait until search.found.is_open() or search.found.age() > two\n      \
                wait until search.found.slammed\n      await search.found.open()\n   end work\n\
                end script";
    let below = "0.0  not door.is_open()\n0.0  > not door.is_open()\n0.0  > door.age() 1\n\
                 0.0  > door.knocked\n1.0  > door.age() 3\n2.0  > door.slammed";
    let seen = AyazExample::new("", page, "").play(below);
    let end = "2.0  > door.slammed\n2.0  door.open()\n2.0  [Example flawless]";
    assert!(seen.ends_with(end), "{seen}");
}
