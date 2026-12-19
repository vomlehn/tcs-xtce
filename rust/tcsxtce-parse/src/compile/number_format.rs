//! An integer or float type's ToString: its NumberFormat, read into the
//! model with the readings `--resolve-open number-format-rounding` and
//! `number-format-negative` give what XTCE leaves open about it
//! (incomplete 11), and refused where a value of the type could reach a
//! point that has no reading yet.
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
//! each such type would refuse every NumberFormat on one.

use num_bigint::BigInt;
use num_traits::Signed;

use super::types::{int_range, value_range};
use super::xtype::XType;
use super::Compiler;
use crate::generated as x;
use crate::model::{
    invalid, unsupported, Encoding, NumberFormat, Result, VType,
};
use crate::packet::{FractionRounding, NegativeBase, Notation, Radix};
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
    /// The digits, and whether a hexadecimal digit from 10 to 15 can show
    /// among them; `None` for a type that may have any value.
    fn digits(&self, base: u32, twos: Option<u32>) -> Option<(u64, bool)> {
        let (lo, hi) = self.whole.as_ref()?;
        let mut most = lo.abs().max(hi.abs());
        if let (Some(bits), true) = (twos, lo.is_negative()) {
            most = most.max((BigInt::from(1) << bits) - 1);
        }
        let text = most.to_str_radix(base);
        let letters = base == 16 && most >= BigInt::from(10);
        Some((text.len() as u64, letters))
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

/// Refuses a type whose values would reach a point of NumberFormat that
/// has no reading yet.
///
/// # Arguments
///
/// * `where_` - What the type is.
/// * `what`   - What of the NumberFormat reaches the point, and what XTCE
///              leaves open there.
///
/// # Returns
///
/// Never.
///
/// # Errors
///
/// Always Unsupported.
fn not_implemented<T>(where_: &str, what: &str) -> Result<T> {
    unsupported(format!(
        "{where_}: its ToString's NumberFormat {what}; showing such a value \
         as text is not implemented (incomplete 11): leave out the \
         ToString, or change the NumberFormat"
    ))
}

impl Compiler<'_> {
    /// Reads an integer or float type's ToString, if it has one: its
    /// NumberFormat, each attribute the schema's default where it is left
    /// out, with the readings of incomplete 11 in force.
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
    /// Invalid, for a negative count of digits. Unsupported, where a value
    /// of the type can have more fraction digits than allowed under
    /// `number-format-rounding:reject`, or be negative in a base other
    /// than 10 under `number-format-negative:reject`; where it can show a
    /// fraction in a base other than 10; and where it reaches a point of
    /// NumberFormat not implemented yet.
    pub fn number_format(
        &self,
        t: &XType,
        vt: &VType,
        where_: &str,
    ) -> Result<Option<NumberFormat>> {
        let Some(n) = t.number_format() else {
            return Ok(None);
        };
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
            rounding: match self.resolve.get("number-format-rounding") {
                "half-even" => FractionRounding::HalfEven,
                "half-up" => FractionRounding::HalfUp,
                "truncate" => FractionRounding::Truncate,
                _ => FractionRounding::Reject,
            },
            negative: match self.resolve.get("number-format-negative") {
                "sign-magnitude" => NegativeBase::SignMagnitude,
                "twos-complement" => NegativeBase::TwosComplement,
                _ => NegativeBase::Reject,
            },
            size_in_bits: match (&vt.enc, &vt.calibrator) {
                (Encoding::Int(e), None) if vt.kind == "int" => e.bits as u32,
                _ => 0,
            },
        };
        check(&f, &Domain::of(vt), where_)?;
        Ok(Some(f))
    }
}

