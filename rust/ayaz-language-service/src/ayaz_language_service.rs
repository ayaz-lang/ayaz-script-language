//! The last part of the engine: it answers what an editor asks. What does this word mean? Where was
//! it declared? Who else speaks of it?
//!
//! Whoever writes has a page that is only half finished, nearly all the time. So nothing here waits
//! until all is well: each word is looked at for itself, and one that means nothing is passed over.
//!
//! A script as boxes, for somebody who draws it, comes out of `AyazChart`. It needs no page that is
//! half written: only a script that runs is drawn.
//!
//! Whoever wants to read it all begins with `AyazMeaning` and `AyazSpoken`, then goes to
//! `ayaz_declaring.rs`, where every page says what it has, and to `ayaz_wandering.rs`, where every
//! word finds its meaning. What is told about it stands in `ayaz_telling.rs`.

/// One line of a script as a drawing shows it.
mod ayaz_box;
/// A script as something one can draw.
mod ayaz_chart;
/// Goes over the pages and gathers whatever gets a name.
mod ayaz_declaring;
/// The few words beside a proposal.
mod ayaz_detail;
/// Whom a name means at a place.
mod ayaz_looking;
/// What a word stands for.
mod ayaz_meaning;
/// Puts proposals into the list.
mod ayaz_offering;
/// What a script takes, hands on and starts.
mod ayaz_part;
/// Something that may be written.
mod ayaz_proposal;
/// What may be written at a place.
mod ayaz_proposing;
/// The same inside a script or a query.
mod ayaz_proposing_block;
/// The same behind a dot, between parentheses and in an address.
mod ayaz_proposing_inside;
/// The same for a new line.
mod ayaz_proposing_line;
/// Gives something another name.
mod ayaz_renaming;
/// One word on a page.
mod ayaz_spoken;
/// What is told about a meaning.
mod ayaz_telling;
/// Goes over the pages and finds the meaning of every word.
mod ayaz_wandering;
/// A place where somebody is writing.
mod ayaz_writing;

pub use ayaz_box::{AyazBox, AyazBoxKind, AyazPath};
pub use ayaz_chart::{AyazBeside, AyazChart};
pub use ayaz_meaning::{AyazMeaning, AyazMeaningId, AyazMeaningKind, AyazMeant};
pub use ayaz_proposal::AyazProposal;
pub use ayaz_spoken::AyazSpoken;

use ayaz_analyzer::{AyazModel, AyazOfferId, AyazReadPage, AyazReading, AyazSymbolId};
use ayaz_lexer::{AyazError, AyazLine, AyazPlace, AyazVocabulary};
use ayaz_part::AyazPart;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

/// A page as it was written, and its words.
#[derive(Debug, Clone, Default)]
struct AyazServicePage {
    /// Its number in the model. A page that lies in no package has none.
    number: Option<usize>,
    /// The page, line by line.
    texts: Arc<[String]>,
    /// What stands on it, read.
    read: Arc<AyazReadPage>,
    /// The words that mean something, from the top to the bottom.
    words: Vec<AyazSpoken>,
}

impl AyazServicePage {
    /// Reads a page.
    fn new(file: &str, text: &str, vocabulary: &AyazVocabulary) -> Self {
        let read = Arc::new(AyazReadPage::read(file, text, vocabulary));
        let text = text.trim_start_matches('\u{FEFF}').replace("\r\n", "\n");
        let texts = text.split('\n').map(str::to_string).collect();
        Self { number: None, texts, read, words: Vec::new() }
    }

    /// The lines that can be read.
    fn lines(&self) -> &[AyazLine] {
        &self.read.lines
    }
}

/// A project as an editor sees it: with mistakes, and with pages that are only half written.
///
/// ```
/// use ayaz_language_service::AyazLanguageService;
/// use ayaz_lexer::AyazVocabulary;
///
/// let page = "package @a.@b\n# It creaks.\ntype Door\ndef Door gate";
/// let service = AyazLanguageService::new([("a/b/A.ayaz", page)], &AyazVocabulary::standard());
///
/// // The fifth letter of the last line belongs to `Door`.
/// let word = service.at("a/b/A.ayaz", 4, 5).unwrap();
/// let door = word.meaning.unwrap();
/// assert_eq!(service.address_of(door).unwrap(), "@a.@b.Door");
/// assert_eq!(service.tell(door), ("type Door".to_string(), "It creaks.".to_string()));
/// // It is declared once, and once somebody speaks of it.
/// assert_eq!(service.all_of(door).count(), 2);
/// ```
#[derive(Debug, Clone)]
pub struct AyazLanguageService {
    /// How the words of the language are written here.
    vocabulary: AyazVocabulary,
    /// All that is known about the names.
    model: AyazModel,
    /// What is wrong.
    mistakes: Vec<AyazError>,
    /// The pages, by their files.
    pages: BTreeMap<String, AyazServicePage>,
    /// Everything that a word can stand for.
    meanings: Vec<AyazMeaning>,
    /// What gets its name at a place.
    declared: HashMap<AyazSpot, AyazMeaningId>,
    /// What each symbol means.
    symbols: HashMap<AyazSymbolId, AyazMeaningId>,
    /// What each function and each event means.
    offers: HashMap<AyazOfferId, AyazMeaningId>,
    /// What a function tells of on its way.
    tells: HashMap<(AyazOfferId, String), AyazMeaningId>,
    /// The scripts, by the place of their names.
    parts: HashMap<AyazSpot, AyazPart>,
    /// Where the name of each script stands.
    scripts: HashMap<AyazSymbolId, AyazSpot>,
}

