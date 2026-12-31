use crate::AyazName;
use crate::ayaz_sentence::AyazSentence;
use ayaz_lexer::{AyazError, AyazLine, AyazVocabulary};

/// One thing with its name: `def Door front_door`. The type says what a door can do, and this line
/// says that there is one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazDefinition {
    /// The type of the thing.
    pub kind: AyazName,
    /// How it is called. The host calls it so, too.
    pub name: AyazName,
    /// Whether only its own page may use it.
    pub is_secret: bool,
}

impl AyazDefinition {
    /// Reads the whole line, and puts it to the others. As soon as it has a name it is there, also
    /// when something stands behind it that is too much.
    pub fn read(
        line: &AyazLine,
        vocabulary: &AyazVocabulary,
        others: &mut Vec<Self>,
    ) -> Result<(), AyazError> {
        let mut sentence = AyazSentence::new(line, vocabulary);
        sentence.step();
        let kind = sentence.name("a type")?;
        let name = sentence.small_name("the name")?;
        others.push(Self { kind, name, is_secret: line.secret.is_some() });
        sentence.close()
    }
}
