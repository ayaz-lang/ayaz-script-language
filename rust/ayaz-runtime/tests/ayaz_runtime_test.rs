//! What the stories of the teacher do not reach: where a name is at home, many players, letters
//! from another thread, a ring, and work that is very long.

#[path = "shared/ayaz_house.rs"]
mod ayaz_house;

use ayaz_house::{does, house, seconds};
use ayaz_lexer::AyazNumber;
use ayaz_runtime::{AyazRefusal, AyazWork};
use std::sync::{Arc, Mutex};

/// Somebody with a lamp.
const LAMP: &str = include_str!("lamp.ayaz");

/// A page in `@a.@b`, with the lamp on it.
fn page(scripts: &str) -> String {
    format!("package @a.@b\n{LAMP}{scripts}")
}

/// A script that wakes up when the lamp is touched.
fn script(name: &str, trigger: &str, work: &str) -> String {
    format!(
        "script {name}\n   trigger\n      {trigger}\n   end trigger\n   work\n      {work}\n   \
         end work\nend script\n"
    )
}

#[test]
fn a_short_name_means_the_one_at_home() -> Result<(), AyazRefusal> {
    let bow = "type Bow\n   event drawn\n   fun shoot()\nend type\ndef Bow bow\n";
    let own = script("Shoot", "bow.drawn", "bow.shoot()");
    let game = format!("package @game.@home\n{bow}{own}");
    let hunting = format!("package @hunting.@home\n{bow}{}", own.replace("Shoot", "Hunt"));
    let pages =
        [("game/home/Bow.ayaz", game.as_str()), ("hunting/home/Bow.ayaz", hunting.as_str())];
    let (mut runtime, diary) = house(&pages);
    does(&mut runtime, &diary, "@game.@home", &["Bow.shoot"])?;
    // One of the two has nobody who does it, and it is said whose it is.
    let refused = runtime.start().map_err(|own| own.0);
    assert_eq!(refused, Err("Nobody does @hunting.@home.Bow.shoot.".to_string()));
    does(&mut runtime, &diary, "@hunting.@home", &["Bow.shoot"])?;
    runtime.start()?;
    runtime.at("@game.@home").fire("bow.drawn")?;
    assert_eq!(diary.take(), ["0 Bow.shoot: bow", "Shoot Flawless"]);
    // Whoever means the other one says the whole address.
    runtime.at("@game.@home").fire("@hunting.@home.bow.drawn")?;
    assert_eq!(diary.take(), ["0 Bow.shoot: bow", "Hunt Flawless"]);
    let refused = runtime.at("@nobody.@home").fire("bow.drawn").map_err(|own| own.0);
    assert_eq!(refused, Err("Nobody knows 'bow'.".to_string()));
    Ok(())
}

#[test]
fn each_player_has_a_notebook_of_his_own() -> Result<(), AyazRefusal> {
    let text = page(&script("Light", "lamp.is_on()", "lamp.light()"));
    let (mut first, diary) = house(&[("a/b/A.ayaz", &text)]);
    does(&mut first, &diary, "@a.@b", &["Lamp.light"])?;
    let mut second = first.twin();
    first.start()?;
    second.start()?;
    diary.take();
    second.at("@a.@b").set("lamp.is_on()", true)?;
    assert_eq!(diary.take(), ["0 Lamp.light: lamp"]);
    first.at("@a.@b").set("lamp.is_on()", true)?;
    assert_eq!(diary.take(), ["0 Lamp.light: lamp", "Light Flawless"]);
    Ok(())
}

#[test]
fn another_thread_writes_a_letter() -> Result<(), AyazRefusal> {
    let text = page(&script("Light", "lamp.touched", "await lamp.light()"));
    let (mut runtime, diary) = house(&[("a/b/A.ayaz", &text)]);
    let post = runtime.post();
    let threads = Arc::new(Mutex::new(Vec::new()));
    let own = threads.clone();
    runtime.at("@a.@b").on("Lamp.light", move |_, order| {
        let (post, ticket) = (post.clone(), order.ticket);
        let work = std::thread::spawn(move || post.finish(ticket, AyazWork::Done));
        own.lock().map(|mut all| all.push(work)).map_or(AyazWork::NotDone, |()| AyazWork::Later)
    })?;
    runtime.start()?;
    runtime.at("@a.@b").fire("lamp.touched")?;
    let all = threads.lock().map(|mut all| std::mem::take(&mut *all)).unwrap_or_default();
    all.into_iter().for_each(|work| assert!(work.join().is_ok()));
    // The letter lies there, and nobody has opened it yet.
    assert!(diary.take().is_empty());
    runtime.advance(seconds(0))?;
    assert_eq!(diary.take(), ["Light Flawless"]);
    Ok(())
}

#[test]
fn a_ring_is_broken() -> Result<(), AyazRefusal> {
    let first = script("First", "lamp.touched", "wait until Second flawless");
    let second = script("Second", "lamp.touched", "wait until First flawless");
    let text = page(&(first + &second)).replace("   fun light()\n", "");
    let (mut runtime, diary) = house(&[("a/b/A.ayaz", &text)]);
    runtime.start()?;
    runtime.at("@a.@b").fire("lamp.touched")?;
    let told = diary.take();
    let why = "Second waits for First, and First waits for Second. None of them could ever go on.";
    assert!(told.first().is_some_and(|line| line.ends_with(why)), "{told:#?}");
    Ok(())
}

