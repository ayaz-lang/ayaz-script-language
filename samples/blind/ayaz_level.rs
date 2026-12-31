//! The level. Only the game and whoever watches know it; no line of it ever reaches the scripts.
//!
//! The first one is made by hand. All others are made by `ayaz_builder.rs`, out of their number.

use crate::ayaz_builder::AyazBuilder;

/// A box in the level, in points. The ground is at height 0, and up is more.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AyazBox {
    /// Where it begins.
    pub left: f64,
    /// Where it ends.
    pub right: f64,
    /// Its lower side.
    pub bottom: f64,
    /// Its upper side.
    pub top: f64,
}

impl AyazBox {
    /// A box from here to there.
    pub const fn new(left: f64, right: f64, bottom: f64, top: f64) -> Self {
        Self {
            left,
            right,
            bottom,
            top,
        }
    }

    /// Whether the two lie in each other. Whoever only touches does not.
    pub fn meets(&self, other: &Self) -> bool {
        self.left < other.right
            && other.left < self.right
            && self.bottom < other.top
            && other.bottom < self.top
    }

    /// The same box, somewhere else.
    pub fn moved(&self, right: f64, up: f64) -> Self {
        Self::new(
            self.left + right,
            self.right + right,
            self.bottom + up,
            self.top + up,
        )
    }
}

/// Somebody who walks to and fro. He is where he is at this time in every try, so whoever does the
/// same again meets him at the same place.
pub struct AyazWalker {
    /// Where he is at the beginning.
    pub body: AyazBox,
    /// How far he goes before he turns round.
    pub way: f64,
    /// So many points in a second.
    pub speed: f64,
}

impl AyazWalker {
    /// Somebody who begins there.
    pub const fn new(left: f64, way: f64, speed: f64) -> Self {
        let body = AyazBox::new(left, left + 18.0, 0.0, 18.0);
        Self { body, way, speed }
    }

    /// Where he is after so many seconds.
    pub fn at(&self, seconds: f64) -> AyazBox {
        let gone = (seconds * self.speed) % (2.0 * self.way);
        self.body.moved(self.way - (gone - self.way).abs(), 0.0)
    }
}

/// How deep the ground goes.
pub const DEEP: f64 = -200.0;

/// One level.
pub struct AyazLevel {
    /// Its number. The same number is always the same level.
    pub number: u32,
    /// The ground, with holes in it, and the walls.
    pub solid: Vec<AyazBox>,
    /// What nobody sees until he strikes his head against it.
    pub unseen: Vec<AyazBox>,
    /// The thorn bushes in which one gets stuck. Everybody sees them, except the one who runs here.
    pub bushes: Vec<AyazBox>,
    /// The ones that grow out of the ground only when somebody is near.
    pub sly: Vec<AyazBox>,
    /// Those who walk to and fro.
    pub walkers: Vec<AyazWalker>,
    /// Whoever comes so far has done it.
    pub flag: f64,
}

impl AyazLevel {
    /// The number of the one that is made by hand.
    pub const FIRST: u32 = 1;
    /// There is none with a greater number, so that everybody can remember his.
    pub const LAST: u32 = 9999;

    /// The level with this number.
    pub fn new(number: u32) -> Self {
        if number == Self::FIRST {
            Self::by_hand()
        } else {
            AyazBuilder::new(number).build()
        }
    }

    /// The first one.
    fn by_hand() -> Self {
        let ground = |left, right| AyazBox::new(left, right, DEEP, 0.0);
        let bush = |left, right| AyazBox::new(left, right, 0.0, 16.0);
        Self {
            number: Self::FIRST,
            solid: vec![
                ground(-200.0, 520.0),
                ground(570.0, 900.0),
                ground(960.0, 1330.0),
                AyazBox::new(1060.0, 1090.0, 0.0, 44.0),
                ground(1450.0, 1900.0),
                AyazBox::new(1600.0, 1760.0, 106.0, 126.0),
                ground(1950.0, 2400.0),
                ground(2470.0, 3000.0),
                AyazBox::new(2640.0, 2670.0, 0.0, 88.0),
                AyazBox::new(2900.0, 2930.0, 0.0, 30.0),
                AyazBox::new(2930.0, 3000.0, 0.0, 60.0),
            ],
            unseen: vec![AyazBox::new(1914.0, 1936.0, 58.0, 78.0)],
            bushes: vec![
                bush(750.0, 770.0),
                AyazBox::new(1610.0, 1750.0, 94.0, 106.0),
                bush(1670.0, 1690.0),
                bush(2100.0, 2120.0),
            ],
            sly: vec![bush(2212.0, 2232.0), bush(2700.0, 2716.0)],
            walkers: vec![
                AyazWalker::new(1180.0, 110.0, 60.0),
                AyazWalker::new(2500.0, 90.0, 80.0),
            ],
            flag: 2960.0,
        }
    }
}
