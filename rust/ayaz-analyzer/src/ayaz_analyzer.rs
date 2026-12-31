//! The third part of the engine: it asks whether the sentences make sense. The parser reads
//! `door.fly()` and is content; here it is found out who `door` is, and that a door cannot fly.
//!
//! It goes in steps, and each one builds on the one before:
//!
//! 1. every name is declared, and every page learns which names it sees;
//! 2. every type learns what it extends and which traits it has;
//! 3. every type learns what one can say to it, and every thing what it is;
//! 4. every `when` is looked at;
//! 5. every measure is looked at;
//! 6. every script says what it takes and what it hands on;
//! 7. every script is looked at;
//! 8. nobody starts himself, by way of whomever;
//! 9. what nobody needs is told of.
//!
//! Whoever wants to read it all begins with `AyazSymbol`, then goes to `AyazModel` and `AyazScope`,
//! and then to the steps: `ayaz_name_step.rs`, `ayaz_type_step.rs` and `ayaz_offer_step.rs`.

/// Finds out whom the names mean.
mod ayaz_binder;
/// A condition in which every name is found.
mod ayaz_bound_condition;
/// Once for each of many things, and whom a `measure many` chooses.
mod ayaz_bound_each;
/// How a measure is worked out.
mod ayaz_bound_measure;
/// What a script does, with all names found.
mod ayaz_bound_script;
/// A value of which one knows whose it is.
mod ayaz_bound_value;
/// What stands behind `when`.
mod ayaz_bound_when;
/// Binds somebody and what is said to him.
mod ayaz_call_binder;
/// How people call somebody.
mod ayaz_calling;
/// Whoever comes back to himself.
mod ayaz_circle;
/// Binds conditions.
mod ayaz_condition_binder;
/// What a name was declared as.
mod ayaz_declaration;
/// Binds `each`, and the measures that give things.
mod ayaz_each_binder;
/// Which ways lead through a script.
mod ayaz_flow;
/// Binds measures.
mod ayaz_measure_binder;
/// The fifth step: the measures.
mod ayaz_measure_step;
/// All that is known about a project.
mod ayaz_model;
/// Two modules that need each other.
mod ayaz_module_circle;
/// Whether something happens, or is so.
mod ayaz_moment_check;
/// The first step: who is there, and who sees whom.
mod ayaz_name_step;
/// What one can say to a thing, and what can happen to it.
mod ayaz_offer;
/// The third step: what everybody can do.
mod ayaz_offer_step;
/// One page, read for itself.
mod ayaz_read_page;
/// The whole way from the text to the meaning.
mod ayaz_reading;
/// Binds what is done again and again.
mod ayaz_repeat_binder;
/// Which names a page sees.
mod ayaz_scope;
/// Binds a whole script.
mod ayaz_script_binder;
/// What a script takes and hands on.
mod ayaz_script_field;
/// What one knows at one place of a script.
mod ayaz_script_scope;
/// The steps for the scripts.
mod ayaz_script_step;
/// Binds the scripts that a script starts.
mod ayaz_start_binder;
/// Binds what a script does, line by line.
mod ayaz_statement_binder;
/// Somebody or something that has a name.
mod ayaz_symbol;
/// The second step: what a type is.
mod ayaz_type_step;
/// What a type has besides its page.
mod ayaz_type_symbol;
/// The last step: what nobody needs.
mod ayaz_use_step;
/// Binds numbers and times.
mod ayaz_value_binder;
/// What kind of value it is.
mod ayaz_value_type;
/// How the ways are called on which a script can go on.
mod ayaz_way;
/// The fourth step: what stands behind `when`.
mod ayaz_when_step;
/// Whether something is divided by zero.
mod ayaz_zero_check;

