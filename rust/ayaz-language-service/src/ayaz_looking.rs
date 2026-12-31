use crate::ayaz_part::AyazPart;
use crate::{AyazLanguageService, AyazMeaningId, AyazMeaningKind, AyazMeant};
use ayaz_analyzer::{AyazOfferKind, AyazSymbolId, AyazValueType};
use ayaz_lexer::{AyazBasic, AyazKeyword, AyazLine};

/// Looks up whom a name means at a place.
impl AyazLanguageService {
    /// The name behind `select`. What it is stands in `from`.
    pub(crate) fn subject_of(
        &mut self,
        page: usize,
        lines: &[AyazLine],
        head: usize,
    ) -> Option<AyazMeaningId> {
        let inside = || lines.iter().skip(head + 1).take_while(|line| line.depth > 0);
        let begins = |keyword| inside().find(|line| line.first().is_keyword(keyword));
        let name = begins(AyazKeyword::Select)?.tokens.get(1).filter(|own| Self::is_name(own))?;
        let from = begins(AyazKeyword::From).map(|line| line.tokens.as_slice());
        let kind = match from {
            Some([_, owner, dot, what, ..]) if dot.is_sign(".") => {
                let owner = self.look((page, 0), None, None, &owner.text);
                owner.and_then(|owner| self.many_of(owner, &what.text))
            }
            _ => None,
        };
        // Without somebody who has them, it goes through numbers.
        let number = AyazValueType::Basic(AyazBasic::Number);
        let meant = AyazMeant::Local(Some(kind.map_or(number, AyazValueType::Thing)));
        let head = &lines.get(head)?.tokens;
        let gives_many = head.get(1).is_some_and(|own| own.is_keyword(AyazKeyword::Many));
        let measure = head.get(if gives_many { 3 } else { 2 }).or(head.get(1))?.text.clone();
        let kind = AyazMeaningKind::Subject;
        let meaning = self.local(page, name, &measure, kind, meant);
        Some(self.add_meaning(meaning))
    }

    /// The type of the many things that somebody has.
    pub(crate) fn many_of(&self, owner: AyazMeaningId, name: &str) -> Option<AyazSymbolId> {
        let AyazMeant::Offer(offer) = self.meaning(self.behind(owner, name)?)?.meant else {
            return None;
        };
        match self.model.offer(offer)?.kind {
            AyazOfferKind::Many(kind) => Some(kind),
            _ => None,
        }
    }

    /// The type of the many things that a `measure many` gives.
    pub(crate) fn chosen_at(&self, page: usize, name: &str) -> Option<AyazSymbolId> {
        let symbol = self.model.symbol(self.model.scopes.get(page)?.get(name)?)?;
        self.type_at(symbol.page, &symbol.declaration.as_choice()?.kind.text)
    }

    /// Whom a name means: the nearest first, and then whomever the page sees.
    pub(crate) fn look(
        &self,
        (page, line): (usize, usize),
        part: Option<&AyazPart>,
        subject: Option<AyazMeaningId>,
        name: &str,
    ) -> Option<AyazMeaningId> {
        let is_subject = |id: &AyazMeaningId| self.meaning(*id).is_some_and(|own| own.name == name);
        let own = part.and_then(|part| {
            let turn = part.turns.iter().find(|own| own.name == name && own.is_in(line));
            let input = AyazPart::find(&part.inputs, name);
            turn.map(|own| own.id).or(input).or_else(|| AyazPart::find(&part.starts, name))
        });
        let seen = || {
            let id = self.model.scopes.get(page)?.get(name)?;
            self.symbols.get(&id).copied()
        };
        subject.filter(is_subject).or(own).or_else(seen)
    }

    /// What stands behind the dot: a function of a thing, or what a script hands on that was
    /// started here.
    pub(crate) fn behind(&self, owner: AyazMeaningId, name: &str) -> Option<AyazMeaningId> {
        if let AyazMeant::Start(script) = self.meaning(owner)?.meant {
            return AyazPart::find(&self.part_of(script?)?.outputs, name);
        }
        let offer = self.model.offer_of(self.type_of(owner)?, name)?;
        self.offers.get(&offer).copied()
    }

    /// What the script takes, hands on and starts that was started here under this name.
    pub(crate) fn part_started(&self, id: AyazMeaningId) -> Option<&AyazPart> {
        match self.meaning(id)?.meant {
            AyazMeant::Start(script) => self.part_of(script?),
            _ => None,
        }
    }

    /// What a script takes, hands on and starts.
    pub(crate) fn part_of(&self, script: AyazSymbolId) -> Option<&AyazPart> {
        self.parts.get(self.scripts.get(&script)?)
    }

    /// The type of a thing, of whatever sort it is.
    pub(crate) fn type_of(&self, id: AyazMeaningId) -> Option<AyazSymbolId> {
        let meaning = self.meaning(id)?;
        match meaning.meant {
            AyazMeant::Symbol(id) if meaning.kind == AyazMeaningKind::Thing => {
                self.model.symbol(id)?.own.kind
            }
            AyazMeant::Local(Some(AyazValueType::Thing(kind))) => Some(kind),
            _ => None,
        }
    }
}
