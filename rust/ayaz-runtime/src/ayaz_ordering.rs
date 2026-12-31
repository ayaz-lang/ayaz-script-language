use crate::ayaz_order::{AyazBroken, AyazOutcome, AyazUnderway};
use crate::ayaz_run::AyazOpen;
use crate::ayaz_sight::{AyazSight, AyazSilence};
use crate::{
    AyazArgument, AyazFact, AyazKey, AyazMark, AyazOrder, AyazRefusal, AyazRuntime, AyazThing,
    AyazTicket, AyazWork, AyazWorker,
};
use ayaz_analyzer::AyazBoundCall;
use ayaz_lexer::AyazPlace;
use ayaz_parser::AyazResult;
use std::collections::VecDeque;
use std::sync::Arc;

/// Gives orders to the host, and hears how they went.
impl AyazRuntime {
    /// Gives one worker to every function that a script calls and that has none yet. It is for
    /// somebody who only looks on.
    pub fn on_others(
        &mut self,
        work: impl Fn(&mut AyazRuntime, &AyazOrder) -> AyazWork + Send + Sync + 'static,
    ) {
        let work: AyazWorker = Arc::new(work);
        for offer in self.without_worker() {
            self.workers.insert(offer, work.clone());
        }
    }

    /// An order for which the host needed a while is over. The scripts hear of it at the next
    /// `advance`, or as soon as something else is said.
    pub fn finish(&mut self, ticket: AyazTicket, work: AyazWork) {
        let Some(own) = self.underway.get_mut(&ticket) else { return };
        if own.outcome.is_none() {
            own.outcome = Self::outcome_of(work);
        }
    }

    /// An order tells of something on its way: an event that stands in its `fun`, such as `bent`.
    pub fn tell(&mut self, ticket: AyazTicket, event: &str) -> Result<(), AyazRefusal> {
        // Whoever has given it up listens no more.
        let Some(own) = self.underway.get_mut(&ticket) else { return Ok(()) };
        if own.tells.is_empty() {
            return Err(AyazRefusal(format!("This function has no event '{event}'.")));
        }
        if !own.tells.iter().any(|tell| tell == event) {
            return Err(AyazRefusal(format!("'{}' has no event '{event}'.", own.function)));
        }
        if let Some(told) = &mut own.told {
            told.push_back(event.to_string());
        }
        Ok(())
    }

    /// What the answer of the host means.
    fn outcome_of(work: AyazWork) -> Option<AyazOutcome> {
        match work {
            AyazWork::Done => Some(Ok(true)),
            AyazWork::NotDone => Some(Ok(false)),
            AyazWork::Broken(why) => Some(Err(AyazBroken { why, is_unsaid: false })),
            AyazWork::Later => None,
        }
    }

    /// Whether an order is over.
    pub(crate) fn is_over(&self, ticket: AyazTicket) -> bool {
        self.underway.get(&ticket).is_none_or(|own| own.outcome.is_some())
    }

    /// Gives an order. With somebody who `listens`, what is told on the way is kept for him.
    pub(crate) fn give(&mut self, run: u64, call: &AyazBoundCall, listens: bool) -> AyazTicket {
        let ticket = AyazTicket(self.next_ticket);
        self.next_ticket += 1;
        let offer = self.model.offer(call.offer);
        let tells = offer.map(|own| own.tells.iter().map(|tell| tell.text.clone()).collect());
        let function = offer.map(|own| format!("{}.{}", self.model.name_of(own.owner), own.name));
        let own = AyazUnderway {
            outcome: None,
            told: listens.then(VecDeque::new),
            tells: tells.unwrap_or_default(),
            function: function.unwrap_or_default(),
        };
        self.underway.insert(ticket, own);
        let outcome = match self.arguments(run, call) {
            Ok(given) => self.workers.get(&call.offer).cloned().map_or_else(
                || Some(Err(AyazBroken { why: "Nobody does it.".into(), is_unsaid: false })),
                |work| {
                    Self::outcome_of(work(self, &AyazOrder { ticket, offer: call.offer, given }))
                },
            ),
            Err(AyazSilence(why)) => Some(Err(AyazBroken { why, is_unsaid: true })),
        };
        // It may have been finished already, while it was given.
        if let Some(own) = self.underway.get_mut(&ticket).filter(|own| own.outcome.is_none()) {
            own.outcome = outcome;
        }
        ticket
    }

