//! An integer or float type's ToString: its NumberFormat, read into the
//! model with the readings of the `--resolve-open` settings of
//! NumberFormat in force, and refused where a value of the type could
//! reach a point their `reject` reading refuses, or one tcs-xtce doesn't
//! support.
//!
//! Each refusal is as narrow as the types allow: it is made only where a
//! value the type can have would be shown differently under the readings,
//! or would reach the point at all. An integer type's values are those
//! its encoding and calibrator give; a float type held in an integer
//! encoding without a calibrator has only whole values, in that
//! encoding's range; any other float type may have any value, with a
//! fraction.
//!
//! NaN, the infinities and negative zero are refused where a value is
//! shown, not here: almost every float type can hold them, and refusing
//! each such type would refuse every NumberFormat on one. So is a
//! negative float shown as zero once rounded.

use num_bigint::BigInt;
use num_traits::Signed;

use super::types::{int_range, value_range};
use super::xtype::XType;
use super::Compiler;
use crate::generated as x;
use crate::model::{
    invalid, unsupported, Encoding, NumberFormat, Result, VType,
};
use crate::packet::{
    ExponentForm, FractionRounding, IntegerOverflow, NegativeBase, NoInteger,
    Notation, Radix, Symbols, TwosAffixes, UnboundedFraction, ZeroSign,
};
use crate::resolve::rejected;

/// The most fraction digits a double's value has: its smallest power of
/// two, 2 to the -1074, has 1074 of them. A `maximumFractionDigits` of at
/// least this cuts no digit of any value.
const MOST_FRACTION_DIGITS: u64 = 1074;

/// What values a type can have, as far as showing them as text goes.
struct Domain {
    /// The smallest and largest values, for a type whose values are all
    /// whole numbers, which then are never NaN, infinite or negative
    /// zero; `None` for a type that may have any value.
    whole: Option<(BigInt, BigInt)>,
}

impl Domain {
    /// Finds what values a type can have.
    ///
    /// # Arguments
    ///
    /// * `vt` - The type, an integer or a float.
    ///
    /// # Returns
    ///
    /// Its values.
    fn of(vt: &VType) -> Domain {
        let whole = match (vt.kind.as_str(), &vt.enc, &vt.calibrator) {
            ("int", _, _) => Some(value_range(vt)),
            ("float", Encoding::Int(e), None) => Some(int_range(e)),
            _ => None,
        };
        Domain { whole }
    }

    /// Says whether a value can be negative.
    ///
    /// # Returns
    ///
    /// Whether one can.
    fn negative(&self) -> bool {
        self.whole.as_ref().is_none_or(|(lo, _)| lo.is_negative())
    }

    /// Says whether a value can be zero, or have a zero integer part.
    ///
    /// # Returns
    ///
    /// Whether one can.
    fn zero(&self) -> bool {
        self.whole
            .as_ref()
            .is_none_or(|(lo, hi)| !lo.is_positive() && !hi.is_negative())
    }

    /// Says whether a value can have a fraction, or be NaN, infinite or
    /// negative zero.
    ///
    /// # Returns
    ///
    /// Whether one can.
    fn any(&self) -> bool {
        self.whole.is_none()
    }

    /// Gives the most integer digits a value shows in a base.
    ///
    /// # Arguments
    ///
    /// * `base`  - The base.
    /// * `twos`  - The size a negative value's two's complement is shown
    ///             at, if it is.
    ///
    /// # Returns
    ///
    /// The digits; `None` for a type that may have any value.
    fn digits(&self, base: u32, twos: Option<u32>) -> Option<u64> {
        let (lo, hi) = self.whole.as_ref()?;
        let mut most = lo.abs().max(hi.abs());
        if let (Some(bits), true) = (twos, lo.is_negative()) {
            most = most.max((BigInt::from(1) << bits) - 1);
        }
        Some(most.to_str_radix(base).len() as u64)
    }
}

/// Reads one of a NumberFormat's counts of digits, which the schema
/// makes a NonNegativeLongType.
///
/// # Arguments
///
/// * `v`      - The count, if given.
/// * `name`   - The attribute, for the message.
/// * `where_` - What has it, for the message.
///
/// # Returns
///
/// The count, if given.
///
/// # Errors
///
/// Invalid, for a negative count.
fn count(v: Option<i64>, name: &str, where_: &str) -> Result<Option<u64>> {
    match v {
        None => Ok(None),
        Some(n) => match u64::try_from(n) {
            Ok(n) => Ok(Some(n)),
            Err(_) => invalid(format!(
                "{where_}: its NumberFormat's {name} is {n}, but it counts \
                 digits, which the schema allows from 0 up: make it 0 or \
                 more"
            )),
        },
    }
}

