# The host

For whoever writes the program around the scripts. The words are explained in the [glossary](glossary.md), and [Start](start.md) builds a small host step by step.

A script tells the story, and the host does the work. The host does three things:

| The host | In Rust | In a page |
|---|---|---|
| does the commands | `runtime.at("@castle.@town").on("Place.open", ...)` | `world.on('Place.open', ...)` |
| tells the answers | `runtime.at("@castle.@town").set_float("gate.guests()", 4.0)` | `world.set('gate.guests()', 4)` |
| tells of the events | `runtime.at("@castle.@town").fire("gate.entered")` | `world.fire('gate.entered')` |

**It says where it stands.** A short name such as `gate` means the one that lies in this package, and nobody else. Somebody may bring a `gate` of his own tomorrow, and the program goes on working. For somebody else's one writes the whole address: `@castle.@forest.gate.entered`.

## A program in Rust

This one is whole. It needs the packages `ayaz-host` and `ayaz-runtime`; the first one brings the files, the clock and the drawing, the second one is the engine.

```rust,no_run
use ayaz_host::{AyazHearing, AyazProgram, AyazScreen, AyazSession};
use ayaz_runtime::{AyazRefusal, AyazWork};
use std::path::Path;
use std::time::Duration;

fn play(program: AyazProgram) -> Result<(), AyazRefusal> {
    let mut session = AyazSession::new(program, AyazHearing::new(), None, None);
    let runtime = &mut session.runtime;

    // Done at once. `owner` is whose function it is.
    runtime.at("@castle.@town").on("Place.close", |_, order| {
        AyazScreen::write(&format!("{} closes.", order.owner()));
        AyazWork::Done
    })?;
    // This one takes a while, and nobody has to stand still for it.
    runtime.at("@castle.@town").on("Place.open", |runtime, order| {
        let (post, ticket, gate) = (runtime.post(), order.ticket, order.owner().to_string());
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(1));
            post.later(move |runtime| {
                let said = runtime.at("@castle.@town").set(&format!("{gate}.is_open()"), true);
                runtime.finish(ticket, said.into());
            });
        });
        AyazWork::Later
    })?;

    // The first page of the notebook.
    let mut town = runtime.at("@castle.@town");
    town.set("Place.is_open()", false)?; // for all of them, until one has a line of his own
    town.set_float("gate.guests()", 4.0)?;
    town.set_things("gate.guards()", &["wolf_17", "wolf_18"])?; // the names of the game, without a `def`

    session.begin()?; // it refuses when a function has nobody who does it
    session.runtime.at("@castle.@town").fire("gate.knocked")?;
    while !session.runtime.is_stopped() {
        session.next(Duration::from_millis(16))?; // the time passes, and the scripts go on
        session.follow()?;
        // Here the game draws its picture.
    }
    Ok(())
}

fn main() {
    match AyazProgram::read(Path::new("my_game")) {
        Ok(program) => if let Err(why) = play(program) { AyazScreen::warn(&why.0) },
        Err(why) => AyazScreen::warn(&why.text()),
    }
}
```

[The evening](../samples/evening/ayaz_evening.rs) is a whole game like this one. It also hears the keyboard and the drawing.

Whoever has a clock and a window of his own needs no `AyazSession`: `AyazRuntime` alone knows neither files nor time, and `runtime.advance(...)` tells it how much time has passed.

- **Write the first page of the notebook before the beginning.** A question that nobody has answered has no answer, neither no nor zero, and a script that needs it is `failed`. One line may count for all things of a type, `set("Wolf.is_dead()", false)`, also for those that come later; what is said about one wolf goes before it. See [the notebook](notebook.md).
- **Tell what matters.** "He entered the gate", and not every step that he takes. A script that waits costs nothing: when something changes, only the measures and scripts that need it look again.
- **Tell an event only when it has really happened.** Ayaz believes the host.
- **How a command went** is said by `AyazWork`: `Done`, `NotDone` when the gate is stuck, `Broken` with a reason, or `Later` when it is still on its way. Then `finish` says how it went.
- **It may tell of something on its way:** `runtime.tell(order.ticket, "bent")`. The end is `finish`, and not the last of these.
- **A runtime belongs to one at a time.** Rust sees to it, so there is nothing to look after. Another thread has a post: `runtime.post()`. What it says there with `later` waits for the next picture, and is heard in the order in which it came.
- **The many things are said anew when they change.** One that nobody has any more is forgotten, and with it everything that was told about it. Until the host sets them there are none.
- A function is done once, where it is declared: `on("Living.make_sound", ...)`, also for a cat and a dog. `order.owner()` says who it is, and `order.given` holds the owner first and then the rest.
- **Whoever says something that means nothing gets an `AyazRefusal` back,** and it teaches. Nobody falls over.
- `session.write_news()` writes the news on the screen, in colours: a script that went well in a quiet green, `flawed` orange, `failed` red, and purple where an answer is missing. `AyazScreen::says`, `told`, `heard` and `line` write the rest. In a file there are no colours, and whoever sets `NO_COLOR` has none at all.
- `runtime.listen` is for whoever wants to do something else with the news. It tells how each script went and why, when somebody needs an answer that nobody has told, and when a time is over in the middle of a block.

## To watch and to draw

`runtime.watch` tells of every single step while a script goes: which run, which line and what happened there. As long as nobody watches it costs nothing. `AyazChart::all` gives each script as boxes, for whoever wants to draw it.

VS Code draws it already. When a `Cargo.toml` lies beside `src`, F5 starts that program and gives it `--draw <address>`; hand it to `AyazSession::new`, as the evening does, and the drawing opens. Whoever plays there says by hand what the host would say. So a game that others play never opens it.

He can also hold the scripts and go step by step. Then their time stands still, and what the host tells waits at the door; the host itself is never held, so a program that measures real time looks at `runtime.pace()`.

## A page in the browser

`ayaz serve <folder>` gives the folder `page`, which lies beside `src`, to the browser on this computer, and runs the scripts for it. The page does what they call, in JavaScript:

```html
<script src="ayaz.js"></script>
<script>
const world = new Ayaz('@evening.@home');                        // the page stands here: a short name means whoever lies here
const types = world.at('@evening.@world');                        // what one can say to them lies there
types.on('Place.open', async place => { await swing(place); });   // over when the Promise is; false: it was not done
types.on('Horse.drink', async (horse, call) => { call.tell('bent'); await drinks(horse); });
world.closed = why => { if (why) show(why); };                    // a mistake in a page of Ayaz comes here, too
types.set('Place.is_open()', false);                              // before 'open': the first page of the notebook
world.open().then(() => world.fire('gate.knocked'));
world.set('gate.is_open()');  world.set('horse.hunger()', 12);  world.set('gate.guard()', ['old_guard']);
</script>
```

`ayaz.js` comes from the command itself and needs no file. A name comes as text, a number and a time as numbers, in seconds. Every page that is opened has a world of its own and reads the scripts anew. A message there and back takes some milliseconds, more when the computer is busy; whoever plays music gives the commands a little early and says for when they are, as [show.js](https://github.com/ayaz-lang/ayaz-lang-project-cezeri/blob/main/page/show.js) does. It is for one's own computer: nothing else can reach it. [ayaz.js](../rust/ayaz-command/page/ayaz.js) is short, and says the rest.

One runtime for each player: then everything a script reads belongs to him, from its first line to its last. A script can do nothing but the functions the host gave it.
