use crate::ayaz_sentence::AyazSentence;
use crate::{
    AyazCall, AyazComparison, AyazCondition, AyazConditionPlace, AyazName, AyazOperand, AyazResult,
};
use ayaz_lexer::{AyazError, AyazKeyword, AyazMessage, AyazTokenKind, ayaz_message};

/// Reads a condition out of a sentence, and stops where it ends: at `then`, at `within`, or at the
/// end of the line.
pub struct AyazConditionReader<'a, 'b> {
    /// The sentence, and where it stands.
    sentence: &'b mut AyazSentence<'a>,
    /// Who writes the condition.
    place: AyazConditionPlace,
    /// Whether it stands between two parentheses now.
    is_inside: bool,
}

impl<'a, 'b> AyazConditionReader<'a, 'b> {
    /// Takes the sentence from where it stands.
    pub fn new(sentence: &'b mut AyazSentence<'a>, place: AyazConditionPlace) -> Self {
        Self { sentence, place, is_inside: false }
    }

    /// One condition, or several that are joined.
    pub fn read(&mut self) -> Result<AyazCondition, AyazError> {
        let first = self.read_one()?;
        self.read_joined(first)
    }

    /// Reads what is joined to the first one. With two different words between them nobody knows
    /// which goes first, so parentheses have to say it.
    pub fn read_joined(&mut self, first: AyazCondition) -> Result<AyazCondition, AyazError> {
        let Some(join) = self.join() else { return Ok(first) };
        let mut all = vec![first];
        while let Some(next) = self.join() {
            if next != join {
                return Err(self.sentence.error(self.which_first(join, next)));
            }
            if join == AyazKeyword::Xor && all.len() == 2 {
                return Err(self.sentence.error(self.only_two(join)));
            }
            self.sentence.step();
            all.push(self.read_one()?);
        }
        Ok(match (join, <[AyazCondition; 2]>::try_from(all)) {
            (AyazKeyword::And, all) => AyazCondition::All(all.map_or_else(|all| all, Vec::from)),
            (AyazKeyword::Xor, Ok(both)) => AyazCondition::One(Box::new(both)),
            (_, all) => AyazCondition::Any(all.map_or_else(|all| all, Vec::from)),
        })
    }

    /// The word that joins, if one stands here.
    pub fn join(&self) -> Option<AyazKeyword> {
        use AyazKeyword::{And, Or, Xor};
        self.sentence.now().keyword().filter(|keyword| matches!(keyword, And | Or | Xor))
    }

    /// Two different words join, and no parentheses say which goes first.
    fn which_first(&self, join: AyazKeyword, next: AyazKeyword) -> AyazMessage {
        let [join, next] = [join, next].map(|word| self.sentence.vocabulary().spelling_of(word));
        ayaz_message!(4020; "'{join}' and '{next}' stand here together. Which one goes first? Say \
            it with parentheses: a {join} (b {next} c)."; join, next)
    }

    /// A third one behind `xor`.
    fn only_two(&self, xor: AyazKeyword) -> AyazMessage {
        let [xor, measure] =
            [xor, AyazKeyword::Measure].map(|word| self.sentence.vocabulary().spelling_of(word));
        ayaz_message!(4021; "'{xor}' stands between two: one of them, and not both. For more of \
            them count with '{measure}', and compare it with one."; xor, measure)
    }

    /// A condition that is not joined with another one.
    pub fn read_one(&mut self) -> Result<AyazCondition, AyazError> {
        let token = self.sentence.now();
        if token.is_keyword(AyazKeyword::Not) {
            return self.read_not();
        }
        if AyazResult::of(token.keyword()).is_some() {
            return Err(self.sentence.error(self.no_question(&token.text)));
        }
        if token.is_sign("(") {
            return self.read_parentheses();
        }
        self.check_own()?;
        match token.kind {
            AyazTokenKind::Text => {
                Err(self.sentence.error(ayaz_message!(4022; "No text here; a text cannot be \
                    compared.")))
            }
            AyazTokenKind::Number(_) => {
                let left = self.read_operand()?;
                self.read_comparison(left)
            }
            _ if self.is_call() => self.read_call(),
            AyazTokenKind::Name => self.read_name(),
            _ => Err(self.sentence.error(ayaz_message!(4023; "A condition stands here, such as \
                first_guard.sleeps(), not {found}."; found => self.sentence.describe()))),
        }
    }