/// Refuses a NumberFormat where a value of its type can reach a point
/// that the readings in force refuse, that tcs-xtce doesn't support, or
/// that has no reading yet.
///
/// # Arguments
///
/// * `f`      - The format.
/// * `d`      - The values of its type.
/// * `where_` - What the type is, for messages.
///
/// # Errors
///
/// As [`Compiler::number_format`].
fn check(f: &NumberFormat, d: &Domain, where_: &str) -> Result<()> {
    let decimal = f.number_base == Radix::Decimal;
    let cut = f
        .maximum_fraction_digits
        .is_some_and(|m| m < MOST_FRACTION_DIGITS);
    if d.any() && cut && f.rounding == FractionRounding::Reject {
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
        || (d.any() && f.maximum_fraction_digits != Some(0));
    if !decimal && fraction {
        return unsupported(format!(
            "{where_}: its ToString's NumberFormat has a hexadecimal, octal \
             or binary numberBase, and a value of the type can show a \
             fraction, which tcs-xtce doesn't support in such a base: give \
             the NumberFormat a maximumFractionDigits of 0 and no \
             minimumFractionDigits, or a Decimal numberBase"
        ));
    }
    if f.show_thousands_grouping {
        return not_implemented(
            where_,
            "has showThousandsGrouping true, and XTCE leaves the grouping \
             character and the size of the groups to the locale",
        );
    }
    if f.notation != Notation::Normal {
        return not_implemented(
            where_,
            "has a scientific or engineering notation, whose form XTCE \
             leaves to the locale",
        );
    }
    let above = |lo: u64, hi: Option<u64>| hi.is_some_and(|h| lo > h);
    if above(f.minimum_integer_digits, f.maximum_integer_digits)
        || above(f.minimum_fraction_digits, f.maximum_fraction_digits)
    {
        return not_implemented(
            where_,
            "has a minimum number of integer or fraction digits above the \
             maximum, and XTCE doesn't say which wins",
        );
    }
    if d.any() && f.maximum_fraction_digits.is_none() {
        return not_implemented(
            where_,
            "has no maximumFractionDigits, and a value of the type can have \
             a fraction, for which XTCE asks for the digits that \"fully \
             characterize the value\" without saying which",
        );
    }
    if fraction {
        return not_implemented(
            where_,
            "can show digits after the integer part, and XTCE leaves the \
             character that separates them to the locale",
        );
    }
    let affixes = |p: &str, s: &str| !p.is_empty() || !s.is_empty();
    if d.zero() && affixes(&f.positive_prefix, &f.positive_suffix) {
        return not_implemented(
            where_,
            "has a positivePrefix or positiveSuffix, and a value of the type \
             can be zero, for which the schema says they are specific to the \
             implementation",
        );
    }
    if f.minimum_integer_digits == 0 && d.zero() {
        return not_implemented(
            where_,
            "has a minimumIntegerDigits of 0, and a value of the type can be \
             zero, and XTCE doesn't say whether a digit shows",
        );
    }
    let twos =
        !decimal && d.negative() && f.negative == NegativeBase::TwosComplement;
    if twos {
        if affixes(&f.negative_prefix, &f.negative_suffix)
            || affixes(&f.positive_prefix, &f.positive_suffix)
        {
            return not_implemented(
                where_,
                "has a prefix or suffix (negativePrefix is \"-\" unless \
                 given), and under --resolve-open \
                 number-format-negative:twos-complement a value of the type \
                 can be negative, and XTCE doesn't say which prefix and \
                 suffix, if any, a two's complement value shows",
            );
        }
        if f.size_in_bits == 0 {
            return not_implemented(
                where_,
                "has a hexadecimal, octal or binary numberBase, and under \
                 --resolve-open number-format-negative:twos-complement a \
                 value of the type can be negative, but the type has no \
                 integer encoding, or has a calibrator, so no size to take \
                 its two's complement at",
            );
        }
    }
    let size = twos.then_some(f.size_in_bits);
    let (digits, letters) = d
        .digits(f.number_base.base(), size)
        .unwrap_or((u64::MAX, true));
    if f.maximum_integer_digits.is_some_and(|m| digits > m) {
        return not_implemented(
            where_,
            "has a maximumIntegerDigits that a value of the type can have \
             more integer digits than, and XTCE doesn't say what is shown \
             then",
        );
    }
    if letters && f.number_base == Radix::Hexadecimal {
        return not_implemented(
            where_,
            "has a hexadecimal numberBase, and a value of the type can have a \
             digit from 10 to 15, and XTCE doesn't say whether its letter is \
             upper or lower case",
        );
    }
    if !decimal {
        return not_implemented(
            where_,
            "has a hexadecimal, octal or binary numberBase, and XTCE doesn't \
             say whether a value shows a mark of its base, such as 0x, \
             beside its prefix",
        );
    }
    Ok(())
}
