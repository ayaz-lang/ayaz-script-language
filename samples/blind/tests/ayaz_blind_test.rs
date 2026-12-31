//! He has to come to the flag, and everything that he knows he has to have found out himself.

use std::io::Result;
use std::path::Path;
use std::process::Command;

#[test]
fn he_comes_to_the_flag_with_closed_eyes() -> Result<()> {
    let answer = Command::new(env!("CARGO_BIN_EXE_ayaz-blind"))
        .args(["--record", "1"])
        .output()?;
    let text = String::from_utf8_lossy(&answer.stdout).into_owned();
    let warning = String::from_utf8_lossy(&answer.stderr).into_owned();
    assert!(answer.status.success(), "{warning}");
    assert!(text.contains("stands at the flag"), "{text}");
    // What pulls him down, and how far his three jumps go. The game never says it to the scripts.
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("watch.html");
    let page = std::fs::read_to_string(page)?;
    for part in [
        r#""number":1"#,
        r#""pull":1400"#,
        r#""reaches":[[1,91.5],[2,117],[3,142.5]]"#,
    ] {
        assert!(page.contains(part), "{part} is missing");
    }
    // And in a level that nobody has made by hand.
    let answer = Command::new(env!("CARGO_BIN_EXE_ayaz-blind"))
        .args(["--record", "77"])
        .output()?;
    let text = String::from_utf8_lossy(&answer.stdout).into_owned();
    assert!(text.contains("stands at the flag"), "{text}");
    Ok(())
}

#[test]
fn the_scripts_never_hear_of_the_level() {
    let bridge = include_str!("../ayaz_player.rs");
    // It hands the level on to the one who runs, and never looks into it.
    assert!(!bridge.contains("level."));
    let told = bridge.matches("set_float(\"hero.").count();
    assert_eq!(told, 3, "his place, his height, and where he stumbled");
}
