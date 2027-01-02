use crate::ayaz_cursor::AyazCursor;
use crate::ayaz_normal_form::AyazNormalForm;
use crate::ayaz_text::AyazText;
use crate::{
    AyazAlphabet, AyazError, AyazKeyword, AyazNumber, AyazPlace, AyazToken, AyazTokenKind,
};
use crate::{AyazMessage, AyazVocabulary, ayaz_message};
use std::sync::Arc;

/// Cuts one line into words, from the left to the right:
///
/// ```text
/// wolf.run(fast)   →   wolf  .  run  (  fast  )  end
/// ```
///
/// A text may go on over many lines; then the line ends where the text does.
pub struct AyazLineReader<'a> {
    /// How the words of the language are written here.
    vocabulary: &'a AyazVocabulary,
    /// The page, for the places.
    file: &'a Arc<str>,
    /// All lines of the page, because a text may go on in the next ones.
    texts: &'a [Vec<char>],
    /// Which of them it reads now.
    index: usize,
    /// The line where it stands now, without the space at its end.
    text: Arc<str>,
    /// The finger on this line.
    cursor: AyazCursor<'a>,
    /// How many spaces stand in front of the first word.
    indent: usize,
    /// The words that it has found so far.
    tokens: Vec<AyazToken>,
}

impl<'a> AyazLineReader<'a> {
    /// Stands in front of the first sign of a line.
    pub fn new(
        vocabulary: &'a AyazVocabulary,
        file: &'a Arc<str>,
        texts: &'a [Vec<char>],
        index: usize,
    ) -> Self {
        let (text, cursor) = Self::open(texts, index, 0);
        Self { vocabulary, file, texts, index, text, cursor, indent: 0, tokens: Vec::new() }
    }

    /// Opens a line at a place. The space at its end is cut off: nobody sees it, so it means
    /// nothing.
    fn open(texts: &'a [Vec<char>], index: usize, at: usize) -> (Arc<str>, AyazCursor<'a>) {
        let mut signs = texts.get(index).map(Vec::as_slice).unwrap_or_default();
        while let Some((last, front)) = signs.split_last()
            && last.is_whitespace()
        {
            signs = front;
        }
        (signs.iter().collect::<String>().into(), AyazCursor::new(signs, at))
    }

    /// The line where it ended. It is another one than at the beginning when a text went on.
    pub fn index(&self) -> usize {
        self.index
    }

    /// The next sign, for whoever wants to know what kind of line it is.
    pub fn peek(&self) -> Option<char> {
        self.cursor.peek()
    }

    /// Goes to the first word, and says how many spaces stand in front of it.
    pub fn skip_spaces(&mut self) -> usize {
        self.cursor.skip_while(|sign| sign == ' ');
        self.indent = self.cursor.at();
        self.indent
    }

    /// A mistake at the place where the finger is.
    pub fn error(&self, message: impl Into<AyazMessage>) -> AyazError {
        self.place(self.cursor.at()).error(message)
    }

    /// The place of a sign on this line.
    fn place(&self, at: usize) -> AyazPlace {
        AyazPlace {
            file: self.file.clone(),
            line: self.index + 1,
            column: self.cursor.column(at),
            text: self.text.clone(),
        }
    }

    /// Reads all words up to the end of the line, and that end, too. The first sign of each word
    /// says what it will be.
    pub fn read(&mut self) -> Result<(Vec<AyazToken>, AyazToken), AyazError> {
        // From a '#' on it is for people. Inside a text the sign belongs to the text.
        while let Some(sign) = self.peek().filter(|&sign| sign != '#') {
            match sign {
                ' ' => self.cursor.step(),
                '"' => self.read_text()?,
                '0'..='9' => self.read_number()?,
                // In front of a digit it is a number below zero, in front of a name it takes away.
                '-' if self.cursor.peek_next().is_some_and(|next| next.is_ascii_digit()) => {
                    self.read_number()?;
                }
                '(' | ')' | ',' | '.' | '@' | ':' => self.read_sign(),
                '=' | '<' | '>' | '+' | '-' | '*' | '/' => self.read_calculation(sign)?,
                _ if AyazAlphabet::is_small(sign) => self.read_small_name()?,
                _ if AyazAlphabet::is_big(sign) => self.read_big_name()?,
                _ => return Err(self.error(self.stranger(sign))),
            }
        }
        let place = self.place(self.cursor.at().max(self.text.chars().count()));
        let end = AyazToken { kind: AyazTokenKind::End, text: "the end of the line".into(), place };
        Ok((std::mem::take(&mut self.tokens), end))
    }

    /// Puts one more word behind the others.
    fn add(&mut self, kind: AyazTokenKind, text: String, place: AyazPlace) {
        self.tokens.push(AyazToken { kind, text, place });
    }

