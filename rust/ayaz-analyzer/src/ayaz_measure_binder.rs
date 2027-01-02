use crate::{
    AyazBinder, AyazBoundCalculation, AyazBoundMeasure, AyazBoundName, AyazBoundQuery,
    AyazBoundSource, AyazBoundValue, AyazDeclaration, AyazValueType,
};
use ayaz_lexer::{
    AyazBasic, AyazError, AyazKeyword, AyazMath, AyazNumber, AyazPlace, ayaz_message,
};
use ayaz_parser::{
    AyazCalculation, AyazMeasure, AyazOperand, AyazOperation, AyazOrigin, AyazQuery, AyazRange,
    AyazSource,
};

/// Binds measures.
impl AyazBinder<'_> {
    /// The most numbers through which one query goes.
    const MOST: u32 = 100_000;

    /// Finds all names in a measure, and looks whether it gives what it says.
    pub fn bind_measure(&mut self, measure: &AyazMeasure) -> Result<AyazBoundMeasure, AyazError> {
        let (bound, basic) = match &measure.origin {
            AyazOrigin::Calculation(calculation) => {
                let (bound, basic) = self.bind_calculation(calculation)?;
                (AyazBoundMeasure::Calculation(bound), basic)
            }
            // The parser has told what is wrong with it.
            AyazOrigin::Unfinished => {
                return Err(measure.name.place.error(ayaz_message!(4083; "This is not finished.")));
            }
            AyazOrigin::Query(query) => {
                let bound = self.bind_query(query)?;
                let is_truth = bound.what == AyazMath::Exist;
                let basic = if is_truth { AyazBasic::Bool } else { AyazBasic::Number };
                (AyazBoundMeasure::Query(Box::new(bound)), basic)
            }
        };
        if basic == measure.kind {
            return Ok(bound);
        }
        let [gives, says] = [basic, measure.kind].map(|kind| self.vocabulary.spelling_of(kind));
        Err(measure.place.error(ayaz_message!(4087; "This gives a {gives}, not a {says}: \
            {measure} {gives} {name}"; gives, says, measure = self.word(AyazKeyword::Measure),
            name = measure.name)))
    }

    /// A calculation, and whether a number or a time comes out.
    fn bind_calculation(
        &mut self,
        calculation: &AyazCalculation,
    ) -> Result<(AyazBoundCalculation, AyazBasic), AyazError> {
        let (operation, parts) = match calculation {
            AyazCalculation::Name(name) => {
                let (bound, basic) = self.bind_value(name, None)?;
                return Ok((AyazBoundCalculation::Value(AyazBoundValue::Name(bound)), basic));
            }
            AyazCalculation::Call(call) => {
                let (bound, basic) = self.bind_answer(call)?;
                return Ok((AyazBoundCalculation::Value(bound), basic));
            }
            AyazCalculation::Join(operation, parts, _) => (*operation, parts),
        };
        let mut all = Vec::new();
        for part in parts {
            let (bound, basic) = self.bind_calculation(part)?;
            all.push((part, bound, basic));
        }
        let kind = all.first().map_or(AyazBasic::Number, |(_, _, basic)| *basic);
        for (part, _, basic) in &all {
            Self::check_part(part, *basic, kind)?;
        }
        if kind == AyazBasic::Time {
            let first = parts.first().unwrap_or(calculation);
            self.check_times(operation, first.place())?;
        }
        if operation.shares() {
            for (part, bound, _) in all.iter().skip(1) {
                self.check_share(part, bound)?;
            }
        }
        let all = all.into_iter().map(|(_, bound, _)| bound).collect();
        Ok((AyazBoundCalculation::Join(operation, all), kind))
    }

    /// Numbers go with numbers, and times with times.
    fn check_part(
        part: &AyazCalculation,
        basic: AyazBasic,
        kind: AyazBasic,
    ) -> Result<(), AyazError> {
        let what = match basic {
            AyazBasic::Text => "a text",
            AyazBasic::Bool => "true or false",
            _ if basic == kind => return Ok(()),
            _ => {
                return Err(part
                    .place()
                    .error(ayaz_message!(4088; "A number and a time do not go together.")));
            }
        };
        let name = match part {
            AyazCalculation::Name(name) => name.text.as_str(),
            _ => "it",
        };
        let message = ayaz_message!(4089; "'{name}' is {what}; a number or a time stands here.";
            name, what => what);
        Err(part.place().error(message))
    }

    /// Two hours and three hours are five hours. But nobody knows what two hours times three hours
    /// are.
    fn check_times(&self, operation: AyazOperation, place: &AyazPlace) -> Result<(), AyazError> {
        let sign = match operation {
            AyazOperation::Multiply => "*",
            AyazOperation::Divide => "/",
            _ => return Ok(()),
        };
        Err(place.error(ayaz_message!(4090; "'{sign}' takes numbers, not times."; sign)))
    }

    /// Nothing is divided by zero.
    fn check_share(
        &self,
        part: &AyazCalculation,
        bound: &AyazBoundCalculation,
    ) -> Result<(), AyazError> {
        match (part, bound) {
            (AyazCalculation::Name(name), AyazBoundCalculation::Value(value))
                if self.is_zero(value) =>
            {
                let message =
                    ayaz_message!(4091; "'{name}' is zero; nothing is divided by zero."; name);
                Err(name.place.error(message))
            }
            _ => Ok(()),
        }
    }

    /// A query: what it goes through, and what is asked of each.
    fn bind_query(&mut self, query: &AyazQuery) -> Result<AyazBoundQuery, AyazError> {
        let subject = &query.subject;
        self.check_subject(subject)?;
        let (source, kind) = match &query.source {
            AyazSource::Things(call) => {
                let (bound, kind) = self.bind_many(call)?;
                (AyazBoundSource::Things(bound), AyazValueType::Thing(kind))
            }
            AyazSource::Range(range) => {
                (self.bind_range(range)?, AyazValueType::Basic(AyazBasic::Number))
            }
        };
        self.subject = Some((subject.text.clone(), kind));
        let filter = query.filter.as_ref().map(|filter| self.bind_condition(filter));
        self.subject = None;
        let filter = filter.transpose()?;
        if let AyazValueType::Thing(id) = kind {
            self.check_things(query, self.model.name_of(id))?;
        }
        let order = query.order.as_ref().map(|(order, _)| *order);
        Ok(AyazBoundQuery { source, filter, order, limit: query.limit, what: query.what.0 })
    }

    /// Things are no numbers. One can only count them.
    fn check_things(&self, query: &AyazQuery, kind: &str) -> Result<(), AyazError> {
        if let Some((_, place)) = &query.order {
            return Err(place.error(ayaz_message!(4092; "A {kind} has no size to go by; only \
                numbers can be put in order."; kind)));
        }
        let (what, place) = &query.what;
        if matches!(what, AyazMath::Count | AyazMath::Exist) {
            return Ok(());
        }
        let [count, exist] =
            [AyazMath::Count, AyazMath::Exist].map(|math| self.vocabulary.spelling_of(math));
        Err(place.error(ayaz_message!(4093; "A {kind} is not a number; only {count} and {exist} \
            work here."; kind, count, exist)))
    }

    /// `1 to 10 step 2`
    fn bind_range(&mut self, range: &AyazRange) -> Result<AyazBoundSource, AyazError> {
        if let AyazOperand::Name(name) = &range.from
            && let Some(AyazDeclaration::Type(_)) = self.declaration(&name.text)
        {
            return Err(name
                .place
                .error(ayaz_message!(4094; "'{name}' is a type and does not say \
                which ones. Ask who has them, such as sand_gate.guard()."; name)));
        }
        let from = self.bind_number(&range.from)?;
        let to = self.bind_number(&range.to)?;
        let step = match &range.step {
            Some(step) => self.bind_step(step)?,
            None => AyazNumber::from(1),
        };
        // What is measured is only known when everything runs.
        if let (Some(first), Some(last)) = (self.fixed(&from), self.fixed(&to)) {
            let place = range.from.place();
            if first > last {
                let [order, descend] =
                    [AyazKeyword::Order, AyazKeyword::Descend].map(|word| self.word(word));
                return Err(place.error(ayaz_message!(4095; "The smaller one stands first. To \
                    count down, use '{order}' with '{descend}'."; order, descend)));
            }
            if last.is_as_far_as(first, step, Self::MOST) {
                let message = ayaz_message!(4096; "A query looks at {many} numbers at most.";
                    many = Self::MOST);
                return Err(place.error(message));
            }
        }
        Ok(AyazBoundSource::Range(from, to, step))
    }

    /// How far it is from one number to the next. That never changes, and it goes up.
    fn bind_step(&mut self, step: &AyazOperand) -> Result<AyazNumber, AyazError> {
        let bound = self.bind_number(step)?;
        let place = step.place();
        let Some(number) = self.fixed(&bound) else {
            let constant = self.word(AyazKeyword::Constant);
            return Err(place
                .error(ayaz_message!(4097; "A step does not change; a number or a constant \
                    ({constant}) stands here."; constant)));
        };
        if number.is_zero() || number.is_below_zero() {
            let message =
                ayaz_message!(4098; "A step goes up; zero and less never come to the end.");
            return Err(place.error(message));
        }
        Ok(number)
    }

    /// A number of a query: written there, or with a name.
    fn bind_number(&mut self, operand: &AyazOperand) -> Result<AyazBoundValue, AyazError> {
        let name = match operand {
            AyazOperand::Name(name) => name,
            AyazOperand::Number(number, _) => return Ok(AyazBoundValue::Number(*number)),
            AyazOperand::Call(call) => return Ok(self.bind_answer(call)?.0),
        };
        match self.bind_value(name, None)? {
            (bound, AyazBasic::Number) => Ok(AyazBoundValue::Name(bound)),
            _ => Err(name.place.error(ayaz_message!(4099; "'{name}' is not a number."; name))),
        }
    }

    /// The number, when it is known before anything runs.
    fn fixed(&self, value: &AyazBoundValue) -> Option<AyazNumber> {
        match value {
            AyazBoundValue::Number(number) => Some(*number),
            AyazBoundValue::Name(name @ AyazBoundName::Symbol(_)) => self.constant(*name),
            _ => None,
        }
    }
}
