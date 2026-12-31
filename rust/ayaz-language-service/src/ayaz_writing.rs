use crate::ayaz_part::AyazPart;
use crate::{AyazLanguageService, AyazMeaningId, AyazProposal, AyazServicePage};
use ayaz_analyzer::AyazSymbolId;
use ayaz_lexer::{
    AyazAlphabet, AyazBasic, AyazKeyword, AyazLexer, AyazLine, AyazToken, AyazVocabulary,
};

/// A place on a page where somebody is just writing, and all that is known around it.
pub(crate) struct AyazWriting<'a> {
    /// Who knows the project.
    pub service: &'a AyazLanguageService,
    /// The page.
    pub here: &'a AyazServicePage,
    /// Its number in the model.
    pub page: usize,
    /// The line.
    pub line: usize,
    /// How many steps to the right one stands.
    pub depth: usize,
    /// What stands in front of the word that is being written. A `secret` is taken away, because
    /// behind it stands a declaration as it always does.
    pub head: Vec<AyazToken>,
    /// The same as it is written.
    pub text: &'a str,
    /// Whether that `secret` stood there.
    pub is_secret: bool,
    /// Whether the line begins with `end repeat`. It asks as `repeat` does.
    pub is_below: bool,
    /// The lines above.
    pub above: Vec<&'a AyazLine>,
    /// Those among them that are still open, from the outside to the inside.
    pub open: Vec<&'a AyazLine>,
    /// The declaration in which one is.
    pub top: Option<&'a AyazLine>,
    /// What the script takes, hands on and starts, if one is in a script.
    pub part: Option<&'a AyazPart>,
    /// The script itself.
    pub script: Option<AyazSymbolId>,
    /// The name behind `select`, if one is in a query.
    pub subject: Option<AyazMeaningId>,
    /// What was found.
    pub found: Vec<AyazProposal>,
}

/// The parts of a script, in the order in which they stand.
pub(crate) const SECTIONS: [AyazKeyword; 7] = [
    AyazKeyword::Intent,
    AyazKeyword::Trigger,
    AyazKeyword::Input,
    AyazKeyword::Work,
    AyazKeyword::Output,
    AyazKeyword::Finally,
    AyazKeyword::Ensure,
];

