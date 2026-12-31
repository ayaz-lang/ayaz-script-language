use crate::{
    AyazBinder, AyazBoundCondition, AyazBoundName, AyazBoundValue, AyazDeclaration, AyazOfferKind,
    AyazValueType,
};
use ayaz_lexer::{AyazBasic, AyazError, AyazKeyword};
use ayaz_parser::{AyazCall, AyazCondition, AyazName, AyazResult};

/// Binds conditions.
impl AyazBinder<'_> {
    /// Finds all names in a condition, from the left to the right.
    pub fn bind_condition(
        &mut self,
        condition: &AyazCondition,
    ) -> Result<AyazBoundCondition, AyazError> {
        use AyazBoundCondition as Bound;
        Ok(match condition {
            AyazCondition::Not(inside) => Bound::Not(Box::new(self.bind_condition(inside)?)),
            AyazCondition::All(all) => Bound::All(self.bind_several(all)?),
            AyazCondition::Any(all) => {
                self.bind_ends_once(all)?;
                Bound::Any(self.bind_several(all)?)
            }
            AyazCondition::One(both) => {
                let [left, right] = both.as_ref();
                Bound::One(Box::new([self.bind_condition(left)?, self.bind_condition(right)?]))
            }
            AyazCondition::Compare(left, sign, right) => {
                self.bind_comparison(left, *sign, right)?
            }
            AyazCondition::Ends(name, results) => {
                if let Some(kind) = self.subject_of(&name.text) {
                    return Err(name.place.error(self.is_no_question(name, kind)));
                }
                let is_script = |own: &AyazDeclaration| matches!(own, AyazDeclaration::Script(_));
                if !self.declaration(&name.text).is_some_and(is_script) {
                    self.check_own(name)?;
                }
                let id = self.model.find(self.page, name, "a script", is_script)?;
                if self.script.as_ref().is_some_and(|own| own.id == id) {
                    let message = "A script does not wait for its own end.";
                    return Err(name.place.error(message));
                }
                let mut results = results.clone();
                results.sort();
                Bound::Ends(id, results)
            }
            AyazCondition::Call(call) => self.bind_question(call)?,
            AyazCondition::Name(name) => self.bind_name(name)?,
        })
    }

    /// Several that are joined.
    fn bind_several(
        &mut self,
        all: &[AyazCondition],
    ) -> Result<Vec<AyazBoundCondition>, AyazError> {
        all.iter().map(|one| self.bind_condition(one)).collect()
    }

    /// One thing is written in one way: `Night flawless or Night failed` is said shorter.
    fn bind_ends_once(&mut self, all: &[AyazCondition]) -> Result<(), AyazError> {
        let mut known: Vec<(&AyazName, &[AyazResult])> = Vec::new();
        for one in all {
            let AyazCondition::Ends(name, results) = one else { continue };
            let before = known.iter().find(|(own, _)| own.text == name.text);
            if let Some((_, before)) = before {
                let mut both = [before, results.as_slice()].concat();
                both.sort();
                both.dedup();
                let both = AyazCondition::Ends(name.clone(), both).to_text(self.vocabulary);
                return Err(name
                    .place
                    .error(format!("'{name}' stands here twice. Once is enough: {both}.")));
            }
            known.push((name, results));
        }
        Ok(())
    }

    /// Something that somebody answers with yes or no, or that happens.
    pub(crate) fn bind_question(
        &mut self,
        call: &AyazCall,
    ) -> Result<AyazBoundCondition, AyazError> {
        if let Some(name) = self.handed_on(call) {
            return self.bind_handed_on(name, &call.name);
        }
        let bound = self.bind_call(call)?;
        let name = self.name_of_offer(&bound);
        let message = match self.kind_of(&bound) {
            AyazOfferKind::Event if self.subject.is_some() => {
                format!("'{name}' is an event; a query asks a question.")
            }
            AyazOfferKind::Event => return Ok(AyazBoundCondition::Happens(bound)),
            AyazOfferKind::Question(AyazBasic::Bool) => {
                return Ok(AyazBoundCondition::Asks(bound));
            }
            AyazOfferKind::Question(_) => Self::only_compared(&name, "gives a number"),
            AyazOfferKind::Many(_) => format!(
                "'{name}' gives many things, not yes or no. Go through them with '{}'.",
                self.word(AyazKeyword::Measure)
            ),
            AyazOfferKind::Order => {
                format!(
                    "'{name}' is a command; here stands a question or an event.{}",
                    self.how_it_went(call)
                )
            }
        };
        Err(call.place().error(message))
    }

    /// Behind `when` a command may stand, but only in front, and with a word how it went.
    fn how_it_went(&self, call: &AyazCall) -> String {
        if self.own.is_none() {
            return String::new();
        }
        let [event, when, flawless, and] =
            [AyazKeyword::Event, AyazKeyword::When, AyazKeyword::Flawless, AyazKeyword::And]
                .map(|word| self.word(word));
        format!(
            " How a command went stands first: {event} done {when} {}() {flawless} {and} ...",
            call.name
        )
    }

    /// A number or a time is no answer to a question. It has to be compared.
    fn only_compared(name: &str, what: &str) -> String {
        format!("'{name}' {what}. Compare it with = <> > < >= <=.")
    }

    /// A name alone. It has to be a value that is yes or no.
    fn bind_name(&mut self, name: &AyazName) -> Result<AyazBoundCondition, AyazError> {
        let message = match self.subject_of(&name.text) {
            Some(kind) => self.is_no_question(name, kind),
            None => {
                self.check_own(name)?;
                self.check_one(name)?;
                match self.declaration(&name.text) {
                    Some(AyazDeclaration::Script(_)) => {
                        let [flawless, flawed, failed] =
                            [AyazKeyword::Flawless, AyazKeyword::Flawed, AyazKeyword::Failed]
                                .map(|word| self.word(word));
                        format!(
                            "Behind a script stands how it went: {flawless}, {flawed} or {failed}."
                        )
                    }
                    Some(own) if own.basic().is_none() => format!(
                        "A condition stands here, such as first_guard.sleeps(), not '{name}'."
                    ),
                    _ => return self.bind_truth(name),
                }
            }
        };
        Err(name.place.error(message))
    }

    /// The name of a query stands alone. A number has to be compared, and a thing has to be asked.
    pub(crate) fn is_no_question(&self, name: &AyazName, kind: AyazValueType) -> String {
        let AyazValueType::Thing(kind) = kind else {
            return Self::only_compared(&name.text, "is a number");
        };
        format!(
            "'{name}' is a {}, not a number; ask a question about it, such as {name}.sleeps().",
            self.model.name_of(kind)
        )
    }

    /// A value alone.
    fn bind_truth(&mut self, name: &AyazName) -> Result<AyazBoundCondition, AyazError> {
        let (bound, basic) = self.bind_value(name, None)?;
        self.only_truth(&name.text, bound, basic).map_err(|message| name.place.error(message))
    }

    /// A value alone is a condition only when it is yes or no.
    pub(crate) fn only_truth(
        &self,
        name: &str,
        bound: AyazBoundName,
        basic: AyazBasic,
    ) -> Result<AyazBoundCondition, String> {
        Err(match basic {
            AyazBasic::Bool => return Ok(AyazBoundCondition::Value(AyazBoundValue::Name(bound))),
            AyazBasic::Text => format!("'{name}' is a text, it cannot be compared."),
            AyazBasic::Time => Self::only_compared(name, "is a time"),
            _ => Self::only_compared(name, "is a number"),
        })
    }

    /// Behind `when` a type speaks. It knows nobody, only itself and the values that never change.
    pub(crate) fn check_own(&self, name: &AyazName) -> Result<(), AyazError> {
        let Some(own) = self.own else { return Ok(()) };
        if let Some(AyazDeclaration::Constant(_)) = self.declaration(&name.text) {
            return Ok(());
        }
        let offer = self.model.offer_of(own, &name.text).and_then(|id| self.model.offer(id));
        Err(name.place.error(match offer.map(|own| own.kind) {
            Some(AyazOfferKind::Event) => {
                format!("'{name}' is an event and over in a moment. Say what it follows from.")
            }
            Some(_) => format!("Parentheses belong to it: {name}()."),
            None => format!(
                "A type knows only itself. Behind '{}' stand its own questions, such as is_open(), \
                 and a '{}'; not '{name}'.",
                self.word(AyazKeyword::When),
                self.word(AyazKeyword::Constant)
            ),
        }))
    }
}
