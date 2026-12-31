//! Whatever a program needs that lets scripts run on this computer. The engine never looks outside:
//! it knows no file, no clock and no keyboard. Here it gets them.
//!
//! The command `ayaz` is made with it, and `samples/evening` shows how small a game around it can
//! be. Whoever has a clock and a window of his own needs only `ayaz-runtime`, and takes from here
//! what he likes.
//!
//! Whoever wants to read it all begins with `AyazProgram`, which reads a project, and goes on to
//! `AyazSession`, which runs it.

/// The program on the page about the host is built with every test, so it can never be a wrong one.
#[cfg(doctest)]
#[doc = include_str!("../../../docs/host.md")]
struct AyazHostPage;

/// Opens a page in the browser.
mod ayaz_browser;
/// Shows an editor what happens.
mod ayaz_drawing;
/// How that is written.
mod ayaz_drawing_writing;
/// The files of a project.
mod ayaz_folder;
/// Hears all who speak while a project runs.
mod ayaz_hearing;
/// How editors and pages write what they say.
mod ayaz_json;
/// Reads that.
mod ayaz_json_reader;
/// What somebody writes on the keyboard.
mod ayaz_keyboard;
/// How the lines for the screen are made, with colours and without.
mod ayaz_pen;
/// A project in which nothing is wrong.
mod ayaz_program;
/// What is written on the screen.
mod ayaz_screen;
/// The scripts, on the clock of this computer.
mod ayaz_session;

pub use ayaz_browser::AyazBrowser;
pub use ayaz_drawing::AyazDrawing;
pub use ayaz_drawing_writing::AyazDrawn;
pub use ayaz_folder::AyazFolder;
pub use ayaz_hearing::{AyazHeard, AyazHearing};
pub use ayaz_json::AyazJson;
pub use ayaz_json_reader::AyazJsonReader;
pub use ayaz_keyboard::AyazKeyboard;
pub use ayaz_program::{AyazNoProgram, AyazProgram};
pub use ayaz_screen::AyazScreen;
pub use ayaz_session::{AyazSession, AyazWatch};
