//! The XTCE parameter and argument types, as the parser reads them:
//! one enum for the twenty kinds, with what the Python parser finds on
//! them by name (`getattr`) given by methods that say `None` where a kind
//! has no such field.

use crate::generated as x;

/// A parameter type or an argument type, owned, as `inherited` gives it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum XType {
    /// A parameter type.
    P(Box<x::ParameterTypeSetChoice>),
    /// An argument type.
    A(Box<x::ArgumentTypeSetChoice>),
}

/// A parameter type or an argument type, borrowed from an [`XType`], so
/// that a match can look inside it.
#[derive(Debug, Clone, Copy)]
pub(crate) enum XRef<'a> {
    /// A parameter type.
    P(&'a x::ParameterTypeSetChoice),
    /// An argument type.
    A(&'a x::ArgumentTypeSetChoice),
}

impl XType {
    /// Borrows the type to match on what it holds.
    ///
    /// # Returns
    ///
    /// The type, borrowed.
    pub(crate) fn view(&self) -> XRef<'_> {
        match self {
            XType::P(p) => XRef::P(p),
            XType::A(a) => XRef::A(a),
        }
    }

    /// Writes the type as XML, as its element in a ParameterTypeSet or
    /// ArgumentTypeSet.
    ///
    /// # Arguments
    ///
    /// * `w` - Where the XML goes.
    ///
    /// # Errors
    ///
    /// Fails if the type breaks a constraint of the schema.
    pub(crate) fn write_xml(
        &self,
        w: &mut crate::xml::Writer<'_>,
    ) -> crate::xml::Result<()> {
        match self {
            XType::P(p) => p.write_xml(w),
            XType::A(a) => a.write_xml(w),
        }
    }
}

/// Runs an expression on the struct inside whichever kind a type is.
macro_rules! each {
    ($t:expr, $v:ident => $e:expr) => {
        match $t.view() {
            XRef::P(p) => match p {
                x::ParameterTypeSetChoice::StringParameterType($v) => $e,
                x::ParameterTypeSetChoice::EnumeratedParameterType($v) => $e,
                x::ParameterTypeSetChoice::IntegerParameterType($v) => $e,
                x::ParameterTypeSetChoice::BinaryParameterType($v) => $e,
                x::ParameterTypeSetChoice::FloatParameterType($v) => $e,
                x::ParameterTypeSetChoice::BooleanParameterType($v) => $e,
                x::ParameterTypeSetChoice::RelativeTimeParameterType($v) => $e,
                x::ParameterTypeSetChoice::AbsoluteTimeParameterType($v) => $e,
                x::ParameterTypeSetChoice::ArrayParameterType($v) => $e,
                x::ParameterTypeSetChoice::AggregateParameterType($v) => $e,
            },
            XRef::A(a) => match a {
                x::ArgumentTypeSetChoice::StringArgumentType($v) => $e,
                x::ArgumentTypeSetChoice::EnumeratedArgumentType($v) => $e,
                x::ArgumentTypeSetChoice::IntegerArgumentType($v) => $e,
                x::ArgumentTypeSetChoice::BinaryArgumentType($v) => $e,
                x::ArgumentTypeSetChoice::FloatArgumentType($v) => $e,
                x::ArgumentTypeSetChoice::BooleanArgumentType($v) => $e,
                x::ArgumentTypeSetChoice::RelativeTimeArgumentType($v) => $e,
                x::ArgumentTypeSetChoice::AbsoluteTimeArgumentType($v) => $e,
                x::ArgumentTypeSetChoice::ArrayArgumentType($v) => $e,
                x::ArgumentTypeSetChoice::AggregateArgumentType($v) => $e,
            },
        }
    };
}

