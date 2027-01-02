use crate::ayaz_sentence::AyazSentence;
use crate::{
    AyazAction, AyazBlock, AyazBranch, AyazCall, AyazCase, AyazEach, AyazName, AyazOn,
    AyazReference, AyazRepeat, AyazStart, AyazStatement,
};
use ayaz_lexer::{
    AyazError, AyazKeyword, AyazLine, AyazToken, AyazTokenKind, AyazVocabulary, ayaz_message,
};

/// The lines that come next, for whatever goes on in them, such as an `on` under its `await`.
type AyazRest<'a> = std::iter::Peekable<std::slice::Iter<'a, AyazBlock>>;

/// Reads what a script does: the lines of `work` and of `finally`.
///
/// A line that is wrong is told of, and the next one is read. What stands further to the right
/// below the wrong one is left out, because it only follows from it.
pub struct AyazStatementReader<'a, 'b> {
    /// How the words of the language are written here.
    vocabulary: &'a AyazVocabulary,
    /// Whether it is in `finally`. There nothing waits any more.
    is_last: bool,
    /// Whether it is inside of an `on` now.
    is_in_case: bool,
    /// Where the mistakes go.
    mistakes: &'b mut Vec<AyazError>,
}

impl<'a, 'b> AyazStatementReader<'a, 'b> {
    /// So many blocks may stand inside each other.
    const DEEPEST: usize = 20;

    /// Reads nothing yet. In `finally` it `is_last`.
    pub fn new(
        vocabulary: &'a AyazVocabulary,
        is_last: bool,
        mistakes: &'b mut Vec<AyazError>,
    ) -> Self {
        Self { vocabulary, is_last, is_in_case: false, mistakes }
    }

    /// Reads the whole part.
    pub fn read(mut self, part: &'a AyazBlock) -> Vec<AyazStatement> {
        let mut head = AyazSentence::new(&part.line, self.vocabulary);
        head.step();
        if let Err(mistake) = head.close() {
            self.mistakes.push(mistake);
        }
        self.read_inside(&part.line, &part.inside)
    }

    /// Reads what stands inside of a line, one step to the right of it.
    fn read_inside(&mut self, line: &AyazLine, inside: &'a [AyazBlock]) -> Vec<AyazStatement> {
        let mut all = Vec::new();
        let depth = line.depth + 1;
        let Some(first) = inside.first() else {
            let head = AyazSentence::new(line, self.vocabulary);
            self.mistakes.push(head.nothing_below(&line.first().text));
            return all;
        };
        if depth > Self::DEEPEST {
            let message = ayaz_message!(3048; "Here are more than 20 blocks, one inside the \
                other. Give a part of them a script of its own, and await it.");
            self.mistakes.push(first.line.first().place.error(message));
            return all;
        }
        let mut rest = inside.iter().peekable();
        while let Some(block) = rest.next() {
            let has_own_case =
                all.iter().any(|one: &AyazStatement| matches!(one.action, AyazAction::On(_)));
            match self.read_one(block, &mut rest, depth, has_own_case) {
                Ok(action) => {
                    all.push(AyazStatement { place: block.line.first().place.clone(), action });
                }
                Err(mistake) => {
                    self.mistakes.push(mistake);
                    while rest.next_if(|next| next.line.depth > depth).is_some() {}
                }
            }
        }
        all
    }

    /// Reads one line with all that belongs to it. It `has_own_case` when an `on` of this script
    /// stands above already.
    fn read_one(
        &mut self,
        block: &'a AyazBlock,
        rest: &mut AyazRest<'a>,
        depth: usize,
        has_own_case: bool,
    ) -> Result<AyazAction, AyazError> {
        use AyazKeyword::*;
        let mut sentence = AyazSentence::new(&block.line, self.vocabulary);
        sentence.stands_at(depth)?;
        let first = sentence.now();
        let keyword = first.keyword();
        if self.is_last {
            AyazAction::check_last(&sentence)?;
        }
        if let Some(Wait | Await | Task) = keyword {
            sentence.step();
        }
        match keyword {
            Some(Wait) => AyazAction::read_wait(sentence),
            Some(Await) => self.read_await(sentence, rest, depth),
            Some(Task) => {
                let start = AyazStart::read(&mut sentence, Task)?;
                sentence.close()?;
                Ok(AyazAction::Task(start))
            }
            Some(On) => self.read_own_case(block, rest, has_own_case),
            Some(If) => self.read_if(block),
            Some(Repeat) => self.read_repeat(block),
            Some(Each) => self.read_each(block),
            Some(Else) => Err(self.no_if(first)),
            _ => AyazAction::read_call(sentence),
        }
    }

