use crate::AyazBlock;
use ayaz_lexer::{
    AyazAlphabet, AyazError, AyazKeyword, AyazLine, AyazMessage, AyazToken, AyazVocabulary,
    ayaz_message,
};

/// Finds where every block begins and where it ends.
///
/// It goes through the lines from the top to the bottom and remembers which blocks are open, one in
/// the other, as one stacks plates: only the uppermost can be taken away.
pub struct AyazBlockReader<'a> {
    /// How the words of the language are written here, for the mistakes.
    vocabulary: &'a AyazVocabulary,
    /// What is open now, from the outside to the inside.
    open: Vec<AyazBlock>,
    /// What stands at the edge of the page and is closed.
    done: Vec<AyazBlock>,
    /// The `end` that stands right above, if there is one.
    closed: Option<AyazLine>,
    /// The first mistake.
    mistake: Option<AyazError>,
}

impl<'a> AyazBlockReader<'a> {
    /// Begins with nothing open.
    pub fn new(vocabulary: &'a AyazVocabulary) -> Self {
        Self { vocabulary, open: Vec::new(), done: Vec::new(), closed: None, mistake: None }
    }

    /// Takes all lines and gives the tree, and the first mistake if there is one.
    pub fn read(mut self, lines: Vec<AyazLine>) -> (Vec<AyazBlock>, Option<AyazError>) {
        let bottom = lines.last().map(|last| last.end.place.clone());
        let mut lines = lines.into_iter().peekable();
        while let Some(line) = lines.next() {
            if line.first().is_keyword(AyazKeyword::End) {
                self.closed = Some(line.clone());
                self.close(line);
            } else {
                self.check_closed(&line);
                self.add(line, lines.peek());
            }
        }
        if let (Some(top), Some(bottom)) = (self.open.last(), bottom) {
            let message = self.still_open(top);
            self.note(bottom.error(message));
        }
        while !self.open.is_empty() {
            self.take_off();
        }
        (self.done, self.mistake)
    }

    /// Only the first mistake is news.
    fn note(&mut self, mistake: AyazError) {
        self.mistake.get_or_insert(mistake);
    }

    /// The uppermost block is over. It goes to where it belongs: into the one below it, or to the
    /// edge of the page.
    fn take_off(&mut self) {
        let Some(block) = self.open.pop() else { return };
        match self.open.last_mut() {
            Some(outer) => outer.inside.push(block),
            None => self.done.push(block),
        }
    }

    /// What is closed is closed, however far to the right the next line stands.
    fn check_closed(&mut self, line: &AyazLine) {
        let Some(closed) = self.closed.take().filter(|end| line.depth > end.depth) else { return };
        let end = self.vocabulary.spelling_of(AyazKeyword::End);
        let kind = closed.tokens.get(1).map(|name| name.text.as_str()).unwrap_or_default();
        self.note(line.first().place.error(
            ayaz_message!(1015; "The '{kind}' above has ended, so \
            this line is inside of nothing. Put it above the '{end}', or further to the left.";
            kind, end),
        ));
    }

    /// A line that is no end. It opens a block, or it stands for itself. The `next` line tells
    /// whether there is something inside.
    fn add(&mut self, line: AyazLine, next: Option<&AyazLine>) {
        while let Some(top) = self.open.last().filter(|top| Self::is_outside(&line, top)) {
            let message = self.still_open(top);
            self.note(line.first().place.error(message));
            self.take_off();
        }
        if self.is_lonely_do(&line) {
            self.note(line.first().place.error(self.belongs_to_query()));
        }
        let is_block = self.is_block(&line, next);
        self.open.push(AyazBlock { line, inside: Vec::new(), end: None });
        if !is_block {
            self.take_off();
        }
    }

    /// Whether a line stands so far to the left that it cannot be inside. An `else` stands under
    /// its `if` and goes on with it.
    fn is_outside(line: &AyazLine, top: &AyazBlock) -> bool {
        let goes_on = top.is(AyazKeyword::If) && line.first().is_keyword(AyazKeyword::Else);
        line.depth < top.line.depth || line.depth == top.line.depth && !goes_on
    }

    /// Whether this line opens a block, so that an `end` has to come.
    ///
    /// Every part of a script does, and so do `script`, `if`, `repeat`, `each` and `on`. The
    /// others do only when there is something inside: a type with nothing in it is one line, and
    /// nobody has to close it.
    fn is_block(&self, line: &AyazLine, next: Option<&AyazLine>) -> bool {
        use AyazKeyword::*;
        let is_open = |keyword| self.open.iter().any(|block| block.is(keyword));
        let has_more = next.is_some_and(|next| next.depth > line.depth);
        let next_end = next.filter(|next| next.first().is_keyword(End));
        match line.first().keyword() {
            Some(Script | On | If | Repeat | Each) => true,
            Some(Intent | Input | Inject | Trigger | Work | Output | Finally | Ensure) => {
                is_open(Script)
            }
            Some(Measure) => Self::is_query(line),
            Some(Type | Trait) => line.depth == 0 && (has_more || next_end.is_some()),
            Some(Function) => {
                let is_closed = next_end.is_some_and(|end| Self::closes(end, Function));
                line.depth == 1 && (has_more || is_closed) && (is_open(Type) || is_open(Trait))
            }
            _ => false,
        }
    }

    /// A measure is a block when it is a query. A calculation, `measure Number sum from a + b`, is
    /// one line and has nothing below it.
    fn is_query(line: &AyazLine) -> bool {
        match line.tokens.as_slice() {
            // It gives the things themselves: `measure many Wolf strongest_wolf`.
            [_, many, ..] if many.is_keyword(AyazKeyword::Many) => true,
            // Without its type it is a mistake, but one still sees what it was to be.
            [_, name] => !name.text.starts_with(AyazAlphabet::is_big),
            [_, _, name] => !name.is_keyword(AyazKeyword::From),
            _ => false,
        }
    }

