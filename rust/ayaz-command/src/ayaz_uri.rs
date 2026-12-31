/// Files as an editor calls them, `file:///d%3A/castle/src/main.ayaz`, and as the disk does.
///
/// A path has only the sign `/` here, on Windows too; Windows understands both.
pub struct AyazUri;

impl AyazUri {
    /// The path that is meant.
    pub fn path_of(uri: &str) -> String {
        let Some(rest) = uri.strip_prefix("file://") else { return Self::decode(uri) };
        let path = Self::decode(rest).replace('\\', "/");
        let has_drive = path.chars().nth(2) == Some(':');
        match path.strip_prefix('/') {
            // `/d:/castle` of Windows.
            Some(inside) if has_drive => inside.to_string(),
            Some(_) => path,
            // What stands in front of the first `/` is another computer.
            None => format!("//{path}"),
        }
    }

    /// The other way round.
    pub fn of_path(path: &str) -> String {
        let front = if path.starts_with("//") { "file://" } else { "file:///" };
        let parts = path.split('/').filter(|part| !part.is_empty()).map(Self::encode);
        front.to_string() + &parts.collect::<Vec<_>>().join("/")
    }

    /// By this name a path is found again. For Windows big and small letters are the same.
    pub fn key_of(path: &str) -> String {
        if cfg!(windows) { path.to_lowercase() } else { path.to_string() }
    }

    /// The folder `src` around a file, and the place of the file in it.
    pub fn cut(path: &str) -> Option<(&str, &str)> {
        path.rsplit_once("/src/").map(|(front, file)| {
            let end = front.len() + "/src".len();
            (path.split_at_checked(end).map_or(path, |(root, _)| root), file)
        })
    }

    /// `%C4%9F` is a `ğ`.
    fn decode(text: &str) -> String {
        let mut bytes = Vec::new();
        let mut rest = text;
        while let Some((front, behind)) = rest.split_once('%') {
            bytes.extend(front.as_bytes());
            let code = behind.split_at_checked(2);
            let byte = code.and_then(|(code, _)| u8::from_str_radix(code, 16).ok());
            match (byte, code) {
                (Some(byte), Some((_, behind))) => {
                    bytes.push(byte);
                    rest = behind;
                }
                _ => {
                    bytes.push(b'%');
                    rest = behind;
                }
            }
        }
        bytes.extend(rest.as_bytes());
        String::from_utf8_lossy(&bytes).into_owned()
    }

    /// Only letters without anything on them, digits and four signs stand for themselves.
    fn encode(text: &str) -> String {
        let is_plain = |byte: u8| byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte);
        let write = |byte: u8| {
            if is_plain(byte) { char::from(byte).to_string() } else { format!("%{byte:02X}") }
        };
        text.bytes().map(write).collect()
    }
}
