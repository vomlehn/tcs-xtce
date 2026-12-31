//! Reading packets: `xtce_pk_reader` and its functions, on
//! [`tcsxtce::packet::BitReader`].

use core::ffi::{c_int, c_void};

use safer_ffi::prelude::*;
use tcsxtce::flat;
use tcsxtce::packet::{
    BitReader, ByteOrder, ReaderState, Result, MAX_GAPS, NO_SPAN,
};

use crate::checksum::{self, xtce_pk_checksum_spec};
use crate::error::{give, xtce_pk_error, Name, FIELD};

/// What C passes for `XTCE_PK_NO_TRANSFORM`: a transform that can't.
pub const NO_TRANSFORM: usize = usize::MAX;

/// Reads big-endian bit fields from `len` bytes at `data`; `pos` is in
/// bits, and `end` is the furthest bit read.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug)]
pub struct xtce_pk_reader<'a> {
    /// The packet's bytes, and how many there are (C's `data` and `len`).
    pub data: c_slice::Ref<'a, u8>,
    /// The position, in bits from the start of the packet.
    pub pos: usize,
    /// The furthest bit read.
    pub end: usize,
    /// Where the reader records errors, or NULL.
    pub err: Option<&'a mut xtce_pk_error>,
    /// Whether strings and binary data are read least significant bit
    /// first.
    pub lsb: bool,
    /// Whether bits no entry occupies must be zero.
    pub check_unused: bool,
    /// Where the reads since the last move began.
    pub mark: usize,
    /// Gaps that moves skipped over, waiting to be checked once the
    /// packet is read, as pairs of their first bit and the bit after their
    /// last; the first `ngaps` pairs are used.
    pub gaps: [usize; 2 * MAX_GAPS],
    /// How many pairs of `gaps` are used.
    pub ngaps: usize,
    /// The bit after the first binary data read under `XTCE_PK_SPAN_REJECT`
    /// whose size isn't whole bytes, or `SIZE_MAX`: reading past it fails
    /// with `XTCE_PK_BINARY_SPAN`.
    pub open_span: usize,
    /// Whether the reader has moved to a place found from the packet's
    /// end.
    pub from_end: bool,
}

/// A FromBinaryTransformAlgorithm that makes bytes: puts what it makes of
/// the first of the `n` bytes at `in` into the `cap` bytes at `out`, sets
/// `*consumed` to how many it took, and returns how many bytes it made, or
/// `XTCE_PK_NO_TRANSFORM` if it can't.
pub type xtce_pk_binary_from_fn = Option<
    extern "C" fn(*const u8, usize, *mut usize, *mut u8, usize) -> usize,
>;

/// A FromBinaryTransformAlgorithm that makes a time: sets `*consumed` to
/// how many of the `n` bytes at `in` it took and `*s` to the time, in
/// seconds, and returns true, or false if it can't.
pub type xtce_pk_time_from_fn =
    Option<extern "C" fn(*const u8, usize, *mut usize, *mut f64) -> bool>;

/// A FromBinaryTransformAlgorithm that makes bytes, as
/// `xtce_pk_binary_from_fn`, given first the `ctx` its call was given,
/// such as the algorithm's inputs.
pub type xtce_pk_binary_from_ctx_fn = Option<
    extern "C" fn(
        *const c_void,
        *const u8,
        usize,
        *mut usize,
        *mut u8,
        usize,
    ) -> usize,
>;

/// A FromBinaryTransformAlgorithm that makes a time, as
/// `xtce_pk_time_from_fn`, given first the `ctx` its call was given, such
/// as the algorithm's inputs.
pub type xtce_pk_time_from_ctx_fn = Option<
    extern "C" fn(
        *const c_void,
        *const u8,
        usize,
        *mut usize,
        *mut f64,
    ) -> bool,
>;

