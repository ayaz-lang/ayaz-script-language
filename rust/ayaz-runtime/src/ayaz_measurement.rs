use crate::AyazRuntime;
use crate::ayaz_sight::{AyazSight, AyazSilence};
use ayaz_analyzer::{
    AyazBoundCalculation, AyazBoundMeasure, AyazBoundName, AyazBoundQuery, AyazBoundSource,
    AyazBoundValue, AyazSymbolId,
};
use ayaz_lexer::{AyazMath, AyazNumber};
use ayaz_parser::{AyazOperation, AyazOrder};

/// Works out measures.
impl AyazRuntime {
    /// How much a measure is. It is worked out once, and kept until something changes on which it
    /// hangs.
    ///
    /// Those that it reads are worked out before it, from a list and not one inside the other. So
    /// no chain of measures is too long.
    pub(crate) fn measured(&self, id: AyazSymbolId) -> Result<AyazNumber, AyazSilence> {
        let mut open = vec![id];
        while let Some(&next) = open.last() {
            if self.values.borrow().contains_key(&next) {
                open.pop();
                continue;
            }
            let needs = self.tree.needs.get(&next).map(Vec::as_slice).unwrap_or_default();
            let known = open.len();
            open.extend(needs.iter().filter(|id| !self.values.borrow().contains_key(id)));
            if open.len() == known {
                let value = self.work_out(next);
                self.values.borrow_mut().insert(next, value);
                open.pop();
            }
        }
        let value = self.values.borrow().get(&id).cloned();
        value.unwrap_or_else(|| Err(AyazSilence("nobody has measured it".to_string())))
    }

    /// Works one out. Everything that it reads is there.
    fn work_out(&self, id: AyazSymbolId) -> Result<AyazNumber, AyazSilence> {
        let sight = AyazSight::new(self);
        match self.model.measures.get(&id) {
            Some(AyazBoundMeasure::Calculation(own)) => sight.calculate(own),
            Some(AyazBoundMeasure::Query(query)) => sight.query(query),
            None => Ok(0.into()),
        }
    }
}

impl AyazSight<'_> {
    /// `(a + b) * c`
    fn calculate(&self, own: &AyazBoundCalculation) -> Result<AyazNumber, AyazSilence> {
        let (operation, parts) = match own {
            AyazBoundCalculation::Value(value) => return self.number_of(value),
            AyazBoundCalculation::Join(operation, parts) => (*operation, parts),
        };
        let mut all: Option<AyazNumber> = None;
        for part in parts {
            let next = self.calculate(part)?;
            all = Some(match all {
                None => next,
                Some(_) if operation.shares() && next.is_zero() => {
                    let name = self.name_of_part(part);
                    let why = format!("divided by '{name}', which is zero");
                    return Err(AyazSilence(why));
                }
                Some(all) => Self::join(operation, all, next),
            });
        }
        Ok(all.unwrap_or(0.into()))
    }

    /// The name of something by which one divides.
    fn name_of_part(&self, part: &AyazBoundCalculation) -> &str {
        match part {
            AyazBoundCalculation::Value(AyazBoundValue::Name(AyazBoundName::Symbol(id))) => {
                self.runtime.model.name_of(*id)
            }
            _ => "",
        }
    }

    /// Two numbers make one. Past the end of all numbers it stops at the end: a rule never breaks
    /// on it.
    fn join(operation: AyazOperation, a: AyazNumber, b: AyazNumber) -> AyazNumber {
        let zero = AyazNumber::from(0);
        let (sum, is_up) = match operation {
            AyazOperation::Add => (a.plus(b), a > zero),
            AyazOperation::Subtract => (a.minus(b), a > zero),
            AyazOperation::Multiply => (a.multiplied_by(b), (a > zero) == (b > zero)),
            AyazOperation::Divide => (a.divided_by(b), (a > zero) == (b > zero)),
            AyazOperation::Math(AyazMath::Min) => (Some(a.min(b)), true),
            AyazOperation::Math(AyazMath::Max) => (Some(a.max(b)), true),
            AyazOperation::Math(_) => (a.rest_of(b), true),
        };
        let end = if is_up { AyazNumber::BIGGEST } else { AyazNumber::BIGGEST.turned() };
        sum.unwrap_or(end)
    }

    /// Goes through many, and says one thing about them.
    fn query(&self, query: &AyazBoundQuery) -> Result<AyazNumber, AyazSilence> {
        let most = query.limit.unwrap_or(u32::MAX);
        let (from, to, step) = match &query.source {
            AyazBoundSource::Things(call) => {
                let fact = self.fact(call);
                let things = fact.map(|fact| self.runtime.memory.things(&fact));
                let mut found = 0;
                for thing in things.unwrap_or_default() {
                    let sight = Self { subject: Some(thing), ..*self };
                    let filter = query.filter.as_ref();
                    if filter.map_or(Ok(true), |filter| sight.is(filter))? {
                        found += 1;
                    }
                }
                let most = if query.what == AyazMath::Exist { 1 } else { most };
                return Ok(found.min(most).into());
            }
            AyazBoundSource::Range(from, to, step) => (from, to, *step),
        };
        let (from, to) = (self.number_of(from)?, self.number_of(to)?);
        let mut all = self.numbers(query, from, to, step)?;
        match query.order {
            Some(AyazOrder::Up) => all.sort(),
            Some(AyazOrder::Down) => all.sort_by(|one, two| two.cmp(one)),
            None => {}
        }
        all.truncate(usize::try_from(most).unwrap_or(usize::MAX));
        Ok(Self::say(query.what, &all))
    }

    /// The numbers from one to another that count.
    fn numbers(
        &self,
        query: &AyazBoundQuery,
        from: AyazNumber,
        to: AyazNumber,
        step: AyazNumber,
    ) -> Result<Vec<AyazNumber>, AyazSilence> {
        let mut all = Vec::new();
        for count in 0..Self::MOST {
            let next = step.multiplied_by(count.into()).and_then(|way| from.plus(way));
            let Some(next) = next.filter(|next| *next <= to) else { break };
            let sight = Self { number: Some(next), ..*self };
            if query.filter.as_ref().map_or(Ok(true), |filter| sight.is(filter))? {
                all.push(next);
            }
        }
        Ok(all)
    }

    /// The most numbers through which one query goes.
    const MOST: u32 = 100_000;

    /// One thing about many numbers. About none at all it is zero.
    fn say(what: AyazMath, all: &[AyazNumber]) -> AyazNumber {
        let count = AyazNumber::from(u32::try_from(all.len()).unwrap_or(u32::MAX));
        let sum = || all.iter().try_fold(AyazNumber::from(0), |sum, next| sum.plus(*next));
        let zero = AyazNumber::from(0);
        match what {
            AyazMath::Count => count,
            AyazMath::Exist => count.min(1.into()),
            AyazMath::Min => all.iter().min().copied().unwrap_or(zero),
            AyazMath::Max => all.iter().max().copied().unwrap_or(zero),
            _ if all.is_empty() => zero,
            AyazMath::Average => {
                sum().and_then(|sum| sum.divided_by(count)).unwrap_or(AyazNumber::BIGGEST)
            }
            _ => sum().unwrap_or(AyazNumber::BIGGEST),
        }
    }
}
