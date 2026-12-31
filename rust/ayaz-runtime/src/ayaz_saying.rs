use crate::ayaz_home::AyazSort;
use crate::{AyazRefusal, AyazRuntime, AyazThing};
use ayaz_analyzer::{AyazOfferId, AyazOfferKind, AyazSymbolId};
use ayaz_lexer::{AyazBasic, AyazKeyword, AyazNumber};
use ayaz_parser::AyazSuggestion;
use std::sync::Arc;

/// A line that a person has written, cut into its parts.
struct AyazLineSaid<'a> {
    /// Whether a `not` stands in front.
    is_so: bool,
    /// What is said: `horse.hunger()`.
    text: &'a str,
    /// The number behind it, as it was written.
    number: Option<&'a str>,
}

/// A line that means something.
struct AyazUnderstood {
    /// Whether it is so, or not.
    is_so: bool,
    /// What is said, with whole addresses.
    text: String,
    /// The number behind it.
    number: Option<AyazNumber>,
}

/// Hears what a person writes, where a program would use `AyazHome`.
impl AyazRuntime {
    /// Takes what somebody writes by hand: `gate.knocked` for something that happens,
    /// `door.is_open()` for a yes and `not door.is_open()` for a no, and `horse.hunger() 30` for a
    /// number, or for a time in seconds.
    ///
    /// He may say short names from wherever they are, as long as there is only one. A program shall
    /// not: a second one may come tomorrow, and nobody sits there who could be asked.
    pub fn say(&mut self, line: &str) -> Result<(), AyazRefusal> {
        let (said, sort) = self.understand(line).map_err(|why| self.two_in_one(line, why))?;
        self.speak(|runtime| {
            let mut home = runtime.at("");
            match (sort, said.number) {
                (AyazSort::Event, _) => home.fire(&said.text),
                (_, Some(number)) => home.set_number(&said.text, number),
                (_, None) => home.set(&said.text, said.is_so),
            }
        })
    }

    /// Whether a script went on or something was said since this was asked last. Then it is worth
    /// to look at `asks` again.
    pub fn has_moved(&mut self) -> bool {
        std::mem::take(&mut self.has_moved)
    }

    /// Finds out what a line means, and says nothing yet.
    fn understand(&mut self, line: &str) -> Result<(AyazUnderstood, AyazSort), AyazRefusal> {
        let not = self.vocabulary.spelling_of(AyazKeyword::Not).to_string();
        let said = Self::cut_said(line, &not);
        let (text, short) = self.with_addresses(said.text)?;
        // He has said it shortly, so he is answered shortly.
        self.sort_of(&said, text, &not).map_err(|AyazRefusal(why)| {
            let why = short.iter().fold(why, |why, (short, whole)| why.replace(whole, short));
            AyazRefusal(why)
        })
    }

    /// Whoever puts one line behind the other without a new line between them is shown both.
    fn two_in_one(&mut self, line: &str, why: AyazRefusal) -> AyazRefusal {
        let places: Vec<_> = line.char_indices().map(|(at, _)| at).skip(1).collect();
        // The first half is taken as long as it can be, so no digit of a number gets lost.
        for at in places.into_iter().rev() {
            let Some((first, second)) = line.split_at_checked(at) else { continue };
            if self.understand(first).is_ok() && self.understand(second).is_ok() {
                return AyazRefusal(format!(
                    "Two lines stand here in one. Write each on its own:\n   {}\n   {}",
                    first.trim(),
                    second.trim()
                ));
            }
        }
        why
    }

