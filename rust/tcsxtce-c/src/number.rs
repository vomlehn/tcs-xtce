//! Integers and floats: their encodings, rounding and conversions, on
//! [`tcsxtce::packet`].

use core::ffi::{c_int, c_uint};

use safer_ffi::prelude::*;
use tcsxtce::packet::{self, FloatFormat, IntEncoding, Rounding};

use crate::error::{give, xtce_pk_error, Name, FIELD};
use crate::text::copy_text;

/// An unsigned integer, `XTCE_PK_UNSIGNED`.
pub const XTCE_PK_UNSIGNED: c_int = 0;
/// A two's complement integer.
pub const XTCE_PK_TWOS_COMPLEMENT: c_int = 1;
/// A sign-magnitude integer.
pub const XTCE_PK_SIGN_MAGNITUDE: c_int = 2;
/// A ones' complement integer.
pub const XTCE_PK_ONES_COMPLEMENT: c_int = 3;

/// Rounding half away from zero, `XTCE_PK_ROUND_HALF_AWAY`.
pub const XTCE_PK_ROUND_HALF_AWAY: c_int = 0;
/// Rounding half up.
pub const XTCE_PK_ROUND_HALF_UP: c_int = 1;
/// Rounding towards zero.
pub const XTCE_PK_ROUND_TRUNC: c_int = 2;
/// Rounding half to even, IEEE 754's default.
pub const XTCE_PK_ROUND_HALF_EVEN: c_int = 3;

/// IEEE 754 floats, `XTCE_PK_IEEE`.
pub const XTCE_PK_IEEE: c_int = 0;
/// MIL-STD-1750A floats.
pub const XTCE_PK_MIL1750A: c_int = 1;
/// DEC floats.
pub const XTCE_PK_DEC: c_int = 2;
/// IBM hexadecimal floats.
pub const XTCE_PK_IBM: c_int = 3;
/// TI TMS320C3x floats.
pub const XTCE_PK_TI: c_int = 4;

/// Gives the encoding of an integer that is read, as C's
/// `xtce_pk_to_signed` takes it: any other number reads as unsigned.
///
/// # Arguments
///
/// * `enc` - An `XTCE_PK_*` integer encoding.
///
/// # Returns
///
/// The encoding.
fn read_encoding(enc: c_int) -> IntEncoding {
    match enc {
        XTCE_PK_TWOS_COMPLEMENT => IntEncoding::TwosComplement,
        XTCE_PK_SIGN_MAGNITUDE => IntEncoding::SignMagnitude,
        XTCE_PK_ONES_COMPLEMENT => IntEncoding::OnesComplement,
        _ => IntEncoding::Unsigned,
    }
}

/// Gives the encoding of an integer that is written, as C's
/// `xtce_pk_from_signed` takes it: any other number writes as ones'
/// complement.
///
/// # Arguments
///
/// * `enc` - An `XTCE_PK_*` integer encoding.
///
/// # Returns
///
/// The encoding.
pub(crate) fn write_encoding(enc: c_int) -> IntEncoding {
    match enc {
        XTCE_PK_UNSIGNED => IntEncoding::Unsigned,
        XTCE_PK_TWOS_COMPLEMENT => IntEncoding::TwosComplement,
        XTCE_PK_SIGN_MAGNITUDE => IntEncoding::SignMagnitude,
        _ => IntEncoding::OnesComplement,
    }
}

/// Gives a rounding mode: any other number rounds half away from zero.
///
/// # Arguments
///
/// * `mode` - An `XTCE_PK_ROUND_*` mode.
///
/// # Returns
///
/// The mode.
pub(crate) fn rounding(mode: c_int) -> Rounding {
    match mode {
        XTCE_PK_ROUND_HALF_UP => Rounding::HalfUp,
        XTCE_PK_ROUND_TRUNC => Rounding::Trunc,
        XTCE_PK_ROUND_HALF_EVEN => Rounding::HalfEven,
        _ => Rounding::HalfAway,
    }
}

/// Gives a float format: any other number is TI's.
///
/// # Arguments
///
/// * `fmt` - An `XTCE_PK_*` float format.
///
/// # Returns
///
/// The format.
fn float_format(fmt: c_int) -> FloatFormat {
    match fmt {
        XTCE_PK_IEEE => FloatFormat::Ieee,
        XTCE_PK_MIL1750A => FloatFormat::Mil1750a,
        XTCE_PK_DEC => FloatFormat::Dec,
        XTCE_PK_IBM => FloatFormat::Ibm,
        _ => FloatFormat::Ti,
    }
}

