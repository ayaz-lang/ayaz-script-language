use ayaz_host::{AyazJson, AyazJsonReader};
use std::io::{BufRead, Read, Write};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::Duration;

/// Speaks with an editor: each message has a head that says how long it is.
pub struct AyazTalk {
    /// What the editor has said.
    messages: Receiver<AyazJson>,
}

impl AyazTalk {
    /// No message is longer than this. A page of a script has some thousand letters.
    const LONGEST: u64 = 1 << 28;

    /// Begins to listen, in a thread of its own.
    pub fn begin() -> Self {
        let (sender, messages) = channel();
        std::thread::spawn(move || {
            let mut input = std::io::stdin().lock();
            while let Some(body) = Self::receive(&mut input) {
                // One that is no JSON is passed over; the next one may be right again.
                if let Some(message) = AyazJsonReader::read(&body)
                    && sender.send(message).is_err()
                {
                    break;
                }
            }
        });
        Self { messages }
    }

    /// The next message. Without a time it waits as long as it takes. When none has come, there is
    /// none; when the editor is gone, comes `Err`.
    pub fn next(&self, time: Option<Duration>) -> Result<Option<AyazJson>, AyazGone> {
        let Some(time) = time else {
            return self.messages.recv().map(Some).map_err(|_| AyazGone);
        };
        match self.messages.recv_timeout(time) {
            Ok(message) => Ok(Some(message)),
            Err(RecvTimeoutError::Timeout) => Ok(None),
            Err(RecvTimeoutError::Disconnected) => Err(AyazGone),
        }
    }

    /// Reads one message.
    fn receive(input: &mut impl BufRead) -> Option<String> {
        let mut length = 0;
        loop {
            let mut line = Vec::new();
            if input.read_until(b'\n', &mut line).ok()? == 0 {
                return None;
            }
            let line = String::from_utf8_lossy(&line).trim().to_ascii_lowercase();
            if line.is_empty() {
                break;
            }
            if let Some(count) = line.strip_prefix("content-length:") {
                length = count.trim().parse().ok().filter(|count| *count <= Self::LONGEST)?;
            }
        }
        let mut body = Vec::new();
        input.take(length).read_to_end(&mut body).ok()?;
        Some(String::from_utf8_lossy(&body).into_owned())
    }

    /// Says something to the editor.
    pub fn send(message: AyazJson) {
        let body = message.with("jsonrpc", "2.0").to_string();
        let mut output = std::io::stdout().lock();
        // When the editor is gone, the next look at the messages tells it.
        let _ = write!(output, "Content-Length: {}\r\n\r\n{body}", body.len());
        let _ = output.flush();
    }

    /// Answers a question.
    pub fn answer(id: &AyazJson, answer: Result<AyazJson, String>) {
        let message = AyazJson::object([("id", id.clone())]);
        Self::send(match answer {
            Ok(answer) => message.with("result", answer),
            // The number says that the question was right, and only the answer is no.
            Err(why) => {
                let error = [("code", AyazJson::Number(-32803.0)), ("message", why.into())];
                message.with("error", AyazJson::object(error))
            }
        });
    }
}

/// The editor is gone.
pub struct AyazGone;
