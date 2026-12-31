//! Pages that nobody writes, but that a broken program or a bad joke can bring. The engine lives
//! inside of a game, so it has to say what is wrong, and neither fall nor stand still.

use ayaz_lexer::{AyazLexer, AyazVocabulary};
use ayaz_parser::AyazParser;

/// The first mistake of a page with these lines.
fn first_mistake(lines: &str) -> String {
    let vocabulary = AyazVocabulary::standard();
    let page = format!("package @a.@b\n{lines}");
    let (lines, mut mistakes) = AyazLexer::new("a/b/A.ayaz", &page, &vocabulary).read();
    mistakes.extend(AyazParser::new("a/b/A.ayaz", &vocabulary).read(lines).1);
    mistakes.first().map(|mistake| mistake.message.clone()).unwrap_or_default()
}

/// A query with this condition.
fn query(condition: &str) -> String {
    format!(
        "measure Number x\n   select y\n   from 1 to 3\n   where {condition}\n   do count(y)\n\
         end measure"
    )
}

#[test]
fn parentheses_have_an_end() {
    let line = |count| {
        let (open, close) = ("(".repeat(count), " + b)".repeat(count));
        format!("measure Number x from {open}a{close} + c")
    };
    assert_eq!(first_mistake(&line(100)), "");
    assert!(first_mistake(&line(101)).starts_with("Too many parentheses"));
    assert!(first_mistake(&line(100_000)).starts_with("Too many parentheses"));
}

#[test]
fn a_condition_does_not_go_deep() {
    let parentheses = query(&"(".repeat(100_000));
    assert!(first_mistake(&parentheses).starts_with("No parentheses inside parentheses."));
    assert_eq!(first_mistake(&query(&"not ".repeat(100_000))), "Once 'not' is enough.");
}

#[test]
fn a_long_line_is_read_once() {
    let sum = format!("measure Number x from a{}", " + a".repeat(200_000));
    assert_eq!(first_mistake(&sum), "");
}

#[test]
fn blocks_can_stand_deep() {
    let steps = (1..1500).map(|depth| format!("{}if a.b() then\n", "   ".repeat(depth)));
    let page = format!("script x\n{}", steps.collect::<String>());
    assert!(first_mistake(&page).contains("is still open"));
}

#[test]
fn a_script_does_not_go_deep() {
    let nest = |count: usize| {
        let line = |depth, text| format!("{}{text}\n", "   ".repeat(depth));
        let open: String = (2..count + 2).map(|depth| line(depth, "if a.b() then")).collect();
        let close: String = (2..count + 2).rev().map(|depth| line(depth, "end if")).collect();
        let inside = line(count + 2, "a.c()");
        format!("script X\n   work\n{open}{inside}{close}   end work\nend script")
    };
    assert_eq!(first_mistake(&nest(18)), "");
    assert!(first_mistake(&nest(19)).starts_with("Here are more than 20 blocks"));
    assert!(first_mistake(&nest(1000)).starts_with("Here are more than 20 blocks"));
}

#[test]
fn an_else_if_can_go_on() {
    let more = "      else if a.b() then\n         a.c()\n".repeat(50_000);
    let page = format!(
        "script X\n   work\n      if a.b() then\n         a.c()\n{more}      end if\n   end \
         work\nend script"
    );
    assert_eq!(first_mistake(&page), "");
}
