use crate::ayaz_sentence::AyazSentence;
use crate::ayaz_suggestion::AyazSuggestion;
use crate::ayaz_written_address::AyazWrittenAddress;
use crate::{
    AyazAddress, AyazBlock, AyazChoice, AyazConstant, AyazDefinition, AyazMeasure, AyazPage,
    AyazScript, AyazType, AyazUse,
};
use ayaz_lexer::{
    AyazError, AyazKeyword, AyazLexer, AyazLine, AyazMessage, AyazPlace, AyazToken, AyazVocabulary,
    ayaz_message,
};

/// Reads what is declared on a page, one block after the other, and gives each to the one who knows
/// it.
pub struct AyazPageReader<'a> {
    /// How the words of the language are written here, for the mistakes.
    vocabulary: &'a AyazVocabulary,
    /// The page that it fills.
    page: &'a mut AyazPage,
    /// Where the mistakes go.
    mistakes: &'a mut Vec<AyazError>,
}

impl<'a> AyazPageReader<'a> {
    /// Takes an empty page, of which only the file is known.
    pub fn new(
        vocabulary: &'a AyazVocabulary,
        page: &'a mut AyazPage,
        mistakes: &'a mut Vec<AyazError>,
    ) -> Self {
        Self { vocabulary, page, mistakes }
    }

    /// Fills the page. The answer is whether it is one: folders that cannot be a package hold none.
    pub fn read(&mut self, blocks: Vec<AyazBlock>) -> bool {
        let address = match AyazAddress::of_file(&self.page.file) {
            Ok(address) => address,
            Err(message) => {
                self.mistakes.push(self.error(message));
                return false;
            }
        };
        // The folders have said it already, so a mistake in the first line stops nobody.
        let first = blocks.first().map(|block| &block.line);
        let wrong = self.check_first(address.as_ref(), first).err();
        self.mistakes.extend(wrong);
        self.page.address = address;
        let count = usize::from(blocks.first().is_some_and(|first| first.is(AyazKeyword::Package)));
        // What stands below a line that is wrong is not told of: it only follows from it. A thing
        // has nothing below it, whether it is right or wrong.
        let mut is_wrong = false;
        let mut blocks = blocks.into_iter().skip(count).peekable();
        while let Some(block) = blocks.next() {
            if is_wrong && block.line.depth > 0 {
                continue;
            }
            let goes_on = |next: &AyazBlock| {
                let is_constant = block.is(AyazKeyword::Constant);
                is_constant && AyazConstant::goes_on(&block.line, &next.line, self.vocabulary)
            };
            let is_thing = block.is(AyazKeyword::Definition);
            let next = blocks.next_if(goes_on).map(|next| next.line);
            let result = self.read_block(block, next.as_ref());
            is_wrong = result.is_err() && !is_thing;
            self.mistakes.extend(result.err());
        }
        true
    }

    /// One declaration, with all that stands inside of it. The `next` line is there only when it
    /// belongs to it.
    fn read_block(&mut self, block: AyazBlock, next: Option<&AyazLine>) -> Result<(), AyazError> {
        use AyazKeyword::*;
        let page = &mut *self.page;
        let first = block.line.first();
        if block.line.depth > 0 {
            return Err(first.place.error(
                ayaz_message!(1025; "This line belongs to nothing. What \
                stands at the edge has no space in front, and here are {many}.";
                many = block.line.depth * AyazLexer::INDENT),
            ));
        }
        match first.keyword() {
            Some(Use) => {
                let here = page.address.as_ref();
                page.uses.push(AyazUse::read(&block.line, here, self.vocabulary)?);
            }
            Some(Type | Trait) => {
                AyazType::read(&block, self.vocabulary, self.mistakes, &mut page.types)?;
            }
            Some(Definition) => {
                AyazDefinition::read(&block.line, self.vocabulary, &mut page.definitions)?;
            }
            Some(Constant) => {
                page.constants.push(AyazConstant::read(&block.line, next, self.vocabulary)?);
            }
            Some(Measure) if block.line.tokens.get(1).is_some_and(|own| own.is_keyword(Many)) => {
                AyazChoice::read(&block, self.vocabulary, &mut page.choices)?;
            }
            Some(Measure) => AyazMeasure::read(&block, self.vocabulary, &mut page.measures)?,
            Some(Script) => {
                page.scripts.push(AyazScript::read(&block, self.vocabulary, self.mistakes)?);
            }
            _ => return Err(first.place.error(self.belongs_not_here(first))),
        }
        Ok(())
    }

    /// What to say about a line that begins no declaration.
    fn belongs_not_here(&self, first: &AyazToken) -> AyazMessage {
        use AyazKeyword::*;
        let write = |keyword| self.vocabulary.spelling_of(keyword);
        match first.keyword() {
            Some(Event | Function) => {
                return ayaz_message!(1026; "This belongs to nobody. It stands under a type or a \
                    trait, one step to the right.");
            }
            Some(Package) => return ayaz_message!(2013; "One file belongs to one package."),
            _ if first.is_word() && first.text == "module" => {
                return ayaz_message!(2014; "There is no module here; the folder says it, and the \
                    first line: {name} @castle.server.@town."; name = write(Package));
            }
            _ => {}
        }
        let known = [Use, Type, Trait, Definition, Constant, Measure, Script];
        ayaz_message!(1027; "A line starts with {words}, or with '{secret}' in front of them, not \
            with '{name}'.{near}"; words => self.vocabulary.one_of(&known),
            secret = write(Secret), name = first.text, near => AyazSuggestion::near(&first.text,
            known.map(write)))
    }

    /// The first line of a page says the same as its folders. So whoever reads only the page knows
    /// where it belongs, and whoever moves it to another folder is reminded.
    fn check_first(
        &self,
        address: Option<&AyazAddress>,
        first: Option<&AyazLine>,
    ) -> Result<(), AyazError> {
        let word = self.vocabulary.spelling_of(AyazKeyword::Package);
        let Some(address) = address else {
            return match first.map(AyazLine::first) {
                Some(token) if token.is_keyword(AyazKeyword::Package) => Err(token.place.error(
                    ayaz_message!(2015; "main.ayaz is outside of all packages, so it names none."),
                )),
                _ => Ok(()),
            };
        };
        let Some(line) = first else {
            return Err(self
                .error(ayaz_message!(2016; "The file is empty; it starts with '{word} \
                    {address}'."; word, address)));
        };
        let mut sentence = AyazSentence::new(line, self.vocabulary);
        if line.depth > 0 || !sentence.accept_keyword(AyazKeyword::Package) {
            let place = &line.first().place;
            return Err(place.error(ayaz_message!(2017; "A file starts with its package: {word} \
                {address}."; word, address)));
        }
        let place = &sentence.now().place;
        let written = AyazWrittenAddress::read(&mut sentence)?;
        sentence.close()?;
        if written.to_string() == address.to_string() {
            return Ok(());
        }
        Err(place.error(ayaz_message!(2018; "This file stands in the folder {folder}, so its \
            package is {address}."; folder = address.to_folder(), address)))
    }

    /// A mistake that is not in a line but in the file itself.
    fn error(&self, message: AyazMessage) -> AyazError {
        AyazPlace { file: self.page.file.as_str().into(), line: 1, column: 1, text: "".into() }
            .error(message)
    }
}
