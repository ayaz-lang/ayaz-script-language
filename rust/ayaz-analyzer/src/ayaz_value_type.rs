use crate::AyazSymbolId;
use ayaz_lexer::AyazBasic;

/// What kind of value something is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AyazValueType {
    /// One that comes with the language, such as `Number`.
    Basic(AyazBasic),
    /// A thing of this type.
    Thing(AyazSymbolId),
}
