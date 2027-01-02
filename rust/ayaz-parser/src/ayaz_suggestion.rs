use ayaz_lexer::{AyazAlphabet, AyazMessage, ayaz_phrase};

/// Finds the word that somebody meant who made a slip of the pen.
pub struct AyazSuggestion;

impl AyazSuggestion {
    /// ` Did you mean 'type'?` for `tpye`, when a known word is close enough. Otherwise nothing: a
    /// bad guess is worse than none.
    ///
    /// ```
    /// use ayaz_parser::AyazSuggestion;
    ///
    /// let near = |word: &str| AyazSuggestion::near(word, ["open", "close"]);
    /// assert_eq!(near("opne").to_string(), " Did you mean 'open'?");
    /// assert_eq!(near("opeen").to_string(), " Did you mean 'open'?");
    /// assert_eq!(near("colse").to_string(), " Did you mean 'close'?");
    /// assert!(near("nepo").is_empty());
    /// assert!(near("").is_empty());
    /// ```
    pub fn near<'a>(word: &str, known: impl IntoIterator<Item = &'a str>) -> AyazMessage {
        let most = (word.chars().count() / 3).max(1);
        let far = known.into_iter().map(|other| (Self::distance(word, other), other));
        match far.min_by_key(|&(distance, _)| distance) {
            Some((distance, best)) if distance <= most => {
                ayaz_phrase!(" Did you mean '{best}'?"; best)
            }
            _ => AyazMessage::default(),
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
    /// Two neighbours that have changed places are one slip and not two: it is the commonest.
    fn distance(from: &str, to: &str) -> usize {
        let to: Vec<char> = to.chars().collect();
        // The row above, the one above that, and the letter that belongs to the row above.
        let (mut above, mut higher) = ((0..=to.len()).collect::<Vec<_>>(), Vec::new());
        let mut before = None;
        let cell = |row: &[usize], at| row.get(at).copied().unwrap_or(usize::MAX - 1);
        for (count, letter) in from.chars().enumerate() {
            let mut row = vec![count + 1];
            let mut last = None;
            for (at, &other) in to.iter().enumerate() {
                let changed = cell(&above, at) + usize::from(letter != other);
                let mut best = changed.min(cell(&above, at + 1) + 1).min(cell(&row, at) + 1);
                if before == Some(other) && last == Some(letter) {
                    best = best.min(cell(&higher, at.saturating_sub(1)) + 1);
                }
                row.push(best);
                last = Some(other);
            }
            higher = std::mem::replace(&mut above, row);
            before = Some(letter);
        }
        above.last().copied().unwrap_or_default()
    }
}
