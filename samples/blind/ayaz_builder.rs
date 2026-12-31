//! Makes a level out of a number. The same number always makes the same one, so whoever finds a
//! good level can tell others its number.

use crate::ayaz_level::{AyazBox, AyazLevel, AyazWalker, DEEP};

/// Builds one level, from the left to the right.
pub struct AyazBuilder {
    /// What the next dice will say hangs on this.
    dice: u64,
    /// How far it is built.
    at: f64,
    /// Where the piece of ground began on which it builds now.
    ground: f64,
    /// What it has built.
    level: AyazLevel,
}

impl AyazBuilder {
    /// So much room the player has in the first try to find out how he jumps.
    const ROOM: f64 = 520.0;

    /// At the left end.
    pub fn new(number: u32) -> Self {
        let level = AyazLevel {
            number,
            solid: Vec::new(),
            unseen: Vec::new(),
            bushes: Vec::new(),
            sly: Vec::new(),
            walkers: Vec::new(),
            flag: 0.0,
        };
        Self {
            dice: u64::from(number).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1,
            at: Self::ROOM,
            ground: DEEP,
            level,
        }
    }

    /// Everything up to the flag.
    pub fn build(mut self) -> AyazLevel {
        for _ in 0..self.between(8, 12) {
            match self.between(0, 7) {
                0 | 1 => self.hole(),
                2 => self.bush(),
                3 => self.two_bushes(),
                4 => self.wall(),
                5 => self.walker(),
                6 => self.low_way(),
                _ => self.sly_hole(),
            }
            self.at += self.length(110, 230);
        }
        let end = self.at + 100.0;
        self.level.flag = self.at + 40.0;
        let last = AyazBox::new(self.ground, end, DEEP, 0.0);
        self.level.solid.push(last);
        self.level
    }

    /// Throws the dice: a whole number, both ends with it.
    fn between(&mut self, least: u64, most: u64) -> u64 {
        self.dice ^= self.dice << 13;
        self.dice ^= self.dice >> 7;
        self.dice ^= self.dice << 17;
        least + (self.dice >> 11) % (most - least + 1)
    }

    /// The same as a length.
    fn length(&mut self, least: u64, most: u64) -> f64 {
        self.between(least, most) as f64
    }

    /// The ground ends here and goes on so much farther.
    fn dig(&mut self, wide: f64) {
        let ground = AyazBox::new(self.ground, self.at, DEEP, 0.0);
        self.level.solid.push(ground);
        self.at += wide;
        self.ground = self.at;
    }

    /// A hole. The widest needs the long jump.
    fn hole(&mut self) {
        let wide = self.length(40, 115);
        self.dig(wide);
    }

    /// A hole, and over it something at which one strikes his head.
    fn sly_hole(&mut self) {
        let left = self.at + 14.0;
        let roof = AyazBox::new(left, left + 22.0, 58.0, 78.0);
        self.level.unseen.push(roof);
        self.dig(50.0);
    }

    /// Something that stands on the ground, so wide and so high.
    fn standing(&mut self, wide: f64, high: f64) -> AyazBox {
        let own = AyazBox::new(self.at, self.at + wide, 0.0, high);
        self.at += wide;
        own
    }

    /// One bush.
    fn bush(&mut self) {
        let own = self.standing(20.0, 16.0);
        self.level.bushes.push(own);
    }

    /// One bush, and behind it one that nobody sees until he is near.
    fn two_bushes(&mut self) {
        self.bush();
        self.at += self.length(80, 130);
        let own = self.standing(20.0, 16.0);
        self.level.sly.push(own);
    }

    /// A wall. The highest needs more than the short jump.
    fn wall(&mut self) {
        let high = self.length(28, 90);
        let own = self.standing(30.0, high);
        self.level.solid.push(own);
    }

    /// Somebody who walks to and fro.
    fn walker(&mut self) {
        let (way, speed) = (self.length(50, 120), self.length(40, 90));
        self.level
            .walkers
            .push(AyazWalker::new(self.at, way, speed));
        self.at += way + 18.0;
    }

    /// A way with a roof. Thorns hang from it, so only the short jump goes through here.
    fn low_way(&mut self) {
        let (left, right) = (self.at, self.at + 160.0);
        self.level
            .solid
            .push(AyazBox::new(left, right, 106.0, 126.0));
        let thorns = AyazBox::new(left + 10.0, right - 10.0, 94.0, 106.0);
        self.level.bushes.push(thorns);
        self.at += 70.0;
        self.bush();
        self.at = right;
    }
}
