use crate::ayaz_writing::{AyazWriting, SECTIONS};
use crate::{AyazMeaningId, AyazMeaningKind};
use ayaz_lexer::{AyazBasic, AyazKeyword};

/// What a new line may begin with.
impl AyazWriting<'_> {
    /// Goes by the block in which one is, and by how far to the right one stands.
    pub fn propose_line(&mut self) {
        use AyazKeyword::*;
        if let Some(line) = self.open.last().filter(|_| !self.is_secret) {
            // `end` stands under what it closes.
            let first = line.first();
            let text = format!("{} {}", self.word(End), first.text);
            let detail = format!("line {}", first.place.line);
            self.add(&text, text.clone(), AyazMeaningKind::Keyword, &detail);
        }
        let is_in_function = self.open.last().is_some_and(|own| own.first().is_keyword(Function));
        match (self.kind(), self.section()) {
            _ if self.depth == 0 => self.propose_edge(),
            (Some(Type | Trait), _) if self.depth > 1 && is_in_function => {
                self.key(Event, "what it tells of while it goes");
            }
            (Some(own @ (Type | Trait)), _) => self.propose_member(own == Type),
            (Some(Measure), _) => {
                let all = [Select, From, Where, Order, Limit, Do].into_iter();
                // The things themselves are given, so nothing is worked out of them.
                let all = all.filter(|keyword| *keyword != Do || !self.gives_many());
                all.collect::<Vec<_>>().into_iter().for_each(|keyword| self.key(keyword, ""));
            }
            (Some(Script), None) => self.propose_section(),
            (_, Some(Work)) => self.propose_statement(true),
            (_, Some(Finally)) => self.propose_statement(false),
            (_, Some(Ensure)) => {
                self.key(Within, "how long the script may take");
                self.key(Promise, "what was done for certain");
            }
            (_, Some(Input | Output)) => {
                use AyazBasic::{Bool, Number, Text, Time};
                self.types(&[Number, Time, Text, Bool]);
            }
            (_, Some(Trigger)) => {
                self.questions(true);
                self.key(Pass, "hands one of many over to the script");
            }
            _ => {}
        }
    }

    /// A declaration begins at the edge.
    fn propose_edge(&mut self) {
        use AyazKeyword::*;
        if !self.is_secret {
            self.key(Use, "a name of another package");
            self.key(Secret, "only this page may use it");
        }
        self.key(Definition, "a thing");
        self.key(Constant, "a value that stays");
        self.key(Measure, "a calculation in one line, or a query");
        self.phrase(
            "measure select",
            "measure $1 $3\n   select x\n   from $2\n   where $0\n   do count(x)\nend measure",
            "a query",
        );
        self.phrase(
            "measure many",
            "measure many $1 $3\n   select x\n   from $2\n   where $0\nend measure",
            "chooses some of many things",
        );
        let script = "script $1\n   trigger\n      $2\n   end trigger\n   work\n      $0\n   \
                      end work\nend script";
        self.block(Script, script, "what happens, and when");
        self.block(Type, "type $1\n   $0\nend type", "what something is");
        self.block(Trait, "trait $1\n   $0\nend trait", "what something can do");
    }

    /// A word with all that belongs to it. It stands here in the words of the standard.
    fn block(&mut self, keyword: AyazKeyword, text: &str, detail: &str) {
        let text = self.in_own_words(text);
        self.add(self.word(keyword), text, AyazMeaningKind::Keyword, detail);
    }

    /// What stands in a type or in a trait.
    fn propose_member(&mut self, is_type: bool) {
        use AyazKeyword::*;
        self.key(Function, "what it does, or answers");
        self.phrase(
            "fun event",
            "fun $1()\n   event $0\nend fun",
            "what it does, and what it tells of on its way",
        );
        self.key(Event, "what happens to it");
        if is_type {
            self.key(Trait, "what it can do");
        }
    }

    /// The parts of a script that may still come.
    fn propose_section(&mut self) {
        let line = self.top.map_or(0, |top| top.first().place.line);
        let above = self.above.iter().filter(|own| own.depth == 1 && own.first().place.line > line);
        let had: Vec<_> = above.filter_map(|own| own.first().keyword()).collect();
        let next = SECTIONS.iter().rposition(|part| had.contains(part)).map_or(0, |at| at + 1);
        let tells = [
            "what is wanted of it",
            "what wakes it up",
            "what it is given",
            "what it does",
            "what it hands on",
            "what is done however it went",
            "what it promises",
        ];
        for (part, detail) in SECTIONS.into_iter().zip(tells).skip(next) {
            self.around(self.word(part), self.word(part), detail);
        }
    }

    /// A block with nothing in it yet.
    fn around(&mut self, front: &str, word: &str, detail: &str) {
        let text = format!("{front}\n   $0\n{} {word}", self.word(AyazKeyword::End));
        self.add(front, text, AyazMeaningKind::Keyword, detail);
    }

    /// What a script does, or what it still does at the end.
    fn propose_statement(&mut self, is_work: bool) {
        use AyazKeyword::*;
        let inputs = self.part.map(|part| part.inputs.iter().map(|(_, id)| *id));
        let inputs: Vec<_> = inputs.into_iter().flatten().collect();
        let is_def = |id: &AyazMeaningId| self.is(*id, &[AyazMeaningKind::Thing]);
        let things = inputs.into_iter().filter(|id| self.is_thing(*id));
        let turns = self.part.map(|part| part.turns.iter().filter(|own| own.is_in(self.line)));
        let things = things.chain(turns.into_iter().flatten().map(|own| own.id));
        let things = things.chain(self.seen().into_iter().filter(is_def));
        for id in things.collect::<Vec<_>>() {
            let name = self.service.meaning(id).map(|own| format!("{}.$0", own.name));
            self.name(id, name, None);
        }
        self.block(If, "if $1 then\n   $0\nend if", "");
        self.key(Else, "");
        self.phrase("else if", "else if $0 then", "");
        let on = self.word(On);
        for tell in self.told() {
            self.around(&format!("{on} {tell}"), on, "tells it on its way");
        }
        let under = format!("under '{}' and a script", self.word(Await));
        let detail = if is_work { under.as_str() } else { "how it went" };
        for result in [Flawless, Flawed, Failed] {
            self.around(&format!("{on} {}", self.word(result)), on, detail);
        }
        let each = "each $1 from $2\n   $0\nend each";
        self.block(Each, each, "once for each of many");
        if !is_work {
            return;
        }
        self.key(Wait, "for a time");
        self.phrase("wait until", "wait until", "for an event or an answer");
        self.key(Await, "until it is done");
        self.key(Task, "a script that runs beside this one from here on");
        let until = "repeat until $1\n   $0\nend repeat";
        self.block(Repeat, until, "again and again, until it is so");
        self.block(Repeat, "repeat\n   $0\nend repeat", "for ever, until the script ends");
    }
}
