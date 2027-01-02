use crate::AyazBoundCondition;
use ayaz_lexer::{AyazError, AyazKeyword, AyazMessage, AyazPlace, AyazVocabulary, ayaz_message};

/// Whether a condition is about something that happens. An event is over in the moment in which it
/// comes, so not everybody can wait for it.
pub struct AyazMomentCheck<'a> {
    /// How the words of the language are written here.
    pub vocabulary: &'a AyazVocabulary,
    /// Where the condition stands, for the mistakes.
    pub place: &'a AyazPlace,
}

impl AyazBoundCondition {
    /// Whether it waits for the end of a script.
    pub fn has_end(&self) -> bool {
        match self {
            Self::Ends(..) => true,
            Self::Not(inside) => inside.has_end(),
            Self::All(all) | Self::Any(all) => all.iter().any(Self::has_end),
            Self::One(both) => both.iter().any(Self::has_end),
            Self::Happens(_) | Self::Compare(..) | Self::Asks(_) | Self::Value(_) => false,
        }
    }

    /// Whether an event stands anywhere in it.
    pub fn has_moment(&self) -> bool {
        match self {
            Self::Happens(_) | Self::Ends(..) => true,
            Self::Not(inside) => inside.has_moment(),
            Self::All(all) | Self::Any(all) => all.iter().any(Self::has_moment),
            Self::One(both) => both.iter().any(Self::has_moment),
            Self::Compare(..) | Self::Asks(_) | Self::Value(_) => false,
        }
    }
}

impl AyazMomentCheck<'_> {
    /// Whether all of it happens in one moment. With an event in it, it has to need one, or nobody
    /// knew when to look.
    pub fn happens(&self, condition: &AyazBoundCondition) -> Result<bool, AyazError> {
        use AyazBoundCondition::*;
        let word = |keyword| self.vocabulary.spelling_of(keyword);
        let message = match condition {
            Happens(_) | Ends(..) => return Ok(true),
            Compare(..) | Asks(_) | Value(_) => return Ok(false),
            Not(inside) => {
                if !self.happens(inside)? {
                    return Ok(false);
                }
                let not = word(AyazKeyword::Not);
                ayaz_message!(3063; "'{not}' does not go with an event; an event only happens.";
                    not)
            }
            One(_) => {
                if !condition.has_moment() {
                    return Ok(false);
                }
                let [xor, or] = [AyazKeyword::Xor, AyazKeyword::Or].map(word);
                ayaz_message!(3064; "'{xor}' joins questions. Events come in one by one, so \
                    '{or}' is enough for them."; xor, or)
            }
            All(all) => match self.count(all)? {
                0 => return Ok(false),
                1 => return Ok(true),
                _ => self.two_events(),
            },
            Any(all) => match self.count(all)? {
                0 => return Ok(false),
                count if count == all.len() => return Ok(true),
                _ => {
                    ayaz_message!(3065; "'{or}' joins events with events and questions with \
                        questions, not one with the other."; or = word(AyazKeyword::Or))
                }
            },
        };
        Err(self.place.error(message))
    }

    /// How many of them happen.
    fn count(&self, all: &[AyazBoundCondition]) -> Result<usize, AyazError> {
        all.iter().try_fold(0, |count, one| Ok(count + usize::from(self.happens(one)?)))
    }

    /// Whoever writes `a and b` wants both. They come one after the other, and that can be said.
    fn two_events(&self) -> AyazMessage {
        use AyazKeyword::*;
        let [wait, until, and, or, work] =
            [Wait, Until, And, Or, Work].map(|keyword| self.vocabulary.spelling_of(keyword));
        let front = format!("{wait} {until} ");
        let line = self.place.text.split('#').next().unwrap_or_default().trim();
        let line = line.strip_prefix(&front).unwrap_or(line);
        let both: Vec<_> = line.split(&format!(" {and} ")).collect();
        let second = match both.as_slice() {
            [_, second] if !line.contains(&format!(" {or} ")) && !second.contains(' ') => second,
            _ => "...",
        };
        ayaz_message!(3066; "Events come in one by one, so two of them are never there together. \
            If both have to happen, wait for the second one in a line of its own in '{work}': \
            {front}{second}. If one of them is enough, write '{or}'."; work, front, second, or)
    }
}
