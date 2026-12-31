use crate::ayaz_writing::AyazWriting;
use crate::{AyazMeaningId, AyazMeaningKind, AyazMeant, AyazProposal};
use ayaz_analyzer::{AyazOfferId, AyazOfferKind, AyazSymbolId, AyazValueType};
use ayaz_lexer::{AyazBasic, AyazKeyword, AyazUnit};

/// Puts proposals into the list, and asks what fits.
impl<'a> AyazWriting<'a> {
    /// One proposal.
    pub fn add(&mut self, label: &str, text: String, kind: AyazMeaningKind, detail: &str) {
        let (label, detail) = (label.to_string(), detail.to_string());
        self.found.push(AyazProposal { label, text, kind, detail, needs: None });
    }

    /// A word of the language, and a few words about it.
    pub fn key(&mut self, keyword: AyazKeyword, detail: &str) {
        let word = self.word(keyword);
        self.add(word, word.to_string(), AyazMeaningKind::Keyword, detail);
    }

    /// More than one word at once. Both stand here in the words of the standard.
    pub fn phrase(&mut self, label: &str, text: &str, detail: &str) {
        let (label, text) = (self.in_own_words(label), self.in_own_words(text));
        self.add(&label, text, AyazMeaningKind::Keyword, detail);
    }

    /// The words with which one asks about more than one thing.
    pub fn joins(&mut self) {
        self.key(AyazKeyword::And, "");
        self.key(AyazKeyword::Or, "");
        self.key(AyazKeyword::Xor, "one of the two, not both");
    }

    /// Types that come with the language.
    pub fn basics(&mut self, all: &[AyazBasic], detail: &str) {
        for &basic in all {
            let word = self.basic(basic);
            self.add(word, word.to_string(), AyazMeaningKind::Type, detail);
        }
    }

    /// Somebody by his name, and what is written for him.
    pub fn name(&mut self, id: AyazMeaningId, text: Option<String>, needs: Option<String>) {
        let Some(meaning) = self.service.meaning(id) else { return };
        let (label, kind) = (meaning.name.clone(), meaning.kind);
        let (text, detail) = (text.unwrap_or(label.clone()), self.detail(meaning, id));
        self.found.push(AyazProposal { label, text, kind, detail, needs });
    }

    /// Whom this page sees, and whom it could see with one line more at the top.
    pub fn names(&mut self, fits: &dyn Fn(&Self, AyazMeaningId) -> bool) {
        self.near_names(fits);
        for id in self.others() {
            let Some(symbol) = self.service.model.symbol(id) else { continue };
            let Some(&meaning) = self.service.symbols.get(&id) else { continue };
            if self.sees(&symbol.name().text) || !fits(self, meaning) {
                continue;
            }
            let needs = format!("{} {}", self.word(AyazKeyword::Use), symbol.address());
            self.name(meaning, None, Some(needs));
        }
    }

    /// Only whom this page sees.
    pub fn near_names(&mut self, fits: &dyn Fn(&Self, AyazMeaningId) -> bool) {
        for id in self.seen() {
            if fits(self, id) {
                self.name(id, None, None);
            }
        }
    }

    /// Whom this page sees, in the order in which they came.
    pub fn seen(&self) -> Vec<AyazMeaningId> {
        let scope = self.service.model.scopes.get(self.page);
        let all = scope.into_iter().flat_map(|scope| scope.all());
        all.filter_map(|id| self.service.symbols.get(id).copied()).collect()
    }

    /// Whether this page has somebody with this name.
    pub fn sees(&self, name: &str) -> bool {
        let scope = self.service.model.scopes.get(self.page);
        scope.is_some_and(|scope| scope.get(name).is_some())
    }

    /// Everybody in other packages whom a page may ask for. What stands in `main.ayaz` nobody sees,
    /// and a secret neither.
    pub fn others(&self) -> Vec<AyazSymbolId> {
        let scope = self.service.model.scopes.get(self.page);
        let own = scope.and_then(|scope| scope.package.as_ref());
        let all = self.service.model.symbols().filter(|(_, symbol)| {
            let package = symbol.package.as_ref();
            package.is_some() && package != own && !symbol.declaration.is_secret()
        });
        all.map(|(id, _)| id).collect()
    }

