use crate::ayaz_sentence::AyazSentence;
use crate::ayaz_suggestion::AyazSuggestion;
use crate::{AyazCalculation, AyazCall, AyazOperation};
use ayaz_lexer::{AyazError, AyazKeyword, AyazMath, AyazToken, AyazTokenKind, ayaz_message};

/// Reads `a + b`, `(a + b) * c`, `min(a, b)` or `mod(a, b)`.
///
/// Without parentheses only one kind of operation stands in it. So nobody has to know that `*` goes
/// before `+`; whoever mixes them says himself which goes first.
pub struct AyazCalculationReader<'a, 'b> {
    /// The sentence, and where it stands.
    sentence: &'b mut AyazSentence<'a>,
    /// How many parentheses are open now.
    depth: usize,
}

/// One part of a calculation, and where it begins, for the mistakes.
type AyazPart<'a> = (&'a AyazToken, AyazCalculation);

impl<'a, 'b> AyazCalculationReader<'a, 'b> {
    /// So many parentheses may stand inside each other. Nobody writes that many; without an end to
    /// it, a broken page could bring down the engine, and the game with it.
    const DEEPEST: usize = 100;

    /// Takes the sentence from where it stands.
    pub fn new(sentence: &'b mut AyazSentence<'a>) -> Self {
        Self { sentence, depth: 0 }
    }

    /// The whole calculation, or what stands between two parentheses.
    pub fn read(&mut self) -> Result<AyazCalculation, AyazError> {
        let first = self.sentence.now();
        if first.is_word_of("math") {
            return Err(self
                .sentence
                .error(ayaz_message!(4007; "There is no 'math'. Write a + b, \
                or {min}(a, b)."; min = self.sentence.vocabulary().spelling_of(AyazMath::Min))));
        }
        if first.is_word() && self.sentence.next().is_sign("(") {
            return self.read_math();
        }
        let part = self.read_part()?;
        let sign = self.sentence.now();
        let Some(operation) = self.operation() else {
            let is_over = sign.kind == AyazTokenKind::End;
            return match part {
                // A number that the host knows may get a name of its own.
                call @ AyazCalculation::Call(_) if is_over => Ok(call),
                _ => Err(self.is_none(if is_over { first } else { sign })),
            };
        };
        let mut parts = vec![(first, part)];
        while let Some(next) = self.operation() {
            if next != operation {
                return Err(self.sentence.error(ayaz_message!(4008; "'{first}' and '{second}' \
                    stand here together. Which one goes first? Say it with parentheses.";
                    first = sign.text, second = self.sentence.now().text)));
            }
            self.sentence.step();
            parts.push((self.sentence.now(), self.read_part()?));
        }
        self.join(operation, parts)
    }

    /// The sign that calculates, if one stands here.
    fn operation(&self) -> Option<AyazOperation> {
        let token = self.sentence.now();
        AyazOperation::of(&token.text).filter(|_| token.kind == AyazTokenKind::Sign)
    }

    /// There is only one name, or something that joins nothing.
    fn is_none(&self, place: &AyazToken) -> AyazError {
        let select = self.sentence.vocabulary().spelling_of(AyazKeyword::Select);
        place.place.error(ayaz_message!(4009; "A measure is a query that starts with '{select}', \
            or a calculation with + - * /, such as a + b."; select))
    }

