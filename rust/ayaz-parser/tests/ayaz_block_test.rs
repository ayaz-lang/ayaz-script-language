//! What the teacher cannot tell: what is left of a page that is only half written.

use ayaz_lexer::{AyazLexer, AyazVocabulary};
use ayaz_parser::AyazBlock;

/// The tree as one text, `script(work(door if(bell)))`, and the line of the mistake.
fn read(source: &str) -> (String, Option<usize>) {
    let vocabulary = AyazVocabulary::standard();
    let (lines, _) = AyazLexer::new("a.ayaz", source, &vocabulary).read();
    let (blocks, mistake) = AyazBlock::read(lines, &vocabulary);
    (show(&blocks), mistake.map(|mistake| mistake.place.line))
}

fn show(blocks: &[AyazBlock]) -> String {
    let show_one = |block: &AyazBlock| match show(&block.inside).as_str() {
        "" => block.line.first().text.clone(),
        inside => format!("{}({inside})", block.line.first().text),
    };
    blocks.iter().map(show_one).collect::<Vec<_>>().join(" ")
}

#[test]
fn a_forgotten_end_loses_nothing() {
    let source = "script A\n   work\n      door.open()\n      if door.is_open() then\n         \
                  bell.ring()\n   end work\nend script\ntype Lamp";
    let (tree, line) = read(source);
    assert_eq!(tree, "script(work(door if(bell))) type");
    assert_eq!(line, Some(6));
}

/// Whoever is still writing has no ends at all yet.
#[test]
fn a_page_without_any_end_is_still_a_tree() {
    let (tree, line) = read("script A\n   work\n      door.open()\nscript B\n   work");
    assert_eq!(tree, "script(work(door)) script(work)");
    assert_eq!(line, Some(4));
}

#[test]
fn an_end_too_many_closes_nothing() {
    let (tree, line) =
        read("script A\n   work\n      door.open()\n   end if\n   end work\nend script");
    assert_eq!(tree, "script(work(door))");
    assert_eq!(line, Some(4));
}

#[test]
fn an_else_stays_in_its_if() {
    let source = "script A\n   work\n      if a.b() then\n         c.d()\n      else\n         \
                  e.f()\n      end if\n      g.h()\n   end work\nend script";
    assert_eq!(read(source), ("script(work(if(c else e) g))".to_string(), None));
}
