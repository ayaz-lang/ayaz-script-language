use crate::ayaz_flow::AyazFlow;
use crate::{
    AyazBinder, AyazBoundAbout, AyazBoundCall, AyazBoundChoice, AyazBoundCondition, AyazBoundEach,
    AyazBoundMany, AyazBoundName, AyazDeclaration, AyazLocal, AyazOfferKind, AyazSymbolId,
    AyazValueType,
};
use ayaz_lexer::{AyazError, AyazKeyword, AyazPlace, ayaz_message, ayaz_phrase};
use ayaz_parser::{
    AyazCall, AyazChoice, AyazEach, AyazEachSource, AyazName, AyazOrder, AyazScript,
};

/// Binds whatever goes through many things: `each`, a `measure many`, and a `trigger` that asks
/// which one it was.
impl AyazBinder<'_> {
    /// Somebody who has many things, and of which type they are.
    pub(crate) fn bind_many(
        &mut self,
        call: &AyazCall,
    ) -> Result<(AyazBoundCall, AyazSymbolId), AyazError> {
        let bound = self.bind_call(call)?;
        let AyazOfferKind::Many(kind) = self.kind_of(&bound) else {
            let name = self.name_of_offer(&bound);
            let message =
                ayaz_message!(4082; "'{name}' does not give many things to go through."; name);
            return Err(call.place().error(message));
        };
        self.may_be_any_of(kind);
        Ok((bound, kind))
    }

    /// Whoever goes through many things of a type may meet each one that stands behind a `def`, so
    /// none of them is there for nothing.
    fn may_be_any_of(&mut self, kind: AyazSymbolId) {
        let things = self.model.symbols().filter(|(_, own)| own.declaration.as_choice().is_none());
        let things = things.filter_map(|(id, own)| Some((id, own.own.kind?)));
        let things = things.filter(|(_, own)| self.model.line_of(*own).contains(&kind));
        for id in things.map(|(id, _)| id).collect::<Vec<_>>() {
            if let Some(own) = self.model.symbol_mut(id) {
                own.is_used = true;
            }
        }
    }

    /// `each`: finds where they come from, and gives each of them a name for the lines inside.
    pub(crate) fn bind_each(
        &mut self,
        own: &AyazEach,
        place: &AyazPlace,
    ) -> Result<AyazBoundEach, AyazError> {
        let (source, kind) = self.bind_each_source(&own.source)?;
        let name = &own.name;
        let script = self.script.as_ref();
        let is_taken = script.is_some_and(|script| {
            script.known(&name.text).is_some() || script.start(&name.text).is_some()
        });
        if is_taken || self.look(&name.text).is_some() {
            let message =
                ayaz_message!(2045; "'{name}' is a name already. One name is one thing."; name);
            return Err(name.place.error(message));
        }
        if AyazFlow::is_endless(&own.inside) {
            let [each, repeat] =
                [AyazKeyword::Each, AyazKeyword::Repeat].map(|word| self.word(word));
            return Err(place
                .error(ayaz_message!(3058; "Only the first of them would ever get his \
                turn, because the '{repeat}' in this '{each}' goes on for ever."; repeat, each)));
        }
        let local = script.map_or(0, |script| script.locals.len());
        if let Some(script) = &mut self.script {
            let kind = AyazValueType::Thing(kind);
            script.locals.push(AyazLocal { name: name.clone(), kind, is_used: false });
            script.open.push(local);
        }
        let sure = self.sure();
        let inside = self.bind_again(&own.inside)?;
        // Maybe there is nobody, so nothing of it is sure below.
        self.set_sure(sure);
        if let Some(script) = &mut self.script {
            script.open.pop();
        }
        Ok(AyazBoundEach { local, source, inside })
    }

    /// Where they come from, and of which type they are.
    fn bind_each_source(
        &mut self,
        source: &AyazEachSource,
    ) -> Result<(AyazBoundMany, AyazSymbolId), AyazError> {
        Ok(match source {
            AyazEachSource::Things(call) => {
                let (bound, kind) = self.bind_many(call)?;
                (AyazBoundMany::Things(bound), kind)
            }
            AyazEachSource::Choice(name) => {
                let (id, kind) = self.bind_choice_name(name)?;
                (AyazBoundMany::Choice(id), kind)
            }
        })
    }

    /// Behind `from` stands a name alone. It has to be a `measure many`.
    fn bind_choice_name(
        &mut self,
        name: &AyazName,
    ) -> Result<(AyazSymbolId, AyazSymbolId), AyazError> {
        let [measure, many] = [AyazKeyword::Measure, AyazKeyword::Many].map(|word| self.word(word));
        let what = ayaz_phrase!("a '{measure} {many}'"; measure, many);
        let is_choice = |own: &AyazDeclaration| own.as_choice().is_some();
        let id = self.model.find(self.page, name, &what, is_choice)?;
        // What it gives was looked at where it stands.
        let kind = self.model.symbol(id).and_then(|own| own.own.kind);
        Ok((
            id,
            kind.ok_or_else(|| name.place.error(ayaz_message!(4083; "This is not finished.")))?,
        ))
    }

    /// `measure many Wolf strongest_wolf`. What comes back second is the type.
    pub fn bind_choice(
        &mut self,
        own: &AyazChoice,
    ) -> Result<(AyazBoundChoice, AyazSymbolId), AyazError> {
        let is_type = |own: &AyazDeclaration| own.as_type().is_some();
        let wanted = self.model.find(self.page, &own.kind, "a type", is_type)?;
        // The parser has told what is wrong with it.
        let Some(chosen) = &own.origin else {
            return Err(own.name.place.error(ayaz_message!(4083; "This is not finished.")));
        };
        self.check_subject(&chosen.subject)?;
        let (source, kind) = self.bind_many(&chosen.source)?;
        if !self.fits(AyazValueType::Thing(kind), AyazValueType::Thing(wanted)) {
            let [measure, many] =
                [AyazKeyword::Measure, AyazKeyword::Many].map(|word| self.word(word));
            let gives = self.model.name_of(kind);
            return Err(own.kind.place.error(
                ayaz_message!(4084; "These are many {gives}, not many \
                {own}: {measure} {many} {gives} {name}"; gives, own = own.kind, measure, many,
                name = own.name),
            ));
        }
        self.subject = Some((chosen.subject.text.clone(), AyazValueType::Thing(kind)));
        let filter = chosen.filter.as_ref().map(|(filter, place)| {
            let bound = self.bind_condition(filter)?;
            self.check_zero(&bound, place).map(|()| bound)
        });
        let order = chosen.order.as_ref().map(|order| self.bind_order_by(order));
        self.subject = None;
        let (filter, order) = (filter.transpose()?, order.transpose()?);
        Ok((AyazBoundChoice { source, filter, order, limit: chosen.limit }, wanted))
    }

    /// The name for each of them is a new one.
    pub(crate) fn check_subject(&self, subject: &AyazName) -> Result<(), AyazError> {
        if self.look(&subject.text).is_none() {
            return Ok(());
        }
        let message = ayaz_message!(2045; "'{name}' is a name already. One name is one thing.";
            name = subject);
        Err(subject.place.error(message))
    }

    /// `order wolf.health() descend`: a number that every one of them has.
    fn bind_order_by(
        &mut self,
        (order, call): &(AyazOrder, AyazCall),
    ) -> Result<(AyazOrder, AyazBoundCall), AyazError> {
        self.bind_answer(call)?;
        let bound = self.bind_call(call)?;
        let is_about = bound.owner == AyazBoundName::Subject;
        if is_about || bound.given.contains(&AyazBoundName::Subject) {
            return Ok((*order, bound));
        }
        let name = self.subject.as_ref().map(|(name, _)| name.as_str()).unwrap_or_default();
        Err(call.place().error(ayaz_message!(4085; "This is the same for all of them, so it puts \
            nobody in order. Ask something about '{name}'."; name)))
    }

    /// What to say when somebody takes many things for one value.
    pub(crate) fn check_one(&self, name: &AyazName) -> Result<(), AyazError> {
        if self.declaration(&name.text).is_none_or(|own| own.as_choice().is_none()) {
            return Ok(());
        }
        let [each, from] = [AyazKeyword::Each, AyazKeyword::From].map(|word| self.word(word));
        Err(name
            .place
            .error(ayaz_message!(4086; "'{name}' gives many things, not one. Go through \
            them: {each} x {from} {name}"; name, each, from)))
    }

    /// Whom a `trigger` is about when it listens to many, and where they come from.
    pub(crate) fn bind_about(
        &mut self,
        script: &AyazScript,
    ) -> Result<Option<(AyazLocal, AyazBoundAbout)>, AyazError> {
        let Some(about) = &script.about else { return Ok(None) };
        let (source, kind) = self.bind_each_source(&about.source)?;
        let (name, is_passed) = (about.name.clone(), about.is_passed);
        self.check_subject(&name)?;
        // Whoever is handed over has to be needed by somebody.
        let own = AyazLocal { name, kind: AyazValueType::Thing(kind), is_used: !is_passed };
        Ok(Some((own, AyazBoundAbout { source, is_passed })))
    }

    /// Behind the `when` stands what happens to that one, and nothing else.
    pub(crate) fn check_about(
        &self,
        condition: &AyazBoundCondition,
        name: &AyazName,
        place: &AyazPlace,
    ) -> Result<(), AyazError> {
        let word = |keyword| self.word(keyword);
        Err(place.error(match condition {
            AyazBoundCondition::Happens(call) if call.owner == AyazBoundName::Local(0) => {
                return Ok(());
            }
            AyazBoundCondition::Any(all) if condition.has_moment() => {
                return all.iter().try_for_each(|one| self.check_about(one, name, place));
            }
            AyazBoundCondition::Happens(_) | AyazBoundCondition::Ends(..) => ayaz_message!(3059;
                "Here stands what happens to '{name}'. When something else happens, nobody knew \
                which one is meant. That gets a script of its own."; name),
            _ => ayaz_message!(3060; "Behind '{when}' stands only an event, such as {name}.died. \
                What stays so is chosen by a '{measure} {many}', and its name stands behind \
                '{from}'."; when = word(AyazKeyword::When), name,
                measure = word(AyazKeyword::Measure), many = word(AyazKeyword::Many),
                from = word(AyazKeyword::From)),
        }))
    }

    /// Something has a name in a script, and nobody speaks of it.
    pub(crate) fn unused_local(&self, script: &AyazScript, unused: &AyazLocal) -> AyazError {
        let name = &unused.name;
        let about = script.about.as_ref().filter(|own| own.name == *name);
        let Some(about) = about else { return name.place.error(Self::never_used(&name.text)) };
        let pass = self.word(AyazKeyword::Pass);
        name.place.error(match about.source {
            AyazEachSource::Things(_) => ayaz_message!(3061; "'{name}' is handed over, and nobody \
                needs him. Use him, or take '{pass}' away."; name, pass),
            AyazEachSource::Choice(_) => ayaz_message!(3062; "'{name}' is handed over, and nobody \
                needs him. Whether there is somebody at all is asked by a '{measure} {truth}'.";
                name, measure = self.word(AyazKeyword::Measure),
                truth = self.vocabulary.spelling_of(ayaz_lexer::AyazBasic::Bool)),
        })
    }
}
