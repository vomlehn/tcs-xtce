//! Raw fields of more than 64 bits: the `xtce_pk_wide_` functions.
//!
//! Integers are at most 128 bits, tcs-xtce's limit: a raw field of more
//! than 64 bits is an [`xtce_u128`], and its value an [`xtce_u128`] or,
//! when signed, an [`xtce_i128`]. The functions are those of
//! [`tcsxtce::packet`] that generated Rust calls.

use core::ffi::{c_int, c_uint};

use safer_ffi::prelude::*;
use tcsxtce::flat;
use tcsxtce::packet::{self, IntEncoding};

use crate::error::{status, xtce_pk_error, Name, FIELD};
use crate::int128::{xtce_i128, xtce_u128};
use crate::number::{
    rounding, write_encoding, XTCE_PK_ONES_COMPLEMENT, XTCE_PK_TWOS_COMPLEMENT,
    XTCE_PK_UNSIGNED,
};

/// Gives the encoding of a wide field that is read, as C's
/// `xtce_pk_wide_to_signed` takes it: any other number reads as
/// sign-magnitude.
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
        XTCE_PK_UNSIGNED => IntEncoding::Unsigned,
        XTCE_PK_TWOS_COMPLEMENT => IntEncoding::TwosComplement,
        XTCE_PK_ONES_COMPLEMENT => IntEncoding::OnesComplement,
        _ => IntEncoding::SignMagnitude,
    }
}

/// Fills in an out-parameter with a result's value, and gives the status
/// C's functions return for it.
///
/// # Arguments
///
/// * `r`   - The result.
/// * `f`   - The field, for the error.
/// * `err` - The error to fill in, or NULL.
/// * `out` - Filled in with the value, if there is one; left alone
///           otherwise.
///
/// # Returns
///
/// 0, or the error's `XTCE_PK_*` code.
fn give(
    r: packet::Result<u128>,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut xtce_u128,
) -> c_int {
    let r = r.map(|v| *out = v.into());
    status(err, r, f)
}

/// The significance of the lowest bit of a group of a field.
///
/// # Arguments
///
/// * `bits`  - The field's size in bits.
/// * `done`  - The bits of the groups before this one.
/// * `len`   - The bits of this group.
/// * `j`     - The group's index.
/// * `order` - `XTCE_PK_BIG`, `XTCE_PK_LITTLE` or `XTCE_PK_LIST`.
/// * `list`  - For `XTCE_PK_LIST`, each group's significance in bytes,
///             to group `j` at least.
///
/// # Returns
///
/// The bit number, 0 for least significant, of the group's lowest bit.
#[ffi_export]
pub fn xtce_pk_group_shift(
    bits: c_uint,
    done: c_uint,
    len: c_uint,
    j: c_uint,
    order: c_int,
    list: c_slice::Ref<'_, u8>,
) -> c_uint {
    let order = flat::byte_order(order, list.as_slice());
    packet::group_shift(bits, done, len, j as usize, order)
}

/// Converts a wide raw field to its value.
///
/// # Arguments
///
/// * `raw`  - The raw field.
/// * `bits` - Its size in bits, 1 to 128.
/// * `enc`  - Its integer encoding.
///
/// # Returns
///
/// The value; for `XTCE_PK_UNSIGNED`, the raw field's bits.
#[ffi_export]
pub fn xtce_pk_wide_to_signed(
    raw: xtce_u128,
    bits: c_uint,
    enc: c_int,
) -> xtce_i128 {
    packet::wide_to_signed(raw.into(), bits, read_encoding(enc)).into()
}

/// Checks that an unsigned value fits in a field.
///
/// # Arguments
///
/// * `v`    - The value.
/// * `bits` - The field's size in bits, 1 to 128.
/// * `f`    - The field, for the error.
/// * `err`  - The error to fill in, or NULL.
///
/// # Returns
///
/// 0, or `XTCE_PK_OUT_OF_RANGE` if it does not fit.
#[ffi_export]
pub fn xtce_pk_wide_from_unsigned(
    v: xtce_u128,
    bits: c_uint,
    f: Name,
    err: Option<&mut xtce_pk_error>,
) -> c_int {
    let r = packet::wide_from_unsigned(v.into(), bits, FIELD);
    status(err, r.map(|_| ()), f)
}

