//! A `trigger` that listens to many, and hands one of them over. The pages in `docs/rules` show the
//! plain cases; here stand the edges.

#[path = "shared/ayaz_forest.rs"]
mod ayaz_forest;
#[path = "shared/ayaz_house.rs"]
mod ayaz_house;

use ayaz_forest::{HOME, forest, script, who};
use ayaz_house::{does, seconds};
use ayaz_lexer::AyazNumber;
use ayaz_runtime::{AyazAsked, AyazRefusal};

/// A `trigger` for what happens to one of the wolves of the forest.
const DIED: &str = "pass wolf from forest.wolf() when wolf.died";

/// A script for every wolf of whom this is so.
fn chosen(name: &str, filter: &str, work: &[&str]) -> String {
    let head = format!("measure many Wolf for_{}\n", name.to_lowercase());
    let source = "   select x\n   from forest.wolf()\n";
    let trigger = format!("pass wolf from for_{}", name.to_lowercase());
    let own = script(name, &trigger, work);
    format!("{head}{source}   where {filter}\nend measure\n{own}")
}

/// Whoever has just come is one for whom it becomes so. While something about him is missing, all
/// the others stay as they were.
#[test]
fn whoever_comes_is_looked_at() -> Result<(), AyazRefusal> {
    let (mut runtime, diary) = forest(&chosen("Greet", "x.is_near()", &["wolf.howl()"]))?;
    runtime.start()?;
    let mut home = runtime.at(HOME);
    home.set_things("forest.wolf()", &["zoe"])?;
    home.set("zoe.is_near()", true)?;
    home.set_things("forest.wolf()", &["zoe", "yan"])?;
    home.set("yan.is_near()", true)?;
    assert_eq!(who(&diary), ["zoe", "yan"]);
    runtime.at(HOME).set_things("forest.wolf()", &["anna"])?;
    runtime.at(HOME).set("Wolf.is_near()", true)?;
    assert_eq!(who(&diary), ["anna"]);
    // Now it is so for everybody who comes, and for whoever comes back.
    runtime.at(HOME).set_things("forest.wolf()", &["anna", "ben"])?;
    assert_eq!(who(&diary), ["ben"]);
    runtime.at(HOME).set_things("forest.wolf()", &["ben"])?;
    runtime.at(HOME).set_things("forest.wolf()", &["ben", "anna"])?;
    assert_eq!(who(&diary), ["anna"]);
    Ok(())
}

/// A measure may ask whatever it wants, and whoever comes to those whom it chooses is handed over.
#[test]
fn a_measure_chooses_whoever_wakes_somebody() -> Result<(), AyazRefusal> {
    let triggers = [
        ("not x.is_near() and x.health() < weak", "ben"),
        ("(x.is_near() or x.health() < weak) and forest.is_dark()", "anna ben"),
        ("x.is_near() xor x.health() < weak", "anna ben"),
    ];
    for (trigger, wanted) in triggers {
        let (mut runtime, diary) = forest(&chosen("Look", trigger, &["wolf.howl()"]))?;
        let mut home = runtime.at(HOME);
        home.set_things("forest.wolf()", &["anna", "ben", "carl"])?;
        for (name, is_near, health) in [("anna", true, 90), ("ben", false, 5), ("carl", false, 90)]
        {
            home.set(&format!("{name}.is_near()"), is_near)?;
            home.set_number(&format!("{name}.health()"), AyazNumber::from(health))?;
        }
        if trigger.contains("is_dark") {
            home.set("forest.is_dark()", true)?;
        }
        runtime.start()?;
        assert_eq!(who(&diary).join(" "), wanted, "{trigger}");
    }
    Ok(())
}

