use crate::ayaz_condition_reader::AyazConditionReader;
use crate::ayaz_sentence::AyazSentence;
use crate::ayaz_statement_reader::AyazStatementReader;
use crate::{
    AyazAbout, AyazBlock, AyazCall, AyazCondition, AyazConditionPlace, AyazConstant, AyazInput,
    AyazOutput, AyazReference, AyazScript,
};
use ayaz_lexer::{AyazError, AyazKeyword, AyazMessage, AyazVocabulary, ayaz_message, ayaz_phrase};

/// Reads the parts of a script, one after the other.
///
/// Each part is read for itself. So a mistake in the `trigger` does not hide one in the `work`, and
/// whoever writes sees both.
pub struct AyazScriptReader<'a, 'b> {
    /// How the words of the language are written here.
    vocabulary: &'a AyazVocabulary,
    /// The parts that are not read yet.
    parts: std::iter::Peekable<std::slice::Iter<'a, AyazBlock>>,
    /// Where the mistakes go.
    mistakes: &'b mut Vec<AyazError>,
}

impl<'a, 'b> AyazScriptReader<'a, 'b> {
    /// Takes the whole script.
    pub fn new(
        block: &'a AyazBlock,
        vocabulary: &'a AyazVocabulary,
        mistakes: &'b mut Vec<AyazError>,
    ) -> Self {
        Self { vocabulary, parts: block.inside.iter().peekable(), mistakes }
    }

    /// Fills the script with all that stands in it. When the parts are mixed up, it stops there:
    /// nobody knows what the rest was to be.
    pub fn read(mut self, own: &mut AyazScript) {
        if let Err(mistake) = self.read_parts(own) {
            self.mistakes.push(mistake);
        }
    }

    /// The parts, in the only order that there is.
    fn read_parts(&mut self, own: &mut AyazScript) -> Result<(), AyazError> {
        use AyazKeyword::*;
        if let Some(part) = self.part(Intent)? {
            own.intent = self.read_lines(part, AyazConstant::read_text);
        }
        self.check_no_trigger()?;
        let trigger = self.part(Trigger)?;
        if let Some(part) = trigger {
            let read = self.read_trigger(part);
            if let Some((condition, about)) = self.keep(read) {
                (own.trigger, own.about) = (Some(condition), about);
            }
        }
        if let Some(part) = self.part(Input)? {
            if trigger.is_some() {
                self.mistakes.push(Self::no_input(part));
            }
            own.inputs = self.read_lines(part, AyazInput::read);
        }
        self.check_no_inject()?;
        let Some(part) = self.part(Work)? else {
            return Err(self.no_work(own));
        };
        own.work = AyazStatementReader::new(self.vocabulary, false, self.mistakes).read(part);
        if let Some(part) = self.part(Output)? {
            own.outputs = self.read_lines(part, AyazOutput::read);
        }
        if let Some(part) = self.part(Finally)? {
            own.finally = AyazStatementReader::new(self.vocabulary, true, self.mistakes).read(part);
        }
        if let Some(part) = self.part(Ensure)? {
            self.read_ensure(part, own);
        }
        match self.parts.peek().copied() {
            Some(more) => Err(self.not_here(more)),
            None => Ok(()),
        }
    }

    /// Whoever wakes up by himself is given nothing.
    fn no_input(part: &AyazBlock) -> AyazError {
        let input = part.line.first();
        input.place.error(ayaz_message!(3027; "A script that wakes up by itself has no '{name}'; \
            nobody is there to give it."; name = input.text))
    }

    /// A script that does nothing is none.
    fn no_work(&mut self, own: &AyazScript) -> AyazError {
        let place = self.parts.peek().map_or(&own.name.place, |next| &next.line.first().place);
        place.error(ayaz_message!(3028; "'{name}' needs a '{work}' here. {order}";
            name = own.name, work = self.vocabulary.spelling_of(AyazKeyword::Work),
            order => self.the_order()))
    }

