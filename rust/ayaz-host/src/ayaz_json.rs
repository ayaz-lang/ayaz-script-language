use std::fmt::{Display, Formatter, Result as Written, Write};

/// A piece of JSON, the way of writing that editors and pages have in common. There is no more of
/// it here than they need, so no package of somebody else has to come along.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum AyazJson {
    /// Nothing.
    #[default]
    Null,
    /// Yes or no.
    Truth(bool),
    /// A number.
    Number(f64),
    /// A text.
    Text(String),
    /// Several, one after the other.
    List(Vec<AyazJson>),
    /// Several with names, in the order in which they were written.
    Object(Vec<(String, AyazJson)>),
}

/// What is asked for and is not there.
static NOTHING: AyazJson = AyazJson::Null;

impl AyazJson {
    /// Several with names.
    pub fn object<const N: usize>(all: [(&str, AyazJson); N]) -> Self {
        Self::Object(all.into_iter().map(|(name, own)| (name.to_string(), own)).collect())
    }

    /// Several, one after the other.
    pub fn list(all: impl IntoIterator<Item = AyazJson>) -> Self {
        Self::List(all.into_iter().collect())
    }

    /// Adds one more with a name.
    pub fn with(mut self, name: &str, own: impl Into<AyazJson>) -> Self {
        if let Self::Object(all) = &mut self {
            all.push((name.to_string(), own.into()));
        }
        self
    }

    /// What has this name. When it is not there, nothing comes back, and one can ask on: whoever
    /// sends something wrong gets a wrong answer, and nobody falls over.
    pub fn get(&self, name: &str) -> &AyazJson {
        match self {
            Self::Object(all) => {
                let found = all.iter().find(|(own, _)| own == name);
                found.map_or(&NOTHING, |(_, own)| own)
            }
            _ => &NOTHING,
        }
    }

    /// All that stand in a list.
    pub fn all(&self) -> &[AyazJson] {
        match self {
            Self::List(all) => all,
            _ => &[],
        }
    }

    /// The text, if it is one.
    pub fn text(&self) -> &str {
        match self {
            Self::Text(text) => text,
            _ => "",
        }
    }

    /// The number, if it is one that can count something.
    pub fn count(&self) -> usize {
        match self {
            Self::Number(number) if *number >= 0.0 => *number as usize,
            _ => 0,
        }
    }

    /// A text between its quotes.
    fn write_text(text: &str, out: &mut Formatter) -> Written {
        out.write_char('"')?;
        for sign in text.chars() {
            match sign {
                '"' => out.write_str("\\\"")?,
                '\\' => out.write_str("\\\\")?,
                '\n' => out.write_str("\\n")?,
                '\r' => out.write_str("\\r")?,
                '\t' => out.write_str("\\t")?,
                sign if sign < ' ' => write!(out, "\\u{:04x}", u32::from(sign))?,
                sign => out.write_char(sign)?,
            }
        }
        out.write_char('"')
    }
}

/// Writes it in one line, without a space.
impl Display for AyazJson {
    /// Goes through all of it.
    fn fmt(&self, out: &mut Formatter) -> Written {
        match self {
            Self::Null => out.write_str("null"),
            Self::Truth(is_so) => write!(out, "{is_so}"),
            Self::Number(number) => write!(out, "{number}"),
            Self::Text(text) => Self::write_text(text, out),
            Self::List(all) => {
                for (at, own) in all.iter().enumerate() {
                    write!(out, "{}{own}", if at == 0 { "[" } else { "," })?;
                }
                out.write_str(if all.is_empty() { "[]" } else { "]" })
            }
            Self::Object(all) => {
                for (at, (name, own)) in all.iter().enumerate() {
                    out.write_str(if at == 0 { "{" } else { "," })?;
                    Self::write_text(name, out)?;
                    write!(out, ":{own}")?;
                }
                out.write_str(if all.is_empty() { "{}" } else { "}" })
            }
        }
    }
}

impl From<&str> for AyazJson {
    /// A text.
    fn from(text: &str) -> Self {
        Self::Text(text.to_string())
    }
}

impl From<String> for AyazJson {
    /// A text.
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

impl From<usize> for AyazJson {
    /// A number.
    fn from(number: usize) -> Self {
        Self::Number(number as f64)
    }
}

impl From<f64> for AyazJson {
    /// A number with something behind the dot.
    fn from(own: f64) -> Self {
        Self::Number(own)
    }
}

impl From<bool> for AyazJson {
    /// Yes or no.
    fn from(is_so: bool) -> Self {
        Self::Truth(is_so)
    }
}
