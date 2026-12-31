use ayaz_analyzer::{
    AyazBoundAction, AyazBoundBranch, AyazBoundCase, AyazBoundEach, AyazBoundRepeat,
    AyazBoundScript, AyazBoundStatement, AyazWay,
};
use ayaz_lexer::{AyazKeyword, AyazPlace, AyazVocabulary};

/// What a box shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AyazBoxKind {
    /// A command.
    Work,
    /// Starts a script that runs beside.
    Task,
    /// Waits for a command or for a script.
    Await,
    /// Waits for a time.
    Wait,
    /// Waits until something is so.
    Until,
    /// A question.
    If,
    /// Goes round: a `repeat` or an `each`.
    Repeat,
    /// Asks how the script itself went.
    Way,
    /// Something that is promised.
    Promise,
}

/// One line of a script as a drawing shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazBox {
    /// What it is.
    pub kind: AyazBoxKind,
    /// What stands in the line, without its comment.
    pub text: String,
    /// The line.
    pub line: usize,
    /// Where the script stands that is started or awaited here: the line that gives it its name.
    pub start: Option<usize>,
    /// Where it can go on from here. Without any it goes straight on.
    pub paths: Vec<AyazPath>,
}

/// A way on which a script can go on. One without boxes leads straight to what follows.
///
/// The first one of a `repeat` or an `each` goes round and comes back to it, and the other leads
/// on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazPath {
    /// How it is called. A step that was done says the same name.
    pub name: String,
    /// What stands on it.
    pub boxes: Vec<AyazBox>,
}

/// Makes boxes out of the lines of one script.
pub(crate) struct AyazBoxMaker<'a> {
    /// The script.
    pub script: &'a AyazBoundScript,
    /// How the words of the language are written here.
    pub words: &'a AyazVocabulary,
}

impl AyazBoxMaker<'_> {
    /// One box for each line, and in its paths those that stand below.
    pub fn boxes(&self, block: &[AyazBoundStatement]) -> Vec<AyazBox> {
        block.iter().map(|line| self.of_line(line)).collect()
    }

    /// A promise.
    pub fn promise(place: &AyazPlace) -> AyazBox {
        Self::plain(AyazBoxKind::Promise, place)
    }

    /// A box from which there is only one way on.
    fn plain(kind: AyazBoxKind, place: &AyazPlace) -> AyazBox {
        let (text, line) = (Self::text_of(place).to_string(), place.line);
        AyazBox { kind, text, line, start: None, paths: Vec::new() }
    }

    /// What stands in a line, without its comment.
    pub fn text_of(place: &AyazPlace) -> &str {
        let mut is_text = false;
        let is_comment = |sign: char| {
            is_text ^= sign == '"';
            sign == '#' && !is_text
        };
        let end = place.text.find(is_comment).unwrap_or(place.text.len());
        place.text.get(..end).unwrap_or_default().trim()
    }

    /// One line.
    fn of_line(&self, AyazBoundStatement { place, action }: &AyazBoundStatement) -> AyazBox {
        use AyazBoundAction::*;
        let plain = |kind| Self::plain(kind, place);
        let start = |at: &usize| self.script.starts.get(*at).map(|own| own.name.place.line);
        match action {
            Call(_) => plain(AyazBoxKind::Work),
            WaitTime(_) => plain(AyazBoxKind::Wait),
            WaitUntil(_) => plain(AyazBoxKind::Until),
            Task(at) => AyazBox { start: start(at), ..plain(AyazBoxKind::Task) },
            AwaitScript(at, cases) => {
                let paths = self.paths(cases);
                AyazBox { start: start(at), paths, ..plain(AyazBoxKind::Await) }
            }
            AwaitCall { on, .. } => {
                let told = on.iter().map(|(names, inside)| {
                    self.path(AyazWay::of_events(names, self.words), inside)
                });
                let mut paths: Vec<_> = told.collect();
                if !paths.is_empty() {
                    paths.push(self.path(AyazWay::of_end(self.words), &[]));
                }
                AyazBox { paths, ..plain(AyazBoxKind::Await) }
            }
            On(cases) => {
                let text = "how it went".to_string();
                AyazBox { text, paths: self.paths(cases), ..plain(AyazBoxKind::Way) }
            }
            If(branches, otherwise) => {
                let own = self.question(branches, otherwise).into_iter().next();
                own.unwrap_or_else(|| plain(AyazBoxKind::If))
            }
            Repeat(repeat) => self.round(place, repeat),
            Each(each) => self.through(place, each),
        }
    }

    /// A path with what stands on it.
    fn path(&self, name: impl Into<String>, block: &[AyazBoundStatement]) -> AyazPath {
        AyazPath { name: name.into(), boxes: self.boxes(block) }
    }

    /// One path for each `on`, and one for whatever nobody asked for.
    fn paths(&self, cases: &[AyazBoundCase]) -> Vec<AyazPath> {
        let name = |results: &[_]| AyazWay::of_results(results, self.words);
        let own = cases.iter().map(|case| self.path(name(&case.results), &case.inside));
        let mut paths: Vec<_> = own.collect();
        let others = AyazWay::others(cases);
        if !paths.is_empty() && !others.is_empty() {
            paths.push(self.path(name(&others), &[]));
        }
        paths
    }

    /// An `if`. Its `else if` is one more question, and stands on the way of the no.
    fn question(
        &self,
        branches: &[AyazBoundBranch],
        otherwise: &[AyazBoundStatement],
    ) -> Vec<AyazBox> {
        let Some(((place, _, inside), rest)) = branches.split_first() else {
            return self.boxes(otherwise);
        };
        let [no, then] =
            [AyazKeyword::Else, AyazKeyword::Then].map(|own| self.words.spelling_of(own));
        let text = Self::text_of(place);
        let text = text.strip_prefix(no).filter(|own| own.starts_with(' ')).unwrap_or(text);
        let text = text.strip_suffix(then).filter(|own| own.ends_with(' ')).unwrap_or(text);
        let boxes = self.question(rest, otherwise);
        let no = AyazPath { name: AyazWay::of_question(false).to_string(), boxes };
        let paths = vec![self.path(AyazWay::of_question(true), inside), no];
        let text = text.trim().to_string();
        vec![AyazBox { text, paths, ..Self::plain(AyazBoxKind::If, place) }]
    }

    /// An `each`. It goes round as often as there is somebody whose turn it is.
    fn through(&self, place: &AyazPlace, each: &AyazBoundEach) -> AyazBox {
        let next = self.path(AyazWay::of_each(true), &each.inside);
        let paths = vec![next, self.path(AyazWay::of_each(false), &[])];
        AyazBox { paths, ..Self::plain(AyazBoxKind::Repeat, place) }
    }

    /// A `repeat`. When its question stands below, it is shown above, where one looks first.
    fn round(&self, place: &AyazPlace, repeat: &AyazBoundRepeat) -> AyazBox {
        let mut own = Self::plain(AyazBoxKind::Repeat, place);
        if let Some(below) = &repeat.below {
            let [end, again] =
                [AyazKeyword::End, AyazKeyword::Repeat].map(|own| self.words.spelling_of(own));
            let text = Self::text_of(below);
            let question = text.strip_prefix(&format!("{end} {again} ")).unwrap_or(text);
            own.text = format!("{again} … {question}");
        }
        own.paths.push(self.path(AyazWay::of_repeat(repeat, true), &repeat.inside));
        // One without an end has no way on.
        if repeat.turns.is_some() || repeat.until.is_some() {
            own.paths.push(self.path(AyazWay::of_repeat(repeat, false), &[]));
        }
        own
    }
}
