use crate::ayaz_needed::AyazNeeded;
use crate::{AyazExample, AyazPiece};

/// A page about one keyword, such as `docs/rules/wait.md`. Its rules have numbers, and below each
/// stand examples, each with what happens.
pub struct AyazRulePage<'a> {
    /// The keyword.
    word: &'a str,
    /// What the page declares for all its examples.
    shared: String,
    /// The rule at which it is, and how many examples it has had.
    rule: Option<(String, usize)>,
    /// How many rules there were.
    count: usize,
    /// An example of which nobody has said yet what happens.
    example: Option<String>,
    /// How many examples were played.
    played: usize,
    /// What is wrong: where, and what.
    wrong: Vec<String>,
}

impl<'a> AyazRulePage<'a> {
    /// Plays all examples of a page. It comes back how many there were, and what is wrong.
    pub fn check(word: &'a str, page: &str) -> (usize, Vec<String>) {
        let (shared, rule, example) = (String::new(), None, None);
        let mut own = Self { word, shared, rule, count: 0, example, played: 0, wrong: Vec::new() };
        for piece in AyazPiece::cut(page) {
            match piece {
                AyazPiece::Head(3, rule) if !rule.contains(' ') => own.begin(rule),
                AyazPiece::Head(..) => {}
                AyazPiece::Block { kind, text, .. } => own.block(kind == "ayaz", text),
            }
        }
        own.end();
        if own.count == 0 {
            own.complain("has no rule");
        }
        (own.played, own.wrong)
    }

    /// Remembers that something is wrong here.
    fn complain(&mut self, what: &str) {
        let at = self.rule.as_ref().map_or(self.word, |(rule, _)| rule);
        self.wrong.push(format!("{at} {what}"));
    }

    /// The next rule.
    fn begin(&mut self, rule: String) {
        self.end();
        self.count += 1;
        let wanted = format!("{}.{}", self.word, self.count);
        let is_right = rule == wanted;
        self.rule = Some((rule, 0));
        if !is_right {
            self.complain(&format!("should be {wanted}"));
        }
    }

    /// The end of a rule.
    fn end(&mut self) {
        if self.example.take().is_some() {
            self.complain("says nothing about what happens in its last example");
        }
        if self.rule.as_ref().is_some_and(|(_, many)| *many == 0) {
            self.complain("has no example");
        }
    }

    /// An example, or what happens in it.
    fn block(&mut self, is_ayaz: bool, text: String) {
        let Some((_, many)) = &mut self.rule else {
            // Above the first rule stands what all the examples use.
            if is_ayaz {
                self.shared = text;
            }
            return;
        };
        if is_ayaz {
            if self.example.replace(text).is_some() {
                self.complain("says nothing about what happens in the example above");
            }
            return;
        }
        let Some(example) = self.example.take() else {
            return self.complain("says what happens, but not in which example");
        };
        *many += 1;
        let many = *many;
        self.played += 1;
        let seen = AyazExample::new(&self.shared, &example, "door.knocked").play(&text);
        // Then the page is about a slip of its own, and not about the language.
        let unused = seen.split_once(" is never used.").and_then(|(front, _)| {
            Some(front.trim_start_matches("error: ").trim_matches('\''))
                .filter(|own| !AyazNeeded::speaks_of(&example, own))
        });
        if let Some(name) = unused {
            self.complain(&format!("(example {many}) uses no '{name}'. It stands at the top"));
        } else if seen != text {
            self.complain(&format!("(example {many}) says\n{text}\nand it is\n{seen}"));
        }
    }
}