/// Converts a wide signed value to its raw field.
///
/// # Arguments
///
/// * `v`    - The value.
/// * `bits` - The field's size in bits, 1 to 128.
/// * `enc`  - Its integer encoding.
/// * `f`    - The field, for the error.
/// * `err`  - The error to fill in, or NULL.
/// * `out`  - Filled in with the raw field.
///
/// # Returns
///
/// 0, or `XTCE_PK_OUT_OF_RANGE`, leaving `out` alone, if the encoding
/// can't hold the value.
#[ffi_export]
pub fn xtce_pk_wide_from_signed(
    v: xtce_i128,
    bits: c_uint,
    enc: c_int,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut xtce_u128,
) -> c_int {
    let enc = write_encoding(enc);
    let r = packet::wide_from_signed(v.into(), bits, enc, FIELD);
    give(r, f, err, out)
}

/// Converts a wide raw field to a double.
///
/// # Arguments
///
/// * `raw`  - The raw field.
/// * `bits` - Its size in bits, 1 to 128.
/// * `enc`  - Its integer encoding.
///
/// # Returns
///
/// Its value, rounded to the nearest double, ties to even.
#[ffi_export]
pub fn xtce_pk_wide_to_double(raw: xtce_u128, bits: c_uint, enc: c_int) -> f64 {
    packet::wide_int_to_f64(raw.into(), bits, read_encoding(enc))
}

/// Rounds an engineering value to a wide raw field.
///
/// # Arguments
///
/// * `x`    - The engineering value, after any inverse calibrator.
/// * `bits` - The bits of the field, 1 to 128.
/// * `enc`  - Its integer encoding.
/// * `mode` - How it is rounded.
/// * `f`    - The field, for the error.
/// * `err`  - The error to fill in, or NULL.
/// * `out`  - Filled in with the raw field.
///
/// # Returns
///
/// 0, or `XTCE_PK_OUT_OF_RANGE`, leaving `out` alone, unless the field
/// holds the rounded value.
#[ffi_export]
pub fn xtce_pk_double_to_wide(
    x: f64,
    bits: c_uint,
    enc: c_int,
    mode: c_int,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut xtce_u128,
) -> c_int {
    let (enc, mode) = (write_encoding(enc), rounding(mode));
    give(packet::f64_to_wide(x, bits, enc, FIELD, mode), f, err, out)
}

/// Decodes a wide BCD field.
///
/// # Arguments
///
/// * `raw`    - The raw field.
/// * `bits`   - Its size in bits, at most 128.
/// * `packed` - Whether it is packed BCD.
/// * `f`      - The field, for the error.
/// * `err`    - The error to fill in, or NULL.
/// * `out`    - Filled in with its value.
///
/// # Returns
///
/// 0, or `XTCE_PK_INVALID_VALUE`, leaving `out` alone, for any bits that
/// are not BCD.
#[ffi_export]
pub fn xtce_pk_wide_bcd_decode(
    raw: xtce_u128,
    bits: c_uint,
    packed: bool,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut xtce_u128,
) -> c_int {
    let r = packet::wide_bcd_decode(raw.into(), bits, packed, FIELD);
    give(r, f, err, out)
}

/// Encodes a wide value as a BCD field.
///
/// # Arguments
///
/// * `v`      - The value.
/// * `bits`   - The field's size in bits, at most 128.
/// * `packed` - Whether it is packed BCD.
/// * `f`      - The field, for the error.
/// * `err`    - The error to fill in, or NULL.
/// * `out`    - Filled in with the BCD field.
///
/// # Returns
///
/// 0, or `XTCE_PK_OUT_OF_RANGE`, leaving `out` alone, unless the field's
/// digits hold the value.
#[ffi_export]
pub fn xtce_pk_wide_bcd_encode(
    v: xtce_u128,
    bits: c_uint,
    packed: bool,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut xtce_u128,
) -> c_int {
    let r = packet::wide_bcd_encode(v.into(), bits, packed, FIELD);
    give(r, f, err, out)
}
