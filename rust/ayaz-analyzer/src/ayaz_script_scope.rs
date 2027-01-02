use crate::{AyazBoundName, AyazBoundStart, AyazLocal, AyazSymbolId, AyazValueType};
use ayaz_lexer::{AyazError, AyazKeyword, ayaz_message};
use ayaz_parser::{AyazName, AyazScript, AyazSuggestion};
use std::collections::HashSet;

/// What one knows while one goes through a script from the top to the bottom: which names it has of
/// its own, which other scripts it has started, and which of them are surely over.
#[derive(Debug, Clone)]
pub struct AyazScriptScope {
    /// The script itself.
    pub id: AyazSymbolId,
    /// Everything that has a name only here.
    pub locals: Vec<AyazLocal>,
    /// How many of them are inputs. They stand in front.
    pub inputs: usize,
    /// Which of them have a name just here: each one of an `each` in which one stands.
    pub open: Vec<usize>,
    /// Whom the `trigger` knows, and has not handed over.
    pub kept: Option<String>,
    /// The scripts that were started above.
    pub starts: Vec<AyazBoundStart>,
    /// What is sure on every way that leads here.
    pub sure: HashSet<AyazSure>,
    /// In how many places that are done again and again one stands: in a `repeat`, or under the
    /// `on` of an event.
    pub again: usize,
}

/// Something that is sure about a script that was started above. The number says which of `starts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AyazSure {
    /// It was started, whichever way one came.
    Started(usize),
    /// It is over and has not failed, so what it hands on is there.
    Ended(usize),
}

impl AyazScriptScope {
    /// Knows only what the script is given.
    pub fn new(id: AyazSymbolId, inputs: Vec<AyazLocal>) -> Self {
        let count = inputs.len();
        let (starts, sure) = (Vec::new(), HashSet::new());
        Self {
            id,
            locals: inputs,
            inputs: count,
            open: Vec::new(),
            kept: None,
            starts,
            sure,
            again: 0,
        }
    }

    /// The name of somebody who is not handed over ends with the `trigger`.
    pub fn without_kept(mut self, script: &AyazScript) -> Self {
        if let Some(own) = script.about.as_ref().filter(|own| !own.is_passed) {
            (self.inputs, self.kept) = (0, Some(own.name.text.clone()));
        }
        self
    }

    /// Which input has this name, or which one of many whose turn it is.
    pub fn known(&self, name: &str) -> Option<usize> {
        let all = (0..self.inputs).chain(self.open.iter().copied());
        all.into_iter().find(|&at| self.locals.get(at).is_some_and(|own| own.name.text == name))
    }

    /// Which of the started scripts has this name.
    pub fn start(&self, name: &str) -> Option<usize> {
        self.starts.iter().position(|own| own.name.text == name)
    }
}

impl crate::AyazBinder<'_> {
    /// Something of the script itself: an input, `rest`, or what another script has handed on,
    /// `watch.awake`. Nothing comes back when the name means something else.
    pub(crate) fn bind_local(
        &mut self,
        name: &AyazName,
        output: Option<&AyazName>,
    ) -> Result<Option<(AyazBoundName, AyazValueType)>, AyazError> {
        let Some(script) = &self.script else { return Ok(None) };
        let at = match output {
            None => script.known(&name.text),
            Some(output) => match script.start(&name.text) {
                Some(start) => Some(self.output_of(start, name, output)?),
                None => None,
            },
        };
        if at.is_none() && script.kept.as_ref() == Some(&name.text) {
            return Err(name.place.error(
                ayaz_message!(3072; "'{name}' has not been handed over, \
                so nobody knows him here. In the '{trigger}' write '{pass}' in front of him.";
                name, trigger = self.word(AyazKeyword::Trigger),
                pass = self.word(AyazKeyword::Pass)),
            ));
        }
        let local = self.script.as_mut().and_then(|script| script.locals.get_mut(at?));
        let Some((at, local)) = at.zip(local) else { return Ok(None) };
        local.is_used = true;
        Ok(Some((AyazBoundName::Local(at), local.kind)))
    }

    /// Where among the locals that stands what a started script hands on under this name.
    fn output_of(
        &self,
        number: usize,
        name: &AyazName,
        output: &AyazName,
    ) -> Result<usize, AyazError> {
        let script = self.script.as_ref();
        let start = script.and_then(|script| script.starts.get(number));
        let fields = start.and_then(|start| self.model.fields.get(&start.script));
        let known = fields.map(|own| own.outputs.as_slice()).unwrap_or_default();
        let at = known.iter().position(|(own, _)| own.text == output.text);
        let (Some(at), Some(start)) = (at, start) else {
            let near =
                AyazSuggestion::near(&output.text, known.iter().map(|(own, _)| own.text.as_str()));
            let kind = start.map(|start| self.model.name_of(start.script)).unwrap_or_default();
            let message = ayaz_message!(3073; "'{kind}' has no output '{output}'.{near}"; kind,
                output, near => near);
            return Err(output.place.error(message));
        };
        if !script.is_some_and(|script| script.sure.contains(&AyazSure::Ended(number))) {
            return Err(name.place.error(ayaz_message!(3074; "It is not sure that '{name}' has \
                given anything here. Its output is there after '{await} {name}', and not when it \
                failed."; name, await = self.word(AyazKeyword::Await))));
        }
        Ok(start.outputs + at)
    }
}
