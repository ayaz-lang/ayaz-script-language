use crate::ayaz_run::{AyazOpen, AyazWait};
use crate::ayaz_sight::{AyazSight, AyazSilence};
use crate::{AyazKey, AyazMark, AyazNews, AyazRuntime};
use ayaz_analyzer::{AyazBoundAction, AyazBoundStatement};
use ayaz_lexer::{AyazNumber, AyazPlace};
use ayaz_parser::AyazResult;

/// How a script comes to its end: what it still does, for whom it still waits, and who hears of it.
impl AyazRuntime {
    /// The script goes on no more. It does its `finally`, and when everything is over that it has
    /// begun, it is over itself.
    pub(crate) fn end(&mut self, number: u64) {
        let Some(run) = self.runs.get_mut(&number).filter(|run| !run.is_ending) else { return };
        run.is_ending = true;
        run.frames.clear();
        run.open = 0;
        let left = run.wait.take();
        let place = run.place.clone();
        self.give_up(number, left, place);
        self.leave(number);
        self.clock.rounds.retain(|(_, run, _)| *run != number);
        self.take_outputs(number);
        self.look_at_sides(number);
        self.stop_sides(number);
        let finally = self.runs.get(&number).map(|run| run.body.finally.clone());
        self.finish_lines(number, &finally.unwrap_or_else(|| [].into()));
        self.conclude(number);
    }

    /// What a script waited for goes on without it, and may still tell how it went. From here on
    /// only what `finally` does counts.
    fn give_up(&mut self, run: u64, left: Option<AyazWait>, place: AyazPlace) {
        self.open.iter_mut().filter(|own| own.run == run).for_each(|own| own.counts = false);
        let Some(AyazWait::Order(ticket, call, _)) = left else { return };
        if self.is_over(ticket) || !self.tree.ends.contains_key(&call.offer) {
            self.underway.remove(&ticket);
            return;
        }
        let thing = self.thing_of(run, &call);
        self.open.push(AyazOpen { run, call, place, thing, ticket, counts: false });
    }

    /// What the script hands on, as it is now.
    fn take_outputs(&mut self, number: u64) {
        let Some(run) = self.runs.get(&number).filter(|run| !run.has_failed()) else { return };
        let sight = AyazSight { given: &run.given, ..AyazSight::new(self) };
        let output: Result<_, _> = run.body.outputs.iter().map(|name| sight.take(*name)).collect();
        match output {
            Ok(output) => {
                if let Some(run) = self.runs.get_mut(&number) {
                    run.output = output;
                }
            }
            Err(AyazSilence(why)) => {
                self.worsen(number, AyazResult::Failed, format!("output: {why}"));
            }
        }
    }

    /// Does every line of `finally`, also when one of them fails.
    pub(crate) fn finish_lines(&mut self, number: u64, lines: &[AyazBoundStatement]) {
        for AyazBoundStatement { place, action } in lines {
            match action {
                AyazBoundAction::Call(call) => self.order(number, call, place),
                AyazBoundAction::On(cases) => {
                    let Some(result) = self.runs.get(&number).map(|run| run.result) else { return };
                    self.step(number, AyazMark::Done, place.line, self.way_of(cases, result));
                    let case = cases.iter().find(|case| case.results.contains(&result));
                    if let Some(case) = case {
                        self.finish_lines(number, &case.inside);
                    }
                }
                AyazBoundAction::If(branches, otherwise) => {
                    self.step(number, AyazMark::Reached, place.line, None);
                    if let Some(inside) = self.way(number, branches, otherwise) {
                        self.finish_lines(number, &inside);
                    }
                }
                AyazBoundAction::Each(each) => self.finish_each(number, place, each),
                // Nothing else stands in `finally`.
                _ => {}
            }
        }
    }