impl<'a> xtce_pk_reader<'a> {
    /// Runs a function of the Rust reader on this one, keeping where it
    /// leaves the reader, and records its error.
    ///
    /// # Arguments
    ///
    /// * `f`  - The C caller's name for the field.
    /// * `op` - What to do with the Rust reader.
    ///
    /// # Returns
    ///
    /// What `op` gave.
    ///
    /// # Errors
    ///
    /// The code of the error `op` gave, which is recorded.
    pub(crate) fn with<T>(
        &mut self,
        f: Name,
        op: impl FnOnce(&mut BitReader<'a>) -> Result<T>,
    ) -> core::result::Result<T, c_int> {
        let mut r = BitReader::resume(
            self.data.as_slice(),
            ReaderState {
                pos: self.pos,
                end: self.end,
                lsb: self.lsb,
                check_unused: self.check_unused,
                // C's reader keeps no record of what a read past the end
                // wanted.
                wanted: 0,
                mark: self.mark,
                gaps: self.gaps,
                ngaps: self.ngaps,
                open_span: self.open_span,
                from_end: self.from_end,
            },
        );
        let got = op(&mut r);
        let state = r.state();
        self.pos = state.pos;
        self.end = state.end;
        self.mark = state.mark;
        self.gaps = state.gaps;
        self.ngaps = state.ngaps;
        self.open_span = state.open_span;
        self.from_end = state.from_end;
        self.data = r.data().into();
        got.map_err(|e| crate::error::record(self.err.as_deref_mut(), &e, f))
    }

    /// Runs a function of the Rust reader that gives nothing back.
    ///
    /// # Arguments
    ///
    /// * `f`  - The C caller's name for the field.
    /// * `op` - What to do with the Rust reader.
    ///
    /// # Returns
    ///
    /// 0, or the error's code.
    fn run(
        &mut self,
        f: Name,
        op: impl FnOnce(&mut BitReader<'a>) -> Result<()>,
    ) -> c_int {
        self.with(f, op).err().unwrap_or(0)
    }

    /// Runs a function of the Rust reader that gives a value back.
    ///
    /// # Arguments
    ///
    /// * `f`   - The C caller's name for the field.
    /// * `out` - Filled in with the value.
    /// * `op`  - What to do with the Rust reader.
    ///
    /// # Returns
    ///
    /// 0, or the error's code.
    fn get<T>(
        &mut self,
        f: Name,
        out: &mut T,
        op: impl FnOnce(&mut BitReader<'a>) -> Result<T>,
    ) -> c_int {
        match self.with(f, op) {
            Ok(v) => {
                *out = v;
                0
            }
            Err(code) => code,
        }
    }
}

/// Makes a reader of a packet, positioned at its first bit.
///
/// # Arguments
///
/// * `data` - The packet's bytes, which must outlive the reader.
/// * `err`  - Where the reader records errors, or NULL.
///
/// # Returns
///
/// The reader.
#[ffi_export]
pub fn xtce_pk_reader_init<'a>(
    data: c_slice::Ref<'a, u8>,
    err: Option<&'a mut xtce_pk_error>,
) -> xtce_pk_reader<'a> {
    xtce_pk_reader {
        data,
        pos: 0,
        end: 0,
        err,
        lsb: false,
        check_unused: false,
        mark: 0,
        gaps: [0; 2 * MAX_GAPS],
        ngaps: 0,
        open_span: NO_SPAN,
        from_end: false,
    }
}

/// Notes that the reader has moved, making its position the furthest
/// bit read if it is past it.
///
/// # Arguments
///
/// * `r` - The reader.
#[ffi_export]
pub fn xtce_pk_read_moved<'a>(r: &'a mut xtce_pk_reader<'a>) {
    let _ = r.with(None, |_| Ok(()));
    r.end = r.end.max(r.pos);
    // A move, not a read: what follows is read from here.
    r.mark = r.pos;
}

/// Checks the bits no entry occupies when `check`: padding, gaps that
/// locations leave, and the bits after the last entry in its byte must be
/// zero.
///
/// # Arguments
///
/// * `r`     - The reader.
/// * `check` - Whether to check them.
#[ffi_export]
pub fn xtce_pk_read_set_check_unused<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    check: bool,
) {
    r.check_unused = check;
}

/// Checks that bits no entry occupies are zero, when asked to.
///
/// # Arguments
///
/// * `r`    - The reader.
/// * `from` - The first of them, in bits.
/// * `to`   - The bit after the last of them.
/// * `f`    - What they are before, for the error.
///
/// # Returns
///
/// 0, or `XTCE_PK_UNUSED` if one is not zero.
#[ffi_export]
pub fn xtce_pk_read_unused<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    from: usize,
    to: usize,
    f: Name,
) -> c_int {
    r.run(f, |b| b.unused(from, to, FIELD))
}

/// Moves to `offset` bits from `start`.  Bits skipped over count as part
/// of the packet.
///
/// # Arguments
///
/// * `r`      - The reader.
/// * `start`  - The bit position the offset is from.
/// * `offset` - The offset in bits, which may be negative.
/// * `f`      - The entry being located, for the error.
///
/// # Returns
///
/// 0, `XTCE_PK_BAD_POSITION` or `XTCE_PK_UNUSED`.
#[ffi_export]
pub fn xtce_pk_read_seek<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    start: usize,
    offset: i64,
    f: Name,
) -> c_int {
    r.run(f, |b| b.seek(start, offset, FIELD))
}

/// Moves `offset` bits from the position.
///
/// # Arguments
///
/// * `r`      - The reader.
/// * `offset` - The offset in bits, which may be negative.
/// * `f`      - The entry being located, for the error.
///
/// # Returns
///
/// 0, `XTCE_PK_BAD_POSITION` or `XTCE_PK_UNUSED`.
#[ffi_export]
pub fn xtce_pk_read_skip<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    offset: i64,
    f: Name,
) -> c_int {
    r.run(f, |b| b.skip(offset, FIELD))
}

/// Moves to `offset` bits from `start`, but not back past the position.
///
/// # Arguments
///
/// * `r`      - The reader.
/// * `start`  - The bit position the offset is from.
/// * `offset` - The offset in bits, which may be negative.
/// * `f`      - The entry being located, for the error.
///
/// # Returns
///
/// 0, `XTCE_PK_BAD_POSITION` or `XTCE_PK_UNUSED`.
#[ffi_export]
pub fn xtce_pk_read_seek_ahead<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    start: usize,
    offset: i64,
    f: Name,
) -> c_int {
    r.run(f, |b| b.seek_ahead(start, offset, FIELD))
}

/// Moves to `back` bits before the end of the packet, which must not be
/// before the position.
///
/// # Arguments
///
/// * `r`    - The reader.
/// * `back` - How many bits before the end of the packet to move to.
/// * `f`    - The entry being located, for the error.
///
/// # Returns
///
/// 0, `XTCE_PK_BAD_POSITION` or `XTCE_PK_UNUSED`.
#[ffi_export]
pub fn xtce_pk_read_seek_end<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    back: usize,
    f: Name,
) -> c_int {
    r.run(f, |b| b.seek_end(back, FIELD))
}