/// Joins the two halves of a 128-bit value.
///
/// # Arguments
///
/// * `hi` - The high 64 bits.
/// * `lo` - The low 64 bits.
///
/// # Returns
///
/// The value.
fn join(hi: u64, lo: u64) -> u128 {
    (u128::from(hi) << 64) | u128::from(lo)
}

/// Splits a 128-bit value into its halves.
///
/// # Arguments
///
/// * `v`  - The value.
/// * `hi` - Filled in with its high 64 bits.
/// * `lo` - Filled in with its low 64 bits.
fn split(v: u128, hi: &mut u64, lo: &mut u64) {
    *hi = (v >> 64) as u64;
    *lo = v as u64;
}

/// Gets the value of a raw integer field.
///
/// # Arguments
///
/// * `raw`  - The field, in its low `bits` bits.
/// * `bits` - The field's size in bits, 1 to 64.
/// * `enc`  - Its integer encoding (`XTCE_PK_UNSIGNED` and so on).
///
/// # Returns
///
/// The field's value; an unsigned field's value as it is.
#[ffi_export]
pub fn xtce_pk_to_signed(raw: u64, bits: c_uint, enc: c_int) -> i64 {
    packet::to_signed(raw, bits, read_encoding(enc))
}

/// Reads a signed integer type's value held as text, in the lexical form
/// of `xs:integer` (`--resolve-open number-text:decimal-text`).
///
/// # Arguments
///
/// * `text` - The text, all of it the number.
/// * `bits` - The type's size in bits, 1 to 64.
/// * `f`    - The field, for the error.
/// * `err`  - The error to fill in, or NULL.
/// * `out`  - Filled in with the value.
///
/// # Returns
///
/// 0, `XTCE_PK_INVALID_VALUE` if the text isn't of that form, or
/// `XTCE_PK_OUT_OF_RANGE` if the type can't hold its value.
#[ffi_export]
pub fn xtce_pk_int_from_text(
    text: c_slice::Ref<'_, u8>,
    bits: c_uint,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut i64,
) -> c_int {
    let got = packet::int_from_text(text.as_slice(), bits, true, FIELD);
    give(err, got.map(|v| v as i64), f, out)
}

/// Reads an unsigned integer type's value held as text, as
/// `xtce_pk_int_from_text` reads a signed one's.
///
/// # Arguments
///
/// * `text` - The text, all of it the number.
/// * `bits` - The type's size in bits, 1 to 64.
/// * `f`    - The field, for the error.
/// * `err`  - The error to fill in, or NULL.
/// * `out`  - Filled in with the value.
///
/// # Returns
///
/// 0, `XTCE_PK_INVALID_VALUE` if the text isn't of that form, or
/// `XTCE_PK_OUT_OF_RANGE` if the type can't hold its value.
#[ffi_export]
pub fn xtce_pk_uint_from_text(
    text: c_slice::Ref<'_, u8>,
    bits: c_uint,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut u64,
) -> c_int {
    let got = packet::int_from_text(text.as_slice(), bits, false, FIELD);
    give(err, got.map(|v| v as u64), f, out)
}

/// Reads a float type's value held as text, in the lexical form of
/// `xs:double` (`--resolve-open number-text:decimal-text`).
///
/// # Arguments
///
/// * `text` - The text, all of it the number.
/// * `f`    - The field, for the error.
/// * `err`  - The error to fill in, or NULL.
/// * `out`  - Filled in with the value.
///
/// # Returns
///
/// 0, `XTCE_PK_INVALID_VALUE` if the text isn't of that form, or
/// `XTCE_PK_OUT_OF_RANGE` if it is a finite number too large for a
/// double.
#[ffi_export]
pub fn xtce_pk_float_from_text(
    text: c_slice::Ref<'_, u8>,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut f64,
) -> c_int {
    give(err, packet::float_from_text(text.as_slice(), FIELD), f, out)
}

