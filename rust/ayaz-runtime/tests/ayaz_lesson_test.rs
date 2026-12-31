//! The last lesson of the teacher in C#: every story that his own checks have played, with what the
//! host did and what followed. They were written by hand, one for each thing that matters.
//!
//! In `lessons.txt` stand the files behind `=`. Behind `>` stands what the host says, and below it
//! all that follows: `.` for a step, `!` for news, and `+` for an order. Behind `<` stands what the
//! host does while he carries that order out, and at its end how it went.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "A test that falls has told what is wrong. The engine itself may not."
)]

use ayaz_analyzer::{AyazModel, AyazReading};
use ayaz_lexer::{AyazNumber, AyazVocabulary};
use ayaz_runtime::{
    AyazArgument, AyazArgumentValue, AyazNews, AyazOrder, AyazRefusal, AyazRuntime, AyazStep,
    AyazTicket, AyazWork,
};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// What stands in the album and was not seen yet, and all that was different.
#[derive(Default)]
struct AyazTape {
    /// The lines that are still to come.
    lines: VecDeque<String>,
    /// Those that were seen, to show how one came there.
    seen: Vec<String>,
    /// The first line that was another one.
    wrong: Option<String>,
    /// The orders, by the numbers of the album.
    orders: HashMap<String, AyazTicket>,
}

/// The tape, for all who look at it.
type AyazShared = Arc<Mutex<AyazTape>>;

/// Lines in one line, as the album keeps them.
fn flat(text: &str) -> String {
    text.replace('\\', "\\\\").replace('\n', "\\n")
}

/// The other way round.
fn unflat(text: &str) -> String {
    text.replace("\\\\", "\u{1}").replace("\\n", "\n").replace('\u{1}', "\\")
}

/// A number or nothing.
fn show(number: Option<AyazNumber>) -> String {
    number.map_or("-".to_string(), |number| number.rounded(28))
}

/// Something has happened. It has to be what comes next in the album.
fn see(tape: &AyazShared, line: String) {
    let mut tape = tape.lock().unwrap();
    if tape.wrong.is_some() {
        return;
    }
    let wanted = tape.lines.front().cloned().unwrap_or_default();
    if wanted == line {
        tape.lines.pop_front();
        tape.seen.push(line);
    } else {
        tape.wrong = Some(format!("C#   {wanted}\nRust {line}"));
    }
}

/// A step as it stands in the album.
fn step(own: &AyazStep) -> String {
    let parent = own.parent.map_or("-".to_string(), |parent| parent.to_string());
    let result = own.result.map_or("-".to_string(), |result| format!("{result:?}"));
    let (now, until) = (show(Some(own.now)), show(own.until));
    let text = flat(own.text.as_deref().unwrap_or_default());
    let (run, script, mark, line) = (own.run, &own.script, own.mark, own.line);
    format!(".{run} {script} {mark:?} {line} {now} {until} {parent} {result} {text}")
}

/// A piece of news as it stands in the album.
fn news(own: &AyazNews) -> String {
    match own {
        AyazNews::Ended { script, result, why, .. } => {
            format!("!ended {script} {result:?} {}", flat(&why.join("|")))
        }
        AyazNews::Missed(why) => format!("!missed {}", flat(why)),
        AyazNews::Late(why) => format!("!late {}", flat(why)),
    }
}

/// What was handed over.
fn argument(own: &AyazArgument) -> String {
    let text = match &own.value {
        AyazArgumentValue::Text(text) => format!("'{}'", flat(text)),
        AyazArgumentValue::Thing(_) => String::new(),
        _ => format!("={}", show(Some(own.number()))),
    };
    format!("{}{text}", own.name)
}

/// How an order went.
fn work_of(how: &str) -> AyazWork {
    match how.split_once(' ') {
        Some((_, why)) => AyazWork::Broken(unflat(why)),
        None if how == "1" => AyazWork::Done,
        None if how == "0" => AyazWork::NotDone,
        None => AyazWork::Later,
    }
}

/// Carries out an order, and does all that the host did meanwhile.
fn work(tape: &AyazShared, runtime: &mut AyazRuntime, order: &AyazOrder) -> AyazWork {
    let model = runtime.model();
    let offer = model.offer(order.offer).unwrap();
    let owner = model.symbol(offer.owner).unwrap().address();
    let given: Vec<_> = order.given.iter().map(argument).collect();
    let number = tape.lock().unwrap().orders.len();
    let line = format!("+{number} {owner}.{} {}", offer.name, given.join(" "));
    tape.lock().unwrap().orders.insert(number.to_string(), order.ticket);
    see(tape, line);
    loop {
        let next = {
            let mut tape = tape.lock().unwrap();
            let next = tape.lines.front().filter(|own| own.starts_with('<')).cloned();
            next.inspect(|own| {
                tape.lines.pop_front();
                tape.seen.push(own.clone());
            })
        };
        let Some(next) = next else { return AyazWork::Done };
        if let Some(how) = next.strip_prefix("<is ") {
            return work_of(how);
        }
        act(runtime, tape, next.trim_start_matches('<'));
    }
}

