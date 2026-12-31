use crate::AyazModule;
use std::collections::BTreeMap;

/// One building: all that is made and given away together, such as `castle.server`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazSolution {
    /// The name of its folder. It may have dots.
    pub name: String,
    /// Its rooms, by their names.
    pub modules: BTreeMap<String, AyazModule>,
}
