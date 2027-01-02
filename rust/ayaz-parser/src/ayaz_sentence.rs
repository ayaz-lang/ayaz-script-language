use crate::AyazName;
use ayaz_lexer::{
    AyazAlphabet, AyazBasic, AyazError, AyazKeyword, AyazLexer, AyazLine, AyazMessage, AyazToken,
    AyazTokenKind, AyazVocabulary, ayaz_message, ayaz_phrase,
};

/// Goes along the words of one line, as `AyazCursor` goes along its signs.
///
/// At the end of the line it stops and stands on the end, so there is always a word to speak of.
pub struct AyazSentence<'a> {
    /// The line that is read.
    line: &'a AyazLine,
    /// How the words of the language are written here.
    vocabulary: &'a AyazVocabulary,
    /// How many of its words are read already.
    at: usize,
}

impl<'a> AyazSentence<'a> {
    /// Stands on the first word of a line.
    pub fn new(line: &'a AyazLine, vocabulary: &'a AyazVocabulary) -> Self {
        Self { line, vocabulary, at: 0 }
    }

    /// The word where it stands.
    pub fn now(&self) -> &'a AyazToken {
        self.line.tokens.get(self.at).unwrap_or(&self.line.end)
    }

    /// The word behind it.
    pub fn next(&self) -> &'a AyazToken {
        self.line.tokens.get(self.at + 1).unwrap_or(&self.line.end)
    }

    /// How the words of the language are written here, for the mistakes.
    pub fn vocabulary(&self) -> &'a AyazVocabulary {
        self.vocabulary
    }

    /// A mistake about the word where it stands.
    pub fn error(&self, message: impl Into<AyazMessage>) -> AyazError {
        self.now().place.error(message)
    }

    /// Whether the line stands so many steps to the right. If it stands further, it belongs to
    /// nothing.
    pub fn stands_at(&self, depth: usize) -> Result<(), AyazError> {
        if self.line.depth <= depth {
            return Ok(());
        }
        Err(self.error(ayaz_message!(1028; "This line stands too far to the right: here are \
            {many} spaces in front, and it needs {needed}."; many = self.line.depth *
            AyazLexer::INDENT, needed = depth * AyazLexer::INDENT)))
    }

    /// Nothing stands below this line, and something has to. `word` is what the line begins.
    pub fn nothing_below(&self, word: &str) -> AyazError {
        // A script without its work does nothing, so there nobody is told to leave it out.
        let is_work = word == self.vocabulary.spelling_of(AyazKeyword::Work);
        let advice = ayaz_phrase!(" If there is nothing, leave out '{word}'."; word);
        self.line.end.place.error(ayaz_message!(1029; "'{word}' is empty. Below it stands what is \
            done or said, one step to the right.{advice}"; word, advice => if is_work {
            AyazMessage::default() } else { advice }))
    }

    /// One word further.
    pub fn step(&mut self) {
        self.at += 1;
    }

    /// Goes over this sign, if it stands here. Whether it did is the answer.
    pub fn accept_sign(&mut self, sign: &str) -> bool {
        self.accept(self.now().is_sign(sign))
    }

    /// Goes over this word of the language, if it stands here.
    pub fn accept_keyword(&mut self, keyword: AyazKeyword) -> bool {
        self.accept(self.now().is_keyword(keyword))
    }

    /// Goes over this sign, and says so when something else stands here.
    pub fn expect_sign(&mut self, sign: &str) -> Result<(), AyazError> {
        if self.accept_sign(sign) {
            return Ok(());
        }
        Err(self.error(ayaz_message!(4054; "'{subject}' stands here, not {found}.";
            subject = sign, found => self.describe())))
    }

    /// Goes over this word of the language, and says so when something else stands here.
    pub fn expect_keyword(&mut self, keyword: AyazKeyword) -> Result<(), AyazError> {
        if self.accept_keyword(keyword) {
            return Ok(());
        }
        let word = self.vocabulary.spelling_of(keyword);
        Err(self.error(ayaz_message!(4054; "'{subject}' stands here, not {found}.";
            subject = word, found => self.describe())))
    }

    /// The type of the language that stands here, if it is one.
    pub fn basic(&self) -> Option<AyazBasic> {
        let token = Some(self.now()).filter(|token| token.kind == AyazTokenKind::Name)?;
        self.vocabulary.basic_of(&token.text)
    }

    /// Whether another name stands right behind this one, so this one has to be a type.
    pub fn is_second_name(&self) -> bool {
        self.now().kind == AyazTokenKind::Name && self.next().is_word()
    }

    /// Somebody has written a type of the language small, in front of a name.
    pub fn check_small(&self) -> Result<(), AyazError> {
        let big = self.vocabulary.basic_like(&self.now().text).filter(|_| self.next().is_word());
        match big {
            Some(big) => {
                Err(self.error(ayaz_message!(1030; "A type starts with a big letter: {big}."; big)))
            }
            None => Ok(()),
        }
    }

    /// Takes a name that somebody has chosen. `what` says to people what it should be.
    pub fn name(&mut self, what: impl Into<AyazMessage>) -> Result<AyazName, AyazError> {
        let (token, what) = (self.now(), what.into());
        if !token.is_word() {
            return Err(self.error(ayaz_message!(1031; "Here stands {what}, not {found}.";
                what => what, found => self.describe())));
        }
        if token.keyword().is_some() {
            return Err(self.error(ayaz_message!(1032; "'{name}' is a keyword; here stands \
                {what}."; name = token.text, what => what)));
        }
        self.step();
        Ok(AyazName::from(token))
    }

    /// Takes the name of a value. A number says how much, and its name says what for.
    pub fn value_name(&mut self) -> Result<AyazName, AyazError> {
        if let AyazTokenKind::Number(_) = self.now().kind {
            let constant = self.vocabulary.spelling_of(AyazKeyword::Constant);
            let message = ayaz_message!(4059; "No bare number here. Give it a name with a \
                constant ({constant})."; constant);
            return Err(self.error(message));
        }
        self.name(ayaz_phrase!("a [const:constant] or a measure"))
    }

    /// Takes a new name for something that is no type and no script.
    pub fn small_name(&mut self, what: impl Into<AyazMessage>) -> Result<AyazName, AyazError> {
        let name = self.name(what)?;
        if name.text.starts_with(AyazAlphabet::is_big) {
            return Err(name.place.error(
                ayaz_message!(1033; "A name is written small; only a type or a script starts with \
                    a big letter."),
            ));
        }
        Ok(name)
    }

    /// Takes a new name for a type or a script.
    pub fn big_name(&mut self, what: impl Into<AyazMessage>) -> Result<AyazName, AyazError> {
        let name = self.name(what)?;
        if self.vocabulary.basic_of(&name.text).is_some() {
            return Err(name
                .place
                .error(ayaz_message!(2024; "'{name}' comes with the language."; name)));
        }
        if name.text.starts_with(AyazAlphabet::begins_type) {
            return Ok(name);
        }
        let mut letters = name.text.chars();
        let first: String = letters.by_ref().take(1).flat_map(char::to_uppercase).collect();
        let big = format!("{first}{}", letters.as_str());
        Err(name.place.error(ayaz_message!(1035; "It starts with a big letter: {big}."; big)))
    }

    /// Goes one word further only if it is the right one.
    fn accept(&mut self, is_right: bool) -> bool {
        self.at += usize::from(is_right);
        is_right
    }

    /// Ends the sentence. Nothing may stand behind it, or somebody would believe that it counts.
    pub fn close(&self) -> Result<(), AyazError> {
        if self.now().kind == AyazTokenKind::End {
            return Ok(());
        }
        let message = ayaz_message!(1034; "The line ends here; {found} is too much.";
            found => self.describe());
        Err(self.now().place.error(message))
    }

    /// The word where it stands, as one names it in a mistake.
    pub fn describe(&self) -> AyazMessage {
        let token = self.now();
        match token.kind {
            AyazTokenKind::End => token.text.as_str().into(),
            AyazTokenKind::Text => "a text".into(),
            _ => format!("'{}'", token.text).into(),
        }
    }
}
