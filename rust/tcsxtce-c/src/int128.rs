//! Integers of 128 bits for C and C++: the `xtce_u128_` and `xtce_i128_`
//! functions.
//!
//! Integers are at most 128 bits, tcs-xtce's limit, so C holds one of more
//! than 64 bits in two 64-bit words: [`xtce_u128`], unsigned, and
//! [`xtce_i128`], two's complement. The functions compute with Rust's
//! `u128` and `i128`, so that C, C++ and Rust get the same results. They
//! allocate nothing, keep no state, and may be called from any thread.

use core::cmp::Ordering;
use core::ffi::c_int;

use safer_ffi::prelude::*;

/// An unsigned integer of 128 bits, as two 64-bit words.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct xtce_u128 {
    /// The low 64 bits.
    pub lo: u64,
    /// The high 64 bits.
    pub hi: u64,
}

/// A signed integer of 128 bits, two's complement, as two 64-bit words.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct xtce_i128 {
    /// The low 64 bits.
    pub lo: u64,
    /// The high 64 bits, whose top bit is the sign.
    pub hi: i64,
}

/// What parsing an integer's text found: whether it succeeded, and if not
/// why and where.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct xtce_int_parse {
    /// `XTCE_INT_OK`, or why the text is not an integer of the type:
    /// `XTCE_INT_EMPTY`, `XTCE_INT_INVALID_DIGIT`, `XTCE_INT_POS_OVERFLOW`
    /// or `XTCE_INT_NEG_OVERFLOW`.
    pub status: c_int,
    /// For `XTCE_INT_INVALID_DIGIT`, the byte offset of the first
    /// character that is not a digit; otherwise 0.
    pub at: usize,
}

/// The text was an integer of the type.
pub const XTCE_INT_OK: c_int = 0;
/// There was no text, or only a sign.
pub const XTCE_INT_EMPTY: c_int = 1;
/// A character is not a decimal digit.
pub const XTCE_INT_INVALID_DIGIT: c_int = 2;
/// The value is above the type's largest.
pub const XTCE_INT_POS_OVERFLOW: c_int = 3;
/// The value is below the type's smallest.
pub const XTCE_INT_NEG_OVERFLOW: c_int = 4;

/// The most bytes an integer's text takes, its terminating NUL included:
/// 39 digits, a sign and the NUL.
pub const XTCE_INT128_STR_MAX: usize = 41;

impl From<u128> for xtce_u128 {
    /// Splits an integer into its words.
    ///
    /// # Arguments
    ///
    /// * `v` - The integer.
    ///
    /// # Returns
    ///
    /// Its words.
    fn from(v: u128) -> Self {
        xtce_u128 {
            lo: v as u64,
            hi: (v >> 64) as u64,
        }
    }
}

impl From<xtce_u128> for u128 {
    /// Joins an integer's words.
    ///
    /// # Arguments
    ///
    /// * `v` - The words.
    ///
    /// # Returns
    ///
    /// The integer.
    fn from(v: xtce_u128) -> Self {
        u128::from(v.hi) << 64 | u128::from(v.lo)
    }
}

impl From<i128> for xtce_i128 {
    /// Splits an integer into its words.
    ///
    /// # Arguments
    ///
    /// * `v` - The integer.
    ///
    /// # Returns
    ///
    /// Its words.
    fn from(v: i128) -> Self {
        xtce_i128 {
            lo: v as u64,
            hi: (v >> 64) as i64,
        }
    }
}

impl From<xtce_i128> for i128 {
    /// Joins an integer's words.
    ///
    /// # Arguments
    ///
    /// * `v` - The words.
    ///
    /// # Returns
    ///
    /// The integer.
    fn from(v: xtce_i128) -> Self {
        i128::from(v.hi) << 64 | i128::from(v.lo)
    }
}

/// Gives an ordering as C's comparison functions return it.
///
/// # Arguments
///
/// * `o` - The ordering.
///
/// # Returns
///
/// -1, 0 or 1.
fn sign(o: Ordering) -> c_int {
    o as c_int
}

