use crate::ayaz_run::{AyazFrame, AyazThrough};
use crate::ayaz_sight::{AyazSight, AyazSilence};
use crate::{AyazFact, AyazMark, AyazRuntime, AyazStep, AyazThing};
use ayaz_analyzer::{
    AyazBoundAction, AyazBoundBlock, AyazBoundChoice, AyazBoundEach, AyazBoundMany,
    AyazBoundStatement, AyazWay,
};
use ayaz_lexer::AyazPlace;
use ayaz_parser::AyazOrder;
use std::borrow::Cow;

/// Does something for each of many: `each`.
impl AyazRuntime {
    /// Enters an `each`. Who is there is looked at once: whoever comes later is not among them.
    pub(crate) fn begin_through(
        &mut self,
        number: u64,
        place: &AyazPlace,
        each: &AyazBoundEach,
        (block, at): (&AyazBoundBlock, usize),
    ) -> Option<AyazThrough> {
        let (source, mut left) = match self.sight_of(number).many(&each.source) {
            Ok((source, all)) => (source, all.into_owned()),
            Err(AyazSilence(why)) => {
                self.step(number, AyazMark::Reached, place.line, None);
                self.fail(number, place, place, why);
                return None;
            }
        };
        left.reverse();
        let (block, turns) = (block.clone(), self.memory.turns);
        Some(AyazThrough { block, at, source, left, turns, has_begun: false })
    }

    /// The next one has his turn, or it is done.
    pub(crate) fn go_through(&mut self, number: u64, mut own: AyazThrough) {
        let block = own.block.clone();
        let Some(AyazBoundStatement { place, action }) = block.get(own.at) else { return };
        let AyazBoundAction::Each(each) = action else { return };
        self.pass_over_gone(&mut own);
        let next = own.left.pop();
        self.show_turn(number, place, next.as_ref());
        let Some(next) = next else { return };
        own.has_begun = true;
        self.give_turn(number, each, &next);
        self.enter(number, AyazFrame::Through(Box::new(own)));
        self.enter(number, AyazFrame::Block(each.inside.clone(), 0));
    }

    /// Shows whose turn it is, to whoever watches.
    fn show_turn(&self, number: u64, place: &AyazPlace, next: Option<&AyazThing>) {
        let line = place.line;
        self.step(number, AyazMark::Reached, line, None);
        let who = next.map(|thing| self.name_of(thing).to_string());
        let text = Some(AyazWay::of_each(next.is_some()).to_string());
        self.show(number, |step| AyazStep { mark: AyazMark::Done, line, text, who, ..step });
    }

    /// Whoever has gone meanwhile has no turn any more.
    fn pass_over_gone(&self, own: &mut AyazThrough) {
        if own.turns == self.memory.turns {
            return;
        }
        own.turns = self.memory.turns;
        let there = self.memory.things(&own.source);
        own.left.retain(|thing| there.contains(thing));
    }

    /// From here on the name in the `each` stands for this one.
    fn give_turn(&mut self, number: u64, each: &AyazBoundEach, thing: &AyazThing) {
        let argument = self.argument_of(thing);
        let run = self.runs.get_mut(&number);
        if let Some(slot) = run.and_then(|run| run.given.get_mut(each.local)) {
            *slot = Some(argument);
        }
    }

    /// The same in `finally`, where nothing waits and nobody is held.
    pub(crate) fn finish_each(&mut self, number: u64, place: &AyazPlace, each: &AyazBoundEach) {
        let block: AyazBoundBlock = [].into();
        let Some(mut own) = self.begin_through(number, place, each, (&block, 0)) else { return };
        loop {
            self.pass_over_gone(&mut own);
            let next = own.left.pop();
            self.show_turn(number, place, next.as_ref());
            let Some(next) = next else { return };
            self.give_turn(number, each, &next);
            self.finish_lines(number, &each.inside);
        }
    }
}

impl<'a> AyazSight<'a> {
    /// Whose they are, and all of them in their order.
    pub fn many(
        &self,
        source: &AyazBoundMany,
    ) -> Result<(AyazFact, Cow<'a, [AyazThing]>), AyazSilence> {
        let (call, choice) = match source {
            AyazBoundMany::Things(call) => (call, None),
            AyazBoundMany::Choice(id) => {
                let choice = self.runtime.model.choices.get(id);
                let choice = choice.ok_or_else(|| AyazSilence("nobody is meant".to_string()))?;
                (&choice.source, Some(choice))
            }
        };
        let fact = self.fact(call).ok_or_else(|| AyazSilence("nobody is meant".to_string()))?;
        let all = self.runtime.memory.things(&fact);
        let all = match choice {
            Some(choice) => Cow::Owned(self.choose(choice, all)?),
            None => Cow::Borrowed(all),
        };
        Ok((fact, all))
    }

    /// Those whom a `measure many` chooses. Of two with the same number, the one goes first who
    /// stood first.
    fn choose(
        &self,
        choice: &AyazBoundChoice,
        all: &[AyazThing],
    ) -> Result<Vec<AyazThing>, AyazSilence> {
        let mut found = Vec::new();
        for thing in all {
            let sight = AyazSight { subject: Some(thing), ..*self };
            if !choice.filter.as_ref().map_or(Ok(true), |filter| sight.is(filter))? {
                continue;
            }
            let number = choice.order.as_ref().map(|(_, call)| sight.answer(call)).transpose()?;
            found.push((number, thing.clone()));
        }
        match choice.order {
            Some((AyazOrder::Up, _)) => found.sort_by_key(|(number, _)| *number),
            Some((AyazOrder::Down, _)) => found.sort_by(|(one, _), (two, _)| two.cmp(one)),
            None => {}
        }
        let most = choice.limit.and_then(|most| usize::try_from(most).ok());
        found.truncate(most.unwrap_or(usize::MAX));
        Ok(found.into_iter().map(|(_, thing)| thing).collect())
    }
}
