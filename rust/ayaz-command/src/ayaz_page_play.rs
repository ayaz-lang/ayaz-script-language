use crate::ayaz_page_calls::AyazPageCalls;
use crate::ayaz_socket::AyazSocket;
use ayaz_host::{
    AyazHeard, AyazHearing, AyazJson, AyazJsonReader, AyazProgram, AyazScreen, AyazSession,
};
use ayaz_runtime::{AyazNews, AyazRefusal};
use std::io::BufReader;
use std::net::TcpStream;
use std::path::Path;
use std::time::Duration;

/// Runs the scripts for whoever has opened the page. When he leaves, they end.
pub struct AyazPagePlay<'a> {
    /// The page.
    pub socket: AyazSocket,
    /// The project. It is read anew for everybody, so whoever has changed it sees it at once.
    pub folder: &'a Path,
    /// Where an editor listens, that wants to draw it.
    pub draw: Option<String>,
    /// Where to write down all that was said.
    pub record: Option<&'a Path>,
}

impl AyazPagePlay<'_> {
    /// So long the page may take to say goodbye.
    const PATIENCE: Duration = Duration::from_secs(2);

    /// Runs until the page is closed, or until somebody ends it in the drawing.
    pub fn run(self, hears: BufReader<TcpStream>) {
        let (hearing, left) = (AyazHearing::new(), AyazHearing::new());
        let (tell, gone, socket) = (hearing.way_in(), left.way_in(), self.socket.clone());
        std::thread::spawn(move || {
            let mut hears = hears;
            while let Some(line) = socket.hear(&mut hears) {
                let Some(message) = AyazJsonReader::read(&line) else { break };
                if tell.send(AyazHeard::Page(message)).is_err() {
                    break;
                }
            }
            // One hears it who still plays, and one who only waits for the end.
            let _ = (tell.send(AyazHeard::Left), gone.send(AyazHeard::Left));
        });
        let calls = AyazPageCalls::new(self.socket.clone(), self.record.is_some());
        // Nobody shall look at a dark page and not know why.
        if let Err(AyazRefusal(why)) = self.play(&calls, hearing) {
            AyazScreen::write(&why);
            self.socket.say(&AyazJson::object([("mistake", why.into())]));
        }
        self.socket.leave();
        left.next(Self::PATIENCE);
        if let (Some(file), Some(kept)) = (self.record, calls.kept()) {
            match std::fs::write(file, kept) {
                Ok(()) => AyazScreen::write(&format!("Written down: {}", file.display())),
                Err(why) => AyazScreen::warn(&format!("{}: {why}", file.display())),
            }
        }
    }

    /// The scripts, from the beginning to the end.
    fn play(&self, calls: &AyazPageCalls, hearing: AyazHearing) -> Result<(), AyazRefusal> {
        // The first thing that a page says is what it does, and what is so from the beginning.
        let first = loop {
            match hearing.next(AyazSession::LONGEST) {
                Some(AyazHeard::Page(first)) => break first,
                Some(AyazHeard::Left) => return Ok(()),
                _ => {}
            }
        };
        let program = AyazProgram::read(self.folder).map_err(|why| AyazRefusal(why.text()))?;
        let pages = program.pages.iter().map(|(file, text)| {
            AyazJson::object([("file", file.as_str().into()), ("text", text.as_str().into())])
        });
        calls.say(&AyazJson::object([("pages", AyazJson::list(pages))]));
        let own = calls.clone();
        let watch = Box::new(move |step: &_| own.step(step));
        let mut session = AyazSession::new(program, hearing, self.draw.as_deref(), Some(watch));
        for own in first.get("does").all() {
            calls.give(&mut session.runtime, own)?;
        }
        let own = calls.clone();
        session.runtime.listen(move |_, news| {
            // A script that sleeps because nobody has told it something shall not sleep in silence.
            if let AyazNews::Missed(what) = news {
                AyazScreen::write(&format!("nobody knows: {what}"));
                own.say(&AyazJson::object([("missed", what.as_str().into())]));
            }
        });
        for note in first.get("notes").all() {
            calls.hear(&mut session.runtime, note)?;
        }
        let done = Self::go(&mut session, calls);
        session.runtime.stop();
        done
    }

    /// They run, and the page speaks to them.
    fn go(session: &mut AyazSession, calls: &AyazPageCalls) -> Result<(), AyazRefusal> {
        session.begin().map_err(|AyazRefusal(why)| {
            let what = "The page has to do it: world.on('Type.function', ...)";
            AyazRefusal(format!("{why}\n{what}"))
        })?;
        calls.say(&AyazJson::object([("begun", true.into()), ("now", 0.into())]));
        while !session.runtime.is_stopped() {
            match session.next(AyazSession::LONGEST)? {
                None => {}
                Some(AyazHeard::Left) => break,
                Some(AyazHeard::Page(message)) => calls.hear(&mut session.runtime, &message)?,
                Some(heard) => session.hear(&heard),
            }
            session.follow()?;
        }
        Ok(())
    }
}
