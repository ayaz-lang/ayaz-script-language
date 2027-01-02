use crate::ayaz_flow::AyazFlow;
use crate::ayaz_script_scope::{AyazScriptScope, AyazSure};
use crate::{
    AyazBinder, AyazBoundAction, AyazBoundCall, AyazBoundCondition, AyazBoundScript,
    AyazBoundStatement, AyazLocal, AyazSymbolId,
};
use ayaz_lexer::{AyazError, AyazKeyword, AyazMessage, AyazPlace, ayaz_message};
use ayaz_parser::{AyazCondition, AyazScript};
use std::collections::HashSet;

/// Binds a whole script.
impl AyazBinder<'_> {
    /// Finds the names from the top to the bottom. At the first mistake it stops: below it one
    /// would only hear of what follows from it.
    pub fn bind_script(
        &mut self,
        id: AyazSymbolId,
        script: &AyazScript,
    ) -> Result<AyazBoundScript, AyazError> {
        let fields = self.model.fields.get(&id).cloned().unwrap_or_default();
        let (about, source) = self.bind_about(script)?.unzip();
        let trigger = script.trigger.as_ref();
        let trigger = trigger.map(|own| self.bind_trigger(id, own, about.as_ref())).transpose()?;
        let known = about.into_iter().chain(fields.locals()).collect();
        self.script = Some(AyazScriptScope::new(id, known).without_kept(script));
        let work = self.bind_all(&script.work)?;
        let outputs = self.bind_outputs(script)?;
        // It is not known how far the script came.
        self.set_sure(HashSet::new());
        let finally = self.bind_all(&script.finally)?;
        let within = script.within.as_ref().map(|time| self.bind_time(time)).transpose()?;
        let within = within.zip(script.within.as_ref().map(|time| time.name.place.clone()));
        let promises = self.bind_promises(script, [&work, &finally])?;
        let Some(own) = self.script.take() else { return Ok(AyazBoundScript::default()) };
        if let Some(unused) = own.locals.iter().find(|own| !own.is_used) {
            return Err(self.unused_local(script, unused));
        }
        let inputs = fields.inputs.into_iter().map(|(_, _, otherwise)| otherwise).collect();
        let (locals, starts) = (own.locals, own.starts);
        Ok(AyazBoundScript {
            trigger,
            about: source,
            locals,
            inputs,
            work,
            outputs,
            finally,
            within,
            promises,
            starts,
        })
    }

    /// What wakes the script up. It knows nobody then but the one whom it is about, and it has
    /// started nobody yet.
    fn bind_trigger(
        &mut self,
        id: AyazSymbolId,
        condition: &AyazCondition,
        about: Option<&AyazLocal>,
    ) -> Result<AyazBoundCondition, AyazError> {
        self.script = Some(AyazScriptScope::new(id, about.into_iter().cloned().collect()));
        let bound = self.bind_condition(condition)?;
        if let Some(place) = condition.place() {
            self.check_zero(&bound, place)?;
            self.moment(place).happens(&bound)?;
            if let Some(about) = about {
                self.check_about(&bound, &about.name, place)?;
            }
        }
        Ok(bound)
    }

    /// What to say about something of which nobody speaks.
    pub(crate) fn never_used(name: &str) -> AyazMessage {
        ayaz_message!(2061; "'{name}' is never used. Use it, or take this line away."; name)
    }

    /// What the script hands on.
    fn bind_outputs(
        &mut self,
        script: &AyazScript,
    ) -> Result<Vec<crate::AyazBoundName>, AyazError> {
        let Some(first) = script.outputs.first() else { return Ok(Vec::new()) };
        if AyazFlow::is_endless(&script.work) {
            let repeat = self.word(AyazKeyword::Repeat);
            return Err(first.what.kind.place.error(ayaz_message!(3069; "Nothing is ever handed \
                on: the '{repeat}' above goes on for ever."; repeat)));
        }
        let fields = self.script.as_ref().and_then(|own| self.model.fields.get(&own.id));
        let kinds = fields.map(|own| own.outputs.clone()).unwrap_or_default();
        let all = script.outputs.iter().zip(kinds);
        all.map(|(own, (name, kind))| self.bind_given_as(&own.origin, kind, &name.text)).collect()
    }

    /// What is promised has to stand in the script, or nobody could keep it.
    fn bind_promises(
        &mut self,
        script: &AyazScript,
        done: [&[AyazBoundStatement]; 2],
    ) -> Result<Vec<(AyazBoundCall, AyazPlace)>, AyazError> {
        let starts = self.script.as_ref().map_or(0, |own| own.starts.len());
        self.set_sure((0..starts).map(AyazSure::Ended).collect());
        let mut calls = Vec::new();
        done.iter().for_each(|all| Self::collect_calls(all, &mut calls));
        let mut promises = Vec::new();
        for call in &script.promises {
            let bound = self.bind_order(call)?;
            if !calls.contains(&&bound) {
                use AyazKeyword::{Finally, Work};
                let [last, work] = [Finally, Work].map(|word| self.word(word));
                return Err(call.place().error(
                    ayaz_message!(3070; "This script never does that, \
                    so it cannot promise it. A promise names a command that stands in '{work}' or \
                    in '{last}'."; work, last),
                ));
            }
            promises.push((bound, call.place().clone()));
        }
        Ok(promises)
    }

    /// Everything that is said to somebody, wherever it stands.
    fn collect_calls<'s>(all: &'s [AyazBoundStatement], calls: &mut Vec<&'s AyazBoundCall>) {
        for one in all {
            if let AyazBoundAction::Call(call) | AyazBoundAction::AwaitCall { call, .. } =
                &one.action
            {
                calls.push(call);
            }
            let inside = one.action.blocks().into_iter();
            inside.for_each(|inside| Self::collect_calls(inside, calls));
        }
    }
}
