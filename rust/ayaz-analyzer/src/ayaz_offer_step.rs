use crate::{
    AyazModel, AyazOffer, AyazOfferId, AyazOfferKind, AyazSymbol, AyazSymbolId, AyazValueType,
};
use ayaz_lexer::{AyazError, AyazVocabulary, ayaz_message};
use ayaz_parser::{
    AyazDefinition, AyazEvent, AyazFunction, AyazName, AyazProject, AyazReturn, AyazType,
};
use std::collections::HashMap;

/// The third step: what one can say to every type, what can happen to it, and what every thing is.
pub struct AyazOfferStep<'a> {
    /// What is written down.
    model: &'a mut AyazModel,
    /// How the words of the language are written here.
    vocabulary: &'a AyazVocabulary,
    /// What was found to be wrong.
    mistakes: Vec<AyazError>,
}

impl<'a> AyazOfferStep<'a> {
    /// Finds all names in the functions, and looks whether nobody offers the same twice.
    pub fn run(
        model: &'a mut AyazModel,
        _: &AyazProject,
        vocabulary: &'a AyazVocabulary,
    ) -> Vec<AyazError> {
        let mut own = Self { model, vocabulary, mistakes: Vec::new() };
        let all: Vec<_> =
            own.model.symbols().map(|(id, own)| (id, own.page, own.declaration.clone())).collect();
        for (id, page, declaration) in &all {
            if let Some(declared) = declaration.as_type() {
                own.read_type(*id, *page, declared);
            }
            if let Some(declared) = declaration.as_definition() {
                let found = own.read_thing(*id, *page, declared);
                own.mistakes.extend(found.err());
            }
        }
        let is_clean = own.mistakes.is_empty();
        for (id, _, declaration) in &all {
            if declaration.as_type().is_some() {
                let found = own.check(*id).err().filter(|_| is_clean);
                own.mistakes.extend(found);
            }
        }
        own.mistakes
    }

    /// Everything that stands under a type.
    fn read_type(&mut self, id: AyazSymbolId, page: usize, declared: &AyazType) {
        // What stands above came first, so when two have one name, the lower one is wrong.
        let functions = declared.functions.iter().map(|own| (own.name.place.line, Ok(own)));
        let events = declared.events.iter().map(|own| (own.name.place.line, Err(own)));
        let mut lines: Vec<_> = functions.chain(events).collect();
        lines.sort_by_key(|(line, _)| *line);
        for (_, line) in lines {
            let offer = match line {
                Ok(function) => self.read_function(id, page, function),
                Err(event) => Ok(Self::read_event(id, event)),
            };
            let added = offer.and_then(|offer| self.add(id, declared, offer));
            self.mistakes.extend(added.err());
        }
    }

    /// Gives a type one more offer, when it has none of this name.
    fn add(
        &mut self,
        id: AyazSymbolId,
        declared: &AyazType,
        offer: AyazOffer,
    ) -> Result<(), AyazError> {
        let name = offer.name.clone();
        let has = |own: &AyazSymbol| own.own.offers.contains_key(&name.text);
        if self.model.symbol(id).is_some_and(has) {
            return Err(name.place.error(
                ayaz_message!(2056; "'{kind}' has '{name}' already."; kind = declared.name, name),
            ));
        }
        let offer = self.model.add_offer(offer);
        if let Some(symbol) = self.model.symbol_mut(id) {
            symbol.own.offers.insert(name.text, offer);
        }
        Ok(())
    }

    /// Something that happens. Everything about it is known already but what stands behind `when`.
    fn read_event(owner: AyazSymbolId, event: &AyazEvent) -> AyazOffer {
        AyazOffer {
            owner,
            name: event.name.clone(),
            kind: AyazOfferKind::Event,
            takes: Vec::new(),
            tells: Vec::new(),
            when: event.when.clone(),
            same: None,
            is_used: false,
        }
    }

    /// Something that one can say. The types in it have to be there.
    fn read_function(
        &mut self,
        owner: AyazSymbolId,
        page: usize,
        function: &AyazFunction,
    ) -> Result<AyazOffer, AyazError> {
        let kind = match &function.returns {
            AyazReturn::Nothing => AyazOfferKind::Order,
            AyazReturn::Basic(basic) => AyazOfferKind::Question(*basic),
            AyazReturn::Many(name) => AyazOfferKind::Many(self.find_type(page, name)?),
        };
        let (mut takes, mut names) = (Vec::new(), Vec::new());
        for one in &function.takes {
            takes.push(match one.basic {
                Some(basic) => AyazValueType::Basic(basic),
                None => AyazValueType::Thing(self.find_type(page, &one.kind)?),
            });
            if names.contains(&&one.name.text) {
                return Err(one
                    .name
                    .place
                    .error(ayaz_message!(3005; "'{word}' stands here twice."; word = one.name)));
            }
            names.push(&one.name.text);
        }
        let mut tells: Vec<AyazName> = Vec::new();
        for tell in &function.tells {
            if tells.iter().any(|own| own.text == tell.text) {
                let message = ayaz_message!(2057; "'{function}' tells of '{tell}' already.";
                    function = function.name, tell);
                self.mistakes.push(tell.place.error(message));
            } else {
                tells.push(tell.clone());
            }
        }
        let (name, when) = (function.name.clone(), function.when.clone());
        Ok(AyazOffer { owner, name, kind, takes, tells, when, same: None, is_used: false })
    }

