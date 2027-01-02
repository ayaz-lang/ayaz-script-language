use crate::ayaz_sentence::AyazSentence;
use crate::{AyazBlock, AyazEvent, AyazName, AyazParameter, AyazReturn, AyazWhen};
use ayaz_lexer::{AyazError, AyazKeyword, AyazLine, AyazVocabulary, ayaz_message, ayaz_phrase};

/// What one can say to a thing: a command, such as `fun open()`, or a question, such as
/// `fun Bool is_open()`. The host does the work and knows the answer; here stands only that it can
/// be said.
///
/// It is no function of Rust and none of C#. The standard writes it `fun`, and a community may
/// write it in another way.
///
/// ```
/// use ayaz_lexer::{AyazBasic, AyazLexer, AyazVocabulary};
/// use ayaz_parser::{AyazParser, AyazReturn};
///
/// let source = "package @castle.@town\ntype Door\n   fun open()\n   fun Bool is_open()\nend type";
/// let (file, words) = ("castle/town/Door.ayaz", AyazVocabulary::standard());
/// let (lines, _) = AyazLexer::new(file, source, &words).read();
/// let (page, _) = AyazParser::new(file, &words).read(lines);
///
/// let door = &page.unwrap().types[0];
/// assert_eq!(door.functions[0].name.text, "open");
/// assert_eq!(door.functions[1].returns, AyazReturn::Basic(AyazBasic::Bool));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazFunction {
    /// How it is called.
    pub name: AyazName,
    /// What it gives back. A command gives nothing.
    pub returns: AyazReturn,
    /// What it takes, in the order in which it is given.
    pub takes: Vec<AyazParameter>,
    /// The command can be given only as long as this is so.
    pub when: Option<AyazWhen>,
    /// What the host may tell of while the command is carried out: a horse that drinks has `bent`
    /// first, and then it has `drank`.
    pub tells: Vec<AyazName>,
}

impl AyazFunction {
    /// Reads the block, and puts it to the others. What is wrong inside of it goes to the
    /// `mistakes`. When the first line is wrong there is no function, but a wrong `when` is only
    /// left out.
    pub fn read(
        block: &AyazBlock,
        vocabulary: &AyazVocabulary,
        mistakes: &mut Vec<AyazError>,
        others: &mut Vec<Self>,
    ) -> Result<(), AyazError> {
        let (mut function, when) = Self::read_line(&block.line, vocabulary)?;
        for inner in block.inside.iter().filter(|_| when.is_ok()) {
            match function.read_tell(&inner.line, vocabulary) {
                Ok(tell) => function.tells.push(tell),
                Err(mistake) => mistakes.push(mistake),
            }
        }
        others.push(function);
        when
    }

    /// The first line: `fun Bool is_near(Thing other)`. Also comes back whether its `when` is
    /// right.
    fn read_line(
        line: &AyazLine,
        vocabulary: &AyazVocabulary,
    ) -> Result<(Self, Result<(), AyazError>), AyazError> {
        let mut sentence = AyazSentence::new(line, vocabulary);
        sentence.step();
        let returns = AyazReturn::read(&mut sentence)?;
        let name = sentence.small_name(ayaz_phrase!("the name of the [fun:function]"))?;
        sentence.expect_sign("(")?;
        let mut takes = Vec::new();
        while !sentence.accept_sign(")") {
            if !takes.is_empty() {
                sentence.expect_sign(",")?;
            }
            takes.push(AyazParameter::read(&mut sentence, returns == AyazReturn::Nothing)?);
        }
        let word = vocabulary.spelling_of(AyazKeyword::When);
        if returns != AyazReturn::Nothing && sentence.now().is_keyword(AyazKeyword::When) {
            return Err(sentence.error(ayaz_message!(2009; "One may ask at any time. '{word}' \
                stands behind a command, which can be given only then, or behind an event, which \
                happens then."; word)));
        }
        let (when, mistake) = AyazWhen::or_none(AyazWhen::read(&mut sentence));
        Ok((Self { name, returns, takes, when, tells: Vec::new() }, mistake))
    }

    /// One line inside: `event bent`.
    fn read_tell(&self, line: &AyazLine, words: &AyazVocabulary) -> Result<AyazName, AyazError> {
        let mut sentence = AyazSentence::new(line, words);
        sentence.stands_at(2)?;
        let name = &self.name;
        if self.returns != AyazReturn::Nothing {
            return Err(sentence
                .error(ayaz_message!(2010; "'{name}' only answers; only a [fun:function] that \
                    does something tells of something on its way."; name)));
        }
        let [function, event, when] =
            [AyazKeyword::Function, AyazKeyword::Event, AyazKeyword::When]
                .map(|keyword| words.spelling_of(keyword));
        if !sentence.accept_keyword(AyazKeyword::Event) {
            return Err(sentence.error(
                ayaz_message!(2011; "In a '{function}' stands what it tells \
                of while it goes, such as '{event} opened', not {found}."; function, event,
                found => sentence.describe()),
            ));
        }
        let told = AyazEvent::read_name(&mut sentence)?;
        if sentence.now().is_keyword(AyazKeyword::When) {
            return Err(sentence.error(
                ayaz_message!(2012; "The one who does '{name}' tells of it, \
                so it follows from nothing else. With '{when}' it stands beside the '{function}', \
                not in it."; name, when, function),
            ));
        }
        sentence.close()?;
        Ok(told)
    }
}