/// Fills in an out-parameter if there is a value for it.
///
/// # Arguments
///
/// * `v`   - The value, if any.
/// * `out` - Where it goes.
///
/// # Returns
///
/// True if there was a value; `out` is left alone otherwise.
fn put<T, U: From<T>>(v: Option<T>, out: &mut U) -> bool {
    match v {
        Some(v) => {
            *out = U::from(v);
            true
        }
        None => false,
    }
}

// --- conversions -------------------------------------------------------

/// Gives an unsigned 64-bit integer as a 128-bit one.
///
/// # Arguments
///
/// * `v` - The integer.
///
/// # Returns
///
/// It.
#[ffi_export]
pub fn xtce_u128_from_u64(v: u64) -> xtce_u128 {
    u128::from(v).into()
}

/// Gives a signed 64-bit integer as a 128-bit one.
///
/// # Arguments
///
/// * `v` - The integer.
///
/// # Returns
///
/// It.
#[ffi_export]
pub fn xtce_i128_from_i64(v: i64) -> xtce_i128 {
    i128::from(v).into()
}

/// Gives a 128-bit unsigned integer as a 64-bit one, if one holds it.
///
/// # Arguments
///
/// * `v`   - The integer.
/// * `out` - Filled in with it.
///
/// # Returns
///
/// False, leaving `out` alone, if a `uint64_t` can't hold it.
#[ffi_export]
pub fn xtce_u128_to_u64(v: xtce_u128, out: &mut u64) -> bool {
    put(u64::try_from(u128::from(v)).ok(), out)
}

/// Gives a 128-bit signed integer as a 64-bit one, if one holds it.
///
/// # Arguments
///
/// * `v`   - The integer.
/// * `out` - Filled in with it.
///
/// # Returns
///
/// False, leaving `out` alone, if an `int64_t` can't hold it.
#[ffi_export]
pub fn xtce_i128_to_i64(v: xtce_i128, out: &mut i64) -> bool {
    put(i64::try_from(i128::from(v)).ok(), out)
}

/// Gives an unsigned 128-bit integer as a signed one, if one holds it.
///
/// # Arguments
///
/// * `v`   - The integer.
/// * `out` - Filled in with it.
///
/// # Returns
///
/// False, leaving `out` alone, if it is 2^127 or more.
#[ffi_export]
pub fn xtce_u128_to_i128(v: xtce_u128, out: &mut xtce_i128) -> bool {
    put(i128::try_from(u128::from(v)).ok(), out)
}

/// Gives a signed 128-bit integer as an unsigned one, if one holds it.
///
/// # Arguments
///
/// * `v`   - The integer.
/// * `out` - Filled in with it.
///
/// # Returns
///
/// False, leaving `out` alone, if it is negative.
#[ffi_export]
pub fn xtce_i128_to_u128(v: xtce_i128, out: &mut xtce_u128) -> bool {
    put(u128::try_from(i128::from(v)).ok(), out)
}

/// Gives an unsigned 128-bit integer as a double.
///
/// # Arguments
///
/// * `v` - The integer.
///
/// # Returns
///
/// The nearest double, ties to even.
#[ffi_export]
pub fn xtce_u128_to_f64(v: xtce_u128) -> f64 {
    u128::from(v) as f64
}

/// Gives a signed 128-bit integer as a double.
///
/// # Arguments
///
/// * `v` - The integer.
///
/// # Returns
///
/// The nearest double, ties to even.
#[ffi_export]
pub fn xtce_i128_to_f64(v: xtce_i128) -> f64 {
    i128::from(v) as f64
}

/// Gives a double as an unsigned 128-bit integer.
///
/// # Arguments
///
/// * `x` - The double.
///
/// # Returns
///
/// It truncated toward zero, saturating: 0 for a negative value or NaN,
/// and the largest integer for one past it.
#[ffi_export]
pub fn xtce_u128_from_f64(x: f64) -> xtce_u128 {
    (x as u128).into()
}

