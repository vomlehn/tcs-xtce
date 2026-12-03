//! The packet runtime as the C interface presents it: packets read from
//! and written into buffers the caller owns and never grows, with all of a
//! reader's or writer's state in plain values that a C struct can hold
//! between calls, and nothing allocated.
//!
//! The `tcsxtce-c` crate, which builds `libtcsxtce` for C and C++, defines
//! the functions of `tcsxtce.h` by calling what is here and in
//! [`crate::packet`]; this module holds what the C interface does that
//! [`crate::packet`] doesn't, or does differently, such as writing into a
//! fixed buffer that can run out of room
//! ([`PacketError::NoSpace`](crate::packet::PacketError::NoSpace)).
//! Reading uses [`crate::packet::BitReader`] itself, resumed from the C
//! reader's state for each call.

pub mod algorithm;
pub mod batch;
pub mod stream;
pub mod string;
pub mod text;
pub mod wide;
pub mod writer;

pub use text::Text;
pub use writer::FlatWriter;

pub use crate::packet::{mask, position, reflect, swap_bytes_padded};
use crate::packet::{BitReader, ByteOrder, PacketError, Result};

/// Gives the bit and byte order of a field, as the C interface states it:
/// a number, `BIG`, `LITTLE` or `LIST`, and the list.
///
/// # Arguments
///
/// * `order` - [`BIG`], [`LITTLE`] or [`LIST`]; any other number is taken
///             as [`LIST`].
/// * `list`  - Each group's significance in bytes, for [`LIST`].
///
/// # Returns
///
/// The order.
pub fn byte_order(order: i32, list: &[u8]) -> ByteOrder<'_> {
    match order {
        BIG => ByteOrder::Big,
        LITTLE => ByteOrder::Little,
        _ => ByteOrder::List(list),
    }
}

/// The first group of a field is its most significant: `XTCE_PK_BIG`.
pub const BIG: i32 = 0;
/// The first group of a field is its least significant: `XTCE_PK_LITTLE`.
pub const LITTLE: i32 = 1;
/// A list gives each group's significance: `XTCE_PK_LIST`.
pub const LIST: i32 = 2;

/// Reverses the order of the whole bytes of a field, as
/// `xtce_pk_swap_bytes` does: only the low `bits / 8` bytes are kept.
///
/// # Arguments
///
/// * `v`    - The field's value, in its low `bits` bits.
/// * `bits` - The field's size in bits, a multiple of 8 up to 64.
///
/// # Returns
///
/// `v` with its low `bits / 8` bytes in reverse order.
pub fn swap_bytes(v: u64, bits: u32) -> u64 {
    (0..bits / 8).fold(0, |out, i| (out << 8) | ((v >> (8 * i)) & 0xff))
}

/// ORs `v << shift` into a 128-bit value; bits shifted past bit 127 are
/// lost, and a shift of 128 or more ORs nothing.
///
/// # Arguments
///
/// * `x`     - The value.
/// * `v`     - The bits to OR in.
/// * `shift` - How far to shift them left.
///
/// # Returns
///
/// The value with the bits ORed in.
pub fn or128(x: u128, v: u64, shift: u32) -> u128 {
    x | u128::from(v).checked_shl(shift).unwrap_or(0)
}

/// Shifts a 128-bit value right.
///
/// # Arguments
///
/// * `x`     - The value.
/// * `shift` - How far to shift it, in bits; 128 or more gives 0.
///
/// # Returns
///
/// The low 64 bits of the shifted value.
pub fn shr128(x: u128, shift: u32) -> u64 {
    x.checked_shr(shift).unwrap_or(0) as u64
}

/// Puts a value's encoding, which its segments gathered into one integer,
/// at the start of 8 bytes, first bit first.
///
/// # Arguments
///
/// * `raw`   - The encoding, its last bit least significant.
/// * `total` - The encoding's size in bits, 1 to 64.
///
/// # Returns
///
/// The bytes, the encoding's first bit the first byte's most significant.
pub fn segment_bytes(raw: u64, total: u32) -> [u8; 8] {
    (raw << (64 - total)).to_be_bytes()
}

/// Gets the encoding at the start of 8 bytes, as [`segment_bytes`] puts it
/// there.
///
/// # Arguments
///
/// * `b`     - The bytes.
/// * `total` - The encoding's size in bits, 1 to 64.
///
/// # Returns
///
/// The encoding, its last bit least significant.
pub fn segment_bits(b: [u8; 8], total: u32) -> u64 {
    u64::from_be_bytes(b) >> (64 - total)
}

/// Gets a word of data for a checksum, stopping at bit `end` and padding
/// with zero bits.
///
/// # Arguments
///
/// * `data`  - The packet.
/// * `q`     - The bit the word starts at.
/// * `end`   - The bit past the last the checksum covers.
/// * `width` - The word's size in bits, 1 to 64.
///
/// # Returns
///
/// The word, its first bit most significant, and how many of its bits are
/// data.
pub fn word_at(data: &[u8], q: usize, end: usize, width: u32) -> (u64, u32) {
    let n = (end.wrapping_sub(q)).min(width as usize) as u32;
    let w = (0..n as usize).fold(0u64, |w, i| {
        (w << 1) | u64::from((data[(q + i) / 8] >> (7 - (q + i) % 8)) & 1)
    });
    (w << (width - n), n)
}

/// Finds where the container that a length field just read measures ends,
/// `v - adjust` bytes after the field, as a 64-bit number: a length of
/// more than half of what one holds is refused.
///
/// # Arguments
///
/// * `r`      - The reader, just past the length field.
/// * `v`      - The length field's value.
/// * `adjust` - What to subtract from `v` to get the bytes after the
///              field.
/// * `field`  - The length field's name, for errors.
///
/// # Returns
///
/// The end, in bytes from the packet's start.
///
/// # Errors
///
/// `BadLength` if `v` is too large or `v - adjust` is negative.
pub fn span_end(
    r: &BitReader,
    v: u64,
    adjust: i64,
    field: &'static str,
) -> Result<i64> {
    if v > i64::MAX as u64 / 2 || (v as i64).wrapping_sub(adjust) < 0 {
        return Err(PacketError::BadLength { field });
    }
    Ok((r.position().div_ceil(8) as i64)
        .wrapping_add(v as i64)
        .wrapping_sub(adjust))
}

/// Computes a checksum with a function the application gives, over the
/// bits from `start` to `end` of a packet: `end` before `start` covers
/// none, as [`crate::packet::checksum`] takes it.
///
/// # Arguments
///
/// * `f`     - The function, given the packet and the bits it covers.
/// * `data`  - The packet.
/// * `start` - The first bit the checksum covers.
/// * `end`   - The bit past the last it covers.
///
/// # Returns
///
/// What `f` gives.
pub fn custom_checksum<F>(f: F, data: &[u8], start: usize, end: usize) -> u64
where
    F: FnOnce(&[u8], usize, usize) -> u64,
{
    f(data, start, end.max(start))
}
