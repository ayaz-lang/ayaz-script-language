use crate::ayaz_folder::AyazFolder;
use ayaz_analyzer::{AyazModel, AyazReading};
use ayaz_lexer::{AyazError, AyazVocabulary};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// A project in which nothing is wrong.
pub struct AyazProgram {
    /// Where its `src` lies.
    pub root: PathBuf,
    /// Its pages: the place of each inside `src`, and its text.
    pub pages: Vec<(String, String)>,
    /// All that was found out about it.
    pub model: AyazModel,
    /// How the words of the language are written there.
    pub words: Arc<AyazVocabulary>,
}

/// Why there is none.
pub enum AyazNoProgram {
    /// It could not even be read.
    Unread(String),
    /// Something is wrong in it. All of it is told, each with its line.
    Wrong(Vec<String>),
}

impl AyazProgram {
    /// Reads a project, its folder or its `src`.
    pub fn read(folder: &Path) -> Result<Self, AyazNoProgram> {
        let AyazFolder { root, pages } = AyazFolder::read(folder).map_err(AyazNoProgram::Unread)?;
        let words = AyazVocabulary::standard();
        let files = pages.iter().map(|(file, text)| (file.as_str(), text.as_str()));
        let reading = AyazReading::of(files, &words);
        if reading.mistakes.is_empty() {
            return Ok(Self { root, pages, model: reading.model, words: Arc::new(words) });
        }
        Err(AyazNoProgram::Wrong(reading.mistakes.iter().map(AyazError::numbered).collect()))
    }
}

impl AyazNoProgram {
    /// All of it, for people.
    pub fn text(&self) -> String {
        match self {
            Self::Unread(why) => why.clone(),
            Self::Wrong(all) => {
                let mut text = all.join("\n\n");
                if let many @ 2.. = all.len() {
                    text += &format!("\n\n{many} errors.");
                }
                text
            }
        }
    }
}
