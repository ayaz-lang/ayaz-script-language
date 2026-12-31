//! A player with closed eyes. The game here knows the level, and the scripts in `src` play it. They
//! never see it: they feel only where they are, and hear where they stumbled.
//!
//! Read it from `main` on, then `ayaz_game.rs`, and then `ayaz_player.rs`, where the two meet.

/// Makes a level out of a number.
mod ayaz_builder;
/// Stands at the door for the browser.
mod ayaz_door;
/// One game, try after try.
mod ayaz_game;
/// The level.
mod ayaz_level;
/// What the player has written down.
mod ayaz_plan;
/// Between the game and the scripts.
mod ayaz_player;
/// All tries, for whoever watches.
mod ayaz_record;
/// The body of the player.
mod ayaz_runner;

use ayaz_door::AyazDoor;
use ayaz_game::AyazGame;
use ayaz_host::{AyazJson, AyazScreen};
use ayaz_level::AyazLevel;
use ayaz_record::{AyazEnd, AyazTry};
use ayaz_runtime::AyazRefusal;
use std::process::ExitCode;

/// The page on which one watches. A recording comes into it at this place.
const PAGE: &str = include_str!("page/blind.html");
/// The place.
const HERE: &str = "/* the recording */ null";

/// Begins here. Without anything behind it, one watches him in the browser while he tries. With
/// `--record 1` he plays that level to its end at once, and the page with it is written down.
fn main() -> ExitCode {
    let said: Vec<_> = std::env::args().skip(1).collect();
    let is_done = match said.first().map(String::as_str) {
        None => AyazDoor::open(PAGE),
        Some("--record") => {
            let number = said.get(1).and_then(|own| own.parse().ok());
            record(number.unwrap_or(AyazLevel::FIRST))
        }
        Some(_) => Err(AyazRefusal("Say nothing, or: --record 1".to_string())),
    };
    if let Err(AyazRefusal(why)) = is_done {
        AyazScreen::warn(&why);
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// Plays a level to its end, says how it went, and writes down the page.
fn record(number: u32) -> Result<(), AyazRefusal> {
    let mut game = AyazGame::new(number)?;
    let (mut tries, mut farthest) = (Vec::new(), 0.0);
    while let Some(own) = game.next()? {
        tries.push(own.written());
        // Only the tries in which he came farther than ever before.
        if own.place > farthest || own.end == AyazEnd::Won {
            farthest = own.place;
            tell(tries.len(), &own);
        }
    }
    let all = ayaz_record::beginning(&game.level).with("tries", AyazJson::list(tries));
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("watch.html");
    let page = PAGE.replace(HERE, &all.to_string());
    std::fs::write(&file, page).map_err(|why| AyazRefusal(why.to_string()))?;
    AyazScreen::write(&format!("\nWatch it in your browser: {}", file.display()));
    Ok(())
}

/// Says in a line how a try went.
fn tell(number: usize, own: &AyazTry) {
    let end = match own.end {
        AyazEnd::Fell => "fell into a hole",
        AyazEnd::Stuck => "got stuck",
        AyazEnd::GaveUp => "stood before a wall",
        AyazEnd::Won => "stands at the flag",
        AyazEnd::Lost => "does not know what else to try",
    };
    let (place, seconds) = (own.place, own.seconds);
    AyazScreen::write(&format!(
        "try {number:>4}  {place:>6.0}  after {seconds:>4.1} seconds  {end}"
    ));
}
