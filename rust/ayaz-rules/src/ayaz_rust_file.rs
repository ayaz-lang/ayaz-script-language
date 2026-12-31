use std::path::{Path, PathBuf};

/// One file of our code, as somebody sees it who only counts and compares.
pub struct AyazRustFile {
    /// Where it lies.
    pub path: PathBuf,
    /// What stands in it.
    pub text: String,
}

impl AyazRustFile {
    /// Every file with this ending, in all the packages and in the programs of the samples.
    pub fn all(ending: &str) -> Vec<Self> {
        let mut pages = Vec::new();
        if let Some(root) = Path::new(env!("CARGO_MANIFEST_DIR")).parent() {
            Self::collect(root, ending, &mut pages);
            Self::collect(&root.join("../samples/evening"), ending, &mut pages);
            Self::collect(&root.join("../samples/blind"), ending, &mut pages);
        }
        pages
    }

    /// Goes through a folder and all that lie in it, but not through what Rust has built.
    fn collect(folder: &Path, ending: &str, pages: &mut Vec<Self>) {
        for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() && !path.ends_with("target") {
                Self::collect(&path, ending, pages);
            } else if path.extension().is_some_and(|own| own == ending) {
                let text = std::fs::read_to_string(&path).unwrap_or_default();
                pages.push(Self { path, text });
            }
        }
    }

    /// Its name without the folders.
    pub fn name(&self) -> String {
        self.path.file_name().unwrap_or_default().to_string_lossy().into_owned()
    }

    /// The rules for the engine do not hold for what only tests it, nor for the command and for
    /// what surrounds the scripts. Those are there to look outside, so that the engine need not.
    pub fn is_engine(&self) -> bool {
        let is_part = |name: &str| self.path.components().any(|part| part.as_os_str() == name);
        is_part("src")
            && !["ayaz-rules", "ayaz-docs", "ayaz-host", "ayaz-command"].into_iter().any(is_part)
    }

    /// Every line with its number, without what is only for people.
    pub fn code(&self) -> impl Iterator<Item = (usize, &str)> {
        let lines = self.text.lines().enumerate().map(|(at, line)| (at + 1, line));
        lines.filter(|(_, line)| !line.trim_start().starts_with("//"))
    }

    /// The names that are declared here with one of these words, such as `struct`.
    pub fn declared(&self, words: &[&str]) -> Vec<String> {
        let mut names = Vec::new();
        for (_, line) in self.code() {
            let mut parts = line.split_whitespace().skip_while(|part| part.starts_with("pub"));
            if parts.next().is_some_and(|first| words.contains(&first)) {
                let is_end = |sign: char| !sign.is_alphanumeric() && sign != '_';
                let name = parts.next().and_then(|name| name.split(is_end).next());
                names.extend(name.map(str::to_string));
            }
        }
        names
    }

    /// Where each function begins, and how many lines it has inside.
    /// It ends at the brace that stands as far to the right as its first line.
    pub fn functions(&self) -> Vec<(usize, usize)> {
        let lines: Vec<_> = self.text.lines().collect();
        let is_function = |line: &str| {
            let line = line.trim_start();
            line.starts_with("fn ") || line.starts_with("pub") && line.contains(" fn ")
        };
        let mut found = Vec::new();
        for (at, line) in lines.iter().enumerate().filter(|(_, line)| is_function(line)) {
            let space = line.len() - line.trim_start().len();
            let end = format!("{}}}", " ".repeat(space));
            let inside = lines.iter().skip(at + 1).take_while(|line| **line != end).count();
            found.push((at + 1, if line.ends_with('}') { 0 } else { inside }));
        }
        found
    }
}