/// Gives the reading of one of the `--resolve-open` settings of
/// NumberFormat in force, as the runtime names it.
///
/// # Arguments
///
/// * `r`    - The readings in force.
/// * `tag`  - The setting.
/// * `from` - Gives the runtime's value a reading's name names.
///
/// # Returns
///
/// The reading.
///
/// # Panics
///
/// If the runtime has no value of the name, which the tests rule out.
fn reading<T>(
    r: &crate::resolve::Resolutions,
    tag: &str,
    from: fn(&str) -> Option<T>,
) -> T {
    from(r.get(tag)).expect("a reading the runtime names")
}

impl Compiler<'_> {
    /// Reads an integer or float type's ToString, if it has one: its
    /// NumberFormat, each attribute the schema's default where it is left
    /// out, with the readings of its `--resolve-open` settings in force.
    ///
    /// # Arguments
    ///
    /// * `t`      - The XTCE type.
    /// * `vt`     - The compiled type, with its kind, encoding and
    ///              calibrator.
    /// * `where_` - What the type is, for messages.
    ///
    /// # Returns
    ///
    /// The format, or `None` for a type without a ToString.
    ///
    /// # Errors
    ///
    /// Invalid, for a negative count of digits, or a least number of
    /// digits above the most. Unsupported, where a value of the type can
    /// reach a point that the `reject` reading in force of one of the
    /// settings refuses, or one tcs-xtce doesn't support, such as a
    /// fraction in a base other than 10.
    pub(crate) fn number_format(
        &self,
        t: &XType,
        vt: &VType,
        where_: &str,
    ) -> Result<Option<NumberFormat>> {
        let Some(n) = t.number_format() else {
            return Ok(None);
        };
        let domain = Domain::of(vt);
        let type_size = self.resolve.is("number-format-twos-size", "type-size");
        let f = NumberFormat {
            number_base: match n.number_base.unwrap_or_default() {
                x::RadixType::Decimal => Radix::Decimal,
                x::RadixType::Hexadecimal => Radix::Hexadecimal,
                x::RadixType::Octal => Radix::Octal,
                x::RadixType::Binary => Radix::Binary,
            },
            minimum_fraction_digits: count(
                n.minimum_fraction_digits,
                "minimumFractionDigits",
                where_,
            )?
            .unwrap_or(0),
            maximum_fraction_digits: count(
                n.maximum_fraction_digits,
                "maximumFractionDigits",
                where_,
            )?,
            minimum_integer_digits: count(
                n.minimum_integer_digits,
                "minimumIntegerDigits",
                where_,
            )?
            .unwrap_or(1),
            maximum_integer_digits: count(
                n.maximum_integer_digits,
                "maximumIntegerDigits",
                where_,
            )?,
            negative_suffix: n.negative_suffix.clone().unwrap_or_default(),
            positive_suffix: n.positive_suffix.clone().unwrap_or_default(),
            negative_prefix: n
                .negative_prefix
                .clone()
                .unwrap_or_else(|| "-".into()),
            positive_prefix: n.positive_prefix.clone().unwrap_or_default(),
            show_thousands_grouping: n.show_thousands_grouping == Some(true),
            notation: match n.notation.unwrap_or_default() {
                x::FloatingPointNotationType::Normal => Notation::Normal,
                x::FloatingPointNotationType::Scientific => {
                    Notation::Scientific
                }
                x::FloatingPointNotationType::Engineering => {
                    Notation::Engineering
                }
            },
            rounding: reading(
                &self.resolve,
                "number-format-rounding",
                FractionRounding::from_name,
            ),
            // A type none of whose values is negative shows none, so that
            // the reading of how to show one doesn't apply to it: a
            // positive value then keeps its prefix and suffix, as no
            // two's complement shows beside it.
            negative: if domain.negative() {
                reading(
                    &self.resolve,
                    "number-format-negative",
                    NegativeBase::from_name,
                )
            } else {
                NegativeBase::Reject
            },
            symbols: reading(
                &self.resolve,
                "number-format-symbols",
                Symbols::from_name,
            ),
            exponent: reading(
                &self.resolve,
                "number-format-exponent",
                ExponentForm::from_name,
            ),
            unbounded: reading(
                &self.resolve,
                "number-format-unbounded",
                UnboundedFraction::from_name,
            ),
            zero: reading(
                &self.resolve,
                "number-format-zero",
                ZeroSign::from_name,
            ),
            overflow: reading(
                &self.resolve,
                "number-format-overflow",
                IntegerOverflow::from_name,
            ),
            no_integer: reading(
                &self.resolve,
                "number-format-no-integer",
                NoInteger::from_name,
            ),
            twos_affixes: reading(
                &self.resolve,
                "number-format-twos-affixes",
                TwosAffixes::from_name,
            ),
            size_in_bits: match (&vt.enc, &vt.calibrator) {
                (Encoding::Int(e), None) if vt.kind == "int" => e.bits as u32,
                // The type's own sizeInBits where it is written; none
                // where it isn't, as its schema default isn't assumed.
                _ if type_size => {
                    let size = if vt.kind == "int" {
                        t.int_size().0
                    } else {
                        t.float_size()
                    };
                    size.and_then(|s| u32::try_from(s).ok()).unwrap_or(0)
                }
                _ => 0,
            },
            float_bits: float_bits(&self.resolve, vt),
        };
        check(&f, &domain, type_size, where_)?;
        Ok(Some(f))
    }
}

