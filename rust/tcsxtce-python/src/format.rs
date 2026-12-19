//! A value shown as text as its type's XTCE NumberFormat asks, on
//! `tcsxtce::numfmt`: the format as a Python class, which generated code
//! makes once for each type whose ToString has one, and which shows
//! integers and floats.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyFloat, PyInt, PyString};

use tcsxtce::numfmt::{
    self, FractionRounding, NegativeBase, Notation, NumberFormat as Format,
    Radix,
};
use tcsxtce::packet as pk;
use tcsxtce::setting;

use crate::{packet_error, F};

/// The most digits the text of a value can need beyond those its
/// `minimumIntegerDigits` asks for: the 1024 binary digits of the largest
/// double's integer part, with room to spare.
const DIGITS_MAX: usize = 1100;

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
    /// The size of the type's integer encoding, 0 for none.
    size_in_bits: u32,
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
            size_in_bits: self.size_in_bits,
        }
    }
}

#[pymethods]
impl NumberFormat {
    /// Makes a format: each argument an attribute of XTCE's
    /// NumberFormat, its default the schema's, then the readings of
    /// `--resolve-open number-format-rounding` and
    /// `number-format-negative`, and the size of the type's integer
    /// encoding.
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
    /// * `size_in_bits`            - The size of the type's integer
    ///                               encoding, 0 for none.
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
        size_in_bits = 0,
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
        size_in_bits: u32,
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
            size_in_bits,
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
    /// and `NoSpace` for a `minimum_integer_digits` beyond a million.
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
        // The text's most bytes: the longest prefix and suffix and the
        // digits. A format that asks for over a million digits is refused
        // rather than made room for.
        let least = usize::try_from(self.minimum_integer_digits)
            .ok()
            .filter(|&n| n <= 1_000_000)
            .ok_or_else(|| raise(pk::PacketError::NoSpace { field: F }))?;
        let room = affixes.iter().map(|a| a.len()).sum::<usize>()
            + least.max(DIGITS_MAX);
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
