use crate::AyazNumber;

/// What stands behind a number and a dot: `3.second`, or `two.turn`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AyazUnit {
    /// A thousandth of a second.
    Millisecond,
    /// A second.
    Second,
    /// 60 seconds.
    Minute,
    /// 60 minutes.
    Hour,
    /// 24 hours.
    Day,
    /// One time round in a `repeat`. It is no time: it says how often, and not how long.
    Turn,
}

impl AyazUnit {
    /// Those that say how long something takes. A week is not among them, and neither is a month:
    /// nobody waits so long, and a month is not always the same.
    pub const TIMES: [Self; 5] =
        [Self::Millisecond, Self::Second, Self::Minute, Self::Hour, Self::Day];

    /// So many of this unit, in seconds. Nothing comes back for turns, and when it is too much.
    pub fn in_seconds(self, count: AyazNumber) -> Option<AyazNumber> {
        match self {
            Self::Millisecond => count.times(1, 3),
            Self::Second => Some(count),
            Self::Minute => count.times(60, 0),
            Self::Hour => count.times(3600, 0),
            Self::Day => count.times(86400, 0),
            Self::Turn => None,
        }
    }
}