/// Writes a signed integer type's value as text, in the canonical form of
/// `xs:integer`, with a NUL after it.
///
/// # Arguments
///
/// * `v`    - The value.
/// * `bits` - The type's size in bits, 1 to 64.
/// * `f`    - The field, for the error.
/// * `err`  - The error to fill in, or NULL.
/// * `buf`  - Where the text goes; `XTCE_PK_NUMBER_TEXT_MAX` bytes always
///            hold it.
/// * `len`  - Filled in with the text's length, without the NUL.
///
/// # Returns
///
/// 0, or `XTCE_PK_OUT_OF_RANGE` if the type can't hold `v`.
#[ffi_export]
pub fn xtce_pk_int_to_text(
    v: i64,
    bits: c_uint,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    mut buf: c_slice::Mut<'_, u8>,
    len: &mut usize,
) -> c_int {
    let mut room = [0u8; packet::NUMBER_TEXT_MAX];
    let got = packet::int_to_text(v.into(), bits, true, FIELD, &mut room)
        .map(|t| copy_text(t.as_bytes(), &mut buf));
    give(err, got, f, len)
}

/// Writes an unsigned integer type's value as text, as
/// `xtce_pk_int_to_text` writes a signed one's.
///
/// # Arguments
///
/// * `v`    - The value.
/// * `bits` - The type's size in bits, 1 to 64.
/// * `f`    - The field, for the error.
/// * `err`  - The error to fill in, or NULL.
/// * `buf`  - Where the text goes; `XTCE_PK_NUMBER_TEXT_MAX` bytes always
///            hold it.
/// * `len`  - Filled in with the text's length, without the NUL.
///
/// # Returns
///
/// 0, or `XTCE_PK_OUT_OF_RANGE` if the type can't hold `v`.
#[ffi_export]
pub fn xtce_pk_uint_to_text(
    v: u64,
    bits: c_uint,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    mut buf: c_slice::Mut<'_, u8>,
    len: &mut usize,
) -> c_int {
    let mut room = [0u8; packet::NUMBER_TEXT_MAX];
    let got = packet::int_to_text(v.into(), bits, false, FIELD, &mut room)
        .map(|t| copy_text(t.as_bytes(), &mut buf));
    give(err, got, f, len)
}

/// Writes a float type's value as text, in the canonical form of
/// `xs:double`, with a NUL after it.
///
/// # Arguments
///
/// * `x`   - The value.
/// * `buf` - Where the text goes; `XTCE_PK_NUMBER_TEXT_MAX` bytes always
///           hold it.
///
/// # Returns
///
/// The text's length, without the NUL.
#[ffi_export]
pub fn xtce_pk_float_to_text(x: f64, mut buf: c_slice::Mut<'_, u8>) -> usize {
    let mut room = [0u8; packet::NUMBER_TEXT_MAX];
    copy_text(packet::float_to_text(x, &mut room).as_bytes(), &mut buf)
}

/// Makes the raw field of an unsigned value.
///
/// # Arguments
///
/// * `v`    - The value.
/// * `bits` - The field's size in bits, 1 to 64.
/// * `f`    - The field, for the error.
/// * `err`  - The error to fill in, or NULL.
/// * `out`  - Filled in with the raw field.
///
/// # Returns
///
/// 0, or `XTCE_PK_OUT_OF_RANGE` if `v` doesn't fit in `bits` bits.
#[ffi_export]
pub fn xtce_pk_from_unsigned(
    v: u64,
    bits: c_uint,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut u64,
) -> c_int {
    give(err, packet::from_unsigned(v, bits, FIELD), f, out)
}

/// Makes the raw field of a signed value in an integer encoding.
///
/// # Arguments
///
/// * `v`    - The value.
/// * `bits` - The field's size in bits, 1 to 64.
/// * `enc`  - The field's integer encoding.
/// * `f`    - The field, for the error.
/// * `err`  - The error to fill in, or NULL.
/// * `out`  - Filled in with the raw field, in its low `bits` bits.
///
/// # Returns
///
/// 0, or `XTCE_PK_OUT_OF_RANGE` if the encoding can't hold `v`.
#[ffi_export]
pub fn xtce_pk_from_signed(
    v: i64,
    bits: c_uint,
    enc: c_int,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut u64,
) -> c_int {
    let got = packet::from_signed(v, bits, write_encoding(enc), FIELD);
    give(err, got, f, out)
}

