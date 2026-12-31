use std::io::{BufRead, BufReader, Read};
use std::net::TcpStream;

/// What a browser wants: the first lines of what it says (HTTP).
pub struct AyazRequest {
    /// `GET`, as long as it only wants to have something.
    pub method: String,
    /// What it wants: `/show.js`.
    pub path: String,
    /// All that it says about itself, with the names in small letters.
    heads: Vec<(String, String)>,
}

impl AyazRequest {
    /// Nobody has more to say than this.
    const LONGEST: u64 = 1 << 16;

    /// Hears it. Nothing comes back when it is no request.
    pub fn read(stream: &mut BufReader<TcpStream>) -> Option<Self> {
        let mut lines = stream.take(Self::LONGEST).lines().map_while(Result::ok);
        let first = lines.next()?;
        let mut parts = first.split(' ');
        let (method, path) = (parts.next()?.to_string(), parts.next()?.to_string());
        let mut heads = Vec::new();
        for line in lines {
            if line.is_empty() {
                return Some(Self { method, path, heads });
            }
            let (name, own) = line.split_once(':')?;
            heads.push((name.trim().to_ascii_lowercase(), own.trim().to_string()));
        }
        // It broke off, or it was too long.
        None
    }

    /// What it says about this. When it says nothing, the text is empty.
    pub fn head(&self, name: &str) -> &str {
        let own = self.heads.iter().find(|(own, _)| own == name);
        own.map(|(_, text)| text.as_str()).unwrap_or_default()
    }
}