impl<'a> AyazWriting<'a> {
    /// Looks around. `text` is what stands in the line in front of the word that is being written,
    /// without the space at its left. When it cannot be read, nothing comes back.
    pub fn new(
        service: &'a AyazLanguageService,
        here: &'a AyazServicePage,
        at: (&'a str, usize),
        depth: usize,
        text: &'a str,
    ) -> Option<Self> {
        let page = here.number?;
        let words = &service.vocabulary;
        let secret = words.spelling_of(AyazKeyword::Secret);
        let rest = text.strip_prefix(secret).filter(|rest| depth == 0 && rest.starts_with(' '));
        let (is_secret, text) = (rest.is_some(), rest.unwrap_or(text).trim_start());
        let (head, is_below) = Self::read_head(at.0, text, words)?;
        let above: Vec<_> =
            here.lines().iter().take_while(|line| line.first().place.line < at.1).collect();
        let (top, open) = Self::blocks(&above);
        let mut own = Self {
            service,
            here,
            page,
            line: at.1,
            depth,
            head,
            text,
            is_secret,
            is_below,
            above,
            open,
            top,
            part: None,
            script: None,
            subject: None,
            found: Vec::new(),
        };
        own.look_around();
        Some(own)
    }

    /// The words of a line, and whether an `end` was taken away in front of a `repeat`.
    fn read_head(file: &str, text: &str, words: &AyazVocabulary) -> Option<(Vec<AyazToken>, bool)> {
        let (lines, wrong) = AyazLexer::new(file, text, words).read();
        if !wrong.is_empty() {
            return None;
        }
        let mut head = lines.into_iter().next().map(|line| line.tokens).unwrap_or_default();
        let ends = head.first().is_some_and(|first| first.is_keyword(AyazKeyword::End));
        let is_below = ends && head.get(1).is_some_and(|own| own.is_keyword(AyazKeyword::Repeat));
        if is_below {
            head.remove(0);
        }
        Some((head, is_below))
    }

    /// Finds out in which script or in which query one is.
    fn look_around(&mut self) {
        let Some(name) = self.top.and_then(|top| top.tokens.get(1)) else { return };
        match self.kind() {
            Some(AyazKeyword::Script) => {
                let spot = AyazLanguageService::spot_of(&name.place);
                self.part = self.service.parts.get(&spot);
                self.script = self.service.script_at(self.page, &name.text);
            }
            Some(AyazKeyword::Measure) => {
                let line = self.top.map_or(0, |top| top.first().place.line);
                let below =
                    self.here.lines().iter().skip_while(|own| own.first().place.line <= line);
                let mut inside = below.take_while(|own| own.depth > 0);
                let select = inside.find(|own| own.first().is_keyword(AyazKeyword::Select));
                let name = select.and_then(|select| select.tokens.get(1));
                let spot = name.map(|name| AyazLanguageService::spot_of(&name.place));
                self.subject = spot.and_then(|spot| self.service.declared.get(&spot)).copied();
            }
            _ => {}
        }
    }

    /// The declaration in which one is after these lines, and the blocks that are still open.
    fn blocks(above: &[&'a AyazLine]) -> (Option<&'a AyazLine>, Vec<&'a AyazLine>) {
        let (mut top, mut open) = (None, Vec::new());
        for (at, line) in above.iter().copied().enumerate() {
            let is_end = line.first().is_keyword(AyazKeyword::End);
            if line.depth == 0 && !is_end {
                top = Some(line);
                open.clear();
            }
            if is_end {
                let what = line.tokens.get(1).and_then(AyazToken::keyword);
                let is_it = |own: &&AyazLine| own.first().keyword() == what;
                if let Some(at) = open.iter().rposition(is_it).filter(|_| what.is_some()) {
                    open.truncate(at);
                }
            } else if Self::opens(line, above.get(at + 1).copied(), &open) {
                open.push(line);
            }
        }
        (top, open)
    }

    /// Whether a line opens a block, so that an `end` belongs to it.
    fn opens(line: &AyazLine, next: Option<&AyazLine>, open: &[&AyazLine]) -> bool {
        use AyazKeyword::*;
        let Some(first) = line.first().keyword() else { return false };
        let is_in = |keyword| open.iter().any(|own: &&AyazLine| own.first().is_keyword(keyword));
        match first {
            Script | On | If | Repeat | Each => true,
            Measure => match line.tokens.as_slice() {
                [_, many, ..] if many.is_keyword(Many) => true,
                [_, name] => !name.text.starts_with(AyazAlphabet::is_big),
                [_, _, from] => !from.is_keyword(From),
                _ => false,
            },
            Type | Trait => line.depth == 0,
            Function if line.depth == 1 && (is_in(Type) || is_in(Trait)) => {
                next.is_some_and(|next| {
                    let ends = next.first().is_keyword(End);
                    next.depth > 1 || ends && Self::second_is(next, Function)
                })
            }
            own => SECTIONS.contains(&own) && is_in(Script),
        }
    }

    /// Whether the second word of a line is this one.
    fn second_is(line: &AyazLine, keyword: AyazKeyword) -> bool {
        line.tokens.get(1).is_some_and(|own| own.is_keyword(keyword))
    }

    /// Whether one is in a measure that gives the things themselves.
    pub fn gives_many(&self) -> bool {
        self.top.is_some_and(|top| {
            top.first().is_keyword(AyazKeyword::Measure) && Self::second_is(top, AyazKeyword::Many)
        })
    }

    /// With which word the outermost block begins.
    pub fn kind(&self) -> Option<AyazKeyword> {
        self.open.first().and_then(|line| line.first().keyword())
    }

    /// In which part of a script one is.
    pub fn section(&self) -> Option<AyazKeyword> {
        let words = self.open.iter().rev().filter_map(|line| line.first().keyword());
        words.into_iter().find(|word| SECTIONS.contains(word))
    }

    /// Whether the line begins with this word.
    pub fn begins(&self, keyword: AyazKeyword) -> bool {
        self.head.first().is_some_and(|first| first.is_keyword(keyword))
    }

    /// Whether it begins with one of these.
    pub fn begins_with_one(&self, all: &[AyazKeyword]) -> bool {
        all.iter().any(|&keyword| self.begins(keyword))
    }

    /// Whether nothing but this word stands there.
    pub fn is_only(&self, keyword: AyazKeyword) -> bool {
        self.head.len() == 1 && self.begins(keyword)
    }

    /// Whether this word stands somewhere in the line.
    pub fn has(&self, keyword: AyazKeyword) -> bool {
        self.head.iter().any(|token| token.is_keyword(keyword))
    }

    /// Whether the word right in front is this one.
    pub fn is_behind(&self, keyword: AyazKeyword) -> bool {
        self.head.last().is_some_and(|last| last.is_keyword(keyword))
    }

    /// Whether the last thing in front is this sign.
    pub fn is_behind_sign(&self, sign: &str) -> bool {
        self.head.last().is_some_and(|last| last.is_sign(sign))
    }

    /// Whether a number of turns stands right in front: `two.turn`.
    pub fn is_behind_turn(&self) -> bool {
        let [.., dot, last] = self.head.as_slice() else { return false };
        dot.is_sign(".") && self.is_turn(last)
    }

    /// Whether this word counts turns.
    pub fn is_turn(&self, token: &AyazToken) -> bool {
        self.service.vocabulary.unit_of(&token.text) == Some(ayaz_lexer::AyazUnit::Turn)
    }

    /// How a word of the language is written here.
    pub fn word(&self, keyword: AyazKeyword) -> &'a str {
        self.service.vocabulary.spelling_of(keyword)
    }

    /// How a type of the language is written here.
    pub fn basic(&self, basic: AyazBasic) -> &'a str {
        self.service.vocabulary.spelling_of(basic)
    }

    /// Takes a text in the words of the standard, and writes it in the words of this language. So a
    /// whole script can be written here as it looks.
    pub fn in_own_words(&self, text: &str) -> String {
        let standard = AyazVocabulary::standard();
        let words = &self.service.vocabulary;
        let own = |word: &str| -> String {
            let keyword = standard.keyword_of(word).map(|own| words.spelling_of(own));
            let math = standard.math_of(word).map(|own| words.spelling_of(own));
            keyword.or(math).unwrap_or(word).to_string()
        };
        let (mut all, mut word) = (String::new(), String::new());
        for sign in text.chars() {
            if sign.is_ascii_lowercase() {
                word.push(sign);
            } else {
                all += &own(&std::mem::take(&mut word));
                all.push(sign);
            }
        }
        all + &own(&word)
    }
}