/// Gets the value of a raw integer field as a double.
///
/// # Arguments
///
/// * `raw`  - The field, in its low `bits` bits.
/// * `bits` - The field's size in bits, 1 to 64.
/// * `enc`  - Its integer encoding.
///
/// # Returns
///
/// The value.
#[ffi_export]
pub fn xtce_pk_int_to_double(raw: u64, bits: c_uint, enc: c_int) -> f64 {
    match enc {
        XTCE_PK_UNSIGNED => {
            packet::int_to_f64(raw, bits, IntEncoding::Unsigned)
        }
        // Any other number reads as C's xtce_pk_to_signed reads it.
        _ => xtce_pk_to_signed(raw, bits, enc) as f64,
    }
}

/// Rounds a value to an integer.
///
/// # Arguments
///
/// * `x`    - The value.
/// * `mode` - How: an `XTCE_PK_ROUND_*` mode.
///
/// # Returns
///
/// The integer, as a double; an infinity or NaN stays one. A value that
/// rounds below 0 stays below 0.
#[ffi_export]
pub fn xtce_pk_rounded(x: f64, mode: c_int) -> f64 {
    packet::rounded(x, rounding(mode))
}

/// Rounds an engineering value to a raw integer field.
///
/// # Arguments
///
/// * `x`    - The engineering value, after any inverse calibrator.
/// * `bits` - The field's size in bits, 1 to 64.
/// * `enc`  - Its integer encoding.
/// * `mode` - How it is rounded.
/// * `f`    - The field, for the error.
/// * `err`  - The error to fill in, or NULL.
/// * `out`  - Filled in with the raw field.
///
/// # Returns
///
/// 0, or `XTCE_PK_OUT_OF_RANGE` unless the field holds the rounded value;
/// for an unsigned field, under every rounding, if it rounds below 0.
#[ffi_export]
pub fn xtce_pk_double_to_int(
    x: f64,
    bits: c_uint,
    enc: c_int,
    mode: c_int,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut u64,
) -> c_int {
    let got =
        packet::f64_to_int(x, bits, write_encoding(enc), FIELD, rounding(mode));
    give(err, got, f, out)
}

/// Gets the value of a BCD field.
///
/// # Arguments
///
/// * `raw`    - The field, in its low `bits` bits.
/// * `bits`   - The field's size in bits.
/// * `packed` - Whether it is packed BCD.
/// * `f`      - The field, for the error.
/// * `err`    - The error to fill in, or NULL.
/// * `out`    - Filled in with the value.
///
/// # Returns
///
/// 0, or `XTCE_PK_INVALID_VALUE` for bits that are not BCD.
#[ffi_export]
pub fn xtce_pk_bcd_decode(
    raw: u64,
    bits: c_uint,
    packed: bool,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut u64,
) -> c_int {
    give(err, packet::bcd_decode(raw, bits, packed, FIELD), f, out)
}

/// Makes the BCD field holding a value.
///
/// # Arguments
///
/// * `v`      - The value.
/// * `bits`   - The field's size in bits.
/// * `packed` - Whether it is packed BCD.
/// * `f`      - The field, for the error.
/// * `err`    - The error to fill in, or NULL.
/// * `out`    - Filled in with the field.
///
/// # Returns
///
/// 0, or `XTCE_PK_OUT_OF_RANGE` unless the field's digits hold `v`.
#[ffi_export]
pub fn xtce_pk_bcd_encode(
    v: u64,
    bits: c_uint,
    packed: bool,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut u64,
) -> c_int {
    give(err, packet::bcd_encode(v, bits, packed, FIELD), f, out)
}

/// Rounds a calibrated value to an integer in a range.
///
/// # Arguments
///
/// * `y`    - The calibrated value.
/// * `lo`   - The smallest integer allowed.
/// * `lim`  - The integer just above the largest allowed.
/// * `mode` - How it is rounded.
/// * `f`    - The field, for the error.
/// * `err`  - The error to fill in, or NULL.
/// * `out`  - Filled in with the rounded value.
///
/// # Returns
///
/// 0, or `XTCE_PK_OUT_OF_RANGE`.
#[ffi_export]
pub fn xtce_pk_round_to_int(
    y: f64,
    lo: f64,
    lim: f64,
    mode: c_int,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut f64,
) -> c_int {
    let got = packet::round_to_int(y, lo, lim, FIELD, rounding(mode));
    give(err, got, f, out)
}

/// Compares two unsigned integers.
///
/// # Arguments
///
/// * `a` - The first.
/// * `b` - The second.
///
/// # Returns
///
/// -1, 0 or 1 as `a` is less than, equal to or greater than `b`.
#[ffi_export]
pub fn xtce_pk_cmp_u(a: u64, b: u64) -> c_int {
    a.cmp(&b) as c_int
}

