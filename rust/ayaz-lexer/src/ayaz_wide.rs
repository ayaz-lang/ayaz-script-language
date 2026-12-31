/// A whole number with room for twice as many digits as an `AyazNumber`. It lives for a moment
/// only: two big numbers are multiplied, and then the digits that have no room are taken away.
///
/// It is written as four digits, and each of them goes up to 2^64. The smallest stands first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AyazWide([u64; 4]);

impl AyazWide {
    /// `a * b`, as one does it by hand: every digit with every other one.
    pub fn product(a: u128, b: u128) -> Self {
        if let Some(whole) = a.checked_mul(b) {
            return Self::from(whole);
        }
        let [a, b] = [a, b].map(|whole| [Self::low(whole), Self::low(whole >> 64)]);
        let mut all = Self([0; 4]);
        for (at, one) in a.into_iter().enumerate() {
            let mut carry = 0;
            // One more digit than `b` has, for what is carried over at the end.
            let digits = b.into_iter().chain([0]);
            for (own, two) in all.0.iter_mut().skip(at).zip(digits) {
                let sum = u128::from(one) * u128::from(two) + u128::from(*own) + carry;
                (*own, carry) = (Self::low(sum), sum >> 64);
            }
        }
        all
    }

    /// `a + b`
    pub fn plus(self, other: Self) -> Self {
        let mut carry = false;
        self.with(other, |one, two| {
            let (sum, is_over) = one.overflowing_add(two);
            let (sum, is_more) = sum.overflowing_add(u64::from(carry));
            carry = is_over || is_more;
            sum
        })
    }

    /// `a - b`, when `a` is not the smaller one.
    pub fn minus(self, other: Self) -> Self {
        let mut borrow = false;
        self.with(other, |one, two| {
            let (rest, is_under) = one.overflowing_sub(two);
            let (rest, is_more) = rest.overflowing_sub(u64::from(borrow));
            borrow = is_under || is_more;
            rest
        })
    }

    /// Goes through the digits of both, from the smallest to the biggest.
    fn with(self, other: Self, mut join: impl FnMut(u64, u64) -> u64) -> Self {
        let mut all = self;
        for (own, two) in all.0.iter_mut().zip(other.0) {
            *own = join(*own, two);
        }
        all
    }

    /// The same without its last digits, as people count them. The last one that stays is rounded;
    /// exactly in the middle it goes to the even one.
    pub fn without_digits(self, count: usize) -> Self {
        let Some(before) = count.checked_sub(1) else { return self };
        let (mut kept, mut is_exact) = (self, true);
        for _ in 0..before {
            let (rest, digit) = kept.without_digit();
            (kept, is_exact) = (rest, is_exact && digit == 0);
        }
        let (kept, digit) = kept.without_digit();
        let is_odd = kept.0.first().is_some_and(|digit| !digit.is_multiple_of(2));
        let is_up = digit > 5 || digit == 5 && (!is_exact || is_odd);
        kept.plus(Self::from(u128::from(is_up)))
    }

    /// Everything but the last digit, and this one.
    fn without_digit(self) -> (Self, u64) {
        let (mut all, mut rest) = (self, 0);
        for own in all.0.iter_mut().rev() {
            let whole = (rest << 64) + u128::from(*own);
            (*own, rest) = (Self::low(whole / 10), whole % 10);
        }
        (all, Self::low(rest))
    }

    /// The number, when there is room for it.
    pub fn to_narrow(self) -> Option<u128> {
        let [first, second, third, fourth] = self.0;
        let whole = (u128::from(second) << 64) + u128::from(first);
        (third == 0 && fourth == 0).then_some(whole)
    }

    /// The lower half of a number.
    fn low(whole: u128) -> u64 {
        u64::try_from(whole & u128::from(u64::MAX)).unwrap_or_default()
    }
}

impl From<u128> for AyazWide {
    /// Gives it more room.
    fn from(whole: u128) -> Self {
        Self([Self::low(whole), Self::low(whole >> 64), 0, 0])
    }
}

impl PartialOrd for AyazWide {
    /// The biggest digit says it first.
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.0.iter().rev().partial_cmp(other.0.iter().rev())
    }
}
