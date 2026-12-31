use crate::{AyazFact, AyazOrder, AyazRuntime, AyazThing, AyazWork};
use ayaz_analyzer::{AyazOfferId, AyazOfferKind, AyazSymbolId};
use ayaz_lexer::AyazNumber;
use std::fmt::{Display, Formatter, Result as Written};
use std::sync::Arc;
use std::time::Duration;

/// The host has said something that means nothing, and this says why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazRefusal(pub String);

impl Display for AyazRefusal {
    /// Only the words.
    fn fmt(&self, out: &mut Formatter) -> Written {
        out.write_str(&self.0)
    }
}

impl std::error::Error for AyazRefusal {}

/// The place from which the host speaks. A short name means the one that is at home here.
///
/// What it does not find here it does not look for elsewhere. A solution that somebody brings later
/// may have a `bow` too, and a program that worked yesterday must not break because of it. Whoever
/// means somebody else says the whole address: `@hunting.@weapon.bow.drawn`.
pub struct AyazHome<'a> {
    /// To whom he speaks.
    pub(crate) runtime: &'a mut AyazRuntime,
    /// Where he stands.
    pub(crate) package: &'a str,
}

/// What was meant by a line such as `door.is_near(gate)`.
pub(crate) enum AyazSaid {
    /// One line of the notebook.
    Fact(AyazFact),
    /// One answer for all things of a type: `Door.is_open()`.
    OfAll(AyazOfferId),
}

/// What the host wants to say. Not every answer fits to every question.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum AyazSort {
    /// Something happens.
    Event,
    /// Yes or no.
    Question,
    /// A number or a time.
    Number,
    /// Who is there.
    Many,
}

impl<'a> AyazHome<'a> {
    /// Stands in a package.
    pub(crate) fn new(runtime: &'a mut AyazRuntime, package: &'a str) -> Self {
        Self { runtime, package }
    }

    /// Gives a function its work, such as `Door.open`.
    pub fn on(
        &mut self,
        function: &str,
        work: impl Fn(&mut AyazRuntime, &AyazOrder) -> AyazWork + Send + Sync + 'static,
    ) -> Result<(), AyazRefusal> {
        let offer = self.function(function);
        let nobody = || AyazRefusal(format!("The project has no function '{function}'."));
        self.runtime.workers.insert(offer.ok_or_else(nobody)?, Arc::new(work));
        Ok(())
    }

    /// The command with this name. It is given where it is declared.
    fn function(&self, function: &str) -> Option<AyazOfferId> {
        let (kind, name) = function.rsplit_once('.')?;
        let model = &self.runtime.model;
        let offer = *model.symbol(self.kind(kind)?)?.own.offers.get(name)?;
        let offer = model.root(offer);
        (model.offer(offer)?.kind == AyazOfferKind::Order).then_some(offer)
    }

    /// Something has happened: `door.knocked`.
    pub fn fire(&mut self, happened: &str) -> Result<(), AyazRefusal> {
        let AyazSaid::Fact(fact) = self.read(happened, AyazSort::Event)? else { return Ok(()) };
        self.runtime.check_running()?;
        if self.runtime.is_at_the_door() {
            self.runtime.wait_at_the_door(|runtime| runtime.happen(fact));
        } else {
            self.runtime.happen(fact);
        }
        Ok(())
    }

    /// The answer to a question from now on: `door.is_open()`. With a type in front,
    /// `Door.is_open()`, it counts for all of them that have no answer of their own.
    pub fn set(&mut self, question: &str, is_so: bool) -> Result<(), AyazRefusal> {
        let said = self.read(question, AyazSort::Question)?;
        self.write(said, u32::from(is_so).into());
        Ok(())
    }

    /// A number from now on, or a time in seconds: `horse.hunger()`.
    pub fn set_number(&mut self, question: &str, number: AyazNumber) -> Result<(), AyazRefusal> {
        let said = self.read(question, AyazSort::Number)?;
        // A host may say how hungry the horse is in every picture. That must not fill the door.
        let is_new = !self.runtime.stands(&said, number);
        if is_new || !self.runtime.is_at_the_door() || !self.runtime.hold.door.is_empty() {
            self.write(said, number);
        }
        Ok(())
    }

    /// The same for a program that counts in floating point, as games do.
    pub fn set_float(&mut self, question: &str, number: f64) -> Result<(), AyazRefusal> {
        let own = AyazNumber::from_float(number);
        let own = own.ok_or_else(|| AyazRefusal(format!("{number} is too big for '{question}'.")));
        self.set_number(question, own?)
    }

    /// A time from now on.
    pub fn set_time(&mut self, question: &str, time: Duration) -> Result<(), AyazRefusal> {
        self.set_number(question, AyazRuntime::seconds(time))
    }

