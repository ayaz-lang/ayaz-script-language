//! What several tests need: how a condition is written in an album, and which mistakes of the
//! teacher are about names.

use ayaz_lexer::AyazVocabulary;
use ayaz_parser::{AyazCall, AyazComparison, AyazCondition, AyazOperand, AyazResult};

/// How the teacher speaks when he asks what a name means. That comes later with us.
pub const ABOUT_NAMES: [&str; 26] = [
    "' cannot be handed over.",
    "' is a type; say which one.",
    "I do not know '",
    "' is not a script.",
    "' is not a constant (const) or a measure.",
    "' is not a name written with 'def'.",
    "' stands here twice.",
    "' has no '",
    "' is a command; here stands",
    "' is an event; a query asks a question.",
    "' gives no number.",
    "' gives many things, not yes or no.",
    "' is a Lamp, not a number;",
    "' is a number; compare it,",
    "' is an event and over in a moment.",
    "Parentheses belong to it",
    "A type does nothing by itself.",
    "Behind a script stands how it went:",
    "A number and a time cannot be compared:",
    "' is true or false",
    "An event has no parentheses.",
    "An event takes nothing,",
    " takes ",
    "' is a package.",
    "wants to know about whom.",
    "Behind a command stands how it went:",
];

/// The teacher knows that `two` is a number and `is_open()` a yes or no, so he stops earlier: at a
/// number without a sign behind it, at a question with one, or at a name that means nothing here.
/// We may go on and find something further to the right, but never further to the left.
pub fn knows_more(said: &str) -> bool {
    let word = said.split('\'').rev().nth(1).unwrap_or_default();
    let is_name = AyazVocabulary::standard().keyword_of(word).is_none()
        && word.starts_with(|sign: char| sign.is_alphabetic());
    let is_sign = ["=", "<>", ">", "<", ">=", "<=", "+", "-", "*", "/", "("].contains(&word);
    let is_result = ["flawless", "flawed", "failed"].contains(&word);
    said.contains("Compare it with = <>")
        || said.contains("What was given makes no difference here,")
        || said.contains("Nothing is joined in these parentheses,")
        || said.contains("No function (fun) inside a function.")
        || said.contains("Behind the question stands 'then',") && (is_sign || is_result)
        || said.contains("The line ends here;") && (is_sign || is_result)
        || said.contains("')' stands here, not '") && (is_sign || is_result)
        || said.contains("A condition stands here,") && is_name
        || said.contains("A type knows only itself.") && is_name
}

/// Two mistakes are marked where something begins, but they are found where it ends.
pub fn turns_back(said: &str) -> bool {
    ["Nothing is joined", "Turn the sign round"].iter().any(|part| said.contains(part))
}

/// How far to the right the mark stands. Without a mistake it is behind everything.
pub fn mark(said: &str) -> usize {
    let line = said.rsplit("\\n").next().filter(|_| said.starts_with('!'));
    line.map_or(usize::MAX, |line| line.chars().count())
}

/// In which line the mistake is. Without one it is behind everything.
pub fn mark_line(said: &str) -> usize {
    let line = said.split("line ").nth(1).and_then(|rest| rest.split(':').next());
    line.and_then(|line| line.parse().ok()).unwrap_or(usize::MAX)
}

/// Whether the teacher has stopped at a name of which we do not know yet what it means, and so we
/// went on.
pub fn knows_better(said: &str, ours: &str) -> bool {
    let is_ahead = mark_line(ours) > mark_line(said)
        || mark_line(ours) == mark_line(said) && mark(ours) >= mark(said);
    ours != said && knows_more(said) && (is_ahead || turns_back(ours) || turns_back(said))
}

pub fn say(condition: &AyazCondition) -> String {
    let join = |all: &[AyazCondition]| all.iter().map(say).collect::<Vec<_>>().join(" ");
    match condition {
        AyazCondition::Not(inside) => format!("(not {})", say(inside)),
        AyazCondition::All(all) => format!("(and {})", join(all)),
        AyazCondition::Any(all) => format!("(or {})", join(all)),
        AyazCondition::One(both) => format!("(xor {})", join(both.as_slice())),
        AyazCondition::Compare(left, sign, right) => {
            format!("({} {} {})", say_operand(left), say_sign(*sign), say_operand(right))
        }
        AyazCondition::Ends(name, results) => format!("({name} {})", say_results(results)),
        AyazCondition::Call(call) => say_call(call),
        AyazCondition::Name(name) => name.text.clone(),
    }
}

pub fn say_results(results: &[AyazResult]) -> String {
    results.iter().map(|result| format!("{result:?}")).collect::<Vec<_>>().join(" ")
}

fn say_sign(sign: AyazComparison) -> &'static str {
    match sign {
        AyazComparison::Same => "=",
        AyazComparison::Other => "<>",
        AyazComparison::More => ">",
        AyazComparison::Less => "<",
        AyazComparison::AtLeast => ">=",
        AyazComparison::AtMost => "<=",
    }
}

pub fn say_operand(operand: &AyazOperand) -> String {
    match operand {
        AyazOperand::Number(number, _) => number.to_string(),
        AyazOperand::Name(name) => name.text.clone(),
        AyazOperand::Call(call) => say_call(call),
    }
}

pub fn say_call(call: &AyazCall) -> String {
    let owner = call.owner.as_ref().map(|owner| format!("{owner}.")).unwrap_or_default();
    let given = call.arguments.as_ref().map(|given| {
        let names: Vec<_> = given.iter().map(ToString::to_string).collect();
        format!("({})", names.join(", "))
    });
    format!("{owner}{}{}", call.name, given.unwrap_or_default())
}