    /// The opposite of one condition. A comparison has a sign that one can turn round.
    fn read_not(&mut self) -> Result<AyazCondition, AyazError> {
        let not = self.sentence.now();
        self.sentence.step();
        if self.sentence.now().is_keyword(AyazKeyword::Not) {
            return Err(self
                .sentence
                .error(ayaz_message!(4024; "Once '{name}' is enough."; name = not.text)));
        }
        let one = self.read_one()?;
        if let AyazCondition::Compare(..) = one {
            let message =
                ayaz_message!(4025; "Turn the sign round instead: <> for =, <= for >, >= for <.");
            return Err(not.place.error(message));
        }
        Ok(AyazCondition::Not(Box::new(one)))
    }

    /// Somebody asks how something went, and does not say what.
    fn no_question(&self, result: &str) -> AyazMessage {
        let [on, last, wait] = [AyazKeyword::On, AyazKeyword::Finally, AyazKeyword::Await]
            .map(|word| self.sentence.vocabulary().spelling_of(word));
        ayaz_message!(3004; "How a script went is no question. Write '{on} {result}', in '{last}' \
            or under '{wait}'."; on, result, last, wait)
    }

    /// Reads `(a or b)`. One pair is enough; what is deeper gets a name of its own.
    fn read_parentheses(&mut self) -> Result<AyazCondition, AyazError> {
        let start = self.sentence.now();
        if self.is_inside {
            let measure = self.sentence.vocabulary().spelling_of(AyazKeyword::Measure);
            return Err(self.sentence.error(ayaz_message!(4026; "No parentheses inside \
                parentheses. Say it in two scripts, or give a part a name with '{measure}'.";
                measure)));
        }
        self.sentence.step();
        self.is_inside = true;
        let inside = self.read()?;
        self.is_inside = false;
        use AyazCondition::{All, Any, One};
        if !matches!(inside, All(_) | Any(_) | One(_)) {
            return Err(start.place.error(
                ayaz_message!(4027; "Nothing is joined in these parentheses, so there is \
                    no need for them."),
            ));
        }
        self.sentence.expect_sign(")")?;
        Ok(inside)
    }

    /// Whether somebody is asked here: `door.is_open()`, or `is_open()` in a type.
    fn is_call(&self) -> bool {
        self.is_own() || self.sentence.now().is_word() && self.sentence.next().is_sign(".")
    }

    /// Whether a type asks itself here: `is_open()`.
    pub fn is_own(&self) -> bool {
        let is_name = self.sentence.now().kind == AyazTokenKind::Name;
        self.place == AyazConditionPlace::Type && is_name && self.sentence.next().is_sign("(")
    }

    /// A type knows nobody but itself, so it cannot ask `door.is_open()`.
    fn check_own(&self) -> Result<(), AyazError> {
        let is_name = self.sentence.now().kind == AyazTokenKind::Name;
        let is_other = is_name && self.sentence.next().is_sign(".");
        if self.place != AyazConditionPlace::Type || !is_other {
            return Ok(());
        }
        let [when, constant] = [AyazKeyword::When, AyazKeyword::Constant]
            .map(|word| self.sentence.vocabulary().spelling_of(word));
        Err(self.sentence.error(ayaz_message!(2006; "A type knows only itself. Behind '{when}' \
            stand its own questions, such as is_open(), and a constant ({constant}); not \
            {found}."; when,
            constant, found => self.sentence.describe())))
    }