/// The host says who is there: `hall.lamp() red|blue`. It is said where that somebody is at home.
fn set_things(runtime: &mut AyazRuntime, said: &str) -> Result<(), AyazRefusal> {
    let (question, things) = said.split_once(") ").unwrap_or((said, ""));
    let end = format!(".{}", question.split('.').next().unwrap());
    let all: Vec<_> = runtime.model().symbols().map(|(_, own)| own.address()).collect();
    let home = all.iter().find_map(|own| own.strip_suffix(&end)).unwrap_or_default();
    let things: Vec<_> = things.split('|').filter(|own| !own.is_empty()).collect();
    runtime.at(home).set_things(&format!("{})", question.trim_end_matches(')')), &things)
}

/// The host says something. When he is refused, that stands in the album too.
fn act(runtime: &mut AyazRuntime, tape: &AyazShared, said: &str) {
    let (what, rest) = said.split_once(' ').unwrap_or((said, ""));
    let ticket = |number: &str| tape.lock().unwrap().orders[number];
    let done = match what {
        // He knows only short names, as somebody who plays by hand.
        "say" => runtime.say(rest),
        "fire" => runtime.say(rest),
        "set" => {
            let (question, answer) = rest.rsplit_once(' ').unwrap();
            let not = if answer == "1" { "" } else { "not " };
            runtime.say(&format!("{not}{question}"))
        }
        "number" => runtime.say(rest),
        "things" => set_things(runtime, rest),
        "start" => runtime.start(),
        "advance" => runtime.advance(Duration::from_secs_f64(rest.parse().unwrap())),
        "tell" => {
            let (number, event) = rest.split_once(' ').unwrap();
            runtime.tell(ticket(number), event)
        }
        "finish" => {
            let (number, how) = rest.split_once(' ').unwrap();
            runtime.finish(ticket(number), work_of(how));
            Ok(())
        }
        _ => {
            runtime.stop();
            Ok(())
        }
    };
    if let Err(AyazRefusal(why)) = done {
        see(tape, format!("!refused {}", flat(&why)));
    }
}

/// Reads the files of a story. Nothing comes back when we do not take them.
fn read(files: &[&str], words: &AyazVocabulary) -> Option<AyazModel> {
    let files = files.iter().map(|own| own.trim_start_matches('=').split_once(' ').unwrap());
    let files: Vec<_> = files.map(|(file, text)| (file, unflat(text))).collect();
    let files = files.iter().map(|(file, text)| (*file, text.as_str()));
    let reading = AyazReading::of(files, words);
    reading.mistakes.is_empty().then_some(reading.model)
}

/// Tells one story. What differs first comes back.
fn tell(story: &[&str], words: &Arc<AyazVocabulary>) -> Option<String> {
    let count = story.iter().take_while(|own| own.starts_with('=')).count();
    let (files, lines) = story.split_at(count);
    let Some(model) = read(files, words) else { return Some("It cannot be read.".to_string()) };
    let mut runtime = AyazRuntime::new(model.into(), words.clone());
    let lines = lines.iter().map(ToString::to_string).collect();
    let tape = Arc::new(Mutex::new(AyazTape { lines, ..AyazTape::default() }));
    let own = tape.clone();
    runtime
        .on_others(move |runtime: &mut AyazRuntime, order: &AyazOrder| work(&own, runtime, order));
    let own = tape.clone();
    runtime.watch(move |seen| see(&own, step(seen)));
    let own = tape.clone();
    runtime.listen(move |_, heard| see(&own, news(heard)));
    loop {
        let next = {
            let mut tape = tape.lock().unwrap();
            if let Some(wrong) = &tape.wrong {
                let files: Vec<_> = files.iter().map(|own| unflat(own)).collect();
                return Some(format!("{}\n{}\n{wrong}", files.join("\n"), tape.seen.join("\n")));
            }
            let next = tape.lines.pop_front();
            next.inspect(|own| tape.seen.push(own.clone()))
        };
        let next = next?;
        match next.strip_prefix('>') {
            Some(said) => act(&mut runtime, &tape, said),
            None => tape.lock().unwrap().wrong = Some(format!("C#   {next}\nRust nothing")),
        }
    }
}

#[test]
fn every_story_of_his_checks_goes_as_he_told_it() {
    let words = Arc::new(AyazVocabulary::standard());
    let lines: Vec<_> = include_str!("lessons.txt").lines().collect();
    let stories = lines.chunk_by(|own, next| own.starts_with('=') || !next.starts_with('='));
    let (mut many, mut wrong) = (0, Vec::new());
    for story in stories {
        many += 1;
        wrong.extend(tell(story, &words));
    }
    assert!(many > 100);
    let first = wrong.iter().min_by_key(|own| own.len()).cloned().unwrap_or_default();
    assert!(wrong.is_empty(), "{} of {many} differ:\n{first}", wrong.len());
}
