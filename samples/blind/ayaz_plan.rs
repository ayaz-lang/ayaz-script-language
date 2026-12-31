//! What the player has written down. A script forgets everything when it ends, so the game keeps it
//! for him. It only keeps: what is written here, and what follows from it, the scripts decide.

use ayaz_runtime::{AyazHome, AyazRefusal};

/// One jump of the plan.
#[derive(Debug, Clone, PartialEq)]
pub struct AyazPlanned {
    /// The place where he stumbled, and over which it shall carry him.
    pub target: f64,
    /// How many steps before it he presses.
    pub lead: f64,
    /// One is short, two is middle, three is long.
    pub strength: f64,
    /// Where he presses. As long as he has not decided, it is nowhere.
    pub place: Option<f64>,
}

/// All that he knows by now.
#[derive(Debug, Clone, Default)]
pub struct AyazPlan {
    /// The jumps, one after the other.
    pub jumps: Vec<AyazPlanned>,
    /// How far a jump goes: first how strong, then how far.
    pub reaches: Vec<(f64, f64)>,
    /// How strongly something pulls him down.
    pub pull: Option<f64>,
}

impl AyazPlan {
    /// One more jump, for a new place. He begins with the smallest.
    pub fn add(&mut self, target: f64) {
        self.jumps.push(AyazPlanned {
            target,
            lead: 1.0,
            strength: 1.0,
            place: None,
        });
    }

    /// The last jump, in another way.
    pub fn choose(&mut self, lead: f64, strength: f64) -> Option<()> {
        let last = self.jumps.last_mut()?;
        (last.lead, last.strength) = (lead, strength);
        Some(())
    }

    /// Where he presses for the last jump.
    pub fn press_at(&mut self, place: f64) -> Option<()> {
        self.jumps.last_mut()?.place = Some(place);
        Some(())
    }

    /// Writes it where the scripts can read it.
    pub fn tell(&self, home: &mut AyazHome) -> Result<(), AyazRefusal> {
        let decided = self.jumps.iter().enumerate();
        let decided =
            decided.filter_map(|(at, own)| Some((format!("jump_{}", at + 1), own.place?, own)));
        let decided: Vec<_> = decided.collect();
        let names: Vec<_> = decided.iter().map(|(name, ..)| name.as_str()).collect();
        home.set_things("plan.jump()", &names)?;
        for (name, place, own) in &decided {
            home.set_float(&format!("{name}.place()"), *place)?;
            home.set_float(&format!("{name}.strength()"), own.strength)?;
        }
        home.set_float("plan.count()", names.len() as f64)?;
        if let Some(last) = self.jumps.last() {
            home.set_float("plan.target()", last.target)?;
            home.set_float("plan.lead()", last.lead)?;
            home.set_float("plan.strength()", last.strength)?;
            let mut reaches = self.reaches.iter();
            if let Some((_, reach)) = reaches.find(|(strength, _)| *strength == last.strength) {
                home.set_float("plan.reach()", *reach)?;
            }
        }
        Ok(())
    }
}