/// Gives a double as a signed 128-bit integer.
///
/// # Arguments
///
/// * `x` - The double.
///
/// # Returns
///
/// It truncated toward zero, saturating at the least and largest
/// integers; 0 for NaN.
#[ffi_export]
pub fn xtce_i128_from_f64(x: f64) -> xtce_i128 {
    (x as i128).into()
}

// --- comparison --------------------------------------------------------

/// Compares two unsigned 128-bit integers.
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
pub fn xtce_u128_cmp(a: xtce_u128, b: xtce_u128) -> c_int {
    sign(u128::from(a).cmp(&u128::from(b)))
}

/// Compares two signed 128-bit integers.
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
pub fn xtce_i128_cmp(a: xtce_i128, b: xtce_i128) -> c_int {
    sign(i128::from(a).cmp(&i128::from(b)))
}

/// Compares an unsigned 128-bit integer with a signed one, as their values
/// compare.
///
/// # Arguments
///
/// * `a` - The unsigned integer.
/// * `b` - The signed one.
///
/// # Returns
///
/// -1, 0 or 1 as `a` is less than, equal to or greater than `b`.
#[ffi_export]
pub fn xtce_u128_cmp_i128(a: xtce_u128, b: xtce_i128) -> c_int {
    sign(tcsxtce::packet::cmp_u128_i128(a.into(), b.into()))
}

// --- arithmetic --------------------------------------------------------

/// Defines the checked arithmetic of one type: each function returns
/// false, leaving `out` alone, where the result doesn't fit or there is
/// none.
macro_rules! checked {
    ($t:ty, $c:ty, $($name:ident = $op:ident, $what:literal;)*) => {$(
        #[doc = concat!("Gives ", $what, ", if the type holds it.")]
        ///
        /// # Arguments
        ///
        /// * `a`   - The first operand.
        /// * `b`   - The second.
        /// * `out` - Filled in with the result.
        ///
        /// # Returns
        ///
        /// False, leaving `out` alone, if the result overflows or, for a
        /// division or remainder, `b` is 0.
        #[ffi_export]
        pub fn $name(a: $c, b: $c, out: &mut $c) -> bool {
            put(<$t>::from(a).$op(<$t>::from(b)), out)
        }
    )*};
}

/// Defines the wrapping arithmetic of one type: each result is taken
/// modulo 2^128.
macro_rules! wrapping {
    ($t:ty, $c:ty, $($name:ident = $op:ident, $what:literal;)*) => {$(
        #[doc = concat!("Gives ", $what, ", modulo 2^128.")]
        ///
        /// # Arguments
        ///
        /// * `a` - The first operand.
        /// * `b` - The second.
        ///
        /// # Returns
        ///
        /// The result.
        #[ffi_export]
        pub fn $name(a: $c, b: $c) -> $c {
            <$t>::from(a).$op(<$t>::from(b)).into()
        }
    )*};
}

checked! {u128, xtce_u128,
    xtce_u128_checked_add = checked_add, "`a` plus `b`";
    xtce_u128_checked_sub = checked_sub, "`a` minus `b`";
    xtce_u128_checked_mul = checked_mul, "`a` times `b`";
    xtce_u128_checked_div = checked_div, "`a` divided by `b`, truncated";
    xtce_u128_checked_rem = checked_rem,
        "the remainder of `a` divided by `b`";
}

checked! {i128, xtce_i128,
    xtce_i128_checked_add = checked_add, "`a` plus `b`";
    xtce_i128_checked_sub = checked_sub, "`a` minus `b`";
    xtce_i128_checked_mul = checked_mul, "`a` times `b`";
    xtce_i128_checked_div = checked_div,
        "`a` divided by `b`, truncated toward zero";
    xtce_i128_checked_rem = checked_rem,
        "the remainder of `a` divided by `b`, with the sign of `a`";
}

wrapping! {u128, xtce_u128,
    xtce_u128_wrapping_add = wrapping_add, "`a` plus `b`";
    xtce_u128_wrapping_sub = wrapping_sub, "`a` minus `b`";
    xtce_u128_wrapping_mul = wrapping_mul, "`a` times `b`";
}

