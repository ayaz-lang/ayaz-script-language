use crate::ayaz_hearing::AyazHeard;
use std::io::{BufRead, IsTerminal};
use std::sync::mpsc::Sender;

/// Hears what somebody writes, line by line, while the time goes on.
pub struct AyazKeyboard;

impl AyazKeyboard {
    /// Whether a person sits there. Otherwise the lines come out of a file.
    pub fn is_a_person() -> bool {
        std::io::stdin().is_terminal()
    }

    /// Begins to listen. An empty line is the end.
    pub fn listen(tell: Sender<AyazHeard>) {
        std::thread::spawn(move || {
            let lines = std::io::stdin().lock().lines().map_while(Result::ok);
            for line in lines.take_while(|line| !line.trim().is_empty()) {
                if tell.send(AyazHeard::Written(line)).is_err() {
                    return;
                }
            }
            // When nobody hears it any more, it is over anyway.
            let _ = tell.send(AyazHeard::End);
        });
    }
}
