//! Compares what may be written at a place, and why something cannot have another name, with what
//! the teacher in C# says. The album `proposals.txt` was written by `photograph proposals`; a
//! bigger one stands in `AYAZ_PROPOSALS`.
//!
//! Behind `=` stands a file and its text, and a file that is not there once more is the same as
//! before. Behind `>` stands a place and where the word begins, and below it every proposal.
//! Behind `~` stand a place and a new name, and why it cannot be.

use ayaz_language_service::{AyazLanguageService, AyazMeaningKind, AyazProposal};
use ayaz_lexer::AyazVocabulary;
use std::collections::BTreeMap;

/// The other way round of how the album keeps many lines in one.
fn unflat(text: &str) -> String {
    text.replace("\\\\", "\u{1}").replace("\\n", "\n").replace('\u{1}', "\\")
}

/// A proposal as it stands in the album.
fn proposal(own: &AyazProposal) -> String {
    let kind = match own.kind {
        AyazMeaningKind::Constant => "Const".to_string(),
        AyazMeaningKind::Start => "Inject".to_string(),
        AyazMeaningKind::Math => "BuiltIn".to_string(),
        own => format!("{own:?}"),
    };
    let text = own.text.replace('\\', "\\\\").replace('\n', "\\n");
    let needs = own.needs.as_deref().unwrap_or_default();
    format!(" {}|{text}|{kind}|{}|{needs}", own.label, own.detail)
}

/// Some numbers in one line.
fn numbers(text: &str) -> Vec<usize> {
    text.split(' ').filter_map(|own| own.parse().ok()).collect()
}

/// What the teacher proposes and should not. A script that wakes up by itself is started by nobody;
/// he forgets it when its `trigger` is only half written. And he counts the words of a line, so he
/// takes `gate.is_open() and` for a field with its type.
fn is_too_much(own: &str, page: &str) -> bool {
    let name = own.trim_start().split('|').next().unwrap_or_default();
    let head = format!("script {name}\n");
    let below = page.split_once(&head).map(|(_, below)| below).unwrap_or_default();
    let own_part = below.split("\nscript ").next().unwrap_or_default();
    let wakes = own.contains("|Script|") && own_part.contains("   trigger\n");
    wakes || own.contains("|what it is when nothing") || own.contains("|where its value comes")
}

/// What stands behind `>`: the same begins, and the same proposals in the same order.
fn ask(service: &AyazLanguageService, line: &str, below: &[&str], page: &str) -> Option<String> {
    let [at, column, from] = numbers(line)[..] else { return Some(line.to_string()) };
    let (start, proposals) = service.propose("a/b/A.ayaz", at, column);
    let ours: Vec<_> = proposals.iter().map(proposal).collect();
    if start == from && ours == below {
        return None;
    }
    let more: Vec<_> = ours.iter().filter(|own| !below.contains(&own.as_str())).collect();
    let less: Vec<_> = below.iter().filter(|own| !ours.iter().any(|our| our == *own)).collect();
    if start == from && more.is_empty() && less.iter().all(|own| is_too_much(own, page)) {
        return None;
    }
    Some(format!("{line}, ours begins at {start}\n  more: {more:#?}\n  less: {less:#?}"))
}

/// What stands behind `~`.
fn rename(service: &AyazLanguageService, line: &str) -> Option<String> {
    let (front, why) = line.split_once('|')?;
    let mut parts = front.splitn(3, ' ');
    let place: Vec<_> = parts.by_ref().take(2).filter_map(|own| own.parse().ok()).collect();
    let [at, column] = place[..] else { return Some(line.to_string()) };
    let word = service
        .words("a/b/A.ayaz")
        .iter()
        .find(|own| own.place.line == at && own.place.column == column);
    let ours = service.why_not(word?.meaning?, parts.next().unwrap_or_default());
    let ours = ours.unwrap_or_default();
    (ours != why).then(|| format!("{line}\n  ours: {ours}"))
}

/// At every place the same is proposed.
#[test]
fn at_every_place_the_same_is_proposed() {
    let own = format!("{}/tests/proposals.txt", env!("CARGO_MANIFEST_DIR"));
    let path = std::env::var("AYAZ_PROPOSALS").unwrap_or(own);
    let album = std::fs::read_to_string(&path).unwrap_or_default();
    let words = AyazVocabulary::standard();
    let mut files: BTreeMap<String, String> = BTreeMap::new();
    let mut service = None;
    let (mut all, mut wrong) = (0, Vec::new());
    let lines: Vec<_> = album.lines().collect();
    for part in lines.chunk_by(|_, next| next.starts_with(' ')) {
        let Some((first, below)) = part.split_first() else { continue };
        if let Some((file, text)) = first.strip_prefix('=').and_then(|own| own.split_once(' ')) {
            files.insert(file.to_string(), unflat(text));
            service = None;
            continue;
        }
        let pages = || files.iter().map(|(file, text)| (file.as_str(), text.as_str()));
        let service = service.get_or_insert_with(|| AyazLanguageService::new(pages(), &words));
        all += 1;
        let page = files.get("a/b/A.ayaz").map(String::as_str).unwrap_or_default();
        let differs = match first.split_at_checked(1) {
            Some((">", line)) => ask(service, line, below, page),
            Some((_, line)) => rename(service, line),
            None => None,
        };
        if let Some(differs) = differs {
            let at = differs.split(' ').next().and_then(|own| own.parse::<usize>().ok());
            let text = files.get("a/b/A.ayaz").map(String::as_str).unwrap_or_default();
            let line = at.and_then(|at| text.split('\n').nth(at - 1)).unwrap_or_default();
            wrong.push(format!("[{line}]\n{differs}"));
        }
    }
    println!("{all} questions, {} answered another way", wrong.len());
    assert!(all > 200, "There is no album at {path}");
    let count = wrong.len();
    wrong.truncate(12);
    assert!(wrong.is_empty(), "{count} of {all}\n{}", wrong.join("\n"));
}
