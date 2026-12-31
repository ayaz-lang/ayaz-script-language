use crate::AyazRuntime;
use crate::ayaz_run::AyazWait;
use ayaz_analyzer::{AyazBoundCondition, AyazSymbolId};
use std::collections::{BTreeMap, VecDeque};

/// Scripts that wait for each other in a ring. None of them could ever go on.
impl AyazRuntime {
    /// When nothing from outside can move any of them, the one that has closed the ring has failed.
    pub(crate) fn break_ring(&mut self, last: u64) {
        // By way of whom each of them was reached.
        let mut from: BTreeMap<u64, u64> = BTreeMap::new();
        let mut look = VecDeque::from([last]);
        while let Some(run) = look.pop_front() {
            let Some(others) = self.waits_for(run) else { return };
            for other in others {
                if from.contains_key(&other) {
                    continue;
                }
                from.insert(other, run);
                if other != last {
                    look.push_back(other);
                }
            }
        }
        let mut ring = vec![last];
        let mut before = from.get(&last).copied();
        while let Some(own) = before.filter(|own| *own != last) {
            ring.push(own);
            before = from.get(&own).copied();
        }
        if before.is_none() {
            return;
        }
        ring.push(last);
        ring.reverse();
        let names = ring.iter().map(|run| self.name_of_run(*run));
        let names: Vec<_> = names.collect();
        let waits: Vec<_> = names
            .iter()
            .zip(names.iter().skip(1))
            .map(|(own, other)| format!("{own} waits for {other}"))
            .collect();
        let why = format!("{}. None of them could ever go on.", waits.join(", and "));
        if let Some(place) = self.runs.get(&last).map(|run| run.place.clone()) {
            self.fail(last, &place, &place, why);
            self.end(last);
        }
    }

    /// The name of a script that runs.
    fn name_of_run(&self, run: u64) -> &str {
        self.runs.get(&run).map(|run| self.model.name_of(run.script)).unwrap_or_default()
    }

    /// The scripts that have to end before this one can go on. Nothing comes back when something
    /// else may still move it: the host, a time, or a script that has not begun yet.
    fn waits_for(&self, number: u64) -> Option<Vec<u64>> {
        let run = self.runs.get(&number)?;
        if run.is_ending || run.end.is_some() {
            return None;
        }
        let condition = match &run.wait {
            Some(AyazWait::Side(side)) => {
                let side = run.sides.get(*side)?;
                return side.run.filter(|_| side.result.is_none()).map(|side| vec![side]);
            }
            Some(AyazWait::Until(condition)) => condition.clone(),
            _ => return None,
        };
        let mut scripts = Vec::new();
        self.awaited_ends(&condition, &mut scripts)?;
        let runs = scripts.iter().map(|script| {
            let mut all = self.runs.iter();
            all.find(|(_, run)| run.script == *script).map(|(number, _)| *number)
        });
        let runs: Vec<_> = runs.collect::<Option<_>>()?;
        (!runs.is_empty()).then_some(runs)
    }

    /// The scripts for whose end a condition waits. Nothing comes back when it waits for something
    /// else too, or for a script that somebody might start once more.
    fn awaited_ends(
        &self,
        condition: &AyazBoundCondition,
        scripts: &mut Vec<AyazSymbolId>,
    ) -> Option<()> {
        use AyazBoundCondition::*;
        match condition {
            Happens(_) => None,
            Ends(script, _) => {
                let own = self.model.scripts.get(script)?;
                // One that is about somebody may wake up for another one at any time.
                let wakes_once = own.trigger.is_some() && !self.is_passed(*script);
                let is_sure = wakes_once && self.running.contains_key(script);
                is_sure.then(|| scripts.push(*script))
            }
            Not(inside) => self.awaited_ends(inside, scripts),
            All(all) | Any(all) => all.iter().try_for_each(|one| self.awaited_ends(one, scripts)),
            One(both) => both.iter().try_for_each(|one| self.awaited_ends(one, scripts)),
            Compare(..) | Asks(_) | Value(_) => Some(()),
        }
    }
}
