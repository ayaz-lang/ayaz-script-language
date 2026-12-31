use crate::{
    AyazAddress, AyazChoice, AyazConstant, AyazDefinition, AyazMeasure, AyazScript, AyazType,
    AyazUse,
};

/// One file. It sees the names of its own package, and those that it brings with `use`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AyazPage {
    /// The file, as it lies in `src`.
    pub file: String,
    /// The package to which it belongs. Only `main.ayaz` has none.
    pub address: Option<AyazAddress>,
    /// What it brings from elsewhere, in the order in which it is written.
    pub uses: Vec<AyazUse>,
    /// The types and traits that are declared here.
    pub types: Vec<AyazType>,
    /// The things that there are.
    pub definitions: Vec<AyazDefinition>,
    /// The values that never change.
    pub constants: Vec<AyazConstant>,
    /// The values that are worked out.
    pub measures: Vec<AyazMeasure>,
    /// Every `measure many`.
    pub choices: Vec<AyazChoice>,
    /// What happens.
    pub scripts: Vec<AyazScript>,
}
