use crate::ayaz_run::AyazRun;
use crate::{AyazFact, AyazMark, AyazNews, AyazRuntime, AyazStep, AyazThing};
use ayaz_analyzer::AyazSymbolId;
use ayaz_lexer::{AyazNumber, AyazPlace};
use ayaz_parser::AyazResult;

/// Tells whoever listens or watches what happens, in words for people.
impl AyazRuntime {
    /// The script is not flawless any more, and this is why.
    pub(crate) fn worsen(&mut self, run: u64, result: AyazResult, why: String) {
        if let Some(run) = self.runs.get_mut(&run) {
            run.worsen(result, why);
        }
    }

    /// The script has failed. `shown` is the line at which whoever watches sees it, and `place` the
    /// one that says why.
    pub(crate) fn fail(&mut self, run: u64, shown: &AyazPlace, place: &AyazPlace, why: String) {
        self.worsen(run, AyazResult::Failed, format!("{}: {why}", Self::line_of(place)));
        self.step(run, AyazMark::Failed, shown.line, Some(why));
    }

    /// A line, for people: its number and what stands in it.
    pub(crate) fn line_of(place: &AyazPlace) -> String {
        format!("line {}, {}", place.line, place.text.trim())
    }

    /// How long something lasted, for people.
    pub(crate) fn lasting(seconds: AyazNumber) -> String {
        let many = if seconds == 1.into() { "" } else { "s" };
        format!("{} second{many}", seconds.rounded(4))
    }

    /// The word of the language for a result.
    pub(crate) fn word_of(&self, result: AyazResult) -> &str {
        self.vocabulary.spelling_of(result.keyword())
    }

    /// How a line is marked that went so.
    pub(crate) fn mark_of(result: AyazResult) -> AyazMark {
        match result {
            AyazResult::Flawless => AyazMark::Done,
            AyazResult::Flawed => AyazMark::Flawed,
            AyazResult::Failed => AyazMark::Failed,
        }
    }

    /// Tells one step to whoever watches.
    pub(crate) fn step(&self, run: u64, mark: AyazMark, line: usize, text: Option<String>) {
        self.show(run, |step| AyazStep { mark, line, text, ..step });
    }

    /// The same, with the moment in which it goes on.
    pub(crate) fn step_until(
        &self,
        run: u64,
        mark: AyazMark,
        line: usize,
        until: Option<AyazNumber>,
    ) {
        self.show(run, |step| AyazStep { mark, line, until, ..step });
    }

    /// A script begins, in the line of another one or by itself.
    pub(crate) fn step_began(&self, run: u64, parent: Option<(u64, usize)>) {
        let line = parent.and_then(|(parent, side)| {
            Some(self.runs.get(&parent)?.body.starts.get(side)?.name.place.line)
        });
        let parent = parent.map(|(parent, _)| parent);
        let who = self.about_of(run).map(|thing| self.name_of(thing).to_string());
        self.show(run, |step| AyazStep { line: line.unwrap_or(0), parent, who, ..step });
    }

    /// A script is over.
    pub(crate) fn step_ended(&self, number: u64, run: &AyazRun) {
        let Some(watcher) = &self.watcher else { return };
        let text = (!run.why.is_empty()).then(|| run.why.join("\n"));
        let step = self.empty_step(number, run.script);
        watcher(&AyazStep { mark: AyazMark::Ended, text, result: Some(run.result), ..step });
    }

    /// Shows a step, when somebody watches and the script is still there.
    pub(crate) fn show(&self, number: u64, fill: impl FnOnce(AyazStep) -> AyazStep) {
        let (Some(watcher), Some(run)) = (&self.watcher, self.runs.get(&number)) else { return };
        watcher(&fill(self.empty_step(number, run.script)));
    }

    /// A step of which only the script and the time are known.
    pub(crate) fn empty_step(&self, run: u64, script: AyazSymbolId) -> AyazStep {
        let script = self.model.symbol(script).map(|own| own.address()).unwrap_or_default();
        AyazStep {
            run,
            script,
            mark: AyazMark::Began,
            line: 0,
            now: self.clock.now,
            text: None,
            who: None,
            until: None,
            parent: None,
            result: None,
        }
    }

    /// Tells the news to whoever listens.
    pub(crate) fn tell_news(&self, news: impl FnOnce() -> AyazNews) {
        if let Some(listener) = &self.listener {
            listener(self.now(), &news());
        }
    }

    /// A line of the notebook as one writes it: `door.is_near(gate)`.
    pub(crate) fn text_of(&self, fact: &AyazFact) -> String {
        let offer = self.model.offer(fact.offer);
        let name = offer.map(|own| own.name.text.as_str()).unwrap_or_default();
        let owner = self.name_of(&fact.owner);
        if self.model.is_event(fact.offer) {
            return format!("{owner}.{name}");
        }
        let about: Vec<_> = fact.about.iter().map(|thing| self.name_of(thing)).collect();
        format!("{owner}.{name}({})", about.join(", "))
    }

    /// The short name of a thing.
    pub(crate) fn name_of<'a>(&'a self, thing: &'a AyazThing) -> &'a str {
        match thing {
            AyazThing::Symbol(id) => self.model.name_of(*id),
            AyazThing::Named(name) => name,
        }
    }
}
