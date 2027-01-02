use crate::{AyazBoundName, AyazLocal, AyazValueType};
use ayaz_lexer::{AyazError, ayaz_message};
use ayaz_parser::{AyazName, AyazParameter, AyazScript};

/// What a script takes and what it hands on. That is known before anybody looks into a script,
/// because others start it.
#[derive(Debug, Clone, Default)]
pub struct AyazScriptField {
    /// What it takes, and what each is when nobody gives it.
    pub inputs: Vec<(AyazName, AyazValueType, Option<AyazBoundName>)>,
    /// What it hands on.
    pub outputs: Vec<(AyazName, AyazValueType)>,
}

impl AyazScriptField {
    /// What the script knows of it by a name of its own. Nobody has spoken of any of them yet.
    pub(crate) fn locals(&self) -> Vec<AyazLocal> {
        let inputs = self.inputs.iter();
        let local = |(name, kind, _): &(AyazName, _, _)| AyazLocal {
            name: name.clone(),
            kind: *kind,
            is_used: false,
        };
        inputs.map(local).collect()
    }
}

impl crate::AyazBinder<'_> {
    /// Finds the types of everything that a script takes and hands on.
    pub(crate) fn bind_fields(
        &mut self,
        script: &AyazScript,
    ) -> Result<AyazScriptField, AyazError> {
        let mut all = AyazScriptField::default();
        for input in &script.inputs {
            let kind = self.bind_kind(&input.what)?;
            let name = &input.what.name;
            if self.look(&name.text).is_some() {
                let message =
                    ayaz_message!(2045; "'{name}' is a name already. One name is one thing."; name);
                return Err(name.place.error(message));
            }
            Self::check_once(name, all.inputs.iter().map(|(own, _, _)| own))?;
            let otherwise = match &input.otherwise {
                Some(given) => Some(self.bind_given_as(given, kind, &name.text)?),
                None => None,
            };
            all.inputs.push((name.clone(), kind, otherwise));
        }
        for output in &script.outputs {
            let kind = self.bind_kind(&output.what)?;
            let name = &output.what.name;
            Self::check_once(name, all.outputs.iter().map(|(own, _)| own))?;
            all.outputs.push((name.clone(), kind));
        }
        Ok(all)
    }

    /// The type in front of a name.
    fn bind_kind(&mut self, what: &AyazParameter) -> Result<AyazValueType, AyazError> {
        if let Some(basic) = what.basic {
            return Ok(AyazValueType::Basic(basic));
        }
        let is_type = |own: &crate::AyazDeclaration| own.as_type().is_some();
        self.model.find(self.page, &what.kind, "a type", is_type).map(AyazValueType::Thing)
    }

    /// Two of the same name in one part would be one too many.
    fn check_once<'n>(
        name: &AyazName,
        mut known: impl Iterator<Item = &'n AyazName>,
    ) -> Result<(), AyazError> {
        if known.any(|own| own.text == name.text) {
            return Err(name
                .place
                .error(ayaz_message!(3005; "'{word}' stands here twice."; word = name)));
        }
        Ok(())
    }

    /// Something that is given where one of this kind is wanted. `wanted` is how it is called
    /// there.
    pub(crate) fn bind_given_as(
        &mut self,
        given: &ayaz_parser::AyazReference,
        kind: AyazValueType,
        wanted: &str,
    ) -> Result<AyazBoundName, AyazError> {
        let (name, own) = self.bind_given(given)?;
        if self.fits(own, kind) {
            return Ok(name);
        }
        Err(given.name.place.error(ayaz_message!(3071; "'{wanted}' is a {wanted_kind}, and \
            '{given}' is a {kind}."; wanted, wanted_kind = self.name_of_kind(kind), given,
            kind = self.name_of_kind(own))))
    }
}
