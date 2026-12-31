use crate::AyazThing;
use crate::ayaz_sight::AyazSight;
use ayaz_analyzer::{AyazBoundCondition, AyazDeclaration, AyazSymbolId};
use ayaz_parser::{AyazCondition, AyazOrigin};

/// The `where` of a measure as something one can draw: gates that stand one behind the other, and
/// at the beginning of every wire a question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazGate {
    /// What it does with its wires.
    pub sign: AyazGateSign,
    /// What stands on the page.
    pub text: String,
    /// The wires that go in, from the top to the bottom. A question has none.
    pub inside: Vec<AyazGate>,
    /// What comes out for each of those through whom the measure goes, in their order.
    pub stands: Vec<AyazStand>,
}

/// What a gate does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AyazGateSign {
    /// It turns the answer round.
    Not,
    /// All have to be true.
    And,
    /// One of them is enough.
    Or,
    /// One of the two, and not both.
    Xor,
    /// Somebody is asked, or a value is looked at.
    Ask,
    /// Two numbers or two times stand against each other.
    Compare,
}

/// What comes out of a gate for one of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazStand {
    /// Whether it is true. As long as something is missing it is not known.
    pub is: Option<bool>,
    /// The numbers of a comparison, such as `60 > 50`.
    pub shown: Option<String>,
}

impl AyazSight<'_> {
    /// The `where` of a measure, and what comes out of it for these things.
    pub fn gate(
        &self,
        id: AyazSymbolId,
        filter: Option<&AyazBoundCondition>,
        all: &[AyazThing],
    ) -> Option<AyazGate> {
        let written = match &self.runtime.model.symbol(id)?.declaration {
            AyazDeclaration::Choice(own) => own.origin.as_ref()?.filter.as_ref().map(|own| &own.0),
            AyazDeclaration::Measure(own) => match &own.origin {
                AyazOrigin::Query(query) => query.filter.as_ref(),
                _ => None,
            },
            _ => None,
        };
        Some(self.wire(written?, filter?, all))
    }

    /// One gate, and all that go into it. The two say the same: one as it is written, and one with
    /// all names found.
    fn wire(
        &self,
        written: &AyazCondition,
        meant: &AyazBoundCondition,
        all: &[AyazThing],
    ) -> AyazGate {
        use AyazBoundCondition as Meant;
        use AyazCondition as Written;
        let both = |own: &[Written], meant: &[Meant]| -> Vec<AyazGate> {
            own.iter().zip(meant).map(|(own, meant)| self.wire(own, meant, all)).collect()
        };
        let (sign, inside) = match (written, meant) {
            (Written::Not(own), Meant::Not(meant)) => {
                (AyazGateSign::Not, vec![self.wire(own, meant, all)])
            }
            (Written::All(own), Meant::All(meant)) => (AyazGateSign::And, both(own, meant)),
            (Written::Any(own), Meant::Any(meant)) => (AyazGateSign::Or, both(own, meant)),
            (Written::One(own), Meant::One(meant)) => {
                (AyazGateSign::Xor, both(own.as_slice(), meant.as_slice()))
            }
            (_, Meant::Compare(..)) => (AyazGateSign::Compare, Vec::new()),
            _ => (AyazGateSign::Ask, Vec::new()),
        };
        let stands = all.iter().map(|thing| {
            let sight = AyazSight { subject: Some(thing), ..*self };
            let shown = (sign == AyazGateSign::Compare).then(|| sight.stand(meant)).flatten();
            AyazStand { is: sight.is(meant).ok(), shown }
        });
        let stands = stands.collect();
        AyazGate { sign, text: written.to_text(&self.runtime.vocabulary), inside, stands }
    }
}
