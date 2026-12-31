//! What the teacher cannot tell: what is ours alone.

use ayaz_lexer::{AyazKeyword, AyazLexer, AyazNumber, AyazTokenKind, AyazVocabulary};

/// Another community writes `fun` in another way, and the engine sees the same function.
#[test]
fn a_community_has_its_own_words() {
    let vocabulary = AyazVocabulary::standard().with(AyazKeyword::Function, "fonk");
    let (lines, mistakes) =
        AyazLexer::new("ev.ayaz", "type Kapı\n   fonk aç()\n   fun", &vocabulary).read();
    assert!(mistakes.is_empty());
    let first = |line: usize| lines.get(line).and_then(|l| l.tokens.first()).map(|t| t.kind);
    assert_eq!(first(1), Some(AyazTokenKind::Keyword(AyazKeyword::Function)));
    assert_eq!(first(2), Some(AyazTokenKind::Name));
}

/// C# sees an emoji as two halves and complains about half of one.
#[test]
fn an_emoji_is_one_sign() {
    let (_, mistakes) = AyazLexer::new("a.ayaz", "wolf 🐺", &AyazVocabulary::standard()).read();
    let messages: Vec<_> = mistakes.iter().map(|m| m.message.as_str()).collect();
    assert_eq!(messages, ["'🐺' does not belong to the language."]);
}

#[test]
fn a_number_loses_nothing() {
    let written = |text: &str| AyazNumber::parse(text).map(|number| number.to_string());
    assert_eq!(written("0.10"), Some("0.10".to_string()));
    assert_eq!(written("-3"), Some("-3".to_string()));
    assert_eq!(written("79228162514264337593543950336"), None);
    assert_eq!(written("wolf"), None);
}
