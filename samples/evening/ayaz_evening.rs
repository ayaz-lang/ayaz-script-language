//! The game around the scripts, as small as it can be. It opens the gate, walks and drinks, and
//! takes its time for it. When that happens, it does not know; the scripts say it.
//!
//! Read it from `main` on.

use ayaz_host::{AyazHeard, AyazHearing, AyazKeyboard, AyazProgram, AyazScreen, AyazSession};
use ayaz_runtime::{AyazOrder, AyazRefusal, AyazRuntime, AyazWork};
use std::path::Path;
use std::process::ExitCode;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

/// Here stands what there can be, and what one can say to it: `Place.open`.
const WORLD: &str = "@evening.@world";
/// Here is everybody at home: `gate`, `horse`.
const HOME: &str = "@evening.@home";
/// So long one picture of a game lasts.
const PICTURE: Duration = Duration::from_millis(10);

/// What only the game knows. The scripts see of it what stands in the notebook, and nothing else.
struct AyazEvening {
    /// Whether ice is on the gate. Then it does not open.
    is_frozen: bool,
    /// How hungry the horse is.
    hunger: f64,
}

/// The same game, for everybody who does something in it.
#[derive(Clone)]
struct AyazGame(Arc<Mutex<AyazEvening>>);

impl AyazGame {
    /// Takes it into the hand. Another one waits as long as somebody holds it.
    fn take(&self) -> MutexGuard<'_, AyazEvening> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Begins here.
fn main() -> ExitCode {
    let program = match AyazProgram::read(Path::new(env!("CARGO_MANIFEST_DIR"))) {
        Ok(program) => program,
        Err(why) => {
            AyazScreen::warn(&why.text());
            return ExitCode::FAILURE;
        }
    };
    // In VS Code F5 starts this program, and says where the drawing listens.
    let said: Vec<_> = std::env::args().skip(1).collect();
    let draw = said.iter().skip_while(|own| *own != "--draw").nth(1);
    let session = AyazSession::new(program, AyazHearing::new(), draw.map(String::as_str), None);
    match play(session) {
        Ok(()) => ExitCode::SUCCESS,
        Err(AyazRefusal(why)) => {
            AyazScreen::warn(&why);
            ExitCode::FAILURE
        }
    }
}

/// The whole game: what it can do, what is so at the beginning, and then picture after picture.
fn play(mut session: AyazSession) -> Result<(), AyazRefusal> {
    let game = AyazGame(Arc::new(Mutex::new(AyazEvening {
        is_frozen: false,
        hunger: 30.0,
    })));
    do_what_takes_a_while(&mut session.runtime, &game)?;
    do_what_is_quick(&mut session.runtime, &game)?;
    session.write_news();
    write_first_page(&mut session.runtime, &game)?;
    AyazScreen::write(
        "Write what happens. 'not' takes it back, an empty line ends. For a start:\n   \
         sky.is_night()\n   gate.knocked\n",
    );
    session.begin()?;
    AyazKeyboard::listen(session.hearing.way_in());
    while !session.runtime.is_stopped() {
        // The time passes here, and the scripts go on.
        match session.next(PICTURE)? {
            None => {}
            Some(AyazHeard::End) => break,
            Some(AyazHeard::Written(line)) => {
                game.hear(&line);
                session.say(&line);
            }
            Some(heard) => {
                if let AyazHeard::Said(line) = &heard {
                    game.hear(line);
                }
                session.hear(&heard);
            }
        }
        session.follow()?;
        // Here a real game would draw its picture.
    }
    // Whoever goes away in the middle still finds the gate closed: the scripts do their `finally`.
    session.runtime.stop();
    Ok(())
}

/// What takes a while goes on beside the game, in a thread of its own, and nobody has to stand
/// still for it. The runtime belongs to one at a time; so what is said at the end waits in its post
/// for the next picture.
fn takes(
    seconds: f64,
    runtime: &AyazRuntime,
    order: &AyazOrder,
    then: impl FnOnce(&mut AyazRuntime) -> AyazWork + Send + 'static,
) -> AyazWork {
    let (post, ticket) = (runtime.post(), order.ticket);
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs_f64(seconds));
        post.later(move |runtime| {
            let work = then(runtime);
            runtime.finish(ticket, work);
        });
    });
    AyazWork::Later
}

