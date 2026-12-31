use crate::ayaz_handshake::AyazHandshake;
use crate::ayaz_page_folder::AyazPageFolder;
use crate::ayaz_page_play::AyazPagePlay;
use crate::ayaz_request::AyazRequest;
use crate::ayaz_socket::AyazSocket;
use ayaz_host::{AyazBrowser, AyazHeard, AyazHearing, AyazKeyboard, AyazScreen, AyazSession};
use std::io::{BufReader, Write};
use std::net::{Ipv4Addr, Ipv6Addr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Gives the folder `page` of a project to the browser and runs its scripts for it. Every function
/// that a script calls is done by the page, in JavaScript; see `page/ayaz.js`.
///
/// It is for one's own computer: nobody else reaches it.
pub struct AyazServe {
    /// The project.
    pub folder: PathBuf,
    /// What the browser gets.
    pub page: AyazPageFolder,
    /// Where an editor listens, that wants to draw it. The first one who opens the page is drawn.
    pub draw: Mutex<Option<String>>,
    /// Where to write down all that was said.
    pub record: Option<PathBuf>,
}

impl AyazServe {
    /// The door where it stands, and the last one that it tries when another one stands there.
    const DOORS: std::ops::RangeInclusive<u16> = 1206..=1216;
    /// Who has knocked and says nothing for so long is sent away.
    const PATIENCE: Duration = Duration::from_secs(10);

    /// Stands there until somebody writes an empty line. The answer is no when all doors are taken.
    pub fn run(self, is_quiet: bool) -> bool {
        let Some((door, listens)) = Self::open() else {
            let (first, last) = (Self::DOORS.start(), Self::DOORS.end());
            AyazScreen::warn(&format!("All doors from {first} to {last} are taken."));
            return false;
        };
        let address = format!("http://localhost:{door}/");
        AyazScreen::write(&format!("The page is at {address}"));
        AyazScreen::write("Change a page, save it, and begin there again. An empty line ends.");
        let own = Arc::new(self);
        for listens in listens {
            let own = own.clone();
            std::thread::spawn(move || {
                for stream in listens.incoming().map_while(Result::ok) {
                    let own = own.clone();
                    std::thread::spawn(move || own.answer(stream, door));
                }
            });
        }
        if !is_quiet && !AyazBrowser::open(&address) {
            AyazScreen::write("Open it yourself; I found no browser.");
        }
        let hearing = AyazHearing::new();
        AyazKeyboard::listen(hearing.way_in());
        loop {
            // Without a keyboard nobody can write a line, and it stands there until it is ended.
            let heard = hearing.next(AyazSession::LONGEST);
            if heard == Some(AyazHeard::End) && AyazKeyboard::is_a_person() {
                return true;
            }
        }
    }

    /// Looks for a door. `localhost` has two addresses, an old one and a new one, and a browser may
    /// try either; on some computers there is only the old one.
    fn open() -> Option<(u16, Vec<TcpListener>)> {
        for door in Self::DOORS {
            let old = TcpListener::bind((Ipv4Addr::LOCALHOST, door));
            let new = TcpListener::bind((Ipv6Addr::LOCALHOST, door));
            let is_taken = |own: &std::io::Result<TcpListener>| {
                own.as_ref().is_err_and(|why| why.kind() == std::io::ErrorKind::AddrInUse)
            };
            if old.is_ok() && !is_taken(&new) {
                return Some((door, [old, new].into_iter().flatten().collect()));
            }
            AyazScreen::write(&format!("Another one still stands at http://localhost:{door}/"));
        }
        None
    }

    /// Answers one who knocks.
    fn answer(&self, stream: TcpStream, door: u16) {
        let _ = stream.set_read_timeout(Some(Self::PATIENCE));
        let _ = (stream.set_write_timeout(Some(Self::PATIENCE)), stream.set_nodelay(true));
        let Ok(says) = stream.try_clone() else { return };
        let mut hears = BufReader::new(stream);
        let Some(asked) = AyazRequest::read(&mut hears) else { return };
        // Another web site can give its own name our address. Then the browser says that name here.
        let host = asked.head("host");
        if ![format!("localhost:{door}"), format!("127.0.0.1:{door}")].iter().any(|own| own == host)
        {
            Self::give(&says, "403 Forbidden", "text/plain", b"", true);
        } else if asked.head("upgrade").eq_ignore_ascii_case("websocket") {
            // And one that is open in the same browser has nothing to say here either.
            if asked.head("origin") == format!("http://{host}") {
                self.play(says, hears, asked.head("sec-websocket-key"));
            } else {
                Self::give(&says, "403 Forbidden", "text/plain", b"", true);
            }
        } else if !["GET", "HEAD"].contains(&asked.method.as_str()) {
            Self::give(&says, "405 Method Not Allowed", "text/plain", b"", true);
        } else if let Some(file) = self.page.find(&asked.path) {
            Self::give(&says, "200 OK", file.kind, &file.bytes, asked.method == "GET");
        } else {
            Self::give(&says, "404 Not Found", "text/plain", b"", true);
        }
    }

    /// Gives something to the browser. It keeps nothing, so a page that was changed is seen at
    /// once.
    fn give(mut stream: &TcpStream, how: &str, kind: &str, bytes: &[u8], is_wanted: bool) {
        let head = format!(
            "HTTP/1.1 {how}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: \
             no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
            bytes.len()
        );
        // When it is gone, it does not want it any more.
        let _ = stream.write_all(head.as_bytes());
        if is_wanted {
            let _ = stream.write_all(bytes);
        }
    }

    /// Somebody has opened the page, and gets the scripts for himself.
    fn play(&self, mut says: TcpStream, hears: BufReader<TcpStream>, key: &str) {
        let answer = format!(
            "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\
             Sec-WebSocket-Accept: {}\r\n\r\n",
            AyazHandshake::answer(key)
        );
        // From here on nobody has to say anything for as long as he likes.
        if says.write_all(answer.as_bytes()).is_err() || says.set_read_timeout(None).is_err() {
            return;
        }
        let draw = self.draw.lock().ok().and_then(|mut draw| draw.take());
        let (socket, record) = (AyazSocket::new(says), self.record.as_deref());
        AyazPagePlay { socket, folder: &self.folder, draw, record }.run(hears);
    }
}
