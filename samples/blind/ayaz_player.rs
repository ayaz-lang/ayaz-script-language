//! Between the game and the scripts. What the scripts feel is written here, and what they do comes
//! out here. Whoever wants to know whether the player really is blind has to read only this file:
//! he is told his place, his height, and where he stumbled.

use crate::ayaz_level::AyazLevel;
use crate::ayaz_plan::AyazPlan;
use crate::ayaz_runner::AyazRunner;
use ayaz_host::AyazProgram;
use ayaz_runtime::{AyazHome, AyazMark, AyazNews, AyazOrder, AyazRefusal, AyazRuntime, AyazWork};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

/// Here stands what there is, and what one can say to it.
const BODY: &str = "@blind.@body";
/// Here the player is at home.
const HOME: &str = "@blind.@player";

/// A line that a script has reached, for whoever wants to watch the code while it runs.
pub struct AyazSeen {
    /// When, in seconds of this try. When he thinks about it afterwards, there is no such time.
    pub seconds: Option<f64>,
    /// The number of the run.
    pub run: u64,
    /// The line, or nothing when the script is over.
    pub line: Option<usize>,
}

/// What the game and the commands of the scripts have in common.
pub struct AyazScene {
    /// The one who runs.
    pub runner: AyazRunner,
    /// What he has written down.
    pub plan: AyazPlan,
    /// Whether he wants to begin again.
    pub gives_up: bool,
    /// Where he has pressed in this try.
    pub presses: Vec<f64>,
    /// What went on in the scripts during this try.
    pub thoughts: Vec<String>,
    /// Every line that they reached in this try.
    pub seen: Vec<AyazSeen>,
    /// Whether the try is over, and he thinks about it.
    pub thinks: bool,
}

/// The scripts, and all they are connected with.
pub struct AyazPlayer {
    /// The scripts.
    runtime: AyazRuntime,
    /// What both have in common.
    scene: Arc<Mutex<AyazScene>>,
}

impl AyazPlayer {
    /// Ties the scripts on, and lets them begin.
    pub fn new(program: AyazProgram, level: Arc<AyazLevel>) -> Result<Self, AyazRefusal> {
        let scene = Arc::new(Mutex::new(AyazScene {
            runner: AyazRunner::new(level),
            plan: AyazPlan::default(),
            gives_up: false,
            presses: Vec::new(),
            thoughts: Vec::new(),
            seen: Vec::new(),
            thinks: false,
        }));
        let runtime = AyazRuntime::new(program.model.into(), program.words);
        let mut own = Self { runtime, scene };
        own.listen();
        own.watch();
        own.tie_the_body()?;
        own.tie_the_notebook()?;
        own.tie_the_plan()?;
        own.feel()?;
        AyazPlan::default().tell(&mut own.runtime.at(HOME))?;
        own.runtime.start()?;
        own.runtime.at(HOME).fire("game.began")?;
        Ok(own)
    }

