use crate::ayaz_condition_reader::AyazConditionReader;
use crate::ayaz_sentence::AyazSentence;
use crate::{AyazCondition, AyazConditionPlace, AyazReference, AyazStatement};
use ayaz_lexer::{AyazError, AyazKeyword, AyazPlace, AyazTokenKind, AyazUnit, ayaz_message};

/// Does all of it again and again.
///
/// ```text
/// repeat                         for ever
/// repeat push_count.turn         so often
/// repeat until door.is_open()    it asks first, so maybe not even once
///
/// repeat                         it asks behind each round, so once for certain
///    ...
/// end repeat until door.is_open() within long and push_count.turn
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AyazRepeat {
    /// How often. Beside an `until` it is how often at most.
    pub turns: Option<AyazReference>,
    /// What has to be so before it is over.
    pub until: Option<AyazCondition>,
    /// Where the question stands, when it stands below, behind `end repeat`.
    pub below: Option<AyazPlace>,
    /// How long it may take.
    pub within: Option<AyazReference>,
    /// What is done in each round.
    pub inside: Vec<AyazStatement>,
}

impl AyazRepeat {
    /// Reads the first line, behind the word `repeat`.
    pub fn read(sentence: &mut AyazSentence) -> Result<Self, AyazError> {
        use AyazKeyword::{Ensure, Repeat, Until, Within};
        let [repeat, ensure] = [Repeat, Ensure].map(|word| sentence.vocabulary().spelling_of(word));
        if sentence.now().is_keyword(Within) {
            return Err(sentence.error(
                ayaz_message!(3017; "A '{repeat}' alone goes on for ever, \
                so it cannot be over in time. How long the script may take stands in \
                '{ensure}'."; repeat, ensure),
            ));
        }
        let mut own = Self::default();
        if sentence.accept_keyword(Until) {
            own.read_goal(sentence)?;
        } else if sentence.now().kind != AyazTokenKind::End {
            own.turns = Some(Self::read_turns(sentence)?);
            own.read_limits(sentence, false)?;
            if sentence.now().is_keyword(Until) {
                return Err(sentence.error(ayaz_message!(3018; "Either how often, or until \
                    something is so; not both in one '{repeat}'."; repeat)));
            }
        }
        sentence.close()?;
        Ok(own)
    }

    /// Reads the question behind `end repeat`, if there is one.
    pub fn read_below(&mut self, sentence: &mut AyazSentence) -> Result<(), AyazError> {
        use AyazKeyword::{Repeat, Until, Within};
        if !sentence.now().is_keyword(Until) {
            return Ok(());
        }
        let [repeat, within] = [Repeat, Within].map(|word| sentence.vocabulary().spelling_of(word));
        if self.until.is_some() {
            return Err(sentence.error(ayaz_message!(3019; "This '{repeat}' asks above already. \
                The question stands above, and is asked before the first round, or below, and is \
                asked after it; not in both places."; repeat)));
        }
        if let Some(turns) = &self.turns {
            return Err(sentence.error(
                ayaz_message!(3020; "This '{repeat}' says above already how \
                often. Let '{repeat}' stand alone there, and write here how often at most: \
                {within} {turns}.{turn}"; repeat, within, turns,
                turn = sentence.vocabulary().spelling_of(AyazUnit::Turn)),
            ));
        }
        self.below = Some(sentence.now().place.clone());
        sentence.step();
        self.read_goal(sentence)?;
        sentence.close()
    }

    /// The question, and how long and how often at most.
    fn read_goal(&mut self, sentence: &mut AyazSentence) -> Result<(), AyazError> {
        let mut reader = AyazConditionReader::new(sentence, AyazConditionPlace::Script);
        self.until = Some(reader.read()?);
        self.read_limits(sentence, true)
    }

    /// Reads `within long`, `within push_count.turn`, or both with an `and` in between. Beside a
    /// `repeat` that says how often it `may_count` no more.
    fn read_limits(
        &mut self,
        sentence: &mut AyazSentence,
        may_count: bool,
    ) -> Result<(), AyazError> {
        use AyazKeyword::{And, Or, Within};
        if !sentence.now().is_keyword(Within) {
            return Ok(());
        }
        loop {
            sentence.step();
            self.read_limit(sentence, may_count)?;
            if !sentence.now().is_keyword(And) {
                break;
            }
        }
        if sentence.now().is_keyword(Or) {
            let and = sentence.vocabulary().spelling_of(And);
            return Err(sentence
                .error(ayaz_message!(3021; "Join them with '{and}': it has to be \
                over within both, so whichever is over first ends it."; and)));
        }
        Ok(())
    }

    /// One of the two: a time, or how often. Each may stand here once.
    fn read_limit(
        &mut self,
        sentence: &mut AyazSentence,
        may_count: bool,
    ) -> Result<(), AyazError> {
        let start = sentence.now();
        let is_number = matches!(start.kind, AyazTokenKind::Number(_));
        let twice = || start.place.error(ayaz_message!(3022; "How long stands here twice."));
        let value = match AyazReference::read_value(sentence) {
            _ if is_number => None,
            // It is no value, and there is one already.
            Err(_) if self.within.is_some() => return Err(twice()),
            value => Some(value?),
        };
        if is_number || Self::accept_turn(sentence) {
            if !may_count {
                let within = sentence.vocabulary().spelling_of(AyazKeyword::Within);
                return Err(start.place.error(ayaz_message!(3023; "How often stands in front \
                    already. Behind '{within}' stands a time here."; within)));
            }
            if self.turns.is_some() {
                return Err(start
                    .place
                    .error(ayaz_message!(3024; "How many turns stands here twice.")));
            }
            let Some(turns) = value else { return Err(Self::bare_number(sentence)) };
            self.turns = Some(turns);
        } else if self.within.is_some() {
            return Err(twice());
        } else {
            self.within = value;
        }
        Ok(())
    }

    /// Reads `push_count.turn`: how often. `turn` is a unit like `second`, and no keyword.
    fn read_turns(sentence: &mut AyazSentence) -> Result<AyazReference, AyazError> {
        if let AyazTokenKind::Number(_) = sentence.now().kind {
            return Err(Self::bare_number(sentence));
        }
        let turns = AyazReference::read_value(sentence)?;
        if Self::accept_turn(sentence) {
            return Ok(turns);
        }
        let turn = sentence.vocabulary().spelling_of(AyazUnit::Turn);
        sentence.accept_sign(".");
        Err(sentence.error(
            ayaz_message!(3025; "How often is said with its unit: {turns}.{turn}"; turns, turn),
        ))
    }

    /// Goes over `.turn`, if it stands here.
    fn accept_turn(sentence: &mut AyazSentence) -> bool {
        let is_turn = AyazReference::has_turn(sentence);
        if is_turn {
            sentence.step();
            sentence.step();
        }
        is_turn
    }

    /// How often is said with a name, so that one can read why.
    fn bare_number(sentence: &AyazSentence) -> AyazError {
        let words = sentence.vocabulary();
        let [constant, repeat] =
            [AyazKeyword::Constant, AyazKeyword::Repeat].map(|word| words.spelling_of(word));
        let turn = words.spelling_of(AyazUnit::Turn);
        sentence.error(ayaz_message!(3026; "No bare number here. Give it a name with a constant \
            ({constant}), and write: {repeat} push_count.{turn}"; constant, repeat, turn))
    }
}