    /// The next part, if it begins with this word.
    fn part(&mut self, keyword: AyazKeyword) -> Result<Option<&'a AyazBlock>, AyazError> {
        let Some(part) = self.parts.next_if(|next| next.is(keyword)) else { return Ok(None) };
        let first = part.line.first();
        if part.line.depth != 1 {
            let script = self.vocabulary.spelling_of(AyazKeyword::Script);
            return Err(first
                .place
                .error(ayaz_message!(3029; "'{name}' stands one step to the right of \
                    '{script}'."; name = first.text, script)));
        }
        Ok(Some(part))
    }

    /// Takes what was read, and otherwise writes the mistake down and goes on.
    fn keep<T>(&mut self, read: Result<T, AyazError>) -> Option<T> {
        read.map_err(|mistake| self.mistakes.push(mistake)).ok()
    }

    /// A part whose lines all look the same. A wrong one is told of, and the next one is read.
    fn read_lines<T>(
        &mut self,
        part: &'a AyazBlock,
        read: impl Fn(AyazSentence<'a>) -> Result<T, AyazError>,
    ) -> Vec<T> {
        if self.check_head(part).is_none() {
            return Vec::new();
        }
        let mut all = Vec::new();
        for block in &part.inside {
            let sentence = AyazSentence::new(&block.line, self.vocabulary);
            let line = sentence.stands_at(2).and_then(|()| read(sentence));
            all.extend(self.keep(line));
        }
        all
    }

    /// Behind the word that begins a part stands nothing, and below it stands something.
    fn check_head(&mut self, part: &AyazBlock) -> Option<()> {
        let mut sentence = AyazSentence::new(&part.line, self.vocabulary);
        sentence.step();
        let is_right = sentence.close().and_then(|()| {
            if part.inside.is_empty() {
                return Err(sentence.nothing_below(&part.line.first().text));
            }
            Ok(())
        });
        self.keep(is_right)
    }

    /// What wakes the script up. It is one condition, however long.
    fn read_trigger(
        &self,
        part: &AyazBlock,
    ) -> Result<(AyazCondition, Option<AyazAbout>), AyazError> {
        use AyazKeyword::{And, End, Or};
        let mut sentence = AyazSentence::new(&part.line, self.vocabulary);
        let word = &sentence.now().text;
        sentence.step();
        if sentence.close().is_err() {
            let end = self.vocabulary.spelling_of(End);
            return Err(sentence
                .error(ayaz_message!(3030; "What wakes the script up stands in the \
                next line, one step to the right, and below it '{end} {word}'."; end, word)));
        }
        let Some(first) = part.inside.first() else { return Err(sentence.nothing_below(word)) };
        let mut sentence = AyazSentence::new(&first.line, self.vocabulary);
        sentence.stands_at(2)?;
        AyazAbout::check_no_type(&sentence)?;
        let (condition, about) = if AyazAbout::is_there(&sentence) {
            AyazAbout::read(&mut sentence).map(|(condition, about)| (condition, Some(about)))?
        } else {
            let place = AyazConditionPlace::Script;
            (AyazConditionReader::new(&mut sentence, place).read()?, None)
        };
        sentence.close()?;
        if let Some(more) = part.inside.get(1) {
            let [and, or] = [And, Or].map(|join| self.vocabulary.spelling_of(join));
            return Err(more
                .line
                .first()
                .place
                .error(ayaz_message!(3031; "In '{word}' stands one \
                condition, in one line. Join them with '{and}' or '{or}'."; word, and, or)));
        }
        Ok((condition, about))
    }

    /// What is surely done, and how long everything may take.
    fn read_ensure(&mut self, part: &'a AyazBlock, own: &mut AyazScript) {
        if self.check_head(part).is_none() {
            return;
        }
        for block in &part.inside {
            let line = self.read_promise(block, own);
            self.keep(line);
        }
    }

    /// One line of `ensure`: `within one_minute`, or `promise gate.close()`.
    fn read_promise(&self, block: &AyazBlock, own: &mut AyazScript) -> Result<(), AyazError> {
        let mut sentence = AyazSentence::new(&block.line, self.vocabulary);
        sentence.stands_at(2)?;
        let [ensure, promise, within] =
            [AyazKeyword::Ensure, AyazKeyword::Promise, AyazKeyword::Within]
                .map(|word| self.vocabulary.spelling_of(word));
        if sentence.now().is_keyword(AyazKeyword::Within) {
            if own.within.is_some() {
                let message =
                    ayaz_message!(3032; "How long the script may take stands here twice.");
                return Err(sentence.error(message));
            }
            if !own.promises.is_empty() {
                let message = ayaz_message!(3033; "'{within}' stands above every '{promise}'.";
                    within, promise);
                return Err(sentence.error(message));
            }
            sentence.step();
            own.within = Some(AyazReference::read_value(&mut sentence)?);
            return sentence.close();
        }
        if !sentence.accept_keyword(AyazKeyword::Promise) {
            return Err(sentence.error(ayaz_message!(3034; "A line of '{ensure}' starts with \
                '{promise}' and says what was done, or with '{within}' and says how long the \
                script may take."; ensure, promise, within)));
        }
        own.promises.push(AyazCall::read_order(&mut sentence)?);
        sentence.close()
    }

    /// Words that stand in other languages, or in a query, where here a `trigger` stands.
    fn check_no_trigger(&mut self) -> Result<(), AyazError> {
        let Some(next) = self.parts.peek().copied() else { return Ok(()) };
        let first = next.line.first();
        let words = self.vocabulary;
        let trigger = words.spelling_of(AyazKeyword::Trigger);
        if first.is_keyword(AyazKeyword::Limit) {
            let not = words.spelling_of(AyazKeyword::Not);
            return Err(first.place.error(ayaz_message!(3035; "'{name}' belongs to a query. \
                Whether it was done already, the host knows; ask it in '{trigger}', such as \
                '{not} gate.is_open()'."; name = first.text, trigger, not)));
        }
        if first.is_word_of("after") {
            let failed = words.spelling_of(AyazKeyword::Failed);
            return Err(first.place.error(ayaz_message!(3036; "What wakes a script stands in \
                '{trigger}', also the end of another one, such as 'WolfNight {failed}'.";
                trigger, failed)));
        }
        Ok(())
    }

    /// `inject` is no part yet, and what stood above `work` cannot come once more.
    fn check_no_inject(&mut self) -> Result<(), AyazError> {
        use AyazKeyword::{Await, Inject, Intent, Task, Trigger, Work};
        let Some(next) = self.parts.peek().copied() else { return Ok(()) };
        if next.is(Inject) {
            let [inject, work, task, wait] =
                [Inject, Work, Task, Await].map(|word| self.vocabulary.spelling_of(word));
            return Err(next.line.first().place.error(
                ayaz_message!(3037; "'{inject}' is kept for \
                what a script is given from outside, and means nothing yet. What a script starts \
                itself stands in '{work}', where it begins: '{task} Camera camera' runs beside \
                it, '{wait} Camera camera' until it is over."; inject, work, task, wait),
            ));
        }
        if next.is(Intent) || next.is(Trigger) {
            return Err(self.not_here(next));
        }
        Ok(())
    }

    /// A part stands in the wrong place, or it is none at all.
    fn not_here(&self, block: &AyazBlock) -> AyazError {
        let first = block.line.first();
        first.place.error(ayaz_message!(3038; "'{name}' does not stand here. {order}";
            name = first.text, order => self.the_order()))
    }

    /// How the parts follow each other, for whoever has mixed them up.
    fn the_order(&self) -> AyazMessage {
        use AyazKeyword::*;
        let parts = [Intent, Trigger, Input, Work, Output, Finally, Ensure];
        let parts = parts.map(|part| self.vocabulary.spelling_of(part));
        ayaz_phrase!("The order is {name}."; name = parts.join(", "))
    }
}