/// An event that follows by itself follows for one of them, and the script knows for which.
#[test]
fn what_follows_by_itself_happens_to_one() -> Result<(), AyazRefusal> {
    let (mut runtime, diary) = forest(&script("Mourn", DIED, &["wolf.howl()"]))?;
    runtime.at(HOME).set_things("forest.wolf()", &["anna", "ben"])?;
    runtime.start()?;
    for (name, health) in [("anna", 9), ("ben", 9), ("ben", 0), ("anna", 3)] {
        runtime.at(HOME).set_number(&format!("{name}.health()"), AyazNumber::from(health))?;
    }
    assert_eq!(who(&diary), ["ben"]);
    Ok(())
}

/// Whoever waits for the end of such a script waits for any of them, and that is no ring.
#[test]
fn such_a_script_closes_no_ring() -> Result<(), AyazRefusal> {
    let mourn = script(
        "Mourn",
        "pass wolf from forest.wolf() when wolf.howled",
        &["wait until Watch flawless", "wolf.howl()"],
    );
    let watch = script("Watch", "forest.night_came", &["wait until Mourn failed", "wait short"]);
    let (mut runtime, diary) = forest(&(mourn + &watch))?;
    runtime.at(HOME).set_things("forest.wolf()", &["anna", "ben"])?;
    runtime.start()?;
    runtime.at(HOME).fire("anna.howled")?;
    runtime.at(HOME).fire("forest.night_came")?;
    runtime.at(HOME).fire("ben.howled")?;
    runtime.advance(seconds(5))?;
    assert!(diary.take().is_empty());
    Ok(())
}

/// Whoever plays by hand is told of every wolf that the scripts ask about.
#[test]
fn the_lines_say_whom_they_ask() -> Result<(), AyazRefusal> {
    let trigger = "pass wolf from forest.wolf() when wolf.howled";
    let work = ["each other from forest.wolf()", "   other.howl()", "end each", "wolf.howl()"];
    let any = "wolf from forest.wolf() when wolf.howled";
    let both = script("Look", trigger, &work) + &script("Hear", any, &["wait short"]);
    let near = chosen("Greet", "x.is_near()", &["wolf.howl()"]);
    let (mut runtime, _) = forest(&(both + &near))?;
    runtime.at(HOME).set_things("forest.wolf()", &["anna", "ben"])?;
    runtime.start()?;
    let all = runtime.asks();
    let asks = |own: &AyazAsked| {
        let asks = own.asks.iter().map(|ask| (ask.text.clone(), ask.who.clone()));
        asks.collect::<Vec<_>>()
    };
    let asked: Vec<_> = all.iter().map(asks).collect();
    let said = |text: &str, who: Option<&str>| (text.to_string(), who.map(str::to_string));
    let wanted = [
        vec![said("anna.howled", Some("anna")), said("ben.howled", Some("ben"))],
        vec![said("anna.howled", None), said("ben.howled", None)],
        vec![said("anna.is_near()", None), said("ben.is_near()", None)],
    ];
    assert_eq!(asked, wanted);
    Ok(())
}

/// Without the `pass` it runs for nobody in particular, and so once at a time.
#[test]
fn without_a_name_it_runs_once() -> Result<(), AyazRefusal> {
    let any = "wolf from forest.wolf() when wolf.howled";
    let work = ["wait short", "each wolf from forest.wolf()", "   wolf.howl()", "end each"];
    let (mut runtime, diary) = forest(&script("Hear", any, &work))?;
    runtime.at(HOME).set_things("forest.wolf()", &["anna", "ben"])?;
    runtime.start()?;
    runtime.at(HOME).fire("anna.howled")?;
    runtime.at(HOME).fire("ben.howled")?;
    runtime.advance(seconds(3))?;
    assert_eq!(who(&diary), ["anna", "ben"]);
    Ok(())
}

