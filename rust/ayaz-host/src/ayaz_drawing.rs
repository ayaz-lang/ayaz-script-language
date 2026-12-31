use crate::ayaz_drawing_writing::AyazDrawn;
use crate::ayaz_hearing::AyazHeard;
use crate::ayaz_json::AyazJson;
use crate::ayaz_json_reader::AyazJsonReader;
use ayaz_language_service::AyazChart;
use ayaz_runtime::{AyazRuntime, AyazStep};
use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Shows an editor what happens while a project runs, and hears what somebody says in the drawing.
/// It is for trying things out, and never for a game that others play.
///
/// The editor listens on this computer and says where: `127.0.0.1:4711/K3Y`. Behind the stroke
/// stands a word that only it knows. It is said first, so that no other program can pretend to be
/// us.
///
/// Then goes one piece of JSON in each line. There: `{"source":…,"charts":[…]}` once, and then the
/// steps, `{"asks":[…]}` and `{"pace":…}`. Back come `{"hold":true}` or `false`, `{"step":true}`,
/// `{"say":"horse.arrived"}` and `{"stop":true}`.
#[derive(Clone)]
pub struct AyazDrawing {
    /// The way to the editor. It is empty as soon as the editor is gone.
    stream: Arc<Mutex<Option<TcpStream>>>,
    /// What was asked when it was told last. It is told again only when it is another.
    asks: String,
    /// How the time stood then.
    pace: String,
}

impl AyazDrawing {
    /// An editor that does not even listen for so long does not listen at all.
    const PATIENCE: Duration = Duration::from_secs(5);

    /// Calls the editor. Nothing comes back when nobody is there.
    pub fn open(address: &str, tell: Sender<AyazHeard>) -> Option<Self> {
        let (address, key) = address.split_once('/')?;
        let address: SocketAddr = address.parse().ok()?;
        // What somebody plays goes to nobody outside of this computer.
        if !address.ip().is_loopback() {
            return None;
        }
        let stream = TcpStream::connect_timeout(&address, Self::PATIENCE).ok()?;
        // One step is a short line, and nobody shall wait until more of them have come together.
        stream.set_nodelay(true).ok()?;
        stream.set_write_timeout(Some(Self::PATIENCE)).ok()?;
        let hears = stream.try_clone().ok()?;
        let stream = Arc::new(Mutex::new(Some(stream)));
        let own = Self { stream, asks: String::new(), pace: String::new() };
        own.send(&AyazJson::object([("key", key.into())]));
        std::thread::spawn(move || {
            Self::listen(hears, &tell);
            let _ = tell.send(AyazHeard::Gone);
        });
        Some(own)
    }

    /// Hears what somebody says in the drawing, until the editor is gone.
    fn listen(stream: TcpStream, tell: &Sender<AyazHeard>) {
        for line in BufReader::new(stream).lines().map_while(Result::ok) {
            let heard = AyazJsonReader::read(&line).and_then(|message| Self::heard(&message));
            // What nobody understands is passed over; the next line may be right again.
            if heard.is_some_and(|heard| tell.send(heard).is_err()) {
                return;
            }
        }
    }

    /// What is meant by a message.
    fn heard(message: &AyazJson) -> Option<AyazHeard> {
        if message.get("stop") != &AyazJson::Null {
            return Some(AyazHeard::Stop);
        }
        if let AyazJson::Truth(is_held) = message.get("hold") {
            return Some(AyazHeard::Hold(*is_held));
        }
        if message.get("step") != &AyazJson::Null {
            return Some(AyazHeard::Step);
        }
        let said = message.get("say").text();
        (!said.is_empty()).then(|| AyazHeard::Said(said.to_string()))
    }

    /// Sends one line. Whoever closes the drawing does not stop the scripts.
    fn send(&self, message: &AyazJson) {
        let Ok(mut stream) = self.stream.lock() else { return };
        let line = format!("{message}\n");
        if stream.as_mut().is_some_and(|own| own.write_all(line.as_bytes()).is_err()) {
            *stream = None;
        }
    }

    /// Shows all scripts. It is called before the start.
    pub fn begin(&self, charts: &[AyazChart], source: &Path) {
        self.send(&AyazDrawn::project(charts, source));
    }

    /// Shows one step.
    pub fn step(&self, step: &AyazStep) {
        self.send(&AyazDrawn::step(step));
    }

    /// Shows what the scripts listen for now and how the time stands, when it is not as it was.
    pub fn show(&mut self, runtime: &mut AyazRuntime) {
        if runtime.has_moved() {
            let asks = AyazDrawn::asks(&runtime.asks());
            let now = asks.to_string();
            if now != self.asks {
                self.asks = now;
                self.send(&asks);
            }
        }
        let pace = AyazDrawn::pace(&runtime.pace());
        let now = pace.to_string();
        if now != self.pace {
            self.pace = now;
            let pace = pace.with("now", AyazDrawn::number(runtime.now()));
            self.send(&AyazJson::object([("pace", pace)]));
        }
    }
}
