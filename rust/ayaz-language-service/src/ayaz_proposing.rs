use crate::ayaz_writing::AyazWriting;
use crate::{AyazLanguageService, AyazMeaningKind, AyazProposal};
use ayaz_analyzer::AyazOfferKind;
use ayaz_lexer::{AyazAlphabet, AyazBasic, AyazKeyword, AyazLexer, AyazMath};

/// What may be written at a place.
impl AyazLanguageService {
    /// What may be written there, and in which column the word begins that it takes the place of.
    ///
    /// ```
    /// use ayaz_language_service::AyazLanguageService;
    /// use ayaz_lexer::AyazVocabulary;
    ///
    /// let page = "package @a.@b\ntype Door\n   fun open()\nend type\ndef Door gate\n\
    ///             script LetIn\n   work\n      gate.";
    /// let service = AyazLanguageService::new([("a/b/A.ayaz", page)], &AyazVocabulary::standard());
    /// let (_, proposals) = service.propose("a/b/A.ayaz", 8, 12);
    /// assert_eq!(proposals[0].text, "open()");
    /// ```
    pub fn propose(&self, file: &str, line: usize, column: usize) -> (usize, Vec<AyazProposal>) {
        let page = self.pages.get(file);
        let text = page.and_then(|page| page.texts.get(line.checked_sub(1)?));
        let (Some(page), Some(text)) = (page, text) else { return (column, Vec::new()) };
        let before = Self::front(text, column - 1);
        let is_name = |sign: char| AyazAlphabet::is_inside(sign) || sign == '_';
        let head = before.trim_end_matches(is_name);
        let is_text = head.matches('"').count() % 2 == 1;
        if is_text || Self::without_comment(before) != before {
            return (column, Vec::new());
        }
        let start = head.encode_utf16().count() + 1;
        let (space, text) = (before.len() - before.trim_start().len(), head.trim_start());
        if page.lines().is_empty() {
            return (
                start,
                self.first_line(file).into_iter().filter(|_| text.is_empty()).collect(),
            );
        }
        let depth = space / AyazLexer::INDENT;
        let Some(writing) = AyazWriting::new(self, page, (file, line), depth, text) else {
            return (start, Vec::new());
        };
        writing.propose(start)
    }

    /// The front of a line, so many places long, counted as editors count them.
    fn front(text: &str, count: usize) -> &str {
        let mut far = 0;
        for (at, sign) in text.char_indices() {
            far += sign.len_utf16();
            if far > count {
                return text.split_at_checked(at).map_or(text, |(front, _)| front);
            }
        }
        text
    }

    /// An empty page begins with its package.
    fn first_line(&self, file: &str) -> Option<AyazProposal> {
        let address = ayaz_parser::AyazAddress::of_file(file).ok()??.to_string();
        let package = self.vocabulary.spelling_of(AyazKeyword::Package);
        Some(AyazProposal {
            label: package.to_string(),
            text: format!("{package} {address}\n\n$0"),
            kind: AyazMeaningKind::Keyword,
            detail: address,
            needs: None,
        })
    }
}