/// Refuses a NumberFormat that no document may give, or where a value
/// of its type can reach a point that a reading in force refuses or that
/// tcs-xtce doesn't support.
///
/// # Arguments
///
/// * `f`         - The format.
/// * `d`         - The values of its type.
/// * `type_size` - Whether `number-format-twos-size:type-size` is in
///                 force, which takes a two's complement at the type's
///                 own sizeInBits.
/// * `where_`    - What the type is, for messages.
///
/// # Errors
///
/// As [`Compiler::number_format`].
fn check(
    f: &NumberFormat,
    d: &Domain,
    type_size: bool,
    where_: &str,
) -> Result<()> {
    let decimal = f.number_base == Radix::Decimal;
    let sci = f.notation != Notation::Normal;
    let engineering = f.notation == Notation::Engineering;
    let above = |lo: u64, hi: Option<u64>| hi.is_some_and(|h| lo > h);
    if above(f.minimum_integer_digits, f.maximum_integer_digits)
        || above(f.minimum_fraction_digits, f.maximum_fraction_digits)
    {
        return invalid(format!(
            "{where_}: its ToString's NumberFormat has a minimumIntegerDigits \
             or minimumFractionDigits above the matching maximum, so that no \
             value can be shown with both: make each minimum no more than \
             its maximum"
        ));
    }
    let cut = f
        .maximum_fraction_digits
        .is_some_and(|m| m < MOST_FRACTION_DIGITS);
    // In scientific or engineering notation a whole value's digits after
    // its first are a fraction, cut like any other.
    let digits10 = d.digits(10, None).unwrap_or(u64::MAX);
    let sci_frac = sci && digits10 > 1;
    if (d.any() || sci_frac) && cut && f.rounding == FractionRounding::Reject {
        return rejected(
            "number-format-rounding",
            where_,
            &format!(
                "its ToString's NumberFormat has a maximumFractionDigits of \
                 {}, and a value of the type can have more fraction digits, \
                 but XTCE doesn't say how the rest are dropped (incomplete \
                 11)",
                f.maximum_fraction_digits.unwrap_or(0)
            ),
        );
    }
    if !decimal && d.negative() && f.negative == NegativeBase::Reject {
        return rejected(
            "number-format-negative",
            where_,
            "its ToString's NumberFormat has a hexadecimal, octal or binary \
             numberBase, and a value of the type can be negative, but XTCE \
             doesn't say how a negative value is shown in such a base \
             (incomplete 11)",
        );
    }
    let fraction = f.minimum_fraction_digits > 0
        || ((d.any() || sci_frac) && f.maximum_fraction_digits != Some(0));
    if !decimal && fraction {
        return unsupported(format!(
            "{where_}: its ToString's NumberFormat has a hexadecimal, octal \
             or binary numberBase, and a value of the type can show a \
             fraction, which tcs-xtce doesn't support in such a base: give \
             the NumberFormat a maximumFractionDigits of 0 and no \
             minimumFractionDigits, or a Decimal numberBase"
        ));
    }
    if sci {
        if f.exponent == ExponentForm::Reject {
            return rejected(
                "number-format-exponent",
                where_,
                "its ToString's NumberFormat has a scientific or engineering \
                 notation, whose form XTCE leaves to the locale (undefined \
                 125)",
            );
        }
        if !decimal {
            return unsupported(format!(
                "{where_}: its ToString's NumberFormat has a scientific or \
                 engineering notation in a hexadecimal, octal or binary \
                 numberBase, which tcs-xtce doesn't support: give it a \
                 normal notation, or a Decimal numberBase"
            ));
        }
        if f.minimum_integer_digits == 0
            || (engineering
                && (f.minimum_integer_digits != 1
                    || f.maximum_fraction_digits.is_some()))
        {
            return unsupported(format!(
                "{where_}: its ToString's NumberFormat has a scientific \
                 notation with a minimumIntegerDigits of 0, or an \
                 engineering notation with a minimumIntegerDigits other than \
                 1 or with a maximumFractionDigits, whose digits tcs-xtce has \
                 no reading of yet: change the NumberFormat"
            ));
        }
    }
    let twos =
        !decimal && d.negative() && f.negative == NegativeBase::TwosComplement;
    let size = twos.then_some(f.size_in_bits);
    let digits = d.digits(f.number_base.base(), size).unwrap_or(u64::MAX);
    // The most integer digits shown: the value's, padded, or in
    // scientific notation minimumIntegerDigits, and in engineering up to
    // three.
    let shown = if !sci {
        digits.max(f.minimum_integer_digits)
    } else if engineering {
        digits.min(3)
    } else {
        f.minimum_integer_digits
    };
    if f.show_thousands_grouping && shown > 3 {
        if !decimal {
            return unsupported(format!(
                "{where_}: its ToString's NumberFormat has \
                 showThousandsGrouping true, and a value of the type can have \
                 more than three integer digits in a hexadecimal, octal or \
                 binary numberBase, whose grouping tcs-xtce doesn't support: \
                 give it a showThousandsGrouping of false, or a Decimal \
                 numberBase"
            ));
        }
        if f.symbols == Symbols::Reject {
            return rejected(
                "number-format-symbols",
                where_,
                "its ToString's NumberFormat has showThousandsGrouping true, \
                 and a value of the type can have more than three integer \
                 digits, and XTCE leaves the grouping character to the \
                 locale (undefined 124)",
            );
        }
    }
    if d.any()
        && f.maximum_fraction_digits.is_none()
        && f.unbounded == UnboundedFraction::Reject
    {
        return rejected(
            "number-format-unbounded",
            where_,
            "its ToString's NumberFormat has no maximumFractionDigits, \
             and a value of the type can have a fraction, for which XTCE \
             asks for the digits that \"fully characterize the value\" \
             without saying which (ambiguous 103)",
        );
    }
    if fraction && f.symbols == Symbols::Reject {
        return rejected(
            "number-format-symbols",
            where_,
            "its ToString's NumberFormat can show digits after the integer \
             part, and XTCE leaves the character that separates them to the \
             locale (undefined 124)",
        );
    }
    if !decimal && f.symbols == Symbols::Reject {
        return rejected(
            "number-format-symbols",
            where_,
            "its ToString's NumberFormat has a hexadecimal, octal or binary \
             numberBase, and XTCE says neither whether a mark of the base, \
             such as 0x, shows, nor whether hexadecimal digits from 10 to 15 \
             are upper or lower case (undefined 124)",
        );
    }
    let affixes = |p: &str, s: &str| !p.is_empty() || !s.is_empty();
    if d.zero()
        && affixes(&f.positive_prefix, &f.positive_suffix)
        && f.zero == ZeroSign::Reject
    {
        return rejected(
            "number-format-zero",
            where_,
            "its ToString's NumberFormat has a positivePrefix or \
             positiveSuffix, and a value of the type can be zero, for which \
             the schema says they are specific to the implementation \
             (undefined 126)",
        );
    }
    if !sci
        && f.minimum_integer_digits == 0
        && d.zero()
        && f.no_integer == NoInteger::Reject
    {
        return rejected(
            "number-format-no-integer",
            where_,
            "its ToString's NumberFormat has a minimumIntegerDigits of 0, \
             and a value of the type can have a zero integer part, and XTCE \
             doesn't say whether a digit shows (incomplete 14)",
        );
    }
    if twos {
        if (affixes(&f.negative_prefix, &f.negative_suffix)
            || affixes(&f.positive_prefix, &f.positive_suffix))
            && f.twos_affixes == TwosAffixes::Reject
        {
            return rejected(
                "number-format-twos-affixes",
                where_,
                "its ToString's NumberFormat has a prefix or suffix \
                 (negativePrefix is \"-\" unless given), and under \
                 --resolve-open number-format-negative:twos-complement a \
                 value of the type can be negative, and XTCE doesn't say \
                 which prefix and suffix, if any, a two's complement value \
                 shows (incomplete 15)",
            );
        }
        if f.size_in_bits == 0 && type_size {
            return unsupported(format!(
                "{where_}: under --resolve-open \
                 number-format-negative:twos-complement a value of the type \
                 can be negative, and under number-format-twos-size:type-size \
                 its two's complement is taken at the type's own sizeInBits, \
                 but the type doesn't write one, and its schema default \
                 isn't assumed: give the type a sizeInBits"
            ));
        }
        if f.size_in_bits == 0 {
            return rejected(
                "number-format-twos-size",
                where_,
                "under --resolve-open number-format-negative:twos-complement \
                 a value of the type can be negative, but the type has no \
                 integer encoding, or has a calibrator, so its encoding gives \
                 no size to take its two's complement at (incomplete 16)",
            );
        }
    }
    let count = if sci { shown } else { digits };
    if f.maximum_integer_digits.is_some_and(|m| count > m)
        && f.overflow == IntegerOverflow::Reject
    {
        return rejected(
            "number-format-overflow",
            where_,
            "its ToString's NumberFormat has a maximumIntegerDigits that a \
             value of the type can have more integer digits than, and XTCE \
             doesn't say what is shown then (incomplete 13)",
        );
    }
    Ok(())
}

