use crate::ayaz_example_host::{AyazHostLine, AyazHostNews};
use crate::ayaz_needed::AyazNeeded;
use ayaz_analyzer::AyazReading;
use ayaz_lexer::{AyazNumber, AyazVocabulary};
use ayaz_runtime::{AyazNews, AyazOrder, AyazRefusal, AyazRuntime, AyazTicket, AyazWork};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

/// A piece of Ayaz on a page, and what happens when it is played.
pub struct AyazExample {
    /// The files that it stands for: the place of each inside `src`, and its text.
    files: Vec<(String, String)>,
}

/// What everybody writes on who plays along: the lines, as they stand on a page.
type AyazPaper = Arc<Mutex<Vec<String>>>;
/// The commands that take a while, by how they are written, and which of them are on their way.
type AyazSlow = Arc<Mutex<HashMap<String, AyazTicket>>>;

impl AyazExample {
    /// A script that goes round for ever is watched only for so many steps.
    const MOST: usize = 1000;
    /// Around an example that is only the inside of `work` stands this.
    const PLACE: &str = "rules/page/Example.ayaz";

    /// Makes files out of an example. `shared` is what its page declares for all of them, and
    /// `trigger` is what wakes it up, when it is only the inside of a `work`.
    pub fn new(shared: &str, example: &str, trigger: &str) -> Self {
        let first = example.split([' ', '\n']).next().unwrap_or_default();
        let one = |text: String| Self { files: vec![(Self::PLACE.to_string(), text)] };
        match first {
            // Several files, each with its own address.
            "package" => {
                let parts = example.split("\npackage ").enumerate();
                let files = parts.map(|(at, part)| {
                    let part = part.strip_prefix("package ").unwrap_or(part);
                    let address = part.lines().next().unwrap_or_default().trim();
                    let folder = address.replace(".@", "/").replace('@', "").replace('.', "/");
                    let text = format!("package {}\n", part.trim_end());
                    (format!("{folder}/File{at}.ayaz"), text)
                });
                Self { files: files.collect() }
            }
            // What begins with a declaration is a whole file.
            "type" | "trait" | "def" | "const" => {
                one(format!("package @rules.@page\n\n{example}\n"))
            }
            _ => {
                let example = match first {
                    "script" | "measure" => example.to_string(),
                    _ => Self::around(example, trigger),
                };
                let needed = AyazNeeded::of(shared, &example);
                one(format!("package @rules.@page\n\n{needed}\n\n{example}\n"))
            }
        }
    }

    /// Puts a script around the inside of its `work`.
    fn around(inside: &str, trigger: &str) -> String {
        let inside: Vec<_> = inside.lines().map(|line| format!("      {line}")).collect();
        format!(
            "script Example\n   trigger\n      {trigger}\n   end trigger\n   work\n{}\n   \
             end work\nend script",
            inside.join("\n")
        )
    }

    /// Plays it. The host says what stands in `below`, each line at its time. What happens comes
    /// back as it should stand there.
    pub fn play(&self, below: &str) -> String {
        let words = Arc::new(AyazVocabulary::standard());
        let files = self.files.iter().map(|(file, text)| (file.as_str(), text.as_str()));
        let reading = AyazReading::of(files, &words);
        if let Some(first) = reading.mistakes.first() {
            return format!("error: {}", first.message);
        }
        let paper = AyazPaper::default();
        let mut runtime = AyazRuntime::new(reading.model.into(), words);
        if let Err(AyazRefusal(why)) = Self::tell(&mut runtime, &paper, &AyazHostLine::all(below)) {
            return format!("refused: {why}");
        }
        let lines = paper.lock().unwrap_or_else(PoisonError::into_inner);
        if lines.is_empty() { "No errors.".to_string() } else { lines.join("\n") }
    }

    /// Writes a line with its time in front.
    fn write(paper: &AyazPaper, now: AyazNumber, text: &str) {
        let now = now.rounded(1);
        let zero = if now.contains('.') { "" } else { ".0" };
        paper.lock().unwrap_or_else(PoisonError::into_inner).push(format!("{now}{zero}  {text}"));
    }

