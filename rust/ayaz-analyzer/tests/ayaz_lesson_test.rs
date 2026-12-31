//! The last lesson of the teacher in C#: every project that his own checks have read, and what he
//! said about it. They were written by hand, one for each thing that can go wrong.
//!
//! In `lessons.txt` stands a file and its text behind each `=`, and behind `?` the first mistake,
//! or `ok`. Where we say something else than he did, because the form comes before the sense,
//! stands what we say; each of these was looked at.

use ayaz_analyzer::AyazReading;
use ayaz_lexer::AyazVocabulary;

/// The other way round of how the album keeps many lines in one.
fn unflat(text: &str) -> String {
    text.replace("\\\\", "\u{1}").replace("\\n", "\n").replace('\u{1}', "\\")
}

/// All that we say about some files.
fn mistakes_of(files: &[(String, String)], words: &AyazVocabulary) -> Vec<String> {
    let files = files.iter().map(|(file, text)| (file.as_str(), text.as_str()));
    let mistakes = AyazReading::of(files, words).mistakes;
    let show = mistakes.iter().map(|own| {
        let place = &own.place;
        format!("{}:{}: {}", place.file, place.line, own.message)
    });
    show.collect()
}

#[test]
fn we_know_what_the_teacher_has_taught() {
    let words = AyazVocabulary::standard();
    let (mut files, mut many, mut wrong) = (Vec::new(), 0, Vec::new());
    for line in include_str!("lessons.txt").lines() {
        if let Some(line) = line.strip_prefix('=') {
            let (file, text) = line.split_once(' ').unwrap_or((line, ""));
            files.push((file.to_string(), unflat(text)));
            continue;
        }
        many += 1;
        let wanted = unflat(line.trim_start_matches('?'));
        let ours = mistakes_of(&files, &words);
        if ours.first().map_or("ok", String::as_str) != wanted {
            let texts = files.iter().map(|(file, text)| format!("{file}\n{text}"));
            let texts: Vec<_> = texts.collect();
            wrong.push(format!("{}\nwanted: {wanted}\nours: {ours:#?}", texts.join("\n")));
        }
        files.clear();
    }
    assert!(many > 1000);
    let first = wrong.first().cloned().unwrap_or_default();
    assert!(wrong.is_empty(), "{} of {many} differ:\n{first}", wrong.len());
}
