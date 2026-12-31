//! Plays the editor: listens, lets the command call, and says what somebody would click in the
//! drawing.

use std::io::{BufRead, BufReader, Error, Read, Result, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

/// The command while it runs, and the line to it.
struct AyazCalled {
    /// The command.
    child: Child,
    /// What it says.
    hears: BufReader<TcpStream>,
}

impl AyazCalled {
    /// Lets it run a page, and waits until it calls.
    fn begin(name: &str, page: &str) -> Result<Self> {
        let folder = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
        std::fs::create_dir_all(folder.join("src/lab/test"))?;
        std::fs::write(folder.join("src/lab/test/Test.ayaz"), page)?;
        let listens = TcpListener::bind("127.0.0.1:0")?;
        let to = format!("{}/s3cret", listens.local_addr()?);
        let mut command = Command::new(env!("CARGO_BIN_EXE_ayaz"));
        command.arg("run").arg(&folder).args(["--draw", &to]);
        // The keyboard stays open, because its end would end it all.
        let child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
        let (stream, _) = listens.accept()?;
        stream.set_read_timeout(Some(Duration::from_secs(20)))?;
        let mut own = Self { child, hears: BufReader::new(stream) };
        // Whoever calls says first the word that only we know.
        assert_eq!(own.line()?, "{\"key\":\"s3cret\"}");
        Ok(own)
    }

    /// The next thing that it says.
    fn line(&mut self) -> Result<String> {
        let mut line = String::new();
        if self.hears.read_line(&mut line)? == 0 {
            return Err(Error::other("It says nothing more."));
        }
        Ok(line.trim_end().to_string())
    }

    /// Goes on until it says something in which this stands.
    fn until(&mut self, part: &str) -> Result<String> {
        loop {
            let line = self.line()?;
            if line.contains(part) {
                return Ok(line);
            }
        }
    }

    /// Says something, as the drawing does.
    fn say(&mut self, message: &str) -> Result<()> {
        writeln!(self.hears.get_mut(), "{message}")
    }

    /// Waits for the end, and gives back what was written on the screen.
    fn end(mut self) -> Result<String> {
        let mut text = String::new();
        if let Some(mut screen) = self.child.stdout.take() {
            screen.read_to_string(&mut text)?;
        }
        assert!(self.child.wait()?.success());
        Ok(text)
    }
}

#[test]
fn a_drawing_holds_the_script_and_goes_step_by_step() -> Result<()> {
    let mut own = AyazCalled::begin("drawn", include_str!("ayaz_drawn.ayaz"))?;
    let charts = own.line()?;
    let boxes = "\"do\":[{\"kind\":\"work\",\"text\":\"lamp.shine()\",\"line\":13,\
                 \"inject\":null,\"ways\":[]}";
    assert!(charts.starts_with("{\"source\":\"") && charts.contains(boxes), "{charts}");
    own.say("{\"hold\":true}")?;
    own.until("\"text\":\"lamp.pressed\",\"kind\":\"event\"")?;
    own.until("\"held\":true")?;
    // By hand it is heard at once, and the script stands in front of its first line.
    own.say("{\"say\":\"lamp.pressed\"}")?;
    own.until("\"mark\":\"began\"")?;
    own.until("\"next\":{\"run\":0,\"line\":13}")?;
    // What nobody understands changes nothing.
    own.say("{\"dance\":1}\nhello")?;
    own.say("{\"step\":true}")?;
    own.until("\"mark\":\"done\",\"line\":13")?;
    own.until("\"next\":{\"run\":0,\"line\":14}")?;
    // The wait of an hour is over at once, because only he goes from step to step.
    own.say("{\"step\":true}")?;
    own.until("\"mark\":\"done\",\"line\":14,\"now\":3600")?;
    own.say("{\"hold\":false}")?;
    let end = own.until("\"mark\":\"ended\"")?;
    assert!(end.ends_with("\"result\":\"flawless\"}"), "{end}");
    own.say("{\"stop\":true}")?;
    let text = own.end()?;
    assert!(text.contains("> lamp.pressed") && text.contains("[Greet flawless]"), "{text}");
    Ok(())
}

#[test]
fn who_closes_the_drawing_does_not_stop_the_scripts() -> Result<()> {
    let mut own = AyazCalled::begin("closed", include_str!("ayaz_drawn.ayaz"))?;
    own.line()?;
    own.say("{\"hold\":true}\n{\"say\":\"lamp.pressed\"}")?;
    own.until("\"next\":{\"run\":0,\"line\":13}")?;
    own.hears.get_mut().shutdown(std::net::Shutdown::Both)?;
    // Nobody holds it any more, so it does its work until somebody ends it on the keyboard.
    std::thread::sleep(Duration::from_millis(300));
    drop(own.child.stdin.take());
    let text = own.end()?;
    assert!(text.contains("lamp.shine()"), "{text}");
    Ok(())
}

#[test]
fn nobody_outside_of_this_computer_is_called() -> Result<()> {
    let sample = "../../samples/evening";
    for to in ["192.0.2.1:80/x", "127.0.0.1:1/x", "somewhere", "127.0.0.1:80"] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ayaz"));
        command.current_dir(env!("CARGO_MANIFEST_DIR")).args(["run", sample, "--draw", to]);
        let answer = command.stdin(Stdio::null()).output()?;
        let warning = String::from_utf8_lossy(&answer.stderr).into_owned();
        assert_eq!(warning.trim_end(), "Nobody draws: the editor does not listen.", "{to}");
        assert!(answer.status.success());
    }
    Ok(())
}
