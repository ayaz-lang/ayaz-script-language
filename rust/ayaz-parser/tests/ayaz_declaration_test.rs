//! Holds what a page declares against the reader in C#.
//!
//! `dotnet run --project csharp/Ayaz.Language.Tests -- photograph declarations <album> samples 900`
//! writes the album, and with `AYAZ_DECLARATIONS` another one is taken.
//!
//! The teacher asks two things at once: whether a sentence is well formed, and whether the names in
//! it are known. The parser asks only the first; the second is for the analyzer. So not every
//! mistake of the teacher can be ours.
//!
//! In one place ours knows better: for `tpye` it asks whether `type` was meant. There the album was
//! corrected by hand.

use ayaz_lexer::{AyazError, AyazLexer, AyazVocabulary};
use ayaz_parser::{
    AyazConstant, AyazDefinition, AyazFunction, AyazPage, AyazParser, AyazReturn, AyazType,
    AyazValue, AyazWhen,
};

/// How the teacher speaks when he asks what a name means. That comes later with us.
const ABOUT_NAMES: [&str; 9] = [
    "' is a trait; it says what something can do, not what it is.",
    "I do not know '",
    "' is not a type.",
    "' is not a trait.",
    "' is a trait. It stands under the type",
    "' is a type, not a trait.",
    "' stands here twice.",
    " already.",
    "' is declared already.",
];

/// Two ways to say that a word stands where the name should be. The teacher takes the first when he
/// knows the word as a type, and we cannot know that yet.
const NO_NAME: [&str; 2] = ["A function (fun) gives back 'Bool'", "A name is written small;"];

