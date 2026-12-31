use crate::ayaz_pen::AyazPen;
use ayaz_lexer::{AyazNumber, AyazVocabulary};
use ayaz_runtime::AyazNews;
use std::io::{IsTerminal, Write};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

/// The only door to the screen. When nobody reads there any more, as in `ayaz run first | head`,
/// that is no reason to fall over.
pub struct AyazScreen;

impl AyazScreen {
    /// What was asked for.
    pub fn write(text: &str) {
        let _ = writeln!(std::io::stdout().lock(), "{text}");
    }

    /// What went wrong. It goes another way, so that a program can tell the two apart.
    pub fn warn(text: &str) {
        let _ = writeln!(std::io::stderr().lock(), "{text}");
    }

    /// A line with the time of the scripts in front: `2.0  horse drinks.`
    pub fn line(now: AyazNumber, text: &str) {
        Self::write(&Self::pen().line(now, text));
    }

    /// Somebody says something: `2.0  old_guard: Who is there?`
    pub fn says(now: AyazNumber, who: &str, text: &str) {
        Self::write(&Self::pen().who(now, who, ": ", text));
    }

    /// Somebody is told to do something: `2.0  horse.walk_to(stable)`
    pub fn told(now: AyazNumber, who: &str, what: &str) {
        Self::write(&Self::pen().who(now, who, ".", what));
    }

    /// Somebody has said something to the scripts: `2.0  > gate.knocked`
    pub fn heard(now: AyazNumber, line: &str) {
        Self::write(&Self::pen().heard(now, line));
    }

    /// Some news: `2.0  [Feed flawless]`
    pub fn news(now: AyazNumber, news: &AyazNews, words: &AyazVocabulary) {
        Self::write(&Self::pen().news(now, news, words));
    }

    /// The pen for this screen. It is chosen once, because nobody changes his screen in between.
    fn pen() -> AyazPen {
        static IS_COLOURED: OnceLock<bool> = OnceLock::new();
        AyazPen { is_coloured: *IS_COLOURED.get_or_init(Self::shows_colours) }
    }

    /// Whether colours would be seen. In a file they would only be odd signs. Whoever wants none
    /// anywhere sets `NO_COLOR`, as many programs know it.
    fn shows_colours() -> bool {
        let wants_none = std::env::var_os("NO_COLOR").is_some_and(|own| !own.is_empty());
        let knows_none = std::env::var_os("TERM").is_some_and(|own| own == "dumb");
        let is_seen = std::io::stdout().is_terminal() && !wants_none && !knows_none;
        is_seen && (!cfg!(windows) || Self::wake_windows())
    }

    /// The window of Windows knows colours, but somebody has to switch them on. Its own `cmd` does
    /// that whenever it starts, and leaves them on; so an empty command is enough. If it cannot be
    /// started, there are no colours.
    fn wake_windows() -> bool {
        let mut command = Command::new("cmd");
        command.args(["/c", ""]).stdin(Stdio::null());
        command.status().is_ok()
    }
}
