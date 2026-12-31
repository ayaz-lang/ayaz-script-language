//! Types the command as somebody does, and reads what comes back.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// What came back: the number for programs, what was written, and what was warned of.
struct AyazAnswer {
    /// 0 when all is well.
    code: Option<i32>,
    /// What was asked for.
    text: String,
    /// What went wrong.
    warning: String,
}

/// Calls it in the folder of this package, and writes some lines when it is asked for them.
fn ayaz(words: &[&str], lines: &str) -> std::io::Result<AyazAnswer> {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ayaz"));
    command.args(words).current_dir(env!("CARGO_MANIFEST_DIR"));
    command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command.spawn()?;
    if let Some(mut keyboard) = child.stdin.take() {
        // Whoever only checks reads no lines, and may be gone already.
        let _ = keyboard.write_all(lines.as_bytes());
    }
    let answer = child.wait_with_output()?;
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    let (written, warning) = (text(&answer.stdout), text(&answer.stderr));
    Ok(AyazAnswer { code: answer.status.code(), text: written, warning })
}

/// A project with one page, in a folder that nobody else uses.
fn project(name: &str, page: &[u8]) -> std::io::Result<PathBuf> {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let home = folder.join("src/first/home");
    std::fs::create_dir_all(&home)?;
    std::fs::write(home.join("Home.ayaz"), page)?;
    Ok(folder)
}

#[test]
fn the_samples_have_no_errors() -> std::io::Result<()> {
    for sample in ["../../samples/evening", "../../samples/blind"] {
        let answer = ayaz(&["check", sample], "")?;
        assert_eq!(answer.code, Some(0), "{}", answer.warning);
        assert!(answer.text.starts_with("No errors.\n"), "{}", answer.text);
        assert!(answer.text.contains(" is meant to:\n   - "), "{}", answer.text);
    }
    Ok(())
}

#[test]
fn the_evening_is_played() -> std::io::Result<()> {
    let lines = include_str!("evening_said.txt");
    let answer = ayaz(&["run", "../../samples/evening"], lines)?;
    assert_eq!(answer.code, Some(0), "{}", answer.warning);
    assert_eq!(answer.text, include_str!("evening_heard.txt"));
    Ok(())
}

#[test]
fn every_mistake_is_shown() -> std::io::Result<()> {
    let page = b"package @first.@home\ntype Door\n   fun open(\nend type\ndef Dor\n";
    let folder = project("wrong", page)?.to_string_lossy().into_owned();
    for command in ["check", "run"] {
        let answer = ayaz(&[command, &folder], "")?;
        assert_eq!((answer.code, answer.text.as_str()), (Some(1), ""));
        let is_shown = |own: &str| answer.warning.contains(own);
        assert!(is_shown("first/home/Home.ayaz, line 3: "), "{}", answer.warning);
        assert!(is_shown("first/home/Home.ayaz, line 5: "), "{}", answer.warning);
        assert!(is_shown("2 errors."), "{}", answer.warning);
    }
    Ok(())
}

#[test]
fn what_cannot_be_read_is_said() -> std::io::Result<()> {
    let folder = project("letters", b"\xff\xfe")?.to_string_lossy().into_owned();
    let answer = ayaz(&["check", &folder], "")?;
    assert_eq!(answer.code, Some(2));
    assert!(answer.warning.contains("is not UTF-8."), "{}", answer.warning);
    let answer = ayaz(&["check", "there/is/nothing"], "")?;
    assert_eq!(answer.code, Some(2));
    let answer = ayaz(&["chekc", &folder], "")?;
    assert_eq!(answer.code, Some(2));
    assert!(answer.warning.starts_with("ayaz check <folder>"), "{}", answer.warning);
    Ok(())
}

/// Out of a file the time runs ahead. A story without an end must not run for ever.
#[test]
fn a_story_without_an_end_stops() -> std::io::Result<()> {
    let page = include_bytes!("ever.ayaz");
    let folder = project("ever", page)?.to_string_lossy().into_owned();
    let answer = ayaz(&["run", &folder], "lamp.touched\n")?;
    assert_eq!(answer.code, Some(0), "{}", answer.warning);
    assert!(answer.text.contains("a script goes on for ever"), "{}", answer.text);
    Ok(())
}
