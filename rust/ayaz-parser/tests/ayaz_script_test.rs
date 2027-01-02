//! Holds the scripts against the reader in C#.
//!
//! `dotnet run --project csharp/Ayaz.Language.Tests -- photograph scripts <album> 3000` writes the
//! album, and with `AYAZ_SCRIPTS` another one is taken.

#[path = "shared/ayaz_shared.rs"]
mod ayaz_shared;

use ayaz_lexer::{AyazError, AyazLexer, AyazVocabulary};
use ayaz_parser::{
    AyazAction, AyazCase, AyazEachSource, AyazOn, AyazPage, AyazParser, AyazRepeat, AyazResult,
    AyazScript, AyazStart, AyazStatement,
};
use ayaz_shared::{ABOUT_NAMES, knows_better, mark_line, say, say_call};

/// What the teacher says about the sense of a script, and not about its form. The analyzer will.
const ABOUT_SENSE: [&str; 23] = [
    "An event is over in a moment",
    "' joins events with events",
    "' does not go with an event;",
    "No script with the name '",
    "No function (fun) here.",
    "Behind 'await' stands a command,",
    "' is not a type.",
    "' is a name already.",
    "' is declared already.",
    "it only happens.",
    "only answers, it does nothing.",
    "' tells of: ",
    "Here stands how long,",
    "How often stands here, 'push_count.turn';",
    "' is not a number.",
    "How often is said with its unit:",
    "Say what it is, by the name",
    " needs 'way_in':",
    "This would go round without a rest,",
    "Nobody ever comes here:",
    "Nothing is ever handed on:",
    "Here it would start again and again,",
    "This script never does that,",
];

/// What each page of the album has come to.
#[derive(Default)]
struct AyazTally {
    /// Without a mistake, and the same tree.
    clean: usize,
    /// The same mistake.
    formed: usize,
    /// The teacher's mistake comes later with us: we say another one before.
    later: usize,
    /// About the sense, which the parser does not know.
    sense: usize,
    /// We say it better. The README has the list.
    better: usize,
    /// What nobody can explain.
    wrong: Vec<String>,
}

impl AyazTally {
    /// Compares one page.
    fn add(&mut self, text: &str, said: &str) {
        let (page, mistakes) = read(text);
        let ours: Vec<_> =
            mistakes.iter().map(|m| format!("!{}", m.to_string().replace('\n', "\\n"))).collect();
        let tree = page.scripts.iter().take(1).map(|own| format!(".{}", say_script(own)));
        let first = ours.first().cloned().unwrap_or_else(|| tree.collect());
        // He looks at all names before he looks at anything else.
        let is_ahead =
            mark_line(&first) >= mark_line(said) || said.contains("is declared already.");
        if first == said {
            *(if said.starts_with('!') { &mut self.formed } else { &mut self.clean }) += 1;
        } else if ours.iter().any(|mistake| mistake == said) {
            self.later += 1;
        } else if says_it_better(said, &first) {
            self.better += 1;
        } else if !is_ahead && reads_fields_first(text, said) {
            self.later += 1;
        } else if knows_better(said, &first) || is_about_sense(said) && is_ahead {
            self.sense += 1;
        } else {
            self.wrong.push(format!("{text}\n  teacher: {said}\n  ours:    {first}"));
        }
    }
}