/// An encoding of a value, as a type's choice of data encoding gives it.
#[derive(Debug, Clone, Copy)]
pub(crate) enum EncRef<'a> {
    /// An IntegerDataEncoding.
    Int(&'a x::IntegerDataEncodingType),
    /// A FloatDataEncoding.
    Float(&'a x::FloatDataEncodingType),
    /// A parameter's StringDataEncoding.
    Str(&'a x::StringDataEncodingType),
    /// An argument's StringDataEncoding.
    ArgStr(&'a x::ArgumentStringDataEncodingType),
    /// A parameter's BinaryDataEncoding.
    Bin(&'a x::BinaryDataEncodingType),
    /// An argument's BinaryDataEncoding.
    ArgBin(&'a x::ArgumentBinaryDataEncodingType),
}

impl<'a> EncRef<'a> {
    /// Gives the encoding's element name.
    ///
    /// # Returns
    ///
    /// Such as `IntegerDataEncoding`.
    pub(crate) fn name(&self) -> &'static str {
        match self {
            EncRef::Int(_) => "IntegerDataEncoding",
            EncRef::Float(_) => "FloatDataEncoding",
            EncRef::Str(_) | EncRef::ArgStr(_) => "StringDataEncoding",
            EncRef::Bin(_) | EncRef::ArgBin(_) => "BinaryDataEncoding",
        }
    }

    /// Gives the encoding's bitOrder.
    ///
    /// # Returns
    ///
    /// The bit order, if it gives one.
    pub(crate) fn bit_order(&self) -> Option<x::BitOrderType> {
        match self {
            EncRef::Int(e) => e.bit_order,
            EncRef::Float(e) => e.bit_order,
            EncRef::Str(e) => e.bit_order,
            EncRef::ArgStr(e) => e.bit_order,
            EncRef::Bin(e) => e.bit_order,
            EncRef::ArgBin(e) => e.bit_order,
        }
    }

    /// Gives the encoding's byteOrder.
    ///
    /// # Returns
    ///
    /// The byte order as written, if it gives one.
    pub(crate) fn byte_order(&self) -> Option<&'a str> {
        match self {
            EncRef::Int(e) => e.byte_order.as_deref(),
            EncRef::Float(e) => e.byte_order.as_deref(),
            EncRef::Str(e) => e.byte_order.as_deref(),
            EncRef::ArgStr(e) => e.byte_order.as_deref(),
            EncRef::Bin(e) => e.byte_order.as_deref(),
            EncRef::ArgBin(e) => e.byte_order.as_deref(),
        }
    }

    /// Gives the encoding's ErrorDetectCorrect, which XTCE 1.3 deprecates
    /// in a data encoding.
    ///
    /// # Returns
    ///
    /// The ErrorDetectCorrect, if it has one.
    pub(crate) fn edc(&self) -> Option<&x::ErrorDetectCorrectType> {
        match self {
            EncRef::Int(e) => e.error_detect_correct.as_ref(),
            EncRef::Float(e) => e.error_detect_correct.as_ref(),
            EncRef::Str(e) => e.error_detect_correct.as_ref(),
            EncRef::ArgStr(e) => e.error_detect_correct.as_ref(),
            EncRef::Bin(e) => e.error_detect_correct.as_ref(),
            EncRef::ArgBin(e) => e.error_detect_correct.as_ref(),
        }
    }
}

/// Gives the encoding a parameter type's choice of data encoding names.
macro_rules! enc_of {
    ($c:expr, $m:ident) => {
        $c.as_ref().map(|c| match c {
            x::$m::BinaryDataEncoding(e) => EncRef::Bin(e),
            x::$m::FloatDataEncoding(e) => EncRef::Float(e),
            x::$m::IntegerDataEncoding(e) => EncRef::Int(e),
            x::$m::StringDataEncoding(e) => EncRef::Str(e),
        })
    };
    (arg $c:expr, $m:ident) => {
        $c.as_ref().map(|c| match c {
            x::$m::BinaryDataEncoding(e) => EncRef::ArgBin(e),
            x::$m::FloatDataEncoding(e) => EncRef::Float(e),
            x::$m::IntegerDataEncoding(e) => EncRef::Int(e),
            x::$m::StringDataEncoding(e) => EncRef::ArgStr(e),
        })
    };
}

/// A ValidRange, or an argument type's ValidRangeSet.
#[derive(Debug, Clone, Copy)]
pub(crate) enum ValidRanges<'a> {
    /// An integer parameter type's ValidRange.
    Int(&'a x::IntegerDataValidRangeType),
    /// A float parameter type's ValidRange.
    Float(&'a x::FloatDataValidRangeType),
    /// An integer argument type's ValidRangeSet.
    IntSet(&'a x::ValidIntegerRangeSetType),
    /// A float argument type's ValidRangeSet.
    FloatSet(&'a x::ValidFloatRangeSetType),
}

/// One range of a [`ValidRanges`], as the Python reads it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Range {
    /// minInclusive, as an int for an integer range.
    pub(crate) min_inclusive: Option<f64>,
    /// minInclusive of an integer range.
    pub(crate) min_inclusive_int: Option<i64>,
    /// minExclusive.
    pub(crate) min_exclusive: Option<f64>,
    /// maxInclusive, as a float.
    pub(crate) max_inclusive: Option<f64>,
    /// maxInclusive of an integer range.
    pub(crate) max_inclusive_int: Option<i64>,
    /// maxExclusive.
    pub(crate) max_exclusive: Option<f64>,
    /// validRangeAppliesToCalibrated: the range's, or its set's.
    pub(crate) applies_to_calibrated: Option<bool>,
}

impl ValidRanges<'_> {
    /// Gives the validRangeAppliesToCalibrated written on a ValidRange or
    /// a ValidRangeSet.
    ///
    /// # Returns
    ///
    /// It, if written; left out, the schema's default, true, applies.
    pub(crate) fn applies_to_calibrated(&self) -> Option<bool> {
        match self {
            ValidRanges::Int(r) => r.valid_range_applies_to_calibrated,
            ValidRanges::Float(r) => r.valid_range_applies_to_calibrated,
            ValidRanges::IntSet(s) => s.valid_range_applies_to_calibrated,
            ValidRanges::FloatSet(s) => s.valid_range_applies_to_calibrated,
        }
    }

    /// Lists the ranges.
    ///
    /// # Returns
    ///
    /// A ValidRange's one range, or a ValidRangeSet's ranges, each with
    /// the validRangeAppliesToCalibrated that applies to it: the range's
    /// own, or for a set the set's, which XTCE puts on the set.
    pub(crate) fn ranges(&self) -> Vec<Range> {
        let int = |lo: Option<i64>, hi: Option<i64>, a| Range {
            min_inclusive: lo.map(|v| v as f64),
            min_inclusive_int: lo,
            min_exclusive: None,
            max_inclusive: hi.map(|v| v as f64),
            max_inclusive_int: hi,
            max_exclusive: None,
            applies_to_calibrated: a,
        };
        let float = |lo, lox, hi, hix, a| Range {
            min_inclusive: lo,
            min_inclusive_int: None,
            min_exclusive: lox,
            max_inclusive: hi,
            max_inclusive_int: None,
            max_exclusive: hix,
            applies_to_calibrated: a,
        };
        match self {
            ValidRanges::Int(r) => vec![int(
                r.min_inclusive,
                r.max_inclusive,
                r.valid_range_applies_to_calibrated,
            )],
            ValidRanges::Float(r) => vec![float(
                r.min_inclusive,
                r.min_exclusive,
                r.max_inclusive,
                r.max_exclusive,
                r.valid_range_applies_to_calibrated,
            )],
            ValidRanges::IntSet(s) => s
                .valid_range
                .iter()
                .map(|r| {
                    int(
                        r.min_inclusive,
                        r.max_inclusive,
                        s.valid_range_applies_to_calibrated,
                    )
                })
                .collect(),
            ValidRanges::FloatSet(s) => s
                .valid_range
                .iter()
                .map(|r| {
                    float(
                        r.min_inclusive,
                        r.min_exclusive,
                        r.max_inclusive,
                        r.max_exclusive,
                        s.valid_range_applies_to_calibrated,
                    )
                })
                .collect(),
        }
    }

    /// Says whether the ranges are integers, which the Python holds as
    /// ints rather than floats.
    ///
    /// # Returns
    ///
    /// Whether they are.
    pub(crate) fn integer(&self) -> bool {
        matches!(self, ValidRanges::Int(_) | ValidRanges::IntSet(_))
    }
}

/// The static alarm ranges of an alarm: plain, or a time's, with units.
#[derive(Debug, Clone, Copy)]
pub(crate) enum RangesRef<'a> {
    /// AlarmRangesType.
    Plain(&'a x::AlarmRangesType),
    /// TimeAlarmRangesType.
    Time(&'a x::TimeAlarmRangesType),
    /// ChangeAlarmRangesType.
    Change(&'a x::ChangeAlarmRangesType),
}

impl<'a> RangesRef<'a> {
    /// Gives the ranges' rangeForm.
    ///
    /// # Returns
    ///
    /// It, if given.
    pub(crate) fn range_form(&self) -> Option<x::RangeFormType> {
        match self {
            RangesRef::Plain(r) => r.range_form,
            RangesRef::Time(r) => r.range_form,
            RangesRef::Change(r) => r.range_form,
        }
    }

    /// Gives the range for each level, from watch to severe.
    ///
    /// # Returns
    ///
    /// Each level's range, if given, in the order of [`crate::model::LEVELS`]
    /// after `normal`.
    pub(crate) fn levels(&self) -> [Option<&'a x::FloatRangeType>; 5] {
        match self {
            RangesRef::Plain(r) => [
                r.watch_range.as_ref(),
                r.warning_range.as_ref(),
                r.distress_range.as_ref(),
                r.critical_range.as_ref(),
                r.severe_range.as_ref(),
            ],
            RangesRef::Time(r) => [
                r.watch_range.as_ref(),
                r.warning_range.as_ref(),
                r.distress_range.as_ref(),
                r.critical_range.as_ref(),
                r.severe_range.as_ref(),
            ],
            RangesRef::Change(r) => [
                r.watch_range.as_ref(),
                r.warning_range.as_ref(),
                r.distress_range.as_ref(),
                r.critical_range.as_ref(),
                r.severe_range.as_ref(),
            ],
        }
    }

    /// Gives a time's timeUnits.
    ///
    /// # Returns
    ///
    /// The units, if they are a time's and given.
    pub(crate) fn time_units(&self) -> Option<x::TimeUnitsType> {
        match self {
            RangesRef::Time(r) => r.time_units,
            _ => None,
        }
    }
}

/// What an alarm definition has, for any kind of alarm.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct AlarmView<'a> {
    /// minViolations.
    pub(crate) min_violations: Option<i64>,
    /// minConformance.
    pub(crate) min_conformance: Option<i64>,
    /// disabled.
    pub(crate) disabled: Option<bool>,
    /// The AlarmConditions, if it has them.
    pub(crate) conditions: Option<&'a x::AlarmConditionsType>,
    /// The CustomAlarm, if it has one.
    pub(crate) custom: Option<&'a x::CustomAlarmType>,
    /// ChangeAlarmRanges.
    pub(crate) change: Option<&'a x::ChangeAlarmRangesType>,
    /// ChangePerSecondAlarmRanges, a time's.
    pub(crate) change_per_second: Option<&'a x::TimeAlarmRangesType>,
    /// StaticAlarmRanges.
    pub(crate) static_ranges: Option<RangesRef<'a>>,
    /// AlarmMultiRanges.
    pub(crate) multi: Option<&'a x::AlarmMultiRangesType>,
    /// defaultAlarmLevel.
    pub(crate) default_level: Option<x::ConcernLevelsType>,
    /// EnumerationAlarmList.
    pub(crate) enum_list: Option<&'a x::EnumerationAlarmListType>,
    /// StringAlarmList.
    pub(crate) string_list: Option<&'a x::StringAlarmListType>,
    /// A context alarm's ContextMatch.
    pub(crate) context_match: Option<&'a x::ContextMatchType>,
}

/// Fills in the fields every kind of alarm has.
macro_rules! alarm_base {
    ($a:expr, $choice:ident) => {
        AlarmView {
            min_violations: $a.min_violations,
            min_conformance: $a.min_conformance,
            disabled: $a.disabled,
            conditions: match &$a.choice {
                Some(x::$choice::AlarmConditions(c)) => Some(c),
                _ => None,
            },
            custom: match &$a.choice {
                Some(x::$choice::CustomAlarm(c)) => Some(c),
                _ => None,
            },
            ..AlarmView::default()
        }
    };
}

/// Gives the view of a numeric alarm.
macro_rules! numeric_alarm {
    ($a:expr, $choice:ident) => {
        AlarmView {
            static_ranges: $a
                .static_alarm_ranges
                .as_ref()
                .map(RangesRef::Plain),
            change: $a.change_alarm_ranges.as_ref(),
            multi: $a.alarm_multi_ranges.as_ref(),
            ..alarm_base!($a, $choice)
        }
    };
}

/// Gives the view of a time's alarm.
macro_rules! time_alarm {
    ($a:expr, $choice:ident) => {
        AlarmView {
            static_ranges: $a.static_alarm_ranges.as_ref().map(RangesRef::Time),
            change_per_second: $a.change_per_second_alarm_ranges.as_ref(),
            ..alarm_base!($a, $choice)
        }
    };
}

/// Gives the view of a string's alarm.
macro_rules! string_alarm {
    ($a:expr, $choice:ident) => {
        AlarmView {
            default_level: $a.default_alarm_level,
            string_list: $a.string_alarm_list.as_ref(),
            ..alarm_base!($a, $choice)
        }
    };
}

/// Gives the view of an enumeration's alarm.
macro_rules! enum_alarm {
    ($a:expr, $choice:ident) => {
        AlarmView {
            default_level: $a.default_alarm_level,
            enum_list: $a.enumeration_alarm_list.as_ref(),
            ..alarm_base!($a, $choice)
        }
    };
}

/// Gives the views of the alarms of a context alarm list, each with its
/// ContextMatch.
macro_rules! contexts {
    ($l:expr, $view:ident, $choice:ident) => {
        $l.as_ref().map(|l| {
            l.context_alarm
                .iter()
                .map(|a| AlarmView {
                    context_match: Some(&a.context_match),
                    ..$view!(a, $choice)
                })
                .collect::<Vec<_>>()
        })
    };
}

/// An initialValue as the reader gives it: a number for an integer or
/// float type, else text.
#[derive(Debug, Clone, Copy)]
pub(crate) enum InitialValue<'a> {
    /// The text of any other type's, or of a parameter's or argument's.
    Text(&'a str),
    /// An integer type's.
    Int(i64),
    /// A float type's.
    Float(f64),
}

impl XType {
    /// Gives where the type's element starts in its document.
    ///
    /// # Returns
    ///
    /// The position.
    pub(crate) fn at(&self) -> crate::xml::Pos {
        each!(self, t => t.at)
    }

    /// Gives the type's initialValue.
    ///
    /// # Returns
    ///
    /// It, if the type has one.
    pub(crate) fn initial_value(&self) -> Option<InitialValue<'_>> {
        use x::ArgumentTypeSetChoice as A;
        use x::ParameterTypeSetChoice as P;
        use InitialValue::{Float, Int, Text};
        match self.view() {
            XRef::P(P::IntegerParameterType(t)) => t.initial_value.map(Int),
            XRef::A(A::IntegerArgumentType(t)) => t.initial_value.map(Int),
            XRef::P(P::FloatParameterType(t)) => t.initial_value.map(Float),
            XRef::A(A::FloatArgumentType(t)) => t.initial_value.map(Float),
            XRef::P(p) => match p {
                P::StringParameterType(t) => t.initial_value.as_deref(),
                P::EnumeratedParameterType(t) => t.initial_value.as_deref(),
                P::BinaryParameterType(t) => t.initial_value.as_deref(),
                P::BooleanParameterType(t) => t.initial_value.as_deref(),
                P::RelativeTimeParameterType(t) => t.initial_value.as_deref(),
                P::AbsoluteTimeParameterType(t) => t.initial_value.as_deref(),
                P::ArrayParameterType(t) => t.initial_value.as_deref(),
                P::AggregateParameterType(t) => t.initial_value.as_deref(),
                P::IntegerParameterType(_) | P::FloatParameterType(_) => None,
            }
            .map(Text),
            XRef::A(a) => match a {
                A::StringArgumentType(t) => t.initial_value.as_deref(),
                A::EnumeratedArgumentType(t) => t.initial_value.as_deref(),
                A::BinaryArgumentType(t) => t.initial_value.as_deref(),
                A::BooleanArgumentType(t) => t.initial_value.as_deref(),
                A::RelativeTimeArgumentType(t) => t.initial_value.as_deref(),
                A::AbsoluteTimeArgumentType(t) => t.initial_value.as_deref(),
                A::ArrayArgumentType(t) => t.initial_value.as_deref(),
                A::AggregateArgumentType(t) => t.initial_value.as_deref(),
                A::IntegerArgumentType(_) | A::FloatArgumentType(_) => None,
            }
            .map(Text),
        }
    }

    /// Gives the type's element name.
    ///
    /// # Returns
    ///
    /// Such as `IntegerParameterType`.
    pub(crate) fn kind(&self) -> &'static str {
        use x::ArgumentTypeSetChoice as A;
        use x::ParameterTypeSetChoice as P;
        match self.view() {
            XRef::P(p) => match p {
                P::StringParameterType(_) => "StringParameterType",
                P::EnumeratedParameterType(_) => "EnumeratedParameterType",
                P::IntegerParameterType(_) => "IntegerParameterType",
                P::BinaryParameterType(_) => "BinaryParameterType",
                P::FloatParameterType(_) => "FloatParameterType",
                P::BooleanParameterType(_) => "BooleanParameterType",
                P::RelativeTimeParameterType(_) => "RelativeTimeParameterType",
                P::AbsoluteTimeParameterType(_) => "AbsoluteTimeParameterType",
                P::ArrayParameterType(_) => "ArrayParameterType",
                P::AggregateParameterType(_) => "AggregateParameterType",
            },
            XRef::A(a) => match a {
                A::StringArgumentType(_) => "StringArgumentType",
                A::EnumeratedArgumentType(_) => "EnumeratedArgumentType",
                A::IntegerArgumentType(_) => "IntegerArgumentType",
                A::BinaryArgumentType(_) => "BinaryArgumentType",
                A::FloatArgumentType(_) => "FloatArgumentType",
                A::BooleanArgumentType(_) => "BooleanArgumentType",
                A::RelativeTimeArgumentType(_) => "RelativeTimeArgumentType",
                A::AbsoluteTimeArgumentType(_) => "AbsoluteTimeArgumentType",
                A::ArrayArgumentType(_) => "ArrayArgumentType",
                A::AggregateArgumentType(_) => "AggregateArgumentType",
            },
        }
    }

    /// Gives the type's name.
    ///
    /// # Returns
    ///
    /// Its name attribute.
    pub(crate) fn name(&self) -> &str {
        each!(self, t => &t.name)
    }

    /// Gives the type's AliasSet.
    ///
    /// # Returns
    ///
    /// It, if the type has one.
    pub(crate) fn aliases(&self) -> Option<&x::AliasSetType> {
        each!(self, t => t.alias_set.as_ref())
    }

    /// Gives the type's baseType.
    ///
    /// # Returns
    ///
    /// It, if the type has one, empty or not.
    pub(crate) fn base_type(&self) -> Option<&str> {
        use x::ArgumentTypeSetChoice as A;
        use x::ParameterTypeSetChoice as P;
        match self.view() {
            XRef::P(P::ArrayParameterType(_))
            | XRef::P(P::AggregateParameterType(_))
            | XRef::A(A::ArrayArgumentType(_))
            | XRef::A(A::AggregateArgumentType(_)) => None,
            XRef::P(p) => match p {
                P::StringParameterType(t) => t.base_type.as_deref(),
                P::EnumeratedParameterType(t) => t.base_type.as_deref(),
                P::IntegerParameterType(t) => t.base_type.as_deref(),
                P::BinaryParameterType(t) => t.base_type.as_deref(),
                P::FloatParameterType(t) => t.base_type.as_deref(),
                P::BooleanParameterType(t) => t.base_type.as_deref(),
                P::RelativeTimeParameterType(t) => t.base_type.as_deref(),
                P::AbsoluteTimeParameterType(t) => t.base_type.as_deref(),
                _ => None,
            },
            XRef::A(a) => match a {
                A::StringArgumentType(t) => t.base_type.as_deref(),
                A::EnumeratedArgumentType(t) => t.base_type.as_deref(),
                A::IntegerArgumentType(t) => t.base_type.as_deref(),
                A::BinaryArgumentType(t) => t.base_type.as_deref(),
                A::FloatArgumentType(t) => t.base_type.as_deref(),
                A::BooleanArgumentType(t) => t.base_type.as_deref(),
                A::RelativeTimeArgumentType(t) => t.base_type.as_deref(),
                A::AbsoluteTimeArgumentType(t) => t.base_type.as_deref(),
                _ => None,
            },
        }
    }

    /// Fills in what the type leaves out from its base type, which must
    /// be the same kind.
    ///
    /// # Arguments
    ///
    /// * `base` - The base type, with what it inherits filled in.
    ///
    /// # Returns
    ///
    /// The type, with no baseType.
    ///
    /// # Panics
    ///
    /// If the base type is of another kind, which the caller checks first.
    pub(crate) fn inherit(&self, base: &XType) -> XType {
        use x::ArgumentTypeSetChoice as A;
        use x::ParameterTypeSetChoice as P;
        /// Inherits within one kind of a choice.
        macro_rules! kinds {
            ($me:expr, $b:expr, $e:ident, [$($k:ident),*]) => {
                match ($me, $b) {
                    $(($e::$k(t), $e::$k(b)) => $e::$k(t.inherit(b)),)*
                    _ => panic!("a base type of another kind"),
                }
            };
        }
        match (self.view(), base.view()) {
            (XRef::P(t), XRef::P(b)) => XType::P(Box::new(kinds!(
                t,
                b,
                P,
                [
                    StringParameterType,
                    EnumeratedParameterType,
                    IntegerParameterType,
                    BinaryParameterType,
                    FloatParameterType,
                    BooleanParameterType,
                    RelativeTimeParameterType,
                    AbsoluteTimeParameterType
                ]
            ))),
            (XRef::A(t), XRef::A(b)) => XType::A(Box::new(kinds!(
                t,
                b,
                A,
                [
                    StringArgumentType,
                    EnumeratedArgumentType,
                    IntegerArgumentType,
                    BinaryArgumentType,
                    FloatArgumentType,
                    BooleanArgumentType,
                    RelativeTimeArgumentType,
                    AbsoluteTimeArgumentType
                ]
            ))),
            _ => panic!("a base type of another kind"),
        }
    }

    /// Gives the type's AncillaryDataSet.
    ///
    /// # Returns
    ///
    /// It, if the type has one.
    pub(crate) fn ancillary_data_set(
        &self,
    ) -> Option<&x::AncillaryDataSetType> {
        use x::ArgumentTypeSetChoice as A;
        use x::ParameterTypeSetChoice as P;
        match self.view() {
            XRef::P(P::ArrayParameterType(_))
            | XRef::P(P::AggregateParameterType(_))
            | XRef::A(A::ArrayArgumentType(_))
            | XRef::A(A::AggregateArgumentType(_)) => None,
            XRef::P(p) => match p {
                P::StringParameterType(t) => t.ancillary_data_set.as_ref(),
                P::EnumeratedParameterType(t) => t.ancillary_data_set.as_ref(),
                P::IntegerParameterType(t) => t.ancillary_data_set.as_ref(),
                P::BinaryParameterType(t) => t.ancillary_data_set.as_ref(),
                P::FloatParameterType(t) => t.ancillary_data_set.as_ref(),
                P::BooleanParameterType(t) => t.ancillary_data_set.as_ref(),
                P::RelativeTimeParameterType(t) => {
                    t.ancillary_data_set.as_ref()
                }
                P::AbsoluteTimeParameterType(t) => {
                    t.ancillary_data_set.as_ref()
                }
                _ => None,
            },
            XRef::A(a) => match a {
                A::StringArgumentType(t) => t.ancillary_data_set.as_ref(),
                A::EnumeratedArgumentType(t) => t.ancillary_data_set.as_ref(),
                A::IntegerArgumentType(t) => t.ancillary_data_set.as_ref(),
                A::BinaryArgumentType(t) => t.ancillary_data_set.as_ref(),
                A::FloatArgumentType(t) => t.ancillary_data_set.as_ref(),
                A::BooleanArgumentType(t) => t.ancillary_data_set.as_ref(),
                A::RelativeTimeArgumentType(t) => t.ancillary_data_set.as_ref(),
                A::AbsoluteTimeArgumentType(t) => t.ancillary_data_set.as_ref(),
                _ => None,
            },
        }
    }

    /// Gives the type's data encoding, for the kinds that choose one.
    ///
    /// # Returns
    ///
    /// The encoding, or `None` if it has none (or is a time, array or
    /// aggregate).
    pub(crate) fn data_encoding(&self) -> Option<EncRef<'_>> {
        use x::ArgumentTypeSetChoice as A;
        use x::ParameterTypeSetChoice as P;
        match self.view() {
            XRef::P(p) => match p {
                P::StringParameterType(t) => {
                    enc_of!(t.choice, StringParameterChoice)
                }
                P::EnumeratedParameterType(t) => {
                    enc_of!(t.choice, EnumeratedParameterChoice)
                }
                P::IntegerParameterType(t) => {
                    enc_of!(t.choice, IntegerParameterChoice)
                }
                P::BinaryParameterType(t) => {
                    enc_of!(t.choice, BinaryParameterChoice)
                }
                P::FloatParameterType(t) => {
                    enc_of!(t.choice, FloatParameterChoice)
                }
                P::BooleanParameterType(t) => {
                    enc_of!(t.choice, BooleanParameterChoice)
                }
                _ => None,
            },
            XRef::A(a) => match a {
                A::StringArgumentType(t) => {
                    enc_of!(arg t.choice, StringArgumentChoice)
                }
                A::EnumeratedArgumentType(t) => {
                    enc_of!(arg t.choice, EnumeratedArgumentChoice)
                }
                A::IntegerArgumentType(t) => {
                    enc_of!(arg t.choice, IntegerArgumentChoice)
                }
                A::BinaryArgumentType(t) => {
                    enc_of!(arg t.choice, BinaryArgumentChoice)
                }
                A::FloatArgumentType(t) => {
                    enc_of!(arg t.choice, FloatArgumentChoice)
                }
                A::BooleanArgumentType(t) => {
                    enc_of!(arg t.choice, BooleanArgumentChoice)
                }
                _ => None,
            },
        }
    }

    /// Gives an integer type's sizeInBits and signed.
    ///
    /// # Returns
    ///
    /// Each, if given; `None`s for other kinds.
    pub(crate) fn int_size(&self) -> (Option<i64>, Option<bool>) {
        match self.view() {
            XRef::P(x::ParameterTypeSetChoice::IntegerParameterType(t)) => {
                (t.size_in_bits, t.signed)
            }
            XRef::A(x::ArgumentTypeSetChoice::IntegerArgumentType(t)) => {
                (t.size_in_bits, t.signed)
            }
            _ => (None, None),
        }
    }

    /// Gives a float type's sizeInBits, where the document writes it (or
    /// its base type does): its schema default, 32, isn't given, as the
    /// schema calls it a hint (ambiguous 25).
    ///
    /// # Returns
    ///
    /// The size, if written; `None` for other kinds.
    pub(crate) fn float_size(&self) -> Option<i64> {
        let size = match self.view() {
            XRef::P(x::ParameterTypeSetChoice::FloatParameterType(t)) => {
                t.size_in_bits
            }
            XRef::A(x::ArgumentTypeSetChoice::FloatArgumentType(t)) => {
                t.size_in_bits
            }
            _ => None,
        };
        size.map(|s| s.as_str().parse().expect("a size"))
    }

    /// Gives the NumberFormat of an integer or float type's ToString,
    /// its own or the one it inherits.
    ///
    /// # Returns
    ///
    /// It, if the type has a ToString; `None` for other kinds.
    pub(crate) fn number_format(&self) -> Option<&x::NumberFormatType> {
        use x::ArgumentTypeSetChoice as A;
        use x::ParameterTypeSetChoice as P;
        match self.view() {
            XRef::P(P::IntegerParameterType(t)) => t.to_string.as_ref(),
            XRef::P(P::FloatParameterType(t)) => t.to_string.as_ref(),
            XRef::A(A::IntegerArgumentType(t)) => t.to_string.as_ref(),
            XRef::A(A::FloatArgumentType(t)) => t.to_string.as_ref(),
            _ => None,
        }
        .map(|s| &s.number_format)
    }

    /// Gives the type's ValidRange or ValidRangeSet.
    ///
    /// # Returns
    ///
    /// It, for an integer or float type that has one.
    pub(crate) fn valid_ranges(&self) -> Option<ValidRanges<'_>> {
        use x::ArgumentTypeSetChoice as A;
        use x::ParameterTypeSetChoice as P;
        match self.view() {
            XRef::P(P::IntegerParameterType(t)) => {
                t.valid_range.as_ref().map(ValidRanges::Int)
            }
            XRef::P(P::FloatParameterType(t)) => {
                t.valid_range.as_ref().map(ValidRanges::Float)
            }
            XRef::A(A::IntegerArgumentType(t)) => {
                t.valid_range_set.as_ref().map(ValidRanges::IntSet)
            }
            XRef::A(A::FloatArgumentType(t)) => {
                t.valid_range_set.as_ref().map(ValidRanges::FloatSet)
            }
            _ => None,
        }
    }

    /// Gives an enumerated type's EnumerationList.
    ///
    /// # Returns
    ///
    /// It, for an enumerated type.
    pub(crate) fn enumeration_list(&self) -> Option<&x::EnumerationListType> {
        match self.view() {
            XRef::P(x::ParameterTypeSetChoice::EnumeratedParameterType(t)) => {
                Some(&t.enumeration_list)
            }
            XRef::A(x::ArgumentTypeSetChoice::EnumeratedArgumentType(t)) => {
                Some(&t.enumeration_list)
            }
            _ => None,
        }
    }

    /// Gives a boolean type's oneStringValue and zeroStringValue.
    ///
    /// # Returns
    ///
    /// Each, if given.
    pub(crate) fn bool_strings(&self) -> (Option<&str>, Option<&str>) {
        match self.view() {
            XRef::P(x::ParameterTypeSetChoice::BooleanParameterType(t)) => (
                t.one_string_value.as_deref(),
                t.zero_string_value.as_deref(),
            ),
            XRef::A(x::ArgumentTypeSetChoice::BooleanArgumentType(t)) => (
                t.one_string_value.as_deref(),
                t.zero_string_value.as_deref(),
            ),
            _ => (None, None),
        }
    }

    /// Gives the type's UnitSet, for the kinds that have one.
    ///
    /// # Returns
    ///
    /// The UnitSet, or `None` if it gives none or its kind has none (a
    /// time, array or aggregate).
    pub(crate) fn unit_set(&self) -> Option<&x::UnitSetType> {
        use x::ArgumentTypeSetChoice as A;
        use x::ParameterTypeSetChoice as P;
        match self.view() {
            XRef::P(p) => match p {
                P::StringParameterType(t) => t.unit_set.as_ref(),
                P::EnumeratedParameterType(t) => t.unit_set.as_ref(),
                P::IntegerParameterType(t) => t.unit_set.as_ref(),
                P::BinaryParameterType(t) => t.unit_set.as_ref(),
                P::FloatParameterType(t) => t.unit_set.as_ref(),
                P::BooleanParameterType(t) => t.unit_set.as_ref(),
                _ => None,
            },
            XRef::A(a) => match a {
                A::StringArgumentType(t) => t.unit_set.as_ref(),
                A::EnumeratedArgumentType(t) => t.unit_set.as_ref(),
                A::IntegerArgumentType(t) => t.unit_set.as_ref(),
                A::BinaryArgumentType(t) => t.unit_set.as_ref(),
                A::FloatArgumentType(t) => t.unit_set.as_ref(),
                A::BooleanArgumentType(t) => t.unit_set.as_ref(),
                _ => None,
            },
        }
    }

    /// Gives an integer type's own `sizeInBits` (not its encoding's).
    ///
    /// # Returns
    ///
    /// `Some` of the size given, or of `None` where it gives none, for an
    /// integer type; `None` for the other kinds.
    pub(crate) fn integer_size_in_bits(&self) -> Option<Option<i64>> {
        match self.view() {
            XRef::P(x::ParameterTypeSetChoice::IntegerParameterType(t)) => {
                Some(t.size_in_bits)
            }
            XRef::A(x::ArgumentTypeSetChoice::IntegerArgumentType(t)) => {
                Some(t.size_in_bits)
            }
            _ => None,
        }
    }

    /// Gives a string type's `characterWidth`.
    ///
    /// # Returns
    ///
    /// `Some` of the width in bits, or of `None` where it gives none,
    /// for a string type; `None` for the other kinds.
    pub(crate) fn character_width(&self) -> Option<Option<u32>> {
        let bits = |w: &Option<x::CharacterWidthType>| {
            w.map(|w| match w {
                x::CharacterWidthType::V8 => 8,
                x::CharacterWidthType::V16 => 16,
                x::CharacterWidthType::V32 => 32,
            })
        };
        match self.view() {
            XRef::P(x::ParameterTypeSetChoice::StringParameterType(t)) => {
                Some(bits(&t.character_width))
            }
            XRef::A(x::ArgumentTypeSetChoice::StringArgumentType(t)) => {
                Some(bits(&t.character_width))
            }
            _ => None,
        }
    }

    /// Gives a string type's restrictionPattern and its
    /// SizeRangeInCharacters.
    ///
    /// # Returns
    ///
    /// Its restrictionPattern and its SizeRangeInCharacters, each if it
    /// has one; `None`s for other kinds.
    pub(crate) fn string_constraints(
        &self,
    ) -> (Option<&str>, Option<&x::IntegerRangeType>) {
        match self.view() {
            XRef::P(x::ParameterTypeSetChoice::StringParameterType(t)) => (
                t.restriction_pattern.as_deref(),
                t.size_range_in_characters.as_ref(),
            ),
            XRef::A(x::ArgumentTypeSetChoice::StringArgumentType(t)) => (
                t.restriction_pattern.as_deref(),
                t.size_range_in_characters.as_ref(),
            ),
            _ => (None, None),
        }
    }

    /// Gives a time type's Encoding and ReferenceTime.
    ///
    /// # Returns
    ///
    /// Each, if given; `None`s for other kinds.
    pub(crate) fn time(
        &self,
    ) -> (Option<&x::EncodingType>, Option<&x::ReferenceTimeType>) {
        use x::ArgumentTypeSetChoice as A;
        use x::ParameterTypeSetChoice as P;
        match self.view() {
            XRef::P(P::RelativeTimeParameterType(t)) => {
                (t.encoding.as_ref(), t.reference_time.as_ref())
            }
            XRef::P(P::AbsoluteTimeParameterType(t)) => {
                (t.encoding.as_ref(), t.reference_time.as_ref())
            }
            XRef::A(A::RelativeTimeArgumentType(t)) => {
                (t.encoding.as_ref(), t.reference_time.as_ref())
            }
            XRef::A(A::AbsoluteTimeArgumentType(t)) => {
                (t.encoding.as_ref(), t.reference_time.as_ref())
            }
            _ => (None, None),
        }
    }

    /// Gives an aggregate type's MemberList.
    ///
    /// # Returns
    ///
    /// It, for an aggregate type.
    pub(crate) fn member_list(&self) -> Option<&x::MemberListType> {
        match self.view() {
            XRef::P(x::ParameterTypeSetChoice::AggregateParameterType(t)) => {
                Some(&t.member_list)
            }
            XRef::A(x::ArgumentTypeSetChoice::AggregateArgumentType(t)) => {
                Some(&t.member_list)
            }
            _ => None,
        }
    }

    /// Gives the type's DefaultAlarm and ContextAlarmList, as views.
    ///
    /// # Returns
    ///
    /// The default alarm, and the context alarms; `None` for each the
    /// type doesn't give, and for argument types, which have no alarms.
    pub(crate) fn alarms(
        &self,
    ) -> (Option<AlarmView<'_>>, Option<Vec<AlarmView<'_>>>) {
        use x::ParameterTypeSetChoice as P;
        let XRef::P(p) = self.view() else {
            return (None, None);
        };
        match p {
            P::IntegerParameterType(t) => (
                t.default_alarm
                    .as_ref()
                    .map(|a| numeric_alarm!(a, NumericAlarmChoice)),
                contexts!(
                    t.context_alarm_list,
                    numeric_alarm,
                    NumericContextAlarmChoice
                ),
            ),
            P::FloatParameterType(t) => (
                t.default_alarm
                    .as_ref()
                    .map(|a| numeric_alarm!(a, NumericAlarmChoice)),
                contexts!(
                    t.context_alarm_list,
                    numeric_alarm,
                    NumericContextAlarmChoice
                ),
            ),
            P::StringParameterType(t) => (
                t.default_alarm
                    .as_ref()
                    .map(|a| string_alarm!(a, StringAlarmChoice)),
                contexts!(
                    t.context_alarm_list,
                    string_alarm,
                    StringContextAlarmChoice
                ),
            ),
            P::EnumeratedParameterType(t) => (
                t.default_alarm
                    .as_ref()
                    .map(|a| enum_alarm!(a, EnumerationAlarmChoice)),
                contexts!(
                    t.context_alarm_list,
                    enum_alarm,
                    EnumerationContextAlarmChoice
                ),
            ),
            P::BinaryParameterType(t) => (
                t.default_alarm
                    .as_ref()
                    .map(|a| alarm_base!(a, BinaryAlarmChoice)),
                contexts!(
                    t.context_alarm_list,
                    alarm_base,
                    BinaryContextAlarmChoice
                ),
            ),
            P::BooleanParameterType(t) => (
                t.default_alarm
                    .as_ref()
                    .map(|a| alarm_base!(a, BooleanAlarmChoice)),
                contexts!(
                    t.context_alarm_list,
                    alarm_base,
                    BooleanContextAlarmChoice
                ),
            ),
            P::RelativeTimeParameterType(t) => (
                t.default_alarm
                    .as_ref()
                    .map(|a| time_alarm!(a, TimeAlarmChoice)),
                contexts!(
                    t.context_alarm_list,
                    time_alarm,
                    TimeContextAlarmChoice
                ),
            ),
            _ => (None, None),
        }
    }
}

/// An array type: its element type's reference and its dimensions.
#[derive(Debug, Clone, Copy)]
pub(crate) enum ArrayRef<'a> {
    /// An array parameter type.
    P(&'a x::ArrayParameterType),
    /// An array argument type.
    A(&'a x::ArrayArgumentType),
}

impl XType {
    /// Gives an array type.
    ///
    /// # Returns
    ///
    /// It, for an array type.
    pub(crate) fn array(&self) -> Option<ArrayRef<'_>> {
        match self.view() {
            XRef::P(x::ParameterTypeSetChoice::ArrayParameterType(t)) => {
                Some(ArrayRef::P(t))
            }
            XRef::A(x::ArgumentTypeSetChoice::ArrayArgumentType(t)) => {
                Some(ArrayRef::A(t))
            }
            _ => None,
        }
    }
}
