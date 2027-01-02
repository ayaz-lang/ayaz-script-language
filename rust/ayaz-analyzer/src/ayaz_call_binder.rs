use crate::{
    AyazBinder, AyazBoundCall, AyazBoundName, AyazDeclaration, AyazOfferKind, AyazSymbolId,
    AyazValueType,
};
use ayaz_lexer::{AyazBasic, AyazError, AyazKeyword, AyazPlace, ayaz_message, ayaz_phrase};
use ayaz_parser::{AyazCall, AyazName, AyazReference, AyazSuggestion};

/// Binds somebody and what is said to him.
impl AyazBinder<'_> {
    /// Finds whose function it is, which one, and whether what is handed over fits.
    pub fn bind_call(&mut self, call: &AyazCall) -> Result<AyazBoundCall, AyazError> {
        let (owner, kind) = self.bind_owner(call)?;
        let name = &call.name;
        let Some(offer) = self.model.offer_of(kind, &name.text) else {
            let line = self.model.line_of(kind);
            let known: Vec<_> = line.iter().flat_map(|&up| self.model.offers_of(up)).collect();
            let known = known.iter().map(|(own, _)| own.as_str());
            let near = AyazSuggestion::near(&name.text, known);
            let kind = self.model.name_of(kind);
            return Err(name.place.error(
                ayaz_message!(2036; "'{kind}' has no '{name}'.{near}"; kind, name, near => near),
            ));
        };
        if let Some(own) = self.model.offer_mut(offer) {
            own.is_used = true;
        }
        let own = self.model.offer(offer);
        let (is_event, is_order, takes) = own.map_or((false, false, Vec::new()), |own| {
            let is = |kind| own.kind == kind;
            (is(AyazOfferKind::Event), is(AyazOfferKind::Order), own.takes.clone())
        });
        if self.own.is_some() && !takes.is_empty() {
            return Err(name.place.error(ayaz_message!(2037; "A type knows only itself, and \
                '{name}' wants to know about whom."; name)));
        }
        let given = match &call.arguments {
            Some(given) if is_event => return Err(Self::no_parentheses(call, given)),
            None if is_event => Vec::new(),
            Some(given) => self.bind_all_given(call, given, &takes, kind)?,
            None => {
                return Err(name.place.error(ayaz_message!(4067; "Parentheses belong to it, \
                    because it {does}: {call}(). Only an event has none."; does => if is_order {
                    "does something" } else { "answers" }, call)));
            }
        };
        Ok(AyazBoundCall { owner, offer, given })
    }

    /// To whom it is said, and which type he has.
    fn bind_owner(&mut self, call: &AyazCall) -> Result<(AyazBoundName, AyazSymbolId), AyazError> {
        let Some(AyazReference { name, output }) = call.owner.as_deref() else {
            // Only behind `when` nobody stands there, and there the type is known.
            let own =
                self.own.ok_or_else(|| call.name.place.error(ayaz_message!(2038; "Say who.")))?;
            return Ok((AyazBoundName::Own, own));
        };
        if let Some(output) = output {
            return self.bind_handed_on_owner(name, output);
        }
        match self.subject_of(&name.text) {
            Some(AyazValueType::Thing(kind)) => return Ok((AyazBoundName::Subject, kind)),
            Some(AyazValueType::Basic(_)) => {
                let message = ayaz_message!(4068; "'{name}' is a number; compare it, such as \
                    {name} > 5."; name);
                return Err(name.place.error(message));
            }
            None => {}
        }
        if let Some((bound, kind)) = self.bind_local(name, None)? {
            let AyazValueType::Thing(kind) = kind else {
                let word = self.word(AyazKeyword::Definition);
                let message = ayaz_message!(4069; "'{name}' is not a name written with \
                    '{word}'."; name, word);
                return Err(name.place.error(message));
            };
            return Ok((bound, kind));
        }
        if self.script.as_ref().is_some_and(|own| own.start(&name.text).is_some()) {
            // This finds out what is wrong with it: a script has no functions.
            self.bind_local(name, Some(&call.name))?;
        }
        self.check_somebody(call, name)?;
        let what = ayaz_phrase!("a name written with '{definition}'";
            definition = self.word(AyazKeyword::Definition));
        let is_thing = |own: &AyazDeclaration| own.as_definition().is_some();
        let id = self.model.find(self.page, name, &what, is_thing)?;
        let kind = self.model.symbol(id).and_then(|own| own.own.kind);
        // A thing whose type is not known has been told of already.
        let kind = kind.map(|kind| (AyazBoundName::Symbol(id), kind));
        kind.ok_or_else(|| name.place.error(ayaz_message!(2039; "'{name}' has no type."; name)))
    }

    /// `search.found.open()`: somebody whom another script has handed on.
    fn bind_handed_on_owner(
        &mut self,
        name: &AyazName,
        output: &AyazName,
    ) -> Result<(AyazBoundName, AyazSymbolId), AyazError> {
        if let Some((bound, kind)) = self.bind_local(name, Some(output))? {
            let AyazValueType::Thing(kind) = kind else {
                let word = self.word(AyazKeyword::Definition);
                let message = ayaz_message!(4070; "'{name}.{output}' is not a name written with \
                    '{word}'."; name, output, word);
                return Err(name.place.error(message));
            };
            return Ok((bound, kind));
        }
        // No script has this name here, so only the first dot has a meaning. What stands before the
        // second one may be wrong itself.
        let owner = Some(Box::new(AyazReference { name: name.clone(), output: None }));
        self.bind_call(&AyazCall { owner, name: output.clone(), arguments: None })?;
        let line = ayaz_message!(4071; "The line ends here; '.' is too much.");
        Err(Self::behind(output).error(line))
    }

    /// A type and a package are nobody to whom one could say something.
    fn check_somebody(&self, call: &AyazCall, name: &AyazName) -> Result<(), AyazError> {
        self.check_one(name)?;
        if let Some(AyazDeclaration::Type(_)) = self.declaration(&name.text) {
            return Err(name.place.error(
                ayaz_message!(2040; "A type does nothing by itself. Say \
                which {name}, such as first_{own}.{command}()."; name,
                own = AyazSuggestion::small(&name.text), command = call.name),
            ));
        }
        if self.look(&name.text).is_none() && self.is_package(&name.text) {
            return Err(name.place.error(ayaz_message!(2041; "'{name}' is a package. Say whose \
                [fun:function] it is, such as first_guard.spawn()."; name)));
        }
        Ok(())
    }

    /// Whether a package ends with this word.
    fn is_package(&self, name: &str) -> bool {
        let mut packages = self.model.packages();
        packages.any(|own| own.folders.last().unwrap_or(&own.module) == name)
    }

    /// An event is what one is told. It takes nothing.
    fn no_parentheses(call: &AyazCall, given: &[AyazReference]) -> AyazError {
        let written = AyazCall { arguments: None, ..call.clone() };
        Self::behind(&call.name).error(if given.is_empty() {
            ayaz_message!(2007; "An event has no parentheses. It takes nothing, it only says that \
                it happened: {name}"; name = written)
        } else {
            ayaz_message!(2008; "An event takes nothing, it only says that it happened: {name}. \
                Let the one tell of it whom it is about, such as 'sand_gate.entered'.";
                name = written)
        })
    }

    /// Where the parentheses stand: right behind the name.
    pub(crate) fn behind(name: &AyazName) -> AyazPlace {
        let length = name.text.encode_utf16().count();
        AyazPlace { column: name.place.column + length, ..name.place.clone() }
    }

    /// Everything between the parentheses, held against what the function takes.
    fn bind_all_given(
        &mut self,
        call: &AyazCall,
        given: &[AyazReference],
        takes: &[AyazValueType],
        kind: AyazSymbolId,
    ) -> Result<Vec<AyazBoundName>, AyazError> {
        let function = format!("{}.{}", self.model.name_of(kind), call.name);
        let mut all = Vec::new();
        for (at, one) in given.iter().enumerate() {
            let (name, own) = self.bind_given(one)?;
            let any = AyazValueType::Basic(AyazBasic::Any);
            let wanted = takes.get(at).copied().unwrap_or(any);
            let truth = AyazValueType::Basic(AyazBasic::Bool);
            if own == truth && wanted != truth {
                let message =
                    ayaz_message!(4072; "'{one}' is true or false; it cannot be given here."; one);
                return Err(one.name.place.error(message));
            }
            if !self.fits(own, wanted) {
                return Err(one.name.place.error(ayaz_message!(4073; "'{function}' takes a \
                    {wanted} here, and '{one}' is a {own}."; function,
                    wanted = self.name_of_kind(wanted), one, own = self.name_of_kind(own))));
            }
            all.push(name);
        }
        if given.len() != takes.len() {
            let is = if given.len() == 1 { "is" } else { "are" };
            return Err(Self::behind(&call.name).error(ayaz_message!(4074; "'{function}' takes \
                {count}, here {is} {given}."; function, count = takes.len(), is,
                given = given.len())));
        }
        Ok(all)
    }

    /// The whole name of what is said, for the mistakes: `Door.open`.
    pub(crate) fn name_of_offer(&self, call: &AyazBoundCall) -> String {
        let offer = self.model.offer(call.offer);
        offer.map_or(String::new(), |own| format!("{}.{}", self.model.name_of(own.owner), own.name))
    }

    /// What is said: a command, a question or an event.
    pub(crate) fn kind_of(&self, call: &AyazBoundCall) -> AyazOfferKind {
        self.model.offer(call.offer).map_or(AyazOfferKind::Order, |own| own.kind)
    }
}
