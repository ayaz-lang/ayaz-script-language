use ayaz_host::AyazJson;
use std::io::{BufReader, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::sync::{Arc, Mutex};

/// Speaks with a page while it is open (WebSocket, RFC 6455). Each message comes in one frame or in
/// several, and each frame says in front how long it is.
#[derive(Clone)]
pub struct AyazSocket {
    /// The way to the page. It is empty as soon as we have said goodbye, or when the page is gone.
    stream: Arc<Mutex<Option<TcpStream>>>,
}

/// One frame.
struct AyazFrame {
    /// Whether the message ends with it.
    is_last: bool,
    /// What it is.
    kind: u8,
    /// What it says.
    bytes: Vec<u8>,
}

impl AyazSocket {
    /// It goes on with the message in front of it.
    const MORE: u8 = 0;
    /// It says something.
    const TEXT: u8 = 1;
    /// It says goodbye.
    const CLOSE: u8 = 8;
    /// It asks whether we are still there.
    const PING: u8 = 9;
    /// We are.
    const PONG: u8 = 10;
    /// No message of a page is longer.
    const LONGEST: usize = 1 << 24;

    /// The one end, to which one can speak.
    pub fn new(stream: TcpStream) -> Self {
        Self { stream: Arc::new(Mutex::new(Some(stream))) }
    }

    /// Says something. Nobody falls over when the page is gone; whoever listens hears of it.
    pub fn say(&self, message: &AyazJson) {
        self.send(Self::TEXT, message.to_string().as_bytes());
    }

    /// Says goodbye. The page says it too, and then it is over; whoever shuts the door at once
    /// takes his last words back with him.
    pub fn leave(&self) {
        // The number says that all is well.
        self.send(Self::CLOSE, &1000_u16.to_be_bytes());
        if let Ok(mut stream) = self.stream.lock() {
            *stream = None;
        }
    }

    /// Sends one frame.
    fn send(&self, kind: u8, bytes: &[u8]) {
        let mut frame = vec![0x80 | kind];
        match bytes.len() {
            // Seven bits are enough for a short one. Two numbers are kept for longer ones.
            short @ 0..126 => frame.push(short as u8),
            long @ 126..0x1_0000 => {
                frame.push(126);
                frame.extend((long as u16).to_be_bytes());
            }
            long => {
                frame.push(127);
                frame.extend((long as u64).to_be_bytes());
            }
        }
        frame.extend(bytes);
        let Ok(mut stream) = self.stream.lock() else { return };
        if stream.as_mut().is_some_and(|own| own.write_all(&frame).is_err()) {
            // Whoever listens to it wakes up from this.
            let _ = stream.take().map(|own| own.shutdown(Shutdown::Both));
        }
    }

    /// Hears the next message. Nothing comes back when the page is gone, or when it speaks another
    /// language.
    pub fn hear(&self, stream: &mut BufReader<TcpStream>) -> Option<String> {
        let mut whole = Vec::new();
        let mut is_begun = false;
        loop {
            let frame = Self::read(stream, Self::LONGEST - whole.len())?;
            match frame.kind {
                Self::TEXT if !is_begun => is_begun = true,
                Self::MORE if is_begun => {}
                Self::PING => {
                    self.send(Self::PONG, &frame.bytes);
                    continue;
                }
                Self::PONG => continue,
                Self::CLOSE => {
                    self.leave();
                    return None;
                }
                _ => return None,
            }
            whole.extend(frame.bytes);
            if frame.is_last {
                return String::from_utf8(whole).ok();
            }
        }
    }

    /// Reads one frame that is not longer than this.
    fn read(stream: &mut impl Read, longest: usize) -> Option<AyazFrame> {
        let [first, second] = Self::take(stream)?;
        let length = match second & 0x7F {
            126 => u64::from(u16::from_be_bytes(Self::take(stream)?)),
            127 => u64::from_be_bytes(Self::take(stream)?),
            short => u64::from(short),
        };
        let length = usize::try_from(length).ok().filter(|own| *own <= longest)?;
        // A browser always hides what it says, and nobody else has anything to say here. Three of
        // the bits are for things on which we have not agreed.
        if second & 0x80 == 0 || first & 0x70 != 0 {
            return None;
        }
        let mask: [u8; 4] = Self::take(stream)?;
        let mut bytes = vec![0; length];
        stream.read_exact(&mut bytes).ok()?;
        bytes.iter_mut().zip(mask.iter().cycle()).for_each(|(own, mask)| *own ^= mask);
        Some(AyazFrame { is_last: first & 0x80 != 0, kind: first & 0x0F, bytes })
    }

    /// Reads so many bytes.
    fn take<const N: usize>(stream: &mut impl Read) -> Option<[u8; N]> {
        let mut bytes = [0; N];
        stream.read_exact(&mut bytes).ok()?;
        Some(bytes)
    }
}
