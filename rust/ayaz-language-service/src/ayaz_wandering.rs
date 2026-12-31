use crate::ayaz_part::AyazPart;
use crate::{
    AyazLanguageService, AyazMeaning, AyazMeaningId, AyazMeaningKind, AyazMeant, AyazSpoken,
    AyazSpot,
};
use ayaz_analyzer::{AyazOfferId, AyazSymbolId, AyazValueType};
use ayaz_lexer::{AyazKeyword, AyazLine, AyazToken, AyazTokenKind, AyazUnit};

/// What was found out about a word: its sort, and what it stands for. Nothing, when it has none.
type AyazFound = Option<(AyazMeaningKind, Option<AyazMeaningId>)>;

/// Where one is on the way through a page.
struct AyazWay {
    /// The number of the page.
    page: usize,
    /// The script in which one is.
    part: Option<AyazSpot>,
    /// The name behind `select`, in a query.
    subject: Option<AyazMeaningId>,
    /// The type in which one is. Behind `when` it speaks of itself.
    owner: Option<AyazSymbolId>,
    /// The function of the last `await`, and how far to the right that stands: the `on` below it
    /// speaks of what it tells.
    awaited: Option<(AyazOfferId, usize)>,
    /// The name in front of the dot.
    last: Option<AyazMeaningId>,
    /// The words that were found.
    words: Vec<AyazSpoken>,
}

/// One word in its line.
#[derive(Clone, Copy)]
struct AyazStep<'a> {
    /// The line.
    line: &'a AyazLine,
    /// Which word of it.
    at: usize,
    /// The word.
    token: &'a AyazToken,
    /// Whether it stands between the parentheses of a `fun`, where types and new names are.
    is_inside: bool,
    /// Whether a type speaks of itself here.
    is_own: bool,
}

impl AyazStep<'_> {
    /// The word so many places further in front.
    fn before(&self, many: usize) -> Option<&AyazToken> {
        self.at.checked_sub(many).and_then(|at| self.line.tokens.get(at))
    }

    /// Whether this sign stands right behind it.
    fn is_followed_by(&self, sign: &str) -> bool {
        self.line.tokens.get(self.at + 1).is_some_and(|next| next.is_sign(sign))
    }

    /// Whether the line begins with this word.
    fn begins_with(&self, keyword: AyazKeyword) -> bool {
        self.line.first().is_keyword(keyword)
    }
}

/// Finds out what every word means.
impl AyazLanguageService {
    /// Goes through all the pages.
    pub(crate) fn wander(&mut self) {
        for file in self.pages.keys().cloned().collect::<Vec<_>>() {
            let page = self.pages.get(&file).and_then(|own| Some((own.number?, own.read.clone())));
            let Some((page, read)) = page else { continue };
            let words = self.wander_page(page, &read.lines);
            if let Some(page) = self.pages.get_mut(&file) {
                page.words = words;
            }
        }
    }

    /// Goes through one page.
    fn wander_page(&mut self, page: usize, lines: &[AyazLine]) -> Vec<AyazSpoken> {
        let (part, subject, owner, awaited, last) = (None, None, None, None, None);
        let mut way = AyazWay { page, part, subject, owner, awaited, last, words: Vec::new() };
        for (at, line) in lines.iter().enumerate() {
            if way.awaited.is_some_and(|(_, depth)| line.depth <= depth) {
                way.awaited = None;
            }
            if line.depth == 0 && !line.first().is_keyword(AyazKeyword::End) {
                self.enter(&mut way, lines, at);
            }
            self.wander_line(&mut way, line);
        }
        way.words
    }

    /// A new declaration begins.
    fn enter(&mut self, way: &mut AyazWay, lines: &[AyazLine], at: usize) {
        let Some(line) = lines.get(at) else { return };
        let spot = line.tokens.get(1).map(|name| Self::spot_of(&name.place));
        let first = line.first().keyword();
        way.part = spot.clone().filter(|spot| self.parts.contains_key(spot));
        way.subject = match first {
            Some(AyazKeyword::Measure) => self.subject_of(way.page, lines, at),
            _ => None,
        };
        let is_type = matches!(first, Some(AyazKeyword::Type | AyazKeyword::Trait));
        let known = spot.filter(|_| is_type).and_then(|spot| self.declared.get(&spot));
        way.owner = known.and_then(|id| match self.meaning(*id)?.meant {
            AyazMeant::Symbol(id) => Some(id),
            _ => None,
        });
    }

    /// Goes through one line.
    fn wander_line(&mut self, way: &mut AyazWay, line: &AyazLine) {
        way.last = None;
        let is_function = line.first().is_keyword(AyazKeyword::Function);
        let is_event = line.first().is_keyword(AyazKeyword::Event);
        let (mut offers, mut is_inside) = (is_function, false);
        for (at, token) in line.tokens.iter().enumerate() {
            is_inside |= token.is_sign("(");
            offers &= !token.is_keyword(AyazKeyword::When);
            if !token.is_word() {
                continue;
            }
            let is_own = is_event || is_function && !offers && line.depth == 1;
            let step = AyazStep { line, at, token, is_inside: offers && is_inside, is_own };
            if let Some((kind, meaning)) = self.wander_word(way, step) {
                way.words.push(AyazSpoken {
                    place: token.place.clone(),
                    length: token.text.encode_utf16().count(),
                    kind,
                    is_declaration: self.declared.contains_key(&Self::spot_of(&token.place)),
                    meaning,
                });
            }
        }
    }

