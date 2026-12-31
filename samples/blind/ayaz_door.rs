//! Stands at the door for the browser. It is as small as a server can be, for one's own computer
//! only: nobody else reaches it.
//!
//! | The browser asks for | It gets |
//! |---|---|
//! | `/` | the page |
//! | `/new/42` | a new game in level 42, or in any level when no number stands there |
//! | `/next/3` | the next try of game 3; only now it is played |

use crate::ayaz_game::AyazGame;
use crate::ayaz_level::AyazLevel;
use crate::ayaz_record::beginning;
use ayaz_host::{AyazBrowser, AyazHeard, AyazHearing, AyazJson, AyazKeyboard, AyazScreen};
use ayaz_runtime::AyazRefusal;
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::time::{Duration, SystemTime};

/// The door, and all games behind it.
pub struct AyazDoor {
    /// The page.
    page: &'static str,
    /// Every page that is open has a game of its own.
    games: BTreeMap<usize, AyazGame>,
    /// The number of the next game.
    next: usize,
}

impl AyazDoor {
    /// The doors that it tries, one after the other. `ayaz serve` has those before.
    const DOORS: std::ops::RangeInclusive<u16> = 1217..=1226;
    /// So many games are kept. The oldest one goes when there are more.
    const MOST: usize = 16;
    /// Who has knocked and says nothing for so long is sent away.
    const PATIENCE: Duration = Duration::from_secs(5);
    /// Whoever asks for more than so many letters wants nothing good.
    const LONGEST: u64 = 16_384;

    /// Opens the browser, and stands there until somebody writes an empty line.
    pub fn open(page: &'static str) -> Result<(), AyazRefusal> {
        let mut doors = Self::DOORS;
        let free = doors.find_map(|door| TcpListener::bind((Ipv4Addr::LOCALHOST, door)).ok());
        let listens = free.ok_or_else(|| AyazRefusal("All doors are taken.".to_string()))?;
        let door = listens.local_addr().map(|own| own.port());
        let door = door.map_err(|why| AyazRefusal(why.to_string()))?;
        let address = format!("http://127.0.0.1:{door}/");
        AyazScreen::write(&format!("He tries at {address}"));
        AyazScreen::write("An empty line ends.");
        let own = Self {
            page,
            games: BTreeMap::new(),
            next: 1,
        };
        std::thread::spawn(move || own.stand(&listens));
        if !AyazBrowser::open(&address) {
            AyazScreen::write("Open it yourself; I found no browser.");
        }
        let hearing = AyazHearing::new();
        AyazKeyboard::listen(hearing.way_in());
        // Without a keyboard nobody can write a line, and it stands there until it is ended.
        while hearing.next(Self::PATIENCE) != Some(AyazHeard::End) || !AyazKeyboard::is_a_person() {
        }
        Ok(())
    }

    /// Answers one after the other. A try takes some thousandths of a second, so nobody waits long.
    fn stand(mut self, listens: &TcpListener) {
        for stream in listens.incoming().flatten() {
            let _ = stream.set_read_timeout(Some(Self::PATIENCE));
            let _ = stream.set_write_timeout(Some(Self::PATIENCE));
            if let Some(path) = Self::asked(&stream) {
                self.answer(&stream, &path);
            }
        }
    }

    /// What the browser asks for. The other lines of its letter mean nothing here, but one has to
    /// read them, or some browsers believe that nobody has listened.
    fn asked(stream: &TcpStream) -> Option<String> {
        let mut lines = BufReader::new(stream.take(Self::LONGEST)).lines();
        let first = lines.next()?.ok()?;
        let _ = lines.find(|line| !line.as_ref().is_ok_and(|own| !own.is_empty()));
        first.split(' ').nth(1).map(str::to_string)
    }

    /// Gives him what he asked for.
    fn answer(&mut self, stream: &TcpStream, path: &str) {
        let mut parts = path.trim_start_matches('/').split('/');
        let (what, number) = (parts.next(), parts.next().and_then(|own| own.parse().ok()));
        let answer = match what {
            Some("") => return Self::give(stream, "200 OK", "text/html", self.page),
            Some("new") => self.begin(number),
            Some("next") => self.go_on(number),
            _ => return Self::give(stream, "404 Not Found", "text/plain", ""),
        };
        let answer = match answer {
            Ok(own) => own,
            Err(AyazRefusal(why)) => AyazJson::object([("why", why.into())]),
        };
        Self::give(stream, "200 OK", "application/json", &answer.to_string());
    }

    /// A new game.
    fn begin(&mut self, number: Option<usize>) -> Result<AyazJson, AyazRefusal> {
        let number = number.and_then(|own| u32::try_from(own).ok());
        let number = number.filter(|own| (AyazLevel::FIRST..=AyazLevel::LAST).contains(own));
        let game = AyazGame::new(number.unwrap_or_else(Self::any))?;
        let answer = beginning(&game.level).with("game", self.next);
        self.games.insert(self.next, game);
        self.next += 1;
        if self.games.len() > Self::MOST {
            self.games.pop_first();
        }
        Ok(answer)
    }

    /// The next try of a game. Nothing comes back when it is over.
    fn go_on(&mut self, number: Option<usize>) -> Result<AyazJson, AyazRefusal> {
        let game = number.and_then(|own| self.games.get_mut(&own));
        let game = game.ok_or_else(|| AyazRefusal("This game is gone.".to_string()))?;
        let own = game.next()?;
        Ok(own.map_or(AyazJson::Null, |own| own.written()))
    }

    /// Any number. The clock never says the same twice.
    fn any() -> u32 {
        let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
        let now = now.map(|own| own.as_micros()).unwrap_or_default();
        let many = u128::from(AyazLevel::LAST - AyazLevel::FIRST);
        // The last digits of a clock often go in steps, so they are shaken once.
        let shaken = now.wrapping_mul(0x9E37_79B9) >> 7;
        AyazLevel::FIRST + 1 + u32::try_from(shaken % many).unwrap_or_default()
    }

    /// Writes an answer.
    fn give(mut stream: &TcpStream, how: &str, kind: &str, text: &str) {
        let long = text.len();
        let _ = write!(
            stream,
            "HTTP/1.1 {how}\r\nContent-Type: {kind}; charset=utf-8\r\nContent-Length: {long}\r\n\
             Cache-Control: no-store\r\nConnection: close\r\n\r\n{text}"
        );
    }
}