/// A place without its text: the file, the line and the column.
type AyazSpot = (Arc<str>, usize, usize);

impl AyazLanguageService {
    /// Reads files, each with its place inside `src` and its text, and finds out what every word
    /// means.
    pub fn new<'a>(
        files: impl IntoIterator<Item = (&'a str, &'a str)>,
        vocabulary: &AyazVocabulary,
    ) -> Self {
        Self::build(files, vocabulary, &BTreeMap::new())
    }

    /// The same after somebody has typed. Only the pages that are not as they were are read again.
    pub fn renew<'a>(&self, files: impl IntoIterator<Item = (&'a str, &'a str)>) -> Self {
        Self::build(files, &self.vocabulary, &self.pages)
    }

    /// Reads what is new, and finds out what every word means.
    fn build<'a>(
        files: impl IntoIterator<Item = (&'a str, &'a str)>,
        vocabulary: &AyazVocabulary,
        before: &BTreeMap<String, AyazServicePage>,
    ) -> Self {
        let mut all = Vec::new();
        for (file, text) in files {
            let known = before.get(file).filter(|own| own.read.text == text);
            all.push(known.map_or_else(
                || AyazServicePage::new(file, text, vocabulary),
                |own| AyazServicePage { words: Vec::new(), ..own.clone() },
            ));
        }
        let read = all.iter().map(|page| page.read.clone()).collect();
        let reading = AyazReading::of_pages(read, vocabulary);
        let numbers = reading.project.pages().enumerate();
        let numbers: HashMap<_, _> = numbers.map(|(at, page)| (page.file.as_str(), at)).collect();
        let pages = all.into_iter().map(|mut page| {
            page.number = numbers.get(page.read.file.as_str()).copied();
            (page.read.file.clone(), page)
        });
        let pages = pages.collect();
        let mut own = Self {
            vocabulary: vocabulary.clone(),
            model: reading.model,
            mistakes: reading.mistakes,
            pages,
            meanings: Vec::new(),
            declared: HashMap::new(),
            symbols: HashMap::new(),
            offers: HashMap::new(),
            tells: HashMap::new(),
            parts: HashMap::new(),
            scripts: HashMap::new(),
        };
        own.declare();
        own.wander();
        own
    }

    /// What is wrong, page by page and from the top to the bottom.
    pub fn mistakes(&self) -> &[AyazError] {
        &self.mistakes
    }

    /// The files, by their names.
    pub fn files(&self) -> impl Iterator<Item = &str> {
        self.pages.keys().map(String::as_str)
    }

    /// A page as it was written, line by line.
    pub fn lines(&self, file: &str) -> &[String] {
        self.pages.get(file).map(|page| &*page.texts).unwrap_or_default()
    }

    /// The words of a page that mean something, from the top to the bottom.
    pub fn words(&self, file: &str) -> &[AyazSpoken] {
        self.pages.get(file).map(|page| page.words.as_slice()).unwrap_or_default()
    }

    /// The word at a place. Right behind its last letter counts too, because there stands whoever
    /// has just written it.
    pub fn at(&self, file: &str, line: usize, column: usize) -> Option<&AyazSpoken> {
        let is_it = |word: &&AyazSpoken| {
            let AyazPlace { line: own, column: start, .. } = word.place;
            own == line && start <= column && column <= start + word.length
        };
        self.words(file).iter().find(is_it)
    }

    /// What stands behind this number.
    pub fn meaning(&self, id: AyazMeaningId) -> Option<&AyazMeaning> {
        self.meanings.get(id.0)
    }

    /// Everywhere it is spoken of, and also where it is declared.
    pub fn all_of(&self, id: AyazMeaningId) -> impl Iterator<Item = &AyazSpoken> {
        let words = self.pages.values().flat_map(|page| &page.words);
        words.filter(move |word| word.meaning == Some(id))
    }

    /// What stands at the edge of the pages: types, traits, things, values and scripts, in the
    /// order of the house.
    pub fn names(&self) -> impl Iterator<Item = AyazMeaningId> {
        self.model.symbols().filter_map(|(id, _)| self.symbols.get(&id).copied())
    }
}
