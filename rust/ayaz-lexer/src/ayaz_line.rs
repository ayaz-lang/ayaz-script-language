use crate::{AyazError, AyazKeyword, AyazToken, AyazVocabulary, ayaz_message};

/// One line of a page. The end stands beside the words and not among them: a line can be without
/// words, but never without an end, so whoever reads always finds something.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazLine {
    /// How many steps to the right it stands. This says what belongs to what, together with `end`.
    pub depth: usize,
    /// Its words, from the left to the right.
    pub tokens: Vec<AyazToken>,
    /// What stands behind the last word.
    pub end: AyazToken,
    /// The word that made a secret of it. The tokens begin behind it.
    pub secret: Option<AyazToken>,
}

impl AyazLine {
    /// Makes a line out of its words, and takes the word for a secret away from the front:
    /// it says something about the declaration behind it, and that one reads as it always does.
    pub(crate) fn new(
        depth: usize,
        (mut tokens, end): (Vec<AyazToken>, AyazToken),
        vocabulary: &AyazVocabulary,
    ) -> Result<Self, AyazError> {
        let is_secret = tokens.first().is_some_and(|first| first.is_keyword(AyazKeyword::Secret));
        if depth > 0 || !is_secret {
            return Ok(Self { depth, tokens, end, secret: None });
        }
        let secret = tokens.remove(0);
        let kept = AyazKeyword::KEPT;
        if !tokens.first().is_some_and(|next| kept.iter().any(|&keyword| next.is_keyword(keyword)))
        {
            return Err(secret
                .place
                .error(ayaz_message!(2001; "Behind '{secret}' stands what is \
                kept: {kept}."; secret = secret.text, kept => vocabulary.one_of(&kept))));
        }
        Ok(Self { depth, tokens, end, secret: Some(secret) })
    }

    /// The word at the front: it says what kind of line this is.
    pub fn first(&self) -> &AyazToken {
        self.tokens.first().unwrap_or(&self.end)
    }
}
