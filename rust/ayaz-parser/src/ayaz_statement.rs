use crate::ayaz_condition_reader::AyazConditionReader;
use crate::ayaz_sentence::AyazSentence;
use crate::{
    AyazBranch, AyazCall, AyazCondition, AyazConditionPlace, AyazEach, AyazName, AyazOn,
    AyazReference, AyazRepeat, AyazStart,
};
use ayaz_lexer::{AyazError, AyazKeyword, AyazPlace, ayaz_message};

/// One thing that a script does. Most of them are one line, and some have others inside.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazStatement {
    /// Where it begins.
    pub place: AyazPlace,
    /// What is done.
    pub action: AyazAction,
}

/// What a script can do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AyazAction {
    /// `door.open()`: says it, and goes on at once.
    Call(AyazCall),
    /// `wait short_rest`: does nothing for so long.
    WaitTime(AyazReference),
    /// `wait until door.opened`: goes on when it is so.
    WaitUntil(AyazCondition),
    /// `await door.open() within gate_time`: says it, and goes on when it is done.
    AwaitCall {
        /// What is said.
        call: AyazCall,
        /// How long it may take.
        within: Option<AyazReference>,
        /// What is done when something happens on the way.
        on: Vec<AyazOn>,
    },
    /// `await GoTo way_home(who: horse)`: starts a script, and goes on when it is over.
    AwaitScript {
        /// The script, and what it is given.
        start: AyazStart,
        /// What is done, depending on how it went.
        on: Vec<AyazOn>,
    },
    /// `await watch`: goes on when a task is over that was started above.
    AwaitTask {
        /// The name of the task.
        task: AyazName,
        /// What is done, depending on how it went.
        on: Vec<AyazOn>,
    },
    /// `task KeepWatch watch`: starts a script that runs beside this one.
    Task(AyazStart),
    /// `on failed`, in `finally`: what is done, depending on how the script itself went.
    On(Vec<AyazOn>),
    /// `if` and every `else if`, and what is done when nothing of it was so.
    If(Vec<AyazBranch>, Vec<AyazStatement>),
    /// `repeat`: again and again.
    Repeat(Box<AyazRepeat>),
    /// `each wolf from forest.wolf()`: once for each of many things.
    Each(Box<AyazEach>),
}

impl AyazAction {
    /// The lines that stand inside of it, block by block.
    pub fn blocks(&self) -> Vec<&[AyazStatement]> {
        match self {
            Self::AwaitCall { on, .. }
            | Self::AwaitScript { on, .. }
            | Self::AwaitTask { on, .. }
            | Self::On(on) => on.iter().map(|one| one.inside.as_slice()).collect(),
            Self::If(branches, otherwise) => {
                let inside = branches.iter().map(|one| one.inside.as_slice());
                inside.chain([otherwise.as_slice()]).collect()
            }
            Self::Repeat(own) => vec![&own.inside],
            Self::Each(own) => vec![&own.inside],
            Self::Call(_) | Self::WaitTime(_) | Self::WaitUntil(_) | Self::Task(_) => Vec::new(),
        }
    }

    /// `wait short_rest` or `wait until door.opened`.
    pub fn read_wait(mut sentence: AyazSentence) -> Result<Self, AyazError> {
        let action = if sentence.accept_keyword(AyazKeyword::Until) {
            let place = AyazConditionPlace::Script;
            Self::WaitUntil(AyazConditionReader::new(&mut sentence, place).read()?)
        } else {
            Self::WaitTime(AyazReference::read_value(&mut sentence)?)
        };
        sentence.close()?;
        Ok(action)
    }

    /// Somebody is told to do something, and the script goes on at once.
    pub fn read_call(mut sentence: AyazSentence) -> Result<Self, AyazError> {
        let call = AyazCall::read_order(&mut sentence)?;
        if sentence.now().is_keyword(AyazKeyword::Within) {
            let wait = sentence.vocabulary().spelling_of(AyazKeyword::Await);
            return Err(sentence
                .error(ayaz_message!(3043; "Without '{wait}' nobody looks whether \
                it is done in time. Write '{wait}' in front."; wait)));
        }
        sentence.close()?;
        Ok(Self::Call(call))
    }

    /// In `finally` everything is over. It clears away and is done at once.
    pub fn check_last(sentence: &AyazSentence) -> Result<(), AyazError> {
        use AyazKeyword::*;
        let last = sentence.vocabulary().spelling_of(Finally);
        let message = match sentence.now().keyword() {
            Some(Wait | Await) => {
                ayaz_message!(3044; "'{last}' does not wait; it is done at once."; last)
            }
            Some(Task) => ayaz_message!(3045; "'{last}' clears away, and starts nothing."; last),
            Some(Repeat) => {
                ayaz_message!(3046; "'{last}' does not wait, so nothing is repeated in it; it is \
                    done at once."; last)
            }
            _ => return Ok(()),
        };
        Err(sentence.error(message))
    }

    /// The name of a task that runs already, behind `await`.
    pub fn read_task(sentence: &mut AyazSentence) -> Result<AyazName, AyazError> {
        let task = sentence.name("the name of a task")?;
        if sentence.now().is_keyword(AyazKeyword::Within) {
            let [within, ensure] = [AyazKeyword::Within, AyazKeyword::Ensure]
                .map(|word| sentence.vocabulary().spelling_of(word));
            return Err(sentence
                .error(ayaz_message!(3047; "A script has no '{within}' behind it. \
                How long it may take stands in the '{ensure}' of its own."; within, ensure)));
        }
        sentence.close()?;
        Ok(task)
    }
}
