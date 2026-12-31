use crate::ayaz_writing::AyazWriting;
use crate::{AyazMeaningId, AyazMeaningKind, AyazMeant, AyazProposal};
use ayaz_analyzer::{AyazOfferKind, AyazSymbolId, AyazValueType};
use ayaz_lexer::{AyazBasic, AyazKeyword, AyazToken, AyazTokenKind, AyazUnit};

/// Behind a dot, between parentheses, and in an address.
impl AyazWriting<'_> {
    /// `door.`, `watch.` and `3.`
    pub fn propose_behind_dot(&mut self) {
        let owner = self.head.len().checked_sub(2).and_then(|at| self.head.get(at)).cloned();
        let Some(owner) = owner else { return };
        if matches!(owner.kind, AyazTokenKind::Number(_)) {
            let time = self.basic(AyazBasic::Time);
            for unit in AyazUnit::TIMES {
                let word = self.service.vocabulary.spelling_of(unit);
                self.add(word, word.to_string(), AyazMeaningKind::Unit, time);
            }
            return;
        }
        let owner = self.service.look((self.page, self.line), self.part, self.subject, &owner.text);
        let Some(owner) = owner else { return };
        if let Some(part) = self.service.part_started(owner) {
            part.outputs.iter().for_each(|(_, id)| self.name(*id, None, None));
        } else if let Some(kind) = self.service.type_of(owner) {
            self.propose_offers(kind);
        }
    }

    /// Of a thing only what fits here: a command where something is done, and a question where
    /// something is asked.
    fn propose_offers(&mut self, kind: AyazSymbolId) {
        use AyazKeyword::*;
        let is_trigger = self.section() == Some(Trigger);
        let waits = self.begins(Wait);
        let asks = self.begins_with_one(&[If, Else, Repeat, Where]) || is_trigger || waits;
        let is_about = is_trigger && self.is_about();
        let is_from = self.begins_with_one(&[From, Each]) || is_about && !self.has(When);
        // A number stands in a calculation, and behind the `order` of a `measure many`.
        let is_measure = self.depth == 0 && self.begins(Measure) || self.begins(Order);
        self.offers(kind, &|own, id| {
            let kind = own.service.model.offer(id).map(|own| own.kind);
            let is_number =
                matches!(kind, Some(AyazOfferKind::Question(basic)) if basic != AyazBasic::Bool);
            match kind {
                Some(AyazOfferKind::Many(_)) => is_from,
                _ if is_from => false,
                _ if is_measure => is_number,
                Some(AyazOfferKind::Question(_)) => asks && !is_about,
                Some(AyazOfferKind::Event) => waits || is_trigger,
                Some(AyazOfferKind::Order) => !asks,
                None => false,
            }
        });
    }

    /// Where the parenthesis stands that is still open, when somebody is called in front of it.
    pub fn open_bracket(&self) -> Option<usize> {
        let at = self.head.iter().rposition(|token| token.is_sign("("))?;
        let (before, bracket) = (self.head.get(at.checked_sub(1)?)?, self.head.get(at)?);
        let end = before.place.column + before.text.encode_utf16().count();
        let is_closed = self.head.iter().skip(at).any(|token| token.is_sign(")"));
        let declares = self.begins_with_one(&[AyazKeyword::Function, AyazKeyword::Event]);
        (end == bracket.place.column && !is_closed && !declares).then_some(at)
    }

    /// Only what fits there.
    pub fn propose_given(&mut self, bracket: usize) {
        let given = self.head.get(bracket + 1..).unwrap_or_default().to_vec();
        let given: Vec<_> = given.split(|token| token.is_sign(",")).collect();
        let name = self.head.get(bracket - 1).cloned();
        let called = name.and_then(|name| self.called(bracket, &name));
        let mut wanted = vec![None; given.len()];
        if let Some(part) = called.and_then(|id| self.service.part_started(id)) {
            // First the name of what was not given yet, and then what fits there.
            let is_named = |own: &&[AyazToken]| own.get(1).is_some_and(|sign| sign.is_sign(":"));
            let name_of = |own: &[AyazToken]| own.first().map(|own| own.text.clone());
            let last = given.last().filter(|own| is_named(own));
            let Some(last) = last.and_then(|own| name_of(own)) else {
                let named = given.iter().filter(|own| is_named(own));
                let had: Vec<_> = named.filter_map(|own| name_of(own)).collect();
                for (name, id) in part.inputs.iter().filter(|(name, _)| !had.contains(name)) {
                    self.name(*id, Some(format!("{name}: ")), None);
                }
                return;
            };
            let input = part.inputs.iter().find(|(name, _)| *name == last);
            let Some(kind) = input.and_then(|(_, id)| self.kind_of(*id)) else { return };
            wanted = vec![Some(kind)];
        } else if let Some(offer) = called.and_then(|id| self.offer_of(id)) {
            let takes = self.service.model.offer(offer).map(|own| own.takes.clone());
            let kind = takes.and_then(|takes| takes.get(given.len() - 1).copied());
            let Some(kind) = kind else { return };
            wanted = vec![Some(kind)];
        }
        let wanted = wanted.pop().flatten();
        self.locals(&|own, id| own.fits(id, wanted));
        self.names(&|own, id| own.fits(id, wanted));
    }

    /// What is called in front of the parenthesis. The page knows it, when the line can be read;
    /// and otherwise it is looked up here.
    fn called(&self, bracket: usize, name: &AyazToken) -> Option<AyazMeaningId> {
        let owner = bracket.checked_sub(3).and_then(|at| self.head.get(at));
        let is_behind_dot = bracket
            .checked_sub(2)
            .and_then(|at| self.head.get(at))
            .is_some_and(|own| own.is_sign("."));
        if is_behind_dot {
            let owner =
                self.service.look((self.page, self.line), self.part, self.subject, &owner?.text)?;
            return self.service.behind(owner, &name.text);
        }
        self.service.look((self.page, self.line), self.part, self.subject, &name.text)
    }

    /// The type of a thing or of a value.
    fn kind_of(&self, id: AyazMeaningId) -> Option<AyazValueType> {
        match self.service.meaning(id)?.meant {
            AyazMeant::Local(kind) => kind,
            _ => self.service.type_of(id).map(AyazValueType::Thing),
        }
    }

    /// Leads through the house, one door after the other: behind the first `@` the solutions,
    /// behind the second one the modules, and behind each dot what lies there. In front of the
    /// first `@` everybody stands too, with his whole address, for whoever knows only the name.
    pub fn propose_address(mut self, start: usize) -> (usize, Vec<AyazProposal>) {
        let model = &self.service.model;
        let first = self.text.find('@');
        if self.begins(AyazKeyword::Package) {
            let own = model.scopes.get(self.page).and_then(|scope| scope.package.as_ref());
            if let Some(own) = own.map(ToString::to_string) {
                self.add(&own, own.clone(), AyazMeaningKind::Keyword, "");
            }
            return (first.unwrap_or(self.text.len()) + 1, self.found);
        }
        let scope = model.scopes.get(self.page);
        let mut others = self.others();
        others.retain(|id| {
            let name = model.symbol(*id).map(|own| own.name().text.as_str());
            !name.is_some_and(|name| scope.is_some_and(|scope| scope.brings(name)))
        });
        let address = |id: &AyazSymbolId| Some((*id, model.symbol(*id)?.package.as_ref()?));
        let others: Vec<_> = others.iter().filter_map(address).collect();
        let way = first.and_then(|at| self.text.get(at..)).unwrap_or_default();
        if !way.get(1..).is_some_and(|rest| rest.contains('@')) {
            let names = others.iter().map(|(_, package)| format!("@{}", package.solution));
            self.doors(names.collect(), ".@", "solution");
            if let Some(first) = first {
                return (first + 1, self.found);
            }
            others.iter().for_each(|(id, _)| self.with_address(*id, true));
            return (start, self.found);
        }
        let mut further = Vec::new();
        for (id, package) in others {
            let package = package.to_string();
            if format!("{package}.") == way {
                self.with_address(id, false);
            }
            let next = package.strip_prefix(way).and_then(|rest| rest.split('.').next());
            further.extend(next.map(str::to_string));
        }
        let is_module = way.ends_with('@');
        let detail = if is_module { "module" } else { self.word(AyazKeyword::Package) };
        self.doors(further, ".", detail);
        (start, self.found)
    }

    /// The doors that lead further, each once.
    fn doors(&mut self, mut names: Vec<String>, behind: &str, detail: &str) {
        names.sort();
        names.dedup();
        for name in names {
            self.add(&name, format!("{name}{behind}"), AyazMeaningKind::Package, detail);
        }
    }

    /// Somebody of another package, shortly or with his whole address.
    fn with_address(&mut self, id: AyazSymbolId, is_whole: bool) {
        let Some(meaning) = self.service.symbols.get(&id).copied() else { return };
        let address = self.service.address_of(meaning).filter(|_| is_whole);
        self.name(meaning, address.clone(), None);
        if let (Some(address), Some(last)) = (address, self.found.last_mut()) {
            last.label = address;
        }
    }
}