    /// Reads `min(a, b)`.
    fn read_math(&mut self) -> Result<AyazCalculation, AyazError> {
        let name = self.sentence.now();
        let words = self.sentence.vocabulary();
        let Some(math) = words.math_of(&name.text).filter(|math| AyazMath::OF_FEW.contains(math))
        else {
            let known = AyazMath::OF_FEW.map(|math| words.spelling_of(math));
            let [min, max, rest] = known;
            return Err(self.sentence.error(
                ayaz_message!(4010; "Only {min}, {max} and {rest} are \
                written like this, not '{name}'.{near}"; min, max, rest, name = name.text,
                near => AyazSuggestion::near(&name.text, known)),
            ));
        };
        self.sentence.step();
        self.sentence.expect_sign("(")?;
        let mut parts = Vec::new();
        loop {
            self.check_no_function()?;
            parts.push((self.sentence.now(), self.read_part()?));
            if !self.sentence.accept_sign(",") {
                break;
            }
        }
        if math == AyazMath::Mod && parts.len() != 2 {
            return Err(name
                .place
                .error(ayaz_message!(4011; "'{name}' takes two: what there is, \
                and by how many it is shared."; name = name.text)));
        }
        if parts.len() < 2 {
            return Err(name
                .place
                .error(ayaz_message!(4012; "'{name}' takes two or more."; name = name.text)));
        }
        self.sentence.expect_sign(")")?;
        if self.operation().is_some() {
            let message =
                ayaz_message!(4013; "Give '{name}' a measure of its own."; name = name.text);
            return Err(self.sentence.error(message));
        }
        self.join(AyazOperation::Math(math), parts)
    }

    /// Between the parentheses of `min` stand names only.
    fn check_no_function(&self) -> Result<(), AyazError> {
        let (now, next) = (self.sentence.now(), self.sentence.next());
        let is_call = now.is_word() && next.is_sign(".") || next.is_sign("(");
        if !is_call && !now.is_sign("(") {
            return Ok(());
        }
        let measure = self.sentence.vocabulary().spelling_of(AyazKeyword::Measure);
        Err(self
            .sentence
            .error(ayaz_message!(4014; "No [fun:function] inside a function. Give it a name with \
                '{measure}'."; measure)))
    }

    /// A name, somebody who knows a number, or a calculation in parentheses.
    fn read_part(&mut self) -> Result<AyazCalculation, AyazError> {
        let token = self.sentence.now();
        if token.is_sign("-") {
            let message = ayaz_message!(4015; "A name is not turned round. Take it away from a \
                [const:constant] that is zero.");
            return Err(self.sentence.error(message));
        }
        if self.depth == Self::DEEPEST && token.is_sign("(") {
            let measure = self.sentence.vocabulary().spelling_of(AyazKeyword::Measure);
            return Err(self
                .sentence
                .error(ayaz_message!(4016; "Too many parentheses inside each \
                other. Give a part a name with '{measure}'."; measure)));
        }
        if self.sentence.accept_sign("(") {
            self.depth += 1;
            let mut inside = self.read()?;
            if let AyazCalculation::Join(_, _, place) = &mut inside {
                *place = token.place.clone();
            }
            self.depth -= 1;
            self.sentence.expect_sign(")")?;
            return Ok(inside);
        }
        if token.is_word() && self.sentence.next().is_sign(".") {
            return Ok(AyazCalculation::Call(AyazCall::read(self.sentence)?));
        }
        Ok(AyazCalculation::Name(self.sentence.value_name()?))
    }

    /// Puts the parts together. What one divides by needs a name, so that one can ask whether it is
    /// zero.
    fn join(
        &self,
        operation: AyazOperation,
        parts: Vec<AyazPart>,
    ) -> Result<AyazCalculation, AyazError> {
        let has_no_name = |part: &&AyazPart| !matches!(part.1, AyazCalculation::Name(_));
        let nameless = parts.iter().skip(1).find(has_no_name);
        if let Some((place, _)) = nameless.filter(|_| operation.shares()) {
            let measure = self.sentence.vocabulary().spelling_of(AyazKeyword::Measure);
            return Err(place
                .place
                .error(ayaz_message!(4017; "Give what you divide by a name with \
                '{measure}', so that one can ask whether it is zero."; measure)));
        }
        let place = parts.first().map(|(first, _)| first.place.clone());
        let place = place.unwrap_or_else(|| self.sentence.now().place.clone());
        let parts = parts.into_iter().map(|(_, part)| part).collect();
        Ok(AyazCalculation::Join(operation, parts, place))
    }
}
