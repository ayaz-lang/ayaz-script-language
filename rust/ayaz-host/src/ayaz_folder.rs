use std::path::{Path, PathBuf};

/// The files of a project, as they lie on the disk.
pub struct AyazFolder {
    /// Where `src` lies, from the root of the disk.
    pub root: PathBuf,
    /// Each with its place inside `src`, such as `first/home/Home.ayaz`, and its text.
    pub pages: Vec<(String, String)>,
}

impl AyazFolder {
    /// Reads a project. One may name its folder or the `src` in it. When it does not work, a
    /// message for people comes back.
    pub fn read(folder: &Path) -> Result<Self, String> {
        let src = folder.join("src");
        let root = if src.is_dir() { src } else { folder.to_path_buf() };
        let mut files = Vec::new();
        Self::collect(&root, &mut files)?;
        let mut pages = Vec::new();
        for file in files {
            pages.push((Self::place_of(&root, &file), Self::text_of(&file)?));
        }
        if pages.is_empty() {
            return Err(format!("There is no .ayaz file in {}.", root.display()));
        }
        // Every disk gives them in an order of its own, and the mistakes shall always stand in the
        // same one.
        pages.sort();
        let root = std::path::absolute(&root).unwrap_or(root);
        Ok(Self { root, pages })
    }

    /// The same for an editor. A file that cannot be read is left out, and strange letters are
    /// guessed at: whoever writes wants to see the others all the same.
    pub fn read_loosely(root: &Path) -> Vec<(String, String)> {
        let mut files = Vec::new();
        // What was found until then is better than nothing.
        let _ = Self::collect(root, &mut files);
        let read = |file: PathBuf| {
            let bytes = std::fs::read(&file).ok()?;
            Some((Self::place_of(root, &file), String::from_utf8_lossy(&bytes).into_owned()))
        };
        files.into_iter().filter_map(read).collect()
    }

    /// The place of a file inside `src`. Between the folders stands `/`, on Windows too.
    fn place_of(root: &Path, file: &Path) -> String {
        let inside = file.strip_prefix(root).unwrap_or(file);
        let parts = inside.iter().map(|part| part.to_string_lossy());
        parts.collect::<Vec<_>>().join("/")
    }

    /// Looks into a folder and all that lie in it. A folder that is only a sign to another place is
    /// passed over: it might lead back here, and then there would be no end.
    fn collect(folder: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
        let cannot = |why| format!("{} cannot be opened: {why}", folder.display());
        for entry in std::fs::read_dir(folder).map_err(cannot)? {
            let entry = entry.map_err(cannot)?;
            let (path, kind) = (entry.path(), entry.file_type().map_err(cannot)?);
            if kind.is_dir() {
                Self::collect(&path, files)?;
            } else if path.extension().is_some_and(|own| own == "ayaz") {
                files.push(path);
            }
        }
        Ok(())
    }

    /// The text of a file. Another way of writing letters is refused, and not guessed at.
    fn text_of(file: &Path) -> Result<String, String> {
        let bytes = std::fs::read(file)
            .map_err(|why| format!("{} cannot be opened: {why}", file.display()))?;
        String::from_utf8(bytes)
            .map_err(|_| format!("{} is not UTF-8. Save it as UTF-8.", file.display()))
    }
}
