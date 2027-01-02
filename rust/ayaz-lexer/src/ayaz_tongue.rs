use crate::{AyazMessage, AyazVocabulary};
use std::collections::HashMap;

/// A language in which the engine can say what is wrong.
///
/// The sentences stand in a list, `errors/tr.txt`, each with its number, and below them the pieces
/// that come into a sentence. What is missing there is said in English, so nobody is left alone.
///
/// Where a word of the language is meant, the list says `[const:sabit]`, and one reads
/// `sabit (const)`. How the word is written says the vocabulary, as everywhere.
///
/// ```
/// use ayaz_lexer::{AyazTongue, AyazVocabulary, ayaz_message, ayaz_phrase};
///
/// let turkish = AyazTongue::turkish(&AyazVocabulary::standard());
/// let end = ayaz_phrase!("the end of the line");
/// let own =
///     ayaz_message!(1031; "Here stands {what}, not {found}."; what => "a type", found => end);
/// assert_eq!(turkish.say(&own), "Burada bir tip (type) durmalı, satırın sonu değil.");
/// let new = ayaz_message!(1999; "Nobody has said '{word}' in Turkish yet."; word = "this");
/// assert_eq!(turkish.say(&new), new.to_string());
/// ```
#[derive(Debug, Clone, Default)]
pub struct AyazTongue {
    /// The sentence behind each number.
    sentences: HashMap<u16, String>,
    /// The pieces, by how they read in English.
    pieces: HashMap<&'static str, String>,
}

impl AyazTongue {
    /// Turkish.
    pub fn turkish(words: &AyazVocabulary) -> Self {
        Self::read(include_str!("../../../errors/tr.txt"), words)
    }

    /// Reads a list, for somebody who writes the words of the language like this. A line that is
    /// neither a sentence nor a piece is for people.
    pub fn read(list: &'static str, words: &AyazVocabulary) -> Self {
        let mut own = Self::default();
        for line in list.lines() {
            let piece = line.strip_prefix('"').and_then(|own| own.strip_suffix('"'));
            if let Some((english, other)) = piece.and_then(|own| own.split_once("\" = \"")) {
                own.pieces.insert(english, AyazMessage::with_words(other, Some(words)));
            } else if let Some((code, text)) =
                line.strip_prefix("AYAZ").and_then(|own| own.split_once(' '))
            {
                let text = AyazMessage::with_words(text, Some(words));
                own.sentences.extend(code.parse().ok().map(|code: u16| (code, text)));
            }
        }
        own
    }

    /// The sentence in this language, with all that stands in it.
    pub fn say(&self, message: &AyazMessage) -> String {
        let own = match message.code {
            0 => self.pieces.get(message.english.as_str()),
            code => self.sentences.get(&code),
        };
        let sentence = own.cloned().unwrap_or_else(|| message.in_english(None));
        let mut all = String::new();
        // Writing into a text never fails.
        let _ = message.fill(&sentence, &mut all, &|part| self.say(part));
        all
    }
}