    /// Whether this `end` says that it closes such a block.
    fn closes(end: &AyazLine, keyword: AyazKeyword) -> bool {
        end.tokens.get(1).is_some_and(|name| name.is_keyword(keyword))
    }

    /// An `end`. If it is wrong, it still closes what it names, and all that is open in there.
    fn close(&mut self, line: AyazLine) {
        if let Err(mistake) = self.check_end(&line) {
            self.note(mistake);
        }
        let name = line.tokens.get(1).filter(|name| name.is_word());
        let is_it = |block: &AyazBlock| name.is_some_and(|name| Self::is_named(block, name));
        let Some(at) = self.open.iter().rposition(is_it) else { return };
        while self.open.len() > at + 1 {
            self.take_off();
        }
        if let Some(top) = self.open.last_mut() {
            top.end = Some(line);
        }
        self.take_off();
    }

    /// Whether the block begins with the word that stands behind the `end`.
    fn is_named(block: &AyazBlock, name: &AyazToken) -> bool {
        name.is_word() && block.line.first().text == name.text
    }

    /// Whether the `end` closes the uppermost block, stands under it, and says nothing more.
    fn check_end(&self, line: &AyazLine) -> Result<(), AyazError> {
        let first = line.first();
        let name = line.tokens.get(1).unwrap_or(&line.end);
        let is_query_open = self.open.iter().any(|block| block.is(AyazKeyword::Measure));
        if name.is_keyword(AyazKeyword::Measure) && !is_query_open {
            let message = ayaz_message!(4003; "No query is open here. A calculation is one line \
                and has no end.");
            return Err(name.place.error(message));
        }
        let Some(top) = self.open.last() else {
            return Err(first
                .place
                .error(ayaz_message!(1016; "Nothing is open here that could end.")));
        };
        let (end, kind) = (&first.text, &top.line.first().text);
        let from = top.line.first().place.line;
        if name == &line.end {
            return Err(first
                .place
                .error(ayaz_message!(1017; "Say what ends here: {end} {kind}."; end, kind)));
        }
        if !Self::is_named(top, name) {
            return Err(name.place.error(self.wrong_name(top, name)));
        }
        self.check_behind(line, top)?;
        if line.depth != top.line.depth {
            return Err(first
                .place
                .error(ayaz_message!(1018; "'{end} {kind}' stands right under \
                its '{kind}' from line {from}."; end, kind, from)));
        }
        use AyazKeyword::{Function, Trait, Type};
        if top.inside.is_empty() && [Type, Trait, Function].iter().any(|&keyword| top.is(keyword)) {
            return Err(first.place.error(
                ayaz_message!(1019; "Nothing stands in this {kind}, so there is nothing to \
                    end."; kind),
            ));
        }
        Ok(())
    }

    /// Behind `end` and its name stands nothing. Only a `repeat` may ask there whether it is over.
    fn check_behind(&self, line: &AyazLine, top: &AyazBlock) -> Result<(), AyazError> {
        let Some(more) = line.tokens.get(2) else { return Ok(()) };
        let (end, kind) = (&line.first().text, &top.line.first().text);
        if !top.is(AyazKeyword::Repeat) {
            return Err(more
                .place
                .error(ayaz_message!(1020; "Nothing stands behind '{end} {kind}'."; end, kind)));
        }
        if more.is_keyword(AyazKeyword::Until) {
            return Ok(());
        }
        let until = self.vocabulary.spelling_of(AyazKeyword::Until);
        Err(more.place.error(ayaz_message!(1021; "Behind '{end} {kind}' stands nothing, or \
            '{until}' and a question: {end} {kind} {until} door.is_open()"; end, kind, until)))
    }

    /// The `end` names another block than the uppermost. Either that one is open further outside,
    /// and something was forgotten, or it is not open at all.
    fn wrong_name(&self, top: &AyazBlock, name: &AyazToken) -> AyazMessage {
        if self.open.iter().any(|block| Self::is_named(block, name)) {
            return self.still_open(top);
        }
        let end = self.vocabulary.spelling_of(AyazKeyword::End);
        let first = top.line.first();
        ayaz_message!(1022; "Here ends the '{kind}' from line {line}, not '{name}'. Write '{end} \
            {kind}'."; kind = first.text, line = first.place.line, name = name.text, end)
    }

    /// Something else begins or ends, and this one has no end yet.
    fn still_open(&self, top: &AyazBlock) -> AyazMessage {
        let end = self.vocabulary.spelling_of(AyazKeyword::End);
        let first = top.line.first();
        ayaz_message!(1023; "The '{kind}' from line {line} is still open. When it is done, write \
            '{end} {kind}'."; kind = first.text, line = first.place.line, end)
    }

    /// Whether somebody writes `do` where a script says what it does, as other languages have it.
    fn is_lonely_do(&self, line: &AyazLine) -> bool {
        let is_in_script = self.open.last().is_some_and(|top| top.is(AyazKeyword::Script));
        is_in_script && line.first().is_keyword(AyazKeyword::Do) && line.tokens.len() == 1
    }

    /// What to say about such a `do`.
    fn belongs_to_query(&self) -> AyazMessage {
        let [work, end, calculate] = [AyazKeyword::Work, AyazKeyword::End, AyazKeyword::Do]
            .map(|keyword| self.vocabulary.spelling_of(keyword));
        ayaz_message!(1024; "What a script does stands in '{work}', and below it '{end} {work}'. \
            '{calculate}' belongs to a query."; work, end, calculate)
    }
}