    /// Whom a name means that has to be a type or a trait.
    fn find_type(&mut self, page: usize, name: &AyazName) -> Result<AyazSymbolId, AyazError> {
        self.model.find(page, name, "a type", |own| own.as_type().is_some())
    }

    /// A thing is of a type. A trait would only say what it can do, and not what it is.
    fn read_thing(
        &mut self,
        id: AyazSymbolId,
        page: usize,
        declared: &AyazDefinition,
    ) -> Result<(), AyazError> {
        let name = &declared.kind;
        let kind = self.find_type(page, name)?;
        if self.model.is_trait(kind) {
            return Err(name.place.error(ayaz_message!(2058; "'{name}' is a trait; it says what \
                something can do, not what it is. A type stands here."; name)));
        }
        if let Some(symbol) = self.model.symbol_mut(id) {
            symbol.own.kind = Some(kind);
        }
        Ok(())
    }

    /// One name is one thing for a type too, wherever it has it from. So nobody has to ask whose it
    /// is. Only two traits may ask for the same; then it is one.
    fn check(&mut self, id: AyazSymbolId) -> Result<(), AyazError> {
        let mut known: HashMap<String, AyazOfferId> = HashMap::new();
        for part in self.model.line_of(id).into_iter().rev() {
            for (name, offer) in self.model.offers_of(part) {
                let Some(&first) = known.get(&name) else {
                    known.insert(name, offer);
                    continue;
                };
                if self.are_same(first, offer) {
                    let (root, first) = (self.model.root(offer), self.model.root(first));
                    if let Some(own) = self.model.offer_mut(root).filter(|_| root != first) {
                        own.same = Some(first);
                    }
                    continue;
                }
                let second = self.model.offer(offer).map(|own| &own.name);
                return second.map_or(Ok(()), |own| Err(self.is_twice(id, part, first, own)));
            }
        }
        Ok(())
    }

    /// Whether two traits ask for the same thing in the same way.
    fn are_same(&self, first: AyazOfferId, second: AyazOfferId) -> bool {
        let (Some(first), Some(second)) = (self.model.offer(first), self.model.offer(second))
        else {
            return false;
        };
        let words = |own: &AyazOffer| own.when.as_ref().map(|when| when.to_text(self.vocabulary));
        let tells = |own: &AyazOffer| {
            let mut names: Vec<_> = own.tells.iter().map(|tell| tell.text.clone()).collect();
            names.sort();
            names
        };
        self.model.is_trait(first.owner)
            && self.model.is_trait(second.owner)
            && first.kind == second.kind
            && first.takes == second.takes
            && words(first) == words(second)
            && tells(first) == tells(second)
    }

    /// What to say when a type has the same name from two sides.
    fn is_twice(
        &self,
        id: AyazSymbolId,
        part: AyazSymbolId,
        first: AyazOfferId,
        second: &AyazName,
    ) -> AyazError {
        let owner = self.model.offer(first).map(|own| own.owner).unwrap_or(part);
        let name = second;
        let (kind, from) = (self.model.name_of(id), self.model.name_of(owner));
        if part == id {
            return name.place.error(ayaz_message!(2059; "'{kind}' has '{name}' already, from \
                '{from}'."; kind, name, from));
        }
        let are_traits = self.model.is_trait(part) && self.model.is_trait(owner);
        let place = self.model.symbol(id).map(|own| &own.name().place).unwrap_or(&name.place);
        place.error(ayaz_message!(2060; "'{kind}' has '{name}' twice, from '{from}' and from \
            '{other}'{twice}."; kind, name, from, other = self.model.name_of(part), twice => if
            are_traits { ", and they are not the same" } else { "" }))
    }
}

impl AyazModel {
    /// What a type says itself that one can say to it, in the order of its page.
    pub fn offers_of(&self, id: AyazSymbolId) -> Vec<(String, AyazOfferId)> {
        let own = self.symbol(id).map(|own| own.own.offers.iter());
        let mut all: Vec<_> =
            own.into_iter().flatten().map(|(name, &offer)| (name.clone(), offer)).collect();
        all.sort_by_key(|(_, offer)| *offer);
        all
    }

    /// What one means who says this name to a thing of this type, wherever the type has it from.
    pub fn offer_of(&self, id: AyazSymbolId, name: &str) -> Option<AyazOfferId> {
        let line = self.line_of(id);
        let found = line.iter().find_map(|&part| self.symbol(part)?.own.offers.get(name));
        found.map(|&offer| self.root(offer))
    }
}
