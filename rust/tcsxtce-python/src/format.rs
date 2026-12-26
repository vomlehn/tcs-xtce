//! A value shown as text as its type's XTCE NumberFormat asks, on
//! `tcsxtce::numfmt`: the format as a Python class, which generated code
//! makes once for each type whose ToString has one, and which shows
//! integers and floats.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyFloat, PyInt, PyString};

use tcsxtce::numfmt::{
    self, ExponentForm, FractionRounding, IntegerOverflow, NegativeBase,
    NoInteger, Notation, NumberFormat as Format, Radix, Symbols, TwosAffixes,
    UnboundedFraction, ZeroSign,
};
use tcsxtce::packet as pk;
use tcsxtce::setting;

use crate::{packet_error, F};

/// The most integer digits, and the most fraction digits, the text of a
/// value can need beyond those its `minimumIntegerDigits` and
/// `minimumFractionDigits` ask for: the 1152 binary digits of the largest
/// two's complement, or the 1074 fraction digits of the smallest double,
/// with room to spare.
const DIGITS_MAX: usize = 1200;

/// How a value is shown as text: an XTCE NumberFormat, with the readings
/// of what XTCE leaves open about it. It holds only owned text and
/// numbers, so it may be shared between threads.
#[pyclass(module = "tcsxtce._native", name = "NumberFormat", frozen)]
pub(crate) struct NumberFormat {
    /// `numberBase`.
    number_base: Radix,
    /// `minimumFractionDigits`.
    minimum_fraction_digits: u64,
    /// `maximumFractionDigits`, `None` for no upper bound.
    maximum_fraction_digits: Option<u64>,
    /// `minimumIntegerDigits`.
    minimum_integer_digits: u64,
    /// `maximumIntegerDigits`, `None` for no upper bound.
    maximum_integer_digits: Option<u64>,
    /// `negativeSuffix`.
    negative_suffix: String,
    /// `positiveSuffix`.
    positive_suffix: String,
    /// `negativePrefix`.
    negative_prefix: String,
    /// `positivePrefix`.
    positive_prefix: String,
    /// `showThousandsGrouping`.
    show_thousands_grouping: bool,
    /// `notation`.
    notation: Notation,
    /// `number-format-rounding`'s reading.
    rounding: FractionRounding,
    /// `number-format-negative`'s reading.
    negative: NegativeBase,
    /// `number-format-symbols`'s reading.
    symbols: Symbols,
    /// `number-format-exponent`'s reading.
    exponent: ExponentForm,
    /// `number-format-unbounded`'s reading.
    unbounded: UnboundedFraction,
    /// `number-format-zero`'s reading.
    zero: ZeroSign,
    /// `number-format-overflow`'s reading.
    overflow: IntegerOverflow,
    /// `number-format-no-integer`'s reading.
    no_integer: NoInteger,
    /// `number-format-twos-affixes`'s reading.
    twos_affixes: TwosAffixes,
    /// The size a two's complement is taken at, 0 for none.
    size_in_bits: u32,
    /// The size of the float a value is: 32 for single precision.
    float_bits: u32,
}

/// Gives the value a name names, or the error that refuses it.
///
/// # Arguments
///
/// * `what`  - The argument.
/// * `got`   - What it was given.
/// * `all`   - Every value it may name.
/// * `name`  - Gives a value's name.
/// * `found` - Gives the value a name names.
///
/// # Returns
///
/// The value.
///
/// # Errors
///
/// `ValueError` for a name of no value, listing the names.
fn named<T: Copy>(
    what: &str,
    got: &str,
    all: &[T],
    name: fn(T) -> &'static str,
    found: fn(&str) -> Option<T>,
) -> PyResult<T> {
    found(got).ok_or_else(|| {
        let want: Vec<&str> = all.iter().map(|v| name(*v)).collect();
        PyValueError::new_err(format!(
            "NumberFormat's {what} is {got:?}, which isn't one of {}",
            want.join(", ")
        ))
    })
}

impl NumberFormat {
    /// Borrows the format as the runtime's.
    ///
    /// # Returns
    ///
    /// The format.
    fn view(&self) -> Format<'_> {
        Format {
            number_base: self.number_base,
            minimum_fraction_digits: self.minimum_fraction_digits,
            maximum_fraction_digits: self.maximum_fraction_digits,
            minimum_integer_digits: self.minimum_integer_digits,
            maximum_integer_digits: self.maximum_integer_digits,
            negative_suffix: &self.negative_suffix,
            positive_suffix: &self.positive_suffix,
            negative_prefix: &self.negative_prefix,
            positive_prefix: &self.positive_prefix,
            show_thousands_grouping: self.show_thousands_grouping,
            notation: self.notation,
            rounding: self.rounding,
            negative: self.negative,
            symbols: self.symbols,
            exponent: self.exponent,
            unbounded: self.unbounded,
            zero: self.zero,
            overflow: self.overflow,
            no_integer: self.no_integer,
            twos_affixes: self.twos_affixes,
            size_in_bits: self.size_in_bits,
            float_bits: self.float_bits,
        }
    }
}

