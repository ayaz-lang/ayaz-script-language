/// What the language can calculate by its name, such as `min(a, b)` or `count(x)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AyazMath {
    /// How many there are.
    Count,
    /// All of them together.
    Sum,
    /// The smallest.
    Min,
    /// The biggest.
    Max,
    /// What each would have if all had the same.
    Average,
    /// Whether there is at least one.
    Exist,
    /// What is left over when something is shared.
    Mod,
}

impl AyazMath {
    /// What a query may end with: it says one thing about many.
    pub const OF_MANY: [Self; 6] =
        [Self::Count, Self::Sum, Self::Min, Self::Max, Self::Average, Self::Exist];
    /// What stands in a calculation, with a few names between the parentheses.
    pub const OF_FEW: [Self; 3] = [Self::Min, Self::Max, Self::Mod];
}