    /// What has a name only in this script or in this query.
    pub fn locals(&mut self, fits: &dyn Fn(&Self, AyazMeaningId) -> bool) {
        if let Some(subject) = self.subject.filter(|id| fits(self, *id)) {
            self.name(subject, None, None);
        }
        let Some(part) = self.part else { return };
        for (_, input) in &part.inputs {
            if fits(self, *input) {
                self.name(*input, None, None);
            }
        }
        let line = self.line;
        for turn in part.turns.iter().filter(|own| own.is_in(line)) {
            if fits(self, turn.id) {
                self.name(turn.id, None, None);
            }
        }
        for (name, start) in &part.starts {
            let outputs = self.service.part_started(*start).map(|other| &other.outputs);
            for (output, id) in outputs.into_iter().flatten() {
                let Some(meaning) = self.service.meaning(*id).filter(|_| fits(self, *id)) else {
                    continue;
                };
                let (label, detail) = (format!("{name}.{output}"), self.detail(meaning, *id));
                self.add(&label, label.clone(), AyazMeaningKind::Field, &detail);
            }
        }
    }

    /// What one can say to a type, or ask it.
    pub fn offers(&mut self, kind: AyazSymbolId, fits: &dyn Fn(&Self, AyazOfferId) -> bool) {
        let model = &self.service.model;
        let mut had = Vec::new();
        for up in model.line_of(kind) {
            for (_, offer) in model.offers_of(up) {
                let root = model.root(offer);
                if had.contains(&root) || !fits(self, root) {
                    continue;
                }
                had.push(root);
                let Some(own) = model.offer(root) else { continue };
                let text = match own.kind {
                    AyazOfferKind::Event => own.name.text.clone(),
                    _ if own.takes.is_empty() => format!("{}()", own.name),
                    _ => format!("{}($0)", own.name),
                };
                if let Some(&id) = self.service.offers.get(&root) {
                    self.name(id, Some(text), None);
                }
            }
        }
    }

    /// Every number, to say how often: `two.turn`.
    pub fn turns(&mut self, why: &str) {
        let turn = self.service.vocabulary.spelling_of(AyazUnit::Turn);
        let own = self.part.map(|part| part.inputs.iter().map(|(_, id)| *id));
        let all = own.into_iter().flatten().chain(self.seen());
        for id in all.collect::<Vec<_>>() {
            let Some(meaning) = self.service.meaning(id).filter(|_| self.is_number(id)) else {
                continue;
            };
            let text = format!("{}.{turn}", meaning.name);
            self.add(&text, text.clone(), meaning.kind, why);
        }
    }

    /// The types and traits, and those that come with the language.
    pub fn types(&mut self, basics: &[AyazBasic]) {
        self.basics(basics, "comes with the language");
        self.names(&|own, id| own.is(id, &[AyazMeaningKind::Type, AyazMeaningKind::Trait]));
    }

    /// Everything that one can ask, or of which one can wait for the end.
    pub fn questions(&mut self, with_ends: bool) {
        self.key(AyazKeyword::Not, "");
        let asks = |own: &Self, id| {
            own.is_thing(id) || own.value_of(id).is_some_and(|value| value != AyazBasic::Text)
        };
        self.locals(&asks);
        self.names(&|own, id| {
            let is_script = own.is(id, &[AyazMeaningKind::Script]);
            asks(own, id) || with_ends && is_script && own.symbol_of(id) != own.script
        });
    }

    /// How long something may take.
    pub fn times(&mut self) {
        let is_time = |own: &Self, id| own.value_of(id) == Some(AyazBasic::Time);
        self.locals(&is_time);
        self.names(&is_time);
    }

