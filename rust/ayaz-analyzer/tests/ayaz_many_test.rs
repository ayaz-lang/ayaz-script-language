//! What is said to whoever writes something wrong about many things.

use ayaz_analyzer::AyazReading;
use ayaz_lexer::AyazVocabulary;

/// The first mistake in a forest with this in it.
fn mistake(more: &str) -> Option<String> {
    let page = format!("package @a.@b\n{}{more}", include_str!("forest.ayaz"));
    let reading = AyazReading::of([("a/b/A.ayaz", page.as_str())], &AyazVocabulary::standard());
    reading.mistakes.into_iter().next().map(|own| own.message)
}

/// A script around some lines.
fn script(trigger: &str, work: &str) -> String {
    format!(
        "script Look\n   trigger\n      {trigger}\n   end trigger\n   work\n{work}\n   end work\n\
         end script\n"
    )
}

/// An `each` with this head.
fn each(head: &str) -> String {
    let work = format!("      {head}\n         wolf.howl()\n      end each");
    script("forest.night_came", &work)
}

/// A `measure many` with these lines, and somebody who goes through it.
fn choice(kind: &str, lines: &[&str]) -> String {
    let lines: String = lines.iter().map(|line| format!("   {line}\n")).collect();
    format!(
        "measure many {kind} chosen\n   select x\n{lines}end measure\n{}",
        each("each wolf from chosen")
    )
}

/// Holds what is said against what has to be in it.
fn says(all: &[(String, &str)]) {
    for (page, wanted) in all {
        let said = mistake(page).unwrap_or_default();
        assert!(said.contains(wanted), "{page}\nsays: {said}\nand not: {wanted}");
    }
}

#[test]
fn the_head_of_an_each_teaches() {
    says(&[
        (each("each wolf in forest.wolf()"), "Behind the name stands 'from'"),
        (each("each Wolf wolf from forest.wolf()"), "stands only its name: each wolf from"),
        (each("each wolf from forest"), "'forest' is not a 'measure many'."),
        (each("each wolf from forest.is_dark()"), "does not give many things"),
        (each("each wolf from 1 to 3"), "How often something is done says 'repeat'"),
        (each("each wolf from forest.wolf() until dark"), "The line ends here"),
        (each("each wolves from forest.wolf()"), "I do not know 'wolf'."),
    ]);
}

#[test]
fn a_choice_teaches() {
    let from = "from forest.wolf()";
    says(&[
        (choice("Number", &["from 1 to 3"]), "Many things stand here"),
        (choice("Wolf", &["from 1 to 3"]), "This gives things, and these are numbers."),
        (choice("Tree", &[from]), "These are many Wolf, not many Tree: measure many Wolf chosen"),
        (choice("Wolf", &[from, "order x"]), "By which number of theirs?"),
        (choice("Wolf", &[from, "order x.is_near()"]), "gives no number"),
        (choice("Wolf", &[from, "order forest.age()"]), "This is the same for all of them"),
        (choice("Wolf", &[from, "limit 0"]), "a whole number from 1 on"),
        (choice("Wolf", &["where x.is_near()", from]), "The query needs a 'from' here."),
        (choice("Wolf", &["from forest.is_dark()"]), "does not give many things"),
    ]);
}

/// The guests of a `trigger`: those who sing in the forest.
const NEAR: &str = "measure many Wolf near\n   select x\n   from forest.wolf()\n   \
                    where x.is_near()\nend measure\n";

#[test]
fn a_trigger_for_many_teaches() {
    let howl = "      wolf.howl()";
    let on = |trigger: &str| script(trigger, howl);
    let near = |trigger: &str, work: &str| format!("{NEAR}{}", script(trigger, work));
    says(&[
        (on("Wolf wolf.howled"), "Say whose they are: pass wolf from"),
        (on("pass Wolf wolf from forest.wolf()"), "stands only its name: pass wolf from"),
        (on("pass wolf in forest.wolf()"), "Behind the name stands 'from'"),
        (on("pass wolf from forest"), "'forest' is not a 'measure many'."),
        (on("pass forest from forest.wolf() when forest.howled"), "'forest' is a name already."),
        (on("pass wolf from forest.wolf()"), "This says who, and not when."),
        (on("pass wolf from forest.wolf() when wolf.is_near()"), "stands only an event"),
        (on("pass wolf from forest.wolf() when wolf.howled and wolf.is_near()"), "only an event"),
        (on("pass wolf from forest.wolf() when forest.night_came"), "happens to 'wolf'"),
        (on("wolf from forest.wolf() when wolf.howled"), "'wolf' has not been handed over"),
        (near("wolf from near", howl), "Nobody is handed over here"),
        (near("pass wolf from near", "      forest.rest()"), "is asked by a 'measure Bool'"),
        (
            script("pass wolf from forest.wolf() when wolf.howled", "      forest.rest()"),
            "take 'pass' away",
        ),
        (on("forest.is_dark() and pass wolf from forest.wolf()"), "A condition stands here"),
    ]);
}

/// A trait is enough, and whoever is more than wanted is one, too.
#[test]
fn what_is_right_is_right() {
    let pages = [
        choice("Singer", &["from forest.wolf()", "where x.is_near()", "order x.age() descend"]),
        choice("Wolf", &["from forest.wolf()"]),
        script("pass wolf from forest.wolf() when wolf.howled or wolf.woke", "      wolf.howl()"),
        script("wolf from forest.wolf() when wolf.howled", "      forest.rest()"),
        format!("{NEAR}{}", script("pass wolf from near", "      wolf.howl()")),
        format!("{NEAR}{}", script("pass wolf from near when wolf.woke", "      wolf.howl()")),
    ];
    for page in pages {
        assert_eq!(mistake(&page), None, "{page}");
    }
}