    /// Behind `await` stands a command, a script that starts here, or a task that runs already.
    fn read_await(
        &mut self,
        mut sentence: AyazSentence<'a>,
        rest: &mut AyazRest<'a>,
        depth: usize,
    ) -> Result<AyazAction, AyazError> {
        use AyazKeyword::{Await, Within};
        let words = self.vocabulary;
        if sentence.now().is_word() && sentence.next().is_sign(".") {
            let call = AyazCall::read_order(&mut sentence)?;
            let within = if sentence.accept_keyword(Within) {
                Some(AyazReference::read_value(&mut sentence)?)
            } else {
                None
            };
            sentence.close()?;
            let on = self.read_cases(rest, depth + 1, Some(&call.name));
            return Ok(AyazAction::AwaitCall { call, within, on });
        }
        if AyazStart::is_there(&sentence) {
            let start = AyazStart::read(&mut sentence, Await)?;
            sentence.close()?;
            return Ok(AyazAction::AwaitScript {
                start,
                on: self.read_cases(rest, depth + 1, None),
            });
        }
        if sentence.now().kind != AyazTokenKind::Name {
            let wait = words.spelling_of(Await);
            return Err(sentence.error(ayaz_message!(3049; "Behind '{wait}' stands a command, a \
                script that starts here with its name, such as '{wait} Camera camera', or the \
                name of a task; not {found}."; wait, found => sentence.describe())));
        }
        let task = AyazAction::read_task(&mut sentence)?;
        Ok(AyazAction::AwaitTask { task, on: self.read_cases(rest, depth + 1, None) })
    }

    /// Reads every `on` that stands below an `await`, one step to the right.
    fn read_cases(
        &mut self,
        rest: &mut AyazRest<'a>,
        depth: usize,
        command: Option<&AyazName>,
    ) -> Vec<AyazOn> {
        let (mut all, mut known) = (Vec::new(), Vec::new());
        while let Some(block) = Self::next_case(rest, depth) {
            match self.read_case(block, command, &mut known) {
                Ok(case) => all.push(case),
                Err(mistake) => self.mistakes.push(mistake),
            }
        }
        all
    }

