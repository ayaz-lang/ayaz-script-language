/// The declarations at the top of a page are for all its examples. What is declared and never used
/// is a mistake, so an example gets only what it needs.
pub(crate) struct AyazNeeded;

impl AyazNeeded {
    /// Leaves out every line that declares something of which nobody speaks, again and again until
    /// there is none any more: a measure may have been the only one who spoke of a `const`.
    pub fn of(shared: &str, example: &str) -> String {
        let mut lines: Vec<_> = shared.lines().collect();
        while let Some(at) = lines.iter().position(|own| Self::is_unused(own, &lines, example)) {
            // A query goes with all its lines.
            let is_query = lines
                .get(at)
                .is_some_and(|own| own.starts_with("measure ") && !own.contains(" from "));
            let rest = lines.iter().skip(at);
            let many = match is_query {
                true => rest.take_while(|own| **own != "end measure").count() + 1,
                false => 1,
            };
            lines.drain(at..(at + many).min(lines.len()));
        }
        lines.join("\n")
    }

    /// Whether this line declares something, and nobody speaks of it.
    fn is_unused(line: &str, lines: &[&str], example: &str) -> bool {
        let mut words = line.split(' ');
        if !matches!(words.next(), Some("def" | "const" | "measure")) {
            return false;
        }
        let name = words.nth(1).unwrap_or_default();
        let others = lines.iter().filter(|own| **own != line);
        !others.chain(&[example]).any(|own| Self::speaks_of(own, name))
    }

    /// Whether this name stands there alone. Behind a dot it is the name of something else.
    pub fn speaks_of(text: &str, name: &str) -> bool {
        let is_letter = |own: char| own.is_alphanumeric() || own == '_';
        text.match_indices(name).any(|(at, _)| {
            let (front, rest) = text.split_at_checked(at).unwrap_or_default();
            let behind = rest.strip_prefix(name).unwrap_or_default();
            !front.ends_with(|own| is_letter(own) || own == '.') && !behind.starts_with(is_letter)
        })
    }
}