    /// The script is over when everything is over that it did. Nobody waits when all was stopped,
    /// or when its time has run out.
    pub(crate) fn conclude(&mut self, number: u64) {
        let Some(run) = self.runs.get(&number) else { return };
        if run.open > 0 && !self.is_stopped && !run.is_late {
            let first = self.open.iter().find(|own| own.run == number && own.counts);
            if let Some(line) = first.map(|own| own.place.line) {
                self.step(number, AyazMark::Waits, line, None);
            }
            return;
        }
        // What it had stopped has no more time than itself.
        let still = run.sides.iter().filter(|side| side.was_stopped).filter_map(|side| side.run);
        for still in still.collect::<Vec<_>>() {
            if let Some(run) = self.runs.get_mut(&still) {
                run.is_late = true;
                if let Some(run) = self.runs.get_mut(&number) {
                    run.open = 0;
                }
                self.conclude(still);
            }
        }
        self.keep_promises(number);
        let about = self.about_of(number).cloned();
        let Some(run) = self.runs.remove(&number) else { return };
        let who = about.as_ref().map(|thing| self.name_of(thing).to_string());
        if let Some(thing) = about {
            self.busy.remove(&(run.script, thing));
        }
        self.forget(number, run.script);
        let name = self.model.name_of(run.script).to_string();
        self.step_ended(number, &run);
        self.tell_news(|| AyazNews::Ended {
            script: name,
            about: who,
            result: run.result,
            why: run.why.clone(),
        });
        if let Some(parent) = run.parent {
            self.end_side(parent, run.result, run.output);
        }
        self.events.push_back(AyazKey::End(run.script, run.result));
    }

    /// The time was enough, and what was promised was done. Or not.
    fn keep_promises(&mut self, number: u64) {
        let Some(run) = self.runs.get(&number) else { return };
        let (body, did) = (run.body.clone(), run.did.clone());
        if let (Some(end), Some((_, place))) = (run.end, &body.within) {
            let is_late = run.is_late;
            self.clock.ends.remove(&(end, number));
            if !is_late {
                self.step(number, AyazMark::Done, place.line, None);
            }
        }
        for (promise, place) in &body.promises {
            if did.contains(promise) {
                self.step(number, AyazMark::Done, place.line, None);
                continue;
            }
            let why = format!("{}: not kept", Self::line_of(place));
            self.worsen(number, AyazResult::Flawed, why);
            self.step(number, AyazMark::Flawed, place.line, Some("not kept".to_string()));
        }
    }

    /// Nobody may find a script any more that is gone.
    fn forget(&mut self, number: u64, script: ayaz_analyzer::AyazSymbolId) {
        self.newly_waiting.retain(|own| *own != number);
        if let Some(count) = self.running.get_mut(&script) {
            *count -= 1;
            if *count == 0 {
                self.running.remove(&script);
            }
        }
    }

    /// The time of somebody is over. Nobody waits in silence: it says where it stands.
    pub(crate) fn ring(&mut self) {
        while let Some(&(due, number, line)) = self.clock.rounds.first() {
            if due > self.clock.now {
                break;
            }
            self.clock.rounds.pop_first();
            let Some(run) = self.runs.get(&number).filter(|run| !run.is_ending) else { continue };
            let why = format!(
                "{}: the time is over, and I cannot leave this block. I am trying to.",
                Self::line_of(&run.place)
            );
            let name = self.model.name_of(run.script).to_string();
            self.step(number, AyazMark::Late, line, Some(why.clone()));
            self.tell_news(|| AyazNews::Late(format!("{name}, {why}")));
        }
        while let Some(&(end, number)) = self.clock.ends.first() {
            if end > self.clock.now {
                break;
            }
            self.clock.ends.pop_first();
            self.is_out_of_time(number, end);
        }
    }

    /// The whole time of a script is over.
    fn is_out_of_time(&mut self, number: u64, end: AyazNumber) {
        let Some(run) = self.runs.get_mut(&number) else { return };
        run.is_late = true;
        let is_ending = run.is_ending;
        let (since, own) = (run.since, run.place.clone());
        let place = run.body.within.as_ref().map(|(_, place)| place.clone());
        let stands = !is_ending && !matches!(run.wait, Some(AyazWait::Rest));
        let open = self.open.iter().filter(|own| own.run == number && own.counts);
        let open: Vec<_> = open.map(|own| Self::line_of(&own.place)).collect();
        let left = stands.then(|| Self::line_of(&own)).into_iter().chain(open);
        let why = format!(
            "not over after {}. Still open: {}",
            Self::lasting(end.minus(since).unwrap_or(end)),
            left.collect::<Vec<_>>().join("; ")
        );
        if let Some(place) = place {
            self.fail(number, &place, &place, why);
        }
        if is_ending { self.conclude(number) } else { self.end(number) }
    }
}