#[test]
fn the_declarations_are_the_same() {
    let own = format!("{}/tests/declarations.txt", env!("CARGO_MANIFEST_DIR"));
    let path = std::env::var("AYAZ_DECLARATIONS").unwrap_or(own);
    let album = std::fs::read_to_string(&path).unwrap_or_default();
    let lines: Vec<_> = album.lines().collect();
    let (mut clean, mut formed, mut names, mut wrong) = (0, 0, 0, Vec::new());
    for photo in lines.chunk_by(|_, next| !next.starts_with('=')) {
        let [page, said @ ..] = photo else { continue };
        let (page, mistakes) = read(page.trim_start_matches('='));
        let ours: Vec<_> = mistakes.iter().map(say_mistake).collect();
        let is_right = match said.first() {
            Some(first) if first.starts_with('!') => {
                if ABOUT_NAMES.iter().any(|part| first.contains(part)) {
                    names += 1;
                    continue;
                }
                formed += 1;
                ours.iter().any(|own| is_same(own, first))
            }
            // What stands behind `when` is another album, and the teacher does not look at it here.
            _ if !ours.is_empty() && ours.iter().all(|own| own.contains(" when ")) => {
                names += 1;
                continue;
            }
            _ => {
                clean += 1;
                ours.is_empty() && page.map(|page| say_page(&page)).unwrap_or_default() == said
            }
        };
        if !is_right {
            wrong.push(format!("{}\n  teacher: {said:#?}\n  ours: {ours:#?}", photo.concat()));
        }
    }
    println!("{clean} clean, {formed} with a mistake, {names} about names; {} differ", wrong.len());
    assert!(clean > 50 && formed > 100, "There is no album at {path}");
    wrong.truncate(8);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// C# does not know that the big one of `ı` is `I`.
#[test]
fn a_small_name_is_shown_big() {
    let (_, mistakes) = read("package @a.@b\\ntype ışık");
    let messages: Vec<_> = mistakes.iter().map(|mistake| mistake.message.as_str()).collect();
    assert_eq!(messages, ["It starts with a big letter: Işık."]);
}

/// A line that is wrong is left out, and all the others of the type are there.
#[test]
fn a_mistake_keeps_the_rest() {
    let (page, mistakes) =
        read("package @a.@b\\ntype Door\\n   fun open()\\n   fun 3\\n   event lit");
    let types = page.map(|page| page.types).unwrap_or_default();
    assert_eq!(types.iter().flat_map(say_type).count(), 3);
    assert_eq!(mistakes.len(), 2);
}

/// The same words at the same place, or two ways to say the same.
fn is_same(ours: &str, theirs: &str) -> bool {
    let is_no_name = |said: &str| NO_NAME.iter().any(|part| said.contains(part));
    let place = |said: &str| said.split_once("\\n").map(|(_, place)| place.to_string());
    ours == theirs || is_no_name(ours) && is_no_name(theirs) && place(ours) == place(theirs)
}

fn read(page: &str) -> (Option<AyazPage>, Vec<AyazError>) {
    let (file, vocabulary) = ("a/b/A.ayaz", AyazVocabulary::standard());
    let page = page.replace("\\n", "\n");
    let (lines, mut mistakes) = AyazLexer::new(file, &page, &vocabulary).read();
    let (page, more) = AyazParser::new(file, &vocabulary).read(lines);
    mistakes.extend(more);
    (page, mistakes)
}

fn say_mistake(mistake: &AyazError) -> String {
    format!("!{}", mistake.to_string().replace('\n', "\\n"))
}

/// A type with nothing in it says nothing, as the teacher does it.
fn say_page(page: &AyazPage) -> Vec<String> {
    let is_empty = |own: &&AyazType| {
        let is_plain = !own.is_secret && own.extends.is_none() && own.traits.is_empty();
        !(is_plain && own.functions.is_empty() && own.events.is_empty())
    };
    let mut said: Vec<_> = page.constants.iter().map(say_constant).collect();
    said.extend(page.definitions.iter().map(say_definition));
    said.extend(page.types.iter().filter(is_empty).flat_map(say_type));
    said
}

fn say_constant(own: &AyazConstant) -> String {
    let (kind, value) = match &own.value {
        AyazValue::Number(number) => ("Number", number.to_string()),
        AyazValue::Time(seconds) => ("Time", seconds.to_string()),
        AyazValue::Text(text) => ("Text", text.replace('\n', "\\n")),
    };
    format!(".const {}{} {kind} {value}", own.name, say_secret(own.is_secret))
}

fn say_definition(own: &AyazDefinition) -> String {
    format!(".def {}{} {}", own.name, say_secret(own.is_secret), own.kind)
}

fn say_secret(is_secret: bool) -> &'static str {
    if is_secret { " secret" } else { "" }
}

fn say_type(own: &AyazType) -> Vec<String> {
    let kind = if own.is_trait { "trait" } else { "type" };
    let secret = say_secret(own.is_secret);
    let extends = own.extends.as_ref().map(|name| format!(" extends {name}")).unwrap_or_default();
    let traits: String = own.traits.iter().map(|name| format!(" {name}")).collect();
    let mut said = vec![format!(".{kind} {}{secret}{extends}{traits}", own.name)];
    said.extend(own.functions.iter().map(say_function));
    said.extend(own.events.iter().map(|e| format!(".event {}{}", e.name, say_when(&e.when))));
    said
}

fn say_function(own: &AyazFunction) -> String {
    let returns = match &own.returns {
        AyazReturn::Nothing => "nothing".to_string(),
        AyazReturn::Basic(basic) => format!("{basic:?}"),
        AyazReturn::Many(name) => format!("many {name}"),
    };
    let takes: Vec<_> = own.takes.iter().map(|taken| taken.kind.text.as_str()).collect();
    let tells: String = own.tells.iter().map(|name| format!(" {name}")).collect();
    let (name, when) = (&own.name, say_when(&own.when));
    format!(".fun {name} {returns} ({}){when}{tells}", takes.join(", "))
}

/// Only whether there is a condition. What it says is held against the teacher in another album.
fn say_when(when: &Option<AyazWhen>) -> &'static str {
    if when.is_some() { " when" } else { "" }
}
