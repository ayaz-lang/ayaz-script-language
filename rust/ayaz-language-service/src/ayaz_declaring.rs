use crate::ayaz_part::{AyazPart, AyazTurn};
use crate::{
    AyazLanguageService, AyazMeaning, AyazMeaningId, AyazMeaningKind, AyazMeant, AyazSpot,
};
use ayaz_analyzer::{AyazDeclaration, AyazOfferId, AyazOfferKind, AyazSymbolId, AyazValueType};
use ayaz_lexer::{AyazKeyword, AyazLine, AyazPlace, AyazToken, AyazTokenKind};

/// Gathers whatever gets a name.
impl AyazLanguageService {
    /// Goes through all that the analyzer knows, and then through the scripts, line by line: what
    /// stands behind a mistake there the analyzer does not know.
    pub(crate) fn declare(&mut self) {
        let symbols: Vec<_> = self.model.symbols().map(|(id, _)| id).collect();
        symbols.into_iter().for_each(|id| self.declare_symbol(id));
        let offers: Vec<_> = self.model.offers().map(|(id, _)| id).collect();
        offers.into_iter().for_each(|id| self.declare_offer(id));
        let pages: Vec<_> = self.pages.values().map(|own| (own.number, own.read.clone())).collect();
        for (number, read) in pages {
            if let Some(number) = number {
                self.declare_parts(number, &read.lines);
            }
        }
    }

    /// Where something stands, without the text of the line.
    pub(crate) fn spot_of(place: &AyazPlace) -> AyazSpot {
        (place.file.clone(), place.line, place.column)
    }

    /// Writes down a new meaning. From now on the word at its place means it.
    pub(crate) fn add_meaning(&mut self, meaning: AyazMeaning) -> AyazMeaningId {
        let id = AyazMeaningId(self.meanings.len());
        self.declared.insert(Self::spot_of(&meaning.place), id);
        self.meanings.push(meaning);
        id
    }

    /// Somebody at the edge of a page.
    fn declare_symbol(&mut self, id: AyazSymbolId) {
        let Some(symbol) = self.model.symbol(id) else { return };
        let kind = match &symbol.declaration {
            AyazDeclaration::Type(own) if own.is_trait => AyazMeaningKind::Trait,
            AyazDeclaration::Type(_) => AyazMeaningKind::Type,
            AyazDeclaration::Definition(_) => AyazMeaningKind::Thing,
            AyazDeclaration::Constant(_) => AyazMeaningKind::Constant,
            AyazDeclaration::Measure(_) | AyazDeclaration::Choice(_) => AyazMeaningKind::Measure,
            AyazDeclaration::Script(_) => AyazMeaningKind::Script,
        };
        let name = symbol.name();
        let meaning = AyazMeaning {
            kind,
            name: name.text.clone(),
            place: name.place.clone(),
            package: symbol.package.as_ref().map(ToString::to_string).unwrap_or_default(),
            inside: String::new(),
            meant: AyazMeant::Symbol(id),
        };
        let own = self.add_meaning(meaning);
        self.symbols.insert(id, own);
    }

    /// A function or an event of a type. Two traits may ask for the same; then it is one, and has
    /// two places.
    fn declare_offer(&mut self, id: AyazOfferId) {
        let root = self.model.root(id);
        let (Some(own), Some(first)) = (self.model.offer(id), self.model.offer(root)) else {
            return;
        };
        let (own, first) = (own.clone(), first.clone());
        let owner = self.model.symbol(first.owner);
        let package = owner.and_then(|own| own.package.as_ref()).map(ToString::to_string);
        let is_event = first.kind == AyazOfferKind::Event;
        let meaning = |name: &ayaz_parser::AyazName, kind, meant| AyazMeaning {
            kind,
            name: name.text.clone(),
            place: name.place.clone(),
            package: package.clone().unwrap_or_default(),
            inside: self.model.name_of(first.owner).to_string(),
            meant,
        };
        let kind = if is_event { AyazMeaningKind::Event } else { AyazMeaningKind::Function };
        let all = meaning(&first.name, kind, AyazMeant::Offer(root));
        let told = first.tells.iter();
        let told = told.map(|tell| meaning(tell, AyazMeaningKind::Event, AyazMeant::Told(root)));
        let told: Vec<_> = told.collect();
        let known = self.offers.get(&root).copied();
        let here = known.unwrap_or_else(|| self.add_meaning(all));
        self.offers.insert(root, here);
        self.offers.insert(id, here);
        self.declared.insert(Self::spot_of(&own.name.place), here);
        for tell in told {
            let key = (root, tell.name.clone());
            if !self.tells.contains_key(&key) {
                let here = self.add_meaning(tell);
                self.tells.insert(key, here);
            }
        }
        for tell in &own.tells {
            if let Some(&here) = self.tells.get(&(root, tell.text.clone())) {
                self.declared.insert(Self::spot_of(&tell.place), here);
            }
        }
    }