    /// The things that somebody has from now on: `gate.guards()`, and their names. A thing needs no
    /// `def`; its name is known as long as somebody has it.
    pub fn set_things(&mut self, question: &str, things: &[&str]) -> Result<(), AyazRefusal> {
        let AyazSaid::Fact(fact) = self.read(question, AyazSort::Many)? else { return Ok(()) };
        let model = self.runtime.model.clone();
        let Some(AyazOfferKind::Many(gives)) = model.offer(fact.offer).map(|own| own.kind) else {
            return Ok(());
        };
        let mut now = Vec::new();
        for name in things {
            if name.is_empty() || name.contains(['(', ')', ',', ' ', '.']) && !name.starts_with('@')
            {
                let message = format!("'{name}' cannot be the name of a thing.");
                return Err(AyazRefusal(message));
            }
            let thing = self.thing(name).unwrap_or_else(|| AyazThing::Named(Arc::from(*name)));
            let own = self.runtime.memory.kind_of(&model, &thing);
            let is_one = own.is_none_or(|own| {
                model.line_of(own).contains(&gives) || model.line_of(gives).contains(&own)
            });
            if !is_one {
                return Err(AyazRefusal(format!("'{name}' is no {}.", model.name_of(gives))));
            }
            if !now.contains(&thing) {
                now.push(thing);
            }
        }
        if self.runtime.is_at_the_door() {
            self.runtime.wait_at_the_door(move |runtime| runtime.write_things(fact, gives, now));
        } else {
            self.runtime.write_things(fact, gives, now);
        }
        Ok(())
    }

    /// Writes one answer, for one or for all.
    fn write(&mut self, said: AyazSaid, answer: AyazNumber) {
        if self.runtime.is_stopped {
            return;
        }
        if self.runtime.is_at_the_door() {
            self.runtime.wait_at_the_door(move |runtime| runtime.write_said(said, answer));
        } else {
            self.runtime.write_said(said, answer);
        }
    }

    /// Finds out what is meant by a line.
    pub(crate) fn read(&self, text: &str, sort: AyazSort) -> Result<AyazSaid, AyazRefusal> {
        let (front, given) = Self::cut(text)?;
        let dot = front.rsplit_once('.').map(|(owner, name)| (owner.trim(), name.trim()));
        let (owner, name) = dot.ok_or_else(|| Self::not_written(text))?;
        if let (Some(kind), true) =
            (self.kind(owner), matches!(sort, AyazSort::Question | AyazSort::Number))
        {
            return self.read_of_all(kind, name, given.as_deref(), sort);
        }
        let find = |name: &str| self.thing(name).ok_or_else(|| self.nobody_knows(name));
        let owner_thing = find(owner)?;
        let about: Vec<_> =
            given.iter().flatten().map(|name| find(name)).collect::<Result<_, _>>()?;
        let model = &self.runtime.model;
        let kind = self.runtime.memory.kind_of(model, &owner_thing);
        let kind = kind.ok_or_else(|| self.nobody_knows(owner))?;
        let offer = model.offer_of(kind, name).filter(|&id| self.fits(id, sort));
        let offer = offer.ok_or_else(|| self.has_none(kind, name, sort))?;
        let function = || format!("{}.{name}", model.name_of(kind));
        if (sort == AyazSort::Event) == given.is_some() {
            return Err(AyazRefusal(if given.is_none() {
                format!("'{}' is asked with parentheses: {}().", function(), text.trim())
            } else {
                format!("'{}' is an event and has no parentheses: {owner}.{name}.", function())
            }));
        }
        self.check_follows(offer, text)?;
        self.check_about(offer, &about, &function())?;
        Ok(AyazSaid::Fact(AyazFact { owner: owner_thing, offer, about }))
    }

    /// Cuts `door.is_near(gate)` into what stands in front of the parentheses and what stands
    /// between them.
    fn cut(text: &str) -> Result<(&str, Option<Vec<&str>>), AyazRefusal> {
        let text = text.trim();
        let Some((front, rest)) = text.split_once('(') else { return Ok((text, None)) };
        let given = rest.strip_suffix(')').ok_or_else(|| Self::not_written(text))?;
        let given = given.split(',').map(str::trim).filter(|name| !name.is_empty());
        Ok((front, Some(given.collect())))
    }

    /// The line does not look like one.
    pub(crate) fn not_written(text: &str) -> AyazRefusal {
        AyazRefusal(format!(
            "'{text}' is written neither like sand_gate.entered nor like first_guard.sleeps()."
        ))
    }

    /// `Door.is_open()`: one answer for all of them. It is said where the question is declared.
    fn read_of_all(
        &self,
        kind: AyazSymbolId,
        name: &str,
        given: Option<&[&str]>,
        sort: AyazSort,
    ) -> Result<AyazSaid, AyazRefusal> {
        let model = &self.runtime.model;
        let own = model.name_of(kind);
        let offer = model.offer_of(kind, name).filter(|&id| self.fits(id, sort));
        let offer = offer.ok_or_else(|| {
            let what = if sort == AyazSort::Number { "number" } else { "question" };
            AyazRefusal(format!("{own} has no {what} '{name}'."))
        })?;
        let is_own = model.symbol(kind).is_some_and(|own| own.own.offers.contains_key(name));
        if !is_own {
            let owner = model.offer(offer).map(|own| model.name_of(own.owner)).unwrap_or_default();
            return Err(AyazRefusal(format!(
                "'{name}' stands in {owner}. Say it there: {owner}.{name}()"
            )));
        }
        if given.is_none_or(|given| !given.is_empty()) {
            return Err(AyazRefusal(format!(
                "What counts for all of them has nothing in its parentheses: {own}.{name}()"
            )));
        }
        Ok(AyazSaid::OfAll(offer))
    }
}
