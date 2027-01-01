use crate::{AyazArgument, AyazArgumentValue, AyazFact, AyazKey, AyazRuntime, AyazThing};
use ayaz_analyzer::{
    AyazBoundCall, AyazBoundCondition, AyazBoundName, AyazBoundValue, AyazDeclaration, AyazSymbolId,
};
use ayaz_lexer::{AyazBasic, AyazNumber};
use ayaz_parser::AyazValue;

/// There is nothing to say, and nothing is made up in its place: something that the host never
/// told, or something that is divided by zero. It holds what to say to people.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AyazSilence(pub String);

/// Looks at the world in one moment, with the eyes of one who asks.
#[derive(Clone, Copy)]
pub(crate) struct AyazSight<'a> {
    /// Where everything stands.
    pub runtime: &'a AyazRuntime,
    /// What the script that asks knows by its own names. A `trigger` knows only whom it is about.
    pub given: &'a [Option<AyazArgument>],
    /// The one of whom a query speaks, or a type behind `when`.
    pub subject: Option<&'a AyazThing>,
    /// The number at which a query is.
    pub number: Option<AyazNumber>,
}

impl AyazRuntime {
    /// Looks with the eyes of a script that runs.
    pub(crate) fn sight_of(&self, run: u64) -> AyazSight<'_> {
        let given = self.runs.get(&run).map(|run| run.given.as_slice()).unwrap_or_default();
        AyazSight { given, ..AyazSight::new(self) }
    }
}

impl<'a> AyazSight<'a> {
    /// Looks without knowing anything but what everybody knows.
    pub fn new(runtime: &'a AyazRuntime) -> Self {
        Self { runtime, given: &[], subject: None, number: None }
    }

    /// Whether it is so.
    pub fn is(&self, condition: &AyazBoundCondition) -> Result<bool, AyazSilence> {
        use AyazBoundCondition::*;
        Ok(match condition {
            Not(inside) => !self.is(inside)?,
            // From the left to the right, and no further than one has to.
            All(all) => {
                for one in all {
                    if !self.is(one)? {
                        return Ok(false);
                    }
                }
                true
            }
            Any(all) => {
                for one in all {
                    if self.is(one)? {
                        return Ok(true);
                    }
                }
                false
            }
            One(both) => {
                let [left, right] = both.as_ref();
                self.is(left)? != self.is(right)?
            }
            Compare(left, sign, right) => sign.holds(self.number_of(left)?, self.number_of(right)?),
            Asks(call) => !self.answer(call)?.is_zero(),
            Value(value) => !self.number_of(value)?.is_zero(),
            Happens(call) => {
                let happened = self.fact(call).map(AyazKey::Fact);
                happened.is_some() && happened == self.runtime.happened
            }
            Ends(script, results) => match &self.runtime.happened {
                Some(AyazKey::End(own, result)) => own == script && results.contains(result),
                _ => false,
            },
        })
    }

    /// How the numbers in a condition stand now, such as `2 >= 3`. Without a number there is
    /// nothing to show.
    pub fn stand(&self, condition: &AyazBoundCondition) -> Option<String> {
        use AyazBoundCondition::*;
        let join = |word: &str, all: &[AyazBoundCondition]| {
            let all: Vec<_> = all.iter().filter_map(|one| self.stand(one)).collect();
            (!all.is_empty()).then(|| all.join(word))
        };
        match condition {
            Not(inside) => self.stand(inside).map(|stand| format!("not ({stand})")),
            All(all) => join(" and ", all),
            Any(all) => join(" or ", all),
            One(both) => join(" xor ", both.as_slice()),
            Compare(left, sign, right) => {
                Some(format!("{} {} {}", self.show(left), sign.sign(), self.show(right)))
            }
            _ => None,
        }
    }

    /// One side of a comparison, for people.
    fn show(&self, value: &AyazBoundValue) -> String {
        let Ok(number) = self.number_of(value) else { return "?".to_string() };
        let is_time = match value {
            AyazBoundValue::Number(_) => false,
            AyazBoundValue::Name(name) => self.basic_of(*name) == Some(AyazBasic::Time),
            AyazBoundValue::Call(call) => {
                self.runtime.model.basic_of(call.offer) == Some(AyazBasic::Time)
            }
        };
        let unit = if is_time { " s" } else { "" };
        format!("{}{unit}", number.rounded(2))
    }

    /// Whether a name stands for a number, a time, or something else.
    fn basic_of(&self, name: AyazBoundName) -> Option<AyazBasic> {
        match name {
            AyazBoundName::Symbol(id) => self.runtime.model.symbol(id)?.declaration.basic(),
            AyazBoundName::Local(at) => match self.given.get(at)?.as_ref()?.value {
                AyazArgumentValue::Time(_) => Some(AyazBasic::Time),
                _ => Some(AyazBasic::Number),
            },
            AyazBoundName::Subject | AyazBoundName::Own => Some(AyazBasic::Number),
        }
    }

