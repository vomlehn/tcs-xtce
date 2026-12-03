//! Raw fields of more than 64 bits: the `xtce_pk_wide_` functions, on
//! [`tcsxtce::flat::wide`].
//!
//! Each field or value is a `c_slice` of its bytes, least significant
//! first, as in [`crate::bnum`], whose conventions for an operand that is
//! the output, and for scratch room, these share.

use core::ffi::{c_int, c_uint};

use safer_ffi::prelude::*;
use tcsxtce::flat::{self, wide};
use tcsxtce::packet::{self, IntEncoding};

use crate::bnum::{op, Mut, Ref};
use crate::error::{status, xtce_pk_error, Name, FIELD};
use crate::number::{
    rounding, write_encoding, XTCE_PK_ONES_COMPLEMENT, XTCE_PK_TWOS_COMPLEMENT,
    XTCE_PK_UNSIGNED,
};

/// The bytes of a 64-bit integer, least significant first, to compare it
/// with a wider one.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_pk_le64 {
    /// The bytes.
    pub bytes: [u8; 8],
}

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

/// The bytes of an unsigned 64-bit integer.
#[ffi_export]
pub fn xtce_pk_le64_u(v: u64) -> xtce_pk_le64 {
    xtce_pk_le64 {
        bytes: wide::le64_u(v),
    }
}

/// The bytes of a signed 64-bit integer.
#[ffi_export]
pub fn xtce_pk_le64_i(v: i64) -> xtce_pk_le64 {
    xtce_pk_le64 {
        bytes: wide::le64_i(v),
    }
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
    list: Ref<'_>,
) -> c_uint {
    let order = flat::byte_order(order, list.as_slice());
    packet::group_shift(bits, done, len, j as usize, order)
}

/// Clears the bits of an integer from bit `k` up.
#[ffi_export]
pub fn xtce_pk_wide_keep(v: Mut<'_>, k: c_uint) {
    wide::keep(v.as_slice(), k);
}

/// Converts a wide raw field to its value in place.
#[ffi_export]
pub fn xtce_pk_wide_to_signed(v: Mut<'_>, bits: c_uint, enc: c_int) {
    wide::to_signed(v.as_slice(), bits, read_encoding(enc));
}

/// Checks that an unsigned value fits in a field.
#[ffi_export]
pub fn xtce_pk_wide_from_unsigned(
    v: Ref<'_>,
    bits: c_uint,
    f: Name,
    err: Option<&mut xtce_pk_error>,
) -> c_int {
    status(err, wide::from_unsigned(v.as_slice(), bits, FIELD), f)
}

/// Converts a wide signed value to its raw field in place.
#[ffi_export]
pub fn xtce_pk_wide_from_signed(
    v: Mut<'_>,
    bits: c_uint,
    enc: c_int,
    f: Name,
    err: Option<&mut xtce_pk_error>,
) -> c_int {
    let enc = write_encoding(enc);
    status(err, wide::from_signed(v.as_slice(), bits, enc, FIELD), f)
}

/// Converts a wide raw field to a double.
#[ffi_export]
pub fn xtce_pk_wide_to_double(
    raw: Ref<'_>,
    bits: c_uint,
    enc: c_int,
    scratch: Mut<'_>,
) -> f64 {
    let enc = read_encoding(enc);
    wide::to_double(op(raw), bits, enc, scratch.as_slice())
}

/// Rounds an engineering value to a wide raw field.
///
/// # Arguments
///
/// * `x`    - The engineering value, after any inverse calibrator.
/// * `bits` - The bits of the field.
/// * `enc`  - Its integer encoding.
/// * `mode` - How it is rounded.
/// * `f`    - The field, for the error.
/// * `err`  - The error to fill in, or NULL.
/// * `out`  - The raw field.
///
/// # Returns
///
/// 0, or `XTCE_PK_OUT_OF_RANGE` unless the field holds the rounded value.
#[ffi_export]
pub fn xtce_pk_double_to_wide(
    x: f64,
    bits: c_uint,
    enc: c_int,
    mode: c_int,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: Mut<'_>,
) -> c_int {
    let (enc, mode) = (write_encoding(enc), rounding(mode));
    let done = wide::double_to_wide(x, bits, enc, mode, FIELD, out.as_slice());
    status(err, done, f)
}

/// Decodes a wide BCD field in place.
///
/// # Arguments
///
/// * `v`       - The raw field; replaced by its value.
/// * `bits`    - The field's size in bits.
/// * `packed`  - Whether it is packed BCD.
/// * `f`       - The field, for the error.
/// * `err`     - The error to fill in, or NULL.
/// * `scratch` - Working room, of `v`'s size.
///
/// # Returns
///
/// 0, or `XTCE_PK_INVALID_VALUE` for any bits that are not BCD.
#[ffi_export]
pub fn xtce_pk_wide_bcd_decode(
    v: Mut<'_>,
    bits: c_uint,
    packed: bool,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    scratch: Mut<'_>,
) -> c_int {
    let (v, s) = (v.as_slice(), scratch.as_slice());
    status(err, wide::bcd_decode(v, bits, packed, FIELD, s), f)
}

/// Encodes a wide value as a BCD field in place.
///
/// # Arguments
///
/// * `v`       - The value; replaced by the BCD field.
/// * `bits`    - The field's size in bits.
/// * `packed`  - Whether it is packed BCD.
/// * `f`       - The field, for the error.
/// * `err`     - The error to fill in, or NULL.
/// * `scratch` - Working room, of `v`'s size.
///
/// # Returns
///
/// 0, or `XTCE_PK_OUT_OF_RANGE` unless the field's digits hold the value.
#[ffi_export]
pub fn xtce_pk_wide_bcd_encode(
    v: Mut<'_>,
    bits: c_uint,
    packed: bool,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    scratch: Mut<'_>,
) -> c_int {
    let (v, s) = (v.as_slice(), scratch.as_slice());
    status(err, wide::bcd_encode(v, bits, packed, FIELD, s), f)
}
