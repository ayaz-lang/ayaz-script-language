use ayaz_host::{AyazHeard, AyazHearing, AyazKeyboard, AyazProgram, AyazScreen, AyazSession};
use ayaz_lexer::{AyazBasic, AyazKeyword, AyazVocabulary};
use ayaz_runtime::{AyazOrder, AyazRefusal, AyazRuntime, AyazWork};
use std::sync::Arc;

/// Runs a project for somebody who sits in front of it. There is no game here: what a script tells
/// somebody to do is only written down, and counts as done. What happens outside, he says.
pub struct AyazPlay {
    /// The scripts, and all who speak to them.
    session: AyazSession,
    /// How the words of the language are written here.
    words: Arc<AyazVocabulary>,
}

impl AyazPlay {
    /// When the lines come out of a file, the time runs ahead behind each of them. A script that
    /// goes round for ever would never let it stop, so it stops after so many steps.
    const MOST: usize = 1000;

    /// Gets everything ready. When an editor wants to draw it, `draw` says where he listens.
    pub fn new(program: AyazProgram, draw: Option<&str>) -> Self {
        let words = program.words.clone();
        let mut session = AyazSession::new(program, AyazHearing::new(), draw, None);
        session.runtime.on_others(Self::do_order);
        session.write_news();
        Self { session, words }
    }

    /// Runs until nobody writes any more, or until somebody stops it in the drawing.
    pub fn run(mut self) -> Result<(), AyazRefusal> {
        self.tell_what_can_be_said();
        self.session.begin()?;
        AyazKeyboard::listen(self.session.hearing.way_in());
        if AyazKeyboard::is_a_person() || self.session.is_drawn() {
            self.run_with_clock()?;
        } else {
            self.run_ahead()?;
        }
        self.session.runtime.stop();
        Ok(())
    }

    /// A person sits there, so a second is a second.
    fn run_with_clock(&mut self) -> Result<(), AyazRefusal> {
        while !self.session.runtime.is_stopped() {
            match self.session.next(AyazSession::LONGEST)? {
                None => {}
                Some(AyazHeard::End) => break,
                Some(AyazHeard::Written(line)) => self.session.say(&line),
                Some(heard) => self.session.hear(&heard),
            }
            self.session.follow()?;
        }
        Ok(())
    }

    /// The lines come out of a file. Nobody waits there, so the time runs ahead until no script
    /// waits for it any more, and then comes the next line.
    fn run_ahead(&mut self) -> Result<(), AyazRefusal> {
        loop {
            match self.session.hearing.next(AyazSession::LONGEST) {
                Some(AyazHeard::End) => return Ok(()),
                Some(AyazHeard::Written(line)) => self.session.say(&line),
                _ => {}
            }
            let runtime = &mut self.session.runtime;
            let mut steps = 0;
            while steps < Self::MOST && runtime.advance_to_next()? {
                steps += 1;
            }
            if steps == Self::MOST {
                let why = "a script goes on for ever, so the time stops running ahead here";
                AyazScreen::line(runtime.now(), why);
            }
        }
    }

    /// Everything for which the scripts listen.
    fn tell_what_can_be_said(&mut self) {
        let not = self.words.spelling_of(AyazKeyword::Not);
        AyazScreen::write(&format!(
            "Nobody is outside but you: what a script calls is only written down. Say what \
             happened, or what is true. '{not}' takes it back, an empty line ends. The scripts \
             listen for:"
        ));
        let listens = self.session.runtime.listens();
        for own in &listens {
            let more = match own.basic {
                Some(AyazBasic::Number) => " and its number",
                Some(AyazBasic::Time) => " and its seconds",
                _ => "",
            };
            AyazScreen::write(&format!("   {}{more}", own.text));
        }
        AyazScreen::write("");
        for (question, things) in self.session.runtime.give_all() {
            AyazScreen::write(&format!("{question} are {}.", things.join(", ")));
        }
        // Without this it looks as if it had got stuck.
        let example = listens.iter().find(|own| own.basic.is_none()).or(listens.first());
        if let Some(own) = example {
            let example = &own.text;
            AyazScreen::write(&format!("Now it is your turn. Write, for example: {example}\n"));
        }
    }

    /// Writes down an order. It tells of all that it can, one after the other, and is done.
    fn do_order(runtime: &mut AyazRuntime, order: &AyazOrder) -> AyazWork {
        let offer = runtime.model().offer(order.offer);
        let name = offer.map(|own| own.name.text.clone()).unwrap_or_default();
        let tells: Vec<_> = offer.iter().flat_map(|own| &own.tells).cloned().collect();
        let given: Vec<_> = order.given.iter().skip(1).map(ToString::to_string).collect();
        let now = runtime.now();
        AyazScreen::told(now, order.owner(), &format!("{name}({})", given.join(", ")));
        for told in tells {
            AyazScreen::line(now, &format!("   {told}"));
            if let Err(AyazRefusal(why)) = runtime.tell(order.ticket, &told.text) {
                return AyazWork::Broken(why);
            }
        }
        AyazWork::Done
    }
}