/// Moves to `back` bits before the end of the packet, which may be before
/// the position, so that bits already read are read again.
///
/// # Arguments
///
/// * `r`    - The reader.
/// * `back` - How many bits before the end of the packet to move to.
/// * `f`    - The entry being located, for the error.
///
/// # Returns
///
/// 0, `XTCE_PK_BAD_POSITION` or `XTCE_PK_UNUSED`.
#[ffi_export]
pub fn xtce_pk_read_seek_end_back<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    back: usize,
    f: Name,
) -> c_int {
    r.run(f, |b| b.seek_end_back(back, FIELD))
}

/// Checks that the packet has `bits` bits left after the position.
///
/// # Arguments
///
/// * `r`    - The reader.
/// * `bits` - The bits about to be read.
/// * `f`    - The field, for the error.
///
/// # Returns
///
/// 0, or `XTCE_PK_TRUNCATED`.
#[ffi_export]
pub fn xtce_pk_read_need<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    bits: usize,
    f: Name,
) -> c_int {
    r.run(f, |b| b.need(bits, FIELD))
}

/// Reads an unsigned big-endian field at the position.
///
/// # Arguments
///
/// * `r`    - The reader.
/// * `bits` - The field's size in bits, 1 to 64.
/// * `f`    - The field, for the error.
/// * `out`  - Filled in with the field's value.
///
/// # Returns
///
/// 0, or `XTCE_PK_TRUNCATED` if the packet ends first.
#[ffi_export]
pub fn xtce_pk_read_be<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    bits: u32,
    f: Name,
    out: &mut u64,
) -> c_int {
    r.get(f, out, |b| b.be(bits, FIELD))
}

/// Reads an unsigned little-endian field of whole bytes.
///
/// # Arguments
///
/// * `r`    - The reader.
/// * `bits` - The field's size in bits, 8 to 64, a multiple of 8.
/// * `f`    - The field, for the error.
/// * `out`  - Filled in with the field's value.
///
/// # Returns
///
/// 0, or `XTCE_PK_TRUNCATED` if the packet ends first.
#[ffi_export]
pub fn xtce_pk_read_le<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    bits: u32,
    f: Name,
    out: &mut u64,
) -> c_int {
    r.get(f, out, |b| b.le(bits, FIELD))
}

/// Reads an unsigned field, big endian, or little endian when `le`.
///
/// # Arguments
///
/// * `r`    - The reader.
/// * `bits` - The field's size in bits, 1 to 64.
/// * `le`   - Whether the field is little endian.
/// * `f`    - The field, for the error.
/// * `out`  - Filled in with the field's value.
///
/// # Returns
///
/// 0, or `XTCE_PK_TRUNCATED` if the packet ends first.
#[ffi_export]
pub fn xtce_pk_read_be_or_le<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    bits: u32,
    le: bool,
    f: Name,
    out: &mut u64,
) -> c_int {
    r.get(f, out, |b| b.be_or_le(bits, le, FIELD))
}

/// ORs `v` << `shift` into a 128-bit value; bits shifted past bit 127
/// are lost.
///
/// # Arguments
///
/// * `hi`    - The value's high 64 bits, updated.
/// * `lo`    - The value's low 64 bits, updated.
/// * `v`     - The bits to OR in.
/// * `shift` - How far to shift them left; 128 or more ORs nothing.
#[ffi_export]
pub fn xtce_pk_or128(hi: &mut u64, lo: &mut u64, v: u64, shift: u32) {
    let x = flat::or128((u128::from(*hi) << 64) | u128::from(*lo), v, shift);
    *hi = (x >> 64) as u64;
    *lo = x as u64;
}

/// Shifts a 128-bit value right.
///
/// # Arguments
///
/// * `hi`    - The value's high 64 bits.
/// * `lo`    - The value's low 64 bits.
/// * `shift` - How far to shift it right, in bits.
///
/// # Returns
///
/// The low 64 bits of the shifted value.
#[ffi_export]
pub fn xtce_pk_shr128(hi: u64, lo: u64, shift: u32) -> u64 {
    flat::shr128((u128::from(hi) << 64) | u128::from(lo), shift)
}

/// Reads an unsigned field of up to 128 bits in any bit and byte order.
///
/// # Arguments
///
/// * `r`     - The reader.
/// * `bits`  - The field's size in bits, 1 to 128.
/// * `lsb`   - Whether each group's first bit is its least significant.
/// * `order` - `XTCE_PK_BIG`, `XTCE_PK_LITTLE` or `XTCE_PK_LIST`.
/// * `list`  - For `XTCE_PK_LIST`, each group's significance in bytes.
/// * `f`     - The field, for the error.
/// * `hi`    - Filled in with the value's high 64 bits.
/// * `lo`    - Filled in with the value's low 64 bits.
///
/// # Returns
///
/// 0, or `XTCE_PK_TRUNCATED` if the packet ends first.
#[allow(clippy::too_many_arguments)] // a C function's arguments, flat
#[ffi_export]
pub fn xtce_pk_read_ordered<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    bits: u32,
    lsb: bool,
    order: c_int,
    list: c_slice::Ref<'_, u8>,
    f: Name,
    hi: &mut u64,
    lo: &mut u64,
) -> c_int {
    let order = flat::byte_order(order, list.as_slice());
    match r.with(f, |b| b.ordered(bits, lsb, order, FIELD)) {
        Ok(v) => {
            *hi = (v >> 64) as u64;
            *lo = v as u64;
            0
        }
        Err(code) => code,
    }
}

