use crate::{AyazMessage, ayaz_message};
use std::cmp::Ordering;
use std::fmt::{Display, Formatter, Result};

/// A number as people write it, with nothing lost: `0.1` is a tenth, and not nearly a tenth.
///
/// The numbers of the computer cannot do that: there, a tenth and two tenths are not quite three.
/// So it is kept as a whole number, and how many of its digits stand behind the dot: `2.50` is 250
/// and 2.
///
/// ```
/// # use ayaz_lexer::AyazNumber;
/// assert_eq!(AyazNumber::parse("2.50").unwrap().to_string(), "2.50");
/// ```
#[derive(Default, Debug, Clone, Copy)]
pub struct AyazNumber {
    /// All its digits as one whole number, as if there were no dot.
    pub(crate) whole: u128,
    /// How many of these digits stand behind the dot.
    pub(crate) places: usize,
    /// Whether a minus stands in front.
    pub(crate) is_negative: bool,
}

impl AyazNumber {
    /// The biggest `whole`. It has 96 bits, as in the `decimal` of C#.
    pub(crate) const MOST: u128 = (1 << 96) - 1;
    /// More digits than these behind the dot are rounded away.
    pub(crate) const MOST_PLACES: usize = 28;

    /// Reads digits, with a minus in front and a dot between them if need be.
    /// Nothing comes back when it is too big, or no number at all.
    pub fn parse(text: &str) -> Option<Self> {
        let (is_negative, text) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        let (front, behind) = text.split_once('.').unwrap_or((text, ""));
        let mut whole = 0;
        for digit in front.chars() {
            whole = Self::append(whole, digit)?;
        }
        let mut places = 0;
        for (at, digit) in behind.char_indices() {
            match Self::append(whole, digit).filter(|_| places < Self::MOST_PLACES) {
                Some(more) => (whole, places) = (more, places + 1),
                // There is no room for the rest, so the last digit is rounded.
                None => return Self::round(whole, places, behind.split_at(at).1, is_negative),
            }
        }
        Some(Self { whole, places, is_negative })
    }

    /// So many times as much, and then the dot goes so many places to the left: a millisecond is
    /// `times(1, 3)`. Nothing comes back when it is too much.
    pub fn times(self, count: u32, places: usize) -> Option<Self> {
        let whole = self.whole * u128::from(count);
        let mut own = Self { whole, places: self.places + places, ..self };
        // What has to go so that there is room, first for the digits and then for the places.
        let mut away = own.places.saturating_sub(Self::MOST_PLACES);
        while whole / Self::power(away) > Self::MOST {
            away += 1;
        }
        own.shorten(away)?;
        if own.whole > Self::MOST {
            own.shorten(1)?;
        }
        Some(own)
    }

    /// Takes so many digits away at the end, and rounds the last one that is left. Exactly in the
    /// middle it goes to the even one. Digits in front of the dot cannot go.
    fn shorten(&mut self, count: usize) -> Option<()> {
        self.places = self.places.checked_sub(count)?;
        let power = Self::power(count);
        let (kept, rest) = (self.whole / power, self.whole % power);
        let is_up = rest * 2 > power || rest * 2 == power && !kept.is_multiple_of(2);
        self.whole = kept + u128::from(is_up);
        Some(())
    }

    /// Ten times ten, so often.
    pub(crate) fn power(count: usize) -> u128 {
        (0..count).fold(1, |power, _| power * 10)
    }

    /// The same as a whole number, `2` for `2.00`. Nothing comes back for `2.5`, below zero, and
    /// when it is too big.
    pub fn to_whole(self) -> Option<u32> {
        let power = Self::power(self.places);
        let is_whole = self.whole.is_multiple_of(power) && !self.is_below_zero();
        u32::try_from(self.whole / power).ok().filter(|_| is_whole)
    }

    /// Whether it takes so many steps or more to get from `start` up to this number.
    pub fn is_as_far_as(self, start: Self, step: Self, count: u32) -> bool {
        let places = self.places.max(start.places).max(step.places);
        let all = [self, start, step].map(|own| own.in_places(places));
        let [Some(own), Some(start), Some(step)] = all else {
            // So many digits: then it is very far, or the steps are very small.
            return self > start;
        };
        let way = step.checked_mul(i128::from(count)).and_then(|way| way.checked_add(start));
        way.is_some_and(|end| own >= end)
    }

    /// All digits as one whole number, when so many of them stand behind the dot. Nothing comes
    /// back when there is no room.
    fn in_places(self, places: usize) -> Option<i128> {
        let more = i128::try_from(Self::power(places - self.places)).ok()?;
        let whole = i128::try_from(self.whole).ok()?.checked_mul(more)?;
        Some(if self.is_negative { -whole } else { whole })
    }