wrapping! {i128, xtce_i128,
    xtce_i128_wrapping_add = wrapping_add, "`a` plus `b`";
    xtce_i128_wrapping_sub = wrapping_sub, "`a` minus `b`";
    xtce_i128_wrapping_mul = wrapping_mul, "`a` times `b`";
}

/// Negates a signed 128-bit integer, if the type holds the result.
///
/// # Arguments
///
/// * `a`   - The integer.
/// * `out` - Filled in with its negation.
///
/// # Returns
///
/// False, leaving `out` alone, for the least integer, -2^127.
#[ffi_export]
pub fn xtce_i128_checked_neg(a: xtce_i128, out: &mut xtce_i128) -> bool {
    put(i128::from(a).checked_neg(), out)
}

// --- text --------------------------------------------------------------

/// Writes an integer's decimal digits, most significant first, into the
/// end of a buffer.
///
/// # Arguments
///
/// * `v`   - The integer.
/// * `buf` - Room for at least 39 digits.
///
/// # Returns
///
/// Where the digits start in `buf`.
fn digits(mut v: u128, buf: &mut [u8; XTCE_INT128_STR_MAX]) -> usize {
    let mut at = buf.len();
    loop {
        at -= 1;
        buf[at] = b'0' + (v % 10) as u8;
        v /= 10;
        if v == 0 {
            return at;
        }
    }
}

/// Copies text and a terminating NUL into a caller's buffer, if it fits.
///
/// # Arguments
///
/// * `text` - The text.
/// * `out`  - The buffer.
///
/// # Returns
///
/// The text's length, without the NUL. If `out` can't hold the text and
/// its NUL, it gets an empty string, if it has room for one.
fn copy_text(text: &[u8], out: &mut [u8]) -> usize {
    if out.len() > text.len() {
        out[..text.len()].copy_from_slice(text);
        out[text.len()] = 0;
    } else if let Some(first) = out.first_mut() {
        *first = 0;
    }
    text.len()
}

/// Writes an unsigned 128-bit integer in decimal.
///
/// # Arguments
///
/// * `v`   - The integer.
/// * `buf` - Filled in with its digits and a NUL; `XTCE_INT128_STR_MAX`
///           bytes always hold them.
///
/// # Returns
///
/// The length of the text, without the NUL. If `buf` can't hold the text
/// and its NUL, it gets an empty string, if it has room for one.
#[ffi_export]
pub fn xtce_u128_to_str(v: xtce_u128, buf: c_slice::Mut<'_, u8>) -> usize {
    let mut room = [0u8; XTCE_INT128_STR_MAX];
    let at = digits(v.into(), &mut room);
    copy_text(&room[at..], buf.as_slice())
}

/// Writes a signed 128-bit integer in decimal, with a `-` if negative.
///
/// # Arguments
///
/// * `v`   - The integer.
/// * `buf` - Filled in with its text and a NUL; `XTCE_INT128_STR_MAX`
///           bytes always hold them.
///
/// # Returns
///
/// The length of the text, without the NUL. If `buf` can't hold the text
/// and its NUL, it gets an empty string, if it has room for one.
#[ffi_export]
pub fn xtce_i128_to_str(v: xtce_i128, buf: c_slice::Mut<'_, u8>) -> usize {
    let v = i128::from(v);
    let mut room = [0u8; XTCE_INT128_STR_MAX];
    let mut at = digits(v.unsigned_abs(), &mut room);
    if v < 0 {
        at -= 1;
        room[at] = b'-';
    }
    copy_text(&room[at..], buf.as_slice())
}

