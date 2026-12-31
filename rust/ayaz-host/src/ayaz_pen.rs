use ayaz_lexer::{AyazNumber, AyazVocabulary};
use ayaz_runtime::{AyazNews, AyazResult};

/// With what something is written on the screen. The numbers are the ones that every terminal knows
/// since the seventies: they stand before the text, and a zero behind it takes them back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AyazInk {
    /// The time in front. It is always there, so it stays in the background.
    Time,
    /// What somebody has said to the scripts.
    Heard,
    /// Who speaks, or who does something.
    Who,
    /// It went well. That is so most of the time, so it is a quiet green.
    Flawless,
    /// It went on, and something was not as it was promised. A time that was over is no better.
    Flawed,
    /// It went wrong. Nothing else is red, so the eye finds it at once.
    Failed,
    /// An answer is missing.
    Missing,
}

impl AyazInk {
    /// The number for the terminal.
    fn code(self) -> &'static str {
        match self {
            Self::Time => "90",
            Self::Heard => "33",
            Self::Who => "94",
            Self::Flawless => "2;32",
            Self::Flawed => "38;5;208",
            Self::Failed => "91",
            Self::Missing => "95",
        }
    }

    /// The one for a script that ended so.
    fn of(result: AyazResult) -> Self {
        match result {
            AyazResult::Flawless => Self::Flawless,
            AyazResult::Flawed => Self::Flawed,
            AyazResult::Failed => Self::Failed,
        }
    }
}

/// Makes the lines for the screen, and never writes one itself. So a test can look at them.
#[derive(Debug, Clone, Copy)]
pub struct AyazPen {
    /// Whether it has colours. Without them exactly the same letters stand there.
    pub is_coloured: bool,
}

impl AyazPen {
    /// So wide is the time, with the gap behind it.
    const TIME: usize = 8;

    /// A line with the time in front. One digit behind the dot is enough for people.
    pub fn line(self, now: AyazNumber, text: &str) -> String {
        self.behind_time(now, &Self::under(text, Self::TIME))
    }

    /// Somebody, and what he says or does. `between` stands between the two: `: ` or `.`.
    pub fn who(self, now: AyazNumber, who: &str, between: &str, text: &str) -> String {
        let width = Self::TIME + who.chars().count() + between.chars().count();
        let who = self.ink(AyazInk::Who, who);
        self.behind_time(now, &format!("{who}{between}{}", Self::under(text, width)))
    }

    /// What somebody has said to the scripts.
    pub fn heard(self, now: AyazNumber, line: &str) -> String {
        self.behind_time(now, &self.ink(AyazInk::Heard, &format!("> {line}")))
    }

    /// Some news. Why a script did not go well stands below it, a reason on each line.
    pub fn news(self, now: AyazNumber, news: &AyazNews, words: &AyazVocabulary) -> String {
        match news {
            AyazNews::Ended { script, about, result, why } => {
                let about = about.as_ref().map(|who| format!(" ({who})")).unwrap_or_default();
                let result_word = words.spelling_of(result.keyword());
                let head = format!("[{script}{about} {result_word}]");
                let why: String = why.iter().map(|why| format!("\n  {why}")).collect();
                let head = self.ink(AyazInk::of(*result), &head);
                self.line(now, &format!("{head}{why}"))
            }
            AyazNews::Missed(why) => {
                self.line(now, &self.ink(AyazInk::Missing, &format!("nobody knows: {why}")))
            }
            AyazNews::Late(why) => {
                self.line(now, &self.ink(AyazInk::Flawed, &format!("late: {why}")))
            }
        }
    }

    /// Puts the time in front.
    fn behind_time(self, now: AyazNumber, text: &str) -> String {
        let now = now.rounded(1);
        let zero = if now.contains('.') { "" } else { ".0" };
        let now = format!("{:>6}", now + zero);
        format!("{}  {text}", self.ink(AyazInk::Time, &now))
    }

    /// A text may have more than one line. The others begin below the first one, and not below the
    /// time, or nobody sees whose they are.
    fn under(text: &str, width: usize) -> String {
        text.replace('\n', &format!("\n{}", " ".repeat(width)))
    }

    /// Writes with an ink, if there are any.
    fn ink(self, ink: AyazInk, text: &str) -> String {
        if self.is_coloured {
            format!("\u{1b}[{}m{text}\u{1b}[0m", ink.code())
        } else {
            text.to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Without colours.
    const PLAIN: AyazPen = AyazPen { is_coloured: false };
    /// With them.
    const COLOURED: AyazPen = AyazPen { is_coloured: true };

    /// The news that a script has ended so, for the old guard.
    fn ended(result: AyazResult, why: &[&str]) -> AyazNews {
        AyazNews::Ended {
            script: "Watch".to_string(),
            about: Some("old_guard".to_string()),
            result,
            why: why.iter().map(ToString::to_string).collect(),
        }
    }

    #[test]
    fn the_second_line_of_a_text_begins_below_the_first() {
        let line = PLAIN.who(AyazNumber::from(4), "old_guard", ": ", "All is well.\nSleep.");
        assert_eq!(line, "   4.0  old_guard: All is well.\n                   Sleep.");
    }

    #[test]
    fn only_the_name_and_the_time_have_a_colour_when_somebody_speaks() {
        let line = COLOURED.who(AyazNumber::from(4), "guard", ": ", "Zzz");
        assert_eq!(line, "\u{1b}[90m   4.0\u{1b}[0m  \u{1b}[94mguard\u{1b}[0m: Zzz");
    }

    #[test]
    fn news_say_whom_they_are_about_and_why() {
        let words = AyazVocabulary::standard();
        let news = ended(AyazResult::Flawed, &["not kept", "too late"]);
        let line = PLAIN.news(AyazNumber::from(1), &news, &words);
        let expected = "   1.0  [Watch (old_guard) flawed]\n          not kept\n          too late";
        assert_eq!(line, expected);
    }

    #[test]
    fn every_result_has_an_ink_of_its_own() {
        let words = AyazVocabulary::standard();
        for (result, code) in [
            (AyazResult::Flawless, "\u{1b}[2;32m["),
            (AyazResult::Flawed, "\u{1b}[38;5;208m["),
            (AyazResult::Failed, "\u{1b}[91m["),
        ] {
            let line = COLOURED.news(AyazNumber::from(1), &ended(result, &[]), &words);
            assert!(line.contains(code), "{line:?}");
        }
    }
}
