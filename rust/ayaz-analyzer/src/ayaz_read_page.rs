use ayaz_lexer::{AyazError, AyazLexer, AyazLine, AyazVocabulary};
use ayaz_parser::{AyazPage, AyazParser};

/// One page, as far as one can read it without looking at the others. While somebody types on one
/// page, all the others stay as they are, and nobody has to read them again.
#[derive(Debug, Clone, Default)]
pub struct AyazReadPage {
    /// Its place inside `src`.
    pub file: String,
    /// What stands on it.
    pub text: String,
    /// The lines that can be read.
    pub lines: Vec<AyazLine>,
    /// What they say. A page that lies where none may lie says nothing.
    pub page: Option<AyazPage>,
    /// What is wrong with its words and its sentences.
    pub mistakes: Vec<AyazError>,
}

impl AyazReadPage {
    /// Reads it: first the lexer, then the parser.
    pub fn read(file: &str, text: &str, vocabulary: &AyazVocabulary) -> Self {
        let (lines, wrong_words) = AyazLexer::new(file, text, vocabulary).read();
        let (page, wrong_sentences) = AyazParser::new(file, vocabulary).read(lines.clone());
        // A word that cannot be read leaves a hole in its sentence. That is no news.
        let is_clean = wrong_words.is_empty();
        let mistakes = if is_clean { wrong_sentences } else { wrong_words };
        Self { file: file.to_string(), text: text.to_string(), lines, page, mistakes }
    }
}
