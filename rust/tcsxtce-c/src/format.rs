//! A value shown as text as its type's XTCE NumberFormat asks, on
//! [`tcsxtce::numfmt`]: the format as C lays it out, and the functions
//! that show integers and floats with it.

use core::ffi::{c_int, c_uint};

use safer_ffi::prelude::*;
use tcsxtce::numfmt::{
    self, FractionRounding, NegativeBase, Notation, NumberFormat, Radix,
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
/// `notation` scientific: not implemented.
pub const XTCE_PK_NOTATION_SCIENTIFIC: c_int = 1;
/// `notation` engineering: not implemented.
pub const XTCE_PK_NOTATION_ENGINEERING: c_int = 2;

/// `--resolve-open number-format-rounding:reject` and
/// `number-format-negative:reject`, `XTCE_PK_FORMAT_REJECT`.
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
    /// The size of the type's integer encoding, which a two's complement
    /// is taken at; 0 for none.
    pub size_in_bits: c_uint,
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
        size_in_bits: f.size_in_bits,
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
