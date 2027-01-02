use crate::ayaz_condition_reader::AyazConditionReader;
use crate::ayaz_sentence::AyazSentence;
use crate::{AyazBlock, AyazComparison, AyazCondition, AyazConditionPlace, AyazStatement};
use ayaz_lexer::{
    AyazError, AyazKeyword, AyazLine, AyazMessage, AyazPlace, AyazTokenKind, AyazVocabulary,
    ayaz_message, ayaz_phrase,
};

/// An `if` or an `else if`: a question, and what is done when it is so.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazBranch {
    /// Where the `if` or the `else` stands.
    pub place: AyazPlace,
    /// The question.
    pub condition: AyazCondition,
    /// What is done then.
    pub inside: Vec<AyazStatement>,
}

impl AyazBranch {
    /// Cuts the block of an `if` in pieces. Each begins with its line, `if` or `else`, and holds
    /// what stands below it.
    pub fn cut(block: &AyazBlock) -> impl Iterator<Item = (&AyazLine, &[AyazBlock])> {
        let is_else =
            |one: &AyazBlock| one.is(AyazKeyword::Else) && one.line.depth == block.line.depth;
        let count = block.inside.iter().position(is_else).unwrap_or(block.inside.len());
        let (first, others) = block.inside.split_at(count);
        let others = others.chunk_by(move |_, next| !is_else(next));
        let others = others.filter_map(|piece| piece.split_first());
        std::iter::once((&block.line, first)).chain(others.map(|(own, below)| (&own.line, below)))
    }

    /// Reads the question and the `then` behind it.
    pub fn read_question(sentence: &mut AyazSentence) -> Result<AyazCondition, AyazError> {
        let place = AyazConditionPlace::Script;
        let condition = AyazConditionReader::new(sentence, place).read()?;
        if !sentence.accept_keyword(AyazKeyword::Then) {
            let then = sentence.vocabulary().spelling_of(AyazKeyword::Then);
            return Err(sentence
                .error(ayaz_message!(4004; "Behind the question stands '{then}', \
                not {found}."; then, found => sentence.describe())));
        }
        sentence.close()?;
        Ok(condition)
    }

    /// Behind an `else` stands nothing: it is for everything that was not asked above.
    pub fn check_else(sentence: &AyazSentence) -> Result<(), AyazError> {
        if sentence.now().is_keyword(AyazKeyword::Then) {
            let [otherwise, then] = [AyazKeyword::Else, AyazKeyword::Then]
                .map(|word| sentence.vocabulary().spelling_of(word));
            return Err(sentence
                .error(ayaz_message!(4005; "Behind '{otherwise}' stands no '{then}'; it asks \
                    nothing."; otherwise, then)));
        }
        sentence.close()
    }

    /// Nothing stands under a question. With an `else` below it, it is only asked the wrong way
    /// round, and one can say how it goes.
    pub fn nothing_done(
        line: &AyazLine,
        below: Option<&AyazLine>,
        vocabulary: &AyazVocabulary,
    ) -> AyazError {
        let [word, otherwise] =
            [AyazKeyword::If, AyazKeyword::Else].map(|word| vocabulary.spelling_of(word));
        let is_else_if =
            below.is_some_and(|below| below.tokens.get(1).is_some_and(|two| two.text == word));
        if below.is_none() || is_else_if {
            return AyazSentence::new(line, vocabulary).nothing_below(word);
        }
        line.end.place.error(ayaz_message!(4006; "Nothing is done here when it is so. {advice}, \
            without '{otherwise}'."; advice => Self::turned_round(line, vocabulary), otherwise))
    }

    /// How to ask the opposite. One question gets a `not`, or loses it. Whoever compares, or joins
    /// several, has to think himself.
    fn turned_round(line: &AyazLine, vocabulary: &AyazVocabulary) -> AyazMessage {
        use AyazKeyword::{And, If, Not, Or, Then, Xor};
        let [word, then, not] = [If, Then, Not].map(|word| vocabulary.spelling_of(word));
        let is_joined = line.tokens.iter().any(|token| {
            matches!(token.keyword(), Some(And | Or | Xor))
                || token.kind == AyazTokenKind::Sign && AyazComparison::of(&token.text).is_some()
        });
        let asked = line.end.place.text.trim();
        let question = asked.strip_prefix(&format!("{word} ")).filter(|_| !is_joined);
        let Some(question) = question.filter(|asked| asked.ends_with(&format!(" {then}"))) else {
            return ayaz_phrase!("Ask the other way round");
        };
        match question.strip_prefix(&format!("{not} ")) {
            Some(question) => ayaz_phrase!("Write: {word} {question}"; word, question),
            None => ayaz_phrase!("Write: {word} {not} {question}"; word, not, question),
        }
    }
}
