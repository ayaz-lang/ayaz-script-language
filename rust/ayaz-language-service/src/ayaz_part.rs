use crate::AyazMeaningId;

/// Names and what they mean, in the order of the page. There are only a few of them.
pub(crate) type AyazNamed = Vec<(String, AyazMeaningId)>;

/// What a script takes, hands on and starts, by the names. It is gathered before anybody asks,
/// because a script further up may speak of one further down.
#[derive(Debug, Clone, Default)]
pub(crate) struct AyazPart {
    /// What it is given.
    pub inputs: AyazNamed,
    /// What it hands on.
    pub outputs: AyazNamed,
    /// The scripts that it starts, by the names that they have here.
    pub starts: AyazNamed,
    /// What each one of many is called, and in which lines.
    pub turns: Vec<AyazTurn>,
}

/// The name in an `each`. It counts only in there, so two of them may have the same.
#[derive(Debug, Clone)]
pub(crate) struct AyazTurn {
    /// The name.
    pub name: String,
    /// What it means.
    pub id: AyazMeaningId,
    /// The line of the `each`.
    pub from: usize,
    /// The last line in which the name counts.
    pub to: usize,
}

impl AyazTurn {
    /// Whether the name counts in this line.
    pub fn is_in(&self, line: usize) -> bool {
        self.from < line && line <= self.to
    }
}

impl AyazPart {
    /// Whom a name means among these.
    pub fn find(all: &AyazNamed, name: &str) -> Option<AyazMeaningId> {
        all.iter().find(|(own, _)| own == name).map(|(_, id)| *id)
    }

    /// Adds a name. If it is there already, the first one stays.
    pub fn add(all: &mut AyazNamed, name: &str, id: AyazMeaningId) {
        if Self::find(all, name).is_none() {
            all.push((name.to_string(), id));
        }
    }
}
