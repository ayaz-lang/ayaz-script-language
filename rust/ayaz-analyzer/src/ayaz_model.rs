use crate::ayaz_script_field::AyazScriptField;
use crate::{
    AyazBoundCall, AyazBoundChoice, AyazBoundEach, AyazBoundMany, AyazBoundMeasure,
    AyazBoundScript, AyazBoundWhen, AyazDeclaration, AyazOffer, AyazOfferId, AyazOfferKind,
    AyazScope, AyazSymbol, AyazSymbolId, AyazTypeSymbol,
};
use ayaz_lexer::{AyazBasic, AyazError, AyazMessage, ayaz_message, ayaz_phrase};
use ayaz_parser::{AyazAddress, AyazName, AyazSuggestion};
use std::collections::HashMap;
use std::sync::Arc;

/// All that is known about a project: who is there, what he is, and who sees him.
///
/// Nobody in here points at another one directly. They have numbers, `AyazSymbolId` and
/// `AyazOfferId`, and whoever wants to know more asks here.
#[derive(Debug, Clone, Default)]
pub struct AyazModel {
    /// Everybody who has a name, in the order of the house.
    symbols: Vec<AyazSymbol>,
    /// Everything that a type offers.
    offers: Vec<AyazOffer>,
    /// What each package holds, in the order of the house.
    packages: Vec<(Option<AyazAddress>, AyazScope)>,
    /// Where each package stands in that list.
    places: HashMap<Option<AyazAddress>, usize>,
    /// What each page sees.
    pub scopes: Vec<AyazScope>,
    /// What stands behind each `when`.
    pub whens: HashMap<AyazOfferId, AyazBoundWhen>,
    /// How each measure is worked out.
    pub measures: HashMap<AyazSymbolId, AyazBoundMeasure>,
    /// Whom each `measure many` chooses.
    pub choices: HashMap<AyazSymbolId, AyazBoundChoice>,
    /// What every measure divides by, itself or in others that it reads.
    pub(crate) divisors: HashMap<AyazSymbolId, Vec<AyazSymbolId>>,
    /// What each script takes and hands on.
    pub(crate) fields: HashMap<AyazSymbolId, AyazScriptField>,
    /// What each script does.
    pub scripts: HashMap<AyazSymbolId, Arc<AyazBoundScript>>,
    /// All measures. Whoever is read by others stands before them.
    pub measure_order: Vec<AyazSymbolId>,
    /// The way from a whole address to the symbol.
    addresses: HashMap<String, AyazSymbolId>,
}

impl AyazModel {
    /// The symbol with this number.
    pub fn symbol(&self, id: AyazSymbolId) -> Option<&AyazSymbol> {
        self.symbols.get(id.0)
    }

    /// The same, to write something down about it.
    pub(crate) fn symbol_mut(&mut self, id: AyazSymbolId) -> Option<&mut AyazSymbol> {
        self.symbols.get_mut(id.0)
    }

    /// Everybody, in the order of the house.
    pub fn symbols(&self) -> impl Iterator<Item = (AyazSymbolId, &AyazSymbol)> {
        self.symbols.iter().enumerate().map(|(id, symbol)| (AyazSymbolId(id), symbol))
    }

    /// The offer with this number.
    pub fn offer(&self, id: AyazOfferId) -> Option<&AyazOffer> {
        self.offers.get(id.0)
    }

    /// Everything that is offered, in the order of the house.
    pub fn offers(&self) -> impl Iterator<Item = (AyazOfferId, &AyazOffer)> {
        self.offers.iter().enumerate().map(|(id, offer)| (AyazOfferId(id), offer))
    }

    /// The same, to write something down about it.
    pub(crate) fn offer_mut(&mut self, id: AyazOfferId) -> Option<&mut AyazOffer> {
        self.offers.get_mut(id.0)
    }

    /// Whom a whole address means: `@hunting.@weapon.bow`.
    pub fn at(&self, address: &str) -> Option<AyazSymbolId> {
        self.addresses.get(address).copied()
    }

    /// Goes through the packages that there are.
    pub fn packages(&self) -> impl Iterator<Item = &AyazAddress> {
        self.packages.iter().filter_map(|(address, _)| address.as_ref())
    }

    /// What a package holds, if there is one with this address.
    pub fn package(&self, address: Option<&AyazAddress>) -> Option<&AyazScope> {
        let place = *self.places.get(&address.cloned())?;
        self.packages.get(place).map(|(_, names)| names)
    }

    /// The same with the address as one text. What stands in `main.ayaz` lies in `""`.
    pub fn package_at(&self, address: &str) -> Option<&AyazScope> {
        let is_it = |own: &Option<AyazAddress>| match own {
            Some(own) => own.to_string() == address,
            None => address.is_empty(),
        };
        self.packages.iter().find(|(own, _)| is_it(own)).map(|(_, names)| names)
    }

    /// Whether an offer is an event.
    pub fn is_event(&self, id: AyazOfferId) -> bool {
        self.offer(id).is_some_and(|own| own.kind == AyazOfferKind::Event)
    }

    /// Of a question: whether it is answered with yes or no, with a number or with a time.
    pub fn basic_of(&self, id: AyazOfferId) -> Option<AyazBasic> {
        match self.offer(id)?.kind {
            AyazOfferKind::Question(basic) => Some(basic),
            _ => None,
        }
    }