/// Reads an unsigned field of at most 64 bits in any bit and byte order.
///
/// # Arguments
///
/// * `r`     - The reader.
/// * `bits`  - The field's size in bits, 1 to 64.
/// * `lsb`   - Whether each group's first bit is its least significant.
/// * `order` - `XTCE_PK_BIG`, `XTCE_PK_LITTLE` or `XTCE_PK_LIST`.
/// * `list`  - For `XTCE_PK_LIST`, each group's significance in bytes.
/// * `f`     - The field, for the error.
/// * `out`   - Filled in with the value.
///
/// # Returns
///
/// 0, or `XTCE_PK_TRUNCATED` if the packet ends first.
#[ffi_export]
pub fn xtce_pk_read_ordered64<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    bits: u32,
    lsb: bool,
    order: c_int,
    list: c_slice::Ref<'_, u8>,
    f: Name,
    out: &mut u64,
) -> c_int {
    let order = flat::byte_order(order, list.as_slice());
    r.get(f, out, |b| Ok(b.ordered(bits, lsb, order, FIELD)? as u64))
}

/// Reverses the bytes of a value of `bits` bits, padded to whole bytes.
///
/// # Arguments
///
/// * `v`    - The value, in the low 8 * ceil(bits / 8) bits.
/// * `bits` - Its size in bits, 1 to 64.
///
/// # Returns
///
/// The value with those bytes in the other order.
#[ffi_export]
pub fn xtce_pk_swap_padded(v: u64, bits: u32) -> u64 {
    flat::swap_bytes_padded(v, bits)
}

/// Reverses the order of the whole bytes of a field.
///
/// # Arguments
///
/// * `v`    - The field's value, in its low `bits` bits.
/// * `bits` - The field's size in bits, a multiple of 8 up to 64.
///
/// # Returns
///
/// `v` with its low `bits` / 8 bytes in reverse order.
#[ffi_export]
pub fn xtce_pk_swap_bytes(v: u64, bits: u32) -> u64 {
    flat::swap_bytes(v, bits)
}

/// Gives a mask of the low `bits` bits.
///
/// # Arguments
///
/// * `bits` - How many low bits to set; 64 or more sets them all.
///
/// # Returns
///
/// The mask.
#[ffi_export]
pub fn xtce_pk_mask(bits: u32) -> u64 {
    flat::mask(bits)
}

/// Finds the bit position `offset` bits from `base`.
///
/// # Arguments
///
/// * `base`   - The bit position the offset is from.
/// * `offset` - The offset in bits, which may be negative.
/// * `f`      - The field placed there, for the error.
/// * `err`    - The error to fill in, or NULL.
/// * `out`    - Filled in with the position on success.
///
/// # Returns
///
/// 0, or `XTCE_PK_BAD_POSITION` if the position is before the start of
/// the packet.
#[ffi_export]
pub fn xtce_pk_position(
    base: usize,
    offset: i64,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut usize,
) -> c_int {
    give(err, flat::position(base, offset, FIELD), f, out)
}

/// Reads a little-endian field as Yamcs lays one out.
///
/// # Arguments
///
/// * `r`    - The reader.
/// * `bits` - The field's size in bits, 1 to 64.
/// * `f`    - The field, for the error.
/// * `out`  - Filled in with the value.
///
/// # Returns
///
/// 0, or `XTCE_PK_TRUNCATED` if the packet ends first.
#[ffi_export]
pub fn xtce_pk_read_le_yamcs<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    bits: u32,
    f: Name,
    out: &mut u64,
) -> c_int {
    r.get(f, out, |b| b.le_yamcs(bits, FIELD))
}

/// Reads a little-endian field as space_packet_parser reads one.
///
/// # Arguments
///
/// * `r`    - The reader.
/// * `bits` - The field's size in bits, 1 to 64.
/// * `f`    - The field, for the error.
/// * `out`  - Filled in with the value.
///
/// # Returns
///
/// 0, or `XTCE_PK_TRUNCATED` if the packet ends first.
#[ffi_export]
pub fn xtce_pk_read_le_spp<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    bits: u32,
    f: Name,
    out: &mut u64,
) -> c_int {
    r.get(f, out, |b| b.le_spp(bits, FIELD))
}

/// Reads a little-endian field of up to 128 bits as space_packet_parser
/// reads one, as `xtce_pk_read_le_spp` does one of up to 64.
///
/// # Arguments
///
/// * `r`    - The reader.
/// * `bits` - The field's size in bits, 1 to 128.
/// * `f`    - The field, for the error.
/// * `out`  - Filled in with the value; left alone on an error.
///
/// # Returns
///
/// 0, `XTCE_PK_TRUNCATED` if the packet ends first, or
/// `XTCE_PK_BAD_SIZE` for more than 128 bits.
#[ffi_export]
pub fn xtce_pk_read_le_spp_wide<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    bits: u32,
    f: Name,
    out: &mut crate::int128::xtce_u128,
) -> c_int {
    r.run(f, |b| {
        *out = b.le_spp_wide(bits, FIELD)?.into();
        Ok(())
    })
}

/// Gives the end of the packet in bits: the end of the last byte read.
///
/// # Arguments
///
/// * `r` - The reader.
///
/// # Returns
///
/// The end.
#[ffi_export]
pub fn xtce_pk_read_packet_end<'a>(r: &'a xtce_pk_reader<'a>) -> usize {
    r.end.div_ceil(8) * 8
}

/// Skips padding, which must be in the packet.
///
/// # Arguments
///
/// * `r`    - The reader.
/// * `bits` - How many bits of padding to skip.
/// * `f`    - The padding's entry, for the error.
///
/// # Returns
///
/// 0, `XTCE_PK_TRUNCATED` or `XTCE_PK_UNUSED`.
#[ffi_export]
pub fn xtce_pk_read_pad<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    bits: usize,
    f: Name,
) -> c_int {
    r.run(f, |b| b.pad(bits, FIELD))
}

