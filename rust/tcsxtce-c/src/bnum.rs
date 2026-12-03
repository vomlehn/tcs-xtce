//! Integers of any number of bytes: the `xtce_bn_` functions, on
//! [`tcsxtce::bn`].
//!
//! An integer is a `c_slice`, its size the slice's length.  C allows the
//! output of most functions to be one of their operands, but Rust must
//! not be given a slice it writes that overlaps one it reads, so the
//! header's macros compare the pointers C passes and give an operand that
//! is the output as an empty slice, which [`op`] turns into
//! [`In::Out`]; an empty slice is no integer, as every integer has at
//! least one byte.  A scratch buffer or text buffer that is the same as
//! another argument is given as an empty slice too, which the Rust
//! runtime refuses.  Buffers that overlap without starting at the same
//! byte are not allowed, as in C.

use core::ffi::{c_int, c_uint};

use safer_ffi::prelude::*;
use tcsxtce::bn::{self, In};

/// [`xtce_bn_from_str_radix`] parsed the text.
pub const XTCE_BN_OK: c_int = bn::OK;
/// [`xtce_bn_from_str_radix`] was given no text.
pub const XTCE_BN_EMPTY: c_int = bn::EMPTY;
/// [`xtce_bn_from_str_radix`] found a character that is no digit.
pub const XTCE_BN_INVALID_DIGIT: c_int = bn::INVALID_DIGIT;
/// [`xtce_bn_from_str_radix`]'s value is too large.
pub const XTCE_BN_POS_OVERFLOW: c_int = bn::POS_OVERFLOW;
/// [`xtce_bn_from_str_radix`]'s value is too small.
pub const XTCE_BN_NEG_OVERFLOW: c_int = bn::NEG_OVERFLOW;

/// The bytes C gives.
pub(crate) type Ref<'a> = c_slice::Ref<'a, u8>;
/// The bytes C gives to be written.
pub(crate) type Mut<'a> = c_slice::Mut<'a, u8>;

