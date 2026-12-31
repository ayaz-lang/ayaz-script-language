use ayaz_lexer::AyazAlphabet;

/// Finds the word that somebody meant who made a slip of the pen.
pub struct AyazSuggestion;

impl AyazSuggestion {
    /// ` Did you mean 'type'?` for `tpye`, when a known word is close enough. Otherwise nothing: a
    /// bad guess is worse than none.
    pub fn near<'a>(word: &str, known: impl IntoIterator<Item = &'a str>) -> String {
        let most = (word.chars().count() / 3).max(1);
        let far = known.into_iter().map(|other| (Self::distance(word, other), other));
        match far.min_by_key(|&(distance, _)| distance) {
            Some((distance, best)) if distance <= most => format!(" Did you mean '{best}'?"),
            _ => String::new(),
        }
    }

    /// `RingTheBell` as a name for one of them: `ring_the_bell`.
    pub fn small(name: &str) -> String {
        let mut all = String::new();
        for letter in name.chars() {
            if AyazAlphabet::is_big(letter) && !all.is_empty() {
                all.push('_');
            }
            all.extend(letter.to_lowercase());
        }
        all
    }

    /// How many letters one has to put in, take out or change to get from one word to the other.
    fn distance(from: &str, to: &str) -> usize {
        let mut row: Vec<usize> = (0..=to.chars().count()).collect();
        for (count, letter) in from.chars().enumerate() {
            let (mut corner, mut left) = (count, count + 1);
            for (cell, other) in row.iter_mut().skip(1).zip(to.chars()) {
                let above = *cell;
                *cell = (above.min(left) + 1).min(corner + usize::from(letter != other));
                (corner, left) = (above, *cell);
            }
            if let Some(first) = row.first_mut() {
                *first = count + 1;
            }
        }
        row.last().copied().unwrap_or_default()
    }
}
