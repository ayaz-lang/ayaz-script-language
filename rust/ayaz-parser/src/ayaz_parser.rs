//! The second part of the engine: it makes sentences out of the words that the lexer has cut.
//! It knows what a sentence looks like. Whether it makes sense, such as whether the thing behind a
//! `use` is really there, is not its business; that is what the analyzer asks.
//!
//! Whoever wants to read it all begins with `AyazBlock`, then goes to `AyazAddress` and `AyazUse`,
//! to `AyazType` and `AyazFunction`, to `AyazCondition` and `AyazMeasure`, to `AyazScript` and
//! `AyazStatement`, and then comes back here. How the pages make a house stands in `AyazProject`.

/// Whom a `trigger` is about.
mod ayaz_about;
/// Where a package lies.
mod ayaz_address;
/// A line with all that stands inside of it.
mod ayaz_block;
/// Finds where the blocks begin and end.
mod ayaz_block_reader;
/// A question, and what is done when it is so.
mod ayaz_branch;
/// A number that is worked out of others.
mod ayaz_calculation;
/// Reads a calculation out of a sentence.
mod ayaz_calculation_reader;
/// Somebody, and what is said to him.
mod ayaz_call;
/// A measure that gives things.
mod ayaz_choice;
/// The sign between two numbers.
mod ayaz_comparison;
/// Something that is so or not so.
mod ayaz_condition;
/// Reads a condition out of a sentence.
mod ayaz_condition_reader;
/// Writes a condition as people do.
mod ayaz_condition_writer;
/// A value that never changes.
mod ayaz_constant;
/// One thing with its name.
mod ayaz_definition;
/// Something that is done for each of many things.
mod ayaz_each;
/// What can happen to a thing.
mod ayaz_event;
/// What one can say to a thing.
mod ayaz_function;
/// What a script is given.
mod ayaz_input;
/// A value that is worked out again when something changes.
mod ayaz_measure;
/// A room of the house, with its own folders.
mod ayaz_module;
/// A word that somebody has chosen.
mod ayaz_name;
/// What is done in one case.
mod ayaz_on;
/// One side of a comparison.
mod ayaz_operand;
/// What is done with the parts of a calculation.
mod ayaz_operation;
/// What a script hands on.
mod ayaz_output;
/// A folder, with its pages.
mod ayaz_package;
/// One file.
mod ayaz_page;
/// Reads the lines of a page.
mod ayaz_page_reader;
/// What a function takes.
mod ayaz_parameter;
/// The whole house.
mod ayaz_project;
/// A measure that goes through many.
mod ayaz_query;
/// Reads the lines of a query.
mod ayaz_query_reader;
/// Something that is handed over by its name.
mod ayaz_reference;
/// What is done again and again.
mod ayaz_repeat;
/// How a script went.
mod ayaz_result;
/// What a function gives back.
mod ayaz_return;
/// What happens, one thing after the other.
mod ayaz_script;
/// Reads the parts of a script.
mod ayaz_script_reader;
/// Goes along the words of one line.
mod ayaz_sentence;
/// One building, with its rooms.
mod ayaz_solution;
/// What a query goes through.
mod ayaz_source;
/// A script that another one starts.
mod ayaz_start;
/// One thing that a script does.
mod ayaz_statement;
/// Reads what a script does.
mod ayaz_statement_reader;
/// Guesses what somebody meant.
mod ayaz_suggestion;
/// A kind of thing.
mod ayaz_type;
/// What a page brings from elsewhere.
mod ayaz_use;
/// What a value holds.
mod ayaz_value;
/// The condition behind a command or an event.
mod ayaz_when;
/// An address, just as it is written.
mod ayaz_written_address;