/// Compares two signed integers.
///
/// # Arguments
///
/// * `a` - The first.
/// * `b` - The second.
///
/// # Returns
///
/// -1, 0 or 1 as `a` is less than, equal to or greater than `b`.
#[ffi_export]
pub fn xtce_pk_cmp_i(a: i64, b: i64) -> c_int {
    a.cmp(&b) as c_int
}

/// Compares a signed integer with an unsigned one.
///
/// # Arguments
///
/// * `a` - The signed one.
/// * `b` - The unsigned one.
///
/// # Returns
///
/// -1, 0 or 1 as `a` is less than, equal to or greater than `b`.
#[ffi_export]
pub fn xtce_pk_cmp_iu(a: i64, b: u64) -> c_int {
    i128::from(a).cmp(&i128::from(b)) as c_int
}

/// Compares an unsigned integer with a signed one.
///
/// # Arguments
///
/// * `a` - The unsigned one.
/// * `b` - The signed one.
///
/// # Returns
///
/// -1, 0 or 1 as `a` is less than, equal to or greater than `b`.
#[ffi_export]
pub fn xtce_pk_cmp_ui(a: u64, b: i64) -> c_int {
    i128::from(a).cmp(&i128::from(b)) as c_int
}

/// Gives what a comparison of an integer with a float gives as an int, as
/// the `xtce_pk_cmp_*` functions do, with 2 for unordered.
///
/// # Arguments
///
/// * `o` - How the integer compares with the float; `None` for a NaN.
///
/// # Returns
///
/// -1, 0, 1, or 2 for `None`.
fn int_float(o: Option<core::cmp::Ordering>) -> c_int {
    o.map_or(2, |o| o as c_int)
}

/// Compares a signed integer with a float exactly, as their values
/// compare (`--resolve-open compare-kinds:numeric`, undefined 79).
///
/// # Arguments
///
/// * `a` - The integer.
/// * `b` - The float.
///
/// # Returns
///
/// -1, 0 or 1 as `a` is less than, equal to or greater than `b`; 2 if
/// `b` is NaN.
#[ffi_export]
pub fn xtce_pk_cmp_if(a: i64, b: f64) -> c_int {
    int_float(tcsxtce::packet::cmp_int_float(i128::from(a), b))
}

/// Compares an unsigned integer with a float exactly, as
/// `xtce_pk_cmp_if` does.
///
/// # Arguments
///
/// * `a` - The integer.
/// * `b` - The float.
///
/// # Returns
///
/// -1, 0 or 1 as `a` is less than, equal to or greater than `b`; 2 if
/// `b` is NaN.
#[ffi_export]
pub fn xtce_pk_cmp_uf(a: u64, b: f64) -> c_int {
    int_float(tcsxtce::packet::cmp_int_float(i128::from(a), b))
}

/// Gets the value of a raw IEEE 754 binary32 or binary64 field.
///
/// # Arguments
///
/// * `raw`  - The field, in its low `bits` bits.
/// * `bits` - 32, or anything else for 64.
///
/// # Returns
///
/// The value.
#[ffi_export]
pub fn xtce_pk_float_from_raw(raw: u64, bits: c_uint) -> f64 {
    packet::float_from_raw(raw, bits)
}

/// Makes the raw IEEE 754 binary32 or binary64 field of a value.
///
/// # Arguments
///
/// * `x`    - The value; for 32 bits, rounded to nearest, ties to even.
/// * `bits` - 32, or anything else for 64.
///
/// # Returns
///
/// The raw field, in its low `bits` bits.
#[ffi_export]
pub fn xtce_pk_float_to_raw(x: f64, bits: c_uint) -> u64 {
    packet::float_to_raw(x, bits)
}

/// Refuses a finite value that an IEEE 754 encoding would hold as an
/// infinity, as `--resolve-open float-overflow:reject` refuses it.
///
/// # Arguments
///
/// * `x`    - The value, as it is to be encoded.
/// * `bits` - The IEEE encoding's size in bits.
/// * `f`    - The field, for the error.
/// * `err`  - The error to fill in, or NULL.
/// * `out`  - Filled in with the value, unchanged.
///
/// # Returns
///
/// 0, or `XTCE_PK_OUT_OF_RANGE` if `x` is finite and the encoding holds
/// it as an infinity.
#[ffi_export]
pub fn xtce_pk_float_fit(
    x: f64,
    bits: c_uint,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut f64,
) -> c_int {
    give(err, packet::float_fit(x, bits, FIELD), f, out)
}

