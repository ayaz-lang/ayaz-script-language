use crate::ayaz_json::AyazJson;
use std::iter::Peekable;
use std::str::Chars;

/// Reads JSON.
pub struct AyazJsonReader<'a> {
    /// What is still to be read.
    signs: Peekable<Chars<'a>>,
}

impl<'a> AyazJsonReader<'a> {
    /// So many may stand inside each other. Nobody needs more, and somebody who means it badly
    /// would bring the program down with a million of them.
    const DEEPEST: usize = 100;

    /// Reads a whole text. Nothing comes back when it is not JSON.
    pub fn read(text: &'a str) -> Option<AyazJson> {
        let mut own = Self { signs: text.chars().peekable() };
        let json = own.value(0)?;
        own.skip();
        own.signs.next().is_none().then_some(json)
    }

    /// Goes over what is only between.
    fn skip(&mut self) {
        while self.signs.next_if(|sign| sign.is_ascii_whitespace()).is_some() {}
    }

    /// Takes this sign, if it stands here.
    fn accept(&mut self, sign: char) -> bool {
        self.skip();
        self.signs.next_if_eq(&sign).is_some()
    }

    /// Whatever stands here.
    fn value(&mut self, depth: usize) -> Option<AyazJson> {
        self.skip();
        match self.signs.peek()? {
            _ if depth > Self::DEEPEST => None,
            '{' => self.object(depth),
            '[' => self.list(depth),
            '"' => self.text().map(AyazJson::Text),
            sign if sign.is_ascii_alphabetic() => self.word(),
            _ => self.number(),
        }
    }

    /// `{"line":3}`
    fn object(&mut self, depth: usize) -> Option<AyazJson> {
        let mut all = Vec::new();
        self.accept('{');
        if self.accept('}') {
            return Some(AyazJson::Object(all));
        }
        loop {
            self.skip();
            let name = self.text()?;
            if !self.accept(':') {
                return None;
            }
            all.push((name, self.value(depth + 1)?));
            if self.accept('}') {
                return Some(AyazJson::Object(all));
            }
            if !self.accept(',') {
                return None;
            }
        }
    }

    /// `[1,2,3]`
    fn list(&mut self, depth: usize) -> Option<AyazJson> {
        let mut all = Vec::new();
        self.accept('[');
        if self.accept(']') {
            return Some(AyazJson::List(all));
        }
        loop {
            all.push(self.value(depth + 1)?);
            if self.accept(']') {
                return Some(AyazJson::List(all));
            }
            if !self.accept(',') {
                return None;
            }
        }
    }

    /// What stands between two quotes.
    fn text(&mut self) -> Option<String> {
        self.signs.next_if_eq(&'"')?;
        let mut text = String::new();
        loop {
            match self.signs.next()? {
                '"' => return Some(text),
                '\\' => text.push(self.escaped()?),
                sign => text.push(sign),
            }
        }
    }

    /// The sign that is meant by `\n` or by `\u011f`.
    fn escaped(&mut self) -> Option<char> {
        Some(match self.signs.next()? {
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            'b' => '\u{8}',
            'f' => '\u{C}',
            'u' => {
                let first = self.code()?;
                // An emoji is written in two halves.
                if (0xD800..0xDC00).contains(&first) && self.signs.next_if_eq(&'\\').is_some() {
                    self.signs.next_if_eq(&'u')?;
                    let second = self.code()?.checked_sub(0xDC00).filter(|own| *own < 0x400)?;
                    return char::from_u32(0x10000 + ((first - 0xD800) << 10) + second);
                }
                char::from_u32(first).unwrap_or(char::REPLACEMENT_CHARACTER)
            }
            sign @ ('"' | '\\' | '/') => sign,
            _ => return None,
        })
    }

    /// Four digits.
    fn code(&mut self) -> Option<u32> {
        let digits: String = (0..4).map_while(|_| self.signs.next()).collect();
        u32::from_str_radix(&digits, 16).ok()
    }

    /// `true`, `false` and `null`.
    fn word(&mut self) -> Option<AyazJson> {
        let mut word = String::new();
        while let Some(sign) = self.signs.next_if(char::is_ascii_alphabetic) {
            word.push(sign);
        }
        match word.as_str() {
            "true" => Some(AyazJson::Truth(true)),
            "false" => Some(AyazJson::Truth(false)),
            "null" => Some(AyazJson::Null),
            _ => None,
        }
    }

    /// `-1.5e3`
    fn number(&mut self) -> Option<AyazJson> {
        let mut text = String::new();
        let is_inside = |sign: &char| sign.is_ascii_digit() || "+-.eE".contains(*sign);
        while let Some(sign) = self.signs.next_if(is_inside) {
            text.push(sign);
        }
        text.parse().ok().map(AyazJson::Number)
    }
}
