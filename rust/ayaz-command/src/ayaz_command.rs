//! The command `ayaz`. The engine never looks outside, so somebody has to do it: this one opens the
//! files, looks at the clock, hears the keyboard and writes on the screen. It decides nothing about
//! the language.
//!
//! ```text
//! ayaz check first     reads the project and finds what is wrong
//! ayaz run first       runs it here, and you say what happens
//! ayaz serve first     gives its folder `page` to the browser, which does what the scripts say
//! ayaz lsp             speaks with an editor
//! ```
//!
//! Whoever wants to read it all begins here, and then goes to `ayaz_play.rs`. For the editor it
//! begins in `ayaz_server.rs`, and for a page in `ayaz_serve.rs`.

/// Answers what an editor asks about a page.
mod ayaz_answer;
/// The same for somebody who writes.
mod ayaz_answer_writing;
/// The colours for which an editor asks.
mod ayaz_colour;
/// Shakes hands with a browser.
mod ayaz_handshake;
/// Hands the orders of the scripts to a page.
mod ayaz_page_calls;
/// What the browser gets.
mod ayaz_page_folder;
/// Runs the scripts for whoever has opened the page.
mod ayaz_page_play;
/// Runs a project for somebody who sits in front of it.
mod ayaz_play;
/// What a browser wants.
mod ayaz_request;
/// Gives a page to the browser.
mod ayaz_serve;
/// Speaks with an editor.
mod ayaz_server;
/// The projects that are open in an editor.
mod ayaz_shelf;
/// Speaks with a page while it is open.
mod ayaz_socket;
/// Carries the messages.
mod ayaz_talk;
/// Files as an editor calls them.
mod ayaz_uri;

use ayaz_analyzer::AyazDeclaration;
use ayaz_host::{AyazNoProgram, AyazProgram, AyazScreen};
use ayaz_lexer::AyazVocabulary;
use ayaz_page_folder::AyazPageFolder;
use ayaz_play::AyazPlay;
use ayaz_serve::AyazServe;
use ayaz_server::AyazServer;
use std::path::Path;
use std::process::ExitCode;

/// What one can type.
const HELP: &str = "\
ayaz check <folder>   reads a project, its folder or its src, and finds what is wrong
ayaz run <folder>     runs it here; you say what happens
ayaz serve <folder>   gives its folder \"page\" to the browser, which does what the scripts say
                      --record <file> writes down what they said, --quiet opens no browser
ayaz lsp              speaks with an editor (Language Server Protocol)

Behind run and serve: --draw <address>, and an editor that listens there draws it.";

/// All is well.
const WELL: u8 = 0;
/// Something is wrong in the project.
const WRONG: u8 = 1;
/// The command was not understood, or a file cannot be opened.
const NOT_UNDERSTOOD: u8 = 2;

/// Begins here. Whoever calls it from a program gets a number: 0 when all is well, 1 when something
/// is wrong in the project, and 2 when it could not even be read.
fn main() -> ExitCode {
    let said: Vec<_> = std::env::args_os().skip(1).collect();
    let words: Vec<_> = said.iter().map(|word| word.to_string_lossy()).collect();
    let words: Vec<_> = words.iter().map(|word| word.as_ref()).collect();
    let code = match (words.as_slice(), said.get(1)) {
        (["check", _], Some(folder)) => read(Path::new(folder), check),
        (["run", _], Some(folder)) => read(Path::new(folder), |own| run(own, None)),
        (["run", _, "--draw", to], Some(folder)) => {
            read(Path::new(folder), |own| run(own, Some(to)))
        }
        (["serve", _, wishes @ ..], Some(folder)) => serve(Path::new(folder), wishes),
        // From here on only messages go to the screen.
        (["lsp", ..], _) => {
            AyazServer::run(AyazVocabulary::standard());
            WELL
        }
        (["help" | "--help" | "-h"], _) => {
            AyazScreen::write(HELP);
            WELL
        }
        _ => not_understood(),
    };
    ExitCode::from(code)
}

/// Shows what one can type.
fn not_understood() -> u8 {
    AyazScreen::warn(HELP);
    NOT_UNDERSTOOD
}

/// Reads a project, and goes on with it when nothing is wrong. Otherwise all that is wrong is
/// shown.
fn read(folder: &Path, then: impl FnOnce(AyazProgram) -> u8) -> u8 {
    match AyazProgram::read(folder) {
        Ok(program) => then(program),
        Err(why) => {
            AyazScreen::warn(&why.text());
            if matches!(why, AyazNoProgram::Unread(_)) { NOT_UNDERSTOOD } else { WRONG }
        }
    }
}

/// Nothing is wrong. What the scripts are meant to do is shown too, because only a person can say
/// whether they do it.
fn check(program: AyazProgram) -> u8 {
    AyazScreen::write("No errors.");
    for (_, symbol) in program.model.symbols() {
        let AyazDeclaration::Script(script) = &symbol.declaration else { continue };
        if script.intent.is_empty() {
            continue;
        }
        let lines =
            script.intent.iter().map(|own| format!("   - {}", own.replace('\n', "\n     ")));
        let lines: Vec<_> = lines.collect();
        AyazScreen::write(&format!("\n{} is meant to:\n{}", script.name, lines.join("\n")));
    }
    WELL
}

/// Runs it until nobody writes any more. An editor may draw it meanwhile.
fn run(program: AyazProgram, draw: Option<&str>) -> u8 {
    match AyazPlay::new(program, draw).run() {
        Ok(()) => WELL,
        Err(why) => {
            AyazScreen::warn(&why.0);
            WRONG
        }
    }
}

/// Gives the page to the browser.
fn serve(folder: &Path, mut wishes: &[&str]) -> u8 {
    let (mut is_quiet, mut draw, mut record) = (false, None, None);
    loop {
        wishes = match wishes {
            [] => break,
            ["--quiet", rest @ ..] => {
                is_quiet = true;
                rest
            }
            ["--draw", to, rest @ ..] => {
                draw = Some(to.to_string());
                rest
            }
            ["--record", file, rest @ ..] => {
                record = Some(file.into());
                rest
            }
            _ => return not_understood(),
        }
    }
    // What is wrong in the scripts the page shows too, and whoever has mended it begins there
    // again.
    match AyazProgram::read(folder) {
        Err(why @ AyazNoProgram::Unread(_)) => {
            AyazScreen::warn(&why.text());
            return NOT_UNDERSTOOD;
        }
        Err(why) => AyazScreen::warn(&why.text()),
        Ok(_) => {}
    }
    let page = match AyazPageFolder::open(folder) {
        Ok(page) => page,
        Err(why) => {
            AyazScreen::warn(&why);
            return NOT_UNDERSTOOD;
        }
    };
    let own = AyazServe { folder: folder.to_path_buf(), page, draw: draw.into(), record };
    if own.run(is_quiet) { WELL } else { NOT_UNDERSTOOD }
}