/// He is known to the end, also in `finally`.
#[test]
fn he_is_known_to_the_end() -> Result<(), AyazRefusal> {
    let text = script("Mourn", DIED, &["wolf.howl()"]);
    let last = "   end work\n   finally\n      wolf.howl()\n   end finally\n";
    let (mut runtime, diary) = forest(&text.replace("   end work\n", last))?;
    runtime.at(HOME).set_things("forest.wolf()", &["anna"])?;
    runtime.at(HOME).set_number("anna.health()", AyazNumber::from(9))?;
    runtime.start()?;
    runtime.at(HOME).set_number("anna.health()", AyazNumber::from(0))?;
    assert_eq!(who(&diary), ["anna", "anna"]);
    Ok(())
}

/// A thousand of them, and each is looked at only when something of his own is new.
#[test]
fn a_thousand_wolves_are_quick() -> Result<(), AyazRefusal> {
    let (mut runtime, diary) = forest(&chosen("Look", "x.health() < weak", &["wolf.howl()"]))?;
    let names: Vec<_> = (0..1000).map(|number| format!("wolf_{number}")).collect();
    let names: Vec<_> = names.iter().map(String::as_str).collect();
    runtime.at(HOME).set_things("forest.wolf()", &names)?;
    runtime.start()?;
    diary.take();
    for health in [90, 80, 70, 60, 50, 40, 30, 5] {
        for name in &names {
            runtime.at(HOME).set_number(&format!("{name}.health()"), AyazNumber::from(health))?;
        }
    }
    assert_eq!(who(&diary), names);
    Ok(())
}

/// Whoever is in another place is none of them, though he is a wolf like the others.
#[test]
fn a_wolf_of_another_place_wakes_nobody() -> Result<(), AyazRefusal> {
    let cave = "type Cave\n   fun many Wolf wolf()\n   fun rest()\nend type\ndef Cave cave\n";
    let rest = script("Rest", "forest.night_came", &["cave.rest()"]);
    let died = script("Mourn", DIED, &["wolf.howl()"]);
    let near = chosen("Greet", "x.is_near()", &["wolf.howl()"]);
    let (mut runtime, diary) = forest(&format!("{cave}{rest}{died}{near}"))?;
    does(&mut runtime, &diary, HOME, &["Cave.rest"])?;
    let mut home = runtime.at(HOME);
    home.set_things("forest.wolf()", &["anna"])?;
    home.set_things("cave.wolf()", &["ben"])?;
    home.set("Wolf.is_near()", false)?;
    home.set_number("anna.health()", AyazNumber::from(9))?;
    home.set_number("ben.health()", AyazNumber::from(9))?;
    runtime.start()?;
    runtime.at(HOME).set("ben.is_near()", true)?;
    runtime.at(HOME).set_number("ben.health()", AyazNumber::from(0))?;
    assert!(who(&diary).is_empty());
    // He goes into the forest, and is near already.
    runtime.at(HOME).set_things("forest.wolf()", &["anna", "ben"])?;
    assert_eq!(who(&diary), ["ben"]);
    Ok(())
}

/// Out of a `measure many` one is there as long as he is chosen. Whoever is chosen anew is new.
#[test]
fn one_may_be_chosen_by_a_measure() -> Result<(), AyazRefusal> {
    let choice = "measure many Wolf strongest\n   select x\n   from forest.wolf()\n   \
                  where x.health() > weak\n   order x.health() descend\n   limit 1\nend measure\n";
    let cheer = script("Cheer", "pass wolf from strongest", &["wolf.howl()"]);
    let (mut runtime, diary) = forest(&format!("{choice}{cheer}"))?;
    let mut home = runtime.at(HOME);
    home.set_things("forest.wolf()", &["anna", "ben"])?;
    home.set_number("anna.health()", AyazNumber::from(5))?;
    home.set_number("ben.health()", AyazNumber::from(4))?;
    runtime.start()?;
    assert!(who(&diary).is_empty());
    for (name, health) in [("anna", 50), ("ben", 40), ("ben", 60), ("ben", 70), ("anna", 80)] {
        runtime.at(HOME).set_number(&format!("{name}.health()"), AyazNumber::from(health))?;
    }
    assert_eq!(who(&diary), ["anna", "ben", "anna"]);
    Ok(())
}
