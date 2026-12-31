use crate::ayaz_writing::AyazWriting;
use crate::{AyazMeaningId, AyazMeaningKind};
use ayaz_lexer::{AyazBasic, AyazKeyword, AyazMath, AyazToken};

/// Further to the right in a line of a script or of a query.
impl AyazWriting<'_> {
    /// Goes by the first word of the line, and by the last.
    pub fn propose_in_block(&mut self) {
        use AyazKeyword::*;
        let section = self.section();
        let is_or = self.begins(On) && self.is_behind(Or);
        let last = self.head.last().map(|last| last.text.clone()).unwrap_or_default();
        let is_script = self.service.script_at(self.page, &last).is_some();
        if section == Some(Trigger) && self.is_about() {
            self.propose_about();
        } else if self.is_behind(On) || is_or || is_script && section == Some(Trigger) {
            self.propose_results();
        } else if self.is_only(Wait) {
            self.key(Until, "an event or an answer");
            self.times();
        } else if self.begins(Repeat) && self.has(Within) {
            self.propose_limit();
        } else if self.begins_with_one(&[Await, Within]) && self.is_behind(Within) {
            self.times();
        } else if self.is_only(Repeat) {
            self.key(Until, "until it is so");
            if !self.is_below {
                self.turns("so often");
            }
        } else if self.begins(Repeat) && self.is_behind_turn()
            || self.begins(Await) && self.is_behind_sign(")")
        {
            self.key(Within, "it has to be done in this time");
        } else if self.begins_with_one(&[Await, Promise]) {
            self.propose_somebody();
        } else if self.kind() == Some(Measure) {
            self.propose_query();
        } else if matches!(section, Some(Input | Output)) {
            self.propose_field(section == Some(Output));
        } else if self.begins(Each) {
            self.propose_each();
        } else if self.begins(Task) {
            if self.is_behind(Task) {
                self.names(&|own, id| own.may_start(id));
            }
        } else if section == Some(Trigger) || self.begins_with_one(&[If, Wait, Else, Repeat]) {
            self.propose_question(section == Some(Trigger));
        }
    }

    /// Behind `each wolf`, and behind its `from`: whoever has many.
    fn propose_each(&mut self) {
        if self.is_behind(AyazKeyword::From) {
            self.locals(&|own, id| own.has_many(id));
            self.names(&|own, id| own.has_many(id));
        } else if self.head.len() == 2 {
            self.key(AyazKeyword::From, "where they come from");
        }
    }

    /// Whether a line of a `trigger` is about one of many.
    pub fn is_about(&self) -> bool {
        let is_from = self.head.get(1).is_some_and(|own| own.is_keyword(AyazKeyword::From));
        self.begins(AyazKeyword::Pass) || is_from
    }

    /// Behind `pass`: a name, whose they are, and what happens to one of them.
    fn propose_about(&mut self) {
        use AyazKeyword::{From, Or, Pass, When};
        let front = usize::from(self.begins(Pass));
        if self.has(When) {
            if self.is_behind(When) || self.is_behind(Or) {
                let name = self.head.get(front).map(|own| own.text.clone()).unwrap_or_default();
                let at = (self.page, self.line);
                if let Some(id) = self.service.look(at, self.part, None, &name) {
                    self.name(id, None, None);
                }
            } else {
                self.key(Or, "");
            }
        } else if self.is_behind(From) {
            self.names(&|own, id| own.has_many(id));
        } else if self.head.len() == front + 1 {
            self.key(From, "where they come from");
        } else if self.head.len() > front + 2 {
            self.key(When, "what happens to one of them");
        }
    }

    /// How something went, or what is told on the way.
    fn propose_results(&mut self) {
        use AyazKeyword::*;
        let told = self.told();
        if self.begins(On) && !told.is_empty() {
            for tell in told {
                self.add(&tell, tell.clone(), AyazMeaningKind::Keyword, "");
            }
            return;
        }
        [Flawless, Flawed, Failed].into_iter().for_each(|result| self.key(result, ""));
    }

    /// Behind the `within` of a `repeat`: a time, so many turns, or both.
    fn propose_limit(&mut self) {
        use AyazKeyword::*;
        let has_until = self.has(Until);
        let at = self.head.iter().rposition(|token| token.is_keyword(Within)).unwrap_or(0);
        let said = self.head.get(at + 1..).unwrap_or_default();
        let is_and = |token: &AyazToken| token.is_keyword(And);
        let parts: Vec<_> = said.split(is_and).filter(|part| !part.is_empty()).collect();
        let is_turn = |part: &&[AyazToken]| part.last().is_some_and(|last| self.is_turn(last));
        let has_turns = parts.iter().any(is_turn);
        let has_time = parts.iter().any(|part| !is_turn(part));
        let is_first = parts.len() == 1 && !said.iter().any(is_and);
        if said.last().is_some_and(|last| !is_and(last)) {
            if has_until && is_first {
                self.key(And, "within both of them");
            }
            return;
        }
        if !has_time {
            self.times();
        }
        if has_until && !has_turns {
            self.turns("so often at most");
        }
    }

    /// Whom one tells something, or whose end one awaits.
    fn propose_somebody(&mut self) {
        if self.begins(AyazKeyword::Await) {
            let starts = self.part.map(|part| part.starts.iter().map(|(_, id)| *id));
            for id in starts.into_iter().flatten().collect::<Vec<_>>() {
                self.name(id, None, None);
            }
            self.names(&|own, id| own.may_start(id));
        }
        let is_thing = |own: &Self, id| own.is_thing(id);
        self.locals(&is_thing);
        self.near_names(&is_thing);
    }

    /// The lines of a query.
    fn propose_query(&mut self) {
        use AyazKeyword::*;
        if self.begins(From) {
            if self.is_behind(From) {
                self.names(&|own, id| own.is_thing(id) || own.is_number(id));
            } else {
                self.key(To, "");
                self.key(Step, "");
            }
        } else if self.begins(Where) {
            self.questions(false);
            self.joins();
        } else if self.begins(Order) {
            if self.is_behind(Order) && self.gives_many() {
                self.locals(&|own, id| own.is_thing(id));
                self.names(&|own, id| own.is_thing(id));
            } else if self.is_behind(Order) {
                self.locals(&|_, _| true);
            } else {
                self.key(Descend, "");
            }
        } else if self.begins(Do) {
            let subject = self.subject.and_then(|id| self.service.meaning(id));
            let subject = subject.map_or("x".to_string(), |own| own.name.clone());
            for math in AyazMath::OF_MANY {
                let word = self.service.vocabulary.spelling_of(math);
                let text = format!("{word}({subject})");
                self.add(word, text, AyazMeaningKind::Math, "of all of them");
            }
        }
    }

    /// `Number much from two` and `Time rest else short`.
    fn propose_field(&mut self, is_output: bool) {
        let keyword = if is_output { AyazKeyword::From } else { AyazKeyword::Else };
        if self.head.len() == 2 {
            let output = "where its value comes from";
            let input = "what it is when nothing is given";
            self.key(keyword, if is_output { output } else { input });
        } else if self.head.len() == 3 && self.is_behind(keyword) {
            self.locals(&|_, _| true);
            self.names(&|own, id| own.is_thing(id) || own.value_of(id).is_some());
        }
    }

    /// Somebody asks.
    fn propose_question(&mut self, is_trigger: bool) {
        use AyazKeyword::*;
        if self.is_only(Else) {
            let [own, then] = [If, Then].map(|keyword| self.word(keyword));
            self.add(own, format!("{own} $0 {then}"), AyazMeaningKind::Keyword, "");
            return;
        }
        self.questions(is_trigger || self.begins(Wait));
        self.joins();
        if self.begins_with_one(&[If, Else]) {
            self.key(Then, "");
        }
        if self.begins(Repeat) {
            self.key(Within, "it has to be so in this time");
        }
    }

    /// Whether one can hand it over where this is wanted.
    pub fn fits(&self, id: AyazMeaningId, wanted: Option<ayaz_analyzer::AyazValueType>) -> bool {
        use ayaz_analyzer::AyazValueType::{Basic, Thing};
        let (value, kind) = (self.value_of(id), self.service.type_of(id));
        match wanted {
            None | Some(Basic(AyazBasic::Any)) => value.is_some() || kind.is_some(),
            Some(Basic(basic)) => value == Some(basic),
            Some(Thing(wanted)) => {
                kind.is_some_and(|kind| self.service.model.line_of(kind).contains(&wanted))
            }
        }
    }
}