    /// Finds the meaning of one word. Nothing comes back for a word that has none.
    fn wander_word(&mut self, way: &mut AyazWay, step: AyazStep) -> AyazFound {
        let AyazStep { line, token, .. } = step;
        if let Some(&here) = self.declared.get(&Self::spot_of(&token.place)) {
            way.last = Some(here);
            return self.spoken(here);
        }
        let is_address =
            step.begins_with(AyazKeyword::Use) || step.begins_with(AyazKeyword::Package);
        if step.before(1).is_some_and(|before| before.is_sign(".")) && !is_address {
            return self.wander_behind_dot(way, step);
        }
        let last = way.last.take();
        if token.keyword().is_some() {
            return None;
        }
        // `way_in: door` speaks of what the script is given that starts here.
        if step.is_followed_by(":") {
            return self.input_of(line, &token.text).and_then(|own| self.spoken(own));
        }
        if let Some(own) = self.own_or_told(way, step) {
            way.last = last;
            return self.spoken(own);
        }
        if self.vocabulary.basic_of(&token.text).is_some() {
            way.last = last;
            return Some((AyazMeaningKind::Basic, None));
        }
        self.wander_name(way, step, is_address)
    }

    /// The same for a word that somebody has chosen, and that nobody has explained yet.
    fn wander_name(&mut self, way: &mut AyazWay, step: AyazStep, is_address: bool) -> AyazFound {
        let AyazStep { line, token, .. } = step;
        let is_last = step.at + 1 == line.tokens.len();
        if step.begins_with(AyazKeyword::Package) || is_address && !is_last {
            return None;
        }
        if step.is_inside && step.before(1).is_some_and(AyazToken::is_word) {
            return self.parameter(way.page, step);
        }
        let counts = step.begins_with(AyazKeyword::Do) || step.begins_with(AyazKeyword::Measure);
        if counts && step.is_followed_by("(") && self.vocabulary.math_of(&token.text).is_some() {
            return Some((AyazMeaningKind::Math, None));
        }
        let part = way.part.as_ref().and_then(|spot| self.parts.get(spot));
        way.last = self.look((way.page, token.place.line), part, way.subject, &token.text);
        way.last.and_then(|own| self.spoken(own))
    }

    /// The word with its kind.
    fn spoken(&self, id: AyazMeaningId) -> AyazFound {
        self.meaning(id).map(|own| (own.kind, Some(id)))
    }

    /// `door.open`, `watch.awake`, or `3.second`.
    fn wander_behind_dot(&mut self, way: &mut AyazWay, step: AyazStep) -> AyazFound {
        let is_number =
            step.before(2).is_some_and(|own| matches!(own.kind, AyazTokenKind::Number(_)));
        let repeats = step.begins_with(AyazKeyword::Repeat) || step.begins_with(AyazKeyword::End);
        let is_turn = self.vocabulary.unit_of(&step.token.text) == Some(AyazUnit::Turn);
        if is_number || repeats && is_turn {
            return Some((AyazMeaningKind::Unit, None));
        }
        way.last = way.last.and_then(|owner| self.behind(owner, &step.token.text));
        let own = way.last?;
        if let (true, AyazMeant::Offer(offer)) =
            (step.begins_with(AyazKeyword::Await), &self.meaning(own)?.meant)
        {
            way.awaited = Some((*offer, step.line.depth));
        }
        self.spoken(own)
    }

    /// What the script that starts in this line is given under this name.
    fn input_of(&self, line: &AyazLine, name: &str) -> Option<AyazMeaningId> {
        let start = self.declared.get(&Self::spot_of(&line.tokens.get(2)?.place))?;
        let AyazMeant::Start(Some(script)) = self.meaning(*start)?.meant else { return None };
        AyazPart::find(&self.part_of(script)?.inputs, name)
    }

    /// What a type says of itself behind `when`, or what a function tells of that is awaited right
    /// above.
    fn own_or_told(&self, way: &AyazWay, step: AyazStep) -> Option<AyazMeaningId> {
        let name = &step.token.text;
        if step.is_own && step.is_followed_by("(") {
            let own = way.owner.and_then(|owner| self.model.offer_of(owner, name));
            if let Some(own) = own.and_then(|own| self.offers.get(&own)) {
                return Some(*own);
            }
        }
        let (offer, depth) = way.awaited?;
        let is_below = step.begins_with(AyazKeyword::On) && step.line.depth == depth + 1;
        self.tells.get(&(offer, name.clone())).copied().filter(|_| is_below)
    }

    /// `fun give(Door what)`: a name that is only for people.
    fn parameter(&mut self, page: usize, step: AyazStep) -> AyazFound {
        let kind = &step.before(1)?.text;
        let basic = self.vocabulary.basic_of(kind).map(AyazValueType::Basic);
        let kind = basic.or_else(|| self.type_at(page, kind).map(AyazValueType::Thing));
        let (sort, meant) = (AyazMeaningKind::Parameter, AyazMeant::Local(kind));
        let meaning: AyazMeaning = self.local(page, step.token, "", sort, meant);
        let id = self.add_meaning(meaning);
        self.spoken(id)
    }
}
