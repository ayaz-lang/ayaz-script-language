use crate::ayaz_block_reader::AyazBlockReader;
use ayaz_lexer::{AyazError, AyazKeyword, AyazLine, AyazVocabulary};

/// A line with all that stands inside of it. So a page is no list of lines any more but a tree:
///
/// ```text
/// script LetIn             LetIn
///    work                   └ work
///       door.open()    →       └ door.open()
///    end work
/// end script
/// ```
///
/// Whoever holds a script holds everything that belongs to it. A line such as `door.open()` is one
/// too, with nothing inside and no end.
///
/// ```
/// use ayaz_lexer::{AyazLexer, AyazVocabulary};
/// use ayaz_parser::AyazBlock;
///
/// let source = "script LetIn\n   work\n      door.open()\n   end work\nend script";
/// let words = AyazVocabulary::standard();
/// let (lines, _) = AyazLexer::new("Gate.ayaz", source, &words).read();
/// let (blocks, mistake) = AyazBlock::read(lines, &words);
///
/// let work = &blocks[0].inside[0];
/// assert_eq!(work.inside[0].line.first().text, "door");
/// assert_eq!(mistake, None);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazBlock {
    /// The line that opens it.
    pub line: AyazLine,
    /// What stands between the line and its end, in the order of the page. The `else` of an `if`
    /// stands here, too.
    pub inside: Vec<AyazBlock>,
    /// The line that closes it. A line that opens nothing has none.
    pub end: Option<AyazLine>,
}

impl AyazBlock {
    /// Makes the tree out of all lines of a page.
    ///
    /// The spaces and the `end` say the same, and each of them watches the other. When they do not
    /// agree, the first mistake comes back, and the tree is as good as it can be: an editor still
    /// wants to know what is in a page that is only half written. The other mistakes are not told,
    /// because most of them only follow from the first.
    pub fn read(
        lines: Vec<AyazLine>,
        vocabulary: &AyazVocabulary,
    ) -> (Vec<AyazBlock>, Option<AyazError>) {
        AyazBlockReader::new(vocabulary).read(lines)
    }

    /// Whether it begins with this word of the language.
    pub fn is(&self, keyword: AyazKeyword) -> bool {
        self.line.first().is_keyword(keyword)
    }
}
