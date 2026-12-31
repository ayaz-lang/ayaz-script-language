use crate::ayaz_drawing::AyazDrawing;
use crate::ayaz_hearing::{AyazHeard, AyazHearing};
use crate::ayaz_program::AyazProgram;
use crate::ayaz_screen::AyazScreen;
use ayaz_language_service::AyazChart;
use ayaz_lexer::AyazVocabulary;
use ayaz_runtime::{AyazRefusal, AyazRuntime, AyazStep};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Whoever else watches every step.
pub type AyazWatch = Box<dyn Fn(&AyazStep) + Send + Sync>;

/// The scripts while they run on the clock of this computer, together with all who speak to them.
/// `ayaz run` has one, and in `ayaz serve` everybody who opens the page has one of his own.
pub struct AyazSession {
    /// The scripts.
    pub runtime: AyazRuntime,
    /// All who speak.
    pub hearing: AyazHearing,
    /// The editor that draws it, if there is one.
    drawing: Option<AyazDrawing>,
    /// How the words of the language are written here.
    words: Arc<AyazVocabulary>,
    /// When the time went on last.
    last: Instant,
}

impl AyazSession {
    /// Even when no script waits for anything, it looks up now and then.
    pub const LONGEST: Duration = Duration::from_secs(3600);
    /// So long the editor may think about how to begin.
    const BEGIN: Duration = Duration::from_secs(1);

    /// Gets everything ready. When an editor wants to draw it, `draw` says where he listens.
    pub fn new(
        program: AyazProgram,
        hearing: AyazHearing,
        draw: Option<&str>,
        watch: Option<AyazWatch>,
    ) -> Self {
        let mut runtime = AyazRuntime::new(program.model.into(), program.words.clone());
        let drawing = draw.and_then(|to| {
            let drawing = AyazDrawing::open(to, hearing.way_in());
            if drawing.is_none() {
                AyazScreen::warn("Nobody draws: the editor does not listen.");
            }
            drawing
        });
        if let Some(drawing) = &drawing {
            let charts = AyazChart::all(runtime.model(), &program.words);
            drawing.begin(&charts, &program.root);
        }
        match (drawing.clone(), watch) {
            (None, None) => {}
            (None, Some(watch)) => runtime.watch(watch),
            (Some(drawing), watch) => runtime.watch(move |step| {
                drawing.step(step);
                if let Some(watch) = &watch {
                    watch(step);
                }
            }),
        }
        Self { runtime, hearing, drawing, words: program.words, last: Instant::now() }
    }

    /// Writes all news on the screen: how each script went, and which answer is missing. Whoever
    /// wants to do something else with them says `runtime.listen` himself.
    pub fn write_news(&mut self) {
        let words = self.words.clone();
        self.runtime.listen(move |now, news| AyazScreen::news(now, news, &words));
    }

    /// Whether an editor draws it.
    pub fn is_drawn(&self) -> bool {
        self.drawing.is_some()
    }

    /// The scripts begin.
    pub fn begin(&mut self) -> Result<(), AyazRefusal> {
        // The first thing that a drawing says is how to begin: held or not. One that says nothing
        // keeps nobody waiting.
        let first = self.drawing.as_ref().and_then(|_| self.hearing.next(Self::BEGIN));
        if first == Some(AyazHeard::Hold(true)) {
            self.runtime.hold();
        }
        self.runtime.start()?;
        if let Some(first) = first {
            self.hear(&first);
        }
        self.last = Instant::now();
        self.show();
        Ok(())
    }

    /// Waits until somebody speaks or a script goes on by itself, but no longer than this, and lets
    /// the time pass that it took. A game draws its picture behind it, and says how long one of
    /// them lasts. So the time that has passed comes first, and then what is said now.
    pub fn next(&mut self, longest: Duration) -> Result<Option<AyazHeard>, AyazRefusal> {
        let heard = self.hearing.next(self.time_to_next().min(longest));
        let now = Instant::now();
        self.runtime.advance(now - self.last)?;
        self.last = now;
        Ok(heard)
    }

    /// What was said is done, and what follows from it follows at once.
    pub fn follow(&mut self) -> Result<(), AyazRefusal> {
        self.runtime.advance(Duration::ZERO)?;
        self.show();
        Ok(())
    }

    /// How long nothing will happen by itself. A thousandth more, so that it is surely over then.
    fn time_to_next(&self) -> Duration {
        // While somebody holds the scripts, nothing does. Only while a step waits for the host
        // their time goes on.
        let pace = self.runtime.pace();
        if pace.is_held {
            return if pace.flows { Duration::from_millis(20) } else { Self::LONGEST };
        }
        let next = self.runtime.next();
        let next = next.and_then(|next| Duration::try_from_secs_f64(next.to_float()).ok());
        next.map_or(Self::LONGEST, |next| (next + Duration::from_millis(1)).min(Self::LONGEST))
    }

    /// Does what somebody says in the drawing. What others say means nothing here.
    pub fn hear(&mut self, heard: &AyazHeard) {
        match heard {
            AyazHeard::Said(line) => {
                // Whoever looks at the screen sees what is said there.
                AyazScreen::heard(self.runtime.now(), line);
                self.say(line);
            }
            AyazHeard::Hold(true) => self.runtime.hold(),
            AyazHeard::Hold(false) => self.runtime.go_on(),
            AyazHeard::Step => self.runtime.step_on(),
            AyazHeard::Stop => self.runtime.stop(),
            AyazHeard::Gone => {
                self.drawing = None;
                // Nobody is left who could let them go on.
                self.runtime.go_on();
            }
            AyazHeard::Written(_) | AyazHeard::End | AyazHeard::Page(_) | AyazHeard::Left => {}
        }
    }

    /// Says a line to the scripts, and says why when it cannot be understood.
    pub fn say(&mut self, line: &str) {
        if let Err(AyazRefusal(why)) = self.runtime.say(line) {
            AyazScreen::write(&why);
        }
    }

    /// Shows in the drawing what is new.
    fn show(&mut self) {
        if let Some(drawing) = &mut self.drawing {
            drawing.show(&mut self.runtime);
        }
    }
}