/// Gives the size of the float a value of a type is, whose shortest
/// digits `number-format-unbounded:shortest` shows: 32 for a single
/// precision value, either the type's own under `--resolve-open
/// float-type-size:type-size`, or, under the other readings, one of a
/// 32-bit IEEE 754 encoding with no calibrator; 64 otherwise.
///
/// # Arguments
///
/// * `r`  - The readings in force.
/// * `vt` - The compiled type.
///
/// # Returns
///
/// The size.
fn float_bits(r: &crate::resolve::Resolutions, vt: &VType) -> u32 {
    let single = if r.is("float-type-size", "type-size") {
        vt.single
    } else {
        matches!(
            (&vt.enc, &vt.calibrator),
            (Encoding::Float(e), None) if e.bits == 32 && e.fmt == "IEEE754"
        )
    };
    if single {
        32
    } else {
        64
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resolve::ISSUES;

    /// Gives the names of the runtime's readings of a setting, in the
    /// order of its enumeration, which the C constants number.
    ///
    /// # Arguments
    ///
    /// * `tag` - The setting.
    ///
    /// # Returns
    ///
    /// The names; `None` for a setting the runtime doesn't carry.
    fn names(tag: &str) -> Option<Vec<&'static str>> {
        /// Lists the names of an enumeration's values.
        macro_rules! all {
            ($t:ty) => {
                <$t>::ALL.iter().map(|v| v.name()).collect()
            };
        }
        Some(match tag {
            "number-format-rounding" => all!(FractionRounding),
            "number-format-negative" => all!(NegativeBase),
            "number-format-symbols" => all!(Symbols),
            "number-format-exponent" => all!(ExponentForm),
            "number-format-unbounded" => all!(UnboundedFraction),
            "number-format-zero" => all!(ZeroSign),
            "number-format-overflow" => all!(IntegerOverflow),
            "number-format-no-integer" => all!(NoInteger),
            "number-format-twos-affixes" => all!(TwosAffixes),
            _ => return None,
        })
    }

    #[test]
    fn the_runtime_names_every_reading_in_its_order() {
        let mut carried = 0;
        for is in ISSUES.iter().filter(|i| i.tag.starts_with("number-format")) {
            match names(is.tag) {
                Some(n) => {
                    assert_eq!(n, is.resolutions, "{}", is.tag);
                    carried += 1;
                }
                // Only the parser reads number-format-twos-size.
                None => assert_eq!(is.tag, "number-format-twos-size"),
            }
        }
        assert_eq!(carried, 9);
    }
}
