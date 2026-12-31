//! One game: a level, and the player in it, try after try. No try is played before somebody asks
//! for it, so nobody knows beforehand how many it will be.

use crate::ayaz_level::AyazLevel;
use crate::ayaz_player::AyazPlayer;
use crate::ayaz_record::{AyazEnd, AyazTry, EVERY};
use crate::ayaz_runner::{AyazFate, AyazRunner, PICTURE};
use ayaz_host::AyazProgram;
use ayaz_runtime::AyazRefusal;
use std::path::Path;
use std::sync::Arc;

/// A game that goes on.
pub struct AyazGame {
    /// Where he runs.
    pub level: Arc<AyazLevel>,
    /// Who runs.
    player: AyazPlayer,
    /// Whether he stands at the flag, or does not know what else to try.
    is_over: bool,
}

impl AyazGame {
    /// A new game. The scripts are read anew, so whoever has changed them sees it at once.
    pub fn new(number: u32) -> Result<Self, AyazRefusal> {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR"));
        let program = AyazProgram::read(folder).map_err(|why| AyazRefusal(why.text()))?;
        let level = Arc::new(AyazLevel::new(number));
        let player = AyazPlayer::new(program, level.clone())?;
        Ok(Self {
            level,
            player,
            is_over: false,
        })
    }

    /// The next try, or nothing when the game is over.
    pub fn next(&mut self) -> Result<Option<AyazTry>, AyazRefusal> {
        if self.is_over {
            return Ok(None);
        }
        let mut own = self.run()?;
        if own.end == AyazEnd::Won {
            self.player.win()?;
        } else {
            self.begin_again(own.place)?;
        }
        let mut scene = self.player.scene();
        own.plan = scene.plan.clone();
        own.thoughts = std::mem::take(&mut scene.thoughts);
        own.seen = std::mem::take(&mut scene.seen);
        scene.thinks = false;
        // After he has stumbled he always has a plan, unless nothing is left that he could try.
        if own.end != AyazEnd::Won && own.plan.jumps.is_empty() {
            own.end = AyazEnd::Lost;
        }
        self.is_over = matches!(own.end, AyazEnd::Won | AyazEnd::Lost);
        Ok(Some(own))
    }

    /// First he feels that he stands at the beginning, and then he hears why.
    fn begin_again(&mut self, place: f64) -> Result<(), AyazRefusal> {
        {
            let mut scene = self.player.scene();
            scene.runner = AyazRunner::new(self.level.clone());
            scene.thinks = true;
        }
        self.player.feel()?;
        self.player.go_on(0.0)?;
        self.player.stumble(place)
    }

    /// Picture after picture, until the try is over.
    fn run(&mut self) -> Result<AyazTry, AyazRefusal> {
        let player = &mut self.player;
        let mut path = vec![(0.0, 0.0)];
        loop {
            let fate = {
                let mut scene = player.scene();
                let fate = scene.runner.go_on();
                if scene.runner.pictures.is_multiple_of(EVERY) || fate != AyazFate::Runs {
                    path.push((scene.runner.place, scene.runner.height));
                }
                fate
            };
            if fate == AyazFate::Runs {
                player.feel()?;
                player.go_on(PICTURE)?;
            }
            let mut scene = player.scene();
            let gives_up = std::mem::take(&mut scene.gives_up);
            let end = match fate {
                AyazFate::Falls => AyazEnd::Fell,
                AyazFate::GetsStuck => AyazEnd::Stuck,
                AyazFate::Wins => AyazEnd::Won,
                AyazFate::Runs if gives_up => AyazEnd::GaveUp,
                AyazFate::Runs => continue,
            };
            return Ok(AyazTry::new(end, path, &mut scene));
        }
    }
}
