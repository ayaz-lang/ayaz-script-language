//! `each` and `measure many`. The pages in `docs/rules` show the plain cases; here stand the edges.

#[path = "shared/ayaz_forest.rs"]
mod ayaz_forest;
#[path = "shared/ayaz_house.rs"]
mod ayaz_house;

use ayaz_forest::{HOME, forest, script, who};
use ayaz_house::seconds;
use ayaz_lexer::AyazNumber;
use ayaz_runtime::AyazRefusal;

/// One `each` in the other: each has a name of its own, and the inner one begins anew every time.
#[test]
fn one_each_stands_in_another() -> Result<(), AyazRefusal> {
    let work = [
        "each one from forest.wolf()",
        "   each other from forest.wolf()",
        "      if other.likes(one) then",
        "         other.howl()",
        "         wait short",
        "      end if",
        "   end each",
        "end each",
        "each one from forest.wolf()",
        "   one.howl()",
        "end each",
    ];
    let (mut runtime, diary) = forest(&script("Sing", "forest.night_came", &work))?;
    let mut home = runtime.at(HOME);
    home.set_things("forest.wolf()", &["anna", "ben"])?;
    for (one, other, is_so) in [
        ("anna", "anna", false),
        ("anna", "ben", true),
        ("ben", "anna", true),
        ("ben", "ben", true),
    ] {
        home.set(&format!("{one}.likes({other})"), is_so)?;
    }
    runtime.start()?;
    runtime.at(HOME).fire("forest.night_came")?;
    runtime.advance(seconds(10))?;
    assert_eq!(who(&diary), ["ben", "anna", "ben", "anna", "ben"]);
    Ok(())
}

/// The nearest ones first, and of two that are equally near the one who was named first.
#[test]
fn a_choice_has_an_order() -> Result<(), AyazRefusal> {
    let choice = "measure many Wolf nearest\n   select x\n   from forest.wolf()\n   \
                  where x.health() > 0\n   order hunter.distance(x)\n   limit 3\nend measure\n";
    let work = ["each wolf from nearest", "   wolf.howl()", "end each"];
    let sing = script("Sing", "forest.night_came", &work);
    let (mut runtime, diary) = forest(&format!("{choice}{sing}"))?;
    let mut home = runtime.at(HOME);
    let all = ["anna", "ben", "carl", "dora", "emil"];
    home.set_things("forest.wolf()", &all)?;
    for (name, distance) in all.into_iter().zip([7, 2, 9, 2, 1]) {
        home.set_number(&format!("{name}.health()"), AyazNumber::from(5))?;
        home.set_number(&format!("hunter.distance({name})"), AyazNumber::from(distance))?;
    }
    home.set_number("emil.health()", AyazNumber::from(0))?;
    runtime.start()?;
    runtime.at(HOME).fire("forest.night_came")?;
    assert_eq!(who(&diary), ["ben", "dora", "anna"]);
    Ok(())
}

/// Whoever goes step by step sees every one of them, and stands before the `each` in between.
#[test]
fn step_by_step_one_after_the_other() -> Result<(), AyazRefusal> {
    let work = ["each wolf from forest.wolf()", "   wolf.howl()", "end each"];
    let (mut runtime, diary) = forest(&script("Sing", "forest.night_came", &work))?;
    runtime.at(HOME).set_things("forest.wolf()", &["anna", "ben"])?;
    runtime.start()?;
    runtime.hold();
    runtime.say("forest.night_came")?;
    let mut lines = Vec::new();
    while let Some((_, line)) = runtime.pace().next {
        lines.push(line);
        runtime.step_on();
        runtime.advance(seconds(1))?;
    }
    let first = lines.first().copied().unwrap_or_default();
    let steps: Vec<_> = lines.iter().map(|line| line - first).collect();
    assert_eq!(steps, [0, 1, 0, 1, 0]);
    assert_eq!(who(&diary), ["anna", "ben"]);
    Ok(())
}

