use crate::ayaz_socket::AyazSocket;
use ayaz_analyzer::AyazModel;
use ayaz_host::{AyazDrawn, AyazJson};
use ayaz_lexer::AyazNumber;
use ayaz_runtime::{
    AyazArgument, AyazArgumentValue, AyazOrder, AyazRefusal, AyazRuntime, AyazStep, AyazTicket,
    AyazWork,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// What is remembered while a page is open.
#[derive(Default)]
struct AyazPageMemory {
    /// The orders on which the page works, by the numbers that it was told.
    open: HashMap<usize, AyazTicket>,
    /// How many orders there were.
    count: usize,
    /// The script and the line that were reached last. The next order comes from there.
    line: (String, usize),
    /// All that was said, when somebody wants to have it written down.
    kept: Option<Vec<String>>,
}

/// Hands every order of the scripts to the page, and what the page says to the scripts.
#[derive(Clone)]
pub struct AyazPageCalls {
    /// The page.
    socket: AyazSocket,
    /// What is remembered. Whoever does an order and whoever watches the steps both need it.
    memory: Arc<Mutex<AyazPageMemory>>,
}

impl AyazPageCalls {
    /// Begins with nothing. With `keeps`, all that is said is kept.
    pub fn new(socket: AyazSocket, keeps: bool) -> Self {
        let kept = keeps.then(Vec::new);
        let memory = AyazPageMemory { kept, ..AyazPageMemory::default() };
        Self { socket, memory: Arc::new(Mutex::new(memory)) }
    }

    /// What is remembered. Somebody who fell over while he had it has broken nothing in it.
    fn memory(&self) -> MutexGuard<'_, AyazPageMemory> {
        self.memory.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Says something to the page.
    pub fn say(&self, message: &AyazJson) {
        if let Some(kept) = &mut self.memory().kept {
            kept.push(message.to_string());
        }
        self.socket.say(message);
    }

    /// All that was said, one in each line.
    pub fn kept(&self) -> Option<String> {
        self.memory().kept.as_ref().map(|kept| format!("[\n{}\n]\n", kept.join(",\n")))
    }

    /// Tells the page of a step.
    pub fn step(&self, step: &AyazStep) {
        if step.mark == ayaz_runtime::AyazMark::Reached {
            self.memory().line = (step.script.clone(), step.line);
        }
        let mut message = AyazJson::object([
            ("step", AyazDrawn::small(step.mark)),
            ("script", step.script.as_str().into()),
            ("line", step.line.into()),
            ("now", AyazDrawn::number(step.now)),
        ]);
        if let Some(result) = step.result {
            message = message.with("result", AyazDrawn::small(result));
        }
        self.say(&message);
    }

    /// The page does this function from now on: `{"at":"@first.@home","on":"Door.open"}`.
    pub fn give(&self, runtime: &mut AyazRuntime, own: &AyazJson) -> Result<(), AyazRefusal> {
        let (at, on) = (own.get("at").text().to_string(), own.get("on").text().to_string());
        let (calls, message) = (self.clone(), own.clone());
        let work = move |runtime: &mut AyazRuntime, order: &AyazOrder| {
            calls.call(&message, runtime.now(), order);
            AyazWork::Later
        };
        let given = runtime.at(&at).on(&on, work);
        given.map_err(|why| Self::teach(runtime.model(), why, &at, &on))
    }

    /// Tells the page to do something.
    fn call(&self, own: &AyazJson, now: AyazNumber, order: &AyazOrder) {
        let (id, (script, line)) = {
            let mut memory = self.memory();
            memory.count += 1;
            let id = memory.count;
            memory.open.insert(id, order.ticket);
            (id, memory.line.clone())
        };
        self.say(&AyazJson::object([
            ("call", own.get("on").clone()),
            ("at", own.get("at").clone()),
            ("id", id.into()),
            ("now", AyazDrawn::number(now)),
            ("script", script.into()),
            ("line", line.into()),
            ("given", AyazJson::list(order.given.iter().map(Self::given))),
        ]));
    }

    /// Something that is handed over. A thing has a name, and a yes or no has one too.
    fn given(own: &AyazArgument) -> AyazJson {
        match &own.value {
            AyazArgumentValue::Text(text) => text.as_str().into(),
            AyazArgumentValue::Number(number) | AyazArgumentValue::Time(number) => {
                AyazDrawn::number(*number)
            }
            AyazArgumentValue::Thing(_) | AyazArgumentValue::Truth(_) => own.name.as_str().into(),
        }
    }

    /// Hears what the page says.
    pub fn hear(&self, runtime: &mut AyazRuntime, own: &AyazJson) -> Result<(), AyazRefusal> {
        let nothing = AyazJson::Null;
        if own.get("done") != &nothing {
            let ticket = self.memory().open.remove(&own.get("done").count());
            let work = match (own.get("why"), own.get("is")) {
                (AyazJson::Text(why), _) => AyazWork::Broken(why.clone()),
                (_, AyazJson::Truth(false)) => AyazWork::NotDone,
                _ => AyazWork::Done,
            };
            // What was given up long ago is over already.
            if let Some(ticket) = ticket {
                runtime.finish(ticket, work);
            }
            return Ok(());
        }
        if own.get("tell") != &nothing {
            let ticket = self.memory().open.get(&own.get("id").count()).copied();
            return ticket
                .map_or(Ok(()), |own_ticket| runtime.tell(own_ticket, own.get("tell").text()));
        }
        let (at, is_fired) = (own.get("at").text(), own.get("fire") != &nothing);
        let said = own.get(if is_fired { "fire" } else { "set" }).text();
        let mut home = runtime.at(at);
        let done = match own.get("to") {
            _ if is_fired => home.fire(said),
            AyazJson::List(things) => {
                home.set_things(said, &things.iter().map(AyazJson::text).collect::<Vec<_>>())
            }
            AyazJson::Number(number) => home.set_float(said, *number),
            AyazJson::Truth(is_so) => home.set(said, *is_so),
            _ => home.set(said, true),
        };
        done.map_err(|why| Self::teach(runtime.model(), why, at, said))
    }

    /// A short name means only the one at home. When there is one elsewhere, it is said where.
    fn teach(
        model: &AyazModel,
        AyazRefusal(why): AyazRefusal,
        at: &str,
        said: &str,
    ) -> AyazRefusal {
        let name = said.split(['.', '(']).next().unwrap_or_default();
        let end = format!(".{name}");
        let all = model.symbols().map(|(_, own)| own.address());
        let homes = all.filter_map(|own| own.strip_suffix(&end).map(str::to_string));
        let homes: Vec<_> = homes.filter(|own| own != at).collect();
        let Some(home) = homes.first().filter(|_| !name.is_empty()) else {
            return AyazRefusal(why);
        };
        let stands = match at {
            "" => "The page has not said where it stands".to_string(),
            at => format!("The page stands in {at}"),
        };
        AyazRefusal(format!(
            "{why}\n{stands}, and '{name}' lies in {}. Write new Ayaz('{home}') for all of it, or \
             world.at('{home}') for this one.",
            homes.join(" and in ")
        ))
    }
}
