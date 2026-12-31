use std::path::{Path, PathBuf};

/// The folder `page` of a project, which is given to the browser.
pub struct AyazPageFolder {
    /// Where it lies, without any `..` or signs to other places in it.
    root: PathBuf,
}

/// A file of it.
pub struct AyazPageFile {
    /// What stands in it.
    pub bytes: Vec<u8>,
    /// What it is, as browsers call it.
    pub kind: &'static str,
}

impl AyazPageFolder {
    /// This one comes from us and needs no file.
    const OWN: &str = include_str!("../page/ayaz.js");

    /// Opens it. There has to be an `index.html` in it.
    pub fn open(project: &Path) -> Result<Self, String> {
        let page = project.join("page");
        let root = page.canonicalize().ok().filter(|root| root.join("index.html").is_file());
        let root = root.ok_or_else(|| format!("There is no index.html in {}.", page.display()))?;
        Ok(Self { root })
    }

    /// The file for which a browser asks. Only what lies in this folder is given away, and nothing
    /// whose name begins with a dot.
    pub fn find(&self, asked: &str) -> Option<AyazPageFile> {
        let asked = asked.split(['?', '#']).next()?.strip_prefix('/')?;
        let name = Self::unescape(asked)?;
        if name == "ayaz.js" {
            return Some(AyazPageFile { bytes: Self::OWN.into(), kind: Self::kind_of("js") });
        }
        let name = if name.is_empty() { "index.html" } else { &name };
        let is_strange = |part: &str| {
            part.is_empty() || part.starts_with('.') || part.contains(['\\', ':', '\0'])
        };
        if name.split('/').any(is_strange) {
            return None;
        }
        // A sign to a place outside leads outside, whatever it is called.
        let file = self.root.join(name).canonicalize().ok()?;
        let file = Some(file).filter(|file| file.starts_with(&self.root) && file.is_file())?;
        let kind = file.extension().map(|own| own.to_string_lossy().to_ascii_lowercase());
        let bytes = std::fs::read(&file).ok()?;
        Some(AyazPageFile { bytes, kind: Self::kind_of(&kind.unwrap_or_default()) })
    }

    /// `the%20door.js` is `the door.js`.
    fn unescape(text: &str) -> Option<String> {
        let mut parts = text.split('%');
        let mut bytes = parts.next()?.as_bytes().to_vec();
        for part in parts {
            let (number, rest) = part.split_at_checked(2)?;
            bytes.push(u8::from_str_radix(number, 16).ok()?);
            bytes.extend(rest.as_bytes());
        }
        String::from_utf8(bytes).ok()
    }

    /// What a file is, by the end of its name.
    fn kind_of(end: &str) -> &'static str {
        match end {
            "html" => "text/html; charset=utf-8",
            "js" | "mjs" => "text/javascript; charset=utf-8",
            "css" => "text/css; charset=utf-8",
            "json" => "application/json",
            "svg" => "image/svg+xml",
            "png" => "image/png",
            "jpg" | "jpeg" => "image/jpeg",
            "webp" => "image/webp",
            "woff2" => "font/woff2",
            "mp3" => "audio/mpeg",
            "wav" => "audio/wav",
            "ogg" => "audio/ogg",
            "wasm" => "application/wasm",
            _ => "application/octet-stream",
        }
    }
}
