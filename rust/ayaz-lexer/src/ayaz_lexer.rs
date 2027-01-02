//! The first part of the engine: it cuts a page into lines, and the lines into words.
//! Whether they make a sentence is not its business; that is what the parser asks.
//!
//! Whoever wants to read it all begins with `AyazToken`, then comes here, and then goes to
//! `AyazLineReader`, where the work is done. The others help it.

/// What a letter is, in all the alphabets.
mod ayaz_alphabet;
/// How numbers are added, multiplied and shared.
mod ayaz_arithmetic;
/// The types that come with the language.
mod ayaz_basic;
/// A finger that goes along a line.
mod ayaz_cursor;
/// A mistake that teaches.
mod ayaz_error;
/// The words of the language, as things.
mod ayaz_keyword;
/// One line, cut into its words.
mod ayaz_line;
/// Where the cutting is done.
mod ayaz_line_reader;
/// What the language can calculate by its name.
mod ayaz_math;
/// What the engine says, with its number.
mod ayaz_message;
/// One way to write each letter.
mod ayaz_normal_form;
/// Numbers that lose nothing.
mod ayaz_number;
/// Where something stands.
mod ayaz_place;
/// What stands between two quotes.
mod ayaz_text;
/// One word of a line.
mod ayaz_token;
/// What is wrong, in another language.
mod ayaz_tongue;
/// What a number counts.
mod ayaz_unit;
/// How the words of the language are written.
mod ayaz_vocabulary;
/// A number with room for twice as many digits.
mod ayaz_wide;
/// Everything that the language brings along.
mod ayaz_word;

pub use ayaz_alphabet::AyazAlphabet;
pub use ayaz_basic::AyazBasic;
pub use ayaz_error::AyazError;
pub use ayaz_keyword::AyazKeyword;
pub use ayaz_line::AyazLine;
pub use ayaz_math::AyazMath;
pub use ayaz_message::AyazMessage;
pub use ayaz_normal_form::AyazNormalForm;
pub use ayaz_number::AyazNumber;
pub use ayaz_place::AyazPlace;
pub use ayaz_token::{AyazToken, AyazTokenKind};
pub use ayaz_tongue::AyazTongue;
pub use ayaz_unit::AyazUnit;
pub use ayaz_vocabulary::AyazVocabulary;
pub use ayaz_word::AyazWord;

use ayaz_line_reader::AyazLineReader;
use std::sync::Arc;

/// Reads one page. It never stops at a mistake: it writes it down and goes on with the next line.
///
/// ```
/// use ayaz_lexer::{AyazLexer, AyazVocabulary};
///
/// let vocabulary = AyazVocabulary::standard();
/// let (lines, mistakes) = AyazLexer::new("ev.ayaz", "wolf.run()", &vocabulary).read();
///
/// let words: Vec<&str> = lines[0].tokens.iter().map(|token| token.text.as_str()).collect();
/// assert_eq!(words, ["wolf", ".", "run", "(", ")"]);
/// assert!(mistakes.is_empty());
/// ```
pub struct AyazLexer<'a> {
    /// How the words of the language are written here.
    vocabulary: &'a AyazVocabulary,
    /// The name of the page, for the places.
    file: Arc<str>,
    /// The page, cut into lines, and each line into its signs.
    texts: Vec<Vec<char>>,
    /// The line where it stands. A text over many lines moves it, too.
    index: usize,
}

impl<'a> AyazLexer<'a> {
    /// One step to the right is exactly this many spaces.
    pub const INDENT: usize = 3;

    /// Takes a page: its name, what stands in it, and the words of the language.
    pub fn new(file: &str, source: &str, vocabulary: &'a AyazVocabulary) -> Self {
        let source = source.trim_start_matches('\u{FEFF}').replace("\r\n", "\n");
        let texts = source.split(Self::ends_line).map(|text| text.chars().collect()).collect();
        Self { vocabulary, file: file.into(), texts, index: 0 }
    }

    /// Every line that can be read, and every mistake, in the order of the page.
    pub fn read(mut self) -> (Vec<AyazLine>, Vec<AyazError>) {
        let (mut lines, mut mistakes) = (Vec::new(), Vec::new());
        while self.index < self.texts.len() {
            match self.read_line() {
                Ok(Some(line)) => lines.push(line),
                Ok(None) => {}
                Err(mistake) => mistakes.push(mistake),
            }
            self.index += 1;
        }
        (lines, mistakes)
    }

    /// The signs with which a line can end, in all the systems there are.
    fn ends_line(sign: char) -> bool {
        matches!(sign, '\n' | '\r' | '\u{0C}' | '\u{85}' | '\u{2028}' | '\u{2029}')
    }

    /// Nothing comes back for an empty line, and for one that is only for people.
    fn read_line(&mut self) -> Result<Option<AyazLine>, AyazError> {
        let mut reader = AyazLineReader::new(self.vocabulary, &self.file, &self.texts, self.index);
        let spaces = reader.skip_spaces();
        match reader.peek() {
            None | Some('#') => return Ok(None),
            Some('\t') => {
                return Err(reader.error(ayaz_message!(1001; "A line is moved with spaces, not \
                    with a tab: {many} for each step to the right."; many = Self::INDENT)));
            }
            Some(_) if !spaces.is_multiple_of(Self::INDENT) => {
                return Err(reader.error(ayaz_message!(1002; "One step to the right is {many} \
                    spaces; here are {spaces}."; many = Self::INDENT, spaces)));
            }
            Some(_) => {}
        }
        let tokens = reader.read();
        self.index = reader.index();
        AyazLine::new(spaces / Self::INDENT, tokens?, self.vocabulary).map(Some)
    }
}