/// Counts the leading zero bits of a value.
///
/// # Arguments
///
/// * `v` - The value.
///
/// # Returns
///
/// The number of leading zero bits, 64 for 0.
#[ffi_export]
pub fn xtce_pk_clz64(v: u64) -> c_int {
    v.leading_zeros() as c_int
}

/// Divides by a power of two, rounding to the nearest integer, ties to
/// even.
///
/// # Arguments
///
/// * `m`      - The value to divide.
/// * `shift`  - The power of two; when negative, `m` is multiplied by
///              2^-`shift` instead.
/// * `sticky` - Whether nonzero bits follow `m`, which breaks a tie
///              upwards.
///
/// # Returns
///
/// `m` / 2^`shift`, rounded; 0 when `shift` is more than 64.
#[ffi_export]
pub fn xtce_pk_round_shift(m: u64, shift: c_int, sticky: bool) -> u64 {
    packet::round_shift_sticky(u128::from(m), shift, sticky) as u64
}

/// Makes the double nearest (-1)^`neg` * (`m` + a fraction if `sticky`) *
/// 2^`e`, ties to even.
///
/// # Arguments
///
/// * `neg`    - Whether the value is negative.
/// * `m`      - Its significand.
/// * `e`      - The power of two it is scaled by.
/// * `sticky` - Whether a nonzero fraction follows `m`.
///
/// # Returns
///
/// The double, infinite when too large and a signed zero when `m` is 0.
#[ffi_export]
pub fn xtce_pk_make_double(neg: bool, m: u64, e: c_int, sticky: bool) -> f64 {
    packet::to_f64_sticky(neg, u128::from(m), e, sticky)
}

/// Makes the double nearest a value with a 128-bit significand.
///
/// # Arguments
///
/// * `neg` - Whether the value is negative.
/// * `hi`  - The significand's high 64 bits.
/// * `lo`  - Its low 64 bits.
/// * `e`   - The power of two it is scaled by.
///
/// # Returns
///
/// The nearest double, ties to even.
#[ffi_export]
pub fn xtce_pk_make_double128(neg: bool, hi: u64, lo: u64, e: c_int) -> f64 {
    packet::to_f64(neg, join(hi, lo), e)
}

/// Splits a finite nonzero double into a 53-bit significand and an
/// exponent: |`x`| == `m` * 2^`e`.
///
/// # Arguments
///
/// * `x`     - The value, finite and not zero.
/// * `m`     - Filled in with the significand, with its bit 52 set.
/// * `e`     - Filled in with the exponent.
/// * `power` - Filled in with whether |`x`| is a power of two.
#[ffi_export]
pub fn xtce_pk_magnitude(x: f64, m: &mut u64, e: &mut c_int, power: &mut bool) {
    let (mm, ee, p) = packet::magnitude(x);
    *m = mm as u64;
    *e = ee;
    *power = p;
}

/// Takes the low `bits` bits of a value as a two's complement number.
///
/// # Arguments
///
/// * `v`    - The value.
/// * `bits` - How many bits it has, 1 to 64.
///
/// # Returns
///
/// Its value, the top of the `bits` bits its sign.
#[ffi_export]
pub fn xtce_pk_sign_extend(v: u64, bits: c_uint) -> i64 {
    packet::signed(u128::from(v), bits) as i64
}

/// Gets the value of an IEEE 754 binary float field.
///
/// # Arguments
///
/// * `hi`   - For 80 bits, the sign and exponent in its low 16 bits; for
///            128, the high 64 bits of the field; otherwise unused.
/// * `lo`   - The rest of the field.
/// * `bits` - The field's size: 16, 32, 64, 80 or 128.
///
/// # Returns
///
/// The value, which may be infinite or NaN.
#[ffi_export]
pub fn xtce_pk_ieee_decode(hi: u64, lo: u64, bits: c_uint) -> f64 {
    let hi = if bits > 64 { hi } else { 0 };
    packet::ieee_decode(join(hi, lo), bits)
}

