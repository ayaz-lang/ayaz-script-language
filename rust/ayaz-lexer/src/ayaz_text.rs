use crate::ayaz_cursor::AyazCursor;

/// A text between two quotes. It may go over many lines, as the story in this one:
///
/// ```
/// # use ayaz_lexer::{AyazLexer, AyazVocabulary};
/// let page = r#"
/// script Hunt
///    intent
///       "
///       The wolf is hungry.
///       It looks for the sheep.
///       "
/// "#;
/// let (lines, _) = AyazLexer::new("ev.ayaz", page, &AyazVocabulary::standard()).read();
/// assert_eq!(lines[2].tokens[0].text, "The wolf is hungry.\nIt looks for the sheep.");
/// ```
///
/// The quotes and the space in front are only the frame, and do not belong to the text.
pub struct AyazText {
    /// What stands between the quotes, without its frame.
    pub content: String,
    /// The line where it ends.
    pub index: usize,
    /// The place behind its last quote. There the line goes on.
    pub at: usize,
}

impl AyazText {
    /// Reads from the quote at this place to the next one. Nothing comes back if there is none.
    /// `indent` says how many spaces stand in front of the line where it begins.
    pub fn read(texts: &[Vec<char>], index: usize, at: usize, indent: usize) -> Option<Self> {
        let mut lines = Vec::new();
        for (line, signs) in texts.iter().enumerate().skip(index) {
            let mut cursor = AyazCursor::new(signs, if line == index { at + 1 } else { 0 });
            let (part, is_over) = Self::read_part(&mut cursor);
            lines.push(part);
            if is_over {
                return Some(Self {
                    content: Self::frame(lines, indent),
                    index: line,
                    at: cursor.at(),
                });
            }
        }
        None
    }

    /// What stands on this line, and whether the text ends here.
    /// Two quotes in a row are one quote of the text.
    fn read_part(cursor: &mut AyazCursor) -> (String, bool) {
        let mut part = String::new();
        while let Some(sign) = cursor.peek() {
            cursor.step();
            if sign == '"' {
                if cursor.peek() != Some('"') {
                    return (part, true);
                }
                cursor.step();
            }
            part.push(sign);
        }
        (part, false)
    }

    /// Takes the frame away. Quotes that stand alone on their lines belong to it, and so does the
    /// space in front: as much as stands before the last quote, or before the line itself.
    fn frame(mut lines: Vec<String>, mut indent: usize) -> String {
        if let [only] = lines.as_mut_slice() {
            return std::mem::take(only);
        }
        if let Some(last) = lines.pop_if(|last| last.trim().is_empty()) {
            indent = last.chars().count();
        }
        for line in lines.iter_mut().skip(1) {
            let space = line.chars().take(indent).take_while(|&sign| sign == ' ').count();
            *line = line.chars().skip(space).collect::<String>().trim_end().to_string();
        }
        let is_framed = lines.first().is_some_and(|first| first.trim().is_empty());
        lines.split_off(usize::from(is_framed)).join("\n")
    }
}
