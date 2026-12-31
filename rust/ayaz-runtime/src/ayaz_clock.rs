use ayaz_lexer::AyazNumber;
use std::collections::BTreeSet;

/// The time, and what is due when. It stands still until the host moves it, and so a story of a
/// whole night can be told in a moment.
///
/// Each list begins with what is due first. Of two that are due in the same moment, the one that
/// began first comes first.
#[derive(Debug, Clone)]
pub(crate) struct AyazClock {
    /// The seconds since the beginning.
    pub now: AyazNumber,
    /// The runs that wait for a time.
    pub timed: BTreeSet<(AyazNumber, u64)>,
    /// The runs whose whole time is over then.
    pub ends: BTreeSet<(AyazNumber, u64)>,
    /// Every `repeat` that has a time: its run, and its line.
    pub rounds: BTreeSet<(AyazNumber, u64, usize)>,
}

impl Default for AyazClock {
    /// Begins at zero.
    fn default() -> Self {
        let (timed, ends, rounds) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
        Self { now: 0.into(), timed, ends, rounds }
    }
}

impl AyazClock {
    /// The moment that is so many seconds away. Past the end of all numbers it is the end.
    pub fn after(&self, seconds: AyazNumber) -> AyazNumber {
        self.now.plus(seconds).unwrap_or(AyazNumber::BIGGEST)
    }

    /// When something is due next.
    pub fn soonest(&self) -> Option<AyazNumber> {
        let timed = self.timed.first().map(|(due, _)| *due);
        let ends = self.ends.first().map(|(due, _)| *due);
        let rounds = self.rounds.first().map(|(due, _, _)| *due);
        [timed, ends, rounds].into_iter().flatten().min()
    }
}
