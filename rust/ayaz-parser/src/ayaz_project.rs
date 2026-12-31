use crate::{AyazAddress, AyazModule, AyazPackage, AyazPage, AyazSolution};
use std::collections::BTreeMap;

/// Everything that lies in `src`, as a house and not as a heap of files:
///
/// ```text
/// solution  castle.server
///    module  town
///       package  gate
///          page  Gate.ayaz
/// ```
///
/// So whoever wants to know what lies in a room looks into the room, and need not cut an address
/// into pieces.
///
/// ```
/// use ayaz_parser::{AyazAddress, AyazPage, AyazProject};
///
/// let files = ["castle/town/A.ayaz", "castle/town/gate/B.ayaz", "castle/desert/C.ayaz"];
/// let pages = files.map(|file| AyazPage {
///     file: file.to_string(),
///     address: AyazAddress::of_file(file).unwrap(),
///     ..AyazPage::default()
/// });
/// let castle = &AyazProject::new(pages).solutions["castle"];
/// assert_eq!(castle.modules.len(), 2);
/// assert_eq!(castle.modules["town"].packages.len(), 2);
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AyazProject {
    /// The page that stands outside of all solutions and starts everything, if there is one.
    pub main: Option<AyazPage>,
    /// The buildings, by their names.
    pub solutions: BTreeMap<String, AyazSolution>,
}

impl AyazProject {
    /// Puts every page where its address says.
    pub fn new(pages: impl IntoIterator<Item = AyazPage>) -> Self {
        let mut project = Self::default();
        for page in pages {
            match page.address.clone() {
                Some(address) => project.package_at(address).pages.push(page),
                None => project.main = Some(page),
            }
        }
        project
    }

    /// All pages in the order of the house: `main.ayaz` first, and then one room after the other.
    pub fn pages(&self) -> impl Iterator<Item = &AyazPage> {
        let modules = self.solutions.values().flat_map(|solution| solution.modules.values());
        let packages = modules.flat_map(|module| module.packages.values());
        self.main.iter().chain(packages.flat_map(|package| &package.pages))
    }

    /// The package that lies there. What is missing on the way is built: the first page of a room
    /// makes the room.
    fn package_at(&mut self, address: AyazAddress) -> &mut AyazPackage {
        let AyazAddress { solution, module, folders } = address;
        let solution = self.solutions.entry(solution).or_insert_with_key(|name| AyazSolution {
            name: name.clone(),
            modules: BTreeMap::new(),
        });
        let module = solution.modules.entry(module).or_insert_with_key(|name| AyazModule {
            name: name.clone(),
            packages: BTreeMap::new(),
        });
        module.packages.entry(folders).or_insert_with_key(|folders| AyazPackage {
            folders: folders.clone(),
            pages: Vec::new(),
        })
    }
}
