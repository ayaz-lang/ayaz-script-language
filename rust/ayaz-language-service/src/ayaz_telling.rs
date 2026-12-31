use crate::{AyazLanguageService, AyazMeaning, AyazMeaningId, AyazMeaningKind, AyazMeant};
use ayaz_lexer::AyazKeyword;

/// What an editor shows when somebody points at a word.
impl AyazLanguageService {
    /// The lines of its declaration as they stand on the page, and the comments right above them.
    /// Of a script only that is shown which one has to know from outside.
    pub fn tell(&self, id: AyazMeaningId) -> (String, String) {
        let Some(meaning) = self.meaning(id) else { return Default::default() };
        let texts = self.lines(&meaning.place.file);
        let Some((above, [head, below @ ..])) = texts.split_at_checked(meaning.place.line - 1)
        else {
            return Default::default();
        };
        let notes = above.iter().rev().map(|line| line.trim());
        let notes = notes.take_while(|line| line.starts_with('#'));
        let mut notes: Vec<_> = notes.map(|line| line.trim_matches('#').trim()).collect();
        notes.reverse();
        let mut code = vec![Self::without_comment(head).trim().to_string()];
        match meaning.kind {
            AyazMeaningKind::Script => code.extend(self.fields_below(below)),
            // A calculation stands in its line, and a query below it.
            AyazMeaningKind::Measure if self.has_block(meaning) => {
                let end = self.vocabulary.spelling_of(AyazKeyword::End);
                let count = below.iter().take_while(|line| !line.starts_with(end)).count();
                code.extend(below.iter().take(count + 1).map(|line| line.trim_end().to_string()));
            }
            _ => {}
        }
        self.put_inside(meaning, &mut code);
        (code.join("\n"), notes.join("\n"))
    }

    /// A line without what is only for people.
    pub(crate) fn without_comment(line: &str) -> &str {
        let mut is_text = false;
        for (at, sign) in line.char_indices() {
            is_text ^= sign == '"';
            if sign == '#' && !is_text {
                return line.split_at_checked(at).map_or(line, |(front, _)| front.trim_end());
            }
        }
        line
    }

    /// Whether nothing stands behind the name of a measure. Then it goes on below it.
    fn has_block(&self, meaning: &AyazMeaning) -> bool {
        let line = Self::without_comment(&meaning.place.text);
        line.trim_end().ends_with(&meaning.name)
    }

    /// What a script is for, what it takes and what it hands on.
    fn fields_below(&self, below: &[String]) -> Vec<String> {
        let is_shown = |word: &str| {
            let shown = [AyazKeyword::Intent, AyazKeyword::Input, AyazKeyword::Output];
            self.vocabulary.keyword_of(word).is_some_and(|own| shown.contains(&own))
        };
        let end = self.vocabulary.spelling_of(AyazKeyword::End);
        let (mut section, mut code) = (String::new(), Vec::new());
        let is_inside = |line: &&String| line.trim().is_empty() || line.starts_with(' ');
        for line in below.iter().take_while(is_inside) {
            let line = Self::without_comment(line).trim_end();
            let step = line.len() - line.trim_start().len();
            let first = line.split_whitespace().next().unwrap_or_default();
            if step <= 3 && !first.is_empty() && first != end {
                section = line.trim().to_string();
            }
            if is_shown(&section) {
                code.push(line.to_string());
            }
        }
        code
    }

    /// Puts in front to whom it belongs, and behind it what it tells.
    fn put_inside(&self, meaning: &AyazMeaning, code: &mut Vec<String>) {
        let word = |keyword| self.vocabulary.spelling_of(keyword);
        let owner = match meaning.meant {
            AyazMeant::Offer(offer) | AyazMeant::Told(offer) => {
                let owner = self.model.offer(offer).and_then(|own| self.model.symbol(own.owner));
                let own = owner.and_then(|own| own.declaration.as_type());
                let is_trait = own.is_some_and(|own| own.is_trait);
                if is_trait { AyazKeyword::Trait } else { AyazKeyword::Type }
            }
            AyazMeant::Start(_) => AyazKeyword::Script,
            AyazMeant::Local(_) if meaning.kind == AyazMeaningKind::Field => AyazKeyword::Script,
            _ => return,
        };
        code.iter_mut().for_each(|line| line.insert_str(0, "   "));
        code.insert(0, format!("{} {}", word(owner), meaning.inside));
        match meaning.meant {
            AyazMeant::Told(offer) => {
                code.iter_mut().skip(1).for_each(|line| line.insert_str(0, "   "));
                let place = self.model.offer(offer).map(|own| &own.name.place);
                let line = place.and_then(|own| self.lines(&own.file).get(own.line - 1));
                if let Some(line) = line {
                    code.insert(1, format!("   {}", Self::without_comment(line).trim()));
                }
            }
            AyazMeant::Offer(offer) => {
                let tells = self.model.offer(offer).map(|own| own.tells.as_slice());
                let event = word(AyazKeyword::Event);
                let tells = tells.unwrap_or_default().iter();
                code.extend(tells.map(|tell| format!("      {event} {tell}")));
            }
            _ => {}
        }
    }

    /// The whole address of what others can use, such as `@castle.server.@town.Door.open`. What
    /// lives only inside of a script has none, and neither has what stands in `main.ayaz`.
    pub fn address_of(&self, id: AyazMeaningId) -> Option<String> {
        let meaning = self.meaning(id)?;
        let is_for_others = !matches!(meaning.meant, AyazMeant::Local(_) | AyazMeant::Start(_));
        if meaning.package.is_empty() || !is_for_others {
            return None;
        }
        let parts = [&meaning.package, &meaning.inside, &meaning.name];
        let parts: Vec<_> = parts.into_iter().map(String::as_str).collect();
        Some(parts.into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join("."))
    }
}
