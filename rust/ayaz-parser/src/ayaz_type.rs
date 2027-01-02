use crate::ayaz_sentence::AyazSentence;
use crate::{AyazBlock, AyazEvent, AyazFunction, AyazName};
use ayaz_lexer::{AyazError, AyazKeyword, AyazLine, AyazVocabulary, ayaz_message, ayaz_phrase};

/// A kind of thing: what one can say to it, and what can happen to it.
///
/// ```text
/// type Cat extend Animal     a cat is an animal
///    trait MouseHunter       and can do what every hunter of mice can do
///    event called            this can happen to it
///    fun purr()              and this one can say to it
/// end type
/// ```
///
/// A trait is written in the same way. It says what something can do, and not what it is: a cat and
/// an owl hunt mice, and still they are not of one kind.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AyazType {
    /// How it is called.
    pub name: AyazName,
    /// Whether only its own page may use it.
    pub is_secret: bool,
    /// Whether it is a trait.
    pub is_trait: bool,
    /// The one type that it is, too, and more. A trait has none.
    pub extends: Option<AyazName>,
    /// What it can do besides. A trait has none of its own.
    pub traits: Vec<AyazName>,
    /// What one can say to it.
    pub functions: Vec<AyazFunction>,
    /// What can happen to it.
    pub events: Vec<AyazEvent>,
}

impl AyazType {
    /// Reads the block, and puts it to the others. A line that is wrong is left out and told of in
    /// the `mistakes`. When the first line is wrong, nothing inside is read; but as soon as it has
    /// a name it is there.
    pub fn read(
        block: &AyazBlock,
        vocabulary: &AyazVocabulary,
        mistakes: &mut Vec<AyazError>,
        others: &mut Vec<Self>,
    ) -> Result<(), AyazError> {
        let mut own = Self::default();
        let head = own.read_line(&block.line, vocabulary);
        for inner in block.inside.iter().filter(|_| head.is_ok()) {
            if let Err(mistake) = own.read_inside(inner, vocabulary, mistakes) {
                mistakes.push(mistake);
            }
        }
        others.extend(Some(own).filter(|own| !own.name.text.is_empty()));
        head
    }

    /// The first line: `type Cat extend Animal`.
    fn read_line(&mut self, line: &AyazLine, words: &AyazVocabulary) -> Result<(), AyazError> {
        let mut sentence = AyazSentence::new(line, words);
        self.is_trait = sentence.now().is_keyword(AyazKeyword::Trait);
        self.is_secret = line.secret.is_some();
        let word = &sentence.now().text;
        sentence.step();
        self.name = sentence.big_name(&ayaz_phrase!("the name of the {word}"; word))?;
        if self.is_trait && sentence.now().is_keyword(AyazKeyword::Extend) {
            return Err(sentence
                .error(ayaz_message!(2025; "Only a type extends another; a trait stands alone.")));
        }
        if sentence.accept_keyword(AyazKeyword::Extend) {
            self.extends = Some(sentence.name("the name of a type")?);
        }
        sentence.close()
    }

    /// One line inside, with what belongs to it.
    fn read_inside(
        &mut self,
        block: &AyazBlock,
        vocabulary: &AyazVocabulary,
        mistakes: &mut Vec<AyazError>,
    ) -> Result<(), AyazError> {
        let sentence = AyazSentence::new(&block.line, vocabulary);
        sentence.stands_at(1)?;
        match sentence.now().keyword() {
            Some(AyazKeyword::Trait) => self.traits.push(self.read_trait(sentence)?),
            Some(AyazKeyword::Event) => {
                AyazEvent::read(&block.line, vocabulary, &mut self.events)?;
            }
            Some(AyazKeyword::Function) => {
                AyazFunction::read(block, vocabulary, mistakes, &mut self.functions)?;
            }
            _ => {
                let [function, event, more] =
                    [AyazKeyword::Function, AyazKeyword::Event, AyazKeyword::Trait]
                        .map(|keyword| vocabulary.spelling_of(keyword));
                return Err(sentence.error(
                    ayaz_message!(2026; "Under a type stands what it can do \
                    and what happens to it: '{function}', '{event}' or '{more}', not {found}.";
                    function, event, more, found => sentence.describe()),
                ));
            }
        }
        Ok(())
    }

    /// The line `trait MouseHunter` inside of a type.
    fn read_trait(&self, mut sentence: AyazSentence) -> Result<AyazName, AyazError> {
        if self.is_trait {
            let message =
                ayaz_message!(2027; "A trait has no trait of its own. The type lists all of them.");
            return Err(sentence.error(message));
        }
        sentence.step();
        let name = sentence.name("a trait")?;
        sentence.close()?;
        Ok(name)
    }
}
