use crate::ayaz_script_scope::AyazSure;
use crate::{AyazBinder, AyazBoundName, AyazBoundStart, AyazDeclaration, AyazLocal, AyazSymbolId};
use ayaz_lexer::{AyazError, AyazKeyword, AyazPlace, ayaz_message};
use ayaz_parser::{AyazGiven, AyazName, AyazStart, AyazSuggestion};

/// Binds the scripts that a script starts.
impl AyazBinder<'_> {
    /// Finds the script, and gives it a name here. The number that comes back says which of
    /// `starts` it is.
    pub(crate) fn bind_start(
        &mut self,
        start: &AyazStart,
        is_task: bool,
    ) -> Result<usize, AyazError> {
        let is_script = |own: &AyazDeclaration| own.as_script().is_some();
        let (name, written) = (&start.name, &start.script);
        let script = self.model.find(self.page, written, "a script", is_script)?;
        self.check_downwards(script, written)?;
        if self.script.as_ref().is_some_and(|own| own.id == script) {
            return Err(written.place.error(
                ayaz_message!(3077; "A script does not start itself. \
                What is done again and again stands in a '{repeat}'.";
                repeat = self.word(AyazKeyword::Repeat)),
            ));
        }
        let own = self.script.as_ref();
        let is_taken = own
            .is_some_and(|own| own.known(&name.text).is_some() || own.start(&name.text).is_some());
        if is_taken || self.look(&name.text).is_some() {
            let message =
                ayaz_message!(2045; "'{name}' is a name already. One name is one thing."; name);
            return Err(name.place.error(message));
        }
        let given = self.bind_all_inputs(start, script)?;
        let fields = self.model.fields.get(&script);
        let outputs = fields.map(|own| own.outputs.clone()).unwrap_or_default();
        let Some(own) = &mut self.script else { return Ok(0) };
        let first = own.locals.len();
        own.locals.extend(outputs.into_iter().map(|(output, kind)| {
            let text = format!("{name}.{output}");
            let name = AyazName { text, place: name.place.clone() };
            AyazLocal { name, kind, is_used: true }
        }));
        let name = name.clone();
        own.starts.push(AyazBoundStart { script, name, is_task, given, outputs: first });
        let number = own.starts.len() - 1;
        if is_task {
            own.sure.insert(AyazSure::Started(number));
        }
        Ok(number)
    }

    /// In a `repeat` a task would start once more in every round.
    pub(crate) fn check_task_once(&self, place: &AyazPlace) -> Result<(), AyazError> {
        if self.script.as_ref().is_none_or(|own| own.again == 0) {
            return Ok(());
        }
        if self.script.as_ref().is_some_and(|own| !own.open.is_empty()) {
            let trigger = self.word(AyazKeyword::Trigger);
            return Err(place.error(ayaz_message!(3078; "Here one would start for each of them, \
                and all of them would have the same name. What goes on beside, once for each, \
                wakes up by itself: a script with a '{trigger}' that hands one of them over.";
                trigger)));
        }
        let [repeat, on] = [AyazKeyword::Repeat, AyazKeyword::On].map(|word| self.word(word));
        Err(place.error(ayaz_message!(3079; "Here it would start again and again, one beside the \
            other. A task starts once: above the '{repeat}', or not under an '{on}' of an \
            event."; repeat, on)))
    }

    /// Work goes only downwards: a script starts what lies in its own package or below it, and what
    /// lies in another module. Upwards it would come back to whoever has started it.
    fn check_downwards(&self, script: AyazSymbolId, written: &AyazName) -> Result<(), AyazError> {
        let from = self.model.scopes.get(self.page).and_then(|scope| scope.package.as_ref());
        let to = self.model.symbol(script).and_then(|own| own.package.as_ref());
        let (Some(from), Some(to)) = (from, to) else { return Ok(()) };
        if from.may_start(to) {
            return Ok(());
        }
        Err(written.place.error(ayaz_message!(3080; "'{written}' stands in {to}, and that does \
            not lie inside {from}. Work goes only downwards: a script starts what lies in its own \
            package or below it. Give '{written}' a module of its own, and both can start it. Or \
            let it wake up by itself, with a '{trigger}'."; written, to, from,
            trigger = self.word(AyazKeyword::Trigger))))
    }

    /// What the script is given, one for each of its inputs. What has no `else` there has to be
    /// given.
    fn bind_all_inputs(
        &mut self,
        start: &AyazStart,
        script: AyazSymbolId,
    ) -> Result<Vec<Option<AyazBoundName>>, AyazError> {
        let inputs = self.model.fields.get(&script);
        let inputs = inputs.map(|own| own.inputs.clone()).unwrap_or_default();
        let (name, kind) = (&start.name, &start.script);
        if inputs.is_empty() && !start.given.is_empty() {
            return Err(
                Self::behind(name).error(ayaz_message!(3081; "'{kind}' takes nothing."; kind))
            );
        }
        let names: Vec<_> = inputs.iter().map(|(own, _, _)| own.text.as_str()).collect();
        let mut all = vec![None; inputs.len()];
        for (number, given) in start.given.iter().enumerate() {
            let input = self.input_of(given, number, kind, &names)?;
            let at = names.iter().position(|own| *own == input.text);
            let (Some(at), place) = (at, &input.place) else {
                return Err(input.place.error(ayaz_message!(3082; "'{kind}' has no input \
                    '{input}'. It has {names}.{near}"; kind, input, names = names.join(", "),
                    near => AyazSuggestion::near(&input.text, names.iter().copied()))));
            };
            let (Some(slot), Some((_, wanted, _))) = (all.get_mut(at), inputs.get(at)) else {
                continue;
            };
            if slot.is_some() {
                return Err(place.error(ayaz_message!(3083; "'{input}' is given twice."; input)));
            }
            *slot = Some(self.bind_given_as(&given.value, *wanted, &input.text)?);
        }
        let open = inputs.iter().zip(&all).filter(|((_, _, own), given)| {
            // What has an `else` there may be left out.
            own.is_none() && given.is_none()
        });
        let missing: Vec<_> = open.map(|((own, _, _), _)| own.text.as_str()).collect();
        if missing.is_empty() { Ok(all) } else { Err(Self::is_missing(start, &missing)) }
    }

    /// What to say when something was not given.
    fn is_missing(start: &AyazStart, missing: &[&str]) -> AyazError {
        let (name, kind) = (&start.name, &start.script);
        let quoted: Vec<_> = missing.iter().map(|own| format!("'{own}'")).collect();
        let wanted: Vec<_> = missing.iter().map(|own| format!("{own}: ...")).collect();
        name.place.error(ayaz_message!(3084; "'{kind}' needs {missing}: {name}({example}).";
            kind, missing = quoted.join(" and "), name, example = wanted.join(", ")))
    }

    /// For which input something is given. It has to be said, so nobody has to know the order.
    fn input_of<'g>(
        &self,
        given: &'g AyazGiven,
        number: usize,
        kind: &AyazName,
        names: &[&str],
    ) -> Result<&'g AyazName, AyazError> {
        if let Some(input) = &given.input {
            return Ok(input);
        }
        let value = &given.value;
        let example = match names.get(number).filter(|_| value.output.is_none()) {
            Some(name) => format!("{name}: {value}"),
            None => names.iter().map(|own| format!("{own}: ...")).collect::<Vec<_>>().join(", "),
        };
        Err(value.name.place.error(ayaz_message!(3085; "Say what it is, by the name from the \
            '{input}' of '{kind}': {example}"; input = self.word(AyazKeyword::Input), kind,
            example)))
    }

    /// The task behind `await`. It runs already, and it is not awaited twice.
    pub(crate) fn bind_task(&self, name: &AyazName) -> Result<usize, AyazError> {
        let script = self.script.as_ref();
        let number = script.and_then(|own| own.start(&name.text));
        let start = number.and_then(|number| script?.starts.get(number));
        let (Some(number), Some(start)) = (number, start) else {
            return Err(self.nothing_to_await(name));
        };
        let wait = self.word(AyazKeyword::Await);
        if !start.is_task {
            return Err(name.place.error(
                ayaz_message!(3086; "'{name}' has been awaited already. \
                To run it once more, start another one: {wait} {script} other_{name}."; name,
                wait, script = self.model.name_of(start.script)),
            ));
        }
        if !script.is_some_and(|own| own.sure.contains(&AyazSure::Started(number))) {
            return Err(name.place.error(ayaz_message!(3087; "It is not sure that '{name}' was \
                started here. Start it where every way comes by."; name)));
        }
        Ok(number)
    }

    /// Behind `await` stands a name that means nothing there.
    pub(crate) fn nothing_to_await(&self, name: &AyazName) -> AyazError {
        let wait = self.word(AyazKeyword::Await);
        let starts = self.script.iter().flat_map(|own| &own.starts);
        let tasks = starts.filter(|own| own.is_task).map(|own| own.name.text.as_str());
        let scripts = self.model.symbols().filter(|(_, own)| own.declaration.as_script().is_some());
        let known = tasks.chain(scripts.map(|(_, own)| own.name().text.as_str()));
        name.place.error(ayaz_message!(3088; "Behind '{wait}' stands a command, a script that \
            starts here with its name, such as '{wait} Camera camera', or the name of a task; not \
            '{name}'.{near}"; wait, name, near => AyazSuggestion::near(&name.text, known)))
    }
}