    /// What is handed over. An order can be bound to a condition, and then it has to be so.
    fn arguments(&self, run: u64, call: &AyazBoundCall) -> Result<Vec<AyazArgument>, AyazSilence> {
        let sight = self.sight_of(run);
        let names = std::iter::once(&call.owner).chain(&call.given);
        let given: Vec<_> = names.map(|name| sight.take(*name)).collect::<Result<_, _>>()?;
        let when = self.model.whens.get(&call.offer).and_then(|when| when.condition.as_ref());
        let (Some(when), Some(owner)) = (when, given.first()) else { return Ok(given) };
        let sight = AyazSight { subject: owner.thing(), ..AyazSight::new(self) };
        if sight.is(when)? {
            return Ok(given);
        }
        let offer = self.model.offer(call.offer);
        let name = offer.map(|own| own.name.text.as_str()).unwrap_or_default();
        let when = offer.and_then(|own| own.when.as_ref()).map(|own| own.to_text(&self.vocabulary));
        Err(AyazSilence(format!(
            "{}.{name}() can only be given when {}",
            owner.name,
            when.unwrap_or_default()
        )))
    }

    /// Gives an order without waiting for it.
    pub(crate) fn order(&mut self, run: u64, call: &AyazBoundCall, place: &AyazPlace) {
        self.step(run, AyazMark::Reached, place.line, None);
        let thing = self.thing_of(run, call);
        let ticket = self.give(run, call, false);
        if self.is_over(ticket) {
            self.close(run, call, place, thing, ticket, AyazResult::Flawed, None);
            return;
        }
        let (call, place) = (call.clone(), place.clone());
        self.open.push(AyazOpen { run, call, place, thing, ticket, counts: true });
        if let Some(own) = self.runs.get_mut(&run) {
            own.open += 1;
        }
    }

    /// To whom an order is given.
    pub(crate) fn thing_of(&self, run: u64, call: &AyazBoundCall) -> Option<AyazThing> {
        let sight = self.sight_of(run);
        sight.thing(call.owner)
    }

    /// An order has come to its end, well or not. `not_done` is what the script gets when it could
    /// not be done, and `way` the way on that is shown to whoever watches.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn close(
        &mut self,
        run: u64,
        call: &AyazBoundCall,
        place: &AyazPlace,
        thing: Option<AyazThing>,
        ticket: AyazTicket,
        not_done: AyazResult,
        way: Option<&str>,
    ) {
        let outcome = self.underway.remove(&ticket).and_then(|own| own.outcome);
        let outcome = outcome.unwrap_or(Ok(false));
        self.follow(call, thing, &outcome);
        let (result, why) = match outcome {
            Ok(true) => {
                if let Some(own) = self.runs.get_mut(&run) {
                    own.did.push(call.clone());
                }
                self.step(run, AyazMark::Done, place.line, way.map(str::to_string));
                return;
            }
            Ok(false) => (not_done, "not done".to_string()),
            Err(broken) => (AyazResult::Failed, broken.why),
        };
        self.worsen(run, result, format!("{}: {why}", Self::line_of(place)));
        self.step(run, Self::mark_of(result), place.line, Some(why));
    }

    /// The events that follow from how an order went. One that was never given has no end.
    pub(crate) fn follow(
        &mut self,
        call: &AyazBoundCall,
        thing: Option<AyazThing>,
        outcome: &AyazOutcome,
    ) {
        let went = match outcome {
            Ok(true) => AyazResult::Flawless,
            Ok(false) => AyazResult::Flawed,
            Err(broken) if broken.is_unsaid => return,
            Err(_) => AyazResult::Failed,
        };
        let tree = self.tree.clone();
        let (Some(ends), Some(thing)) = (tree.ends.get(&call.offer), thing) else { return };
        for &event in ends {
            let when = self.model.whens.get(&event);
            let is_so = when.and_then(|when| when.after.as_ref());
            let is_so = is_so.is_some_and(|(_, results)| results.contains(&went));
            if is_so && self.has_event(&thing, event) && self.is_now(event, &thing) {
                let fact = AyazFact { owner: thing.clone(), offer: event, about: Vec::new() };
                self.events.push_back(AyazKey::Fact(fact));
            }
        }
    }
}
