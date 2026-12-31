use crate::ayaz_uri::AyazUri;
use ayaz_host::AyazFolder;
use ayaz_language_service::AyazLanguageService;
use ayaz_lexer::AyazVocabulary;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::rc::Rc;

/// A page that is open in the editor.
struct AyazOpenPage {
    /// Its path, with the big and small letters that the editor uses.
    path: String,
    /// How the editor calls it.
    uri: String,
    /// What stands on it now. It counts, and not what lies on the disk.
    text: String,
}

/// The projects that somebody works on. A file belongs to the project whose folder `src` lies
/// around it, so many of them may be open.
pub struct AyazShelf {
    /// How the words of the language are written.
    words: AyazVocabulary,
    /// The pages that are open.
    open: BTreeMap<String, AyazOpenPage>,
    /// The files as they lie on the disk. They are read again only when one of them changes, and
    /// not with every letter that somebody types.
    disk: HashMap<String, Rc<BTreeMap<String, String>>>,
    /// The projects as they were read last. The next reading takes over what has not changed.
    read: HashMap<String, Rc<AyazLanguageService>>,
    /// Those among them that are not as they were read.
    old: BTreeSet<String>,
    /// The projects that have changed, and of whose mistakes nobody was told yet.
    pub changed: BTreeSet<String>,
}

/// A page, and the project to which it belongs.
pub struct AyazShelfPage {
    /// The project.
    pub service: Rc<AyazLanguageService>,
    /// Its folder `src`.
    pub root: String,
    /// The place of the page in it.
    pub file: String,
}

impl AyazShelf {
    /// An empty one.
    pub fn new(words: AyazVocabulary) -> Self {
        let (open, disk, read) = (BTreeMap::new(), HashMap::new(), HashMap::new());
        let (old, changed) = (BTreeSet::new(), BTreeSet::new());
        Self { words, open, disk, read, old, changed }
    }

    /// How the words of the language are written.
    pub fn words(&self) -> &AyazVocabulary {
        &self.words
    }

    /// The editor has opened a page, or somebody has typed on it.
    pub fn write(&mut self, uri: &str, text: &str) {
        let path = AyazUri::path_of(uri);
        self.touch(&path);
        let (uri, text) = (uri.to_string(), text.to_string());
        self.open.insert(AyazUri::key_of(&path), AyazOpenPage { path, uri, text });
    }

    /// The editor has closed a page. What lies on the disk counts again.
    pub fn close(&mut self, uri: &str) {
        let path = AyazUri::path_of(uri);
        self.open.remove(&AyazUri::key_of(&path));
        self.touch_disk(uri);
    }

    /// A file has changed on the disk.
    pub fn touch_disk(&mut self, uri: &str) {
        let path = AyazUri::path_of(uri);
        if let Some((root, _)) = AyazUri::cut(&path) {
            self.disk.remove(&AyazUri::key_of(root));
        }
        self.touch(&path);
    }

    /// The project of this file has to be read anew.
    fn touch(&mut self, path: &str) {
        let Some((root, _)) = AyazUri::cut(path) else { return };
        self.old.insert(AyazUri::key_of(root));
        if !self.changed.iter().any(|own| AyazUri::key_of(own) == AyazUri::key_of(root)) {
            self.changed.insert(root.to_string());
        }
    }

    /// A project, read anew when something has changed.
    pub fn project(&mut self, root: &str) -> Rc<AyazLanguageService> {
        let key = AyazUri::key_of(root);
        let known = self.read.get(&key).cloned();
        if let Some(known) = known.as_ref().filter(|_| !self.old.contains(&key)) {
            return known.clone();
        }
        let disk = self.disk.entry(key.clone()).or_insert_with(|| {
            // Whoever has just begun may have nothing on the disk.
            let files = AyazFolder::read_loosely(Path::new(root));
            Rc::new(files.into_iter().collect())
        });
        let disk = disk.clone();
        let mut files: BTreeMap<&str, &str> = BTreeMap::new();
        files.extend(disk.iter().map(|(file, text)| (file.as_str(), text.as_str())));
        for page in self.open.values() {
            let Some((own, file)) = AyazUri::cut(&page.path) else { continue };
            if AyazUri::key_of(own) != key {
                continue;
            }
            let is_it = |known: &&str| AyazUri::key_of(known) == AyazUri::key_of(file);
            // On Windows the disk may write its name with other letters.
            let name = files.keys().copied().find(is_it).unwrap_or(file);
            files.insert(name, &page.text);
        }
        let service = Rc::new(match known {
            Some(known) => known.renew(files),
            None => AyazLanguageService::new(files, &self.words),
        });
        self.old.remove(&key);
        self.read.insert(key, service.clone());
        service
    }

    /// The page that the editor means.
    pub fn page(&mut self, uri: &str) -> Option<AyazShelfPage> {
        let path = AyazUri::path_of(uri);
        let (root, file) = AyazUri::cut(&path)?;
        let service = self.project(root);
        let is_it = |known: &&str| AyazUri::key_of(known) == AyazUri::key_of(file);
        let file = service.files().find(is_it).unwrap_or(file).to_string();
        Some(AyazShelfPage { service, root: root.to_string(), file })
    }

    /// The folders of all projects of which a page is open.
    pub fn roots(&self) -> Vec<String> {
        let mut roots: Vec<String> = Vec::new();
        for page in self.open.values() {
            let Some((root, _)) = AyazUri::cut(&page.path) else { continue };
            if !roots.iter().any(|own| AyazUri::key_of(own) == AyazUri::key_of(root)) {
                roots.push(root.to_string());
            }
        }
        roots
    }

    /// How the editor calls a file. When it is open, he has said it himself.
    pub fn uri_of(&self, root: &str, file: &str) -> String {
        let path = format!("{root}/{file}");
        let open = self.open.get(&AyazUri::key_of(&path));
        open.map_or_else(|| AyazUri::of_path(&path), |page| page.uri.clone())
    }
}
