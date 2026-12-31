use crate::{AyazCall, AyazComparison, AyazCondition, AyazOperand, AyazResult, AyazWhen};
use ayaz_lexer::{AyazKeyword, AyazVocabulary};

/// Writes a condition as it stands on a page, in the words of whoever writes there.
struct AyazConditionWriter<'a> {
    /// How the words of the language are written here.
    vocabulary: &'a AyazVocabulary,
}

impl AyazConditionWriter<'_> {
    /// The whole condition.
    fn write(&self, condition: &AyazCondition) -> String {
        use AyazCondition::*;
        match condition {
            Not(inside) => format!("{} {}", self.word(AyazKeyword::Not), self.write_part(inside)),
            All(all) => self.join(AyazKeyword::And, all),
            Any(all) => self.join(AyazKeyword::Or, all),
            One(both) => self.join(AyazKeyword::Xor, both.as_slice()),
            Compare(left, sign, right) => {
                format!("{} {} {}", Self::operand(left), sign.sign(), Self::operand(right))
            }
            Ends(name, results) => format!("{name} {}", self.results(results)),
            Call(call) => call.to_string(),
            Name(name) => name.to_string(),
        }
    }

    /// A word of the language.
    fn word(&self, keyword: AyazKeyword) -> &str {
        self.vocabulary.spelling_of(keyword)
    }

    /// Several, with the same word between them.
    fn join(&self, keyword: AyazKeyword, all: &[AyazCondition]) -> String {
        let parts: Vec<_> = all.iter().map(|one| self.write_part(one)).collect();
        parts.join(&format!(" {} ", self.word(keyword)))
    }

    /// One that stands inside of another. If it joins something itself, it needs parentheses.
    fn write_part(&self, one: &AyazCondition) -> String {
        use AyazCondition::{All, Any, One};
        match one {
            All(_) | Any(_) | One(_) => format!("({})", self.write(one)),
            _ => self.write(one),
        }
    }

    /// `flawless or flawed`
    fn results(&self, results: &[AyazResult]) -> String {
        let words = results.iter().map(|result| self.word(result.keyword()));
        words.collect::<Vec<_>>().join(&format!(" {} ", self.word(AyazKeyword::Or)))
    }

    /// One side of a comparison.
    fn operand(operand: &AyazOperand) -> String {
        match operand {
            AyazOperand::Number(number, _) => number.to_string(),
            AyazOperand::Name(name) => name.to_string(),
            AyazOperand::Call(call) => AyazCall::to_string(call),
        }
    }
}

impl AyazCondition {
    /// The condition as people write it: `gate.is_dark() and (horse.sleeps() or guards > most)`.
    pub fn to_text(&self, vocabulary: &AyazVocabulary) -> String {
        AyazConditionWriter { vocabulary }.write(self)
    }
}

impl AyazWhen {
    /// What stands behind `when`, as people write it.
    ///
    /// ```
    /// use ayaz_lexer::{AyazLexer, AyazVocabulary};
    /// use ayaz_parser::AyazParser;
    ///
    /// let words = AyazVocabulary::standard();
    /// let line = "event opened when open() flawless and not (is_big() or is_old())";
    /// let text = format!("package @a.@b\ntype Door\n   {line}\nend type");
    /// let (lines, _) = AyazLexer::new("a/b/Door.ayaz", &text, &words).read();
    /// let (page, _) = AyazParser::new("a/b/Door.ayaz", &words).read(lines);
    ///
    /// let when = page.unwrap().types[0].events[0].when.clone().unwrap();
    /// assert_eq!(format!("event opened when {}", when.to_text(&words)), line);
    /// ```
    pub fn to_text(&self, vocabulary: &AyazVocabulary) -> String {
        let writer = AyazConditionWriter { vocabulary };
        let after = self.after.as_ref();
        let after = after.map(|(name, results)| format!("{name}() {}", writer.results(results)));
        let condition = self.condition.as_ref().map(|condition| writer.write(condition));
        let parts: Vec<_> = after.into_iter().chain(condition).collect();
        parts.join(&format!(" {} ", writer.word(AyazKeyword::And)))
    }
}

impl AyazComparison {
    /// The sign as it is written.
    pub fn sign(self) -> &'static str {
        match self {
            Self::Same => "=",
            Self::Other => "<>",
            Self::More => ">",
            Self::Less => "<",
            Self::AtLeast => ">=",
            Self::AtMost => "<=",
        }
    }
}
