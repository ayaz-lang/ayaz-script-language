/// The words of the language, as things and not as letters.
///
/// How each of them is written stands in `AyazVocabulary`, and nowhere else.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AyazKeyword {
    /// The address of the file.
    Package,
    /// Brings a name from another address.
    Use,
    /// In front of a declaration: only this page may use it.
    Secret,
    /// A kind of thing: there are horses.
    Type,
    /// A type that is another one too, and more.
    Extend,
    /// Something that different types can do.
    Trait,
    /// One thing of a type, with its name: this is the horse.
    Definition,
    /// A value that never changes.
    Constant,
    /// A function of a type: a command or a question.
    Function,
    /// Many things and not one: a question gives them, or a `measure`.
    Many,
    /// What a thing tells: it happened.
    Event,
    /// Behind a `fun`: when the command can be given. Behind an `event`: when it happens. In a
    /// `trigger`: what happens to one of many.
    When,
    /// A value that is worked out.
    Measure,
    /// A story that runs from top to bottom.
    Script,
    /// What it is meant to do, in words for people.
    Intent,
    /// What wakes it.
    Trigger,
    /// In a `trigger`: hands one of many over to the script.
    Pass,
    /// So many at most.
    Limit,
    /// What it is given.
    Input,
    /// For what a script is given from outside; it means nothing yet.
    Inject,
    /// Starts another script that runs beside this one from here on; it is stopped when this one
    /// ends.
    Task,
    /// What it does, one line after the other.
    Work,
    /// What is worked out of all that was found: `do count(guest)`.
    Do,
    /// What it hands on at its end.
    Output,
    /// What to do when this comes back.
    On,
    /// Done at the end, however it went.
    Finally,
    /// What has to be kept at the end.
    Ensure,
    /// One thing that is kept.
    Promise,
    /// Closes a block.
    End,
    /// Waits for a time.
    Wait,
    /// Up to the moment when something happens or is true.
    Until,
    /// Gives a command and waits until it is done; or starts another script and waits until it is
    /// over.
    Await,
    /// Does all of it again and again, `until` it is so, or so many times: `push_count.turn`;
    /// alone, for ever; `end repeat until` asks after each round.
    Repeat,
    /// Does all of it once for each of many things, one after the other.
    Each,
    /// It has to be done in this time, or it has `failed`; in `ensure`, the whole script.
    Within,
    /// Only when it is true.
    If,
    /// Ends the question of an `if`.
    Then,
    /// When it is not true.
    Else,
    /// Both.
    And,
    /// One of them is enough.
    Or,
    /// One of the two, and not both.
    Xor,
    /// The other way round.
    Not,
    /// A name for each one that is looked at.
    Select,
    /// Where they come from.
    From,
    /// Up to this number.
    To,
    /// In steps of this size.
    Step,
    /// Only those for which it is true.
    Where,
    /// From small to big.
    Order,
    /// From big to small.
    Descend,
    /// Everything was done.
    Flawless,
    /// It came to its end, but something was not done.
    Flawed,
    /// It broke off.
    Failed,
}

impl AyazKeyword {
    /// What may be a secret of its page.
    pub const KEPT: [Self; 6] =
        [Self::Type, Self::Trait, Self::Definition, Self::Constant, Self::Measure, Self::Script];
}
