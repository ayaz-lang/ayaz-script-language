use crate::ayaz_box::{AyazBox, AyazBoxMaker};
use ayaz_analyzer::{AyazBoundScript, AyazModel, AyazSymbol};
use ayaz_lexer::AyazVocabulary;
use std::sync::Arc;

/// A script that is started by another one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazBeside {
    /// The name that it has there.
    pub name: String,
    /// The whole address of the script.
    pub script: String,
    /// The line that gives it its name.
    pub line: usize,
    /// Whether it runs beside.
    pub is_task: bool,
}

/// A script as something one can draw. It is made of what was read, so a drawing is never different
/// from the script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazChart {
    /// Its name.
    pub name: String,
    /// Its whole address.
    pub address: String,
    /// The place of its page inside `src`.
    pub file: Arc<str>,
    /// The line with its name.
    pub line: usize,
    /// What wakes it up, and the line in which that stands.
    pub trigger: Option<(String, usize)>,
    /// The scripts that it starts.
    pub beside: Vec<AyazBeside>,
    /// What it does.
    pub work: Vec<AyazBox>,
    /// What is done at the end.
    pub finally: Vec<AyazBox>,
    /// What is sure when it went well.
    pub ensure: Vec<AyazBox>,
}

impl AyazChart {
    /// Every script of a project.
    pub fn all(model: &AyazModel, words: &AyazVocabulary) -> Vec<Self> {
        let scripts = model.symbols().filter_map(|(id, own)| Some((own, model.scripts.get(&id)?)));
        scripts.map(|(symbol, script)| Self::new(symbol, script, model, words)).collect()
    }

    /// One of them.
    fn new(
        symbol: &AyazSymbol,
        script: &AyazBoundScript,
        model: &AyazModel,
        words: &AyazVocabulary,
    ) -> Self {
        let maker = AyazBoxMaker { script, words };
        let trigger = symbol.declaration.as_script().and_then(|own| own.trigger_place());
        let beside = script.starts.iter().map(|own| AyazBeside {
            name: own.name.text.clone(),
            script: model.symbol(own.script).map(AyazSymbol::address).unwrap_or_default(),
            line: own.name.place.line,
            is_task: own.is_task,
        });
        let within = script.within.iter().map(|(_, place)| place);
        let ensure = within.chain(script.promises.iter().map(|(_, place)| place));
        let name = symbol.name();
        Self {
            name: name.text.clone(),
            address: symbol.address(),
            file: name.place.file.clone(),
            line: name.place.line,
            trigger: trigger.map(|at| (AyazBoxMaker::text_of(at).to_string(), at.line)),
            beside: beside.collect(),
            work: maker.boxes(&script.work),
            finally: maker.boxes(&script.finally),
            ensure: ensure.map(AyazBoxMaker::promise).collect(),
        }
    }
}