    /// Cuts a line into its parts.
    fn cut_said<'a>(line: &'a str, not: &str) -> AyazLineSaid<'a> {
        let line = line.trim();
        let rest = line.strip_prefix(not).filter(|rest| rest.starts_with(' '));
        let (is_so, text) = (rest.is_none(), rest.unwrap_or(line).trim());
        let (text, number) = match text.rfind(')').and_then(|at| text.split_at_checked(at + 1)) {
            Some((text, number)) => (text, Some(number.trim()).filter(|own| !own.is_empty())),
            None => (text, None),
        };
        AyazLineSaid { is_so, text, number }
    }

    /// Puts whole addresses in the place of the short names. Also comes back which.
    fn with_addresses(&self, text: &str) -> Result<(String, Vec<(String, String)>), AyazRefusal> {
        let (front, about) = text.split_once('(').unwrap_or((text, ""));
        let Some((owner, name)) = front.rsplit_once('.') else {
            return Err(crate::AyazHome::not_written(text));
        };
        let mut short = Vec::new();
        let mut whole = |name: &str| -> Result<String, AyazRefusal> {
            let address = self.address_of(name)?;
            if address != name {
                short.push((name.to_string(), address.clone()));
            }
            Ok(address)
        };
        let owner = whole(owner.trim())?;
        let name = name.trim();
        if !text.contains('(') {
            return Ok((format!("{owner}.{name}"), short));
        }
        let about = about.trim_end_matches(')').split(',').map(str::trim);
        let about = about.filter(|own| !own.is_empty()).map(whole);
        let about = about.collect::<Result<Vec<_>, _>>()?.join(", ");
        Ok((format!("{owner}.{name}({about})"), short))
    }

    /// The whole address of somebody. Whoever has none, because he came while everything runs, is
    /// called by his name.
    fn address_of(&self, name: &str) -> Result<String, AyazRefusal> {
        let all = self.model.meant_by(name);
        let addresses = all.iter().filter_map(|id| self.model.symbol(*id));
        let addresses: Vec<_> = addresses.map(|own| own.address()).collect();
        match addresses.as_slice() {
            [address] => Ok(address.clone()),
            [] if self.kind_named(name).is_some() => Ok(name.to_string()),
            [] => {
                let things = self.model.symbols().filter(|(id, _)| self.kind_at(*id).is_some());
                let near =
                    AyazSuggestion::near(name, things.map(|(_, own)| own.name().text.as_str()));
                Err(AyazRefusal(format!("Nobody knows '{name}'.{near}")))
            }
            all => Err(AyazRefusal(format!(
                "There are {} of '{name}': {}. Say which one.",
                all.len(),
                all.join(", ")
            ))),
        }
    }

    /// The type of a thing that came while everything runs.
    fn kind_named(&self, name: &str) -> Option<AyazSymbolId> {
        self.memory.kind_of(&self.model, &AyazThing::Named(Arc::from(name)))
    }

    /// The type of a thing that is written with a `def`.
    fn kind_at(&self, id: AyazSymbolId) -> Option<AyazSymbolId> {
        let own = self.model.symbol(id)?;
        own.declaration.as_definition().and(own.own.kind)
    }

    /// Whether it happens, is asked, or is a number, now that everybody is known.
    fn sort_of(
        &mut self,
        said: &AyazLineSaid,
        text: String,
        not: &str,
    ) -> Result<(AyazUnderstood, AyazSort), AyazRefusal> {
        let front = text.split_once('(').map_or(text.as_str(), |(front, _)| front);
        let (owner, name) = front.rsplit_once('.').unwrap_or((front, ""));
        let symbol = self.model.at(owner);
        let kind = symbol
            .map_or_else(|| self.kind_named(owner), |id| Some(self.kind_at(id).unwrap_or(id)));
        let kind = kind.ok_or_else(|| AyazRefusal(format!("Nobody knows '{owner}'.")))?;
        let offer = self.model.offer_of(kind, name);
        let function = format!("{}.{name}", self.model.name_of(kind));
        let home = self.at("");
        let sort = [AyazSort::Event, AyazSort::Question, AyazSort::Number].into_iter();
        let sort = offer.and_then(|id| sort.into_iter().find(|sort| home.fits(id, *sort)));
        let Some(sort) = sort else { return Err(self.cannot_be_said(kind, name, offer)) };
        let refuse = |why: String| Err(AyazRefusal(why));
        let is_one = |own: &&str| own.contains(|sign: char| sign.is_ascii_digit());
        let number = said.number.filter(is_one).and_then(AyazNumber::parse);
        match (sort, said.number) {
            (AyazSort::Event, _) if !said.is_so => {
                return refuse("What has happened cannot be taken back.".to_string());
            }
            (AyazSort::Number, Some(own)) if said.is_so && number.is_none() => {
                return refuse(format!("'{own}' is no number."));
            }
            (AyazSort::Number, own) if own.is_none() || !said.is_so => {
                return refuse(format!("'{function}' is a number, and it stands behind: {text} 5"));
            }
            (AyazSort::Question, Some(_)) => {
                return refuse(format!(
                    "'{function}' is answered with yes or no: {text}, or {not} {text}"
                ));
            }
            _ => {}
        }
        home.read(&text, sort)?;
        Ok((AyazUnderstood { is_so: said.is_so, text, number }, sort))
    }

    /// The type has nothing of this name that one could say.
    fn cannot_be_said(
        &self,
        kind: AyazSymbolId,
        name: &str,
        offer: Option<AyazOfferId>,
    ) -> AyazRefusal {
        let own = self.model.name_of(kind);
        match offer.and_then(|id| self.model.offer(id)).map(|own| own.kind) {
            Some(AyazOfferKind::Order) => {
                return AyazRefusal(format!("'{own}.{name}' is what a script tells you to do."));
            }
            Some(AyazOfferKind::Many(_)) => {
                return AyazRefusal(format!("Who is there in '{own}.{name}' cannot be said here."));
            }
            _ => {}
        }
        let line = self.model.line_of(kind).into_iter();
        let known: Vec<_> = line.flat_map(|up| self.model.offers_of(up)).collect();
        let can_be_said = |id: &AyazOfferId| {
            let basic: Option<AyazBasic> = self.model.basic_of(*id);
            basic.is_some() || self.model.is_event(*id) && !self.model.whens.contains_key(id)
        };
        let known = known.iter().filter(|(_, id)| can_be_said(id));
        let near = AyazSuggestion::near(name, known.map(|(own, _)| own.as_str()));
        AyazRefusal(format!("{own} has no event or question '{name}'.{near}"))
    }
}
