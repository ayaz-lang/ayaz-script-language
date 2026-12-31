use crate::{AyazExample, AyazPiece};

/// A page that tells something from its beginning to its end, with pieces of Ayaz in between. Each
/// of them is right, or right below it stands what happens or which error comes.
pub struct AyazToldPage {
    /// What all pieces use.
    shared: String,
    /// What wakes a piece up that is only the inside of a `work`.
    trigger: String,
    /// The pieces that are still to be read.
    pieces: Vec<AyazPiece>,
}

impl AyazToldPage {
    /// A page whose declarations stand somewhere else.
    pub fn new(page: &str, shared: &str, trigger: &str) -> Self {
        let pieces = AyazPiece::cut(page);
        Self { shared: shared.trim_end().to_string(), trigger: trigger.to_string(), pieces }
    }

    /// A page whose first piece of Ayaz declares what all the others use.
    pub fn with_house(page: &str, trigger: &str) -> Self {
        let mut own = Self::new(page, "", trigger);
        let is_house =
            |own: &AyazPiece| matches!(own, AyazPiece::Block { kind, .. } if kind == "ayaz");
        if let Some(at) = own.pieces.iter().position(is_house)
            && let AyazPiece::Block { text, .. } = own.pieces.remove(at)
        {
            own.shared = text;
        }
        own
    }

    /// Plays all pieces. It comes back how many there were, and what is wrong.
    pub fn check(&self) -> (usize, Vec<String>) {
        let (mut head, mut played, mut wrong) = ("", 0, Vec::new());
        for (at, piece) in self.pieces.iter().enumerate() {
            let code = match piece {
                AyazPiece::Head(_, text) => {
                    head = text;
                    continue;
                }
                AyazPiece::Block { kind, text, .. } if kind == "ayaz" => text,
                AyazPiece::Block { .. } => continue,
            };
            let below = match self.pieces.get(at + 1) {
                Some(AyazPiece::Block { kind, text, follows: true }) if kind.is_empty() => text,
                _ => "",
            };
            played += 1;
            let seen = AyazExample::new(&self.shared, code, &self.trigger).play(below);
            let is_right = match below {
                "" => !seen.starts_with("error: ") || seen.contains("is never used."),
                // The line is counted in a file that nobody sees there.
                _ => Self::without_line(&seen) == below,
            };
            if !is_right {
                wrong.push(format!("{head}: the page says\n{below}\nand it is\n{seen}"));
            }
        }
        (played, wrong)
    }

    /// Leaves out ` from line 12`.
    fn without_line(text: &str) -> String {
        let Some((front, rest)) = text.split_once(" from line ") else { return text.to_string() };
        let rest = rest.trim_start_matches(|own: char| own.is_ascii_digit());
        format!("{front}{}", Self::without_line(rest))
    }
}