#[test]
fn very_many_rounds_let_the_others_have_their_turn() -> Result<(), AyazRefusal> {
    let text = page(
        &(script(
            "Many",
            "lamp.touched",
            "repeat very_often.turn\n         await lamp.light()\n      end repeat",
        ) + &script("Other", "lamp.is_on()", "wait short")),
    ) + "const Number very_often 100000\nconst Time short 1.second\n";
    let (mut runtime, diary) = house(&[("a/b/A.ayaz", &text)]);
    let many = Arc::new(Mutex::new(0));
    let own = many.clone();
    runtime.at("@a.@b").on("Lamp.light", move |_, _| {
        own.lock().map(|mut many| *many += 1).map_or(AyazWork::NotDone, |()| AyazWork::Done)
    })?;
    runtime.at("@a.@b").set("lamp.is_on()", false)?;
    runtime.start()?;
    runtime.at("@a.@b").fire("lamp.touched")?;
    runtime.at("@a.@b").set("lamp.is_on()", true)?;
    assert!(diary.take().is_empty());
    let mut rounds = 0;
    while runtime.next() == Some(0.into()) && rounds < 5000 {
        runtime.advance(seconds(0))?;
        rounds += 1;
    }
    assert_eq!(diary.take(), ["Many Flawless"]);
    assert_eq!(many.lock().map(|many| *many).unwrap_or_default(), 100_000);
    runtime.advance(seconds(1))?;
    assert_eq!(diary.take(), ["Other Flawless"]);
    Ok(())
}

#[test]
fn no_chain_of_measures_is_too_long() -> Result<(), AyazRefusal> {
    let word = |at: usize| -> String {
        at.to_string().bytes().map(|digit| char::from(digit - b'0' + b'a')).collect()
    };
    let mut text = page(&script("Light", "measure_a > big", "lamp.light()"));
    text += "const Number big 20000\nconst Number one 1\n";
    for at in 0..20000 {
        let (own, next) = (word(at), word(at + 1));
        text += &format!("measure Number measure_{own} from measure_{next} + one\n");
    }
    text += &format!("measure Number measure_{} from lamp.oil() + one\n", word(20000));
    let (mut runtime, diary) = house(&[("a/b/A.ayaz", &text)]);
    does(&mut runtime, &diary, "@a.@b", &["Lamp.light"])?;
    runtime.at("@a.@b").set_number("lamp.oil()", AyazNumber::from(0))?;
    runtime.start()?;
    assert_eq!(diary.take(), ["0 Lamp.light: lamp", "Light Flawless"]);
    Ok(())
}

#[test]
fn when_all_stops_everybody_clears_away() -> Result<(), AyazRefusal> {
    let own = script("Light", "lamp.touched", "wait short");
    let own = own
        .replace("   end work\n", "   end work\n   finally\n      lamp.light()\n   end finally\n");
    let (mut runtime, diary) =
        house(&[("a/b/A.ayaz", &(page(&own) + "const Time short 1.second\n"))]);
    does(&mut runtime, &diary, "@a.@b", &["Lamp.light"])?;
    let early = runtime.at("@a.@b").fire("lamp.touched").map_err(|own| own.0);
    assert_eq!(early, Err("The runtime has not started.".to_string()));
    runtime.start()?;
    runtime.at("@a.@b").fire("lamp.touched")?;
    assert_eq!(runtime.next(), Some(1.into()));
    runtime.stop();
    assert!(runtime.is_stopped());
    assert_eq!(diary.take(), ["0 Lamp.light: lamp", "Light Failed the world stopped"]);
    // It is over, and nothing falls when somebody still speaks.
    runtime.at("@a.@b").fire("lamp.touched")?;
    runtime.advance(seconds(5))?;
    assert!(diary.take().is_empty());
    Ok(())
}

#[test]
fn a_person_may_say_short_names() -> Result<(), AyazRefusal> {
    let bow = "type Bow\n   event drawn\n   fun Number age()\nend type\ndef Bow bow\n";
    let own = script("Shoot", "bow.drawn and bow.age() > old", "wait short");
    let more = "const Number old 5\nconst Time short 1.second\n";
    let game = format!("package @game.@home\n{bow}{own}{more}");
    let hunting = format!(
        "package @hunting.@home\n{}",
        (own + bow + more)
            .replace("def Bow bow", "def Bow bow\ndef Bow arrow")
            .replace("bow.age", "arrow.age")
    );
    let pages =
        [("game/home/Bow.ayaz", game.as_str()), ("hunting/home/Bow.ayaz", hunting.as_str())];
    let (mut runtime, _) = house(&pages);
    let listens: Vec<_> = runtime.listens().into_iter().map(|own| own.text).collect();
    // Only the one of whom there are two needs his whole address.
    let bows = ["@game.@home.bow.drawn", "@game.@home.bow.age()"];
    assert_eq!(listens, [bows[0], bows[1], "@hunting.@home.bow.drawn", "arrow.age()"]);
    runtime.start()?;
    runtime.say("arrow.age() 7")?;
    let refused = runtime.say("bow.drawn").map_err(|own| own.0);
    let which = "There are 2 of 'bow': @game.@home.bow, @hunting.@home.bow. Say which one.";
    assert_eq!(refused, Err(which.to_string()));
    // The first number is taken as long as it can be, and nothing is said of the two.
    let refused = runtime.say("arrow.age() 12arrow.age() 3").map_err(|own| own.0);
    let both =
        "Two lines stand here in one. Write each on its own:\n   arrow.age() 12\n   arrow.age() 3";
    assert_eq!(refused, Err(both.to_string()));
    runtime.say("@hunting.@home.bow.drawn")?;
    assert_eq!(runtime.next(), Some(1.into()));
    Ok(())
}
