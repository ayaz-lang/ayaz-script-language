use crate::{AyazAnalyzer, AyazModel, AyazReadPage};
use ayaz_lexer::{AyazError, AyazVocabulary};
use ayaz_parser::AyazProject;
use std::sync::Arc;

/// Goes the whole way, from the text of some files to what they mean: first the lexer, then the
/// parser, then the analyzer.
///
/// ```
/// use ayaz_analyzer::AyazReading;
/// use ayaz_lexer::AyazVocabulary;
///
/// let page = "package @first.@home\ntype Door\n   event knocked\nend type\ndef Dor door";
/// let files = [("first/home/Home.ayaz", page)];
/// let reading = AyazReading::of(files, &AyazVocabulary::standard());
/// assert_eq!(reading.mistakes.len(), 1);
/// assert!(reading.mistakes[0].message.contains("'Dor'"));
/// ```
#[derive(Debug, Clone, Default)]
pub struct AyazReading {
    /// The house with its pages.
    pub project: AyazProject,
    /// The files, each read for itself.
    pub pages: Vec<Arc<AyazReadPage>>,
    /// What is known about them. When a sentence is wrong, something is missing here; it is for an
    /// editor, and nobody can run it.
    pub model: AyazModel,
    /// What is wrong, page by page and from the top to the bottom.
    pub mistakes: Vec<AyazError>,
}

impl AyazReading {
    /// Reads files, each with its place inside `src` and its text.
    pub fn of<'a>(
        files: impl IntoIterator<Item = (&'a str, &'a str)>,
        vocabulary: &AyazVocabulary,
    ) -> Self {
        let read = |(file, text)| Arc::new(AyazReadPage::read(file, text, vocabulary));
        Self::of_pages(files.into_iter().map(read).collect(), vocabulary)
    }

    /// The same with pages that are read already.
    pub fn of_pages(pages: Vec<Arc<AyazReadPage>>, vocabulary: &AyazVocabulary) -> Self {
        let project = AyazProject::new(pages.iter().filter_map(|own| own.page.clone()));
        let (model, no_sense) = AyazAnalyzer::new(&project, vocabulary).read();
        let mut mistakes: Vec<_> = pages.iter().flat_map(|own| &own.mistakes).cloned().collect();
        // What makes no sense because a sentence is missing is no news either.
        if mistakes.is_empty() {
            mistakes = no_sense;
        }
        Self { project, pages, model, mistakes }
    }
}