    /// What the scripts of a page take, hand on and start.
    fn declare_parts(&mut self, page: usize, lines: &[AyazLine]) {
        let mut spot = None;
        let mut section = None;
        for (at, line) in lines.iter().enumerate() {
            let first = line.first().keyword();
            match line.depth {
                0 if first == Some(AyazKeyword::End) => {}
                0 => spot = self.begin_part(page, line),
                1 => section = first,
                _ => {
                    let Some(spot) = &spot else { continue };
                    match section {
                        Some(AyazKeyword::Input | AyazKeyword::Output) => {
                            self.declare_field(page, spot, line, section);
                        }
                        Some(AyazKeyword::Trigger) => self.declare_about(page, spot, line),
                        Some(AyazKeyword::Work | AyazKeyword::Finally) => {
                            self.declare_start(page, spot, line);
                            self.declare_each(page, spot, lines, at);
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    /// The head of a script. It may have a name that somebody else has already; then only this page
    /// knows it.
    fn begin_part(&mut self, page: usize, line: &AyazLine) -> Option<AyazSpot> {
        let name = line.tokens.get(1).filter(|_| line.first().is_keyword(AyazKeyword::Script))?;
        let spot = Self::spot_of(&name.place);
        self.parts.insert(spot.clone(), AyazPart::default());
        let known = self.script_at(page, &name.text);
        let is_own = |id: &AyazSymbolId| {
            self.model.symbol(*id).is_some_and(|own| own.name().place == name.place)
        };
        if let Some(id) = known.filter(is_own) {
            self.scripts.insert(id, spot.clone());
        }
        Some(spot)
    }

    /// The script that has this name on a page.
    pub(crate) fn script_at(&self, page: usize, name: &str) -> Option<AyazSymbolId> {
        let id = self.model.scopes.get(page)?.get(name)?;
        self.model.symbol(id)?.declaration.as_script().map(|_| id)
    }

    /// The type or the trait that has this name on a page.
    pub(crate) fn type_at(&self, page: usize, name: &str) -> Option<AyazSymbolId> {
        let id = self.model.scopes.get(page)?.get(name)?;
        self.model.symbol(id)?.declaration.as_type().map(|_| id)
    }

    /// Something that has a name only here.
    pub(crate) fn local(
        &self,
        page: usize,
        token: &AyazToken,
        inside: &str,
        kind: AyazMeaningKind,
        meant: AyazMeant,
    ) -> AyazMeaning {
        let package = self.model.scopes.get(page).and_then(|own| own.package.as_ref());
        AyazMeaning {
            kind,
            name: token.text.clone(),
            place: token.place.clone(),
            package: package.map(ToString::to_string).unwrap_or_default(),
            inside: inside.to_string(),
            meant,
        }
    }

    /// The name of the script whose head stands there. One that nobody knows has none.
    fn name_at(&self, spot: &AyazSpot) -> String {
        let known = self.declared.get(spot).and_then(|id| self.meaning(*id));
        known.map(|own| own.name.clone()).unwrap_or_default()
    }

    /// `Door door`, below `input` or `output`.
    fn declare_field(
        &mut self,
        page: usize,
        spot: &AyazSpot,
        line: &AyazLine,
        section: Option<AyazKeyword>,
    ) {
        let [what, name, ..] = line.tokens.as_slice() else { return };
        if !Self::is_name(what) || !Self::is_name(name) {
            return;
        }
        let basic = self.vocabulary.basic_of(&what.text).map(AyazValueType::Basic);
        let kind = basic.or_else(|| self.type_at(page, &what.text).map(AyazValueType::Thing));
        let inside = self.name_at(spot);
        let meant = AyazMeant::Local(kind);
        let id = self.add_meaning(self.local(page, name, &inside, AyazMeaningKind::Field, meant));
        let Some(part) = self.parts.get_mut(spot) else { return };
        let is_input = section == Some(AyazKeyword::Input);
        let fields = if is_input { &mut part.inputs } else { &mut part.outputs };
        AyazPart::add(fields, &name.text, id);
    }

    /// `task RingTheBell ringing`, or the same with `await`. But not `await door.open()`, and not
    /// `await ringing`, which speaks of one further up.
    fn declare_start(&mut self, page: usize, spot: &AyazSpot, line: &AyazLine) {
        let [first, script, name, ..] = line.tokens.as_slice() else { return };
        let is_start = first.is_keyword(AyazKeyword::Task) || first.is_keyword(AyazKeyword::Await);
        if !is_start || !Self::is_name(script) || !Self::is_name(name) {
            return;
        }
        let meant = AyazMeant::Start(self.script_at(page, &script.text));
        let inside = self.name_at(spot);
        let id = self.add_meaning(self.local(page, name, &inside, AyazMeaningKind::Start, meant));
        if let Some(part) = self.parts.get_mut(spot) {
            AyazPart::add(&mut part.starts, &name.text, id);
        }
    }

    /// `pass wolf from forest.wolf()`, in a `trigger`: whom the script is about. It knows him as it
    /// knows what it is given. Without the `pass` he has his name only in this line.
    fn declare_about(&mut self, page: usize, spot: &AyazSpot, line: &AyazLine) {
        let sort = AyazMeaningKind::Field;
        let is_passed = line.first().is_keyword(AyazKeyword::Pass);
        let tokens = line.tokens.get(usize::from(is_passed)..).unwrap_or_default();
        if !tokens.get(1).is_some_and(|own| own.is_keyword(AyazKeyword::From)) {
            return;
        }
        let at = line.first().place.line;
        let id = self.declare_one_of(page, spot, tokens, sort);
        let (Some((name, id)), Some(part)) = (id, self.parts.get_mut(spot)) else { return };
        if is_passed {
            AyazPart::add(&mut part.inputs, &name, id);
        } else {
            part.turns.push(AyazTurn { name, id, from: at - 1, to: at });
        }
    }

    /// `each wolf from forest.wolf()`: the name counts from here to its `end`.
    fn declare_each(&mut self, page: usize, spot: &AyazSpot, lines: &[AyazLine], at: usize) {
        let Some((line, below)) = lines.get(at..).and_then(<[_]>::split_first) else { return };
        if !line.first().is_keyword(AyazKeyword::Each) {
            return;
        }
        let tokens = line.tokens.get(1..).unwrap_or_default();
        let id = self.declare_one_of(page, spot, tokens, AyazMeaningKind::Subject);
        let Some((name, id)) = id else { return };
        let from = line.first().place.line;
        let last = below.iter().take_while(|next| next.depth > line.depth).last();
        let to = last.map_or(from, |last| last.first().place.line);
        // While somebody is still writing, the next line belongs to it, too.
        let to = to + 1;
        if let Some(part) = self.parts.get_mut(spot) {
            part.turns.push(AyazTurn { name, id, from, to });
        }
    }

    /// The name for one of many: `wolf from forest.wolf()`.
    fn declare_one_of(
        &mut self,
        page: usize,
        spot: &AyazSpot,
        tokens: &[AyazToken],
        sort: AyazMeaningKind,
    ) -> Option<(String, AyazMeaningId)> {
        let [name, _, source @ ..] = tokens else { return None };
        if !Self::is_name(name) {
            return None;
        }
        let kind = match source {
            [owner, dot, what, ..] if dot.is_sign(".") => {
                let at = (page, name.place.line);
                let owner = self.look(at, self.parts.get(spot), None, &owner.text);
                owner.and_then(|owner| self.many_of(owner, &what.text))
            }
            [choice, ..] => self.chosen_at(page, &choice.text),
            [] => None,
        };
        let meant = AyazMeant::Local(kind.map(AyazValueType::Thing));
        let inside = self.name_at(spot);
        let id = self.add_meaning(self.local(page, name, &inside, sort, meant));
        Some((name.text.clone(), id))
    }

    /// Whether somebody has chosen this word.
    pub(crate) fn is_name(token: &AyazToken) -> bool {
        token.kind == AyazTokenKind::Name
    }
}
