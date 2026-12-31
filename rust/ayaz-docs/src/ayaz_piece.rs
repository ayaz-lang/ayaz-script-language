/// A piece of a page: a headline, or something between two lines with three strokes. The rest is
/// for people alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AyazPiece {
    /// A headline, and how many `#` stand in front of it.
    Head(usize, String),
    /// Something that is shown as it is.
    Block {
        /// What it is: `ayaz`, or nothing.
        kind: String,
        /// What stands in it.
        text: String,
        /// Whether it stands right below another one, and nothing is said between them.
        follows: bool,
    },
}

impl AyazPiece {
    /// How such a block begins, and how it ends.
    const FENCE: &str = "```";

    /// Cuts a page into its pieces.
    pub fn cut(page: &str) -> Vec<Self> {
        let mut pieces = Vec::new();
        let mut lines = page.lines();
        // How many empty lines there were since the last block, and nothing else.
        let mut empty = None;
        while let Some(line) = lines.next() {
            if let Some(kind) = line.strip_prefix(Self::FENCE) {
                let inside: Vec<_> = lines.by_ref().take_while(|own| *own != Self::FENCE).collect();
                let (kind, text) = (kind.to_string(), inside.join("\n").trim_end().to_string());
                pieces.push(Self::Block { kind, text, follows: empty == Some(1) });
                empty = Some(0);
                continue;
            }
            empty = empty.filter(|_| line.is_empty()).map(|many| many + 1);
            let text = line.trim_start_matches('#');
            if let (many @ 1.., Some(text)) = (line.len() - text.len(), text.strip_prefix(' ')) {
                pieces.push(Self::Head(many, text.to_string()));
            }
        }
        pieces
    }
}
