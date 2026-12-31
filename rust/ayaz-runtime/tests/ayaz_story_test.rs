//! Tells stories and compares every single step with what the teacher in C# did. The album
//! `stories.txt` was written by `photograph runs`; a bigger one stands in `AYAZ_RUNS`.
//!
//! In the album stands behind `#` the stage, on which everything plays; behind `=` the scripts;
//! behind `*` how the host carries out one order after the other; behind `>` what the host says.
//! All that follows from it stands below: `.` for a step, `!` for news, `+` for an order.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "A test that falls has told what is wrong. The engine itself may not."
)]

use ayaz_analyzer::{AyazAnalyzer, AyazModel};
use ayaz_lexer::{AyazBasic, AyazLexer, AyazNumber, AyazVocabulary};
use ayaz_parser::{AyazParser, AyazProject};
use ayaz_runtime::{
    AyazArgument, AyazArgumentValue, AyazAsked, AyazNews, AyazOrder, AyazRefusal, AyazRuntime,
    AyazStep, AyazTicket, AyazWork,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// So many lines stand in the album below one action. The rest was not written down.
const MOST: usize = 400;
/// Where everything is at home.
const HOME: &str = "@a.@b";

/// What happened, and the orders that the host has not finished yet.
#[derive(Default)]
struct AyazTape {
    /// The lines, written as in the album.
    lines: Vec<String>,
    /// How many orders were given.
    orders: usize,
    /// Those that are not over, by their number.
    later: HashMap<usize, AyazTicket>,
}

/// The tape, for all who write on it.
type AyazShared = Arc<Mutex<AyazTape>>;

/// Lines in one line, as the album keeps them.
fn flat(text: &str) -> String {
    text.replace('\\', "\\\\").replace('\n', "\\n")
}

/// The other way round.
fn unflat(text: &str) -> String {
    text.replace("\\\\", "\u{1}").replace("\\n", "\n").replace('\u{1}', "\\")
}

/// Reads a page. That something is used by nobody disturbs no story.
fn read(text: &str, words: &AyazVocabulary) -> AyazModel {
    let (lines, _) = AyazLexer::new("a/b/A.ayaz", text, words).read();
    let (page, wrong) = AyazParser::new("a/b/A.ayaz", words).read(lines);
    assert!(wrong.is_empty(), "{wrong:?}\n{text}");
    let project = AyazProject::new(page);
    let (model, mut wrong) = AyazAnalyzer::new(&project, words).read();
    wrong.retain(|own| !own.message.contains("is never used"));
    assert!(wrong.is_empty(), "{wrong:?}\n{text}");
    model
}

/// A number or nothing.
fn show(number: Option<AyazNumber>) -> String {
    number.map_or("-".to_string(), |number| number.rounded(28))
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
        AyazNews::Missed(why) => format!("!missed {why}"),
        AyazNews::Late(why) => format!("!late {why}"),
    }
}

/// What was handed over.
fn argument(own: &AyazArgument) -> String {
    let text = match &own.value {
        AyazArgumentValue::Text(text) => format!("'{text}'"),
        AyazArgumentValue::Thing(_) => String::new(),
        _ => format!("={}", show(Some(own.number()))),
    };
    format!("{}{text}", own.name)
}

/// Does an order in the way that the album says.
fn work(
    name: &str,
    works: &[String],
    tape: &AyazShared,
    runtime: &mut AyazRuntime,
    order: &AyazOrder,
) -> AyazWork {
    let given: Vec<_> = order.given.iter().map(argument).collect();
    let how = {
        let mut tape = tape.lock().unwrap();
        let number = tape.orders;
        tape.orders += 1;
        tape.lines.push(format!("+{number} {name} {}", given.join(" ")));
        let how = works[number % works.len()].clone();
        if how == "L" {
            tape.later.insert(number, order.ticket);
        }
        how
    };
    if how == "1" && matches!(name, "Door.open" | "Door.shut") {
        let question = format!("{}.is_open()", order.owner());
        runtime.at(HOME).set(&question, name == "Door.open").unwrap();
    }
    answer(&how)
}

/// How something went.
fn answer(how: &str) -> AyazWork {
    match how {
        "1" => AyazWork::Done,
        "0" => AyazWork::NotDone,
        "x" => AyazWork::Broken("it broke".to_string()),
        _ => AyazWork::Later,
    }
}

/// The host says something.
fn act(runtime: &mut AyazRuntime, tape: &AyazShared, said: &str) -> Result<(), AyazRefusal> {
    let words: Vec<_> = said.split(' ').collect();
    let ticket = |number: &str| tape.lock().unwrap().later[&number.parse().unwrap()];
    match words[..] {
        ["set", question, answer] => runtime.at(HOME).set(question, answer == "1"),
        ["number", question, number] => {
            runtime.at(HOME).set_number(question, AyazNumber::parse(number).unwrap())
        }
        ["things", question, ref things @ ..] => runtime.at(HOME).set_things(question, things),
        ["start"] => runtime.start(),
        ["hold"] => {
            runtime.hold();
            Ok(())
        }
        ["go"] => {
            runtime.go_on();
            Ok(())
        }
        ["step"] => {
            runtime.step_on();
            Ok(())
        }
        ["say", ref words @ ..] => runtime.say(&words.join(" ")),
        ["fire", event] => runtime.at(HOME).fire(event),
        ["advance", time] => runtime.advance(Duration::from_secs_f64(time.parse().unwrap())),
        ["tell", number, event] => runtime.tell(ticket(number), event),
        ["finish", number, how] => {
            runtime.finish(ticket(number), answer(how));
            tape.lock().unwrap().later.remove(&number.parse().unwrap());
            Ok(())
        }
        _ => {
            runtime.stop();
            Ok(())
        }
    }
}

