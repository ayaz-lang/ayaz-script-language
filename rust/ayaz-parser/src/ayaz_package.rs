use crate::AyazPage;

/// A folder with its pages. They all see each other, as the things in one corner of a room do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazPackage {
    /// The folders below the module. The package of the module itself has none.
    pub folders: Vec<String>,
    /// The files in this folder.
    pub pages: Vec<AyazPage>,
}
