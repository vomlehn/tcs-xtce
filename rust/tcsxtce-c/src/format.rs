//! A value shown as text as its type's XTCE NumberFormat asks, on
//! [`tcsxtce::numfmt`]: the format as C lays it out, and the functions
//! that show integers and floats with it.

use core::ffi::{c_int, c_uint};

use safer_ffi::prelude::*;
use tcsxtce::numfmt::{
    self, ExponentForm, FractionRounding, IntegerOverflow, NegativeBase,
    NoInteger, Notation, NumberFormat, Radix, Symbols, TwosAffixes,
    UnboundedFraction, ZeroSign,
};
use tcsxtce::packet::{PacketError, Result};

use crate::error::{give, xtce_pk_error, Name, FIELD};
use crate::int128::{xtce_i128, xtce_u128};

/// `numberBase` Decimal, `XTCE_PK_RADIX_DECIMAL`.
pub const XTCE_PK_RADIX_DECIMAL: c_int = 0;
/// `numberBase` Hexadecimal.
pub const XTCE_PK_RADIX_HEXADECIMAL: c_int = 1;
/// `numberBase` Octal.
pub const XTCE_PK_RADIX_OCTAL: c_int = 2;
/// `numberBase` Binary.
pub const XTCE_PK_RADIX_BINARY: c_int = 3;

/// `notation` normal, `XTCE_PK_NOTATION_NORMAL`.
pub const XTCE_PK_NOTATION_NORMAL: c_int = 0;
/// `notation` scientific.
pub const XTCE_PK_NOTATION_SCIENTIFIC: c_int = 1;
/// `notation` engineering.
pub const XTCE_PK_NOTATION_ENGINEERING: c_int = 2;

/// The `reject` reading of each `--resolve-open` setting of
/// NumberFormat, `XTCE_PK_FORMAT_REJECT`.
pub const XTCE_PK_FORMAT_REJECT: c_int = 0;
/// `number-format-rounding:half-even`.
pub const XTCE_PK_FORMAT_HALF_EVEN: c_int = 1;
/// `number-format-rounding:half-up`.
pub const XTCE_PK_FORMAT_HALF_UP: c_int = 2;
/// `number-format-rounding:truncate`.
pub const XTCE_PK_FORMAT_TRUNCATE: c_int = 3;
/// `number-format-negative:sign-magnitude`.
pub const XTCE_PK_FORMAT_SIGN_MAGNITUDE: c_int = 1;
/// `number-format-negative:twos-complement`.
pub const XTCE_PK_FORMAT_TWOS_COMPLEMENT: c_int = 2;
/// `number-format-symbols:period-comma-lower`.
pub const XTCE_PK_FORMAT_PERIOD_COMMA_LOWER: c_int = 1;
/// `number-format-exponent:e-notation`.
pub const XTCE_PK_FORMAT_E_NOTATION: c_int = 1;
/// `number-format-unbounded:shortest`.
pub const XTCE_PK_FORMAT_SHORTEST: c_int = 1;
/// `number-format-zero:by-sign`.
pub const XTCE_PK_FORMAT_BY_SIGN: c_int = 1;
/// `number-format-overflow:value-error`.
pub const XTCE_PK_FORMAT_VALUE_ERROR: c_int = 1;
/// `number-format-overflow:all-digits`.
pub const XTCE_PK_FORMAT_ALL_DIGITS: c_int = 2;
/// `number-format-no-integer:bare-fraction`.
pub const XTCE_PK_FORMAT_BARE_FRACTION: c_int = 1;
/// `number-format-twos-affixes:digits-only`.
pub const XTCE_PK_FORMAT_DIGITS_ONLY: c_int = 1;

/// A `maximumFractionDigits` or `maximumIntegerDigits` the document
/// leaves out: no upper bound, `XTCE_PK_NO_MAXIMUM`.
pub const XTCE_PK_NO_MAXIMUM: u64 = u64::MAX;

