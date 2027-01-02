use crate::ayaz_script_scope::AyazScriptScope;
use crate::{AyazBoundName, AyazDeclaration, AyazModel, AyazSymbolId, AyazValueType};
use ayaz_lexer::{
    AyazBasic, AyazError, AyazKeyword, AyazMessage, AyazVocabulary, ayaz_message, ayaz_phrase,
};
use ayaz_parser::{AyazName, AyazReference};

/// Finds out whom the names in a sentence mean, and whether what is said fits to them. The
/// literature calls this binding.
///
/// It stands in one place of one page, and sees what one sees from there. What it does is written
/// in several files: `ayaz_call_binder.rs`, `ayaz_condition_binder.rs` and
/// `ayaz_measure_binder.rs`.
pub struct AyazBinder<'a> {
    /// All that is known.
    pub(crate) model: &'a mut AyazModel,
    /// How the words of the language are written here.
    pub(crate) vocabulary: &'a AyazVocabulary,
    /// On which page the sentence stands.
    pub(crate) page: usize,
    /// In a query: what each of them is called, and what it is.
    pub(crate) subject: Option<(String, AyazValueType)>,
    /// Behind `when`: the type that speaks of itself.
    pub(crate) own: Option<AyazSymbolId>,
    /// In a script: what it knows here.
    pub(crate) script: Option<AyazScriptScope>,
}

impl<'a> AyazBinder<'a> {
    /// Stands on a page, and sees what the page sees.
    pub fn new(model: &'a mut AyazModel, vocabulary: &'a AyazVocabulary, page: usize) -> Self {
        Self { model, vocabulary, page, subject: None, own: None, script: None }
    }

    /// Stands in a query, where each of them has this name.
    pub fn with_subject(mut self, name: &str, kind: AyazValueType) -> Self {
        self.subject = Some((name.to_string(), kind));
        self
    }

    /// Stands behind `when` in a type.
    pub fn with_own(mut self, own: AyazSymbolId) -> Self {
        self.own = Some(own);
        self
    }

    /// Whom a name means here, without a word when it means nobody.
    pub(crate) fn look(&self, name: &str) -> Option<AyazSymbolId> {
        self.model.scopes.get(self.page).and_then(|scope| scope.get(name))
    }

    /// What a name was declared as.
    pub(crate) fn declaration(&self, name: &str) -> Option<&AyazDeclaration> {
        Some(&self.model.symbol(self.look(name)?)?.declaration)
    }

    /// A word of the language, as it is written here.
    pub(crate) fn word(&self, keyword: AyazKeyword) -> &'a str {
        self.vocabulary.spelling_of(keyword)
    }

    /// How a kind of value is called: `Number`, or `Door`.
    pub(crate) fn name_of_kind(&self, kind: AyazValueType) -> String {
        match kind {
            AyazValueType::Basic(basic) => self.vocabulary.spelling_of(basic).to_string(),
            AyazValueType::Thing(id) => self.model.name_of(id).to_string(),
        }
    }

    /// What kind of subject stands under this name, when it is the one of the query.
    pub(crate) fn subject_of(&self, name: &str) -> Option<AyazValueType> {
        self.subject.as_ref().filter(|(own, _)| own == name).map(|(_, kind)| *kind)
    }

    /// Finds a value: a `const`, a `measure`, or one of the script itself.
    pub(crate) fn bind_value(
        &mut self,
        name: &AyazName,
        output: Option<&AyazName>,
    ) -> Result<(AyazBoundName, AyazBasic), AyazError> {
        let what = ayaz_phrase!("a [const:constant] or a measure");
        if let Some((bound, kind)) = self.bind_local(name, output)? {
            return match (kind, output) {
                (AyazValueType::Basic(basic), _) => Ok((bound, basic)),
                (_, Some(output)) => {
                    Err(name.place.error(ayaz_message!(4063; "'{name}.{output}' is not {what}.";
                        name, output, what => what)))
                }
                (_, None) => Err(name.place.error(ayaz_message!(4064; "'{name}' is not {what}.";
                    name, what => what))),
            };
        }
        if output.is_some() {
            return Err(self.no_output(
                name,
                ayaz_message!(4064; "'{name}' is not {what}."; name, what => what),
            ));
        }
        self.check_one(name)?;
        let is_value = |own: &AyazDeclaration| own.basic().is_some();
        let id = self.model.find(self.page, name, what, is_value)?;
        let basic = self.model.symbol(id).and_then(|own| own.declaration.basic());
        Ok((AyazBoundName::Symbol(id), basic.unwrap_or(AyazBasic::Number)))
    }

    /// The same for something that is written as a reference: `rest`, or `watch.awake`.
    pub(crate) fn bind_value_of(
        &mut self,
        value: &AyazReference,
    ) -> Result<(AyazBoundName, AyazBasic), AyazError> {
        self.bind_value(&value.name, value.output.as_ref())
    }

    /// Finds something that can be handed over: a thing or a value.
    pub(crate) fn bind_given(
        &mut self,
        given: &AyazReference,
    ) -> Result<(AyazBoundName, AyazValueType), AyazError> {
        let name = &given.name;
        if let Some(kind) = self.subject_of(&name.text) {
            return Ok((AyazBoundName::Subject, kind));
        }
        if let Some(local) = self.bind_local(name, given.output.as_ref())? {
            return Ok(local);
        }
        if given.output.is_some() {
            let measure = self.word(AyazKeyword::Measure);
            let why = ayaz_message!(4065; "No [fun:function] here. Give it a name with \
                '{measure}'."; measure);
            return Err(self.no_output(name, why));
        }
        self.check_one(name)?;
        let id = self.model.find(self.page, name, "a name", |_| true)?;
        let symbol = self.model.symbol(id);
        let kind = match symbol.map(|own| &own.declaration) {
            Some(AyazDeclaration::Definition(_)) => {
                symbol.and_then(|own| own.own.kind).map(AyazValueType::Thing)
            }
            Some(AyazDeclaration::Type(_)) => {
                let message = ayaz_message!(2035; "'{name}' is a type; say which one."; name);
                return Err(name.place.error(message));
            }
            other => other.and_then(AyazDeclaration::basic).map(AyazValueType::Basic),
        };
        let cannot =
            || name.place.error(ayaz_message!(4066; "'{name}' cannot be handed over."; name));
        Ok((AyazBoundName::Symbol(id), kind.ok_or_else(cannot)?))
    }

    /// `watch.dead`, and nobody with the name `watch` has started. If the name means somebody else,
    /// it is said `why` this cannot stand here.
    pub(crate) fn no_output(&self, name: &AyazName, why: AyazMessage) -> AyazError {
        if self.look(&name.text).is_some() {
            return name.place.error(why);
        }
        name.place.error(ayaz_message!(3054; "No script with the name '{name}' has started up to \
            here. What it hands on is there after '{await}'."; name,
            await = self.word(AyazKeyword::Await)))
    }

    /// Whether something of one kind may stand where another kind is wanted. A gull may stand where
    /// an animal is wanted.
    pub(crate) fn fits(&self, own: AyazValueType, wanted: AyazValueType) -> bool {
        match (own, wanted) {
            (_, AyazValueType::Basic(AyazBasic::Any)) => true,
            (AyazValueType::Thing(own), AyazValueType::Thing(wanted)) => {
                self.model.line_of(own).contains(&wanted)
            }
            _ => own == wanted,
        }
    }
}