/// Lays out binary data whose size another value gives in bits, just
/// read with `xtce_pk_read_binary`, as `--resolve-open binary-span` says
/// (incomplete 6) where that size isn't whole bytes: under
/// `XTCE_PK_SPAN_EXACT` the next entry follows at once; under
/// `XTCE_PK_SPAN_WHOLE` the rest of its last byte is skipped as bits no
/// entry occupies; under `XTCE_PK_SPAN_REJECT` reading past it, a
/// container's size that covers it, or a place from the packet's end
/// fails with `XTCE_PK_BINARY_SPAN`; under `XTCE_PK_SPAN_REJECT_NOW` it
/// fails at once.
///
/// # Arguments
///
/// * `r`    - The reader.
/// * `bits` - The data's size in bits.
/// * `mode` - How it is laid out: one of the `XTCE_PK_SPAN_` values.
/// * `f`    - The data's field, for the error.
///
/// # Returns
///
/// 0, `XTCE_PK_BINARY_SPAN`, `XTCE_PK_BAD_SIZE` for data least
/// significant bit first of more than a byte that isn't whole bytes,
/// `XTCE_PK_TRUNCATED` or `XTCE_PK_UNUSED`.
#[ffi_export]
pub fn xtce_pk_read_binary_span<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    bits: usize,
    mode: u8,
    f: Name,
) -> c_int {
    r.run(f, |b| b.binary_span(bits, mode, FIELD))
}

/// Skips padding up to a position, as a container whose size varies ends.
///
/// # Arguments
///
/// * `r`   - The reader.
/// * `end` - The position, in bits from the packet's start.
/// * `f`   - The container, for the error.
///
/// # Returns
///
/// 0, `XTCE_PK_BAD_SIZE` if the reader is already past `end`,
/// `XTCE_PK_TRUNCATED` or `XTCE_PK_UNUSED`.
#[ffi_export]
pub fn xtce_pk_read_pad_to<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    end: usize,
    f: Name,
) -> c_int {
    r.run(f, |b| b.pad_to(end, FIELD))
}

/// Finds the next `raw` whole bytes (the rest of the packet unless
/// `has_raw`), which must start on a byte boundary, without reading them.
///
/// # Arguments
///
/// * `r`       - The reader.
/// * `has_raw` - Whether `raw` gives the number of bytes.
/// * `raw`     - The number of bytes when `has_raw`.
/// * `f`       - The field, for the error.
/// * `out`     - Filled in with where the bytes start in the packet.
/// * `n`       - Filled in with how many bytes there are.
///
/// # Returns
///
/// 0, `XTCE_PK_BAD_POSITION` or `XTCE_PK_TRUNCATED`.
#[ffi_export]
pub fn xtce_pk_read_offer<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    has_raw: bool,
    raw: usize,
    f: Name,
    out: &mut *const u8,
    n: &mut usize,
) -> c_int {
    match r.with(f, |b| b.offer(has_raw.then_some(raw), FIELD)) {
        Ok(bytes) => {
            *out = bytes.as_ptr();
            *n = bytes.len();
            0
        }
        Err(code) => code,
    }
}

/// Moves past the bytes a transform took of those `xtce_pk_read_offer`
/// gave.
///
/// # Arguments
///
/// * `r`       - The reader.
/// * `k`       - How many bytes the transform took.
/// * `n`       - How many bytes `xtce_pk_read_offer` gave.
/// * `has_raw` - Whether the field's size is given.
/// * `raw`     - The field's size in bytes when `has_raw`.
/// * `f`       - The field, for the error.
///
/// # Returns
///
/// 0, or `XTCE_PK_BAD_SIZE`.
#[ffi_export]
pub fn xtce_pk_read_took<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    k: usize,
    n: usize,
    has_raw: bool,
    raw: usize,
    f: Name,
) -> c_int {
    r.run(f, |b| b.took(k, n, has_raw.then_some(raw), FIELD))
}

/// Reads data that a transform decodes.
///
/// # Arguments
///
/// * `r`       - The reader.
/// * `fn_`     - The transform, or NULL when the document gives only the
///               other direction.
/// * `has_raw` - Whether `raw` gives the encoded size.
/// * `raw`     - The encoded size in bytes when `has_raw`.
/// * `out`     - Where the transform puts the bytes it makes.
/// * `f`       - The field, for the error.
/// * `len`     - Filled in with how many bytes the transform made.
///
/// # Returns
///
/// 0, or an `XTCE_PK_*` error code.
#[ffi_export]
pub fn xtce_pk_read_binary_from<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    fn_: xtce_pk_binary_from_fn,
    has_raw: bool,
    raw: usize,
    out: c_slice::Mut<'_, u8>,
    f: Name,
    len: &mut usize,
) -> c_int {
    let t = fn_.map(|t| move |d: *const u8, n, k, o, cap| t(d, n, k, o, cap));
    binary_from(r, t, has_raw, raw, out, f, len)
}

