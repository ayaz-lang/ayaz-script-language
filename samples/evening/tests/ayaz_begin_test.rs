//! The story itself is told in the tests of the engine, where no time passes. Here only the game
//! around it begins and ends.

use std::io::{Result, Write};
use std::process::{Command, Stdio};

#[test]
fn the_game_begins_and_ends() -> Result<()> {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ayaz-evening"));
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    if let Some(mut keyboard) = child.stdin.take() {
        keyboard.write_all(b"sky.is_night()\ngate.knocked\nhorse.fly()\n\n")?;
    }
    let answer = child.wait_with_output()?;
    let text = String::from_utf8_lossy(&answer.stdout).into_owned();
    assert!(answer.status.success(), "{text}");
    for part in [
        "old_guard: Who is there?",
        "Horse has no event or question 'fly'.",
        "[ComeHome failed]\n          the world stopped",
    ] {
        assert!(text.contains(part), "{part} is missing:\n{text}");
    }
    Ok(())
}