    /// Everybody who is asked for many things: by a measure, by a `measure many`, or by an `each`.
    pub fn sources(&self) -> Vec<&AyazBoundCall> {
        let measures = self.measures.values().filter_map(AyazBoundMeasure::source);
        let choices = self.choices.values().map(|own| &own.source);
        let mut all: Vec<_> = measures.chain(choices).collect();
        for script in self.scripts.values() {
            let about = script.about.as_ref().map(|own| &own.source);
            if let Some(AyazBoundMany::Things(call)) = about {
                all.push(call);
            }
            AyazBoundEach::sources_in(&script.work, &mut all);
            AyazBoundEach::sources_in(&script.finally, &mut all);
        }
        all
    }

    /// Declares a symbol on a page of this package. If the name is taken, nothing happens, and
    /// `false` comes back.
    pub(crate) fn declare(
        &mut self,
        package: Option<&AyazAddress>,
        page: usize,
        declaration: AyazDeclaration,
    ) -> bool {
        let id = AyazSymbolId(self.symbols.len());
        let place = self.places.get(&package.cloned()).copied();
        let Some((_, names)) = place.and_then(|place| self.packages.get_mut(place)) else {
            return false;
        };
        if names.add(&declaration.name().text, id).is_some() {
            return false;
        }
        let own = AyazTypeSymbol::default();
        let package = package.cloned();
        let symbol = AyazSymbol { package, page, declaration, own, is_used: false };
        self.addresses.insert(symbol.address(), id);
        self.symbols.push(symbol);
        true
    }

    /// Makes room for a package, if there is none yet.
    pub(crate) fn add_package(&mut self, address: Option<&AyazAddress>) {
        if self.package(address).is_none() {
            self.places.insert(address.cloned(), self.packages.len());
            self.packages.push((address.cloned(), AyazScope::new(address.cloned())));
        }
    }

    /// Writes down what a type offers.
    pub(crate) fn add_offer(&mut self, offer: AyazOffer) -> AyazOfferId {
        let id = AyazOfferId(self.offers.len());
        self.offers.push(offer);
        id
    }

    /// The one offer that counts, when two traits ask for the same.
    pub fn root(&self, id: AyazOfferId) -> AyazOfferId {
        let mut root = id;
        while let Some(same) = self.offer(root).and_then(|offer| offer.same) {
            root = same;
        }
        root
    }

    /// All that a type is: itself, its traits, and the same for every type that it extends.
    pub fn line_of(&self, id: AyazSymbolId) -> Vec<AyazSymbolId> {
        let mut all = Vec::new();
        let mut next = Some(id);
        while let Some((id, symbol)) = next.and_then(|id| Some((id, self.symbol(id)?))) {
            // A type that extends itself is a mistake, and it is told of; here it only must not go
            // round for ever.
            if all.contains(&id) {
                break;
            }
            all.push(id);
            all.extend(&symbol.own.traits);
            next = symbol.own.kind;
        }
        all
    }

    /// Finds whom a name on a page means. `what` says to people what has to stand there, and
    /// `is_it` whether it is one.
    pub(crate) fn find(
        &mut self,
        page: usize,
        name: &AyazName,
        what: impl Into<AyazMessage>,
        is_it: impl Fn(&AyazDeclaration) -> bool,
    ) -> Result<AyazSymbolId, AyazError> {
        let found = self.scopes.get(page).and_then(|scope| scope.get(&name.text));
        let is_right = found.and_then(|id| self.symbol(id)).map(|own| is_it(&own.declaration));
        let (Some(id), Some(true)) = (found, is_right) else {
            let known = self.scopes.get(page).map(AyazScope::all).unwrap_or_default();
            let known = known.iter().filter_map(|&id| self.symbol(id));
            let known = known.filter(|own| is_it(&own.declaration));
            let near = AyazSuggestion::near(&name.text, known.map(|own| own.name().text.as_str()));
            return Err(name.place.error(if found.is_some() {
                ayaz_message!(2046; "'{name}' is not {what}.{near}"; name, what => what,
                    near => near)
            } else {
                ayaz_message!(2047; "I do not know '{name}'.{near}"; name,
                    near => self.elsewhere(&name.text).unwrap_or(near))
            }));
        };
        if let Some(symbol) = self.symbol_mut(id) {
            symbol.is_used = true;
        }
        if let Some(scope) = self.scopes.get_mut(page).filter(|scope| scope.brings(&name.text)) {
            scope.used.insert(name.text.clone());
        }
        Ok(id)
    }

    /// A name that is not seen on a page may stand in another package.
    fn elsewhere(&self, name: &str) -> Option<AyazMessage> {
        let mut there = self
            .symbols
            .iter()
            .filter(|symbol| symbol.package.is_some() && symbol.name().text == name)
            .peekable();
        let first = there.peek().copied()?;
        Some(match there.find(|symbol| !symbol.declaration.is_secret()) {
            Some(open) => {
                ayaz_phrase!(" Write 'use {address}' at the top."; address = open.address())
            }
            None => ayaz_phrase!(" {why}"; why => first.is_secret()),
        })
    }
}
