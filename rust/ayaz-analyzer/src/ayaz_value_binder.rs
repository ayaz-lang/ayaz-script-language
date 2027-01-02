use crate::{
    AyazBinder, AyazBoundCondition, AyazBoundName, AyazBoundValue, AyazDeclaration, AyazOfferKind,
    AyazValueType,
};
use ayaz_lexer::{AyazBasic, AyazError, AyazNumber, ayaz_message};
use ayaz_parser::{AyazCall, AyazComparison, AyazName, AyazOperand, AyazValue};

/// Binds numbers and times, and holds them against each other.
impl AyazBinder<'_> {
    /// Two numbers or two times. Zero goes with both, because it has no unit.
    pub(crate) fn bind_comparison(
        &mut self,
        left: &AyazOperand,
        sign: AyazComparison,
        right: &AyazOperand,
    ) -> Result<AyazBoundCondition, AyazError> {
        let place = right.place();
        if let AyazOperand::Call(call) = left {
            self.check_number(call)?;
        }
        let (left, left_kind) = self.bind_operand(left)?;
        let (right, right_kind) = self.bind_operand(right)?;
        if left_kind != right_kind && !self.is_zero(&left) && !self.is_zero(&right) {
            let say = |kind| if kind == AyazBasic::Time { "a time" } else { "a number" };
            return Err(place.error(
                ayaz_message!(4105; "A number and a time cannot be compared: \
                on the left stands {left}, on the right {right}."; left => say(left_kind),
                right => say(right_kind)),
            ));
        }
        Ok(AyazBoundCondition::Compare(left, sign, right))
    }

    /// Whoever compares many things, or a command, wants something else, and is told what.
    fn check_number(&mut self, call: &AyazCall) -> Result<(), AyazError> {
        if self.handed_on(call).is_some() {
            return Ok(());
        }
        let bound = self.bind_call(call)?;
        match self.kind_of(&bound) {
            AyazOfferKind::Question(_) => Ok(()),
            AyazOfferKind::Event if self.subject.is_none() => Ok(()),
            _ => self.bind_question(call).map(|_| ()),
        }
    }

    /// One side of a comparison, and whether it is a number or a time.
    fn bind_operand(
        &mut self,
        operand: &AyazOperand,
    ) -> Result<(AyazBoundValue, AyazBasic), AyazError> {
        let name = match operand {
            AyazOperand::Number(number, _) => {
                return Ok((AyazBoundValue::Number(*number), AyazBasic::Number));
            }
            AyazOperand::Call(call) => match self.handed_on(call) {
                Some(name) => {
                    let (bound, basic) = self.bind_value(name, Some(&call.name))?;
                    return Self::check_compared(name, bound, basic);
                }
                None => return self.bind_answer(call),
            },
            AyazOperand::Name(name) => name,
        };
        match self.subject_of(&name.text) {
            Some(AyazValueType::Basic(basic)) => {
                return Ok((AyazBoundValue::Name(AyazBoundName::Subject), basic));
            }
            Some(kind) => return Err(name.place.error(self.is_no_question(name, kind))),
            None => {}
        }
        self.check_own(name)?;
        let (bound, basic) = self.bind_value(name, None)?;
        Self::check_compared(name, bound, basic)
    }

    /// Only numbers and times can be compared.
    fn check_compared(
        name: &AyazName,
        bound: AyazBoundName,
        basic: AyazBasic,
    ) -> Result<(AyazBoundValue, AyazBasic), AyazError> {
        let what = match basic {
            AyazBasic::Text => "a text",
            AyazBasic::Bool => "true or false",
            _ => return Ok((AyazBoundValue::Name(bound), basic)),
        };
        Err(name.place.error(
            ayaz_message!(4106; "'{name}' is {what}, it cannot be compared."; name, what => what),
        ))
    }

    /// The script that was started above, when somebody asks for what it hands on: `watch.awake`.
    pub(crate) fn handed_on<'c>(&self, call: &'c AyazCall) -> Option<&'c AyazName> {
        let owner = call.owner.as_ref().filter(|_| call.arguments.is_none())?;
        let is_plain = owner.output.is_none();
        self.script.as_ref()?.start(&owner.name.text).filter(|_| is_plain).map(|_| &owner.name)
    }

    /// Something that a script has handed on stands alone. It has to be yes or no.
    pub(crate) fn bind_handed_on(
        &mut self,
        name: &AyazName,
        output: &AyazName,
    ) -> Result<AyazBoundCondition, AyazError> {
        let (bound, basic) = self.bind_value(name, Some(output))?;
        let whole = format!("{name}.{output}");
        self.only_truth(&whole, bound, basic).map_err(|message| name.place.error(message))
    }

    /// Something that somebody answers with a number or a time.
    pub(crate) fn bind_answer(
        &mut self,
        call: &AyazCall,
    ) -> Result<(AyazBoundValue, AyazBasic), AyazError> {
        let bound = self.bind_call(call)?;
        match self.kind_of(&bound) {
            AyazOfferKind::Question(basic) if basic != AyazBasic::Bool => {
                Ok((AyazBoundValue::Call(bound), basic))
            }
            _ => {
                let name = self.name_of_offer(&bound);
                Err(call.place().error(ayaz_message!(4107; "'{name}' gives no number."; name)))
            }
        }
    }

    /// Whether a value is zero, now and always.
    pub(crate) fn is_zero(&self, value: &AyazBoundValue) -> bool {
        let number = match value {
            AyazBoundValue::Number(number) => Some(*number),
            AyazBoundValue::Name(name) => self.constant(*name),
            AyazBoundValue::Call(_) => None,
        };
        number.is_some_and(|number| number.is_zero())
    }

    /// The number behind the name of a `const`. A time is counted in seconds.
    pub(crate) fn constant(&self, name: AyazBoundName) -> Option<AyazNumber> {
        let AyazBoundName::Symbol(id) = name else { return None };
        match &self.model.symbol(id)?.declaration {
            AyazDeclaration::Constant(own) => match own.value {
                AyazValue::Number(number) | AyazValue::Time(number) => Some(number),
                AyazValue::Text(_) => None,
            },
            _ => None,
        }
    }
}
