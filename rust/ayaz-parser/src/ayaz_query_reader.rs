use crate::ayaz_condition_reader::AyazConditionReader;
use crate::ayaz_sentence::AyazSentence;
use crate::ayaz_suggestion::AyazSuggestion;
use crate::{
    AyazBlock, AyazCall, AyazChosen, AyazCondition, AyazConditionPlace, AyazName, AyazOrder,
    AyazQuery, AyazSource,
};
use ayaz_lexer::{
    AyazBasic, AyazError, AyazKeyword, AyazLine, AyazMath, AyazMessage, AyazPlace, AyazToken,
    AyazTokenKind, AyazVocabulary, ayaz_message, ayaz_phrase,
};

/// How the numbers are put in order, and how many of them count at most.
type AyazOrderAndLimit = (Option<(AyazOrder, AyazPlace)>, Option<u32>);

/// Reads the lines of a query, one part after the other. They always stand in the same order, so
/// whoever has read one query can read them all.
pub struct AyazQueryReader<'a> {
    /// How the words of the language are written here.
    vocabulary: &'a AyazVocabulary,
    /// The lines that are not read yet.
    lines: std::iter::Peekable<std::slice::Iter<'a, AyazBlock>>,
    /// The end of the line that was read last. There it is said that something is missing.
    last: &'a AyazToken,
}

impl<'a> AyazQueryReader<'a> {
    /// The most numbers that a `limit` may say.
    const MOST: u32 = 1_000_000;

    /// Takes the whole measure.
    pub fn new(block: &'a AyazBlock, vocabulary: &'a AyazVocabulary) -> Self {
        Self { vocabulary, lines: block.inside.iter().peekable(), last: &block.line.end }
    }

    /// All the parts of a query that says one thing about many, and nothing behind them.
    pub fn read(mut self) -> Result<AyazQuery, AyazError> {
        let (subject, source, _) = self.read_head()?;
        let filter = self.read_filter()?.map(|(filter, _)| filter);
        let (order, limit) = self.read_order_and_limit(&subject)?;
        let what = self.read_do(&subject)?;
        self.check_end()?;
        Ok(AyazQuery { subject, source, filter, order, limit, what })
    }

    /// The same for a query that gives the things themselves. It has no `do`, and it puts them in
    /// order by a number of theirs.
    pub fn read_choice(mut self) -> Result<AyazChosen, AyazError> {
        let (subject, source, place) = self.read_head()?;
        let AyazSource::Things(source) = source else {
            let measure = self.vocabulary.spelling_of(AyazKeyword::Measure);
            let number = self.vocabulary.spelling_of(AyazBasic::Number);
            return Err(place.error(
                ayaz_message!(4049; "This gives things, and these are numbers. \
                What is said about them all is a number again: {measure} {number} ..."; measure,
                number),
            ));
        };
        let filter = self.read_filter()?;
        let order = self.read_order_by(&subject)?;
        let limit = self.part(AyazKeyword::Limit)?.map(Self::read_limit).transpose()?;
        if let Some(more) = self.lines.peek().filter(|next| next.is(AyazKeyword::Do)) {
            let [calculate, many] =
                [AyazKeyword::Do, AyazKeyword::Many].map(|word| self.vocabulary.spelling_of(word));
            return Err(more.line.first().place.error(
                ayaz_message!(4050; "This gives the things \
                themselves, so there is no '{calculate}'. Leave it out, or leave out '{many}' \
                above and say which number it is."; calculate, many),
            ));
        }
        self.check_end()?;
        Ok(AyazChosen { subject, source, filter, order, limit })
    }

    /// `select` and `from`, and where the second begins.
    fn read_head(&mut self) -> Result<(AyazName, AyazSource, &'a AyazPlace), AyazError> {
        let mut line = self.expect(AyazKeyword::Select)?;
        let subject = line.small_name("the name for each of them, such as x")?;
        line.close()?;
        let mut line = self.expect(AyazKeyword::From)?;
        let place = &line.now().place;
        let source = AyazSource::read(&mut line)?;
        line.close()?;
        Ok((subject, source, place))
    }

    /// Which of them count, if somebody says it, and where that stands.
    fn read_filter(&mut self) -> Result<Option<(AyazCondition, AyazPlace)>, AyazError> {
        let Some(mut line) = self.part(AyazKeyword::Where)? else { return Ok(None) };
        let place = line.now().place.clone();
        let condition = AyazConditionReader::new(&mut line, AyazConditionPlace::Query).read()?;
        line.close()?;
        Ok(Some((condition, place)))
    }

    /// Nothing stands behind the last part.
    fn check_end(&mut self) -> Result<(), AyazError> {
        let Some(more) = self.lines.next() else { return Ok(()) };
        Err(more.line.first().place.error(ayaz_message!(4051; "Nothing more stands in this \
            {measure}. {order}"; measure = self.vocabulary.spelling_of(AyazKeyword::Measure),
            order => self.the_order())))
    }

    /// `order wolf.health() descend`: a number that each of them has.
    fn read_order_by(
        &mut self,
        subject: &AyazName,
    ) -> Result<Option<(AyazOrder, AyazCall)>, AyazError> {
        let Some(mut line) = self.part(AyazKeyword::Order)? else { return Ok(None) };
        if !line.now().is_word() || !line.next().is_sign(".") {
            return Err(line.error(ayaz_message!(4052; "By which number of theirs? Ask each of \
                them, such as {order} {subject}.health().";
                order = self.vocabulary.spelling_of(AyazKeyword::Order), subject)));
        }
        let call = AyazCall::read(&mut line)?;
        let is_down = line.accept_keyword(AyazKeyword::Descend);
        line.close()?;
        Ok(Some((if is_down { AyazOrder::Down } else { AyazOrder::Up }, call)))
    }