/// Yes or no, as the teacher writes it.
fn truth(is_so: bool) -> &'static str {
    if is_so { "True" } else { "False" }
}

/// How the time stands, as it stands in the album.
fn pace(runtime: &AyazRuntime) -> String {
    let own = runtime.pace();
    let [held, flows, wants] = [own.is_held, own.flows, own.wants_step].map(truth);
    let next = own.next.map_or("-".to_string(), |(run, line)| format!("{run}:{line}"));
    format!("~{held} {flows} {wants} {} {next}", own.door)
}

/// What a line asks, as it stands in the album.
fn asked(own: &AyazAsked) -> String {
    let asks = own.asks.iter().map(|ask| {
        let kind = match ask.basic {
            None => "Event",
            Some(AyazBasic::Number) => "Number",
            Some(AyazBasic::Time) => "Time",
            Some(_) => "Question",
        };
        let wants = ask.wants.map_or("-", truth);
        format!("{} {kind} {} {} {wants}", ask.text, show(ask.is), truth(ask.is_needed))
    });
    let run = own.run.map_or("-".to_string(), |run| run.to_string());
    format!("^{} {run} {} {}", own.script, own.line, asks.collect::<Vec<_>>().join("; "))
}

/// Everything ready, before the first word of the host.
fn ready(
    page: &str,
    works: &str,
    stage: &str,
    words: &Arc<AyazVocabulary>,
) -> (AyazRuntime, AyazShared) {
    let model = read(&format!("package {HOME}\n{page}\n{stage}"), words);
    let mut runtime = AyazRuntime::new(model.into(), words.clone());
    let tape = AyazShared::default();
    let works: Arc<[String]> = works.split(' ').map(str::to_string).collect();
    for name in ["Door.open", "Door.shut", "Door.give", "Lamp.light"] {
        let (tape, works) = (tape.clone(), works.clone());
        let done = move |runtime: &mut AyazRuntime, order: &AyazOrder| {
            work(name, &works, &tape, runtime, order)
        };
        runtime.at(HOME).on(name, done).unwrap();
    }
    let own = tape.clone();
    runtime.watch(move |seen| own.lock().unwrap().lines.push(step(seen)));
    let own = tape.clone();
    runtime.listen(move |_, heard| own.lock().unwrap().lines.push(news(heard)));
    (runtime, tape)
}

/// Tells one story. What differs first comes back.
fn tell(story: &str, stage: &str, words: &Arc<AyazVocabulary>) -> Option<String> {
    let (page, rest) = story.split_once('\n').unwrap();
    let page = unflat(page);
    let mut parts = rest.split("\n>");
    let works = parts.next().unwrap().trim_start_matches('*');
    let (mut runtime, tape) = ready(&page, works, stage, words);
    for (at, part) in parts.enumerate() {
        let mut lines = part.lines();
        let said = lines.next().unwrap();
        if let Err(AyazRefusal(why)) = act(&mut runtime, &tape, said) {
            tape.lock().unwrap().lines.push(format!("!refused {why}"));
        }
        if part.contains("\n~") {
            tape.lock().unwrap().lines.push(pace(&runtime));
        }
        if part.contains("\n^") {
            tape.lock().unwrap().lines.extend(runtime.asks().iter().map(asked));
        }
        let seen = std::mem::take(&mut tape.lock().unwrap().lines);
        let before = rest.split("\n>").skip(1).take(at + 1).collect::<Vec<_>>().join("\n>");
        let mut seen = seen.iter().take(MOST).map(String::as_str);
        loop {
            let (wanted, own) = (lines.next(), seen.next());
            if wanted != own {
                return Some(format!("{page}\n*{works}\n>{before}\nC#   {wanted:?}\nRust {own:?}"));
            }
            if own.is_none() {
                break;
            }
        }
    }
    None
}

/// Tells every story of an album. A bigger one stands behind the name `other`.
fn tell_all(album: &str, other: &str) {
    let own = format!("{}/tests/{album}", env!("CARGO_MANIFEST_DIR"));
    let album = std::fs::read_to_string(std::env::var(other).unwrap_or(own)).unwrap();
    let words = Arc::new(AyazVocabulary::standard());
    let mut stories = album.split("\n=");
    let stage = unflat(stories.next().unwrap().trim_start_matches('#'));
    let stories: Vec<_> = stories.collect();
    assert!(stories.len() > 50);
    let wrong: Vec<_> = stories.iter().filter_map(|own| tell(own, &stage, &words)).collect();
    let shortest = wrong.iter().min_by_key(|own| own.len());
    let first = shortest.cloned().unwrap_or_default();
    assert!(wrong.is_empty(), "{} of {} differ:\n{first}", wrong.len(), stories.len());
}

/// Every story goes as it went there.
#[test]
fn every_story_goes_as_the_teacher_told_it() {
    tell_all("stories.txt", "AYAZ_RUNS");
}

/// And it does so while somebody holds the scripts, goes step by step, and lets them go.
#[test]
fn every_held_story_goes_as_the_teacher_told_it() {
    tell_all("held.txt", "AYAZ_HELD");
}