    /// The next block, if it is an `on` that stands so far to the right.
    fn next_case(rest: &mut AyazRest<'a>, depth: usize) -> Option<&'a AyazBlock> {
        rest.next_if(|next| next.is(AyazKeyword::On) && next.line.depth == depth)
    }

    /// Reads the `on` of the script itself. It stands in `finally`, and all of them together.
    fn read_own_case(
        &mut self,
        block: &'a AyazBlock,
        rest: &mut AyazRest<'a>,
        has_own_case: bool,
    ) -> Result<AyazAction, AyazError> {
        use AyazKeyword::{Await, Finally};
        let first = block.line.first();
        if !self.is_last {
            let [wait, last] = [Await, Finally].map(|word| self.vocabulary.spelling_of(word));
            return Err(first
                .place
                .error(ayaz_message!(3050; "'{name}' stands under '{wait}' and \
                the name of a script, or in '{last}'."; name = first.text, wait, last)));
        }
        if has_own_case {
            let message = ayaz_message!(3051; "All '{name}' stand together, one below the \
                other."; name = first.text);
            return Err(first.place.error(message));
        }
        let mut known = Vec::new();
        let mut all = vec![self.read_case(block, None, &mut known)?];
        while let Some(block) = Self::next_case(rest, block.line.depth) {
            match self.read_case(block, None, &mut known) {
                Ok(case) => all.push(case),
                Err(mistake) => self.mistakes.push(mistake),
            }
        }
        Ok(AyazAction::On(all))
    }

    /// One `on`, and what is done then.
    fn read_case(
        &mut self,
        block: &'a AyazBlock,
        command: Option<&AyazName>,
        known: &mut Vec<String>,
    ) -> Result<AyazOn, AyazError> {
        let mut sentence = AyazSentence::new(&block.line, self.vocabulary);
        if self.is_in_case {
            let on = &sentence.now().text;
            return Err(sentence
                .error(ayaz_message!(3052; "No '{on}' inside an '{on}'; that part \
                gets a script of its own."; on)));
        }
        sentence.step();
        let when = AyazCase::read(&mut sentence, command, known)?;
        self.is_in_case = true;
        let inside = self.read_inside(&block.line, &block.inside);
        self.is_in_case = false;
        Ok(AyazOn { place: block.line.first().place.clone(), when, inside })
    }

    /// Reads `if`, and every `else` that goes on with it. They all stand in one block, so it is cut
    /// in pieces at each `else`.
    fn read_if(&mut self, block: &'a AyazBlock) -> Result<AyazAction, AyazError> {
        let mut branches = Vec::new();
        let mut pieces = AyazBranch::cut(block);
        let first = pieces.next();
        let mut next = first;
        while let Some((line, inside)) = next {
            let mut sentence = AyazSentence::new(line, self.vocabulary);
            let is_else = sentence.accept_keyword(AyazKeyword::Else);
            if !sentence.accept_keyword(AyazKeyword::If) {
                AyazBranch::check_else(&sentence)?;
                let otherwise = self.read_inside(line, inside);
                return match pieces.next() {
                    Some((more, _)) if is_else => Err(self.no_if(more.first())),
                    _ => Ok(AyazAction::If(branches, otherwise)),
                };
            }
            let condition = AyazBranch::read_question(&mut sentence)?;
            next = pieces.next();
            let inside = if inside.is_empty() {
                let below = next.map(|(below, _)| below);
                self.mistakes.push(AyazBranch::nothing_done(line, below, self.vocabulary));
                Vec::new()
            } else {
                self.read_inside(line, inside)
            };
            branches.push(AyazBranch { place: line.first().place.clone(), condition, inside });
        }
        Ok(AyazAction::If(branches, Vec::new()))
    }

    /// An `else` that goes on with nothing.
    fn no_if(&self, first: &AyazToken) -> AyazError {
        let word = self.vocabulary.spelling_of(AyazKeyword::If);
        first
            .place
            .error(ayaz_message!(3053; "This '{name}' has no '{word}'."; name = first.text, word))
    }

    /// Reads `repeat`, what stands in it, and the question behind its `end`.
    fn read_repeat(&mut self, block: &'a AyazBlock) -> Result<AyazAction, AyazError> {
        let mut sentence = AyazSentence::new(&block.line, self.vocabulary);
        sentence.step();
        let mut own = AyazRepeat::read(&mut sentence)?;
        own.inside = self.read_inside(&block.line, &block.inside);
        if let Some(end) = &block.end {
            let mut sentence = AyazSentence::new(end, self.vocabulary);
            sentence.step();
            sentence.step();
            own.read_below(&mut sentence)?;
        }
        Ok(AyazAction::Repeat(Box::new(own)))
    }

    /// Reads `each`, and what is done for every one of them.
    fn read_each(&mut self, block: &'a AyazBlock) -> Result<AyazAction, AyazError> {
        let mut sentence = AyazSentence::new(&block.line, self.vocabulary);
        sentence.step();
        let (name, source) = AyazEach::read(&mut sentence, AyazKeyword::Each)?;
        sentence.close()?;
        let inside = self.read_inside(&block.line, &block.inside);
        Ok(AyazAction::Each(Box::new(AyazEach { name, source, inside })))
    }
}