/// Reads data that a transform decodes, as `xtce_pk_read_binary_from`
/// does, with a transform given `ctx` first.
///
/// # Arguments
///
/// * `r`       - The reader.
/// * `fn_`     - The transform, or NULL when the document gives only the
///               other direction.
/// * `ctx`     - What `fn_` is given first, such as the inputs of its
///               algorithm; used only during the call.
/// * `has_raw` - Whether `raw` gives the encoded size.
/// * `raw`     - The encoded size in bytes when `has_raw`.
/// * `out`     - Where the transform puts the bytes it makes.
/// * `f`       - The field, for the error.
/// * `len`     - Filled in with how many bytes the transform made.
///
/// # Returns
///
/// 0, or an `XTCE_PK_*` error code.
#[allow(clippy::too_many_arguments)] // a C function's arguments, flat
#[ffi_export]
pub fn xtce_pk_read_binary_from_ctx<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    fn_: xtce_pk_binary_from_ctx_fn,
    ctx: *const c_void,
    has_raw: bool,
    raw: usize,
    out: c_slice::Mut<'_, u8>,
    f: Name,
    len: &mut usize,
) -> c_int {
    let t =
        fn_.map(|t| move |d: *const u8, n, k, o, cap| t(ctx, d, n, k, o, cap));
    binary_from(r, t, has_raw, raw, out, f, len)
}

/// Reads data that a C transform decodes, for
/// `xtce_pk_read_binary_from` and its `_ctx` form.
///
/// # Arguments
///
/// * `r`       - The reader.
/// * `t`       - Calls the transform with the bytes offered, their
///               number, where it puts how many it took, `out` and its
///               size; `None` when the document gives only the other
///               direction.
/// * `has_raw` - Whether `raw` gives the encoded size.
/// * `raw`     - The encoded size in bytes when `has_raw`.
/// * `out`     - Where the transform puts the bytes it makes.
/// * `f`       - The field, for the error.
/// * `len`     - Filled in with how many bytes the transform made.
///
/// # Returns
///
/// 0, or an `XTCE_PK_*` error code.
fn binary_from<'a, T>(
    r: &'a mut xtce_pk_reader<'a>,
    t: Option<T>,
    has_raw: bool,
    raw: usize,
    out: c_slice::Mut<'_, u8>,
    f: Name,
    len: &mut usize,
) -> c_int
where
    T: FnOnce(*const u8, usize, *mut usize, *mut u8, usize) -> usize,
{
    let out = out.as_slice();
    let cap = out.len();
    let t = t.map(|t| {
        move |data: &[u8]| {
            let mut k = 0;
            let m = t(
                data.as_ptr(),
                data.len(),
                &mut k as *mut usize,
                out.as_mut_ptr(),
                out.len(),
            );
            (m != NO_TRANSFORM).then_some((k, m))
        }
    });
    r.get(f, len, |b| {
        b.binary_from_with(t, has_raw.then_some(raw), cap, FIELD)
    })
}

/// Reads a time that a transform decodes.
///
/// # Arguments
///
/// * `r`       - The reader.
/// * `fn_`     - The transform, or NULL when the document gives only the
///               other direction.
/// * `has_raw` - Whether `raw` gives the encoded size.
/// * `raw`     - The encoded size in bytes when `has_raw`.
/// * `f`       - The field, for the error.
/// * `s`       - Filled in with the time, in seconds.
///
/// # Returns
///
/// 0, or an `XTCE_PK_*` error code.
#[ffi_export]
pub fn xtce_pk_read_time_from<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    fn_: xtce_pk_time_from_fn,
    has_raw: bool,
    raw: usize,
    f: Name,
    s: &mut f64,
) -> c_int {
    let t = fn_.map(|t| move |d: *const u8, n, k, x| t(d, n, k, x));
    time_from(r, t, has_raw, raw, f, s)
}

/// Reads a time that a transform decodes, as `xtce_pk_read_time_from`
/// does, with a transform given `ctx` first.
///
/// # Arguments
///
/// * `r`       - The reader.
/// * `fn_`     - The transform, or NULL when the document gives only the
///               other direction.
/// * `ctx`     - What `fn_` is given first, such as the inputs of its
///               algorithm; used only during the call.
/// * `has_raw` - Whether `raw` gives the encoded size.
/// * `raw`     - The encoded size in bytes when `has_raw`.
/// * `f`       - The field, for the error.
/// * `s`       - Filled in with the time, in seconds.
///
/// # Returns
///
/// 0, or an `XTCE_PK_*` error code.
#[ffi_export]
pub fn xtce_pk_read_time_from_ctx<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    fn_: xtce_pk_time_from_ctx_fn,
    ctx: *const c_void,
    has_raw: bool,
    raw: usize,
    f: Name,
    s: &mut f64,
) -> c_int {
    let t = fn_.map(|t| move |d: *const u8, n, k, x| t(ctx, d, n, k, x));
    time_from(r, t, has_raw, raw, f, s)
}

/// Reads a time that a C transform decodes, for
/// `xtce_pk_read_time_from` and its `_ctx` form.
///
/// # Arguments
///
/// * `r`       - The reader.
/// * `t`       - Calls the transform with the bytes offered, their
///               number, where it puts how many it took and where it puts
///               the time; `None` when the document gives only the other
///               direction.
/// * `has_raw` - Whether `raw` gives the encoded size.
/// * `raw`     - The encoded size in bytes when `has_raw`.
/// * `f`       - The field, for the error.
/// * `s`       - Filled in with the time, in seconds.
///
/// # Returns
///
/// 0, or an `XTCE_PK_*` error code.
fn time_from<'a, T>(
    r: &'a mut xtce_pk_reader<'a>,
    t: Option<T>,
    has_raw: bool,
    raw: usize,
    f: Name,
    s: &mut f64,
) -> c_int
where
    T: FnOnce(*const u8, usize, *mut usize, *mut f64) -> bool,
{
    let t = t.map(|t| {
        move |data: &[u8]| {
            let (mut k, mut s) = (0, 0.0);
            let done = t(
                data.as_ptr(),
                data.len(),
                &mut k as *mut usize,
                &mut s as *mut f64,
            );
            done.then_some((k, s))
        }
    });
    r.get(f, s, |b| b.time_from_with(t, has_raw.then_some(raw), FIELD))
}