    /// What the function tells of that is awaited right above, when this line stands under it.
    pub fn told(&self) -> Vec<String> {
        let is_end = |line: &AyazLineRef| line.first().is_keyword(AyazKeyword::End);
        let wait = self.above.iter().rev().find(|line| line.depth < self.depth && !is_end(line));
        let is_right = |line: &&&'a ayaz_lexer::AyazLine| {
            line.depth + 1 == self.depth && line.first().is_keyword(AyazKeyword::Await)
        };
        let Some(line) = wait.filter(is_right).map(|line| line.first().place.line) else {
            return Vec::new();
        };
        let words = self.here.words.iter().rev().filter(|word| word.place.line == line);
        let mut offers = words.filter_map(|word| self.offer_of(word.meaning?));
        let tells = offers.next().and_then(|id| self.service.model.offer(id));
        tells.into_iter().flat_map(|own| &own.tells).map(|tell| tell.text.clone()).collect()
    }

    /// Whether it is one of these sorts.
    pub fn is(&self, id: AyazMeaningId, kinds: &[AyazMeaningKind]) -> bool {
        self.service.meaning(id).is_some_and(|own| kinds.contains(&own.kind))
    }

    /// Whether one can say something to it.
    pub fn is_thing(&self, id: AyazMeaningId) -> bool {
        self.service.type_of(id).is_some()
    }

    /// Whether it gives many things: a `measure many`, or somebody who has them.
    pub fn has_many(&self, id: AyazMeaningId) -> bool {
        let model = &self.service.model;
        let symbol = self.symbol_of(id).and_then(|id| model.symbol(id));
        if symbol.is_some_and(|own| own.declaration.as_choice().is_some()) {
            return true;
        }
        let line = self.service.type_of(id).map(|kind| model.line_of(kind)).unwrap_or_default();
        let mut offers = line.into_iter().flat_map(|up| model.offers_of(up));
        offers.any(|(_, id)| {
            model.offer(id).is_some_and(|own| matches!(own.kind, AyazOfferKind::Many(_)))
        })
    }

    /// What sort of value it is, if it is one.
    pub fn value_of(&self, id: AyazMeaningId) -> Option<AyazBasic> {
        match self.service.meaning(id)?.meant {
            AyazMeant::Symbol(id) => self.service.model.symbol(id)?.declaration.basic(),
            AyazMeant::Local(Some(AyazValueType::Basic(basic))) => Some(basic),
            _ => None,
        }
    }

    /// Whether it is a number.
    pub fn is_number(&self, id: AyazMeaningId) -> bool {
        self.value_of(id) == Some(AyazBasic::Number)
    }

    /// Who it is at the edge of a page.
    pub fn symbol_of(&self, id: AyazMeaningId) -> Option<AyazSymbolId> {
        match self.service.meaning(id)?.meant {
            AyazMeant::Symbol(id) => Some(id),
            _ => None,
        }
    }

    /// Which function or event it is.
    pub fn offer_of(&self, id: AyazMeaningId) -> Option<AyazOfferId> {
        match self.service.meaning(id)?.meant {
            AyazMeant::Offer(id) => Some(id),
            _ => None,
        }
    }

    /// Whether this script may start it. One that wakes up by itself is started by nobody, and work
    /// goes only downwards.
    pub fn may_start(&self, id: AyazMeaningId) -> bool {
        let model = &self.service.model;
        let Some(id) = self.symbol_of(id).filter(|id| Some(*id) != self.script) else {
            return false;
        };
        let Some(symbol) = model.symbol(id) else { return false };
        let sleeps = symbol.declaration.as_script().is_some_and(|own| own.trigger.is_none());
        let from = model.scopes.get(self.page).and_then(|scope| scope.package.as_ref());
        let is_below = match (from, symbol.package.as_ref()) {
            (Some(from), Some(to)) => from.may_start(to),
            (from, _) => from.is_none(),
        };
        sleeps && is_below
    }
}

/// A line of the page.
type AyazLineRef<'l> = &'l ayaz_lexer::AyazLine;