/// Parses decimal digits, exactly: nothing but digits, at least one.
///
/// # Arguments
///
/// * `text`  - The digits.
/// * `skip`  - The bytes before them, for the offset of a bad one.
/// * `limit` - The largest magnitude allowed.
///
/// # Returns
///
/// The magnitude.
///
/// # Errors
///
/// The `xtce_int_parse` to return: empty, an invalid digit and where, or
/// positive overflow past `limit`.
fn magnitude(
    text: &[u8],
    skip: usize,
    limit: u128,
) -> Result<u128, xtce_int_parse> {
    let fail = |status, at| xtce_int_parse { status, at };
    if text.is_empty() {
        return Err(fail(XTCE_INT_EMPTY, 0));
    }
    let mut v: u128 = 0;
    let mut over = false;
    for (i, &c) in text.iter().enumerate() {
        if !c.is_ascii_digit() {
            return Err(fail(XTCE_INT_INVALID_DIGIT, skip + i));
        }
        match v
            .checked_mul(10)
            .and_then(|x| x.checked_add(u128::from(c - b'0')))
        {
            Some(x) if x <= limit => v = x,
            _ => over = true,
        }
    }
    if over {
        return Err(fail(XTCE_INT_POS_OVERFLOW, 0));
    }
    Ok(v)
}

/// The result of a parse that succeeded.
const PARSED: xtce_int_parse = xtce_int_parse {
    status: XTCE_INT_OK,
    at: 0,
};

/// Parses an unsigned 128-bit integer in decimal, exactly: digits only,
/// with no sign, space or other character.
///
/// # Arguments
///
/// * `text` - The text, without a NUL.
/// * `out`  - Filled in with the integer.
///
/// # Returns
///
/// `XTCE_INT_OK`, or why it failed and where, leaving `out` alone.
#[ffi_export]
pub fn xtce_u128_from_str(
    text: c_slice::Ref<'_, u8>,
    out: &mut xtce_u128,
) -> xtce_int_parse {
    match magnitude(text.as_slice(), 0, u128::MAX) {
        Ok(v) => {
            *out = v.into();
            PARSED
        }
        Err(e) => e,
    }
}