/// Gives the bytes of the packet read so far.
///
/// # Arguments
///
/// * `r` - The reader.
///
/// # Returns
///
/// The bytes, up to the furthest bit read.
#[ffi_export]
pub fn xtce_pk_read_used<'a>(r: &'a xtce_pk_reader<'a>) -> usize {
    r.end.div_ceil(8)
}

/// Gives the bytes of the packet read so far after checking, when asked
/// to, that the bits after the last entry in its byte are zero.
///
/// # Arguments
///
/// * `r`    - The reader.
/// * `f`    - The packet, for the error.
/// * `used` - Filled in with the bytes.
///
/// # Returns
///
/// 0, or `XTCE_PK_UNUSED`.
#[ffi_export]
pub fn xtce_pk_read_used_checked<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    f: Name,
    used: &mut usize,
) -> c_int {
    r.get(f, used, |b| b.used_checked(FIELD))
}

/// Gives the bytes of the packet read so far, as
/// [`xtce_pk_read_used_checked`] does, for a packet whose last byte, where
/// it isn't whole, holds a value read by [`xtce_pk_read_le_yamcs`], which
/// fills each byte from its least significant bit: the bits after the last
/// entry in that byte are then its most significant ones, and they are the
/// ones checked, when asked to, are zero.
///
/// # Arguments
///
/// * `r`    - The reader.
/// * `f`    - The packet, for the error.
/// * `used` - Filled in with the bytes.
///
/// # Returns
///
/// 0, or `XTCE_PK_UNUSED`.
#[ffi_export]
pub fn xtce_pk_read_used_checked_fill<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    f: Name,
    used: &mut usize,
) -> c_int {
    r.get(f, used, |b| b.used_checked_fill(FIELD))
}

/// Reads strings and binary data, and their size tags, least significant
/// bit first when `lsb`.
///
/// # Arguments
///
/// * `r`   - The reader.
/// * `lsb` - Whether to.
#[ffi_export]
pub fn xtce_pk_read_set_lsb<'a>(r: &'a mut xtce_pk_reader<'a>, lsb: bool) {
    r.lsb = lsb;
}

/// Reads a string's size tag in the reader's bit order.
///
/// # Arguments
///
/// * `r`    - The reader.
/// * `bits` - The tag's size in bits, at least 1; bits above the 64
///            that hold the value must be zero.
/// * `f`    - The string, for the error.
/// * `out`  - Filled in with the tag's value.
///
/// # Returns
///
/// 0, `XTCE_PK_TRUNCATED` if the packet ends first, or
/// `XTCE_PK_TOO_LONG` if the bits above 64 aren't zero.
#[ffi_export]
pub fn xtce_pk_read_tag<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    bits: u32,
    f: Name,
    out: &mut u64,
) -> c_int {
    r.get(f, out, |b| b.tag(bits, FIELD))
}

/// Counts the bytes from the current position to the end of the packet,
/// for binary data that takes the rest of it (the Yamcs reading of a
/// SizeInBits of -1, `--resolve-open negative-size:rest-of-packet`).
///
/// # Arguments
///
/// * `r`   - The reader.
/// * `max` - The most bytes the field holds.
/// * `f`   - The field, for the error.
/// * `out` - Filled in with the field's size in bytes.
///
/// # Returns
///
/// 0, or `XTCE_PK_BAD_SIZE` unless the bits left are whole bytes, at
/// most `max` of them.
#[ffi_export]
pub fn xtce_pk_read_rest<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    max: usize,
    f: Name,
    out: &mut usize,
) -> c_int {
    r.get(f, out, |b| b.rest_bytes(max, FIELD))
}

/// Reads bytes of a string or binary data in the reader's bit order.
///
/// # Arguments
///
/// * `r`   - The reader.
/// * `f`   - The field, for the error.
/// * `out` - Filled in with as many bytes as it holds.
///
/// # Returns
///
/// 0, or `XTCE_PK_TRUNCATED` if the packet ends first.
#[ffi_export]
pub fn xtce_pk_read_bytes<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    f: Name,
    out: c_slice::Mut<'_, u8>,
) -> c_int {
    let out = out.as_slice();
    r.run(f, |b| b.bytes_to(out, FIELD))
}

/// Reads a binary value of any number of bits, right-aligned: its first
/// byte has zeros above the bits that don't make a whole byte.
///
/// # Arguments
///
/// * `r`    - The reader.
/// * `bits` - The value's size in bits.
/// * `f`    - The field, for the error.
/// * `out`  - Filled in with the value; `(bits + 7) / 8` bytes.
///
/// # Returns
///
/// 0, `XTCE_PK_TRUNCATED` if the packet ends first, or
/// `XTCE_PK_TOO_LONG` if `out` isn't `(bits + 7) / 8` bytes.
#[ffi_export]
pub fn xtce_pk_read_binary<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    bits: usize,
    f: Name,
    out: c_slice::Mut<'_, u8>,
) -> c_int {
    let out = out.as_slice();
    r.run(f, |b| b.binary_to(bits, out, FIELD))
}

/// Puts a value's encoding, which its segments gathered into one integer,
/// at the start of 8 bytes, first bit first.
///
/// # Arguments
///
/// * `b`     - Filled in with 8 bytes; it has 8.
/// * `raw`   - The encoding, its last bit least significant.
/// * `total` - The encoding's size in bits, 1 to 64.
#[ffi_export]
pub fn xtce_pk_segment_bytes(b: c_slice::Mut<'_, u8>, raw: u64, total: u32) {
    b.as_slice()[..8].copy_from_slice(&flat::segment_bytes(raw, total));
}