    /// How much a value is. Yes is one, and no is zero.
    pub fn number_of(&self, value: &AyazBoundValue) -> Result<AyazNumber, AyazSilence> {
        match value {
            AyazBoundValue::Number(number) => Ok(*number),
            AyazBoundValue::Call(call) => self.answer(call),
            AyazBoundValue::Name(name) => self.number_of_name(*name),
        }
    }

    /// How much stands behind a name.
    fn number_of_name(&self, name: AyazBoundName) -> Result<AyazNumber, AyazSilence> {
        match name {
            AyazBoundName::Symbol(id) => self.number_of_symbol(id),
            AyazBoundName::Local(at) => {
                let given = self.given.get(at).and_then(Option::as_ref);
                // Before a script runs its own names stand for nothing, and that is not zero.
                let given = given.ok_or_else(|| AyazSilence("it was never given".to_string()));
                given.map(AyazArgument::number)
            }
            AyazBoundName::Subject | AyazBoundName::Own => Ok(self.number.unwrap_or(0.into())),
        }
    }

    /// How much a `const` or a `measure` is.
    fn number_of_symbol(&self, id: AyazSymbolId) -> Result<AyazNumber, AyazSilence> {
        match self.runtime.model.symbol(id).map(|own| &own.declaration) {
            Some(AyazDeclaration::Constant(own)) => Ok(match own.value {
                AyazValue::Number(number) | AyazValue::Time(number) => number,
                AyazValue::Text(_) => 0.into(),
            }),
            Some(AyazDeclaration::Measure(_)) => self.runtime.measured(id),
            _ => Ok(0.into()),
        }
    }

    /// What the host has written down as the answer.
    pub fn answer(&self, call: &AyazBoundCall) -> Result<AyazNumber, AyazSilence> {
        let fact = self.fact(call);
        let answer = fact.as_ref().and_then(|fact| self.runtime.memory.answer(fact));
        answer.ok_or_else(|| {
            let what = match self.runtime.model.basic_of(call.offer) {
                Some(AyazBasic::Bool) => "yes or no",
                Some(AyazBasic::Time) => "a time",
                _ => "a number",
            };
            let fact = fact.map(|fact| self.runtime.text_of(&fact)).unwrap_or_default();
            AyazSilence(format!("{fact} is not in the notebook. The host has to write it: {what}."))
        })
    }

    /// The line of the notebook that a call means.
    pub fn fact(&self, call: &AyazBoundCall) -> Option<AyazFact> {
        let about: Option<Vec<_>> = call.given.iter().map(|name| self.thing(*name)).collect();
        Some(AyazFact { owner: self.thing(call.owner)?, offer: call.offer, about: about? })
    }

    /// Whom a name means.
    pub fn thing(&self, name: AyazBoundName) -> Option<AyazThing> {
        match name {
            AyazBoundName::Symbol(id) => Some(AyazThing::Symbol(id)),
            AyazBoundName::Subject | AyazBoundName::Own => self.subject.cloned(),
            AyazBoundName::Local(at) => self.given.get(at)?.as_ref()?.thing().cloned(),
        }
    }

    /// What a name stands for in this moment, to hand it over.
    pub fn take(&self, name: AyazBoundName) -> Result<AyazArgument, AyazSilence> {
        let id = match name {
            AyazBoundName::Symbol(id) => id,
            AyazBoundName::Local(at) => {
                let given = self.given.get(at).cloned().flatten();
                return given.ok_or_else(|| AyazSilence("it was never given".to_string()));
            }
            AyazBoundName::Subject | AyazBoundName::Own => {
                return Err(AyazSilence("nobody is meant".to_string()));
            }
        };
        let model = &self.runtime.model;
        let declared = model.symbol(id).map(|own| &own.declaration);
        let value = match declared {
            Some(AyazDeclaration::Constant(own)) => match &own.value {
                AyazValue::Number(number) => AyazArgumentValue::Number(*number),
                AyazValue::Time(number) => AyazArgumentValue::Time(*number),
                AyazValue::Text(text) => AyazArgumentValue::Text(text.clone()),
            },
            Some(AyazDeclaration::Measure(own)) => {
                let number = self.runtime.measured(id)?;
                match own.kind {
                    AyazBasic::Bool => AyazArgumentValue::Truth(!number.is_zero()),
                    AyazBasic::Time => AyazArgumentValue::Time(number),
                    _ => AyazArgumentValue::Number(number),
                }
            }
            _ => AyazArgumentValue::Thing(AyazThing::Symbol(id)),
        };
        Ok(AyazArgument { name: model.name_of(id).to_string(), value })
    }
}