/// Parses a signed 128-bit integer in decimal, exactly: digits, after a
/// `-` if negative, with no `+`, space or other character.
///
/// # Arguments
///
/// * `text` - The text, without a NUL.
/// * `out`  - Filled in with the integer.
///
/// # Returns
///
/// `XTCE_INT_OK`, or why it failed and where, leaving `out` alone.
#[ffi_export]
pub fn xtce_i128_from_str(
    text: c_slice::Ref<'_, u8>,
    out: &mut xtce_i128,
) -> xtce_int_parse {
    let text = text.as_slice();
    let negative = text.first() == Some(&b'-');
    let skip = usize::from(negative);
    let limit = if negative {
        i128::MIN.unsigned_abs()
    } else {
        i128::MAX as u128
    };
    match magnitude(&text[skip..], skip, limit) {
        Ok(m) => {
            let v = if negative {
                (m as i128).wrapping_neg()
            } else {
                m as i128
            };
            *out = v.into();
            PARSED
        }
        Err(mut e) if negative && e.status == XTCE_INT_POS_OVERFLOW => {
            e.status = XTCE_INT_NEG_OVERFLOW;
            e
        }
        Err(e) => e,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Parses a signed integer's text.
    ///
    /// # Arguments
    ///
    /// * `s` - The text.
    ///
    /// # Returns
    ///
    /// The integer.
    ///
    /// # Errors
    ///
    /// The parse's status and offset, where it fails.
    fn parse_i(s: &str) -> Result<i128, (c_int, usize)> {
        let mut out = xtce_i128::default();
        let r = xtce_i128_from_str(s.as_bytes().into(), &mut out);
        if r.status == XTCE_INT_OK {
            Ok(out.into())
        } else {
            Err((r.status, r.at))
        }
    }

    /// Writes a signed integer's text.
    ///
    /// # Arguments
    ///
    /// * `v` - The integer.
    ///
    /// # Returns
    ///
    /// The text.
    fn text_i(v: i128) -> String {
        let mut buf = [0u8; XTCE_INT128_STR_MAX];
        let n = xtce_i128_to_str(v.into(), (&mut buf[..]).into());
        String::from_utf8(buf[..n].to_vec()).unwrap()
    }

    #[test]
    fn words_round_trip() {
        for v in [0u128, 1, u128::from(u64::MAX) + 1, u128::MAX] {
            assert_eq!(u128::from(xtce_u128::from(v)), v);
        }
        for v in [0i128, -1, i128::MIN, i128::MAX, -(1 << 64)] {
            assert_eq!(i128::from(xtce_i128::from(v)), v);
        }
        assert_eq!(xtce_i128::from(-1i128).hi, -1);
    }

    #[test]
    fn text_round_trips_exactly() {
        for v in [0i128, 7, -7, i128::MIN, i128::MAX, -(1 << 100)] {
            assert_eq!(parse_i(&text_i(v)), Ok(v));
        }
        assert_eq!(text_i(i128::MIN).len() + 1, XTCE_INT128_STR_MAX);
        assert_eq!(parse_i(""), Err((XTCE_INT_EMPTY, 0)));
        assert_eq!(parse_i("-"), Err((XTCE_INT_EMPTY, 0)));
        assert_eq!(parse_i("+5"), Err((XTCE_INT_INVALID_DIGIT, 0)));
        assert_eq!(parse_i("123O"), Err((XTCE_INT_INVALID_DIGIT, 3)));
        assert_eq!(parse_i("-12 "), Err((XTCE_INT_INVALID_DIGIT, 3)));
        let past = "170141183460469231731687303715884105728";
        assert_eq!(parse_i(past), Err((XTCE_INT_POS_OVERFLOW, 0)));
        assert_eq!(parse_i(&format!("-{past}")), Ok(i128::MIN));
        let below = "-170141183460469231731687303715884105729";
        assert_eq!(parse_i(below), Err((XTCE_INT_NEG_OVERFLOW, 0)));
        let mut u = xtce_u128::default();
        let r = xtce_u128_from_str(b"-1"[..].into(), &mut u);
        assert_eq!((r.status, r.at), (XTCE_INT_INVALID_DIGIT, 0));
    }

    #[test]
    fn a_short_buffer_gets_an_empty_string() {
        let mut buf = [b'x'; 3];
        let n = xtce_u128_to_str(1000u128.into(), (&mut buf[..]).into());
        assert_eq!((n, buf[0]), (4, 0));
    }

    #[test]
    fn arithmetic_is_checked_or_wrapping() {
        let mut out = xtce_u128::default();
        let max: xtce_u128 = u128::MAX.into();
        assert!(!xtce_u128_checked_add(max, 1u128.into(), &mut out));
        assert_eq!(xtce_u128_wrapping_add(max, 1u128.into()), 0u128.into());
        assert!(!xtce_u128_checked_div(max, 0u128.into(), &mut out));
        let mut s = xtce_i128::default();
        assert!(!xtce_i128_checked_neg(i128::MIN.into(), &mut s));
        assert!(xtce_i128_checked_rem((-7i128).into(), 2i128.into(), &mut s));
        assert_eq!(i128::from(s), -1);
    }

    #[test]
    fn comparisons_follow_the_values() {
        let big: xtce_u128 = u128::MAX.into();
        assert_eq!(xtce_u128_cmp_i128(big, i128::MAX.into()), 1);
        assert_eq!(xtce_u128_cmp_i128(0u128.into(), (-1i128).into()), 1);
        assert_eq!(xtce_u128_cmp_i128(5u128.into(), 5i128.into()), 0);
        assert_eq!(xtce_i128_cmp((-2i128).into(), 1i128.into()), -1);
    }

    #[test]
    fn doubles_round_and_saturate() {
        assert_eq!(xtce_u128_to_f64(u128::MAX.into()), 2f64.powi(128));
        assert_eq!(xtce_u128_from_f64(-1.0), 0u128.into());
        assert_eq!(xtce_u128_from_f64(f64::NAN), 0u128.into());
        assert_eq!(xtce_i128_from_f64(-1e300), i128::MIN.into());
        assert_eq!(xtce_i128_from_f64(-2.9), (-2i128).into());
    }
}
