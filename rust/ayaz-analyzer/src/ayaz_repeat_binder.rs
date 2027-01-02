use crate::ayaz_flow::AyazFlow;
use crate::{AyazBinder, AyazBoundCondition, AyazBoundName, AyazBoundRepeat};
use ayaz_lexer::{AyazBasic, AyazError, AyazKeyword, AyazPlace, AyazUnit, ayaz_message};
use ayaz_parser::{AyazCondition, AyazReference, AyazRepeat};

/// Binds what is done again and again.
impl AyazBinder<'_> {
    /// Finds the names in the order in which they stand on the page. What stands below is asked
    /// after the first round, so there one knows what was awaited in it.
    pub(crate) fn bind_repeat(
        &mut self,
        own: &AyazRepeat,
        place: &AyazPlace,
    ) -> Result<AyazBoundRepeat, AyazError> {
        let may_count = own.until.is_some();
        let (mut turns, mut until, mut within) = (None, None, None);
        if own.below.is_none() {
            until = self.bind_goal(own.until.as_ref(), place)?;
            turns = self.bind_turns(own.turns.as_ref())?;
            within = self.bind_limit(own.within.as_ref(), may_count)?;
        }
        let sure = self.sure();
        let inside = self.bind_again(&own.inside)?;
        if own.below.is_some() {
            until = self.bind_goal(own.until.as_ref(), place)?;
            turns = self.bind_turns(own.turns.as_ref())?;
            within = self.bind_limit(own.within.as_ref(), may_count)?;
        } else {
            // Maybe nobody ever goes in, so nothing of it is sure below.
            self.set_sure(sure);
        }
        if !AyazFlow::rests(&own.inside) {
            use AyazKeyword::{Await, Repeat, Wait};
            let [again, repeat, wait] = [Await, Repeat, Wait].map(|word| self.word(word));
            return Err(place.error(
                ayaz_message!(3067; "This would go round without a rest, and \
                nobody else would ever get his turn. In '{repeat}' stands a '{wait}' or an \
                '{again}', on every way through it."; repeat, wait, again),
            ));
        }
        Ok(AyazBoundRepeat { turns, until, below: own.below.clone(), within, inside })
    }

    /// What has to be so before it is over.
    fn bind_goal(
        &mut self,
        goal: Option<&AyazCondition>,
        place: &AyazPlace,
    ) -> Result<Option<AyazBoundCondition>, AyazError> {
        let Some(goal) = goal else { return Ok(None) };
        let bound = self.bind_condition(goal)?;
        if bound.has_moment() {
            let repeat = self.word(AyazKeyword::Repeat);
            return Err(goal.place().unwrap_or(place).error(
                ayaz_message!(3068; "An event is over \
                in a moment, and '{repeat}' looks only between two rounds. Ask a question here; \
                it stays true."; repeat),
            ));
        }
        self.check_zero(&bound, goal.place().unwrap_or(place))?;
        Ok(Some(bound))
    }

    /// How often.
    fn bind_turns(
        &mut self,
        turns: Option<&AyazReference>,
    ) -> Result<Option<AyazBoundName>, AyazError> {
        let Some(turns) = turns else { return Ok(None) };
        let (bound, basic) = self.bind_value_of(turns)?;
        let place = &turns.name.place;
        let [turn, within] =
            [self.vocabulary.spelling_of(AyazUnit::Turn), self.word(AyazKeyword::Within)];
        match basic {
            AyazBasic::Number => {}
            AyazBasic::Time => {
                return Err(place.error(
                    ayaz_message!(4101; "'{turns}' is a time. How often stands \
                    here, 'push_count.{turn}'; how long it may take stands behind it, '{within} \
                    {turns}'."; turns, turn, within),
                ));
            }
            _ => {
                return Err(
                    place.error(ayaz_message!(4099; "'{name}' is not a number."; name = turns))
                );
            }
        }
        let number = self.constant(bound);
        match number.and_then(|number| number.is_no_count(&turns.to_string())) {
            Some(why) => Err(place.error(why)),
            None => Ok(Some(bound)),
        }
    }

    /// How long it may take. Whoever `may_count` may have meant how often.
    fn bind_limit(
        &mut self,
        time: Option<&AyazReference>,
        may_count: bool,
    ) -> Result<Option<AyazBoundName>, AyazError> {
        let Some(time) = time else { return Ok(None) };
        let (_, basic) = self.bind_value_of(time)?;
        if basic == AyazBasic::Number && may_count {
            return Err(time.name.place.error(
                ayaz_message!(4102; "'{time}' is a number. How often \
                is said with its unit: {time}.{turn}"; time,
                turn = self.vocabulary.spelling_of(AyazUnit::Turn)),
            ));
        }
        self.bind_time(time).map(Some)
    }
}