/// How a value is shown as text: an XTCE NumberFormat, as C lays it out,
/// with the readings of what XTCE leaves open about it. Generated code
/// gives one for each type whose ToString has one.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_pk_number_format {
    /// `numberBase`, an `XTCE_PK_RADIX_*`.
    pub number_base: c_int,
    /// `minimumFractionDigits`.
    pub minimum_fraction_digits: u64,
    /// `maximumFractionDigits`, or `XTCE_PK_NO_MAXIMUM`.
    pub maximum_fraction_digits: u64,
    /// `minimumIntegerDigits`.
    pub minimum_integer_digits: u64,
    /// `maximumIntegerDigits`, or `XTCE_PK_NO_MAXIMUM`.
    pub maximum_integer_digits: u64,
    /// `negativeSuffix`, a UTF-8 string, or NULL for none.
    pub negative_suffix: Name,
    /// `positiveSuffix`, a UTF-8 string, or NULL for none.
    pub positive_suffix: Name,
    /// `negativePrefix`, a UTF-8 string, or NULL for none.
    pub negative_prefix: Name,
    /// `positivePrefix`, a UTF-8 string, or NULL for none.
    pub positive_prefix: Name,
    /// `showThousandsGrouping`.
    pub show_thousands_grouping: bool,
    /// `notation`, an `XTCE_PK_NOTATION_*`.
    pub notation: c_int,
    /// `number-format-rounding`: `XTCE_PK_FORMAT_REJECT`,
    /// `XTCE_PK_FORMAT_HALF_EVEN`, `XTCE_PK_FORMAT_HALF_UP` or
    /// `XTCE_PK_FORMAT_TRUNCATE`.
    pub rounding: c_int,
    /// `number-format-negative`: `XTCE_PK_FORMAT_REJECT`,
    /// `XTCE_PK_FORMAT_SIGN_MAGNITUDE` or
    /// `XTCE_PK_FORMAT_TWOS_COMPLEMENT`.
    pub negative: c_int,
    /// `number-format-symbols`: `XTCE_PK_FORMAT_REJECT` or
    /// `XTCE_PK_FORMAT_PERIOD_COMMA_LOWER`.
    pub symbols: c_int,
    /// `number-format-exponent`: `XTCE_PK_FORMAT_REJECT` or
    /// `XTCE_PK_FORMAT_E_NOTATION`.
    pub exponent: c_int,
    /// `number-format-unbounded`: `XTCE_PK_FORMAT_REJECT` or
    /// `XTCE_PK_FORMAT_SHORTEST`.
    pub unbounded: c_int,
    /// `number-format-zero`: `XTCE_PK_FORMAT_REJECT` or
    /// `XTCE_PK_FORMAT_BY_SIGN`.
    pub zero: c_int,
    /// `number-format-overflow`: `XTCE_PK_FORMAT_REJECT`,
    /// `XTCE_PK_FORMAT_VALUE_ERROR` or `XTCE_PK_FORMAT_ALL_DIGITS`.
    pub overflow: c_int,
    /// `number-format-no-integer`: `XTCE_PK_FORMAT_REJECT` or
    /// `XTCE_PK_FORMAT_BARE_FRACTION`.
    pub no_integer: c_int,
    /// `number-format-twos-affixes`: `XTCE_PK_FORMAT_REJECT` or
    /// `XTCE_PK_FORMAT_DIGITS_ONLY`.
    pub twos_affixes: c_int,
    /// The size a two's complement is taken at: the type's integer
    /// encoding's, or under `number-format-twos-size:type-size` the
    /// type's own `sizeInBits`; 0 for none.
    pub size_in_bits: c_uint,
    /// The size of the float a value is: 32 where it is single
    /// precision, whose shortest digits `number-format-unbounded:shortest`
    /// then shows; 64 otherwise.
    pub float_bits: c_uint,
}

/// Gives a C string of the format as Rust's.
///
/// # Arguments
///
/// * `s` - The string, or NULL.
///
/// # Returns
///
/// The text, empty for NULL.
///
/// # Errors
///
/// `InvalidString` if it isn't UTF-8.
fn text(s: Name) -> Result<&'static str> {
    match s {
        None => Ok(""),
        Some(s) => core::str::from_utf8(s.to_bytes())
            .map_err(|_| PacketError::InvalidString { field: FIELD }),
    }
}