/// Makes the IEEE 754 binary float field nearest a double.
///
/// # Arguments
///
/// * `x`    - The value.
/// * `bits` - The field's size: 16, 32, 64, 80 or 128.
/// * `hi`   - Filled in as `xtce_pk_ieee_decode` takes `hi`.
/// * `lo`   - Filled in as `xtce_pk_ieee_decode` takes `lo`.
#[ffi_export]
pub fn xtce_pk_ieee_encode(x: f64, bits: c_uint, hi: &mut u64, lo: &mut u64) {
    split(packet::ieee_encode(x, bits), hi, lo);
}

/// Gets the value of a MIL-STD-1750A float field.
///
/// # Arguments
///
/// * `raw`  - The field, in its low `bits` bits.
/// * `bits` - The field's size: 32, or anything else for 48.
///
/// # Returns
///
/// The value, rounded to the nearest double.
#[ffi_export]
pub fn xtce_pk_mil1750a_decode(raw: u64, bits: c_uint) -> f64 {
    packet::mil1750a_decode(u128::from(raw), bits)
}

/// Gives C a float field of at most 64 bits that an encoder made, or 0
/// and the error.
///
/// # Arguments
///
/// * `got`  - What the encoder gave.
/// * `fail` - What C leaves in `out` when it fails.
/// * `f`    - The field, for the error.
/// * `err`  - The error to fill in, or NULL.
/// * `out`  - Filled in with the field.
///
/// # Returns
///
/// 0, or the error's code.
fn field64(
    got: packet::Result<u128>,
    fail: u64,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut u64,
) -> c_int {
    *out = fail;
    give(err, got.map(|v| v as u64), f, out)
}

/// Makes the MIL-STD-1750A float field nearest a value.
///
/// # Arguments
///
/// * `x`    - The value, finite.
/// * `bits` - The field's size: 32, or anything else for 48.
/// * `f`    - The field, for the error.
/// * `err`  - The error to fill in, or NULL.
/// * `out`  - Filled in with the field.
///
/// # Returns
///
/// 0, or `XTCE_PK_OUT_OF_RANGE` if `x` is too large.
#[ffi_export]
pub fn xtce_pk_mil1750a_encode(
    x: f64,
    bits: c_uint,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut u64,
) -> c_int {
    field64(packet::mil1750a_encode(x, bits, FIELD), 0, f, err, out)
}

/// Gets the value of a DEC float field.
///
/// # Arguments
///
/// * `raw`  - The field, in its low `bits` bits.
/// * `bits` - The field's size: 32, or anything else for 64.
/// * `f`    - The field, for the error.
/// * `err`  - The error to fill in, or NULL.
/// * `out`  - Filled in with the value.
///
/// # Returns
///
/// 0, or `XTCE_PK_INVALID_VALUE` for a reserved operand.
#[ffi_export]
pub fn xtce_pk_dec_decode(
    raw: u64,
    bits: c_uint,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut f64,
) -> c_int {
    give(
        err,
        packet::dec_decode(u128::from(raw), bits, FIELD),
        f,
        out,
    )
}

/// Makes the DEC float field nearest a value.
///
/// # Arguments
///
/// * `x`    - The value, finite.
/// * `bits` - The field's size: 32, or anything else for 64.
/// * `f`    - The field, for the error.
/// * `err`  - The error to fill in, or NULL.
/// * `out`  - Filled in with the field.
///
/// # Returns
///
/// 0, or `XTCE_PK_OUT_OF_RANGE` if `x` is too large.
#[ffi_export]
pub fn xtce_pk_dec_encode(
    x: f64,
    bits: c_uint,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut u64,
) -> c_int {
    field64(packet::dec_encode(x, bits, FIELD), 0, f, err, out)
}

/// Gets the value of an IBM hexadecimal float field.
///
/// # Arguments
///
/// * `hi`   - For 128 bits, the field's high 64 bits; otherwise unused.
/// * `lo`   - The field's low 64 bits.
/// * `bits` - The field's size: 32, 64 or 128.
///
/// # Returns
///
/// The value, rounded to the nearest double.
#[ffi_export]
pub fn xtce_pk_ibm_decode(hi: u64, lo: u64, bits: c_uint) -> f64 {
    let hi = if bits > 64 { hi } else { 0 };
    packet::ibm_decode(join(hi, lo), bits)
}

