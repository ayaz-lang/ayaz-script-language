use std::sync::OnceLock;

/// The letters of names. Every alphabet of the world is welcome.
///
/// Where an alphabet has big and small letters, a big one begins a type or a script, and everything
/// else is small. Where it has none, as in Arabic, Hindi or Japanese, the place of the word says
/// what it is.
pub struct AyazAlphabet {
    /// From where to where the letters go, in their order: `a` to `z`, and so on.
    letters: Vec<(char, char)>,
    /// The same for the marks.
    marks: Vec<(char, char)>,
}

impl AyazAlphabet {
    /// Whether it is a letter, of whatever alphabet. For ours there is a short way.
    pub fn is_letter(sign: char) -> bool {
        sign.is_ascii_alphabetic() || !sign.is_ascii() && Self::has(&Self::all().letters, sign)
    }

    /// A vowel or another sign that belongs to the letter in front of it, as in Hindi or Arabic.
    pub fn is_mark(sign: char) -> bool {
        !sign.is_ascii() && Self::has(&Self::all().marks, sign)
    }

    /// Also a letter such as `ǅ`, that is big only in front: it has a small one that is another.
    pub fn is_big(sign: char) -> bool {
        Self::is_letter(sign) && (sign.is_uppercase() || !sign.to_lowercase().eq([sign]))
    }

    /// A small letter, or one that is neither big nor small.
    pub fn is_small(sign: char) -> bool {
        Self::is_letter(sign) && !Self::is_big(sign)
    }

    /// What may begin a type or a script: a big letter, or one that knows neither big nor small.
    pub fn begins_type(sign: char) -> bool {
        Self::is_letter(sign) && (Self::is_big(sign) || !sign.is_lowercase())
    }

    /// What may stand inside a name that begins big.
    pub fn is_inside(sign: char) -> bool {
        Self::is_letter(sign) || Self::is_mark(sign)
    }

    /// What may stand inside a name that begins small.
    pub fn is_inside_small(sign: char) -> bool {
        Self::is_small(sign) || Self::is_mark(sign)
    }

    /// Latin, Greek and Cyrillic have letters that look alike and are not the same.
    /// In one name they would deceive whoever reads it.
    pub fn is_mixed(word: &str) -> bool {
        let mut writings = word.chars().filter_map(Self::writing_of);
        let first = writings.next();
        writings.any(|other| Some(other) != first)
    }

    /// Which of the three writings it belongs to. The others look like no other, so they do not
    /// count.
    fn writing_of(sign: char) -> Option<&'static str> {
        if !Self::is_letter(sign) {
            return None;
        }
        match sign {
            '\0'..'\u{250}' | '\u{1E00}'..'\u{1F00}' => Some("Latin"),
            '\u{370}'..'\u{400}' | '\u{1F00}'..'\u{2000}' => Some("Greek"),
            '\u{400}'..'\u{530}' => Some("Cyrillic"),
            _ => None,
        }
    }

    /// Whether the sign lies in one of the ranges. They are in order, so it need not look at them
    /// all.
    fn has(ranges: &[(char, char)], sign: char) -> bool {
        let after = ranges.partition_point(|&(first, _)| first <= sign);
        after.checked_sub(1).and_then(|at| ranges.get(at)).is_some_and(|&(_, last)| sign <= last)
    }

    /// The lists, read once, when somebody asks for the first time.
    fn all() -> &'static Self {
        static ALL: OnceLock<AyazAlphabet> = OnceLock::new();
        ALL.get_or_init(|| {
            let data = include_str!("../data/letters.txt");
            Self { letters: Self::ranges(data, "letter "), marks: Self::ranges(data, "mark ") }
        })
    }

    /// Reads lines such as `letter 0061-007A`.
    fn ranges(data: &str, kind: &str) -> Vec<(char, char)> {
        let sign = |code: &str| char::from_u32(u32::from_str_radix(code, 16).ok()?);
        let range = |line: &str| {
            let codes = line.strip_prefix(kind)?;
            let (first, last) = codes.split_once('-').unwrap_or((codes, codes));
            Some((sign(first)?, sign(last)?))
        };
        data.lines().filter_map(range).collect()
    }
}
