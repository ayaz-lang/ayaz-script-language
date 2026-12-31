use crate::AyazNumber;
use crate::ayaz_wide::AyazWide;

/// How numbers are added, multiplied and shared.
///
/// Every answer is as exact as there is room for: 28 places behind the dot, and 96 bits for all
/// digits together. What has no room is rounded once, and exactly in the middle it goes to the even
/// digit. That is what the `decimal` of C# does too.
///
/// Nothing comes back when a number is too big.
///
/// ```
/// # use ayaz_lexer::AyazNumber;
/// let number = |text| AyazNumber::parse(text).unwrap();
/// assert_eq!(number("0.1").plus(number("0.2")), Some(number("0.3")));
/// assert_eq!(number("10").divided_by(number("4")), Some(number("2.5")));
/// ```
impl AyazNumber {
    /// The biggest number that there is.
    pub const BIGGEST: Self = Self { whole: Self::MOST, places: 0, is_negative: false };

    /// `a + b`
    pub fn plus(self, other: Self) -> Option<Self> {
        let places = self.places.max(other.places);
        let own = AyazWide::product(self.whole, Self::power(places - self.places));
        let far = AyazWide::product(other.whole, Self::power(places - other.places));
        if self.is_negative == other.is_negative {
            return Self::fit(own.plus(far), places, self.is_negative);
        }
        // The bigger one says on which side of zero it ends.
        match own >= far {
            true => Self::fit(own.minus(far), places, self.is_negative),
            false => Self::fit(far.minus(own), places, other.is_negative),
        }
    }

    /// `a - b`
    pub fn minus(self, other: Self) -> Option<Self> {
        self.plus(other.turned())
    }

    /// `a * b`
    pub fn multiplied_by(self, other: Self) -> Option<Self> {
        let whole = AyazWide::product(self.whole, other.whole);
        Self::fit(whole, self.places + other.places, self.is_negative != other.is_negative)
    }

    /// `a / b`. Nothing comes back for zero: nobody can share with nobody.
    pub fn divided_by(self, other: Self) -> Option<Self> {
        if other.is_zero() {
            return None;
        }
        let (mut whole, mut rest) = (self.whole / other.whole, self.whole % other.whole);
        // As by hand: take one more digit down, as long as something is left and there is room.
        let (mut places, wanted) = (self.places, other.places);
        while places < wanted || rest != 0 && places - wanted < Self::MOST_PLACES {
            let more = whole * 10 + rest * 10 / other.whole;
            if more > Self::MOST {
                break;
            }
            (whole, rest, places) = (more, rest * 10 % other.whole, places + 1);
        }
        let places = places.checked_sub(wanted)?;
        let is_up = rest * 2 > other.whole || rest * 2 == other.whole && !whole.is_multiple_of(2);
        let whole = AyazWide::from(whole + u128::from(is_up));
        Self::fit(whole, places, self.is_negative != other.is_negative)
    }

    /// `mod(a, b)`: what is left over when `b` is taken out of `a` as often as it fits. It lies
    /// between zero and `b`, below zero too, as the hours of a clock do: an hour before 0 it is 23.
    pub fn rest_of(self, other: Self) -> Option<Self> {
        if other.is_zero() {
            return None;
        }
        let places = self.places.max(other.places);
        let by = other.whole.checked_mul(Self::power(places - other.places));
        // If there is no room for it, `b` is the bigger one, and all of `a` is left over.
        let whole = by.map_or(Some(self.whole), |by| {
            // Digit by digit, so that no number on the way gets too big.
            let mut digits = 0..places - self.places;
            digits.try_fold(self.whole % by, |rest, _| Some(rest.checked_mul(10)? % by))
        })?;
        let places = if by.is_some() { places } else { self.places };
        let rest = Self { whole, places, is_negative: self.is_negative };
        if !rest.is_zero() && self.is_negative != other.is_negative {
            return rest.plus(other);
        }
        Some(rest)
    }

    /// The same on the other side of zero.
    pub fn turned(self) -> Self {
        Self { is_negative: !self.is_negative, ..self }
    }

    /// Takes away as many digits as have no room, and rounds once.
    fn fit(whole: AyazWide, places: usize, is_negative: bool) -> Option<Self> {
        let mut away = places.saturating_sub(Self::MOST_PLACES);
        loop {
            let kept = whole.without_digits(away);
            if let Some(whole) = kept.to_narrow().filter(|whole| *whole <= Self::MOST) {
                return Some(Self { whole, places: places.checked_sub(away)?, is_negative });
            }
            away += 1;
            if away > places {
                return None;
            }
        }
    }
}
