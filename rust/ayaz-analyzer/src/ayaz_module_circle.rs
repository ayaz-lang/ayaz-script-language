use ayaz_lexer::{AyazError, AyazPlace, ayaz_message};
use ayaz_parser::{AyazAddress, AyazPage};
use std::collections::{HashMap, HashSet};

/// Two modules never need each other; then they would be one.
///
/// To find a circle, one takes away every module that needs nobody. Then others need nobody any
/// more, and they go too. Whoever is left over at the end stands in a circle, or needs somebody who
/// does.
pub struct AyazModuleCircle<'a> {
    /// Who needs whom, and the `use` that says so, in the order of the pages.
    needs: Vec<(AyazAddress, AyazAddress, &'a AyazPlace)>,
}

impl<'a> AyazModuleCircle<'a> {
    /// The first `use` that belongs to a circle, as a mistake.
    pub fn find(pages: &[&'a AyazPage]) -> Option<AyazError> {
        let module = |address: &AyazAddress| AyazAddress { folders: Vec::new(), ..address.clone() };
        let pages = pages.iter().filter_map(|page| Some((module(page.address.as_ref()?), page)));
        let needs = pages.flat_map(|(from, page)| {
            page.uses.iter().map(move |wish| (from.clone(), module(&wish.address), &wish.place))
        });
        let own = Self { needs: needs.filter(|(from, to, _)| from != to).collect() };
        let left = own.left_over();
        let is_left = |(from, to, _): &&(AyazAddress, AyazAddress, &AyazPlace)| {
            left.get(from).is_some_and(|all| all.contains(to))
        };
        // Many pages may have the same need. One look at it is enough.
        let mut seen = HashSet::new();
        let mut open =
            own.needs.iter().filter(is_left).filter(|need| seen.insert((&need.0, &need.1)));
        let (from, to, place) = open.find(|(from, to, _)| Self::reaches(&left, to, from))?;
        Some(place.error(ayaz_message!(2048; "@{from} and @{to} need each other. One of the two \
            has to stand without the other."; from = from.module, to = to.module)))
    }

    /// Whom everybody still needs, when all are gone who need nobody.
    fn left_over(&self) -> HashMap<&AyazAddress, HashSet<&AyazAddress>> {
        let mut needs: HashMap<&AyazAddress, HashSet<&AyazAddress>> = HashMap::new();
        let mut needed_by: HashMap<&AyazAddress, Vec<&AyazAddress>> = HashMap::new();
        for (from, to, _) in &self.needs {
            needs.entry(to).or_default();
            if needs.entry(from).or_default().insert(to) {
                needed_by.entry(to).or_default().push(from);
            }
        }
        let mut free: Vec<_> =
            needs.iter().filter(|(_, all)| all.is_empty()).map(|(&own, _)| own).collect();
        while let Some(gone) = free.pop() {
            needs.remove(gone);
            for from in needed_by.get(gone).into_iter().flatten() {
                if let Some(all) = needs.get_mut(from)
                    && all.remove(gone)
                    && all.is_empty()
                {
                    free.push(from);
                }
            }
        }
        needs
    }

    /// Whether one module needs another one, by way of whomever.
    fn reaches(
        needs: &HashMap<&AyazAddress, HashSet<&AyazAddress>>,
        from: &AyazAddress,
        to: &AyazAddress,
    ) -> bool {
        let (mut seen, mut open) = (HashSet::new(), vec![from]);
        while let Some(next) = open.pop() {
            if next == to {
                return true;
            }
            if seen.insert(next) {
                open.extend(needs.get(next).into_iter().flatten());
            }
        }
        false
    }
}