#[pymethods]
impl NumberFormat {
    /// Makes a format: each argument an attribute of XTCE's
    /// NumberFormat, its default the schema's, then the readings of the
    /// `--resolve-open` settings of NumberFormat, each `reject` by
    /// default, and the size a two's complement is taken at.
    ///
    /// # Arguments
    ///
    /// * `number_base`             - `Decimal`, `Hexadecimal`, `Octal`
    ///                               or `Binary`.
    /// * `minimum_fraction_digits` - The fewest fraction digits.
    /// * `maximum_fraction_digits` - The most, or `None` for no bound.
    /// * `minimum_integer_digits`  - The fewest integer digits.
    /// * `maximum_integer_digits`  - The most, or `None` for no bound.
    /// * `negative_suffix`         - After a negative value's digits.
    /// * `positive_suffix`         - After a positive value's digits.
    /// * `negative_prefix`         - Before a negative value's digits.
    /// * `positive_prefix`         - Before a positive value's digits.
    /// * `show_thousands_grouping` - Whether digits are grouped.
    /// * `notation`                - `normal`, `scientific` or
    ///                               `engineering`.
    /// * `rounding`                - `reject`, `half-even`, `half-up` or
    ///                               `truncate`.
    /// * `negative`                - `reject`, `sign-magnitude` or
    ///                               `twos-complement`.
    /// * `symbols`                 - `reject` or `period-comma-lower`.
    /// * `exponent`                - `reject` or `e-notation`.
    /// * `unbounded`               - `reject` or `shortest`.
    /// * `zero`                    - `reject` or `by-sign`.
    /// * `overflow`                - `reject`, `value-error` or
    ///                               `all-digits`.
    /// * `no_integer`              - `reject` or `bare-fraction`.
    /// * `twos_affixes`            - `reject` or `digits-only`.
    /// * `size_in_bits`            - The size a two's complement is
    ///                               taken at, 0 for none.
    /// * `float_bits`              - The size of the float a value is:
    ///                               32 for single precision, whose
    ///                               shortest digits then show.
    ///
    /// # Returns
    ///
    /// The format.
    ///
    /// # Errors
    ///
    /// `ValueError` for a name that isn't one of those listed.
    #[new]
    #[pyo3(signature = (
        number_base = "Decimal", minimum_fraction_digits = 0,
        maximum_fraction_digits = None, minimum_integer_digits = 1,
        maximum_integer_digits = None, negative_suffix = String::new(),
        positive_suffix = String::new(), negative_prefix = String::from("-"),
        positive_prefix = String::new(), show_thousands_grouping = false,
        notation = "normal", rounding = "reject", negative = "reject",
        symbols = "reject", exponent = "reject", unbounded = "reject",
        zero = "reject", overflow = "reject", no_integer = "reject",
        twos_affixes = "reject", size_in_bits = 0, float_bits = 64,
    ))]
    #[allow(clippy::too_many_arguments)] // Python's keyword arguments, flat
    fn new(
        number_base: &str,
        minimum_fraction_digits: u64,
        maximum_fraction_digits: Option<u64>,
        minimum_integer_digits: u64,
        maximum_integer_digits: Option<u64>,
        negative_suffix: String,
        positive_suffix: String,
        negative_prefix: String,
        positive_prefix: String,
        show_thousands_grouping: bool,
        notation: &str,
        rounding: &str,
        negative: &str,
        symbols: &str,
        exponent: &str,
        unbounded: &str,
        zero: &str,
        overflow: &str,
        no_integer: &str,
        twos_affixes: &str,
        size_in_bits: u32,
        float_bits: u32,
    ) -> PyResult<Self> {
        Ok(NumberFormat {
            number_base: named(
                "number_base",
                number_base,
                Radix::ALL,
                Radix::name,
                Radix::from_name,
            )?,
            minimum_fraction_digits,
            maximum_fraction_digits,
            minimum_integer_digits,
            maximum_integer_digits,
            negative_suffix,
            positive_suffix,
            negative_prefix,
            positive_prefix,
            show_thousands_grouping,
            notation: named(
                "notation",
                notation,
                Notation::ALL,
                Notation::name,
                Notation::from_name,
            )?,
            rounding: named(
                "rounding",
                rounding,
                FractionRounding::ALL,
                FractionRounding::name,
                FractionRounding::from_name,
            )?,
            negative: named(
                "negative",
                negative,
                NegativeBase::ALL,
                NegativeBase::name,
                NegativeBase::from_name,
            )?,
            symbols: named(
                "symbols",
                symbols,
                Symbols::ALL,
                Symbols::name,
                Symbols::from_name,
            )?,
            exponent: named(
                "exponent",
                exponent,
                ExponentForm::ALL,
                ExponentForm::name,
                ExponentForm::from_name,
            )?,
            unbounded: named(
                "unbounded",
                unbounded,
                UnboundedFraction::ALL,
                UnboundedFraction::name,
                UnboundedFraction::from_name,
            )?,
            zero: named(
                "zero",
                zero,
                ZeroSign::ALL,
                ZeroSign::name,
                ZeroSign::from_name,
            )?,
            overflow: named(
                "overflow",
                overflow,
                IntegerOverflow::ALL,
                IntegerOverflow::name,
                IntegerOverflow::from_name,
            )?,
            no_integer: named(
                "no_integer",
                no_integer,
                NoInteger::ALL,
                NoInteger::name,
                NoInteger::from_name,
            )?,
            twos_affixes: named(
                "twos_affixes",
                twos_affixes,
                TwosAffixes::ALL,
                TwosAffixes::name,
                TwosAffixes::from_name,
            )?,
            size_in_bits,
            float_bits,
        })
    }

    /// Shows a value as text, as the format asks.
    ///
    /// # Arguments
    ///
    /// * `value` - An integer (up to 128 bits) or a float.
    /// * `field` - The parameter or argument, for errors.
    ///
    /// # Returns
    ///
    /// The text.
    ///
    /// # Errors
    ///
    /// `PacketError` `Unformattable` where the format can't show the
    /// value (its message says why), `OutOfRange` for an integer beyond
    /// 128 bits or a negative value beyond its two's complement size,
    /// and `NoSpace` for a `minimum_integer_digits` or
    /// `minimum_fraction_digits` beyond a million.
    #[pyo3(signature = (value, field = "value"))]
    fn format(
        &self,
        value: &Bound<'_, PyAny>,
        field: &str,
    ) -> PyResult<String> {
        let py = value.py();
        let raise = |e: pk::PacketError| {
            let (_, why) = e.names();
            let mut what = vec![PyString::new(py, field).into_any()];
            if !why.is_empty() {
                // The reason, with the settings it names as the tcs-xtce
                // program's options, which generated code was made with.
                let why = setting::render(why, setting::Spelling::CommandLine);
                what.push(PyString::new(py, &why).into_any());
            }
            packet_error(py, e.kind(), &what)
        };
        let f = self.view();
        let affixes = [
            &self.negative_prefix,
            &self.negative_suffix,
            &self.positive_prefix,
            &self.positive_suffix,
        ];
        // The text's most bytes: the longest prefix and suffix, the
        // integer digits with a comma for each three, and the fraction
        // and its power of ten. A format that asks for over a million
        // digits is refused rather than made room for.
        let most = |n: u64| {
            usize::try_from(n)
                .ok()
                .filter(|&n| n <= 1_000_000)
                .ok_or_else(|| raise(pk::PacketError::NoSpace { field: F }))
        };
        let int = most(self.minimum_integer_digits)?.max(DIGITS_MAX);
        let frac = most(self.minimum_fraction_digits)?.max(DIGITS_MAX);
        let room = affixes.iter().map(|a| a.len()).sum::<usize>()
            + int
            + int / 3
            + frac
            + 32;
        let mut buf = vec![0u8; room];
        let n = if value.is_instance_of::<PyFloat>() {
            numfmt::format_float(&f, value.extract()?, F, &mut buf)
        } else if value.is_instance_of::<PyInt>() {
            if let Ok(v) = value.extract::<i128>() {
                numfmt::format_int(&f, v, F, &mut buf)
            } else if let Ok(v) = value.extract::<u128>() {
                numfmt::format_uint(&f, v, F, &mut buf)
            } else {
                Err(pk::PacketError::OutOfRange { field: F })
            }
        } else {
            numfmt::format_float(&f, value.extract()?, F, &mut buf)
        }
        .map_err(raise)?;
        buf.truncate(n);
        // The runtime writes UTF-8 only.
        String::from_utf8(buf).map_err(|e| PyValueError::new_err(e.to_string()))
    }
}

/// Adds the class to the module.
///
/// # Arguments
///
/// * `m` - The module.
///
/// # Errors
///
/// Fails if it can't be added.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<NumberFormat>()
}