pub use ayaz_binder::AyazBinder;
pub use ayaz_bound_condition::AyazBoundCondition;
pub use ayaz_bound_each::{AyazBoundAbout, AyazBoundChoice, AyazBoundEach, AyazBoundMany};
pub use ayaz_bound_measure::{
    AyazBoundCalculation, AyazBoundMeasure, AyazBoundQuery, AyazBoundSource,
};
pub use ayaz_bound_script::{
    AyazBoundAction, AyazBoundBlock, AyazBoundBranch, AyazBoundCase, AyazBoundRepeat,
    AyazBoundScript, AyazBoundStart, AyazBoundStatement, AyazBoundTold, AyazLocal,
};
pub use ayaz_bound_value::{AyazBoundCall, AyazBoundName, AyazBoundValue};
pub use ayaz_bound_when::AyazBoundWhen;
pub use ayaz_declaration::AyazDeclaration;
pub use ayaz_model::AyazModel;
pub use ayaz_offer::{AyazOffer, AyazOfferId, AyazOfferKind};
pub use ayaz_read_page::AyazReadPage;
pub use ayaz_reading::AyazReading;
pub use ayaz_scope::AyazScope;
pub use ayaz_symbol::{AyazSymbol, AyazSymbolId};
pub use ayaz_type_symbol::AyazTypeSymbol;
pub use ayaz_value_type::AyazValueType;
pub use ayaz_way::AyazWay;

use ayaz_lexer::{AyazError, AyazVocabulary};
use ayaz_measure_step::AyazMeasureStep;
use ayaz_name_step::AyazNameStep;
use ayaz_offer_step::AyazOfferStep;
use ayaz_parser::AyazProject;
use ayaz_script_step::AyazScriptStep;
use ayaz_type_step::AyazTypeStep;
use ayaz_use_step::AyazUseStep;
use ayaz_when_step::AyazWhenStep;

/// One step: it writes into the model what it finds, and gives back what is wrong.
type AyazStep = fn(&mut AyazModel, &AyazProject, &AyazVocabulary) -> Vec<AyazError>;

/// Looks at a whole project, because a name may lie on another page.
///
/// ```
/// use ayaz_analyzer::AyazAnalyzer;
/// use ayaz_lexer::{AyazLexer, AyazVocabulary};
/// use ayaz_parser::{AyazParser, AyazProject};
///
/// let words = AyazVocabulary::standard();
/// let read = |file, text| {
///     let (lines, _) = AyazLexer::new(file, text, &words).read();
///     AyazParser::new(file, &words).read(lines).0.unwrap()
/// };
/// let project = AyazProject::new([
///     read("my.game/home/Bow.ayaz", "package @my.game.@home\ntype Bow"),
///     read("hunting/weapon/Bow.ayaz", "package @hunting.@weapon\ntype Bow"),
/// ]);
/// let (model, mistakes) = AyazAnalyzer::new(&project, &words).read();
///
/// // These are two bows. The whole address is the name, so they never meet.
/// assert!(mistakes.is_empty());
/// assert!(model.at("@my.game.@home.Bow").is_some());
/// assert!(model.at("@hunting.@weapon.Bow").is_some());
/// ```
pub struct AyazAnalyzer<'a> {
    /// The house with all its pages.
    project: &'a AyazProject,
    /// How the words of the language are written here, for the mistakes.
    vocabulary: &'a AyazVocabulary,
}

impl<'a> AyazAnalyzer<'a> {
    /// Takes a project that is read.
    pub fn new(project: &'a AyazProject, vocabulary: &'a AyazVocabulary) -> Self {
        Self { project, vocabulary }
    }

    /// All that is known, and what makes no sense.
    ///
    /// What follows from a mistake is no news: when a name is missing, everybody who speaks of it
    /// is wrong too. So only the first step that finds mistakes tells of them. The others go on all
    /// the same, because an editor wants to know the names on a page that is only half written.
    pub fn read(&self) -> (AyazModel, Vec<AyazError>) {
        let mut model = AyazModel::default();
        let steps: [AyazStep; 9] = [
            |model, project, words| AyazNameStep::run(model, project, words),
            |model, project, words| AyazTypeStep::run(model, project, words),
            |model, project, words| AyazOfferStep::run(model, project, words),
            AyazWhenStep::run,
            AyazMeasureStep::run,
            AyazScriptStep::run_fields,
            AyazScriptStep::run,
            AyazScriptStep::run_starts,
            AyazUseStep::run,
        ];
        let mut mistakes = Vec::new();
        for step in steps {
            let found = step(&mut model, self.project, self.vocabulary);
            if mistakes.is_empty() {
                mistakes = found;
            }
        }
        (model, mistakes)
    }
}
