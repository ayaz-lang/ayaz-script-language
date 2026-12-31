use crate::ayaz_gate::AyazGate;
use crate::ayaz_sight::{AyazSight, AyazSilence};
use crate::{AyazRuntime, AyazThing};
use ayaz_analyzer::{
    AyazBoundCondition, AyazBoundMany, AyazBoundMeasure, AyazBoundSource, AyazSymbolId,
};
use ayaz_lexer::{AyazBasic, AyazNumber, AyazPlace};

/// How a measure stands now, for whoever draws it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazMeasured {
    /// Its name.
    pub name: String,
    /// Where that stands.
    pub place: AyazPlace,
    /// What sort of value it has. One that gives many things has none.
    pub basic: Option<AyazBasic>,
    /// How much it is, and yes is one. Of many things it is how many they are. As long as something
    /// is missing that it needs, it is not known.
    pub is: Option<AyazNumber>,
    /// What is missing, in words for people.
    pub why: Option<String>,
    /// Everybody whom it goes through.
    pub among: Vec<AyazMember>,
    /// Those of them whom it has chosen, in their order.
    pub chosen: Vec<String>,
    /// Its `where`, if it has one.
    pub gate: Option<AyazGate>,
}

/// One of the many whom a measure goes through.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazMember {
    /// His name.
    pub name: String,
    /// Whether the `where` lets him through. As long as something is missing it is not known.
    pub is_in: Option<bool>,
}

impl AyazRuntime {
    /// Every measure of the project, as it stands now.
    pub fn measures(&self) -> Vec<AyazMeasured> {
        self.model.symbols().filter_map(|(id, _)| self.measure(id)).collect()
    }

    /// One of them.
    fn measure(&self, id: AyazSymbolId) -> Option<AyazMeasured> {
        let (symbol, sight) = (self.model.symbol(id)?, AyazSight::new(self));
        let name = symbol.name();
        let own = |is: Result<AyazNumber, AyazSilence>| AyazMeasured {
            name: name.text.clone(),
            place: name.place.clone(),
            basic: symbol.declaration.basic(),
            why: is.as_ref().err().map(|AyazSilence(why)| why.clone()),
            is: is.ok(),
            among: Vec::new(),
            chosen: Vec::new(),
            gate: None,
        };
        if let Some(choice) = self.model.choices.get(&id) {
            let all = sight.many(&AyazBoundMany::Things(choice.source.clone()));
            let chosen = sight.many(&AyazBoundMany::Choice(id)).map(|(_, all)| self.names(&all));
            let count = chosen.as_ref().map(|all| all.len()).map_err(Clone::clone);
            let (all, filter) = (all.ok()?.1, choice.filter.as_ref());
            return Some(AyazMeasured {
                among: sight.members(&all, filter),
                gate: sight.gate(id, filter, &all),
                chosen: chosen.unwrap_or_default(),
                ..own(count.map(|count| u32::try_from(count).unwrap_or(u32::MAX).into()))
            });
        }
        let measure = self.model.measures.get(&id)?;
        let own = own(self.measured(id));
        let AyazBoundMeasure::Query(query) = measure else { return Some(own) };
        let AyazBoundSource::Things(call) = &query.source else { return Some(own) };
        let all = sight.many(&AyazBoundMany::Things(call.clone())).ok()?.1;
        let among = sight.members(&all, query.filter.as_ref());
        let is_in = among.iter().filter(|one| one.is_in == Some(true));
        let chosen = is_in.map(|one| one.name.clone()).collect();
        let gate = sight.gate(id, query.filter.as_ref(), &all);
        Some(AyazMeasured { among, chosen, gate, ..own })
    }

    /// How these things are called.
    fn names(&self, all: &[AyazThing]) -> Vec<String> {
        all.iter().map(|one| self.name_of(one).to_string()).collect()
    }
}

impl AyazSight<'_> {
    /// Whom of them a condition lets through.
    fn members(&self, all: &[AyazThing], filter: Option<&AyazBoundCondition>) -> Vec<AyazMember> {
        let is_in = |thing| {
            let sight = AyazSight { subject: Some(thing), ..*self };
            filter.map_or(Some(true), |filter| sight.is(filter).ok())
        };
        let names = self.runtime.names(all);
        let member = |(name, thing)| AyazMember { name, is_in: is_in(thing) };
        names.into_iter().zip(all).map(member).collect()
    }
}
