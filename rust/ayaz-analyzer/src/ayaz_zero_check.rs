use crate::{
    AyazBinder, AyazBoundCondition, AyazBoundMeasure, AyazBoundName, AyazBoundSource,
    AyazBoundValue, AyazSymbolId,
};
use ayaz_lexer::{AyazError, AyazNumber, AyazPlace, ayaz_message};
use std::collections::HashSet;

/// Looks whether somebody divides by something that can be zero, and has not asked first. A
/// condition is one moment, so whoever divides in it can ask in front of it, and has to:
/// `guests <> 0 and share > most`.
impl AyazBinder<'_> {
    /// Says so when it is not asked.
    pub(crate) fn check_zero(
        &self,
        condition: &AyazBoundCondition,
        place: &AyazPlace,
    ) -> Result<(), AyazError> {
        let zeros = self.zeros_in(condition, &HashSet::new());
        let Some(&zero) = zeros.first() else { return Ok(()) };
        let name = self.model.name_of(zero);
        Err(place
            .error(ayaz_message!(4108; "Here is divided by '{name}', and it can be zero. Ask \
            that first, in this line: {name} <> 0 and ..."; name)))
    }

    /// What a measure divides by: what those divide by that it reads, and then its own. A query may
    /// have asked for it in its `where`, and then nobody else has to.
    pub(crate) fn divisors_of(&self, id: AyazSymbolId) -> Vec<AyazSymbolId> {
        let Some(measure) = self.model.measures.get(&id) else { return Vec::new() };
        let of_value = |own: &AyazBoundValue| {
            let own = Self::symbol_of(own).and_then(|id| self.model.divisors.get(&id));
            own.cloned().unwrap_or_default()
        };
        let mut found = match measure {
            AyazBoundMeasure::Calculation(_) => {
                measure.values().into_iter().flat_map(of_value).collect()
            }
            AyazBoundMeasure::Query(query) => {
                let mut ends = match &query.source {
                    AyazBoundSource::Things(_) => Vec::new(),
                    AyazBoundSource::Range(from, to, _) => [of_value(from), of_value(to)].concat(),
                };
                let filter = query.filter.iter();
                ends.extend(filter.flat_map(|own| self.zeros_in(own, &HashSet::new())));
                ends
            }
        };
        // A `const` was looked at where it stands; only a measure can become zero.
        let own = measure.divisors().into_iter();
        found.extend(own.filter(|id| self.model.measures.contains_key(id)));
        let mut seen = HashSet::new();
        found.retain(|id| seen.insert(*id));
        found
    }

    /// Everything that is divided by and was not asked about. What is in `asked` was.
    fn zeros_in(
        &self,
        condition: &AyazBoundCondition,
        asked: &HashSet<AyazSymbolId>,
    ) -> Vec<AyazSymbolId> {
        use AyazBoundCondition::*;
        let (all, is_and) = match condition {
            Not(inside) => return self.zeros_in(inside, asked),
            One(both) => return both.iter().flat_map(|one| self.zeros_in(one, asked)).collect(),
            All(all) => (all, true),
            Any(all) => (all, false),
            _ => {
                let names = condition.values().into_iter().filter_map(Self::symbol_of);
                let zeros = names.filter_map(|id| self.model.divisors.get(&id)).flatten().copied();
                return zeros.filter(|id| !asked.contains(id)).collect();
            }
        };
        // They are asked from the left to the right, and `and` stops at the first no, `or` at the
        // first yes. So what stands in front protects what stands behind.
        let (mut asked, mut zeros) = (asked.clone(), Vec::new());
        for one in all {
            zeros.extend(self.zeros_in(one, &asked));
            asked.extend(self.not_zero(one, is_and));
        }
        zeros
    }

    /// What is surely not zero when the condition is so, or when it is not.
    fn not_zero(&self, condition: &AyazBoundCondition, is_so: bool) -> Vec<AyazSymbolId> {
        use AyazBoundCondition::*;
        match condition {
            Not(inside) => self.not_zero(inside, !is_so),
            All(all) if is_so => all.iter().flat_map(|one| self.not_zero(one, true)).collect(),
            Any(all) if !is_so => all.iter().flat_map(|one| self.not_zero(one, false)).collect(),
            Compare(left, sign, right) => {
                let zero = AyazNumber::from(0);
                let is_left = self.number_of(right).is_some_and(|b| sign.holds(zero, b) != is_so);
                let is_right = self.number_of(left).is_some_and(|a| sign.holds(a, zero) != is_so);
                let left = Self::symbol_of(left).filter(|_| is_left);
                left.into_iter().chain(Self::symbol_of(right).filter(|_| is_right)).collect()
            }
            _ => Vec::new(),
        }
    }

    /// The symbol behind a value, if it has a name.
    fn symbol_of(value: &AyazBoundValue) -> Option<AyazSymbolId> {
        match value {
            AyazBoundValue::Name(AyazBoundName::Symbol(id)) => Some(*id),
            _ => None,
        }
    }

    /// The number, when it is known before anything runs.
    fn number_of(&self, value: &AyazBoundValue) -> Option<AyazNumber> {
        match value {
            AyazBoundValue::Number(number) => Some(*number),
            AyazBoundValue::Name(name) => self.constant(*name),
            AyazBoundValue::Call(_) => None,
        }
    }
}
