use std::collections::HashMap;
use std::sync::OnceLock;

/// The same letter can be written in two ways, as one sign or as a letter and a dot above it.
/// Nobody sees the difference, but for a computer they would be two names, and a script would not
/// find its own `kapı_önü`. So here it is always one sign.
///
/// It is the form C of Unicode: everything is taken apart, put in order and put together again.
#[derive(Default)]
pub struct AyazNormalForm {
    /// What a letter is made of: `é` is an `e` and a mark.
    apart: HashMap<char, Vec<char>>,
    /// The way back: what a letter and a mark make.
    together: HashMap<(char, char), char>,
    /// Where a mark sits, below the letter or above it, as a number. A letter itself has 0.
    /// Marks that sit in different places do not touch, so they may be put in order.
    classes: HashMap<char, u8>,
}

impl AyazNormalForm {
    /// The word in the one way in which it is always written here.
    pub fn of(word: &str) -> String {
        if word.is_ascii() {
            return word.to_string();
        }
        static ALL: OnceLock<AyazNormalForm> = OnceLock::new();
        let all = ALL.get_or_init(|| Self::read(include_str!("../data/normal_form.txt")));
        let mut signs = Vec::new();
        word.chars().for_each(|sign| all.take_apart(sign, &mut signs));
        // Marks of the same class keep their order, so only a class can bring one to the front.
        for run in signs.chunk_by_mut(|_, &next| all.class_of(next) > 0) {
            run.sort_by_key(|&sign| all.class_of(sign));
        }
        all.put_together(&signs)
    }

    /// The class of a sign; 0 for everything that is no mark.
    fn class_of(&self, sign: char) -> u8 {
        self.classes.get(&sign).copied().unwrap_or(0)
    }

    /// Puts the parts of a sign behind the others. A part can have parts itself.
    fn take_apart(&self, sign: char, signs: &mut Vec<char>) {
        match self.apart.get(&sign) {
            Some(parts) => parts.iter().for_each(|&part| self.take_apart(part, signs)),
            None => match Self::syllable_apart(sign) {
                Some(parts) => signs.extend(parts.into_iter().flatten()),
                None => signs.push(sign),
            },
        }
    }

    /// Goes from the left to the right and melts each mark into its letter, if there is such a
    /// letter.
    /// A mark cannot jump over another one that sits in the same place.
    fn put_together(&self, signs: &[char]) -> String {
        let mut word: Vec<char> = Vec::new();
        // Where the last letter stands that can still take a mark, and the class of the last sign.
        let (mut letter, mut last) = (None, 0);
        for &sign in signs {
            let class = self.class_of(sign);
            let is_next = letter.is_some_and(|at: usize| at + 1 == word.len());
            let base = letter.and_then(|at| word.get_mut(at));
            if let Some(base) = base.filter(|_| is_next || last > 0 && last < class)
                && let Some(both) = self.pair(*base, sign)
            {
                *base = both;
                continue;
            }
            if class == 0 {
                letter = Some(word.len());
            }
            last = class;
            word.push(sign);
        }
        word.into_iter().collect()
    }

    /// The one sign that these two make together, if there is one.
    fn pair(&self, first: char, second: char) -> Option<char> {
        let known = self.together.get(&(first, second)).copied();
        known.or_else(|| Self::syllable_together(first, second))
    }

    /// Korean writes a syllable as one sign. There are 11172 of them, and they can be calculated.
    fn syllable_apart(sign: char) -> Option<[Option<char>; 3]> {
        let at = u32::from(sign).checked_sub(0xAC00).filter(|&at| at < 11172)?;
        let end = (at % 28 > 0).then(|| char::from_u32(0x11A7 + at % 28)).flatten();
        Some([char::from_u32(0x1100 + at / 588), char::from_u32(0x1161 + at % 588 / 28), end])
    }

    /// The way back: two letters make a syllable, and a third one can close it.
    fn syllable_together(first: char, second: char) -> Option<char> {
        let (first, second) = (u32::from(first), u32::from(second));
        match (first, second) {
            (0x1100..0x1113, 0x1161..0x1176) => {
                char::from_u32(0xAC00 + (first - 0x1100) * 588 + (second - 0x1161) * 28)
            }
            (0xAC00..0xD7A4, 0x11A8..0x11C3) if (first - 0xAC00).is_multiple_of(28) => {
                char::from_u32(first + second - 0x11A7)
            }
            _ => None,
        }
    }

    /// Reads lines such as `both 00E9 0065 0301` and `class 0300-0314 230`.
    fn read(data: &str) -> Self {
        let mut all = Self::default();
        for line in data.lines() {
            let mut parts = line.split(' ');
            match (parts.next(), parts.next()) {
                (Some("class"), Some(range)) => {
                    let class = parts.next().and_then(|class| class.parse().ok()).unwrap_or(0);
                    all.add_class(range, class);
                }
                (Some(kind @ ("both" | "apart")), Some(sign)) => {
                    all.add_sign(kind == "both", sign, parts.filter_map(Self::sign).collect());
                }
                _ => {}
            }
        }
        all
    }

    /// Remembers one line of the classes.
    fn add_class(&mut self, range: &str, class: u8) {
        let (first, last) = range.split_once('-').unwrap_or((range, range));
        if let (Some(first), Some(last)) = (Self::sign(first), Self::sign(last)) {
            self.classes.extend((first..=last).map(|sign| (sign, class)));
        }
    }

    /// Remembers one line of the letters. Not all that come apart may be put together again.
    fn add_sign(&mut self, is_both: bool, sign: &str, parts: Vec<char>) {
        let Some(sign) = Self::sign(sign) else { return };
        if let (true, &[first, second]) = (is_both, parts.as_slice()) {
            self.together.insert((first, second), sign);
        }
        self.apart.insert(sign, parts);
    }

    /// The sign that has this number: `0065` is an `e`.
    fn sign(code: &str) -> Option<char> {
        char::from_u32(u32::from_str_radix(code, 16).ok()?)
    }
}
