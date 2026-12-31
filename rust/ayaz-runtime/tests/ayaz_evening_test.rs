//! The story of `samples/evening`, told to its end. The host needs its time to open the gate, to
//! walk and to drink, and all of that happens here in one moment: only the clock knows of it.

#[path = "shared/ayaz_house.rs"]
mod ayaz_house;

use ayaz_house::{AyazDiary, does, house, seconds};
use ayaz_lexer::AyazNumber;
use ayaz_runtime::{AyazRefusal, AyazRuntime, AyazTicket, AyazWork};
use std::sync::{Arc, Mutex};

/// The scripts of the evening.
const HOME: &str = include_str!("../../../samples/evening/src/evening/home/Evening.ayaz");
/// Who there is.
const WORLD: &str = include_str!("../../../samples/evening/src/evening/world/World.ayaz");
/// Where the types are at home, and where the things are.
const PLACES: (&str, &str) = ("@evening.@world", "@evening.@home");

/// What the host has begun: whose work it is, and which.
type AyazBegun = Arc<Mutex<Vec<(String, String, AyazTicket)>>>;

/// The host, as small as it can be.
fn host(runtime: &mut AyazRuntime, diary: &AyazDiary) -> Result<AyazBegun, AyazRefusal> {
    let begun = AyazBegun::default();
    does(runtime, diary, PLACES.0, &["Guard.say", "Guard.count"])?;
    for function in ["Place.open", "Walker.walk_to", "Horse.drink"] {
        let begun = begun.clone();
        runtime.at(PLACES.0).on(function, move |_, order| {
            let own = (function.to_string(), order.owner().to_string(), order.ticket);
            begun
                .lock()
                .map(|mut begun| begun.push(own))
                .map_or(AyazWork::NotDone, |()| AyazWork::Later)
        })?;
    }
    let own = diary.clone();
    runtime.at(PLACES.0).on("Animal.eat", move |runtime, order| {
        let much = order.given.last().map(|own| own.number()).unwrap_or(0.into());
        own.write(format!("{} eats {}", order.owner(), much.rounded(2)));
        let is_told = runtime.at(PLACES.1).set_number("horse.hunger()", 0.into());
        is_told.map_or(AyazWork::NotDone, |()| AyazWork::Done)
    })?;
    let own = diary.clone();
    runtime.at(PLACES.0).on("Place.close", move |runtime, order| {
        own.write(format!("{} closes", order.owner()));
        let is_told = runtime.at(PLACES.1).set("gate.is_open()", false);
        is_told.map_or(AyazWork::NotDone, |()| AyazWork::Done)
    })?;
    Ok(begun)
}

/// Whoever walks arrives, the gate opens, and the horse drinks.
fn go_on(runtime: &mut AyazRuntime, begun: &AyazBegun) -> Result<(), AyazRefusal> {
    let all = begun.lock().map(|mut begun| std::mem::take(&mut *begun)).unwrap_or_default();
    for (function, who, ticket) in all {
        runtime.finish(ticket, AyazWork::Done);
        match function.as_str() {
            "Place.open" => runtime.at(PLACES.1).set("gate.is_open()", true)?,
            "Horse.drink" => {
                runtime.tell(ticket, "bent")?;
                runtime.tell(ticket, "drank")?;
            }
            _ => {
                // First he hears that he has walked, and then that he is there.
                runtime.advance(seconds(0))?;
                runtime.at(PLACES.1).fire(&format!("{who}.arrived"))?;
            }
        }
    }
    Ok(())
}

#[test]
fn the_evening_is_told_to_its_end() -> Result<(), AyazRefusal> {
    let pages = [("evening/home/Evening.ayaz", HOME), ("evening/world/World.ayaz", WORLD)];
    let (mut runtime, diary) = house(&pages);
    let begun = host(&mut runtime, &diary)?;
    let mut home = runtime.at(PLACES.1);
    home.set_things("gate.guard()", &["old_guard", "young_guard"])?;
    home.set("old_guard.is_awake()", true)?;
    home.set("young_guard.is_awake()", true)?;
    home.set("sky.is_night()", true)?;
    home.set("gate.is_open()", false)?;
    home.set_number("horse.hunger()", AyazNumber::from(30))?;
    runtime.start()?;
    runtime.at(PLACES.1).fire("gate.knocked")?;
    for _ in 0..12 {
        runtime.advance(seconds(1))?;
        go_on(&mut runtime, &begun)?;
    }
    let told = diary.take();
    let wanted = include_str!("evening.txt");
    assert_eq!(told, wanted.lines().collect::<Vec<_>>(), "{}", told.join("\n"));
    Ok(())
}
