//! Compares what every word means with what the teacher in C# says. The album `words.txt` was
//! written by `photograph words`; a bigger one stands in `AYAZ_WORDS`.
//!
//! Behind `=` stands a file and its text, and a `!` in front of it says that somebody has broken it
//! in some places. Below stand its words, and behind `?` what is told about each meaning.

use ayaz_language_service::{AyazLanguageService, AyazMeaningId, AyazMeaningKind, AyazSpoken};
use ayaz_lexer::AyazVocabulary;
use std::collections::HashSet;

/// The other way round of how the album keeps many lines in one.
fn unflat(text: &str) -> String {
    text.replace("\\\\", "\u{1}").replace("\\n", "\n").replace('\u{1}', "\\")
}

/// Many lines in one.
fn flat(text: &str) -> String {
    text.replace('\\', "\\\\").replace('\n', "\\n")
}

/// The teacher has other names for some of them.
fn kind(own: AyazMeaningKind) -> String {
    match own {
        AyazMeaningKind::Constant => "Const".to_string(),
        AyazMeaningKind::Start => "Inject".to_string(),
        AyazMeaningKind::Math => "BuiltIn".to_string(),
        own => format!("{own:?}"),
    }
}

/// A word as it stands in the album.
fn word(service: &AyazLanguageService, own: &AyazSpoken) -> String {
    let known = own.meaning.and_then(|id| Some((id, service.meaning(id)?)));
    let to = known.map(|(id, to)| {
        let address = service.address_of(id).unwrap_or("-".to_string());
        let place = &to.place;
        format!("{}:{}:{} {} {address}", place.file, place.line, place.column, kind(to.kind))
    });
    let (place, to) = (&own.place, to.unwrap_or("-".to_string()));
    let (line, column, length, kind) = (place.line, place.column, own.length, kind(own.kind));
    format!(" {line} {column} {length} {kind} {} {to}", u8::from(own.is_declaration))
}

/// Everything that is said about one project.
fn say(service: &AyazLanguageService, files: &[(String, String)]) -> Vec<String> {
    let mut lines = Vec::new();
    let mut told: HashSet<AyazMeaningId> = HashSet::new();
    for (file, _) in files {
        lines.push(format!("@{file}"));
        for own in service.words(file) {
            lines.push(word(service, own));
            if let Some(id) = own.meaning.filter(|id| told.insert(*id)) {
                let (code, note) = service.tell(id);
                lines.push(format!("?{}|{}", flat(&code), flat(&note)));
            }
        }
    }
    lines
}

/// Every word means the same in both.
#[test]
fn every_word_means_what_the_teacher_says() {
    let own = format!("{}/tests/words.txt", env!("CARGO_MANIFEST_DIR"));
    let path = std::env::var("AYAZ_WORDS").unwrap_or(own);
    let album = std::fs::read_to_string(&path).unwrap_or_default();
    let words = AyazVocabulary::standard();
    let lines: Vec<_> = album.lines().collect();
    let is_same =
        |last: &&str, next: &&str| !next.starts_with(['=', '!']) || last.starts_with(['=', '!']);
    let (mut clean, mut broken, mut all, mut missing) = (0, 0, 0, 0);
    let mut wrong = Vec::new();
    for photo in lines.chunk_by(|last, next| is_same(last, next)) {
        let is_broken = photo.first() == Some(&"!");
        *(if is_broken { &mut broken } else { &mut clean }) += 1;
        let files = photo.iter().filter_map(|line| line.strip_prefix('=')?.split_once(' '));
        let files: Vec<_> = files.map(|(file, text)| (file.to_string(), unflat(text))).collect();
        let pages = files.iter().map(|(file, text)| (file.as_str(), text.as_str()));
        let service = AyazLanguageService::new(pages, &words);
        let said = photo.iter().filter(|line| !line.starts_with(['=', '!']));
        let said: Vec<_> = said.map(|line| line.to_string()).collect();
        let ours = say(&service, &files);
        if is_broken {
            let ours: HashSet<_> = ours.into_iter().collect();
            all += said.len();
            let lost: Vec<_> = said.into_iter().filter(|line| !ours.contains(line)).collect();
            missing += lost.len();
            if std::env::var("AYAZ_SHOW").is_ok() && !lost.is_empty() && lost.len() < 6 {
                let mistakes = service.mistakes().iter().take(2).map(ToString::to_string);
                println!("{lost:#?}\n{}", mistakes.collect::<Vec<_>>().join("\n"));
            }
        } else if ours != said {
            let pair = ours.iter().zip(&said).find(|(ours, said)| ours != said);
            wrong.push(format!("{pair:#?}\n{} {}", ours.len(), said.len()));
        }
    }
    println!("{clean} clean, {broken} broken with {all} lines, {missing} of them another way");
    assert!(clean > 10 && broken > 10, "There is no album at {path}");
    let count = wrong.len();
    wrong.truncate(4);
    assert!(wrong.is_empty(), "{count} differ\n{}", wrong.join("\n"));
    // On a broken page he may know more or less than we do, but not much.
    assert!(missing * 20 < all, "{missing} of {all}");
}
