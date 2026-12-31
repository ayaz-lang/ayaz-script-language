use crate::ayaz_home::AyazSort;
use crate::{AyazHome, AyazRefusal, AyazThing};
use ayaz_analyzer::{
    AyazDeclaration, AyazOfferId, AyazOfferKind, AyazScope, AyazSymbolId, AyazValueType,
};
use ayaz_lexer::{AyazBasic, AyazKeyword};
use ayaz_parser::AyazSuggestion;
use std::sync::Arc;

/// Finds out whom the host means, and says it when he means nobody.
impl AyazHome<'_> {
    /// Whether one can say this sort of thing to it.
    pub(crate) fn fits(&self, offer: AyazOfferId, sort: AyazSort) -> bool {
        let kind = self.runtime.model.offer(offer).map(|own| own.kind);
        match kind {
            Some(AyazOfferKind::Event) => sort == AyazSort::Event,
            Some(AyazOfferKind::Question(AyazBasic::Bool)) => sort == AyazSort::Question,
            Some(AyazOfferKind::Question(_)) => sort == AyazSort::Number,
            Some(AyazOfferKind::Many(_)) => sort == AyazSort::Many,
            Some(AyazOfferKind::Order) | None => false,
        }
    }

    /// Nobody tells of an event that follows by itself.
    pub(crate) fn check_follows(&self, offer: AyazOfferId, text: &str) -> Result<(), AyazRefusal> {
        let model = &self.runtime.model;
        let when = model.offer(offer).filter(|_| model.is_event(offer));
        let Some(when) = when.and_then(|own| own.when.as_ref()) else { return Ok(()) };
        Err(AyazRefusal(format!(
            "Nobody tells of '{}'. It follows by itself, when {}.",
            text.trim(),
            when.to_text(&self.runtime.vocabulary)
        )))
    }

    /// Whether what stands between the parentheses fits.
    pub(crate) fn check_about(
        &self,
        offer: AyazOfferId,
        about: &[AyazThing],
        function: &str,
    ) -> Result<(), AyazRefusal> {
        use AyazValueType::{Basic, Thing};
        let model = &self.runtime.model;
        let takes = model.offer(offer).map(|own| own.takes.as_slice()).unwrap_or_default();
        let is_right = |(thing, wanted): (&AyazThing, &AyazValueType)| {
            let kind = self.runtime.memory.kind_of(model, thing);
            let is_it = |own| matches!(wanted, Thing(id) if model.line_of(own).contains(id));
            kind.is_some_and(is_it)
        };
        if about.len() == takes.len() && about.iter().zip(takes).all(is_right) {
            return Ok(());
        }
        let names = takes.iter().map(|wanted| match wanted {
            Basic(basic) => self.runtime.vocabulary.spelling_of(*basic),
            Thing(id) => model.name_of(*id),
        });
        let names: Vec<_> = names.collect();
        Err(AyazRefusal(format!("'{function}' takes ({}).", names.join(", "))))
    }

    /// The type has nothing of this name, or something else.
    pub(crate) fn has_none(&self, kind: AyazSymbolId, name: &str, sort: AyazSort) -> AyazRefusal {
        let model = &self.runtime.model;
        let what = match sort {
            AyazSort::Event => self.runtime.vocabulary.spelling_of(AyazKeyword::Event),
            AyazSort::Number => "number",
            AyazSort::Question | AyazSort::Many => "question",
        };
        let known: Vec<_> =
            model.line_of(kind).into_iter().flat_map(|up| model.offers_of(up)).collect();
        let known = known.iter().filter(|(_, offer)| self.fits(*offer, sort));
        let near = AyazSuggestion::near(name, known.map(|(own, _)| own.as_str()));
        AyazRefusal(format!("{} has no {what} '{name}'.{near}", model.name_of(kind)))
    }

    /// Nobody of this name is at home here.
    pub(crate) fn nobody_knows(&self, name: &str) -> AyazRefusal {
        let model = &self.runtime.model;
        let all = self.scope().map(AyazScope::all).unwrap_or_default().iter();
        let all = all.filter_map(|&id| model.symbol(id));
        let known = all.filter(|own| own.declaration.as_definition().is_some());
        let near = AyazSuggestion::near(name, known.map(|own| own.name().text.as_str()));
        AyazRefusal(format!("Nobody knows '{name}'.{near}"))
    }

    /// What lies in the package.
    pub(crate) fn scope(&self) -> Option<&AyazScope> {
        self.runtime.model.package_at(self.package)
    }

    /// Whom a name means: somebody at home here, somebody with his whole address, or somebody who
    /// came while everything runs.
    pub(crate) fn thing(&self, name: &str) -> Option<AyazThing> {
        if let Some(id) = self.symbol(name) {
            let own = self.runtime.model.symbol(id)?;
            return own.declaration.as_definition().map(|_| AyazThing::Symbol(id));
        }
        let thing = AyazThing::Named(Arc::from(name));
        self.runtime.memory.kind_of(&self.runtime.model, &thing).map(|_| thing)
    }

    /// Which type a name means.
    pub(crate) fn kind(&self, name: &str) -> Option<AyazSymbolId> {
        let id = self.symbol(name)?;
        let declared = &self.runtime.model.symbol(id)?.declaration;
        matches!(declared, AyazDeclaration::Type(_)).then_some(id)
    }

    /// Who has this name, here or by his whole address.
    pub(crate) fn symbol(&self, name: &str) -> Option<AyazSymbolId> {
        if name.starts_with('@') {
            return self.runtime.model.at(name);
        }
        self.scope()?.get(name)
    }
}
