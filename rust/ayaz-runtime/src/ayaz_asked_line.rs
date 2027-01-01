use crate::ayaz_asked::{AyazAsker, AyazLook};
use crate::{AyazAsked, AyazRuntime};
use ayaz_analyzer::{
    AyazBoundAction, AyazBoundCondition, AyazBoundMany, AyazBoundName, AyazBoundScript,
    AyazBoundStatement, AyazSymbolId,
};
use std::collections::HashMap;

/// One line, at what it looks, and whether the script comes there for certain.
struct AyazAskedLine<'a> {
    /// The line.
    line: usize,
    /// At what it looks for certain, before the others.
    first: Option<AyazLook<'a>>,
    /// At what it looks.
    looks: Vec<AyazLook<'a>>,
    /// Whether nothing can come between.
    is_sure: bool,
}

/// Tells what every line of every script asks.
impl AyazRuntime {
    /// At what every line looks right now, and what was told of it. It is for somebody who plays by
    /// hand, and it is worked out anew each time.
    pub fn asks(&self) -> Vec<AyazAsked> {
        let mut all = Vec::new();
        for id in &self.tree.scripts {
            self.asks_of(*id, None, &mut all);
        }
        for (number, run) in &self.runs {
            if run.given.iter().any(Option::is_some) {
                self.asks_of(run.script, Some(*number), &mut all);
            }
        }
        all
    }

    /// What the lines of one script ask. What is the same for every run is said without one.
    fn asks_of(&self, id: AyazSymbolId, number: Option<u64>, all: &mut Vec<AyazAsked>) {
        let (Some(script), Some(symbol)) = (self.model.scripts.get(&id), self.model.symbol(id))
        else {
            return;
        };
        let run = number.and_then(|number| self.runs.get(&number));
        let trigger = symbol.declaration.as_script().and_then(|own| own.trigger_place());
        let trigger = trigger.map(|place| place.line);
        let wants = script
            .trigger
            .as_ref()
            .map(|own| self.wants(own, script.about.as_ref().map(|own| &own.source)))
            .unwrap_or_default();
        for own in Self::lines_of(script, trigger, symbol.name().place.line) {
            let is_trigger = Some(own.line) == trigger;
            let mut asker = AyazAsker::new(self, run);
            if let Some(about) = script.about.as_ref().filter(|_| is_trigger) {
                // Who runs already has been woken up; the next one may be anybody.
                if run.is_some() {
                    continue;
                }
                asker.about = self.pool_of(&about.source).into();
            }
            asker.is_sure = true;
            own.first.into_iter().for_each(|look| asker.look(look));
            asker.is_sure = own.is_sure;
            own.looks.into_iter().for_each(|look| asker.look(look));
            let (mut asks, is_own) = (asker.found, asker.is_own);
            if asks.is_empty() || run.is_some() && !is_own {
                continue;
            }
            if script.about.as_ref().is_some_and(|own| !own.is_passed) {
                // It runs for nobody in particular.
                asks.iter_mut().for_each(|ask| ask.who = None);
            }
            if is_trigger {
                asks.iter_mut().for_each(|ask| ask.wants = wants.get(&ask.text).copied());
            }
            all.push(AyazAsked { script: symbol.address(), run: number, line: own.line, asks });
        }
    }

    /// `gate.entered and gate.is_dark() and not gate.is_saved()`: with another answer the event
    /// passes by.
    fn wants(
        &self,
        trigger: &AyazBoundCondition,
        about: Option<&AyazBoundMany>,
    ) -> HashMap<String, bool> {
        use AyazBoundCondition::{All, Any, Asks, Not};
        let All(all) = trigger else { return HashMap::new() };
        let mut wants = HashMap::new();
        let mut want = |condition: &AyazBoundCondition, answer: bool| {
            if matches!(condition, Asks(_)) {
                let mut asker = AyazAsker::new(self, None);
                asker.about = about.map(|own| self.pool_of(own).into()).unwrap_or_default();
                asker.look(AyazLook::Condition(condition));
                wants.extend(asker.found.into_iter().map(|ask| (ask.text, answer)));
            }
        };
        if !trigger.has_moment() {
            return HashMap::new();
        }
        for part in all {
            match part {
                Not(inside) => match inside.as_ref() {
                    // It is none of them.
                    Any(none) => none.iter().for_each(|one| want(one, false)),
                    one => want(one, false),
                },
                one => want(one, true),
            }
        }
        wants
    }

