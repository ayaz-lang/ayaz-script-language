use ayaz_lexer::{AyazBasic, AyazPlace};
use ayaz_parser::{
    AyazChoice, AyazConstant, AyazDefinition, AyazMeasure, AyazName, AyazPage, AyazScript,
    AyazType, AyazValue,
};
use std::sync::Arc;

/// What a name was declared as, with all that was written about it.
///
/// The same declaration is held in many hands, so it is shared (`Arc`) and not copied.
#[derive(Debug, Clone)]
pub enum AyazDeclaration {
    /// `type` or `trait`
    Type(Arc<AyazType>),
    /// `def`
    Definition(Arc<AyazDefinition>),
    /// `const`
    Constant(Arc<AyazConstant>),
    /// `measure`
    Measure(Arc<AyazMeasure>),
    /// `measure many`
    Choice(Arc<AyazChoice>),
    /// `script`
    Script(Arc<AyazScript>),
}

impl AyazDeclaration {
    /// Everything that a page declares, from the top to the bottom.
    pub fn all_of(page: &AyazPage) -> Vec<Self> {
        let types = page.types.iter().map(|own| Self::Type(own.clone().into()));
        let things = page.definitions.iter().map(|own| Self::Definition(own.clone().into()));
        let constants = page.constants.iter().map(|own| Self::Constant(own.clone().into()));
        let measures = page.measures.iter().map(|own| Self::Measure(own.clone().into()));
        let scripts = page.scripts.iter().map(|own| Self::Script(own.clone().into()));
        let choices = page.choices.iter().map(|own| Self::Choice(own.clone().into()));
        let values = constants.chain(measures).chain(choices);
        let mut all: Vec<_> = types.chain(things).chain(values).chain(scripts).collect();
        all.sort_by_key(|own| own.place().line);
        all
    }

    /// How it is called.
    pub fn name(&self) -> &AyazName {
        match self {
            Self::Type(own) => &own.name,
            Self::Definition(own) => &own.name,
            Self::Constant(own) => &own.name,
            Self::Measure(own) => &own.name,
            Self::Choice(own) => &own.name,
            Self::Script(own) => &own.name,
        }
    }

    /// Where its name stands.
    pub fn place(&self) -> &AyazPlace {
        &self.name().place
    }

    /// Whether only its own page may use it.
    pub fn is_secret(&self) -> bool {
        match self {
            Self::Type(own) => own.is_secret,
            Self::Definition(own) => own.is_secret,
            Self::Constant(own) => own.is_secret,
            Self::Measure(own) => own.is_secret,
            Self::Choice(own) => own.is_secret,
            Self::Script(own) => own.is_secret,
        }
    }

    /// The type or the trait, if it is one.
    pub fn as_type(&self) -> Option<&Arc<AyazType>> {
        match self {
            Self::Type(own) => Some(own),
            _ => None,
        }
    }

    /// The thing, if it is one.
    pub fn as_definition(&self) -> Option<&Arc<AyazDefinition>> {
        match self {
            Self::Definition(own) => Some(own),
            _ => None,
        }
    }

    /// The script, if it is one.
    pub fn as_script(&self) -> Option<&Arc<AyazScript>> {
        match self {
            Self::Script(own) => Some(own),
            _ => None,
        }
    }

    /// The measure, if it is one.
    pub fn as_measure(&self) -> Option<&Arc<AyazMeasure>> {
        match self {
            Self::Measure(own) => Some(own),
            _ => None,
        }
    }

    /// The measure that gives many things, if it is one.
    pub fn as_choice(&self) -> Option<&Arc<AyazChoice>> {
        match self {
            Self::Choice(own) => Some(own),
            _ => None,
        }
    }

    /// Of a value: a number, a time, a text, or yes or no.
    pub fn basic(&self) -> Option<AyazBasic> {
        match self {
            Self::Measure(own) => Some(own.kind),
            Self::Constant(own) => Some(match own.value {
                AyazValue::Number(_) => AyazBasic::Number,
                AyazValue::Time(_) => AyazBasic::Time,
                AyazValue::Text(_) => AyazBasic::Text,
            }),
            _ => None,
        }
    }
}