    /// Takes what both have in common into the hand.
    pub fn scene(&self) -> MutexGuard<'_, AyazScene> {
        take(&self.scene)
    }

    /// So much time passes for the scripts.
    pub fn go_on(&mut self, seconds: f64) -> Result<(), AyazRefusal> {
        self.runtime.advance(Duration::from_secs_f64(seconds))
    }

    /// He feels where he is.
    pub fn feel(&mut self) -> Result<(), AyazRefusal> {
        let (place, height) = {
            let scene = take(&self.scene);
            (scene.runner.place, scene.runner.height)
        };
        let mut home = self.runtime.at(HOME);
        home.set_float("hero.place()", place)?;
        home.set_float("hero.height()", height)
    }

    /// He is told that he has stumbled, and where. Whether he fell or got stuck, nobody says. By
    /// now he stands at the beginning again.
    pub fn stumble(&mut self, place: f64) -> Result<(), AyazRefusal> {
        let mut home = self.runtime.at(HOME);
        home.set_float("hero.stumble_place()", place)?;
        home.fire("hero.stumbled")
    }

    /// He is told that he stands at the flag, and the scripts are over.
    pub fn win(&mut self) -> Result<(), AyazRefusal> {
        self.runtime.at(HOME).fire("game.won")?;
        self.runtime.stop();
        Ok(())
    }

    /// Whoever watches wants to know what goes on in him.
    fn listen(&mut self) {
        let scene = self.scene.clone();
        self.runtime.listen(move |_, news| {
            let thought = match news {
                AyazNews::Ended {
                    script,
                    about: None,
                    result,
                    ..
                } => format!("[{script} {}]", format!("{result:?}").to_lowercase()),
                AyazNews::Ended { .. } => return,
                AyazNews::Missed(why) | AyazNews::Late(why) => why.clone(),
            };
            take(&scene).thoughts.push(thought);
        });
    }

    /// Whoever watches also wants to see the lines while they run.
    fn watch(&mut self) {
        let scene = self.scene.clone();
        self.runtime.watch(move |step| {
            let line = match step.mark {
                AyazMark::Reached => Some(step.line),
                AyazMark::Ended => None,
                _ => return,
            };
            let mut scene = take(&scene);
            let seconds = (!scene.thinks).then(|| scene.runner.seconds());
            let run = step.run;
            scene.seen.push(AyazSeen { seconds, run, line });
        });
    }

    /// The button, and beginning again.
    fn tie_the_body(&mut self) -> Result<(), AyazRefusal> {
        self.on("Button.press", |scene, _| {
            let place = scene.runner.place;
            scene.presses.push(place);
            scene.runner.press();
            Some(())
        })?;
        self.on("Button.release", |scene, _| {
            scene.runner.release();
            Some(())
        })?;
        self.on("Hero.give_up", |scene, _| {
            scene.gives_up = true;
            Some(())
        })
    }

    /// What he finds out about himself.
    fn tie_the_notebook(&mut self) -> Result<(), AyazRefusal> {
        for (command, question) in [
            ("Notebook.keep_place", "notebook.last_place()"),
            ("Notebook.keep_take_off", "notebook.take_off()"),
            ("Notebook.keep_first", "notebook.first_height()"),
            ("Notebook.keep_second", "notebook.second_height()"),
            ("Notebook.keep_third", "notebook.third_height()"),
        ] {
            self.runtime.at(BODY).on(command, move |runtime, order| {
                let [own] = numbers(order)[..] else {
                    return AyazWork::NotDone;
                };
                runtime.at(HOME).set_float(question, own).into()
            })?;
        }
        self.on("Notebook.keep_pull", |scene, given| {
            scene.plan.pull = Some(*given.first()?);
            Some(())
        })?;
        self.on("Notebook.keep_reach", |scene, given| {
            let [strength, reach] = given else {
                return None;
            };
            scene.plan.reaches.push((*strength, *reach));
            Some(())
        })
    }

    /// What he wants to do in the next try.
    fn tie_the_plan(&mut self) -> Result<(), AyazRefusal> {
        self.on("Plan.add", |scene, given| {
            scene.plan.add(*given.first()?);
            Some(())
        })?;
        self.on("Plan.choose", |scene, given| {
            let [lead, strength] = given else {
                return None;
            };
            scene.plan.choose(*lead, *strength)
        })?;
        self.on("Plan.press_at", |scene, given| {
            scene.plan.press_at(*given.first()?)
        })?;
        self.on("Plan.forget_last", |scene, _| {
            scene.plan.jumps.pop().map(|_| ())
        })
    }

    /// Ties on one command. When it is done, the scripts can read what has become of the plan.
    fn on(
        &mut self,
        command: &str,
        work: impl Fn(&mut AyazScene, &[f64]) -> Option<()> + Send + Sync + 'static,
    ) -> Result<(), AyazRefusal> {
        let scene = self.scene.clone();
        let is_plan = command.starts_with("Plan.");
        let name = command.to_lowercase();
        self.runtime.at(BODY).on(command, move |runtime, order| {
            let given = numbers(order);
            let mut scene = take(&scene);
            if work(&mut scene, &given).is_none() {
                return AyazWork::NotDone;
            }
            if !is_plan {
                return AyazWork::Done;
            }
            let told: Vec<_> = given.iter().map(|own| format!("{own:.0}")).collect();
            scene.thoughts.push(format!("{name}({})", told.join(", ")));
            let plan = scene.plan.clone();
            drop(scene);
            let mut home: AyazHome = runtime.at(HOME);
            plan.tell(&mut home).into()
        })
    }
}

/// Takes it into the hand. Another one waits as long as somebody holds it.
fn take(scene: &Mutex<AyazScene>) -> MutexGuard<'_, AyazScene> {
    scene.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The numbers that stand in the parentheses of a command.
fn numbers(order: &AyazOrder) -> Vec<f64> {
    let given = order.given.iter().skip(1);
    given.map(|own| own.number().to_float()).collect()
}
