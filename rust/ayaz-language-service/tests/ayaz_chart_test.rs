//! Compares the boxes of every script with those of the teacher in C#. The album `charts.txt` was
//! written by `photograph charts`; a bigger one stands in `AYAZ_CHARTS`.

use ayaz_analyzer::AyazReading;
use ayaz_language_service::{AyazBox, AyazChart};
use ayaz_lexer::AyazVocabulary;
use std::collections::HashMap;

/// The other way round of how the album keeps many lines in one.
fn unflat(text: &str) -> String {
    text.replace("\\\\", "\u{1}").replace("\\n", "\n").replace('\u{1}', "\\")
}

/// Boxes as they stand in the album: one below the other, and further in for each way.
fn show(boxes: &[AyazBox], depth: usize, lines: &mut Vec<String>) {
    let front = " ".repeat(depth);
    for own in boxes {
        let start = own.start.map_or("-".to_string(), |line| line.to_string());
        lines.push(format!("{front}{} {:?} {start} {}", own.line, own.kind, own.text));
        for path in &own.paths {
            lines.push(format!("{front}> {}", path.name));
            show(&path.boxes, depth + 1, lines);
        }
    }
}

/// A script as it stands in the album.
fn chart(own: &AyazChart) -> String {
    let mut lines = vec![format!("{} {} {}:{}", own.address, own.name, own.file, own.line)];
    lines.extend(own.trigger.iter().map(|(text, line)| format!("?{line} {text}")));
    for own in &own.beside {
        let is_task = u8::from(own.is_task);
        lines.push(format!("&{} {} {} {is_task}", own.name, own.script, own.line));
    }
    for (part, boxes) in [("do", &own.work), ("finally", &own.finally), ("ensure", &own.ensure)] {
        lines.push(format!("/{part}"));
        show(boxes, 1, &mut lines);
    }
    lines.join("\n")
}

/// Where the two do not say the same about one page, and how many scripts it has.
fn compare(story: &str, stage: &str, words: &AyazVocabulary) -> (Vec<String>, usize) {
    let mut parts = story.split("\n@");
    let page = unflat(parts.next().unwrap_or_default());
    let page = format!("package @a.@b\n{page}\n{stage}");
    let reading = AyazReading::of([("a/b/A.ayaz", page.as_str())], words);
    let charts = AyazChart::all(&reading.model, words);
    // The teacher was told to look away when something is wrong; here such a script is not drawn.
    let address = |own: &str| own.split(' ').next().unwrap_or_default().to_string();
    let wanted: HashMap<_, _> = parts.map(|own| (address(own), own)).collect();
    assert!(wanted.len() == charts.len() || !reading.mistakes.is_empty(), "{page}");
    let differs = charts.iter().filter_map(|own| {
        let (seen, wanted) = (chart(own), wanted.get(&own.address).copied());
        (wanted != Some(&seen)).then(|| format!("C#\n{wanted:?}\nRust\n{seen:?}"))
    });
    (differs.collect(), charts.len())
}

/// Every script has the same boxes as there.
#[test]
fn every_script_is_drawn_as_the_teacher_draws_it() -> std::io::Result<()> {
    let own = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/charts.txt");
    let album = std::fs::read_to_string(std::env::var("AYAZ_CHARTS").unwrap_or(own.to_string()))?;
    let words = AyazVocabulary::standard();
    let mut stories = album.trim_end().split("\n=");
    let stage = unflat(stories.next().unwrap_or_default().trim_start_matches('#'));
    let (mut wrong, mut many) = (Vec::new(), 0);
    for story in stories {
        let (differs, own) = compare(story, &stage, &words);
        wrong.extend(differs);
        many += own;
    }
    println!("{many} scripts");
    let first = wrong.iter().min_by_key(|own| own.len()).cloned().unwrap_or_default();
    assert!(many > 100);
    assert!(wrong.is_empty(), "{} of {many} differ:\n{first}", wrong.len());
    Ok(())
}
