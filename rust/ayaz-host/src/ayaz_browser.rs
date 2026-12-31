use std::process::{Command, Stdio};

/// The browser of this computer.
pub struct AyazBrowser;

impl AyazBrowser {
    /// Opens a page in it. The answer is no when there is none.
    pub fn open(address: &str) -> bool {
        let mut command = if cfg!(windows) {
            let mut command = Command::new("rundll32");
            command.arg("url.dll,FileProtocolHandler");
            command
        } else {
            Command::new(if cfg!(target_os = "macos") { "open" } else { "xdg-open" })
        };
        let command = command.arg(address).stdin(Stdio::null());
        command.stdout(Stdio::null()).stderr(Stdio::null()).spawn().is_ok()
    }
}