/// Gives the reading of a `--resolve-open` setting a C code gives: its
/// place among the setting's readings, as the `XTCE_PK_FORMAT_*`
/// constants number them.
///
/// # Arguments
///
/// * `code` - The code.
/// * `all`  - The setting's readings, in order.
///
/// # Returns
///
/// The reading.
///
/// # Errors
///
/// `InvalidValue` for a code no constant gives.
fn reading<T: Copy>(code: c_int, all: &[T]) -> Result<T> {
    usize::try_from(code)
        .ok()
        .and_then(|i| all.get(i).copied())
        .ok_or(PacketError::InvalidValue { field: FIELD })
}

/// Gives C's format as the Rust runtime's.
///
/// # Arguments
///
/// * `f` - The format.
///
/// # Returns
///
/// The format.
///
/// # Errors
///
/// `InvalidValue` for a code no constant gives, and `InvalidString` for
/// a prefix or suffix that isn't UTF-8.
fn rust_format(f: &xtce_pk_number_format) -> Result<NumberFormat<'static>> {
    let bad = PacketError::InvalidValue { field: FIELD };
    let most = |m: u64| (m != XTCE_PK_NO_MAXIMUM).then_some(m);
    Ok(NumberFormat {
        number_base: match f.number_base {
            XTCE_PK_RADIX_DECIMAL => Radix::Decimal,
            XTCE_PK_RADIX_HEXADECIMAL => Radix::Hexadecimal,
            XTCE_PK_RADIX_OCTAL => Radix::Octal,
            XTCE_PK_RADIX_BINARY => Radix::Binary,
            _ => return Err(bad),
        },
        minimum_fraction_digits: f.minimum_fraction_digits,
        maximum_fraction_digits: most(f.maximum_fraction_digits),
        minimum_integer_digits: f.minimum_integer_digits,
        maximum_integer_digits: most(f.maximum_integer_digits),
        negative_suffix: text(f.negative_suffix)?,
        positive_suffix: text(f.positive_suffix)?,
        negative_prefix: text(f.negative_prefix)?,
        positive_prefix: text(f.positive_prefix)?,
        show_thousands_grouping: f.show_thousands_grouping,
        notation: match f.notation {
            XTCE_PK_NOTATION_NORMAL => Notation::Normal,
            XTCE_PK_NOTATION_SCIENTIFIC => Notation::Scientific,
            XTCE_PK_NOTATION_ENGINEERING => Notation::Engineering,
            _ => return Err(bad),
        },
        rounding: match f.rounding {
            XTCE_PK_FORMAT_REJECT => FractionRounding::Reject,
            XTCE_PK_FORMAT_HALF_EVEN => FractionRounding::HalfEven,
            XTCE_PK_FORMAT_HALF_UP => FractionRounding::HalfUp,
            XTCE_PK_FORMAT_TRUNCATE => FractionRounding::Truncate,
            _ => return Err(bad),
        },
        negative: match f.negative {
            XTCE_PK_FORMAT_REJECT => NegativeBase::Reject,
            XTCE_PK_FORMAT_SIGN_MAGNITUDE => NegativeBase::SignMagnitude,
            XTCE_PK_FORMAT_TWOS_COMPLEMENT => NegativeBase::TwosComplement,
            _ => return Err(bad),
        },
        symbols: reading(f.symbols, Symbols::ALL)?,
        exponent: reading(f.exponent, ExponentForm::ALL)?,
        unbounded: reading(f.unbounded, UnboundedFraction::ALL)?,
        zero: reading(f.zero, ZeroSign::ALL)?,
        overflow: reading(f.overflow, IntegerOverflow::ALL)?,
        no_integer: reading(f.no_integer, NoInteger::ALL)?,
        twos_affixes: reading(f.twos_affixes, TwosAffixes::ALL)?,
        size_in_bits: f.size_in_bits,
        float_bits: f.float_bits,
    })
}

