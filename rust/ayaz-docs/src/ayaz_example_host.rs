use ayaz_lexer::AyazNumber;
use ayaz_runtime::AyazWork;

/// What the host says in an example, and when: `2.0  > door.open() is done`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AyazHostLine {
    /// When, as it stands there.
    pub at: String,
    /// What it says.
    pub said: String,
}

/// What the host says about a command that takes a while.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AyazHostNews {
    /// It is over.
    Over(AyazWork),
    /// It tells of something on its way.
    Tells(String),
    /// It never ends.
    Never,
}

impl AyazHostLine {
    /// Every line that the host says in what stands below an example.
    pub fn all(below: &str) -> Vec<Self> {
        let own = below.lines().filter_map(|line| line.split_once("  > "));
        let own = own.filter(|(at, _)| AyazNumber::parse(at).is_some());
        own.map(|(at, said)| Self { at: at.to_string(), said: said.to_string() }).collect()
    }

    /// The moment, in seconds.
    pub fn seconds(&self) -> f64 {
        AyazNumber::parse(&self.at).unwrap_or_default().to_float()
    }

    /// Which command it is about, and what is said of it.
    pub fn news(&self) -> Option<(&str, AyazHostNews)> {
        let end = self.said.rfind(") ")? + 1;
        let (command, how) = self.said.split_at_checked(end)?;
        let how = how.trim_start();
        let news = match how {
            "is done" => AyazHostNews::Over(AyazWork::Done),
            "is not done" => AyazHostNews::Over(AyazWork::NotDone),
            "takes for ever" => AyazHostNews::Never,
            _ => match (how.strip_prefix("breaks off: "), how.strip_prefix("tells ")) {
                (Some(why), _) => AyazHostNews::Over(AyazWork::Broken(why.to_string())),
                (_, Some(told)) => AyazHostNews::Tells(told.to_string()),
                _ => return None,
            },
        };
        Some((command, news))
    }

    /// `yard.guest() has anna, ben`: who asks, and which things somebody has now.
    pub fn things(&self) -> Option<(&str, Vec<&str>)> {
        let (question, all) = self.said.split_once("() has ")?;
        let all = if all == "nobody" { Vec::new() } else { all.split(", ").collect() };
        Some((question, all))
    }
}