    /// The lines of a script that look at something.
    fn lines_of(
        script: &AyazBoundScript,
        trigger: Option<usize>,
        head: usize,
    ) -> Vec<AyazAskedLine<'_>> {
        let mut all = Vec::new();
        if let (Some(own), Some(line)) = (&script.trigger, trigger) {
            let is_sure = match own {
                AyazBoundCondition::All(all) => !all.iter().any(Self::is_split),
                own => !Self::is_split(own),
            };
            let about = script.about.iter().map(|own| AyazLook::Many(&own.source));
            let looks = std::iter::once(AyazLook::Condition(own)).chain(about).collect();
            all.push(AyazAskedLine { line, first: None, looks, is_sure });
        }
        // What it is given and what it hands on has no line of its own here.
        let fields = script.inputs.iter().flatten().chain(&script.outputs);
        let looks = fields.map(|name| AyazLook::Name(*name)).collect();
        let first = script.within.as_ref().map(|(within, _)| AyazLook::Name(*within));
        all.push(AyazAskedLine { line: head, first, looks, is_sure: false });
        Self::lines_in(&script.work, script, true, &mut all);
        Self::lines_in(&script.finally, script, false, &mut all);
        all
    }

    /// Whether some of it may never be asked, because the answer is clear before.
    fn is_split(condition: &AyazBoundCondition) -> bool {
        use AyazBoundCondition::*;
        match condition {
            All(_) | Any(_) => true,
            Not(inside) => Self::is_split(inside),
            One(both) => both.iter().any(Self::is_split),
            Compare(..) | Ends(..) | Happens(_) | Asks(_) | Value(_) => false,
        }
    }

    /// The same for some lines, and for those that stand in them.
    fn lines_in<'a>(
        block: &'a [AyazBoundStatement],
        script: &'a AyazBoundScript,
        mut is_sure: bool,
        all: &mut Vec<AyazAskedLine<'a>>,
    ) {
        use AyazBoundAction::*;
        for AyazBoundStatement { place, action } in block {
            if let If(branches, _) = action {
                for (at, (place, condition, inside)) in branches.iter().enumerate() {
                    let is_sure = is_sure && at == 0 && !Self::is_split(condition);
                    let looks = vec![AyazLook::Condition(condition)];
                    all.push(AyazAskedLine { line: place.line, first: None, looks, is_sure });
                    Self::lines_in(inside, script, false, all);
                }
            }
            let is_open = match action {
                WaitUntil(_) => true,
                Repeat(repeat) => repeat.until.is_some(),
                _ => false,
            };
            let (line, looks) = (place.line, Self::looks_of(action, script));
            all.push(AyazAskedLine { line, first: None, looks, is_sure: is_sure && !is_open });
            // Behind a wait or a question much may have been told meanwhile, or nobody comes there.
            is_sure &= matches!(action, Call(_) | Task(_));
            let inside = Self::inside_of(action).into_iter();
            inside.for_each(|block| Self::lines_in(block, script, false, all));
        }
    }

    /// At what one line looks. The questions of an `if` have lines of their own.
    fn looks_of<'a>(action: &'a AyazBoundAction, script: &'a AyazBoundScript) -> Vec<AyazLook<'a>> {
        use AyazBoundAction::*;
        let names = |given: Vec<&AyazBoundName>| -> Vec<AyazLook<'a>> {
            given.into_iter().map(|name| AyazLook::Name(*name)).collect()
        };
        match action {
            Call(call) => vec![AyazLook::Order(call)],
            AwaitCall { call, within, .. } => {
                let within = within.iter().map(|name| AyazLook::Name(*name));
                std::iter::once(AyazLook::Order(call)).chain(within).collect()
            }
            Task(side) | AwaitScript(side, _) => {
                let start = script.starts.get(*side);
                // One that runs beside was given all of it where it began.
                let start = start.filter(|own| !own.is_task || matches!(action, Task(_)));
                names(start.into_iter().flat_map(|own| own.given.iter().flatten()).collect())
            }
            WaitTime(time) => names(vec![time]),
            WaitUntil(until) => vec![AyazLook::Condition(until)],
            Repeat(repeat) => {
                let mut looks = names(repeat.turns.iter().chain(&repeat.within).collect());
                looks.extend(repeat.until.iter().map(AyazLook::Condition));
                looks
            }
            Each(each) => vec![AyazLook::Many(&each.source)],
            On(_) | If(..) => Vec::new(),
        }
    }

    /// The blocks that stand below one line, except those of an `if` that have a question.
    fn inside_of(action: &AyazBoundAction) -> Vec<&[AyazBoundStatement]> {
        use AyazBoundAction::*;
        match action {
            AwaitCall { on, .. } => on.iter().map(|(_, inside)| inside.as_ref()).collect(),
            AwaitScript(_, cases) | On(cases) => {
                cases.iter().map(|case| case.inside.as_ref()).collect()
            }
            Repeat(repeat) => vec![&repeat.inside],
            Each(each) => vec![&each.inside],
            If(_, otherwise) => vec![otherwise],
            Call(_) | Task(_) | WaitTime(_) | WaitUntil(_) => Vec::new(),
        }
    }
}