#[test]
fn the_scripts_are_the_same() {
    let own = format!("{}/tests/scripts.txt", env!("CARGO_MANIFEST_DIR"));
    let path = std::env::var("AYAZ_SCRIPTS").unwrap_or(own);
    let album = std::fs::read_to_string(&path).unwrap_or_default();
    let lines: Vec<_> = album.lines().collect();
    let mut all = AyazTally::default();
    for photo in lines.chunk_by(|_, next| !next.starts_with('=')) {
        let [text, said] = photo else { continue };
        all.add(text.strip_prefix('=').unwrap_or(text), said);
    }
    let AyazTally { clean, formed, later, sense, better, mut wrong } = all;
    println!(
        "{clean} clean, {formed} with a mistake, {later} said later, {sense} about the sense, \
         {better} said better; {} differ",
        wrong.len()
    );
    assert!(clean > 100 && formed > 50, "There is no album at {path}");
    wrong.truncate(20);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn every_mistake_is_told() {
    let text = "script Story\n   trigger\n      gate.knocked 3\n   end trigger\n   work\n      \
                wait\n      gate.open()\n      gate\n   end work\nend script";
    let (page, mistakes) = read(text);
    let lines: Vec<_> = mistakes.iter().map(|mistake| mistake.place.line).collect();
    assert_eq!(lines, [4, 7, 9]);
    // What is right is there all the same.
    assert_eq!(page.scripts.first().map(|own| own.work.len()), Some(1));
}

/// Where Rust does not say what the teacher says, and why. It stands in the README too.
fn says_it_better(said: &str, ours: &str) -> bool {
    let both = |his: &str, own: &str| said.contains(his) && ours.contains(own);
    // He has lost the `end if` when he looks for the `if` of an `else`.
    both("' is empty.", "This 'else' has no 'if'.")
        || both("Nothing is done here when it is so.", "'if' is empty.")
        || both("The line ends here;", "This 'else' has no 'if'.")
        || said.starts_with('.') && ours.contains("This 'else' has no 'if'.")
        // A comparison has a sign that one can turn round, so `not` is wrong in front of it.
        || both("when it is so. Write: if ", "when it is so. Ask the other way round,")
        // Two lines in a `trigger`: he asks for the `work`.
        || both("' needs a 'work' here.", "stands one condition, in one line.")
}

/// He reads every `input` and `output` before anything else, and we go from the top to the bottom.
fn reads_fields_first(text: &str, said: &str) -> bool {
    let above: Vec<_> = text.split("\\n").take(mark_line(said).saturating_sub(1)).collect();
    let part = above.iter().rev().find(|line| {
        line.starts_with("   ") && !line.starts_with("    ") && !line.trim().starts_with("end")
    });
    part.is_some_and(|line| ["input", "output"].iter().any(|word| line.trim().starts_with(word)))
}

/// Whether the parser cannot know it.
fn is_about_sense(said: &str) -> bool {
    let mut parts = ABOUT_NAMES.iter().chain(&ABOUT_SENSE);
    let is_other_type = said.contains("' is a ") && said.contains(", and '");
    said.starts_with('!') && (is_other_type || parts.any(|part| said.contains(part)))
}

fn read(text: &str) -> (AyazPage, Vec<AyazError>) {
    let (file, vocabulary) = ("a/b/A.ayaz", AyazVocabulary::standard());
    let page = format!("package @a.@b\n{}\ntype Door", text.replace("\\n", "\n"));
    let (lines, mut mistakes) = AyazLexer::new(file, &page, &vocabulary).read();
    let (page, more) = AyazParser::new(file, &vocabulary).read(lines);
    mistakes.extend(more);
    (page.unwrap_or_default(), mistakes)
}

/// A word in front of something, when there is something.
fn behind(word: &str, text: Option<String>) -> String {
    text.map(|text| format!(" {word} {text}")).unwrap_or_default()
}

/// Several, with a comma between them, when there are any.
fn list(word: &str, all: Vec<String>) -> String {
    if all.is_empty() { String::new() } else { format!(" {word} [{}]", all.join(", ")) }
}

fn say_script(own: &AyazScript) -> String {
    let secret = if own.is_secret { " secret" } else { "" };
    let intent: String =
        own.intent.iter().map(|text| format!(" \"{}\"", text.replace('\n', "\\n"))).collect();
    let inputs = own.inputs.iter().map(|one| {
        let otherwise = one.otherwise.as_ref().map(|value| format!(" {value}"));
        format!("{} {}{}", one.what.kind, one.what.name, otherwise.unwrap_or_default())
    });
    let outputs =
        own.outputs.iter().map(|one| format!("{} {} {}", one.what.kind, one.what.name, one.origin));
    let finally = Some(&own.finally).filter(|all| !all.is_empty()).map(|all| say_all(all));
    let promises: String =
        own.promises.iter().map(|call| format!(" promise {}", say_call(call))).collect();
    format!(
        "script{secret}{intent}{}{} work {}{}{}{}{promises}",
        behind("trigger", own.trigger.as_ref().map(say)),
        list("input", inputs.collect()),
        say_all(&own.work),
        list("output", outputs.collect()),
        behind("finally", finally),
        behind("within", own.within.as_ref().map(ToString::to_string)),
    )
}

fn say_all(all: &[AyazStatement]) -> String {
    let all: Vec<_> = all.iter().map(|one| say_action(&one.action)).collect();
    format!("{{{}}}", all.join("; "))
}

fn say_action(own: &AyazAction) -> String {
    match own {
        AyazAction::Call(call) => say_call(call),
        AyazAction::WaitTime(time) => format!("wait {time}"),
        AyazAction::WaitUntil(condition) => format!("until {}", say(condition)),
        AyazAction::AwaitCall { call, within, on } => {
            let within = behind("within", within.as_ref().map(ToString::to_string));
            format!("await {}{within}{}", say_call(call), say_cases(on))
        }
        AyazAction::AwaitScript { start, on } => {
            format!("await {}{}", say_start(start), say_cases(on))
        }
        AyazAction::AwaitTask { task, on } => format!("await {task}{}", say_cases(on)),
        AyazAction::Task(start) => format!("task {}", say_start(start)),
        AyazAction::On(on) => say_cases(on).trim().to_string(),
        AyazAction::If(branches, otherwise) => {
            // The teacher puts an 'else if' inside of an 'else'.
            let last = if otherwise.is_empty() { String::new() } else { say_all(otherwise) };
            branches.iter().rev().fold(last, |last, branch| {
                let last = if last.starts_with("if ") { format!("{{{last}}}") } else { last };
                let last = if last.is_empty() { last } else { format!(" else {last}") };
                format!("if {} {}{last}", say(&branch.condition), say_all(&branch.inside))
            })
        }
        AyazAction::Repeat(own) => say_repeat(own),
        AyazAction::Each(own) => {
            let source = match &own.source {
                AyazEachSource::Things(call) => say_call(call),
                AyazEachSource::Choice(name) => name.to_string(),
            };
            format!("each {} from {source} {}", own.name, say_all(&own.inside))
        }
    }
}

fn say_repeat(own: &AyazRepeat) -> String {
    format!(
        "repeat{}{}{}{} {}",
        own.turns.as_ref().map(|turns| format!(" {turns}")).unwrap_or_default(),
        behind("until", own.until.as_ref().map(say)),
        if own.below.is_some() { " below" } else { "" },
        behind("within", own.within.as_ref().map(ToString::to_string)),
        say_all(&own.inside)
    )
}

fn say_start(own: &AyazStart) -> String {
    let mut given: Vec<_> = own
        .given
        .iter()
        .map(|one| {
            let input = one.input.as_ref().map(ToString::to_string);
            format!("{}: {}", input.unwrap_or_default(), one.value)
        })
        .collect();
    given.sort();
    format!("{} {}({})", own.script, own.name, given.join(", "))
}

fn say_cases(all: &[AyazOn]) -> String {
    let say_result = |result: &AyazResult| format!("{result:?}");
    let say_case = |case: &AyazCase| match case {
        AyazCase::Results(results) => results.iter().map(say_result).collect::<Vec<_>>(),
        AyazCase::Events(names) => names.iter().map(ToString::to_string).collect(),
    };
    let all = all
        .iter()
        .map(|on| format!(" on {} {}", say_case(&on.when).join(" "), say_all(&on.inside)));
    all.collect()
}