/// Gets the encoding at the start of 8 bytes, as `xtce_pk_segment_bytes`
/// puts it there.
///
/// # Arguments
///
/// * `b`     - The 8 bytes holding the encoding.
/// * `total` - The encoding's size in bits, 1 to 64.
///
/// # Returns
///
/// The encoding, its last bit least significant.
#[ffi_export]
pub fn xtce_pk_segment_bits(b: c_slice::Ref<'_, u8>, total: u32) -> u64 {
    let mut bytes = [0u8; 8];
    bytes.copy_from_slice(&b.as_slice()[..8]);
    flat::segment_bits(bytes, total)
}

/// Computes the checksum `spec` of bits of the packet read.
///
/// # Arguments
///
/// * `r`     - The reader.
/// * `spec`  - The algorithm and its parameters.
/// * `start` - The first bit the checksum covers.
/// * `end`   - The bit past the last it covers.
/// * `f`     - The checksum field, for the error.
/// * `out`   - Filled in with the checksum.
///
/// # Returns
///
/// 0, or an error from `xtce_pk_checksum`.
#[ffi_export]
pub fn xtce_pk_read_checksum<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    spec: &xtce_pk_checksum_spec,
    start: usize,
    end: usize,
    f: Name,
    out: &mut u64,
) -> c_int {
    let got = checksum::compute(spec, r.data.as_slice(), start, end);
    checksum::answer(spec, got, f, r.err.as_deref_mut(), out)
}

/// Computes the checksum `spec` of bits of the packet read less a hole in
/// them, such as the checksum's own field, as `--resolve-open
/// check-span:exclude-field` reads what a check covers.
///
/// # Arguments
///
/// * `r`         - The reader.
/// * `spec`      - The algorithm and its parameters; not
///                 `XTCE_PK_CUSTOM`.
/// * `start`     - The first bit the checksum covers.
/// * `end`       - The bit past the last it covers.
/// * `skip`      - The first bit of the hole.
/// * `skip_bits` - The bits of the hole.
/// * `f`         - The checksum field, for the error.
/// * `out`       - Filled in with the checksum.
///
/// # Returns
///
/// 0, or an error from `xtce_pk_checksum`; `XTCE_PK_NO_ALGORITHM` for
/// `XTCE_PK_CUSTOM` with a hole.
#[allow(clippy::too_many_arguments)] // a C function's arguments, flat
#[ffi_export]
pub fn xtce_pk_read_checksum_skip<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    spec: &xtce_pk_checksum_spec,
    start: usize,
    end: usize,
    skip: usize,
    skip_bits: usize,
    f: Name,
    out: &mut u64,
) -> c_int {
    let data = r.data.as_slice();
    let got = checksum::compute_skip(spec, data, start, end, skip, skip_bits);
    checksum::answer(spec, got, f, r.err.as_deref_mut(), out)
}

/// Computes a custom checksum given `ctx` of bits of the packet read, as
/// `xtce_pk_read_checksum` does one of kind `XTCE_PK_CUSTOM`.
///
/// # Arguments
///
/// * `r`     - The reader.
/// * `fn_`   - The checksum, or NULL when the application hasn't set it.
/// * `ctx`   - What `fn_` is given first, such as the inputs of its
///             algorithm; used only during the call.
/// * `start` - The first bit the checksum covers.
/// * `end`   - The bit past the last it covers.
/// * `f`     - The checksum field, for the error.
/// * `alg`   - The custom algorithm, for the error.
/// * `out`   - Filled in with the checksum.
///
/// # Returns
///
/// 0, `XTCE_PK_NO_ALGORITHM` when `fn_` is NULL, or
/// `XTCE_PK_CHECKSUM_FAILED`, naming `f` and `alg`, when it returns
/// false.
#[allow(clippy::too_many_arguments)] // a C function's arguments, flat
#[ffi_export]
pub fn xtce_pk_read_checksum_ctx<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    fn_: checksum::xtce_pk_checksum_ctx_fn,
    ctx: *const c_void,
    start: usize,
    end: usize,
    f: Name,
    alg: Name,
    out: &mut u64,
) -> c_int {
    let got = checksum::compute_ctx(fn_, ctx, r.data.as_slice(), start, end);
    checksum::answer_ctx(got, f, alg, r.err.as_deref_mut(), out)
}

/// Reads an unsigned field of more than 64 bits, up to 128.
///
/// # Arguments
///
/// * `r`     - The reader.
/// * `bits`  - The field's size in bits, at most 128.
/// * `lsb`   - Whether each group's first bit is its least significant.
/// * `order` - `XTCE_PK_BIG`, `XTCE_PK_LITTLE` or `XTCE_PK_LIST`.
/// * `list`  - For `XTCE_PK_LIST`, each group's significance in bytes.
/// * `f`     - The field, for the error.
/// * `out`   - Filled in with the field.
///
/// # Returns
///
/// 0, `XTCE_PK_TRUNCATED` if the packet ends first, or `XTCE_PK_BAD_SIZE`
/// for more than 128 bits; `out` is left alone on an error.
#[ffi_export]
pub fn xtce_pk_read_wide<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    bits: u32,
    lsb: bool,
    order: c_int,
    list: c_slice::Ref<'_, u8>,
    f: Name,
    out: &mut crate::int128::xtce_u128,
) -> c_int {
    let order: ByteOrder<'_> = flat::byte_order(order, list.as_slice());
    r.run(f, |b| {
        *out = b.wide(bits, lsb, order, FIELD)?.into();
        Ok(())
    })
}