/// Whoever draws a measure sees whom it goes through, whom it has chosen, and what is missing.
#[test]
fn a_measure_can_be_looked_at() -> Result<(), AyazRefusal> {
    let page = "measure many Wolf nearest\n   select x\n   from forest.wolf()\n   \
                where x.health() > 0\n   order hunter.distance(x)\n   limit 1\nend measure\n\
                measure Number alive\n   select x\n   from forest.wolf()\n   \
                where x.health() > 0\n   do count(x)\nend measure\n";
    let work = [
        "each wolf from nearest",
        "   wolf.howl()",
        "end each",
        "if alive > 0 then",
        "   wait short",
        "end if",
    ];
    let (mut runtime, _) =
        forest(&format!("{page}{}", script("Sing", "forest.night_came", &work)))?;
    let mut home = runtime.at(HOME);
    let all = ["anna", "ben", "carl"];
    home.set_things("forest.wolf()", &all)?;
    for (name, distance) in all.into_iter().zip([7, 2, 9]) {
        home.set_number(&format!("hunter.distance({name})"), AyazNumber::from(distance))?;
    }
    home.set_number("anna.health()", AyazNumber::from(5))?;
    home.set_number("ben.health()", AyazNumber::from(5))?;
    let seen = |runtime: &ayaz_runtime::AyazRuntime| {
        let all = runtime.measures().into_iter();
        all.map(|own| {
            let is_in: Vec<_> = own.among.iter().map(|one| one.is_in).collect();
            (own.name, own.is, own.why.is_some(), is_in, own.chosen.join(" "))
        })
        .collect::<Vec<_>>()
    };
    let half = vec![Some(true), Some(true), None];
    let nearest = ("nearest".into(), None, true, half.clone(), String::new());
    assert_eq!(seen(&runtime), [nearest, ("alive".into(), None, true, half, "anna ben".into())]);
    runtime.at(HOME).set_number("carl.health()", AyazNumber::from(0))?;
    let all = vec![Some(true), Some(true), Some(false)];
    let nearest = ("nearest".into(), Some(1.into()), false, all.clone(), "ben".into());
    let alive = ("alive".into(), Some(2.into()), false, all, "anna ben".into());
    assert_eq!(seen(&runtime), [nearest, alive]);
    Ok(())
}

/// The `where` can be drawn as gates, and one sees what comes out of each of them for everybody.
#[test]
fn a_where_is_made_of_gates() -> Result<(), AyazRefusal> {
    let choice = "measure many Wolf hungry\n   select x\n   from forest.wolf()\n   \
                  where x.is_near() and (not x.likes(x) or x.health() > 2)\nend measure\n";
    let work = ["each wolf from hungry", "   wolf.howl()", "end each"];
    let sing = script("Sing", "forest.night_came", &work);
    let (mut runtime, _) = forest(&format!("{choice}{sing}"))?;
    let mut home = runtime.at(HOME);
    home.set_things("forest.wolf()", &["anna", "ben"])?;
    home.set("anna.is_near()", true)?;
    home.set("anna.likes(anna)", true)?;
    home.set_number("anna.health()", AyazNumber::from(5))?;
    home.set("ben.is_near()", false)?;
    let all = runtime.measures();
    let gate = all.first().and_then(|own| own.gate.as_ref());
    let mut open: Vec<_> = gate.into_iter().collect();
    let mut seen = Vec::new();
    while let Some(gate) = open.pop() {
        let stands: Vec<_> = gate.stands.iter().map(|one| one.is).collect();
        let shown = gate.stands.first().and_then(|one| one.shown.clone());
        seen.push((format!("{:?}", gate.sign), gate.text.as_str(), stands, shown));
        open.extend(gate.inside.iter().rev());
    }
    let (yes, no) = (Some(true), Some(false));
    let whole = "x.is_near() and (not x.likes(x) or x.health() > 2)";
    let expected = [
        ("And", whole, vec![yes, no], None),
        ("Ask", "x.is_near()", vec![yes, no], None),
        ("Or", "not x.likes(x) or x.health() > 2", vec![yes, None], None),
        ("Not", "not x.likes(x)", vec![no, None], None),
        ("Ask", "x.likes(x)", vec![yes, None], None),
        ("Compare", "x.health() > 2", vec![yes, None], Some("5 > 2".to_string())),
    ];
    assert_eq!(seen, expected.map(|(sign, text, is, shown)| (sign.to_string(), text, is, shown)));
    Ok(())
}