    /// A name such as `old_wolf`. Everything but a type and a script is written so.
    fn read_small_name(&mut self) -> Result<(), AyazError> {
        let start = self.cursor.at();
        self.cursor.skip_while(|sign| AyazAlphabet::is_inside_small(sign) || sign == '_');
        if self.cursor.is_at(|sign| sign.is_ascii_digit()) {
            return Err(self.error(ayaz_message!(1003; "A name has letters and _ only, no digit.")));
        }
        if self.cursor.is_at(AyazAlphabet::is_big) {
            return Err(self.error(
                ayaz_message!(1004; "A name is small all the way; only a type or a script starts \
                    with a big letter."),
            ));
        }
        self.add_name(start)
    }

    /// A name such as `OldWolf`: a type or a script.
    fn read_big_name(&mut self) -> Result<(), AyazError> {
        let start = self.cursor.at();
        self.cursor.skip_while(AyazAlphabet::is_inside);
        if self.cursor.is_at(|sign| sign == '_' || sign.is_ascii_digit()) {
            return Err(self.error(ayaz_message!(1005; "A type or a script is written in one \
                piece, such as OldGiant.")));
        }
        self.add_name(start)
    }

    /// Ends a word: the language may have it, or somebody has chosen it.
    fn add_name(&mut self, start: usize) -> Result<(), AyazError> {
        let word = AyazNormalForm::of(&self.cursor.since(start));
        let place = self.place(start);
        if AyazAlphabet::is_mixed(&word) {
            return Err(place.error(ayaz_message!(1006; "'{word}' has letters of two alphabets, \
                and some of them look alike. Write all of it with one."; word)));
        }
        let kind =
            self.vocabulary.keyword_of(&word).map_or(AyazTokenKind::Name, AyazTokenKind::Keyword);
        self.add(kind, word, place);
        Ok(())
    }

    /// A number such as `3`, `-1` or `2.50`.
    fn read_number(&mut self) -> Result<(), AyazError> {
        let start = self.cursor.at();
        // The minus or the first digit; both were looked at already.
        self.cursor.step();
        self.cursor.skip_while(|sign| sign.is_ascii_digit());
        let has_more = self.cursor.peek_next().is_some_and(|next| next.is_ascii_digit());
        if self.peek() == Some('.') && has_more {
            self.cursor.step();
            self.cursor.skip_while(|sign| sign.is_ascii_digit());
        }
        let place = self.place(start);
        if self.cursor.is_at(|sign| !matches!(sign, ' ' | ',' | ')' | '.')) {
            return Err(
                place.error(ayaz_message!(1003; "A name has letters and _ only, no digit."))
            );
        }
        let text = self.cursor.since(start);
        let Some(number) = AyazNumber::parse(&text) else {
            return Err(place.error(ayaz_message!(1007; "This number is too big.")));
        };
        self.add(AyazTokenKind::Number(number), text, place);
        Ok(())
    }

    /// A text in quotes. When it goes over many lines, the reader stands on its last one
    /// afterwards.
    fn read_text(&mut self) -> Result<(), AyazError> {
        let at = self.cursor.at();
        let Some(text) = AyazText::read(self.texts, self.index, at, self.indent) else {
            return Err(
                self.error(ayaz_message!(1008; "This text never ends; a quote is missing."))
            );
        };
        self.add(AyazTokenKind::Text, text.content, self.place(at));
        self.index = text.index;
        (self.text, self.cursor) = Self::open(self.texts, text.index, text.at);
        Ok(())
    }

    /// A sign that stands for itself, such as a dot or a parenthesis.
    fn read_sign(&mut self) {
        let start = self.cursor.at();
        self.cursor.step();
        self.add(AyazTokenKind::Sign, self.cursor.since(start), self.place(start));
    }

    /// A sign that calculates or compares. Three of them have two letters.
    fn read_calculation(&mut self, sign: char) -> Result<(), AyazError> {
        let start = self.cursor.at();
        self.cursor.step();
        match (sign, self.peek()) {
            ('<' | '>', Some('=')) | ('<', Some('>')) => self.cursor.step(),
            (_, Some('=' | '<' | '>')) => {
                return Err(self
                    .place(start)
                    .error(ayaz_message!(1009; "There is =, <>, <, >, <= and >=.")));
            }
            _ => {}
        }
        self.add(AyazTokenKind::Sign, self.cursor.since(start), self.place(start));
        Ok(())
    }

    /// What to say about a sign that is not of the language, but that many bring with them.
    fn stranger(&self, sign: char) -> AyazMessage {
        match sign {
            '_' => ayaz_message!(1010; "A name starts with a letter."),
            '\'' => ayaz_message!(1011; "A text stands in double quotes."),
            '!' => {
                ayaz_message!(1012; "There is no '!'. Not equal is '<>', and a question is turned \
                    round with '{not}'."; not = self.vocabulary.spelling_of(AyazKeyword::Not))
            }
            '%' => ayaz_message!(1013; "There is no '%'."),
            _ => ayaz_message!(1014; "'{sign}' does not belong to the language."; sign),
        }
    }
}
