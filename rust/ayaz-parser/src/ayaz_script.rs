use crate::ayaz_script_reader::AyazScriptReader;
use crate::ayaz_sentence::AyazSentence;
use crate::{
    AyazAbout, AyazBlock, AyazCall, AyazCondition, AyazInput, AyazName, AyazOutput, AyazReference,
    AyazStatement,
};
use ayaz_lexer::{AyazError, AyazPlace, AyazVocabulary};

/// What happens, one thing after the other. This is what the language is made for:
///
/// ```text
/// script LetIn
///    intent                       what it is good for, told to people
///       "Who knocks is let in."
///    end intent
///    trigger                      what wakes it up
///       door.knocked
///    end trigger
///    work                         what it does then
///       door.open()
///    end work
///    ensure                       what has to be done when it is over
///       promise door.open()
///    end ensure
/// end script
/// ```
///
/// Between `trigger` and `work` there may be an `input`, and behind `work` an `output` and a
/// `finally`. The parts always have the same order, and only `work` has to be there.
///
/// ```
/// use ayaz_lexer::{AyazLexer, AyazVocabulary};
/// use ayaz_parser::{AyazAction, AyazParser};
///
/// let words = AyazVocabulary::standard();
/// let text = "package @a.@b\nscript LetIn\n   work\n      door.open()\n   end work\nend script";
/// let (lines, _) = AyazLexer::new("a/b/A.ayaz", text, &words).read();
/// let (page, mistakes) = AyazParser::new("a/b/A.ayaz", &words).read(lines);
///
/// assert!(mistakes.is_empty());
/// let script = &page.unwrap().scripts[0];
/// let AyazAction::Call(call) = &script.work[0].action else { panic!() };
/// assert_eq!(call.name.text, "open");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazScript {
    /// How it is called.
    pub name: AyazName,
    /// Whether only its own page may use it.
    pub is_secret: bool,
    /// What it is good for, one text in each line.
    pub intent: Vec<String>,
    /// What wakes it up. Without it another script has to start it.
    pub trigger: Option<AyazCondition>,
    /// Whom it is about, when its `trigger` listens to many.
    pub about: Option<AyazAbout>,
    /// What it is given when it starts.
    pub inputs: Vec<AyazInput>,
    /// What it does, from the top to the bottom.
    pub work: Vec<AyazStatement>,
    /// What it hands on when it is over.
    pub outputs: Vec<AyazOutput>,
    /// What is done at the end, however it went.
    pub finally: Vec<AyazStatement>,
    /// How long all of it may take.
    pub within: Option<AyazReference>,
    /// What is surely done when it went well.
    pub promises: Vec<AyazCall>,
}

impl AyazScript {
    /// Where it stands what wakes it up.
    pub fn trigger_place(&self) -> Option<&AyazPlace> {
        let about = self.about.as_ref().map(|own| &own.place);
        about.or_else(|| self.trigger.as_ref()?.place())
    }

    /// Reads the block. A part that is wrong is left out and told of in the `mistakes`. Only when
    /// the first line is wrong there is no script at all.
    pub fn read(
        block: &AyazBlock,
        vocabulary: &AyazVocabulary,
        mistakes: &mut Vec<AyazError>,
    ) -> Result<Self, AyazError> {
        let mut sentence = AyazSentence::new(&block.line, vocabulary);
        sentence.step();
        let name = sentence.big_name("the name of the script")?;
        sentence.close()?;
        let mut own = Self {
            name,
            is_secret: block.line.secret.is_some(),
            intent: Vec::new(),
            trigger: None,
            about: None,
            inputs: Vec::new(),
            work: Vec::new(),
            outputs: Vec::new(),
            finally: Vec::new(),
            within: None,
            promises: Vec::new(),
        };
        AyazScriptReader::new(block, vocabulary, mistakes).read(&mut own);
        Ok(own)
    }
}
