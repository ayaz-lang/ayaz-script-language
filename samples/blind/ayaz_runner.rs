//! The body of the player, and what the level does to it. How strongly he jumps and how fast he
//! falls stands here and nowhere else; the scripts have to find it out.

use crate::ayaz_level::{AyazBox, AyazLevel};
use std::sync::Arc;

/// So long one picture of the game lasts, in seconds.
pub const PICTURE: f64 = 0.01;
/// How fast he runs. On the ground and in the air it is the same.
const SPEED: f64 = 150.0;
/// How fast he goes up as long as the button is held.
const LIFT: f64 = 360.0;
/// For so many pictures it helps to hold the button. After that he falls all the same.
const LONGEST: u32 = 30;
/// What pulls him down.
const PULL: f64 = 1400.0;
/// He himself, at the beginning.
const BODY: AyazBox = AyazBox::new(0.0, 14.0, 0.0, 18.0);
/// Whoever falls so deep does not climb out again.
const LOST: f64 = -100.0;

/// How a picture ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AyazFate {
    /// He runs on.
    Runs,
    /// He has fallen into a hole.
    Falls,
    /// He hangs in a bush, or has run into somebody.
    GetsStuck,
    /// He stands at the flag.
    Wins,
}

/// The player in one try.
pub struct AyazRunner {
    /// The level in which he runs.
    level: Arc<AyazLevel>,
    /// How far he has come.
    pub place: f64,
    /// How high he is.
    pub height: f64,
    /// How fast he goes up, or down.
    rise: f64,
    /// Whether something is under his feet.
    stands: bool,
    /// For how many pictures more the held button lifts him.
    lift_left: u32,
    /// Which of the unseen boxes he has struck.
    found: Vec<bool>,
    /// How many pictures this try has.
    pub pictures: u32,
}

impl AyazRunner {
    /// At the beginning of a try.
    pub fn new(level: Arc<AyazLevel>) -> Self {
        Self {
            found: vec![false; level.unseen.len()],
            level,
            place: 0.0,
            height: 0.0,
            rise: 0.0,
            stands: true,
            lift_left: 0,
            pictures: 0,
        }
    }

    /// How long this try lasts by now.
    pub fn seconds(&self) -> f64 {
        f64::from(self.pictures) * PICTURE
    }

    /// The button is pressed. In the air that does nothing.
    pub fn press(&mut self) {
        if self.stands {
            self.lift_left = LONGEST;
        }
    }

    /// The button is let go.
    pub fn release(&mut self) {
        self.lift_left = 0;
    }

    /// One picture more.
    pub fn go_on(&mut self) -> AyazFate {
        self.pictures += 1;
        if self.lift_left > 0 {
            self.lift_left -= 1;
            self.rise = LIFT;
        } else {
            self.rise -= PULL * PICTURE;
        }
        self.move_up();
        self.move_right();
        self.fate()
    }

    /// Where he is now.
    fn body(&self) -> AyazBox {
        BODY.moved(self.place, self.height)
    }

    /// Up or down, until something is in the way.
    fn move_up(&mut self) {
        let before = self.body();
        self.height += self.rise * PICTURE;
        self.stands = false;
        for (found, own) in self.found.iter_mut().zip(&self.level.unseen) {
            // It is there only for a head from below.
            let is_struck = before.top <= own.bottom;
            *found |= is_struck && BODY.moved(self.place, self.height).meets(own);
        }
        let in_the_way = self.solid().find(|own| self.body().meets(own));
        if let Some(own) = in_the_way {
            self.stands = self.rise < 0.0;
            self.height = if self.stands {
                own.top
            } else {
                own.bottom - BODY.top
            };
            self.rise = 0.0;
            self.lift_left = 0;
        }
    }

    /// To the right, unless he stands before a wall.
    fn move_right(&mut self) {
        let next = BODY.moved(self.place + SPEED * PICTURE, self.height);
        if !self.solid().any(|own| next.meets(&own)) {
            self.place += SPEED * PICTURE;
        }
    }

    /// All through which he cannot go.
    fn solid(&self) -> impl Iterator<Item = AyazBox> + '_ {
        let found = self.found.iter().zip(&self.level.unseen);
        let found = found.filter_map(|(is_found, own)| is_found.then_some(own));
        self.level.solid.iter().chain(found).copied()
    }

    /// How it stands with him.
    fn fate(&self) -> AyazFate {
        let body = self.body();
        let mut bushes = self.level.bushes.iter().chain(&self.level.sly);
        let mut walkers = self.level.walkers.iter().map(|own| own.at(self.seconds()));
        let is_stuck = bushes.any(|own| own.meets(&body)) || walkers.any(|own| own.meets(&body));
        if self.height < LOST {
            AyazFate::Falls
        } else if is_stuck {
            AyazFate::GetsStuck
        } else if self.place >= self.level.flag {
            AyazFate::Wins
        } else {
            AyazFate::Runs
        }
    }
}
