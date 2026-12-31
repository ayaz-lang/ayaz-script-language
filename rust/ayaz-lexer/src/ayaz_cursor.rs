/// A finger on a line: it points at one sign and goes to the right.
///
/// Nobody else counts places by hand, so nobody can reach behind the end of the line: there the
/// finger points at nothing.
pub struct AyazCursor<'a> {
    /// The line, one sign after the other.
    signs: &'a [char],
    /// How many signs lie behind the finger already.
    at: usize,
    /// The column of every sign, and the one behind the last. Counted once, because a line can be
    /// long, and whoever counts from its beginning for each word never comes to its end.
    columns: Vec<usize>,
}

impl<'a> AyazCursor<'a> {
    /// Puts the finger on a place of the line. The first one is 0.
    pub fn new(signs: &'a [char], at: usize) -> Self {
        let mut column = 1;
        let mut columns = vec![column];
        for sign in signs {
            column += sign.len_utf16();
            columns.push(column);
        }
        Self { signs, at, columns }
    }

    /// Where the finger is, to come back to it with `since` or `column`.
    pub fn at(&self) -> usize {
        self.at
    }

    /// The sign under the finger; nothing at the end of the line.
    pub fn peek(&self) -> Option<char> {
        self.signs.get(self.at).copied()
    }

    /// The one behind it.
    pub fn peek_next(&self) -> Option<char> {
        self.signs.get(self.at + 1).copied()
    }

    /// Whether the finger is on such a sign. At the end of the line it never is.
    pub fn is_at(&self, wanted: impl Fn(char) -> bool) -> bool {
        self.peek().is_some_and(wanted)
    }

    /// One sign to the right.
    pub fn step(&mut self) {
        self.at += 1;
    }

    /// Goes on as long as the signs are such ones, and stops at the first that is not.
    pub fn skip_while(&mut self, wanted: impl Fn(char) -> bool) {
        while self.is_at(&wanted) {
            self.step();
        }
    }

    /// What was written from that place up to the finger: `wolf`, when it began at the `w`.
    pub fn since(&self, start: usize) -> String {
        self.signs.iter().take(self.at).skip(start).collect()
    }

    /// The column as an editor counts it; the first one is 1.
    pub fn column(&self, at: usize) -> usize {
        self.columns.get(at).or(self.columns.last()).copied().unwrap_or(1)
    }
}
