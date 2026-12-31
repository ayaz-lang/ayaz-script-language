//! Holds the measures against the reader in C#.
//!
//! `dotnet run --project csharp/Ayaz.Language.Tests -- photograph measures <album> 3000` writes the
//! album, and with `AYAZ_MEASURES` another one is taken.

#[path = "shared/ayaz_shared.rs"]
mod ayaz_shared;

use ayaz_lexer::{AyazError, AyazLexer, AyazMath, AyazVocabulary};
use ayaz_parser::{
    AyazCalculation, AyazMeasure, AyazOperation, AyazOrder, AyazOrigin, AyazPage, AyazParser,
    AyazQuery, AyazSource,
};
use ayaz_shared::{ABOUT_NAMES, knows_better, say, say_call, say_operand};

/// How the teacher speaks of names here, besides those that he says about conditions.
const ABOUT_VALUES: [&str; 15] = [
    "' is declared already.",
    "' is not a number.",
    "' does not give many things to go through.",
    "' is a type and does not say which ones.",
    "A step goes up;",
    "A step does not change;",
    "The smaller one stands first.",
    "A query looks at 100000 numbers at most.",
    " has no size to go by;",
    "only count and exist work here.",
    "' is a name already.",
    "a number or a time stands here.",
    "A number and a time do not go together.",
    "' takes numbers, not times.",
    "nothing is divided by zero.",
];

#[test]
fn the_measures_are_the_same() {
    let own = format!("{}/tests/measures.txt", env!("CARGO_MANIFEST_DIR"));
    let path = std::env::var("AYAZ_MEASURES").unwrap_or(own);
    let album = std::fs::read_to_string(&path).unwrap_or_default();
    let lines: Vec<_> = album.lines().collect();
    let (mut clean, mut formed, mut names, mut wrong) = (0, 0, 0, Vec::new());
    let mut better = 0;
    for photo in lines.chunk_by(|_, next| !next.starts_with('=')) {
        let [text, said] = photo else { continue };
        let (page, mistakes) = read(text.strip_prefix('=').unwrap_or(text));
        let ours = say_page(&page, &mistakes);
        if says_it_better(text, said, &ours) {
            better += 1;
            continue;
        }
        // The teacher says so when he has read all the parts, and only then looks what is behind.
        if said.contains(": This gives a ") {
            if !ours.starts_with('.') && !ours.contains(": Nothing more stands in") {
                wrong.push(format!("{text}\n  teacher: {said}\n  ours:    {ours}"));
            }
            names += 1;
            continue;
        }
        if is_about_names(said, &ours) {
            names += 1;
            continue;
        }
        *(if said.starts_with('!') { &mut formed } else { &mut clean }) += 1;
        let is_there = mistakes.iter().any(|m| format!("!{m}").replace('\n', "\\n") == *said);
        if ours != *said && !is_there {
            wrong.push(format!("{text}\n  teacher: {said}\n  ours:    {ours}"));
        }
    }
    println!(
        "{clean} clean, {formed} with a mistake, {names} about names, {better} said better; {} \
         differ",
        wrong.len()
    );
    assert!(clean > 100 && formed > 50, "There is no album at {path}");
    wrong.truncate(20);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The first mistake, or the measure when there is none.
fn say_page(page: &AyazPage, mistakes: &[AyazError]) -> String {
    match mistakes.first() {
        Some(mistake) => format!("!{}", mistake.to_string().replace('\n', "\\n")),
        None => page.measures.iter().take(1).map(say_measure).collect(),
    }
}

/// Whether the teacher speaks of what a name means. That the parser cannot know; the analyzer will.
fn is_about_names(said: &str, ours: &str) -> bool {
    let is_known = ABOUT_NAMES.iter().chain(&ABOUT_VALUES).any(|part| said.contains(part));
    said.starts_with('!') && is_known || knows_better(said, ours)
}

/// The two places where Rust does not say what the teacher says. They stand in the README too.
fn says_it_better(text: &str, said: &str, ours: &str) -> bool {
    // Below a calculation he speaks of the parts of a query, though there is no query.
    let is_below = ours.contains(": This line belongs to nothing.")
        && text.contains(" from ")
        && (said.contains(": Nothing more stands in") || said.contains(": This gives a "));
    // When he proposes how to write it, he loses what stands before the last blank.
    let front = |said: &str| said.split("': measure ").next().map(str::to_string);
    let is_proposal = ours.contains(": Behind the name stands 'from': ");
    is_below || is_proposal && ours != said && front(ours) == front(said)
}

/// Behind the measure stand the declarations, and here one line is enough: it is only there so that
/// a measure without its end is noticed at the same place.
fn read(text: &str) -> (AyazPage, Vec<AyazError>) {
    let (file, vocabulary) = ("a/b/A.ayaz", AyazVocabulary::standard());
    let page = format!("package @a.@b\n{}\ntype Door", text.replace("\\n", "\n"));
    let (lines, mut mistakes) = AyazLexer::new(file, &page, &vocabulary).read();
    let (page, more) = AyazParser::new(file, &vocabulary).read(lines);
    mistakes.extend(more);
    (page.unwrap_or_default(), mistakes)
}

fn say_measure(own: &AyazMeasure) -> String {
    let kind = if own.kind == ayaz_lexer::AyazBasic::Bool {
        "Truth".to_string()
    } else {
        format!("{:?}", own.kind)
    };
    let secret = if own.is_secret { " secret" } else { "" };
    let origin = match &own.origin {
        AyazOrigin::Calculation(calculation) => say_calculation(calculation),
        AyazOrigin::Query(query) => say_query(query),
        AyazOrigin::Unfinished => "unfinished".to_string(),
    };
    format!(".{kind}{secret} {origin}")
}

fn say_calculation(own: &AyazCalculation) -> String {
    let (operation, parts) = match own {
        AyazCalculation::Name(name) => return name.text.clone(),
        AyazCalculation::Call(call) => return say_call(call),
        AyazCalculation::Join(operation, parts, _) => (operation, parts),
    };
    let sign = match operation {
        AyazOperation::Add => "+",
        AyazOperation::Subtract => "-",
        AyazOperation::Multiply => "*",
        AyazOperation::Divide => "/",
        AyazOperation::Math(math) => say_math(*math),
    };
    let parts: Vec<_> = parts.iter().map(say_calculation).collect();
    format!("({sign} {})", parts.join(" "))
}

fn say_math(math: AyazMath) -> &'static str {
    let known = AyazVocabulary::STANDARD_MATHS.iter().find(|&&(own, _)| own == math);
    known.map_or("?", |&(_, word)| word)
}

fn say_query(own: &AyazQuery) -> String {
    let source = match &own.source {
        AyazSource::Things(call) => say_call(call),
        AyazSource::Range(range) => {
            let step = range.step.as_ref().map(say_operand).unwrap_or("1".to_string());
            // The teacher has looked up already what the name of a step means.
            let step = step.replace("two", "2");
            format!("{} to {} step {step}", say_operand(&range.from), say_operand(&range.to))
        }
    };
    let filter = own.filter.as_ref().map(|filter| format!(" where {}", say(filter)));
    let order = match own.order {
        Some((AyazOrder::Up, _)) => " up",
        Some((AyazOrder::Down, _)) => " down",
        None => "",
    };
    let limit = own.limit.map(|limit| format!(" limit {limit}")).unwrap_or_default();
    let what = say_math(own.what.0);
    format!("{what} of {source}{}{order}{limit}", filter.unwrap_or_default())
}
