use crate::ayaz_flow::AyazFlow;
use crate::ayaz_moment_check::AyazMomentCheck;
use crate::ayaz_script_scope::AyazSure;
use crate::{
    AyazBinder, AyazBoundAction, AyazBoundBlock, AyazBoundCall, AyazBoundCase, AyazBoundName,
    AyazBoundStatement, AyazBoundTold, AyazOfferKind,
};
use ayaz_lexer::{
    AyazBasic, AyazError, AyazKeyword, AyazMessage, AyazPlace, ayaz_message, ayaz_phrase,
};
use ayaz_parser::{
    AyazAction, AyazBranch, AyazCall, AyazCase, AyazCondition, AyazName, AyazOn, AyazReference,
    AyazResult, AyazStatement, AyazSuggestion,
};
use std::collections::HashSet;

/// What is sure at one place of a script.
type AyazSureSet = HashSet<AyazSure>;

/// Binds what a script does, line by line.
impl AyazBinder<'_> {
    /// Several lines, one after the other. What one of them has started, the next one knows.
    pub(crate) fn bind_all(&mut self, all: &[AyazStatement]) -> Result<AyazBoundBlock, AyazError> {
        let mut bound = Vec::new();
        for (at, one) in all.iter().enumerate() {
            if AyazFlow::is_endless(all.get(..at).unwrap_or_default()) {
                return Err(one.place.error(self.nobody_comes_here()));
            }
            let action = self.bind_action(one)?;
            bound.push(AyazBoundStatement { place: one.place.clone(), action });
        }
        Ok(bound.into())
    }

    /// Above stands a `repeat` that has no end.
    fn nobody_comes_here(&self) -> AyazMessage {
        use AyazKeyword::{Finally, Repeat, Until};
        let [last, repeat, until] = [Finally, Repeat, Until].map(|word| self.word(word));
        ayaz_message!(3089; "Nobody ever comes here: the '{repeat}' above goes on for ever. Say \
            behind it how long, '{repeat} {until}' and a question, or how often, {repeat} \
            push_count.{turn}. What is done at the end stands in '{last}'."; repeat, until,
            turn = self.vocabulary.spelling_of(ayaz_lexer::AyazUnit::Turn), last)
    }

    /// One line, with all that stands inside of it.
    fn bind_action(&mut self, one: &AyazStatement) -> Result<AyazBoundAction, AyazError> {
        use AyazBoundAction as Bound;
        let place = &one.place;
        Ok(match &one.action {
            AyazAction::Call(call) => Bound::Call(self.bind_order(call)?),
            AyazAction::WaitTime(time) => Bound::WaitTime(self.bind_time(time)?),
            AyazAction::WaitUntil(condition) => {
                let bound = self.bind_condition(condition)?;
                let start = condition.place().unwrap_or(place);
                self.moment(start).happens(&bound)?;
                self.check_zero(&bound, place)?;
                Bound::WaitUntil(bound.into())
            }
            AyazAction::AwaitCall { call, within, on } => {
                let call = self.bind_order(call)?;
                let within = within.as_ref().map(|time| self.bind_time(time)).transpose()?;
                let on = self.bind_told(&call, on)?;
                Bound::AwaitCall { call, within, on }
            }
            AyazAction::AwaitScript { start, on } => {
                let script = self.declaration(&start.script.text);
                if !script.is_some_and(|own| own.as_script().is_some()) {
                    return Err(self.nothing_to_await(&start.script));
                }
                let number = self.bind_start(start, false)?;
                Bound::AwaitScript(number, self.bind_awaited(number, on)?)
            }
            AyazAction::AwaitTask { task, on } => {
                let number = self.bind_task(task)?;
                Bound::AwaitScript(number, self.bind_awaited(number, on)?)
            }
            AyazAction::Task(start) => {
                self.check_task_once(place)?;
                Bound::Task(self.bind_start(start, true)?)
            }
            AyazAction::On(on) => Bound::On(self.bind_cases(None, on)?),
            AyazAction::If(branches, otherwise) => self.bind_if(branches, otherwise)?,
            AyazAction::Each(each) => Bound::Each(Box::new(self.bind_each(each, place)?)),
            AyazAction::Repeat(repeat) => Bound::Repeat(Box::new(self.bind_repeat(repeat, place)?)),
        })
    }

    /// `if`, every `else if`, and the `else`.
    fn bind_if(
        &mut self,
        branches: &[AyazBranch],
        otherwise: &[AyazStatement],
    ) -> Result<AyazBoundAction, AyazError> {
        let sure = self.sure();
        let mut all = Vec::new();
        for branch in branches {
            let condition = self.bind_question_of_if(&branch.condition, &branch.place)?;
            all.push((branch.place.clone(), condition, self.bind_all(&branch.inside)?));
            // Whoever comes to the next question has not been in there.
            self.set_sure(sure.clone());
        }
        let otherwise = self.bind_all(otherwise)?;
        self.set_sure(sure);
        Ok(AyazBoundAction::If(all, otherwise))
    }

    /// What is sure here.
    pub(crate) fn sure(&self) -> AyazSureSet {
        self.script.as_ref().map(|own| own.sure.clone()).unwrap_or_default()
    }

    /// Goes back to what was sure at another place.
    pub(crate) fn set_sure(&mut self, sure: AyazSureSet) {
        if let Some(own) = &mut self.script {
            own.sure = sure;
        }
    }

    /// Whoever asks what happens in a moment.
    pub(crate) fn moment<'p>(&'p self, place: &'p AyazPlace) -> AyazMomentCheck<'p> {
        AyazMomentCheck { vocabulary: self.vocabulary, place }
    }

    /// Something is told to somebody. It has to be a command.
    pub(crate) fn bind_order(&mut self, call: &AyazCall) -> Result<AyazBoundCall, AyazError> {
        let bound = self.bind_call(call)?;
        use AyazKeyword::{If, Trigger, Until, Wait};
        let [test, trigger, until, wait] = [If, Trigger, Until, Wait].map(|word| self.word(word));
        let what = match self.kind_of(&bound) {
            AyazOfferKind::Order => return Ok(bound),
            AyazOfferKind::Event => {
                ayaz_phrase!("is an event, it only happens. It stands in a '{trigger}' or behind \
                    '{wait} {until}'"; trigger, wait, until)
            }
            _ => {
                ayaz_phrase!("only answers, it does nothing. A question stands in a '{trigger}', \
                    behind '{test}' or behind '{until}'"; trigger, test, until)
            }
        };
        let name = self.name_of_offer(&bound);
        Err(call.place().error(ayaz_message!(3090; "'{name}' {what}."; name, what => what)))
    }

    /// A value that says how long.
    pub(crate) fn bind_time(&mut self, time: &AyazReference) -> Result<AyazBoundName, AyazError> {
        let (bound, basic) = self.bind_value_of(time)?;
        let what = match basic {
            AyazBasic::Time => return Ok(bound),
            AyazBasic::Number => "a number",
            AyazBasic::Text => "a text",
            _ => "a yes or no",
        };
        let [constant, kind] =
            [self.word(AyazKeyword::Constant), self.vocabulary.spelling_of(AyazBasic::Time)];
        Err(time.name.place.error(ayaz_message!(4103; "'{time}' is {what}. Here stands how long, \
            and that is a time, such as: {constant} {kind} short_rest 3.second"; time,
            what => what, constant, kind)))
    }

    /// The question of an `if`.
    fn bind_question_of_if(
        &mut self,
        condition: &AyazCondition,
        place: &AyazPlace,
    ) -> Result<crate::AyazBoundCondition, AyazError> {
        let bound = self.bind_condition(condition)?;
        if bound.has_moment() {
            let word = self.word(AyazKeyword::If);
            let message = ayaz_message!(4104; "An event is over in a moment; '{word}' asks a \
                question."; word);
            return Err(place.error(message));
        }
        self.check_zero(&bound, place)?;
        Ok(bound)
    }

    /// What stands under an `await` of a script. Afterwards the script is over, and unless it may
    /// have failed, what it hands on is there.
    fn bind_awaited(
        &mut self,
        number: usize,
        on: &[AyazOn],
    ) -> Result<Vec<AyazBoundCase>, AyazError> {
        if let Some(own) = &mut self.script {
            own.sure.remove(&AyazSure::Ended(number));
        }
        let all = self.bind_cases(Some(number), on)?;
        let is_dealt_with = all.iter().any(|case| case.results.contains(&AyazResult::Failed));
        if let Some(own) = self.script.as_mut().filter(|_| !is_dealt_with) {
            own.sure.insert(AyazSure::Ended(number));
        }
        Ok(all)
    }

    /// Every `on` and what is done then. `number` is the script that it is about, or nobody for the
    /// script itself.
    fn bind_cases(
        &mut self,
        number: Option<usize>,
        on: &[AyazOn],
    ) -> Result<Vec<AyazBoundCase>, AyazError> {
        let (sure, mut all) = (self.sure(), Vec::new());
        for case in on {
            let AyazCase::Results(results) = &case.when else { continue };
            let is_there = !results.contains(&AyazResult::Failed);
            if let Some(own) = &mut self.script {
                own.sure = sure.clone();
                own.sure.extend(number.filter(|_| is_there).map(AyazSure::Ended));
            }
            let inside = self.bind_all(&case.inside)?;
            all.push(AyazBoundCase { results: results.clone(), inside });
        }
        self.set_sure(sure);
        Ok(all)
    }

    /// What is done when a command tells of something on its way. More than one of them may happen,
    /// or none, so nothing that is started there is sure below.
    fn bind_told(
        &mut self,
        call: &AyazBoundCall,
        on: &[AyazOn],
    ) -> Result<Vec<AyazBoundTold>, AyazError> {
        let Some(first) = on.first() else { return Ok(Vec::new()) };
        let tells = self.model.offer(call.offer).map(|own| own.tells.clone()).unwrap_or_default();
        let name = self.name_of_offer(call);
        if tells.is_empty() {
            use AyazKeyword::{End, Event, Function};
            let [end, event, function] = [End, Event, Function].map(|word| self.word(word));
            return Err(first.place.error(ayaz_message!(3091; "'{name}' tells of nothing on its \
                way. What it may tell of stands in its '{function}', such as '{event} opened', \
                and below it '{end} {function}'."; name, function, event, end)));
        }
        let (sure, mut all) = (self.sure(), Vec::new());
        for case in on {
            let AyazCase::Events(events) = &case.when else { continue };
            for event in events {
                self.check_told(event, &name, &tells)?;
            }
            self.set_sure(sure.clone());
            let inside = self.bind_again(&case.inside)?;
            all.push((events.iter().map(|own| own.text.clone()).collect(), inside));
        }
        self.set_sure(sure);
        Ok(all)
    }

    /// Whether the command tells of this.
    fn check_told(
        &self,
        event: &AyazName,
        name: &str,
        tells: &[AyazName],
    ) -> Result<(), AyazError> {
        let known: Vec<_> = tells.iter().map(|own| own.text.as_str()).collect();
        if known.contains(&event.text.as_str()) {
            return Ok(());
        }
        Err(event.place.error(ayaz_message!(3092; "Behind this '{on}' stands what '{name}' tells \
            of: {known}; not '{event}'.{near}"; on = self.word(AyazKeyword::On), name,
            known = known.join(", "), event, near => AyazSuggestion::near(&event.text,
            known.iter().copied()))))
    }

    /// Lines that may be done more than once.
    pub(crate) fn bind_again(
        &mut self,
        all: &[AyazStatement],
    ) -> Result<AyazBoundBlock, AyazError> {
        if let Some(own) = &mut self.script {
            own.again += 1;
        }
        let bound = self.bind_all(all)?;
        if let Some(own) = &mut self.script {
            own.again -= 1;
        }
        Ok(bound)
    }
}
