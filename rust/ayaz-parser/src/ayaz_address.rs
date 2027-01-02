use ayaz_lexer::{AyazAlphabet, AyazMessage, AyazNormalForm, ayaz_message};
use std::fmt::{Display, Formatter, Result as Written};

/// Where a package lies: in which solution, in which module, and in which folders of it.
///
/// It is the way through the house: `castle.server/town/gate` is the building `castle.server`, the
/// room `town`, and in it the corner `gate`. As one text it is `@castle.server.@town.gate`.
///
/// ```
/// # use ayaz_parser::AyazAddress;
/// let address = AyazAddress::of_file("castle.server/town/gate/Gate.ayaz").unwrap().unwrap();
/// assert_eq!(address.solution, "castle.server");
/// assert_eq!(address.module, "town");
/// assert_eq!(address.folders, ["gate"]);
/// assert_eq!(address.to_string(), "@castle.server.@town.gate");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AyazAddress {
    /// The folder right inside `src`. It may have dots, such as `castle.server`.
    pub solution: String,
    /// The folder right inside the solution.
    pub module: String,
    /// All the folders below the module, from the outside to the inside. Mostly there are none.
    pub folders: Vec<String>,
}

impl AyazAddress {
    /// The one file that stands outside of all packages. It starts everything.
    const MAIN: &'static str = "main.ayaz";

    /// Reads it from the folders of a file. For `main.ayaz` there is none, and that is no mistake.
    /// If a folder has a name that cannot be, a message for people comes back.
    pub fn of_file(file: &str) -> Result<Option<Self>, AyazMessage> {
        let path = AyazNormalForm::of(file).replace('\\', "/");
        let mut folders: Vec<_> = path.split('/').map(str::to_string).collect();
        folders.pop();
        let mut folders = folders.into_iter();
        let Some(solution) = folders.next() else {
            return if file == Self::MAIN { Ok(None) } else { Err(Self::stands_outside()) };
        };
        if !solution.split('.').all(Self::is_name) {
            return Err(
                ayaz_message!(2002; "'{solution}' cannot be a solution. It has small letters, and \
                    dots between the words, such as castle.server."; solution),
            );
        }
        if let Some(bad) = folders.as_slice().iter().find(|folder| !Self::is_name(folder)) {
            return Err(
                ayaz_message!(2003; "'{bad}' cannot be a package. A folder is one word of small \
                    letters; for two words there are two folders."; bad),
            );
        }
        let Some(module) = folders.next() else {
            return Err(
                ayaz_message!(2004; "'{solution}' is a solution, and in it stand only modules. \
                    Put the file into a folder of its own."; solution),
            );
        };
        Ok(Some(Self { solution, module, folders: folders.collect() }))
    }

    /// What to say about a file that lies where only `main.ayaz` may.
    fn stands_outside() -> AyazMessage {
        ayaz_message!(2005; "Only main.ayaz stands here. Every other file stands in a solution, a \
            module and its folders, such as castle.server/town/Gate.ayaz.")
    }

    /// Whether a folder may have this name: one word of small letters, in whatever alphabet.
    fn is_name(folder: &str) -> bool {
        folder.starts_with(AyazAlphabet::is_small)
            && folder.chars().all(AyazAlphabet::is_inside_small)
    }

    /// Whether a script that lies here may start one that lies there. Work goes only downwards: to
    /// its own package, to those below it, and to another module. Upwards it would come back to
    /// whoever has started it.
    pub fn may_start(&self, other: &Self) -> bool {
        let is_same = (&self.solution, &self.module) == (&other.solution, &other.module);
        !is_same || other.folders.starts_with(&self.folders)
    }

    /// The same as folders: `castle.server/town/gate`.
    pub fn to_folder(&self) -> String {
        let parts = [&self.solution, &self.module].into_iter().chain(&self.folders);
        parts.map(String::as_str).collect::<Vec<_>>().join("/")
    }
}

/// The address as it stands on a page. It is always whole, at home too.
impl Display for AyazAddress {
    /// Two signs `@` tell where the solution ends, because it may have dots itself.
    fn fmt(&self, out: &mut Formatter) -> Written {
        write!(out, "@{}.@{}", self.solution, self.module)?;
        self.folders.iter().try_for_each(|folder| write!(out, ".{folder}"))
    }
}
