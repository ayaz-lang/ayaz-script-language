//! What the tests share: a project in a few words, and somebody who writes down what happens.

use ayaz_analyzer::AyazAnalyzer;
use ayaz_lexer::{AyazLexer, AyazVocabulary};
use ayaz_parser::{AyazParser, AyazProject};
use ayaz_runtime::{AyazNews, AyazRefusal, AyazRuntime, AyazWork};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// What happened, line by line.
#[derive(Clone, Default)]
pub struct AyazDiary(Arc<Mutex<Vec<String>>>);

impl AyazDiary {
    /// Writes one line.
    pub fn write(&self, line: impl Into<String>) {
        if let Ok(mut lines) = self.0.lock() {
            lines.push(line.into());
        }
    }

    /// Takes out all that was written since the last time.
    pub fn take(&self) -> Vec<String> {
        self.0.lock().map(|mut lines| std::mem::take(&mut *lines)).unwrap_or_default()
    }
}

/// Reads some files, each with its place, and has their scripts wait. The diary hears every news.
pub fn house(pages: &[(&str, &str)]) -> (AyazRuntime, AyazDiary) {
    let words = AyazVocabulary::standard();
    let pages = pages.iter().map(|(file, text)| {
        let (lines, wrong) = AyazLexer::new(file, text, &words).read();
        assert!(wrong.is_empty(), "{wrong:#?}");
        let (page, wrong) = AyazParser::new(file, &words).read(lines);
        assert!(wrong.is_empty(), "{wrong:#?}");
        page
    });
    let pages: Vec<_> = pages.flatten().collect();
    let (model, wrong) = AyazAnalyzer::new(&AyazProject::new(pages), &words).read();
    assert!(wrong.is_empty(), "{wrong:#?}");
    let mut runtime = AyazRuntime::new(model.into(), words.into());
    let diary = AyazDiary::default();
    let own = diary.clone();
    runtime.listen(move |_, news| match news {
        AyazNews::Ended { script, about, result, why } => {
            let about = about.as_ref().map(|who| format!(" ({who})")).unwrap_or_default();
            own.write(format!("{script}{about} {result:?} {}", why.join("; ")).trim_end());
        }
        AyazNews::Missed(why) => own.write(format!("missed: {why}")),
        AyazNews::Late(why) => own.write(format!("late: {why}")),
    });
    (runtime, diary)
}

/// Every order with one of these names is done at once, and stands in the diary.
pub fn does(
    runtime: &mut AyazRuntime,
    diary: &AyazDiary,
    home: &str,
    functions: &[&str],
) -> Result<(), AyazRefusal> {
    for function in functions {
        let (own, diary) = (function.to_string(), diary.clone());
        runtime.at(home).on(function, move |runtime, order| {
            let given: Vec<_> = order.given.iter().map(|own| own.name.as_str()).collect();
            let now = runtime.now().rounded(2);
            diary.write(format!("{now} {own}: {}", given.join(" ")));
            AyazWork::Done
        })?;
    }
    Ok(())
}

/// So many seconds.
pub fn seconds(many: u64) -> Duration {
    Duration::from_secs(many)
}
