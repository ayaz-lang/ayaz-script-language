use crate::ayaz_query_reader::AyazQueryReader;
use crate::ayaz_sentence::AyazSentence;
use crate::{AyazBlock, AyazCall, AyazCondition, AyazName, AyazOrder};
use ayaz_lexer::{AyazError, AyazPlace, AyazVocabulary, ayaz_message};

/// A measure that gives the things themselves, and not a number about them:
///
/// ```text
/// measure many Wolf strongest_wolf
///    select wolf                       each of them is called wolf here
///    from forest.wolf()                these are they
///    where not wolf.is_dead()          only those for whom this is so
///    order wolf.health() descend       the healthiest first
///    limit 1                           so many at most
/// end measure
/// ```
///
/// Nothing is kept of it. Whoever goes through it with an `each` gets those who are there in that
/// moment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazChoice {
    /// How it is called.
    pub name: AyazName,
    /// What each of them is.
    pub kind: AyazName,
    /// Whether only its own page may use it.
    pub is_secret: bool,
    /// Whom it chooses. While somebody is still writing, or when there is a mistake, it is not
    /// known. The mistake is told, so nobody runs it, but an editor knows the name already.
    pub origin: Option<Box<AyazChosen>>,
}

/// Whom a `measure many` chooses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazChosen {
    /// What each of them is called inside.
    pub subject: AyazName,
    /// Whose they are.
    pub source: AyazCall,
    /// Which of them count, and where that stands. Without it all do.
    pub filter: Option<(AyazCondition, AyazPlace)>,
    /// By which number of theirs they are put in order.
    pub order: Option<(AyazOrder, AyazCall)>,
    /// How many of them count at most.
    pub limit: Option<u32>,
}

impl AyazChoice {
    /// Reads the block, and puts it to the others. As soon as it has a name it is there, also when
    /// a mistake follows.
    pub fn read(
        block: &AyazBlock,
        vocabulary: &AyazVocabulary,
        others: &mut Vec<Self>,
    ) -> Result<(), AyazError> {
        let mut sentence = AyazSentence::new(&block.line, vocabulary);
        // `measure`, and `many`.
        sentence.step();
        sentence.step();
        if let Some(basic) = sentence.basic() {
            return Err(sentence
                .error(ayaz_message!(4019; "Many things stand here, such as many \
                Wolf; one alone is a {one}."; one = vocabulary.spelling_of(basic))));
        }
        let kind = sentence.name("a type")?;
        let name = sentence.small_name("the name of the measure")?;
        let is_secret = block.line.secret.is_some();
        let read = sentence.close().and_then(|()| {
            let mut query = AyazQueryReader::new(block, vocabulary);
            query.check_begin(&block.line)?;
            query.read_choice()
        });
        let (origin, mistake) = match read {
            Ok(origin) => (Some(Box::new(origin)), Ok(())),
            Err(mistake) => (None, Err(mistake)),
        };
        others.push(Self { name, kind, is_secret, origin });
        mistake
    }
}
