//! Plays the browser: asks for files, opens the page, and does what the scripts say.

use std::io::{BufRead, BufReader, Error, Read, Result, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

/// The command while it stands there.
struct AyazStanding {
    /// The command.
    child: Child,
    /// The door at which it stands.
    door: u16,
}

impl AyazStanding {
    /// Lets it stand there with a project that has this page of scripts.
    fn begin(name: &str, script: &str) -> Result<(Self, PathBuf)> {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
        std::fs::create_dir_all(folder.join("src/lab/test"))?;
        std::fs::create_dir_all(folder.join("page/more"))?;
        std::fs::write(folder.join("src/lab/test/Test.ayaz"), script)?;
        for (file, text) in [
            ("page/index.html", "<p>Hello</p>"),
            ("page/more/a door.css", "p{}"),
            ("page/.secret", "nobody"),
            ("secret.txt", "nobody"),
        ] {
            std::fs::write(folder.join(file), text)?;
        }
        let mut command = Command::new(env!("CARGO_BIN_EXE_ayaz"));
        command.arg("serve").arg(&folder).args(["--quiet", "--record"]);
        command.arg(folder.join("record.json")).stdin(Stdio::null());
        let mut child = command.stdout(Stdio::piped()).stderr(Stdio::null()).spawn()?;
        let mut screen = BufReader::new(child.stdout.take().ok_or(Error::other("no screen"))?);
        let mut line = String::new();
        while !line.starts_with("The page is at ") {
            line.clear();
            screen.read_line(&mut line)?;
        }
        // Somebody has to go on reading, or it cannot write any more.
        std::thread::spawn(move || std::io::copy(&mut screen, &mut std::io::sink()));
        let door = line.trim_end().trim_end_matches('/').rsplit(':').next().unwrap_or_default();
        let door = door.parse().map_err(Error::other)?;
        Ok((Self { child, door }, folder))
    }

    /// Asks for something, and gives back the whole answer.
    fn ask(&self, how: &str, path: &str, host: &str) -> Result<String> {
        let mut stream = TcpStream::connect(("127.0.0.1", self.door))?;
        write!(stream, "{how} {path} HTTP/1.1\r\nHost: {host}\r\n\r\n")?;
        let mut text = String::new();
        stream.read_to_string(&mut text)?;
        Ok(text)
    }

    /// Opens the page. Nothing comes back when it is sent away.
    fn open(&self, origin: &str) -> Result<Option<AyazOpened>> {
        let mut stream = TcpStream::connect(("127.0.0.1", self.door))?;
        stream.set_read_timeout(Some(Duration::from_secs(20)))?;
        write!(
            stream,
            "GET / HTTP/1.1\r\nHost: localhost:{}\r\nOrigin: {origin}\r\nUpgrade: websocket\r\n\
             Connection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n",
            self.door
        )?;
        let mut stream = BufReader::new(stream);
        let mut head = String::new();
        while !head.ends_with("\r\n\r\n") {
            stream.read_line(&mut head)?;
        }
        let is_open = head.contains("101 Switching Protocols")
            && head.contains("s3pPLMBiTxaQ9kYGzzhZRbK+xOo=");
        Ok(is_open.then_some(AyazOpened { stream }))
    }
}

impl Drop for AyazStanding {
    /// Nobody writes an empty line here, so it is ended.
    fn drop(&mut self) {
        let _ = (self.child.kill(), self.child.wait());
    }
}

/// A page that is open.
struct AyazOpened {
    /// The way to the scripts.
    stream: BufReader<TcpStream>,
}

impl AyazOpened {
    /// Sends one frame, hidden as browsers do it.
    fn send(&mut self, first: u8, text: &str) -> Result<()> {
        let mut frame = vec![first];
        match u8::try_from(text.len()) {
            Ok(length) if length < 126 => frame.push(0x80 | length),
            _ => {
                frame.push(0x80 | 126);
                frame.extend((text.len() as u16).to_be_bytes());
            }
        }
        let mask = [7, 77, 177, 200];
        frame.extend(mask);
        frame.extend(text.bytes().zip(mask.iter().cycle()).map(|(own, mask)| own ^ mask));
        self.stream.get_mut().write_all(&frame)
    }

    /// Says something.
    fn say(&mut self, text: &str) -> Result<()> {
        self.send(0x81, text)
    }

    /// The next frame: what it is, and what it says.
    fn hear(&mut self) -> Result<(u8, String)> {
        let mut head = [0; 2];
        self.stream.read_exact(&mut head)?;
        let length = match head {
            [_, 126] => {
                let mut long = [0; 2];
                self.stream.read_exact(&mut long)?;
                usize::from(u16::from_be_bytes(long))
            }
            [_, short] => usize::from(short),
        };
        let mut bytes = vec![0; length];
        self.stream.read_exact(&mut bytes)?;
        let [first, _] = head;
        Ok((first, String::from_utf8_lossy(&bytes).into_owned()))
    }

    /// Goes on until something is said in which this stands.
    fn until(&mut self, part: &str) -> Result<String> {
        loop {
            let (kind, text) = self.hear()?;
            assert_eq!(kind, 0x81, "It ended before it said {part}");
            assert!(!text.contains("\"mistake\"") || part.contains("mistake"), "{text}");
            if text.contains(part) {
                return Ok(text);
            }
        }
    }
}

/// What everything plays with.
const SCRIPT: &str = include_str!("ayaz_drawn.ayaz");

#[test]
fn only_the_folder_of_the_page_is_given_away() -> Result<()> {
    let (own, _) = AyazStanding::begin("page_given", SCRIPT)?;
    let host = format!("localhost:{}", own.door);
    let page = own.ask("GET", "/", &host)?;
    assert!(page.starts_with("HTTP/1.1 200 OK\r\n") && page.ends_with("<p>Hello</p>"), "{page}");
    assert!(own.ask("GET", "/more/a%20door.css?1", &host)?.contains("text/css"));
    assert!(own.ask("GET", "/ayaz.js", &host)?.contains("class Ayaz {"));
    assert!(own.ask("HEAD", "/", &host)?.ends_with("\r\n\r\n"));
    for path in [
        "/../secret.txt",
        "/more/../../secret.txt",
        "/%2e%2e/secret.txt",
        "/..%5csecret.txt",
        "/.secret",
        "/more",
        "//",
        "/nobody.js",
        "/%zz",
        "secret.txt",
    ] {
        let answer = own.ask("GET", path, &host)?;
        assert!(answer.starts_with("HTTP/1.1 404"), "{path}: {answer}");
    }
    assert!(own.ask("POST", "/", &host)?.starts_with("HTTP/1.1 405"));
    // Another web site that gives its name our address.
    assert!(own.ask("GET", "/", "wolf.example")?.starts_with("HTTP/1.1 403"));
    assert!(own.open("http://wolf.example")?.is_none());
    Ok(())
}

#[test]
fn the_page_does_what_the_scripts_say() -> Result<()> {
    let (own, folder) =
        AyazStanding::begin("page_played", &SCRIPT.replace("1.hour", "10.millisecond"))?;
    let origin = format!("http://localhost:{}", own.door);
    let mut page = own.open(&origin)?.ok_or(Error::other("It was sent away."))?;
    // In two pieces, and with a question between them whether we are still there.
    let first = r#"{"does":[{"at":"@lab.@test","on":"Lamp.shine"}],"notes":[]}"#;
    let (front, end) = first.split_at(20);
    page.send(0x01, front)?;
    page.send(0x89, "still?")?;
    page.send(0x80, end)?;
    assert_eq!(page.hear()?, (0x8A, "still?".to_string()));
    page.until("\"pages\":[{\"file\":\"lab/test/Test.ayaz\"")?;
    page.until("\"begun\":true")?;
    page.say(r#"{"at":"@lab.@test","fire":"lamp.pressed"}"#)?;
    for id in 1..=2 {
        let call = page.until("\"call\":\"Lamp.shine\"")?;
        let wanted = format!("\"at\":\"@lab.@test\",\"id\":{id},");
        assert!(call.contains(&wanted) && call.contains("\"given\":[\"lamp\"]"), "{call}");
        page.say(&format!(r#"{{"done":{id},"is":{}}}"#, id == 1))?;
    }
    // The second time it did not shine.
    let end = page.until("\"step\":\"ended\"")?;
    assert!(end.contains("\"result\":\"flawed\""), "{end}");
    page.send(0x88, "")?;
    // What was said is written down as soon as the page has gone.
    let record = folder.join("record.json");
    for _ in 0..200 {
        if std::fs::read_to_string(&record).is_ok_and(|text| text.ends_with("}\n]\n")) {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    Err(Error::other("Nothing was written down."))
}

#[test]
fn the_page_says_what_is_wrong() -> Result<()> {
    let (own, folder) = AyazStanding::begin("page_wrong", SCRIPT)?;
    let origin = format!("http://localhost:{}", own.door);
    let says = |first: &str| -> Result<String> {
        let mut page = own.open(&origin)?.ok_or(Error::other("It was sent away."))?;
        page.say(first)?;
        let why = page.until("\"mistake\"")?;
        assert_eq!(page.hear()?.0, 0x88);
        Ok(why)
    };
    let why = says(r#"{"does":[],"notes":[]}"#)?;
    assert!(why.contains("Nobody does @lab.@test.Lamp.shine.\\nThe page has to do it"), "{why}");
    let why = says(r#"{"does":[{"at":"","on":"Lamp.shine"}],"notes":[]}"#)?;
    assert!(why.contains("Write new Ayaz('@lab.@test')"), "{why}");
    // Everybody gets the scripts as they lie there now.
    std::fs::write(
        folder.join("src/lab/test/Test.ayaz"),
        SCRIPT.replace("lamp.shine()", "lamp.shin()"),
    )?;
    let why = says(r#"{"does":[],"notes":[]}"#)?;
    assert!(why.contains("Test.ayaz, line "), "{why}");
    Ok(())
}