    /// A question or an event, and with a sign behind it a number that somebody knows.
    fn read_call(&mut self) -> Result<AyazCondition, AyazError> {
        let call = if self.is_own() {
            AyazCall::read_own(self.sentence)?
        } else {
            AyazCall::read(self.sentence)?
        };
        if self.is_compared() {
            return self.read_comparison(AyazOperand::Call(call));
        }
        Ok(AyazCondition::Call(call))
    }

    /// A name alone: a value that is yes or no, a script and how it went, or a number to compare.
    fn read_name(&mut self) -> Result<AyazCondition, AyazError> {
        let name = AyazName::from(self.sentence.now());
        self.sentence.step();
        let results = self.read_results()?;
        if !results.is_empty() {
            return Ok(AyazCondition::Ends(name, results));
        }
        if self.is_compared() {
            return self.read_comparison(AyazOperand::Name(name));
        }
        Ok(AyazCondition::Name(name))
    }

    /// Reads `flawless`, or `flawless or flawed`. An `or` in front of something else is left for
    /// whoever reads on.
    pub fn read_results(&mut self) -> Result<Vec<AyazResult>, AyazError> {
        let mut all = Vec::new();
        while let Some(result) = AyazResult::of(self.sentence.now().keyword()) {
            if all.contains(&result) {
                let word = &self.sentence.now().text;
                return Err(self
                    .sentence
                    .error(ayaz_message!(3005; "'{word}' stands here twice."; word)));
            }
            all.push(result);
            self.sentence.step();
            let has_more = AyazResult::of(self.sentence.next().keyword()).is_some();
            if !(has_more && self.sentence.accept_keyword(AyazKeyword::Or)) {
                break;
            }
        }
        Ok(all)
    }

    /// Whether a sign stands here that compares, or one that calculates: that one is wrong here,
    /// and `read_comparison` says so.
    fn is_compared(&self) -> bool {
        let token = self.sentence.now();
        let is_sign = token.kind == AyazTokenKind::Sign;
        is_sign && (Self::calculates(&token.text) || AyazComparison::of(&token.text).is_some())
    }

    /// Whether a sign belongs to a calculation.
    fn calculates(sign: &str) -> bool {
        matches!(sign, "+" | "-" | "*" | "/")
    }

    /// Reads the sign and what stands behind it.
    fn read_comparison(&mut self, left: AyazOperand) -> Result<AyazCondition, AyazError> {
        let sign = self.sentence.now();
        let is_sign = sign.kind == AyazTokenKind::Sign;
        if is_sign && Self::calculates(&sign.text) {
            let measure = self.sentence.vocabulary().spelling_of(AyazKeyword::Measure);
            let message = ayaz_message!(4028; "No calculation here. Give it a name with \
                '{measure}'."; measure);
            return Err(self.sentence.error(message));
        }
        let Some(comparison) = AyazComparison::of(&sign.text).filter(|_| is_sign) else {
            return Err(self
                .sentence
                .error(ayaz_message!(4029; "Compare it with = <> > < >= <=; \
                here stands {found}."; found => self.sentence.describe())));
        };
        self.sentence.step();
        let right = self.read_operand()?;
        Ok(AyazCondition::Compare(left, comparison, right))
    }

    /// One side of a comparison.
    fn read_operand(&mut self) -> Result<AyazOperand, AyazError> {
        self.check_own()?;
        if let AyazTokenKind::Number(number) = self.sentence.now().kind
            && (self.place == AyazConditionPlace::Query || number.is_zero())
        {
            let place = self.sentence.now().place.clone();
            self.sentence.step();
            return Ok(AyazOperand::Number(number, place));
        }
        if self.is_own() {
            return Ok(AyazOperand::Call(AyazCall::read_own(self.sentence)?));
        }
        if self.is_call() {
            return Ok(AyazOperand::Call(AyazCall::read(self.sentence)?));
        }
        Ok(AyazOperand::Name(self.sentence.value_name()?))
    }
}