/// Makes the IBM hexadecimal float field nearest a value.
///
/// # Arguments
///
/// * `x`    - The value, finite.
/// * `bits` - The field's size: 32, 64 or 128.
/// * `f`    - The field, for the error.
/// * `err`  - The error to fill in, or NULL.
/// * `hi`   - Filled in with a 128-bit field's high 64 bits, else 0.
/// * `lo`   - Filled in with the field's low 64 bits.
///
/// # Returns
///
/// 0, or `XTCE_PK_OUT_OF_RANGE` if `x` is too large.
#[ffi_export]
pub fn xtce_pk_ibm_encode(
    x: f64,
    bits: c_uint,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    hi: &mut u64,
    lo: &mut u64,
) -> c_int {
    let mut v = 0u128;
    let code = give(err, packet::ibm_encode(x, bits, FIELD), f, &mut v);
    split(v, hi, lo);
    code
}

/// Gets the value of a TI TMS320C3x float field.
///
/// # Arguments
///
/// * `raw`  - The field, in its low `bits` bits.
/// * `bits` - The field's size: 16, 32 or 40.
///
/// # Returns
///
/// The value.
#[ffi_export]
pub fn xtce_pk_ti_decode(raw: u64, bits: c_uint) -> f64 {
    packet::ti_decode(u128::from(raw), bits)
}

/// Makes the TI TMS320C3x float field nearest a value.
///
/// # Arguments
///
/// * `x`    - The value, finite.
/// * `bits` - The field's size: 16, 32 or 40.
/// * `f`    - The field, for the error.
/// * `err`  - The error to fill in, or NULL.
/// * `out`  - Filled in with the field.
///
/// # Returns
///
/// 0, or `XTCE_PK_OUT_OF_RANGE` if `x` is too large.
#[ffi_export]
pub fn xtce_pk_ti_encode(
    x: f64,
    bits: c_uint,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut u64,
) -> c_int {
    // C leaves the encoding of zero when it fails.
    let zero = packet::ti_encode(0.0, bits, FIELD).map_or(0, |z| z as u64);
    field64(packet::ti_encode(x, bits, FIELD), zero, f, err, out)
}

/// Gets the value of a float field, rounded to the nearest double.
///
/// # Arguments
///
/// * `fmt`  - Its encoding, `XTCE_PK_IEEE` and so on.
/// * `bits` - The field's size in bits.
/// * `hi`   - The high 64 bits of a field of more than 64 bits.
/// * `lo`   - The rest of the field.
/// * `f`    - The field, for the error.
/// * `err`  - The error to fill in, or NULL.
/// * `out`  - Filled in with the value.
///
/// # Returns
///
/// 0, `XTCE_PK_INVALID_VALUE` for a DEC reserved operand, or
/// `XTCE_PK_OUT_OF_RANGE` for a finite 80- or 128-bit IEEE value beyond a
/// double's range.
#[ffi_export]
pub fn xtce_pk_float_decode(
    fmt: c_int,
    bits: c_uint,
    hi: u64,
    lo: u64,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut f64,
) -> c_int {
    let fmt = float_format(fmt);
    // Only IEEE and IBM fields have more than 64 bits.
    let wide = matches!(fmt, FloatFormat::Ieee | FloatFormat::Ibm);
    let raw = join(if wide && bits > 64 { hi } else { 0 }, lo);
    give(err, packet::float_decode(fmt, bits, raw, FIELD), f, out)
}

/// Makes the float field nearest `x` (ties to even), as
/// `xtce_pk_float_decode` reads it.
///
/// # Arguments
///
/// * `fmt`  - The encoding, `XTCE_PK_IEEE` and so on.
/// * `bits` - The field's size in bits.
/// * `x`    - The value.
/// * `f`    - The field, for the error.
/// * `err`  - The error to fill in, or NULL.
/// * `hi`   - Filled in as `xtce_pk_float_decode` takes `hi`.
/// * `lo`   - Filled in as `xtce_pk_float_decode` takes `lo`.
///
/// # Returns
///
/// 0, or `XTCE_PK_OUT_OF_RANGE`, in the formats other than IEEE, for
/// values too large for them and for infinities and NaN.
#[ffi_export]
pub fn xtce_pk_float_encode(
    fmt: c_int,
    bits: c_uint,
    x: f64,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    hi: &mut u64,
    lo: &mut u64,
) -> c_int {
    let mut v = 0u128;
    let code = give(
        err,
        packet::float_encode(float_format(fmt), bits, x, FIELD),
        f,
        &mut v,
    );
    split(v, hi, lo);
    code
}