/// The gate, the ways and the water.
fn do_what_takes_a_while(runtime: &mut AyazRuntime, game: &AyazGame) -> Result<(), AyazRefusal> {
    let mut world = runtime.at(WORLD);
    let own = game.clone();
    world.on("Place.open", move |runtime, order| {
        let (gate, own) = (order.owner().to_string(), own.clone());
        AyazScreen::line(runtime.now(), &format!("{gate} moves ..."));
        takes(1.5, runtime, order, move |runtime| {
            if own.take().is_frozen {
                return AyazWork::NotDone;
            }
            runtime
                .at(HOME)
                .set(&format!("{gate}.is_open()"), true)
                .into()
        })
    })?;
    world.on("Walker.walk_to", |runtime, order| {
        let (who, target) = (order.owner().to_string(), name(order));
        AyazScreen::line(runtime.now(), &format!("{who} walks to {target}."));
        takes(2.0, runtime, order, move |runtime| {
            runtime.at(HOME).fire(&format!("{who}.arrived")).into()
        })
    })?;
    // It tells of something on its way. The end is not the last of these, but when it is finished.
    world.on("Horse.drink", |runtime, order| {
        if let Err(AyazRefusal(why)) = runtime.tell(order.ticket, "bent") {
            return AyazWork::Broken(why);
        }
        let own = order.clone();
        let _ = takes(2.0, runtime, order, move |runtime| {
            match runtime.tell(own.ticket, "drank") {
                Ok(()) => takes(1.0, runtime, &own, |_| AyazWork::Done),
                Err(AyazRefusal(why)) => AyazWork::Broken(why),
            }
        });
        AyazWork::Later
    })
}

/// What is done at once.
fn do_what_is_quick(runtime: &mut AyazRuntime, game: &AyazGame) -> Result<(), AyazRefusal> {
    let mut world = runtime.at(WORLD);
    world.on("Place.close", |runtime, order| {
        AyazScreen::line(runtime.now(), &format!("{} closes.", order.owner()));
        runtime
            .at(HOME)
            .set(&format!("{}.is_open()", order.owner()), false)
            .into()
    })?;
    let own = game.clone();
    world.on("Animal.eat", move |runtime, order| {
        let much = order
            .given
            .get(1)
            .map(|own| own.number())
            .unwrap_or_default();
        AyazScreen::line(
            runtime.now(),
            &format!("{} eats {} of the hay.", order.owner(), much.rounded(2)),
        );
        let left = own.feed(much.to_float());
        runtime
            .at(HOME)
            .set_float(&format!("{}.hunger()", order.owner()), left)
            .into()
    })?;
    do_what_guards_do(runtime)
}

/// They only talk, and count the posts of the fence.
fn do_what_guards_do(runtime: &mut AyazRuntime) -> Result<(), AyazRefusal> {
    let mut world = runtime.at(WORLD);
    world.on("Guard.say", |runtime, order| {
        let text = order
            .given
            .get(1)
            .and_then(|own| own.text())
            .unwrap_or_default();
        AyazScreen::says(runtime.now(), order.owner(), text);
        AyazWork::Done
    })?;
    world.on("Guard.count", |runtime, order| {
        let many = order
            .given
            .get(1)
            .map(|own| own.number())
            .unwrap_or_default();
        let text = format!("{} counts {} posts.", order.owner(), many.rounded(2));
        AyazScreen::line(runtime.now(), &text);
        AyazWork::Done
    })
}

/// The first page of the notebook. What nobody writes, nobody knows, and a script that needs it
/// fails.
fn write_first_page(runtime: &mut AyazRuntime, game: &AyazGame) -> Result<(), AyazRefusal> {
    // These count for all of them, as long as one has no line of his own.
    let mut world = runtime.at(WORLD);
    for question in [
        "Place.is_open()",
        "Place.is_frozen()",
        "Guard.is_awake()",
        "Sky.is_night()",
    ] {
        world.set(question, false)?;
    }
    let hunger = game.take().hunger;
    let mut home = runtime.at(HOME);
    home.set_things("gate.guard()", &["old_guard", "young_guard"])?;
    home.set("old_guard.is_awake()", true)?;
    home.set_float("horse.hunger()", hunger)
}

impl AyazGame {
    /// The horse gets so much hay. It comes back how hungry it still is.
    fn feed(&self, much: f64) -> f64 {
        let mut game = self.take();
        game.hunger = (game.hunger - much * 10.0).max(0.0);
        game.hunger
    }

    /// The ice and the hunger are put there by hand, on the keyboard or in the drawing. The game
    /// has to know of it too.
    fn hear(&self, line: &str) {
        if line.ends_with("gate.is_frozen()") {
            self.take().is_frozen = !line.starts_with("not ");
        }
        if let Some(Ok(hunger)) = line.strip_prefix("horse.hunger() ").map(str::parse) {
            self.take().hunger = hunger;
        }
    }
}

/// How the second one is called whom an order speaks of.
fn name(order: &AyazOrder) -> String {
    order
        .given
        .get(1)
        .map(|own| own.name.clone())
        .unwrap_or_default()
}
