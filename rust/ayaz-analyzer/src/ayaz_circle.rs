use std::collections::{HashMap, HashSet};
use std::hash::Hash;

/// Follows everybody to all whom he needs, and those to whom they need, and finds whoever comes
/// back to himself. Measures that read each other and scripts that start each other would never
/// come to an end.
pub struct AyazCircle<'a, T> {
    /// Whom everybody needs.
    needs: &'a HashMap<T, Vec<T>>,
    /// Whoever needs no second look.
    done: HashSet<T>,
    /// The same in the order in which they were done: whoever is needed comes first.
    pub order: Vec<T>,
}

impl<'a, T: Copy + Eq + Hash> AyazCircle<'a, T> {
    /// Has looked at nobody yet.
    pub fn new(needs: &'a HashMap<T, Vec<T>>) -> Self {
        Self { needs, done: HashSet::new(), order: Vec::new() }
    }

    /// Everybody on the way from somebody to himself, if one gets there from `start`.
    ///
    /// It keeps the way in a list of its own and does not call itself, so no way is too long.
    pub fn find(&mut self, start: T) -> Option<Vec<T>> {
        let needs = self.needs;
        let of = |id: T| needs.get(&id).map(Vec::as_slice).unwrap_or_default().iter();
        let mut found = None;
        let mut way =
            if self.done.contains(&start) { Vec::new() } else { vec![(start, of(start))] };
        while let Some((id, open)) = way.last_mut() {
            let Some(&next) = open.next() else {
                self.done.insert(*id);
                self.order.push(*id);
                way.pop();
                continue;
            };
            if self.done.contains(&next) {
                continue;
            }
            match way.iter().position(|(own, _)| *own == next) {
                Some(at) => {
                    let circle = way.iter().skip(at).map(|(own, _)| *own).collect();
                    found.get_or_insert(circle);
                }
                None => way.push((next, of(next))),
            }
        }
        found
    }
}