/// Shows a value with C's format, with a NUL after the text.
///
/// # Arguments
///
/// * `f`    - The format.
/// * `show` - Shows the value with the Rust format into a buffer.
/// * `buf`  - Where the text and its NUL go.
///
/// # Returns
///
/// The text's length, without the NUL.
///
/// # Errors
///
/// As [`rust_format`] and `show`; `NoSpace` where `buf` can't hold the
/// text and its NUL.
fn shown(
    f: &xtce_pk_number_format,
    show: impl FnOnce(&NumberFormat<'_>, &mut [u8]) -> Result<usize>,
    buf: &mut [u8],
) -> Result<usize> {
    let format = rust_format(f)?;
    let room = buf.len().saturating_sub(1);
    let n = show(&format, &mut buf[..room])?;
    *buf.get_mut(n)
        .ok_or(PacketError::NoSpace { field: FIELD })? = 0;
    Ok(n)
}

/// Shows a signed integer as text, as a NumberFormat asks, with a NUL
/// after it.
///
/// # Arguments
///
/// * `fmt` - The format.
/// * `v`   - The value.
/// * `f`   - The parameter or argument, for the error.
/// * `err` - The error to fill in, or NULL.
/// * `buf` - Where the text goes.
/// * `len` - Filled in with the text's length, without the NUL.
///
/// # Returns
///
/// 0; `XTCE_PK_UNFORMATTABLE` if the format can't show the value (the
/// error's detail says why); `XTCE_PK_OUT_OF_RANGE` for a negative value
/// beyond its two's complement size; `XTCE_PK_NO_SPACE` if `buf` is too
/// small; `XTCE_PK_INVALID_VALUE` or `XTCE_PK_INVALID_STRING` for a format
/// that isn't valid.
#[ffi_export]
pub fn xtce_pk_format_int(
    fmt: &xtce_pk_number_format,
    v: i64,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    mut buf: c_slice::Mut<'_, u8>,
    len: &mut usize,
) -> c_int {
    let got = shown(
        fmt,
        |n, out| numfmt::format_int(n, v.into(), FIELD, out),
        &mut buf,
    );
    give(err, got, f, len)
}

/// Shows an unsigned integer as text, as `xtce_pk_format_int` shows a
/// signed one.
///
/// # Arguments
///
/// * `fmt` - The format.
/// * `v`   - The value.
/// * `f`   - The parameter or argument, for the error.
/// * `err` - The error to fill in, or NULL.
/// * `buf` - Where the text goes.
/// * `len` - Filled in with the text's length, without the NUL.
///
/// # Returns
///
/// As `xtce_pk_format_int`.
#[ffi_export]
pub fn xtce_pk_format_uint(
    fmt: &xtce_pk_number_format,
    v: u64,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    mut buf: c_slice::Mut<'_, u8>,
    len: &mut usize,
) -> c_int {
    let got = shown(
        fmt,
        |n, out| numfmt::format_uint(n, v.into(), FIELD, out),
        &mut buf,
    );
    give(err, got, f, len)
}

/// Shows a signed 128-bit integer as text, as `xtce_pk_format_int` shows
/// a 64-bit one.
///
/// # Arguments
///
/// * `fmt` - The format.
/// * `v`   - The value.
/// * `f`   - The parameter or argument, for the error.
/// * `err` - The error to fill in, or NULL.
/// * `buf` - Where the text goes.
/// * `len` - Filled in with the text's length, without the NUL.
///
/// # Returns
///
/// As `xtce_pk_format_int`.
#[ffi_export]
pub fn xtce_pk_format_i128(
    fmt: &xtce_pk_number_format,
    v: xtce_i128,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    mut buf: c_slice::Mut<'_, u8>,
    len: &mut usize,
) -> c_int {
    let got = shown(
        fmt,
        |n, out| numfmt::format_int(n, v.into(), FIELD, out),
        &mut buf,
    );
    give(err, got, f, len)
}

/// Shows an unsigned 128-bit integer as text, as `xtce_pk_format_int`
/// shows a 64-bit one.
///
/// # Arguments
///
/// * `fmt` - The format.
/// * `v`   - The value.
/// * `f`   - The parameter or argument, for the error.
/// * `err` - The error to fill in, or NULL.
/// * `buf` - Where the text goes.
/// * `len` - Filled in with the text's length, without the NUL.
///
/// # Returns
///
/// As `xtce_pk_format_int`.
#[ffi_export]
pub fn xtce_pk_format_u128(
    fmt: &xtce_pk_number_format,
    v: xtce_u128,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    mut buf: c_slice::Mut<'_, u8>,
    len: &mut usize,
) -> c_int {
    let got = shown(
        fmt,
        |n, out| numfmt::format_uint(n, v.into(), FIELD, out),
        &mut buf,
    );
    give(err, got, f, len)
}

/// Shows a float as text, as a NumberFormat asks, with a NUL after it.
///
/// # Arguments
///
/// * `fmt` - The format.
/// * `x`   - The value.
/// * `f`   - The parameter or argument, for the error.
/// * `err` - The error to fill in, or NULL.
/// * `buf` - Where the text goes.
/// * `len` - Filled in with the text's length, without the NUL.
///
/// # Returns
///
/// As `xtce_pk_format_int`.
#[ffi_export]
pub fn xtce_pk_format_float(
    fmt: &xtce_pk_number_format,
    x: f64,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    mut buf: c_slice::Mut<'_, u8>,
    len: &mut usize,
) -> c_int {
    let got = shown(
        fmt,
        |n, out| numfmt::format_float(n, x, FIELD, out),
        &mut buf,
    );
    give(err, got, f, len)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Gives a reading's place among its setting's, as the C bridge reads
    /// a code.
    ///
    /// # Arguments
    ///
    /// * `all`  - The setting's readings, in order.
    /// * `name` - Gives a reading's name.
    /// * `n`    - The reading's name.
    ///
    /// # Returns
    ///
    /// Its place.
    fn place<T: Copy>(
        all: &[T],
        name: fn(T) -> &'static str,
        n: &str,
    ) -> c_int {
        all.iter().position(|v| name(*v) == n).unwrap() as c_int
    }

    #[test]
    fn each_constant_is_its_readings_place() {
        for (code, want) in [
            (
                XTCE_PK_FORMAT_REJECT,
                place(Symbols::ALL, Symbols::name, "reject"),
            ),
            (
                XTCE_PK_FORMAT_PERIOD_COMMA_LOWER,
                place(Symbols::ALL, Symbols::name, "period-comma-lower"),
            ),
            (
                XTCE_PK_FORMAT_E_NOTATION,
                place(ExponentForm::ALL, ExponentForm::name, "e-notation"),
            ),
            (
                XTCE_PK_FORMAT_SHORTEST,
                place(
                    UnboundedFraction::ALL,
                    UnboundedFraction::name,
                    "shortest",
                ),
            ),
            (
                XTCE_PK_FORMAT_BY_SIGN,
                place(ZeroSign::ALL, ZeroSign::name, "by-sign"),
            ),
            (
                XTCE_PK_FORMAT_VALUE_ERROR,
                place(
                    IntegerOverflow::ALL,
                    IntegerOverflow::name,
                    "value-error",
                ),
            ),
            (
                XTCE_PK_FORMAT_ALL_DIGITS,
                place(
                    IntegerOverflow::ALL,
                    IntegerOverflow::name,
                    "all-digits",
                ),
            ),
            (
                XTCE_PK_FORMAT_BARE_FRACTION,
                place(NoInteger::ALL, NoInteger::name, "bare-fraction"),
            ),
            (
                XTCE_PK_FORMAT_DIGITS_ONLY,
                place(TwosAffixes::ALL, TwosAffixes::name, "digits-only"),
            ),
        ] {
            assert_eq!(code, want);
        }
    }
}