impl AyazWriting<'_> {
    /// Finds out what may stand here. `start` is the column where the word begins.
    fn propose(mut self, start: usize) -> (usize, Vec<AyazProposal>) {
        use AyazKeyword::*;
        if self.depth == 0 && self.begins_with_one(&[Use, Package]) {
            return self.propose_address(start);
        }
        if self.is_behind_sign(".") {
            self.propose_behind_dot();
        } else if let Some(bracket) = self.open_bracket() {
            self.propose_given(bracket);
        } else if self.head.is_empty() {
            self.propose_line();
        } else if self.depth == 0 && self.begins_with_one(&[Measure, Constant, Definition, Type]) {
            self.propose_declaration();
        } else if self.depth == 1 && self.begins(Trait) {
            self.names(&|own, id| own.is(id, &[AyazMeaningKind::Trait]));
        } else if self.begins_with_one(&[Function, Event]) {
            self.propose_offer();
        } else {
            self.propose_in_block();
        }
        (start, self.found)
    }

    /// Further to the right in `def`, `const`, `measure` and `type`.
    fn propose_declaration(&mut self) {
        use AyazBasic::{Bool, Number, Text, Time};
        use AyazKeyword::*;
        let is_type = |own: &Self, id| own.is(id, &[AyazMeaningKind::Type]);
        let with_language = "comes with the language";
        match self.head.len() {
            1 if self.begins(Definition) => self.names(&is_type),
            1 if self.begins(Constant) => self.basics(&[Number, Time, Text], with_language),
            1 if self.begins(Measure) => {
                self.basics(&[Number, Time, Bool], with_language);
                self.key(Many, "gives the things themselves");
            }
            count if self.begins(Measure) && self.has(Many) => {
                if count == 2 {
                    self.types(&[]);
                }
            }
            2 if self.begins(Type) => self.key(Extend, ""),
            _ if self.begins(Type) && self.is_behind(Extend) => self.names(&is_type),
            3 if self.begins(Measure) => {
                self.key(From, "a calculation, or a question that gives a number");
            }
            count @ 4.. if self.begins(Measure) => {
                if count == 4 {
                    self.math(AyazMath::Mod, "what is left over: mod(cakes, guests)");
                    self.math(AyazMath::Min, "the smallest");
                    self.math(AyazMath::Max, "the biggest");
                }
                self.names(&|own, id| {
                    own.is_thing(id) || matches!(own.value_of(id), Some(Number | Time))
                });
            }
            _ => {}
        }
    }

    /// Something that can be calculated, with room for what is given.
    fn math(&mut self, math: AyazMath, detail: &str) {
        let word = self.service.vocabulary.spelling_of(math);
        self.add(word, format!("{word}($0)"), AyazMeaningKind::Math, detail);
    }

    /// Further to the right in `fun` and `event`.
    fn propose_offer(&mut self) {
        use AyazBasic::{Any, Bool, Number, Text, Time};
        use AyazKeyword::*;
        let is_event = self.begins(Event);
        if self.has(When) {
            self.propose_when(is_event);
        } else if is_event && self.head.len() > 1 {
            self.key(When, "what it follows from");
        } else if !is_event && self.is_behind_sign(")") {
            self.key(When, "the command can be given only then");
        } else if self.is_behind(Many) {
            self.types(&[]);
        } else if !is_event && self.head.iter().any(|token| token.is_sign("(")) {
            if self.is_behind_sign("(") || self.is_behind_sign(",") {
                self.types(&[Any]);
                self.basics(&[Number, Time, Text], "comes with the language");
            }
        } else if self.is_only(Function) {
            self.basics(&[Bool, Number, Time], "gives it back");
            self.key(Many, "gives back many of a type");
        }
    }

    /// Behind `when` a type speaks of itself.
    fn propose_when(&mut self, is_event: bool) {
        use AyazKeyword::*;
        self.key(Not, "");
        self.joins();
        if is_event {
            [Flawless, Flawed, Failed].into_iter().for_each(|result| self.key(result, ""));
        }
        let name = self.top.and_then(|top| top.tokens.get(1));
        let own = name.and_then(|name| self.service.type_at(self.page, &name.text));
        if let Some(own) = own {
            self.offers(own, &|own, id| {
                let offer = own.service.model.offer(id);
                offer.is_some_and(|offer| match offer.kind {
                    AyazOfferKind::Question(_) => offer.takes.is_empty(),
                    AyazOfferKind::Order => is_event,
                    AyazOfferKind::Many(_) | AyazOfferKind::Event => false,
                })
            });
        }
        self.names(&|own, id| {
            let is_right = |value| matches!(value, AyazBasic::Number | AyazBasic::Time);
            own.is(id, &[AyazMeaningKind::Constant]) && own.value_of(id).is_some_and(is_right)
        });
    }
}