/// Gives the Rust runtime an operand that may be the output: the header's
/// macros give it as no bytes when it is.
///
/// # Arguments
///
/// * `a` - The operand.
///
/// # Returns
///
/// [`In::Out`] for no bytes, else the bytes.
pub(crate) fn op(a: Ref<'_>) -> In<'_> {
    if a.is_empty() {
        In::Out
    } else {
        In::Bytes(a.as_slice())
    }
}

// --- bits and constants ---------------------------------------------------

/// Whether an integer is negative.
#[ffi_export]
pub fn xtce_bn_is_negative(a: Ref<'_>, s: bool) -> bool {
    bn::is_negative(a.as_slice(), s)
}

/// Whether an integer is zero.
#[ffi_export]
pub fn xtce_bn_is_zero(a: Ref<'_>) -> bool {
    bn::is_zero(a.as_slice())
}

/// Whether an integer is one.
#[ffi_export]
pub fn xtce_bn_is_one(a: Ref<'_>) -> bool {
    bn::is_one(a.as_slice())
}

/// Whether an integer is more than zero.
#[ffi_export]
pub fn xtce_bn_is_positive(a: Ref<'_>, s: bool) -> bool {
    bn::is_positive(a.as_slice(), s)
}

/// The sign of an integer: -1, 0 or 1.
#[ffi_export]
pub fn xtce_bn_signum(a: Ref<'_>, s: bool) -> c_int {
    bn::signum(a.as_slice(), s)
}

/// Bit `k` of an integer.
#[ffi_export]
pub fn xtce_bn_bit(a: Ref<'_>, k: c_uint) -> bool {
    bn::bit(a.as_slice(), k)
}

/// Sets or clears bit `k` of an integer.
#[ffi_export]
pub fn xtce_bn_set_bit(a: Mut<'_>, k: c_uint, value: bool) {
    bn::set_bit(a.as_slice(), k, value);
}

/// Sets an integer to zero.
#[ffi_export]
pub fn xtce_bn_zero(out: Mut<'_>) {
    bn::zero(out.as_slice());
}

/// Sets an integer to one.
#[ffi_export]
pub fn xtce_bn_one(out: Mut<'_>) {
    bn::one(out.as_slice());
}

/// Sets an integer to MIN.
#[ffi_export]
pub fn xtce_bn_min(out: Mut<'_>, s: bool) {
    bn::min(out.as_slice(), s);
}

/// Sets an integer to MAX.
#[ffi_export]
pub fn xtce_bn_max(out: Mut<'_>, s: bool) {
    bn::max(out.as_slice(), s);
}

// --- conversions ----------------------------------------------------------

/// Converts an integer to one of another size, as Rust's `as` does.
#[ffi_export]
pub fn xtce_bn_cast(out: Mut<'_>, n: usize, a: Ref<'_>, na: usize, sa: bool) {
    bn::cast(out.as_slice(), n, op(a), na, sa);
}

/// Whether an integer fits one of another size and signedness.
#[ffi_export]
pub fn xtce_bn_fits(a: Ref<'_>, sa: bool, n: usize, s: bool) -> bool {
    bn::fits(a.as_slice(), sa, n, s)
}

/// Sets an integer to an unsigned 64-bit value.
#[ffi_export]
pub fn xtce_bn_from_u64(out: Mut<'_>, v: u64) {
    bn::from_u64(out.as_slice(), v);
}

/// Sets an integer to a signed 64-bit value.
#[ffi_export]
pub fn xtce_bn_from_i64(out: Mut<'_>, v: i64) {
    bn::from_i64(out.as_slice(), v);
}

/// Converts an integer to a uint64_t, if it fits one.
///
/// # Arguments
///
/// * `a`   - The integer.
/// * `s`   - Whether it is signed.
/// * `out` - Filled in with the value; left alone if it doesn't fit.
///
/// # Returns
///
/// Whether `a` fits a uint64_t.
#[ffi_export]
pub fn xtce_bn_to_u64(a: Ref<'_>, s: bool, out: &mut u64) -> bool {
    match bn::to_u64(a.as_slice(), s) {
        Some(v) => {
            *out = v;
            true
        }
        None => false,
    }
}

/// Converts an integer to an int64_t, if it fits one.
///
/// # Arguments
///
/// * `a`   - The integer.
/// * `s`   - Whether it is signed.
/// * `out` - Filled in with the value; left alone if it doesn't fit.
///
/// # Returns
///
/// Whether `a` fits an int64_t.
#[ffi_export]
pub fn xtce_bn_to_i64(a: Ref<'_>, s: bool, out: &mut i64) -> bool {
    match bn::to_i64(a.as_slice(), s) {
        Some(v) => {
            *out = v;
            true
        }
        None => false,
    }
}

/// Reads an integer from bytes least significant first.
#[ffi_export]
pub fn xtce_bn_from_le_slice(
    out: Mut<'_>,
    n: usize,
    s: bool,
    src: Ref<'_>,
    len: usize,
) -> bool {
    bn::from_le_slice(out.as_slice(), n, s, op(src), len)
}

/// Reads an integer from bytes most significant first.
#[ffi_export]
pub fn xtce_bn_from_be_slice(
    out: Mut<'_>,
    n: usize,
    s: bool,
    src: Ref<'_>,
    len: usize,
) -> bool {
    bn::from_be_slice(out.as_slice(), n, s, op(src), len)
}

/// Reverses the order of an integer's bytes.
#[ffi_export]
pub fn xtce_bn_swap_bytes(out: Mut<'_>, a: Ref<'_>) {
    bn::swap_bytes(out.as_slice(), op(a));
}

/// The bytes of an integer most significant first.
#[ffi_export]
pub fn xtce_bn_to_be_bytes(out: Mut<'_>, a: Ref<'_>) {
    bn::to_be_bytes(out.as_slice(), op(a));
}

/// Reverses the order of an integer's bits.
#[ffi_export]
pub fn xtce_bn_reverse_bits(out: Mut<'_>, a: Ref<'_>) {
    bn::reverse_bits(out.as_slice(), op(a));
}

// --- comparison -----------------------------------------------------------

/// Compares two integers of the same type.
#[ffi_export]
pub fn xtce_bn_cmp(a: Ref<'_>, b: Ref<'_>, s: bool) -> c_int {
    bn::cmp(a.as_slice(), b.as_slice(), s)
}

/// Compares two integers of any sizes and signedness.
#[ffi_export]
pub fn xtce_bn_cmp_mixed(a: Ref<'_>, sa: bool, b: Ref<'_>, sb: bool) -> c_int {
    bn::cmp_mixed(a.as_slice(), sa, b.as_slice(), sb)
}

/// The smaller of two integers.
#[ffi_export]
pub fn xtce_bn_min_of(out: Mut<'_>, a: Ref<'_>, b: Ref<'_>, s: bool) {
    bn::min_of(out.as_slice(), op(a), op(b), s);
}

/// The larger of two integers.
#[ffi_export]
pub fn xtce_bn_max_of(out: Mut<'_>, a: Ref<'_>, b: Ref<'_>, s: bool) {
    bn::max_of(out.as_slice(), op(a), op(b), s);
}

// --- bitwise operations ---------------------------------------------------

/// Inverts every bit of an integer.
#[ffi_export]
pub fn xtce_bn_not(out: Mut<'_>, a: Ref<'_>) {
    bn::not(out.as_slice(), op(a));
}

/// The bitwise AND of two integers.
#[ffi_export]
pub fn xtce_bn_bitand(out: Mut<'_>, a: Ref<'_>, b: Ref<'_>) {
    bn::bitand(out.as_slice(), op(a), op(b));
}

/// The bitwise OR of two integers.
#[ffi_export]
pub fn xtce_bn_bitor(out: Mut<'_>, a: Ref<'_>, b: Ref<'_>) {
    bn::bitor(out.as_slice(), op(a), op(b));
}

/// The bitwise exclusive OR of two integers.
#[ffi_export]
pub fn xtce_bn_bitxor(out: Mut<'_>, a: Ref<'_>, b: Ref<'_>) {
    bn::bitxor(out.as_slice(), op(a), op(b));
}

/// Counts the bits of an integer that are set.
#[ffi_export]
pub fn xtce_bn_count_ones(a: Ref<'_>) -> c_uint {
    bn::count_ones(a.as_slice())
}

/// Counts the bits of an integer that are clear.
#[ffi_export]
pub fn xtce_bn_count_zeros(a: Ref<'_>) -> c_uint {
    bn::count_zeros(a.as_slice())
}

/// Counts an integer's leading bits that equal `one`.
#[ffi_export]
pub fn xtce_bn_leading_(a: Ref<'_>, one: bool) -> c_uint {
    bn::leading(a.as_slice(), one)
}

/// Counts an integer's trailing bits that equal `one`.
#[ffi_export]
pub fn xtce_bn_trailing_(a: Ref<'_>, one: bool) -> c_uint {
    bn::trailing(a.as_slice(), one)
}

/// Counts an integer's leading zero bits.
#[ffi_export]
pub fn xtce_bn_leading_zeros(a: Ref<'_>) -> c_uint {
    bn::leading_zeros(a.as_slice())
}

/// Counts an integer's leading one bits.
#[ffi_export]
pub fn xtce_bn_leading_ones(a: Ref<'_>) -> c_uint {
    bn::leading_ones(a.as_slice())
}

/// Counts an integer's trailing zero bits.
#[ffi_export]
pub fn xtce_bn_trailing_zeros(a: Ref<'_>) -> c_uint {
    bn::trailing_zeros(a.as_slice())
}

/// Counts an integer's trailing one bits.
#[ffi_export]
pub fn xtce_bn_trailing_ones(a: Ref<'_>) -> c_uint {
    bn::trailing_ones(a.as_slice())
}

/// The bits needed to hold an integer as unsigned.
#[ffi_export]
pub fn xtce_bn_bit_width(a: Ref<'_>) -> c_uint {
    bn::bit_width(a.as_slice())
}

/// Whether an integer, as unsigned, is a power of two.
#[ffi_export]
pub fn xtce_bn_is_power_of_two(a: Ref<'_>) -> bool {
    bn::is_power_of_two(a.as_slice())
}

// --- shifts and rotations -------------------------------------------------

/// Shifts an integer left by any number of bits.
#[ffi_export]
pub fn xtce_bn_shl_bits_(out: Mut<'_>, a: Ref<'_>, k: usize) {
    bn::shl_bits(out.as_slice(), op(a), k);
}

/// Shifts an integer right by any number of bits, `fill` coming in.
#[ffi_export]
pub fn xtce_bn_shr_bits_(out: Mut<'_>, a: Ref<'_>, k: usize, fill: u8) {
    bn::shr_bits(out.as_slice(), op(a), k, fill);
}

/// bnum's overflowing_shl.
#[ffi_export]
pub fn xtce_bn_overflowing_shl(out: Mut<'_>, a: Ref<'_>, k: c_uint) -> bool {
    bn::overflowing_shl(out.as_slice(), op(a), k)
}

/// bnum's overflowing_shr.
#[ffi_export]
pub fn xtce_bn_overflowing_shr(
    out: Mut<'_>,
    a: Ref<'_>,
    s: bool,
    k: c_uint,
) -> bool {
    bn::overflowing_shr(out.as_slice(), op(a), s, k)
}

/// bnum's wrapping_shl.
#[ffi_export]
pub fn xtce_bn_wrapping_shl(out: Mut<'_>, a: Ref<'_>, k: c_uint) {
    bn::wrapping_shl(out.as_slice(), op(a), k);
}

/// bnum's wrapping_shr.
#[ffi_export]
pub fn xtce_bn_wrapping_shr(out: Mut<'_>, a: Ref<'_>, s: bool, k: c_uint) {
    bn::wrapping_shr(out.as_slice(), op(a), s, k);
}

/// bnum's checked_shl.
#[ffi_export]
pub fn xtce_bn_checked_shl(out: Mut<'_>, a: Ref<'_>, k: c_uint) -> bool {
    bn::checked_shl(out.as_slice(), op(a), k)
}

/// bnum's checked_shr.
#[ffi_export]
pub fn xtce_bn_checked_shr(
    out: Mut<'_>,
    a: Ref<'_>,
    s: bool,
    k: c_uint,
) -> bool {
    bn::checked_shr(out.as_slice(), op(a), s, k)
}

/// bnum's unbounded_shl.
#[ffi_export]
pub fn xtce_bn_unbounded_shl(out: Mut<'_>, a: Ref<'_>, k: c_uint) {
    bn::unbounded_shl(out.as_slice(), op(a), k);
}

/// bnum's unbounded_shr.
#[ffi_export]
pub fn xtce_bn_unbounded_shr(out: Mut<'_>, a: Ref<'_>, s: bool, k: c_uint) {
    bn::unbounded_shr(out.as_slice(), op(a), s, k);
}

/// Rotates an integer's bits left.
#[ffi_export]
pub fn xtce_bn_rotate_left(out: Mut<'_>, a: Ref<'_>, k: c_uint) {
    bn::rotate_left(out.as_slice(), op(a), k);
}

/// Rotates an integer's bits right.
#[ffi_export]
pub fn xtce_bn_rotate_right(out: Mut<'_>, a: Ref<'_>, k: c_uint) {
    bn::rotate_right(out.as_slice(), op(a), k);
}

// --- addition and subtraction ---------------------------------------------

/// Adds two integers and a carry, as unsigned.
#[ffi_export]
pub fn xtce_bn_add_(
    out: Mut<'_>,
    a: Ref<'_>,
    b: Ref<'_>,
    carry: c_uint,
) -> c_uint {
    bn::add(out.as_slice(), op(a), op(b), carry)
}

/// Subtracts one integer from another, as unsigned.
#[ffi_export]
pub fn xtce_bn_sub_(out: Mut<'_>, a: Ref<'_>, b: Ref<'_>) -> c_uint {
    bn::sub(out.as_slice(), op(a), op(b))
}

/// Adds two integers, wrapping on overflow.
#[ffi_export]
pub fn xtce_bn_overflowing_add(
    out: Mut<'_>,
    a: Ref<'_>,
    b: Ref<'_>,
    s: bool,
) -> bool {
    bn::overflowing_add(out.as_slice(), op(a), op(b), s)
}

/// Subtracts one integer from another, wrapping on overflow.
#[ffi_export]
pub fn xtce_bn_overflowing_sub(
    out: Mut<'_>,
    a: Ref<'_>,
    b: Ref<'_>,
    s: bool,
) -> bool {
    bn::overflowing_sub(out.as_slice(), op(a), op(b), s)
}

/// Negates an integer, wrapping on overflow.
#[ffi_export]
pub fn xtce_bn_overflowing_neg(out: Mut<'_>, a: Ref<'_>, s: bool) -> bool {
    bn::overflowing_neg(out.as_slice(), op(a), s)
}

/// Takes an integer's absolute value, wrapping on overflow.
#[ffi_export]
pub fn xtce_bn_overflowing_abs(out: Mut<'_>, a: Ref<'_>, s: bool) -> bool {
    bn::overflowing_abs(out.as_slice(), op(a), s)
}

/// An integer's absolute value as unsigned.
#[ffi_export]
pub fn xtce_bn_unsigned_abs(out: Mut<'_>, a: Ref<'_>, s: bool) {
    bn::unsigned_abs(out.as_slice(), op(a), s);
}

/// The absolute difference of two integers, as unsigned.
#[ffi_export]
pub fn xtce_bn_abs_diff(out: Mut<'_>, a: Ref<'_>, b: Ref<'_>, s: bool) {
    bn::abs_diff(out.as_slice(), op(a), op(b), s);
}

// --- multiplication and division ------------------------------------------

/// Whether an unsigned magnitude fits a signed integer of its size.
#[ffi_export]
pub fn xtce_bn_mag_fits_(a: Ref<'_>, neg: bool) -> bool {
    bn::mag_fits(a.as_slice(), neg)
}

/// Negates an integer in place, ignoring overflow.
#[ffi_export]
pub fn xtce_bn_negate_(a: Mut<'_>) {
    bn::negate(a.as_slice());
}

/// Multiplies two integers, wrapping on overflow.
#[ffi_export]
pub fn xtce_bn_overflowing_mul(
    out: Mut<'_>,
    a: Ref<'_>,
    b: Ref<'_>,
    s: bool,
) -> bool {
    bn::overflowing_mul(out.as_slice(), op(a), op(b), s)
}

/// Gives C what a division gave.
///
/// # Arguments
///
/// * `got`      - Whether the quotient overflowed, or `None` if the
///                division failed.
/// * `overflow` - Filled in with whether the quotient overflowed, if not
///                NULL.
///
/// # Returns
///
/// False if the division failed.
fn division(got: Option<bool>, overflow: Option<&mut bool>) -> bool {
    if let Some(o) = overflow {
        *o = got == Some(true);
    }
    got.is_some()
}

/// Divides one integer by another, rounding toward zero.
#[ffi_export]
pub fn xtce_bn_div_rem_(
    q: Mut<'_>,
    r: Mut<'_>,
    a: Ref<'_>,
    b: Ref<'_>,
    s: bool,
    overflow: Option<&mut bool>,
) -> bool {
    let got = bn::div_rem(q.as_slice(), r.as_slice(), op(a), op(b), s);
    division(got, overflow)
}

/// Divides one integer by another, failing on overflow.
#[ffi_export]
pub fn xtce_bn_checked_div(
    out: Mut<'_>,
    a: Ref<'_>,
    b: Ref<'_>,
    s: bool,
    scratch: Mut<'_>,
) -> bool {
    bn::checked_div(out.as_slice(), op(a), op(b), s, scratch.as_slice())
}

/// The remainder of a division, failing on overflow.
#[ffi_export]
pub fn xtce_bn_checked_rem(
    out: Mut<'_>,
    a: Ref<'_>,
    b: Ref<'_>,
    s: bool,
    scratch: Mut<'_>,
) -> bool {
    bn::checked_rem(out.as_slice(), op(a), op(b), s, scratch.as_slice())
}

/// bnum's overflowing_div.
///
/// # Arguments
///
/// * `out`     - The quotient.
/// * `a`       - The dividend, or no bytes for the output.
/// * `b`       - The divisor, or no bytes for the output.
/// * `s`       - Whether they are signed.
/// * `scratch` - Room for the remainder.
/// * `ok`      - Set to false if `b` is zero, else true.
///
/// # Returns
///
/// Whether the quotient overflowed.
#[ffi_export]
pub fn xtce_bn_overflowing_div(
    out: Mut<'_>,
    a: Ref<'_>,
    b: Ref<'_>,
    s: bool,
    scratch: Mut<'_>,
    ok: &mut bool,
) -> bool {
    let got = bn::overflowing_div(
        out.as_slice(),
        op(a),
        op(b),
        s,
        scratch.as_slice(),
    );
    *ok = got.is_some();
    got == Some(true)
}

/// bnum's overflowing_rem.
///
/// # Arguments
///
/// * `out`     - The remainder.
/// * `a`       - The dividend, or no bytes for the output.
/// * `b`       - The divisor, or no bytes for the output.
/// * `s`       - Whether they are signed.
/// * `scratch` - Room for the quotient.
/// * `ok`      - Set to false if `b` is zero, else true.
///
/// # Returns
///
/// Whether the quotient overflowed.
#[ffi_export]
pub fn xtce_bn_overflowing_rem(
    out: Mut<'_>,
    a: Ref<'_>,
    b: Ref<'_>,
    s: bool,
    scratch: Mut<'_>,
    ok: &mut bool,
) -> bool {
    let got = bn::overflowing_rem(
        out.as_slice(),
        op(a),
        op(b),
        s,
        scratch.as_slice(),
    );
    *ok = got.is_some();
    got == Some(true)
}

/// Divides one integer by another, Euclidean style.
#[ffi_export]
pub fn xtce_bn_div_rem_euclid_(
    q: Mut<'_>,
    r: Mut<'_>,
    a: Ref<'_>,
    b: Ref<'_>,
    s: bool,
    overflow: Option<&mut bool>,
) -> bool {
    let got = bn::div_rem_euclid(q.as_slice(), r.as_slice(), op(a), op(b), s);
    division(got, overflow)
}

/// Divides Euclidean style, failing on overflow.
#[ffi_export]
pub fn xtce_bn_checked_div_euclid(
    out: Mut<'_>,
    a: Ref<'_>,
    b: Ref<'_>,
    s: bool,
    scratch: Mut<'_>,
) -> bool {
    bn::checked_div_euclid(out.as_slice(), op(a), op(b), s, scratch.as_slice())
}

/// The Euclidean remainder, failing on overflow.
#[ffi_export]
pub fn xtce_bn_checked_rem_euclid(
    out: Mut<'_>,
    a: Ref<'_>,
    b: Ref<'_>,
    s: bool,
    scratch: Mut<'_>,
) -> bool {
    bn::checked_rem_euclid(out.as_slice(), op(a), op(b), s, scratch.as_slice())
}

// --- wrapping, checked and saturating forms -------------------------------

/// Adds, wrapping on overflow.
#[ffi_export]
pub fn xtce_bn_wrapping_add(out: Mut<'_>, a: Ref<'_>, b: Ref<'_>) {
    bn::wrapping_add(out.as_slice(), op(a), op(b));
}

/// Subtracts, wrapping on overflow.
#[ffi_export]
pub fn xtce_bn_wrapping_sub(out: Mut<'_>, a: Ref<'_>, b: Ref<'_>) {
    bn::wrapping_sub(out.as_slice(), op(a), op(b));
}

/// Multiplies, wrapping on overflow.
#[ffi_export]
pub fn xtce_bn_wrapping_mul(out: Mut<'_>, a: Ref<'_>, b: Ref<'_>, s: bool) {
    bn::wrapping_mul(out.as_slice(), op(a), op(b), s);
}

/// Negates, wrapping on overflow.
#[ffi_export]
pub fn xtce_bn_wrapping_neg(out: Mut<'_>, a: Ref<'_>) {
    bn::wrapping_neg(out.as_slice(), op(a));
}

/// Takes the absolute value, MIN staying MIN.
#[ffi_export]
pub fn xtce_bn_wrapping_abs(out: Mut<'_>, a: Ref<'_>, s: bool) {
    bn::wrapping_abs(out.as_slice(), op(a), s);
}

/// Adds, failing on overflow.
#[ffi_export]
pub fn xtce_bn_checked_add(
    out: Mut<'_>,
    a: Ref<'_>,
    b: Ref<'_>,
    s: bool,
) -> bool {
    bn::checked_add(out.as_slice(), op(a), op(b), s)
}

/// Subtracts, failing on overflow.
#[ffi_export]
pub fn xtce_bn_checked_sub(
    out: Mut<'_>,
    a: Ref<'_>,
    b: Ref<'_>,
    s: bool,
) -> bool {
    bn::checked_sub(out.as_slice(), op(a), op(b), s)
}

/// Multiplies, failing on overflow.
#[ffi_export]
pub fn xtce_bn_checked_mul(
    out: Mut<'_>,
    a: Ref<'_>,
    b: Ref<'_>,
    s: bool,
) -> bool {
    bn::checked_mul(out.as_slice(), op(a), op(b), s)
}

/// Negates, failing on overflow.
#[ffi_export]
pub fn xtce_bn_checked_neg(out: Mut<'_>, a: Ref<'_>, s: bool) -> bool {
    bn::checked_neg(out.as_slice(), op(a), s)
}

/// Takes the absolute value, failing for MIN.
#[ffi_export]
pub fn xtce_bn_checked_abs(out: Mut<'_>, a: Ref<'_>, s: bool) -> bool {
    bn::checked_abs(out.as_slice(), op(a), s)
}

/// Sets an integer to MIN if `negative`, else MAX.
#[ffi_export]
pub fn xtce_bn_saturate_(out: Mut<'_>, s: bool, negative: bool) {
    bn::saturate(out.as_slice(), s, negative);
}

/// Adds, saturating on overflow.
#[ffi_export]
pub fn xtce_bn_saturating_add(out: Mut<'_>, a: Ref<'_>, b: Ref<'_>, s: bool) {
    bn::saturating_add(out.as_slice(), op(a), op(b), s);
}

/// Subtracts, saturating on overflow.
#[ffi_export]
pub fn xtce_bn_saturating_sub(out: Mut<'_>, a: Ref<'_>, b: Ref<'_>, s: bool) {
    bn::saturating_sub(out.as_slice(), op(a), op(b), s);
}

/// Multiplies, saturating on overflow.
#[ffi_export]
pub fn xtce_bn_saturating_mul(out: Mut<'_>, a: Ref<'_>, b: Ref<'_>, s: bool) {
    bn::saturating_mul(out.as_slice(), op(a), op(b), s);
}

/// Negates, saturating on overflow.
#[ffi_export]
pub fn xtce_bn_saturating_neg(out: Mut<'_>, a: Ref<'_>, s: bool) {
    bn::saturating_neg(out.as_slice(), op(a), s);
}

/// Takes the absolute value, MIN giving MAX.
#[ffi_export]
pub fn xtce_bn_saturating_abs(out: Mut<'_>, a: Ref<'_>, s: bool) {
    bn::saturating_abs(out.as_slice(), op(a), s);
}

// --- small operands -------------------------------------------------------

/// Computes out = a * m + add, as unsigned.
#[ffi_export]
pub fn xtce_bn_mul_small(out: Mut<'_>, a: Ref<'_>, m: u32, add: u32) -> u32 {
    bn::mul_small(out.as_slice(), op(a), m, add)
}

/// Computes out = a / d, as unsigned.
#[ffi_export]
pub fn xtce_bn_div_small(out: Mut<'_>, a: Ref<'_>, d: u32) -> u32 {
    bn::div_small(out.as_slice(), op(a), d)
}

// --- text -----------------------------------------------------------------

/// Writes an integer in a radix, as bnum's to_str_radix does.
#[ffi_export]
pub fn xtce_bn_to_str_radix(
    a: Ref<'_>,
    s: bool,
    radix: c_uint,
    scratch: Mut<'_>,
    buf: Mut<'_>,
) -> usize {
    bn::to_str_radix(op(a), s, radix, scratch.as_slice(), buf.as_slice())
}

/// Parses an integer, as bnum's from_str_radix does.
#[ffi_export]
pub fn xtce_bn_from_str_radix(
    out: Mut<'_>,
    s: bool,
    str: Ref<'_>,
    radix: c_uint,
) -> c_int {
    bn::from_str_radix(out.as_slice(), s, str.as_slice(), radix)
}

// --- floats ---------------------------------------------------------------

/// Bit `k` of an integer's magnitude.
#[ffi_export]
pub fn xtce_bn_mag_bit_(a: Ref<'_>, neg: bool, low: c_uint, k: c_uint) -> bool {
    bn::mag_bit(a.as_slice(), neg, low, k)
}

/// Converts an integer to a double, as bnum's `as` does.
#[ffi_export]
pub fn xtce_bn_to_f64(a: Ref<'_>, s: bool) -> f64 {
    bn::to_f64(a.as_slice(), s)
}

/// Converts a double to an unsigned integer, as bnum casts it.
#[ffi_export]
pub fn xtce_bn_uint_from_f64_(out: Mut<'_>, x: f64) {
    bn::uint_from_f64(out.as_slice(), x);
}

/// Converts a double to an integer, as bnum's `as` does.
#[ffi_export]
pub fn xtce_bn_from_f64(out: Mut<'_>, s: bool, x: f64) {
    bn::from_f64(out.as_slice(), s, x);
}