pub use ayaz_about::AyazAbout;
pub use ayaz_address::AyazAddress;
pub use ayaz_block::AyazBlock;
pub use ayaz_branch::AyazBranch;
pub use ayaz_calculation::AyazCalculation;
pub use ayaz_call::AyazCall;
pub use ayaz_choice::{AyazChoice, AyazChosen};
pub use ayaz_comparison::AyazComparison;
pub use ayaz_condition::{AyazCondition, AyazConditionPlace};
pub use ayaz_constant::AyazConstant;
pub use ayaz_definition::AyazDefinition;
pub use ayaz_each::{AyazEach, AyazEachSource};
pub use ayaz_event::AyazEvent;
pub use ayaz_function::AyazFunction;
pub use ayaz_input::AyazInput;
pub use ayaz_measure::{AyazMeasure, AyazOrigin};
pub use ayaz_module::AyazModule;
pub use ayaz_name::AyazName;
pub use ayaz_on::{AyazCase, AyazOn};
pub use ayaz_operand::AyazOperand;
pub use ayaz_operation::AyazOperation;
pub use ayaz_output::AyazOutput;
pub use ayaz_package::AyazPackage;
pub use ayaz_page::AyazPage;
pub use ayaz_parameter::AyazParameter;
pub use ayaz_project::AyazProject;
pub use ayaz_query::{AyazOrder, AyazQuery};
pub use ayaz_reference::AyazReference;
pub use ayaz_repeat::AyazRepeat;
pub use ayaz_result::AyazResult;
pub use ayaz_return::AyazReturn;
pub use ayaz_script::AyazScript;
pub use ayaz_solution::AyazSolution;
pub use ayaz_source::{AyazRange, AyazSource};
pub use ayaz_start::{AyazGiven, AyazStart};
pub use ayaz_statement::{AyazAction, AyazStatement};
pub use ayaz_suggestion::AyazSuggestion;
pub use ayaz_type::AyazType;
pub use ayaz_use::AyazUse;
pub use ayaz_value::AyazValue;
pub use ayaz_when::AyazWhen;

use ayaz_lexer::{AyazError, AyazLine, AyazVocabulary};
use ayaz_page_reader::AyazPageReader;

/// Reads one page out of its lines. Like the lexer it never stops at a mistake.
///
/// ```
/// use ayaz_lexer::{AyazLexer, AyazVocabulary};
/// use ayaz_parser::AyazParser;
///
/// let (file, words) = ("house/garden/Lamp.ayaz", AyazVocabulary::standard());
/// let source = "package @house.@garden\nuse @house.@tools.Bell";
/// let (lines, _) = AyazLexer::new(file, source, &words).read();
/// let (page, mistakes) = AyazParser::new(file, &words).read(lines);
///
/// let page = page.unwrap();
/// assert_eq!(page.address.unwrap().module, "garden");
/// assert_eq!(page.uses[0].name, "Bell");
/// assert!(mistakes.is_empty());
/// ```
pub struct AyazParser<'a> {
    /// The file, with its folders: they say in which package it is.
    file: &'a str,
    /// How the words of the language are written here, for the mistakes.
    vocabulary: &'a AyazVocabulary,
}

impl<'a> AyazParser<'a> {
    /// Takes the file, as it lies in `src`, such as `castle.server/town/Gate.ayaz`.
    pub fn new(file: &'a str, vocabulary: &'a AyazVocabulary) -> Self {
        Self { file, vocabulary }
    }

    /// The page and all its mistakes. When the folders cannot be a package there is no page: nobody
    /// would know where it belongs.
    pub fn read(&self, lines: Vec<AyazLine>) -> (Option<AyazPage>, Vec<AyazError>) {
        let (blocks, mistake) = AyazBlock::read(lines, self.vocabulary);
        let mut mistakes: Vec<_> = mistake.into_iter().collect();
        let mut page = AyazPage { file: self.file.into(), ..AyazPage::default() };
        let is_page = AyazPageReader::new(self.vocabulary, &mut page, &mut mistakes).read(blocks);
        (is_page.then_some(page), mistakes)
    }
}