    /// Tells the whole story.
    fn tell(
        runtime: &mut AyazRuntime,
        paper: &AyazPaper,
        host: &[AyazHostLine],
    ) -> Result<(), AyazRefusal> {
        let slow = Self::listen(runtime, paper, host);
        // What is not so at the very beginning, the host has written before anybody looks.
        let is_first = |own: &&AyazHostLine| own.seconds() == 0.0 && own.said.starts_with("not ");
        let first = host.iter().take_while(is_first).count();
        for line in host.iter().take(first) {
            Self::write(paper, runtime.now(), &format!("> {}", line.said));
            runtime.say(&line.said)?;
        }
        runtime.start()?;
        for line in host.iter().skip(first) {
            let left = line.seconds() - runtime.now().to_float();
            if left > 0.0 {
                runtime.advance(Duration::try_from_secs_f64(left).unwrap_or_default())?;
            }
            Self::write(paper, runtime.now(), &format!("> {}", line.said));
            if let Err(AyazRefusal(why)) = Self::say(runtime, &slow, line) {
                Self::write(paper, runtime.now(), &format!("refused: {why}"));
            }
            runtime.advance(Duration::ZERO)?;
        }
        for _ in 0..Self::MOST {
            if !runtime.advance_to_next()? {
                break;
            }
        }
        Ok(())
    }

    /// Writes down whatever the scripts do. A command is done at once, unless the page says when.
    fn listen(runtime: &mut AyazRuntime, paper: &AyazPaper, host: &[AyazHostLine]) -> AyazSlow {
        let slow: HashSet<_> =
            host.iter().filter_map(|own| Some(own.news()?.0.to_string())).collect();
        let (open, writes) = (AyazSlow::default(), paper.clone());
        let begun = open.clone();
        runtime.on_others(move |runtime: &mut AyazRuntime, order: &AyazOrder| {
            let name = runtime.model().offer(order.offer).map(|own| own.name.text.clone());
            let given: Vec<_> = order.given.iter().skip(1).map(ToString::to_string).collect();
            let name = name.unwrap_or_default();
            let what = format!("{}.{name}({})", order.owner(), given.join(", "));
            Self::write(&writes, runtime.now(), &what);
            if !slow.contains(&what) {
                return AyazWork::Done;
            }
            begun.lock().unwrap_or_else(PoisonError::into_inner).insert(what, order.ticket);
            AyazWork::Later
        });
        let writes = paper.clone();
        runtime.listen(move |now, news| match news {
            AyazNews::Ended { script, about, result, why } => {
                let about = about.as_ref().map(|who| format!(" ({who})")).unwrap_or_default();
                let result = format!("{result:?}").to_lowercase();
                Self::write(&writes, now, &format!("[{script}{about} {result}]"));
                let why = why.iter().map(|own| format!("     {}", Self::without_lines(own)));
                writes.lock().unwrap_or_else(PoisonError::into_inner).extend(why);
            }
            AyazNews::Missed(what) => Self::write(&writes, now, &format!("nobody knows: {what}")),
            AyazNews::Late(what) => {
                Self::write(&writes, now, &format!("late: {}", Self::without_lines(what)));
            }
        });
        open
    }

    /// Nobody sees the number of a line on the page, because only a part of the file stands there.
    fn without_lines(why: &str) -> String {
        let mut parts = why.split("line ");
        let mut text = parts.next().unwrap_or_default().to_string();
        for part in parts {
            let rest = part.trim_start_matches(|own: char| own.is_ascii_digit());
            match rest.strip_prefix(", ").filter(|_| rest.len() < part.len()) {
                Some(rest) => text += rest,
                None => text += &format!("line {part}"),
            }
        }
        text
    }

    /// Says what the host says.
    fn say(
        runtime: &mut AyazRuntime,
        slow: &AyazSlow,
        line: &AyazHostLine,
    ) -> Result<(), AyazRefusal> {
        if let Some((question, things)) = line.things() {
            let owner = question.split('.').next().unwrap_or_default();
            let end = format!(".{owner}");
            // The page speaks of him by his short name, and here it is said where he is at home.
            let all = runtime.model().symbols().map(|(_, own)| own.address());
            let home = all.filter_map(|own| own.strip_suffix(&end).map(str::to_string)).next();
            let mut home = runtime.at(home.as_deref().unwrap_or_default());
            return home.set_things(&format!("{question}()"), &things);
        }
        let Some((command, news)) = line.news() else { return runtime.say(&line.said) };
        if news == AyazHostNews::Never {
            return Ok(());
        }
        let ticket = slow.lock().unwrap_or_else(PoisonError::into_inner).get(command).copied();
        let ticket = ticket.ok_or_else(|| AyazRefusal("nobody gave this command".to_string()))?;
        match news {
            AyazHostNews::Tells(event) => runtime.tell(ticket, &event)?,
            AyazHostNews::Over(work) => runtime.finish(ticket, work),
            AyazHostNews::Never => {}
        }
        Ok(())
    }
}
