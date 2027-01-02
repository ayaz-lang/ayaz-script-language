use crate::{AyazBinder, AyazDeclaration, AyazModel, AyazSymbol};
use ayaz_lexer::{AyazError, AyazVocabulary, ayaz_message};
use ayaz_parser::AyazProject;

/// The last step: what nobody needs.
pub struct AyazUseStep;

impl AyazUseStep {
    /// Looks for names that a page brings and does not use, and for those of which nobody speaks at
    /// all.
    pub fn run(model: &mut AyazModel, _: &AyazProject, _: &AyazVocabulary) -> Vec<AyazError> {
        let uses = model
            .scopes
            .iter()
            .flat_map(|scope| scope.uses.iter().filter(|(name, _)| !scope.used.contains(name)));
        let uses = uses.map(|(name, place)| {
            place.error(ayaz_message!(2067; "'{name}' is not used here."; name))
        });
        let unused = model.symbols().filter(|(_, own)| !own.is_used && Self::is_for_use(own));
        let unused =
            unused.map(|(_, own)| own.name().place.error(AyazBinder::never_used(&own.name().text)));
        uses.chain(unused).collect()
    }

    /// A thing and a value are there to be used. A type and a script are an offer to others, unless
    /// they are secret; then nobody else can take them. A script that wakes up by itself needs
    /// nobody.
    fn is_for_use(symbol: &AyazSymbol) -> bool {
        match &symbol.declaration {
            AyazDeclaration::Definition(_)
            | AyazDeclaration::Constant(_)
            | AyazDeclaration::Measure(_)
            | AyazDeclaration::Choice(_) => true,
            AyazDeclaration::Type(own) => own.is_secret,
            AyazDeclaration::Script(own) => own.is_secret && own.trigger.is_none(),
        }
    }
}
