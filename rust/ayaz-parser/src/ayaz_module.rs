use crate::AyazPackage;
use std::collections::BTreeMap;

/// A room of the house: one subject with all that belongs to it, such as the kitchen.
///
/// Two modules never need each other. If they did, they would be one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazModule {
    /// The name of its folder.
    pub name: String,
    /// Its packages, by their folders: its own one has none, and the others lie below it.
    pub packages: BTreeMap<Vec<String>, AyazPackage>,
}