    /// The next line, if it begins with this word. The sentence stands behind the word then.
    fn part(&mut self, keyword: AyazKeyword) -> Result<Option<AyazSentence<'a>>, AyazError> {
        let Some(block) = self.lines.next_if(|next| next.is(keyword)) else { return Ok(None) };
        self.last = &block.line.end;
        let mut sentence = AyazSentence::new(&block.line, self.vocabulary);
        sentence.stands_at(1)?;
        sentence.step();
        Ok(Some(sentence))
    }

    /// The next line, and it has to begin with this word.
    fn expect(&mut self, keyword: AyazKeyword) -> Result<AyazSentence<'a>, AyazError> {
        if let Some(sentence) = self.part(keyword)? {
            return Ok(sentence);
        }
        let place = self.lines.peek().map_or(self.last, |next| next.line.first());
        Err(place.place.error(ayaz_message!(4053; "The query needs a '{word}' here. {order}";
            word = self.vocabulary.spelling_of(keyword), order => self.the_order())))
    }

    /// How the parts follow each other, for whoever has mixed them up.
    fn the_order(&self) -> AyazMessage {
        use AyazKeyword::*;
        let parts = [Select, From, Where, Order, Limit, Do];
        let parts = parts.map(|keyword| self.vocabulary.spelling_of(keyword));
        ayaz_phrase!("The order is {name}."; name = parts.join(", "))
    }

    /// The name that stands for each of them, where nothing else may stand.
    fn expect_subject(line: &mut AyazSentence, subject: &AyazName) -> Result<(), AyazError> {
        if line.now().is_word_of(&subject.text) {
            line.step();
            return Ok(());
        }
        Err(line.error(ayaz_message!(4054; "'{subject}' stands here, not {found}."; subject,
            found => line.describe())))
    }

    /// `order x descend` and `limit 3`. The first makes no difference without the second.
    fn read_order_and_limit(&mut self, subject: &AyazName) -> Result<AyazOrderAndLimit, AyazError> {
        let first = self.lines.peek().map(|next| next.line.first());
        let mut order = None;
        if let Some(mut line) = self.part(AyazKeyword::Order)? {
            Self::expect_subject(&mut line, subject)?;
            let is_down = line.accept_keyword(AyazKeyword::Descend);
            let how = if is_down { AyazOrder::Down } else { AyazOrder::Up };
            order = first.map(|first| (how, first.place.clone()));
            line.close()?;
        }
        if let Some(line) = self.part(AyazKeyword::Limit)? {
            return Ok((order, Some(Self::read_limit(line)?)));
        }
        let (Some(first), Some(_)) = (first, &order) else { return Ok((None, None)) };
        let [order, limit] = [AyazKeyword::Order, AyazKeyword::Limit]
            .map(|keyword| self.vocabulary.spelling_of(keyword));
        Err(first.place.error(ayaz_message!(4055; "Without '{limit}' the order changes nothing. \
            Say how many with '{limit}', or leave '{order}' out."; limit, order)))
    }

    /// How many at most. Nobody takes half a thing.
    fn read_limit(mut line: AyazSentence) -> Result<u32, AyazError> {
        let whole = match line.now().kind {
            AyazTokenKind::Number(number) => number.to_whole(),
            _ => None,
        };
        let Some(whole) = whole.filter(|whole| (1..=Self::MOST).contains(whole)) else {
            return Err(
                line.error(ayaz_message!(4056; "How many at most: a whole number from 1 on."))
            );
        };
        line.step();
        line.close()?;
        Ok(whole)
    }

    /// The last line: `do count(x)`.
    fn read_do(&mut self, subject: &AyazName) -> Result<(AyazMath, AyazPlace), AyazError> {
        let mut line = self.expect(AyazKeyword::Do)?;
        let name = line.name(ayaz_phrase!("the name of a [fun:function]"))?;
        let math = self.vocabulary.math_of(&name.text);
        let Some(what) = math.filter(|math| AyazMath::OF_MANY.contains(math)) else {
            let known = AyazMath::OF_MANY.map(|math| self.vocabulary.spelling_of(math));
            return Err(name.place.error(
                ayaz_message!(4057; "A query ends with {ways}, not with \
                '{name}'.{near}"; ways = known.join(", "), name,
                near => AyazSuggestion::near(&name.text, known)),
            ));
        };
        line.expect_sign("(")?;
        Self::expect_subject(&mut line, subject)?;
        line.expect_sign(")")?;
        line.close()?;
        Ok((what, name.place))
    }

    /// Whether nothing stands inside, or something else than the first part of a query.
    pub fn check_begin(&mut self, line: &AyazLine) -> Result<(), AyazError> {
        let [measure, select, from] =
            [AyazKeyword::Measure, AyazKeyword::Select, AyazKeyword::From]
                .map(|keyword| self.vocabulary.spelling_of(keyword));
        let Some(first) = self.lines.peek() else {
            return Err(AyazSentence::new(line, self.vocabulary).nothing_below(measure));
        };
        let sentence = AyazSentence::new(&first.line, self.vocabulary);
        sentence.stands_at(1)?;
        if first.is(AyazKeyword::Select) {
            return Ok(());
        }
        let words: Vec<_> = line.tokens.iter().map(|token| token.text.as_str()).collect();
        Err(sentence.error(ayaz_message!(4058; "A query starts with '{select}'. A calculation \
            stands in one line: {front} {from} a + b."; select, front = words.join(" "), from)))
    }
}