    /// With so many places behind the dot at most, and without zeros at the end: `2.5` for `2.499`
    /// and one place. It is for people; exactly in the middle it goes away from zero, as people do.
    pub fn rounded(self, places: usize) -> String {
        let away = self.places.saturating_sub(places);
        let power = Self::power(away);
        let whole = self.whole / power + u128::from(self.whole % power * 2 >= power && away > 0);
        let text = Self { whole, places: self.places - away, ..self }.to_string();
        match text.contains('.') {
            true => text.trim_end_matches('0').trim_end_matches('.').to_string(),
            false => text,
        }
    }

    /// The same for a program that counts in floating point, as games do. The last digits may be
    /// others then; whoever needs them all keeps this one.
    pub fn to_float(self) -> f64 {
        self.to_string().parse().unwrap_or_default()
    }

    /// The other way round. Nothing comes back when it is too big, or no number at all.
    pub fn from_float(number: f64) -> Option<Self> {
        Self::parse(&number.to_string())
    }

    /// Why this cannot say how often something is done. It is never rounded: nobody would know in
    /// which direction.
    pub fn is_no_count(self, name: &str) -> Option<AyazMessage> {
        let number = self.rounded(4);
        if !self.is_whole() {
            return Some(
                ayaz_message!(4001; "'{name}' is {number}, and there is no part of a turn. It has \
                    to be a whole number."; name, number),
            );
        }
        self.is_below_zero().then(|| {
            ayaz_message!(4002; "'{name}' is {number}, and nobody can do something less often \
                than never."; name, number)
        })
    }

    /// Whether nothing stands behind the dot, or only zeros.
    pub fn is_whole(self) -> bool {
        self.whole.is_multiple_of(Self::power(self.places))
    }

    /// Whether it is nothing.
    pub fn is_zero(self) -> bool {
        self.whole == 0
    }

    /// Whether it is less than nothing.
    pub fn is_below_zero(self) -> bool {
        self.is_negative && self.whole > 0
    }

    /// Puts one digit behind the others. Nothing comes back when there is no room for it.
    fn append(whole: u128, digit: char) -> Option<u128> {
        let more = whole * 10 + u128::from(digit.to_digit(10)?);
        (more <= Self::MOST).then_some(more)
    }

    /// Ends a number that has no room for the `rest` of its digits, and rounds the last one.
    /// Exactly in the middle it goes to the even one, as banks do it.
    fn round(whole: u128, places: usize, rest: &str, is_negative: bool) -> Option<Self> {
        let is_middle = rest.trim_end_matches('0') == "5";
        let is_up = if is_middle { !whole.is_multiple_of(2) } else { rest >= "5" };
        let whole = whole + u128::from(is_up);
        if whole <= Self::MOST {
            return Some(Self { whole, places, is_negative });
        }
        // One digit too many now, and the last one of it is a 6.
        let places = places.checked_sub(1)?;
        Some(Self { whole: whole / 10 + 1, places, is_negative })
    }
}

impl PartialEq for AyazNumber {
    /// Whether it is as much, however it is written.
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for AyazNumber {}

impl PartialOrd for AyazNumber {
    /// There is an order between any two numbers.
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for AyazNumber {
    /// Which one is bigger. `2.5` and `2.50` are the same.
    fn cmp(&self, other: &Self) -> Ordering {
        let places = self.places.max(other.places);
        let is_below = (self.is_below_zero(), other.is_below_zero());
        let size = match (self.in_places(places), other.in_places(places)) {
            (Some(own), Some(other)) => return own.cmp(&other),
            // Whoever has no room for more digits is the bigger one, on its side of zero.
            (None, _) => Ordering::Greater,
            (_, None) => Ordering::Less,
        };
        match is_below {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (true, true) => size.reverse(),
            (false, false) => size,
        }
    }
}

/// How a number is shown to people.
impl Display for AyazNumber {
    /// Writes it as it was written: `1.50` stays `1.50`. Only a zero loses its minus.
    fn fmt(&self, out: &mut Formatter) -> Result {
        let sign = if self.is_negative && self.whole > 0 { "-" } else { "" };
        let digits = format!("{:0>1$}", self.whole, self.places + 1);
        match digits.split_at_checked(digits.len() - self.places) {
            Some((front, behind)) if !behind.is_empty() => write!(out, "{sign}{front}.{behind}"),
            _ => write!(out, "{sign}{digits}"),
        }
    }
}

impl From<u32> for AyazNumber {
    /// A whole number, that is not below zero.
    fn from(whole: u32) -> Self {
        Self { whole: whole.into(), places: 0, is_negative: false }
    }
}
