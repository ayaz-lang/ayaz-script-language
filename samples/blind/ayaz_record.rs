//! All tries, written down for whoever wants to watch them. The page plays them; it works nothing
//! out by itself, so what one sees there is what really happened.

use crate::ayaz_level::{AyazBox, AyazLevel};
use crate::ayaz_plan::AyazPlan;
use crate::ayaz_player::{AyazScene, AyazSeen};
use ayaz_host::AyazJson;

/// The scripts of the player, so that one sees them run.
const CODE: &str = include_str!("src/blind/player/Player.ayaz");
/// So many pictures lie between two points of a path.
pub const EVERY: u32 = 5;

/// How a try ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AyazEnd {
    /// He fell into a hole.
    Fell,
    /// He got stuck.
    Stuck,
    /// He stood before a wall, and gave up.
    GaveUp,
    /// He stood at the flag.
    Won,
    /// He has tried everything that he knows, and nothing helped.
    Lost,
}

/// One try, from the beginning to its end.
pub struct AyazTry {
    /// How it ended.
    pub end: AyazEnd,
    /// Where.
    pub place: f64,
    /// When.
    pub seconds: f64,
    /// Where he was in between, and how high.
    pub path: Vec<(f64, f64)>,
    /// Where he pressed.
    pub presses: Vec<f64>,
    /// What he had written down afterwards.
    pub plan: AyazPlan,
    /// What went on in the scripts.
    pub thoughts: Vec<String>,
    /// Every line that the scripts reached.
    pub seen: Vec<AyazSeen>,
}

impl AyazTry {
    /// Writes down the try that is just over. What he thought about it comes a moment later.
    pub fn new(end: AyazEnd, path: Vec<(f64, f64)>, scene: &mut AyazScene) -> Self {
        Self {
            end,
            place: scene.runner.place,
            seconds: scene.runner.seconds(),
            path,
            presses: std::mem::take(&mut scene.presses),
            plan: AyazPlan::default(),
            thoughts: Vec::new(),
            seen: Vec::new(),
        }
    }

    /// For the page, with what he knows about himself by now.
    pub fn written(&self) -> AyazJson {
        let jumps = self.plan.jumps.iter().map(|own| {
            numbers([
                own.target,
                own.lead,
                own.strength,
                own.place.unwrap_or_default(),
            ])
        });
        let reaches = self.plan.reaches.iter();
        let reaches = reaches.map(|(strength, reach)| numbers([*strength, *reach]));
        let path = self
            .path
            .iter()
            .flat_map(|(place, height)| [*place, *height]);
        AyazJson::object([
            ("end", format!("{:?}", self.end).into()),
            ("place", tidy(self.place).into()),
            ("seconds", self.seconds.into()),
            ("path", numbers(path)),
            ("presses", numbers(self.presses.iter().copied())),
            ("pull", self.plan.pull.unwrap_or_default().round().into()),
            ("reaches", AyazJson::list(reaches)),
            ("jumps", AyazJson::list(jumps)),
            ("seen", AyazJson::list(self.seen.iter().map(line))),
            (
                "thoughts",
                AyazJson::list(self.thoughts.iter().map(|own| own.clone().into())),
            ),
        ])
    }
}

/// A line that was reached: when, in which run, and where. A time below zero means that the try was
/// over, and line 0 that the script was.
fn line(own: &AyazSeen) -> AyazJson {
    let seconds = own.seconds.unwrap_or(-1.0);
    let line = own.line.unwrap_or_default();
    AyazJson::list([seconds.into(), (own.run as f64).into(), line.into()])
}

/// What the page has to know before the first try: the code and the level.
pub fn beginning(level: &AyazLevel) -> AyazJson {
    let walkers = level.walkers.iter().map(|own| {
        let body = boxed(&own.body);
        body.with("way", own.way).with("speed", own.speed)
    });
    let drawn = AyazJson::object([
        ("solid", boxes(&level.solid)),
        ("unseen", boxes(&level.unseen)),
        ("bushes", boxes(&level.bushes)),
        ("sly", boxes(&level.sly)),
        ("walkers", AyazJson::list(walkers)),
        ("flag", level.flag.into()),
    ]);
    AyazJson::object([
        ("number", (level.number as usize).into()),
        ("code", CODE.into()),
        ("level", drawn),
        ("every", f64::from(EVERY).into()),
    ])
}

/// Boxes, for the page.
fn boxes(all: &[AyazBox]) -> AyazJson {
    AyazJson::list(all.iter().map(boxed))
}

/// One box.
fn boxed(own: &AyazBox) -> AyazJson {
    AyazJson::object([
        ("left", own.left.into()),
        ("right", own.right.into()),
        ("bottom", own.bottom.into()),
        ("top", own.top.into()),
    ])
}

/// Many numbers.
fn numbers(all: impl IntoIterator<Item = f64>) -> AyazJson {
    AyazJson::list(all.into_iter().map(|own| tidy(own).into()))
}

/// One digit behind the dot is enough for a picture.
fn tidy(own: f64) -> f64 {
    (own * 10.0).round() / 10.0
}
