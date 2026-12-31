use ayaz_lexer::AyazMath;

/// What is done with the parts of a calculation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AyazOperation {
    /// `a + b`
    Add,
    /// `a - b`
    Subtract,
    /// `a * b`
    Multiply,
    /// `a / b`
    Divide,
    /// `min(a, b)`, `max(a, b)` or `mod(a, b)`
    Math(AyazMath),
}

impl AyazOperation {
    /// The operation that this sign stands for.
    pub fn of(sign: &str) -> Option<Self> {
        match sign {
            "+" => Some(Self::Add),
            "-" => Some(Self::Subtract),
            "*" => Some(Self::Multiply),
            "/" => Some(Self::Divide),
            _ => None,
        }
    }

    /// Whether something is shared here. Nobody can share by zero, so it has to be known by whom.
    pub fn shares(self) -> bool {
        matches!(self, Self::Divide | Self::Math(AyazMath::Mod))
    }
}
