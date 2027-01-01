//! Writing packets: `xtce_pk_writer` and its functions, on
//! [`tcsxtce::flat::FlatWriter`].

use core::ffi::{c_int, c_uint, c_void};

use safer_ffi::prelude::*;
use tcsxtce::flat::{self, FlatWriter};
use tcsxtce::packet::{self, Result};

use crate::checksum::{self, xtce_pk_checksum_spec};
use crate::error::{xtce_pk_error, Name, FIELD};
use crate::reader::NO_TRANSFORM;

/// Writes big-endian bit fields into `cap` bytes at `buf`; `len` grows,
/// zero filled, to cover the furthest bit written.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug)]
pub struct xtce_pk_writer<'a> {
    /// The buffer, and its size in bytes (C's `buf` and `cap`).
    pub buf: c_slice::Mut<'a, u8>,
    /// The bytes of the packet written so far.
    pub len: usize,
    /// The position, in bits from the start of the packet.
    pub pos: usize,
    /// Where the writer records errors, or NULL.
    pub err: Option<&'a mut xtce_pk_error>,
    /// Whether strings and binary data are written least significant bit
    /// first.
    pub lsb: bool,
    /// The bit after the first binary data written under
    /// `XTCE_PK_SPAN_REJECT` whose size isn't whole bytes, or `SIZE_MAX`:
    /// writing past it fails with `XTCE_PK_BINARY_SPAN`.
    pub open_span: usize,
    /// Whether the writer has moved to a place found from the packet's
    /// end.
    pub from_end: bool,
}

/// A ToBinaryTransformAlgorithm that makes bytes of bytes: puts what it
/// makes of the `n` bytes at `in` into the `cap` bytes at `out`, and
/// returns how many bytes that is, or `XTCE_PK_NO_TRANSFORM` if it can't.
pub type xtce_pk_binary_to_fn =
    Option<extern "C" fn(*const u8, usize, *mut u8, usize) -> usize>;

/// A ToBinaryTransformAlgorithm that encodes the time `s`, in seconds:
/// puts its bytes into the `cap` bytes at `out` and returns how many it
/// wrote, or `XTCE_PK_NO_TRANSFORM` if it can't.
pub type xtce_pk_time_to_fn =
    Option<extern "C" fn(f64, *mut u8, usize) -> usize>;

/// A ToBinaryTransformAlgorithm that makes bytes of bytes, as
/// `xtce_pk_binary_to_fn`, given first the `ctx` its call was given, such
/// as the algorithm's inputs.
pub type xtce_pk_binary_to_ctx_fn = Option<
    extern "C" fn(*const c_void, *const u8, usize, *mut u8, usize) -> usize,
>;

/// A ToBinaryTransformAlgorithm that encodes a time, as
/// `xtce_pk_time_to_fn`, given first the `ctx` its call was given, such
/// as the algorithm's inputs.
pub type xtce_pk_time_to_ctx_fn =
    Option<extern "C" fn(*const c_void, f64, *mut u8, usize) -> usize>;

/// Makes the Rust form of a C transform of bytes.
///
/// # Arguments
///
/// * `t` - The C transform, or NULL.
///
/// # Returns
///
/// A closure that calls it, or `None`.
fn bytes_to(
    t: xtce_pk_binary_to_fn,
) -> Option<impl FnOnce(&[u8], &mut [u8]) -> tcsxtce::writer::Made> {
    bytes_by(t.map(|t| move |d: *const u8, n, o, c| t(d, n, o, c)))
}

/// Makes the Rust form of a C transform of bytes given `ctx` first.
///
/// # Arguments
///
/// * `t`   - The C transform, or NULL.
/// * `ctx` - What it is given first.
///
/// # Returns
///
/// A closure that calls it, or `None`.
fn bytes_to_ctx(
    t: xtce_pk_binary_to_ctx_fn,
    ctx: *const c_void,
) -> Option<impl FnOnce(&[u8], &mut [u8]) -> tcsxtce::writer::Made> {
    bytes_by(t.map(|t| move |d: *const u8, n, o, c| t(ctx, d, n, o, c)))
}

/// Makes the Rust form of a call of a C transform of bytes.
///
/// # Arguments
///
/// * `t` - Calls the transform with the bytes, their number, where it
///         puts what it makes and how many bytes that may be; or `None`.
///
/// # Returns
///
/// A closure that calls it, or `None`.
fn bytes_by<T>(
    t: Option<T>,
) -> Option<impl FnOnce(&[u8], &mut [u8]) -> tcsxtce::writer::Made>
where
    T: FnOnce(*const u8, usize, *mut u8, usize) -> usize,
{
    t.map(|t| {
        move |data: &[u8], out: &mut [u8]| {
            let m = t(data.as_ptr(), data.len(), out.as_mut_ptr(), out.len());
            (m != NO_TRANSFORM).then_some(m)
        }
    })
}

/// Makes the Rust form of a call of a C transform of a time.
///
/// # Arguments
///
/// * `t` - Calls the transform with the time, where it puts the bytes it
///         makes and how many that may be; or `None`.
///
/// # Returns
///
/// A closure that calls it, or `None`.
fn time_by<T>(
    t: Option<T>,
) -> Option<impl FnOnce(f64, &mut [u8]) -> tcsxtce::writer::Made>
where
    T: FnOnce(f64, *mut u8, usize) -> usize,
{
    t.map(|t| {
        move |s: f64, out: &mut [u8]| {
            let m = t(s, out.as_mut_ptr(), out.len());
            (m != NO_TRANSFORM).then_some(m)
        }
    })
}

impl<'a> xtce_pk_writer<'a> {
    /// Runs a function of the Rust writer on this one, keeping where it
    /// leaves the writer, and records its error.
    ///
    /// # Arguments
    ///
    /// * `f`  - The C caller's name for the field.
    /// * `op` - What to do with the Rust writer.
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
        op: impl FnOnce(&mut FlatWriter<'_>) -> Result<T>,
    ) -> core::result::Result<T, c_int> {
        let mut w = FlatWriter {
            buf: &mut self.buf[..],
            len: self.len,
            pos: self.pos,
            lsb: self.lsb,
            open_span: self.open_span,
            from_end: self.from_end,
        };
        let got = op(&mut w);
        let (len, pos) = (w.len, w.pos);
        (self.open_span, self.from_end) = (w.open_span, w.from_end);
        self.len = len;
        self.pos = pos;
        got.map_err(|e| crate::error::record(self.err.as_deref_mut(), &e, f))
    }

    /// Runs a function of the Rust writer that gives nothing back.
    ///
    /// # Arguments
    ///
    /// * `f`  - The C caller's name for the field.
    /// * `op` - What to do with the Rust writer.
    ///
    /// # Returns
    ///
    /// 0, or the error's code.
    fn run(
        &mut self,
        f: Name,
        op: impl FnOnce(&mut FlatWriter<'_>) -> Result<()>,
    ) -> c_int {
        self.with(f, op).err().unwrap_or(0)
    }
}

/// Makes a writer into a buffer the caller owns, positioned at its first
/// bit, with nothing written.
///
/// # Arguments
///
/// * `buf` - The buffer, which must outlive the writer.
/// * `err` - Where the writer records errors, or NULL.
///
/// # Returns
///
/// The writer.
#[ffi_export]
pub fn xtce_pk_writer_init<'a>(
    buf: c_slice::Mut<'a, u8>,
    err: Option<&'a mut xtce_pk_error>,
) -> xtce_pk_writer<'a> {
    xtce_pk_writer {
        buf,
        len: 0,
        pos: 0,
        err,
        lsb: false,
        open_span: tcsxtce::packet::NO_SPAN,
        from_end: false,
    }
}

/// Moves to `offset` bits from `start`.
///
/// # Arguments
///
/// * `w`      - The writer.
/// * `start`  - The bit position the offset is from.
/// * `offset` - The offset in bits, which may be negative.
/// * `f`      - The entry being located, for the error.
///
/// # Returns
///
/// 0, or `XTCE_PK_BAD_POSITION`.
#[ffi_export]
pub fn xtce_pk_write_seek<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    start: usize,
    offset: i64,
    f: Name,
) -> c_int {
    w.run(f, |x| x.seek(start, offset, FIELD))
}

/// Moves `offset` bits from the position.
///
/// # Arguments
///
/// * `w`      - The writer.
/// * `offset` - The offset in bits, which may be negative.
/// * `f`      - The entry being located, for the error.
///
/// # Returns
///
/// 0, or `XTCE_PK_BAD_POSITION`.
#[ffi_export]
pub fn xtce_pk_write_skip<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    offset: i64,
    f: Name,
) -> c_int {
    w.run(f, |x| x.skip(offset, FIELD))
}

/// Moves to `offset` bits from `start`, but not back past the position.
///
/// # Arguments
///
/// * `w`      - The writer.
/// * `start`  - The bit position the offset is from.
/// * `offset` - The offset in bits, which may be negative.
/// * `f`      - The entry being located, for the error.
///
/// # Returns
///
/// 0, or `XTCE_PK_BAD_POSITION`.
#[ffi_export]
pub fn xtce_pk_write_seek_ahead<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    start: usize,
    offset: i64,
    f: Name,
) -> c_int {
    w.run(f, |x| x.seek_ahead(start, offset, FIELD))
}

/// Moves forward the fewest bits that put the end of the packet, `back`
/// bits on, on a byte boundary.
///
/// # Arguments
///
/// * `w`    - The writer.
/// * `back` - The bits from here to the packet's end.
///
/// # Returns
///
/// 0.
#[ffi_export]
pub fn xtce_pk_write_seek_tail<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    back: usize,
) -> c_int {
    w.run(None, |x| {
        x.seek_tail(back);
        Ok(())
    })
}

/// Writes an unsigned big-endian field at the position.
///
/// # Arguments
///
/// * `w`    - The writer.
/// * `bits` - The bits of the field: past 64, `v` with zeros above it.
/// * `v`    - The value, in its low `bits` bits.
///
/// # Returns
///
/// 0, or `XTCE_PK_NO_SPACE`.
#[ffi_export]
pub fn xtce_pk_write_be<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    bits: c_uint,
    v: u64,
) -> c_int {
    w.run(None, |x| x.be(bits, v))
}

/// Writes a little-endian field as Yamcs lays one out.
///
/// # Arguments
///
/// * `w`    - The writer.
/// * `bits` - The field's size in bits, 1 to 64.
/// * `v`    - The value; only its low `bits` bits are written.
///
/// # Returns
///
/// 0, or `XTCE_PK_NO_SPACE`.
#[ffi_export]
pub fn xtce_pk_write_le_yamcs<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    bits: c_uint,
    v: u64,
) -> c_int {
    w.run(None, |x| x.le_yamcs(bits, v))
}

/// Writes a little-endian field as space_packet_parser would read it.
///
/// # Arguments
///
/// * `w`    - The writer.
/// * `bits` - The field's size in bits, 1 to 64.
/// * `v`    - The value.
/// * `f`    - The field, for the error.
///
/// # Returns
///
/// 0, `XTCE_PK_OUT_OF_RANGE` or `XTCE_PK_NO_SPACE`.
#[ffi_export]
pub fn xtce_pk_write_le_spp<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    bits: c_uint,
    v: u64,
    f: Name,
) -> c_int {
    w.run(f, |x| x.le_spp(bits, v, FIELD))
}

/// Writes a little-endian field of up to 128 bits as space_packet_parser
/// would read it, as `xtce_pk_write_le_spp` writes one of up to 64.
///
/// # Arguments
///
/// * `w`    - The writer.
/// * `bits` - The field's size in bits, 1 to 128.
/// * `v`    - The value.
/// * `f`    - The field, for the error.
///
/// # Returns
///
/// 0, `XTCE_PK_OUT_OF_RANGE`, `XTCE_PK_NO_SPACE`, or `XTCE_PK_BAD_SIZE`
/// for more than 128 bits.
#[ffi_export]
pub fn xtce_pk_write_le_spp_wide<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    bits: c_uint,
    v: crate::int128::xtce_u128,
    f: Name,
) -> c_int {
    w.run(f, |x| x.le_spp_wide(bits, v.into(), FIELD))
}

/// Writes the low `bits` bits of `v`, little endian (whole bytes only).
///
/// # Arguments
///
/// * `w`    - The writer.
/// * `bits` - The bits of the field: past 64, `v` with zeros above it.
/// * `v`    - The value.
///
/// # Returns
///
/// 0, or `XTCE_PK_NO_SPACE`.
#[ffi_export]
pub fn xtce_pk_write_le<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    bits: c_uint,
    v: u64,
) -> c_int {
    w.run(None, |x| x.le(bits, v))
}

/// Writes the low `bits` bits of `v`, big endian, or little endian (whole
/// bytes only) when `le`.
///
/// # Arguments
///
/// * `w`    - The writer.
/// * `bits` - The bits of the field: past 64, `v` with zeros above it.
/// * `le`   - Whether the field is little endian.
/// * `v`    - The value.
///
/// # Returns
///
/// 0, or `XTCE_PK_NO_SPACE`.
#[ffi_export]
pub fn xtce_pk_write_be_or_le<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    bits: c_uint,
    le: bool,
    v: u64,
) -> c_int {
    w.run(None, |x| x.be_or_le(bits, le, v))
}

/// Writes the low `bits` bits of a 128-bit value in any bit and byte
/// order.
///
/// # Arguments
///
/// * `w`     - The writer.
/// * `bits`  - The field's size in bits, 1 to 128.
/// * `lsb`   - Whether each group's first bit is its least significant.
/// * `order` - `XTCE_PK_BIG`, `XTCE_PK_LITTLE` or `XTCE_PK_LIST`.
/// * `list`  - For `XTCE_PK_LIST`, each group's significance in bytes.
/// * `hi`    - The value's high 64 bits.
/// * `lo`    - The value's low 64 bits.
///
/// # Returns
///
/// 0, or `XTCE_PK_NO_SPACE`.
#[ffi_export]
pub fn xtce_pk_write_ordered<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    bits: c_uint,
    lsb: bool,
    order: c_int,
    list: c_slice::Ref<'_, u8>,
    hi: u64,
    lo: u64,
) -> c_int {
    let order = flat::byte_order(order, list.as_slice());
    let v = (u128::from(hi) << 64) | u128::from(lo);
    w.run(None, |x| x.ordered(bits, lsb, order, v))
}

/// Gives bytes of the buffer to fill in directly, making the packet long
/// enough, zero filled, to cover them.
///
/// # Arguments
///
/// * `w`     - The writer.
/// * `start` - The first byte's offset in the buffer.
/// * `n`     - How many bytes.
///
/// # Returns
///
/// The bytes, or NULL, after failing with `XTCE_PK_NO_SPACE`, if they
/// don't fit.
#[ffi_export]
pub fn xtce_pk_write_span<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    start: usize,
    n: usize,
) -> *mut u8 {
    match w.with(None, |x| x.span(start, n).map(|_| ())) {
        Ok(()) => w.buf[start..].as_mut_ptr(),
        Err(_) => core::ptr::null_mut(),
    }
}

/// Writes strings and binary data, and their size tags, least
/// significant bit first when `lsb`.
///
/// # Arguments
///
/// * `w`   - The writer.
/// * `lsb` - Whether to.
#[ffi_export]
pub fn xtce_pk_write_set_lsb<'a>(w: &'a mut xtce_pk_writer<'a>, lsb: bool) {
    w.lsb = lsb;
}

/// Writes a string's size tag in the writer's bit order.
///
/// # Arguments
///
/// * `w`    - The writer.
/// * `bits` - The tag's size in bits, at least 1; bits above 64 are
///            written as zeros.
/// * `v`    - The tag's value.
///
/// # Returns
///
/// 0, or `XTCE_PK_NO_SPACE`.
#[ffi_export]
pub fn xtce_pk_write_tag<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    bits: c_uint,
    v: u64,
) -> c_int {
    w.run(None, |x| x.tag(bits, v))
}

/// Writes whole bytes, which need not be byte aligned, in the writer's bit
/// order.
///
/// # Arguments
///
/// * `w`    - The writer.
/// * `data` - The bytes.
///
/// # Returns
///
/// 0, or `XTCE_PK_NO_SPACE`.
#[ffi_export]
pub fn xtce_pk_write_bytes<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    data: c_slice::Ref<'_, u8>,
) -> c_int {
    w.run(None, |x| x.bytes(data.as_slice()))
}

/// Writes a binary value of any number of bits, held right-aligned as
/// `xtce_pk_read_binary` reads it.
///
/// # Arguments
///
/// * `w`    - The writer.
/// * `data` - The value, in `(bits + 7) / 8` bytes.
/// * `bits` - The value's size in bits.
/// * `f`    - The field, for the error.
///
/// # Returns
///
/// 0, `XTCE_PK_TOO_LONG` if `data` is longer than the field's bytes,
/// `XTCE_PK_OUT_OF_RANGE` if it is shorter or has a bit set above the
/// field's bits, or `XTCE_PK_NO_SPACE`.
#[ffi_export]
pub fn xtce_pk_write_binary<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    data: c_slice::Ref<'_, u8>,
    bits: usize,
    f: Name,
) -> c_int {
    w.run(f, |x| {
        packet::write_binary_bits(x, data.as_slice(), bits, FIELD)
    })
}

/// Replaces the bytes written from bit `start`, on a byte boundary, with
/// what a transform makes of them.
///
/// # Arguments
///
/// * `w`       - The writer.
/// * `start`   - The bit the bytes to transform start at.
/// * `fn_`     - The transform, or NULL when the document gives only the
///               other direction.
/// * `has_raw` - Whether `raw` gives the encoded size.
/// * `raw`     - How many bytes the transform must make when `has_raw`.
/// * `cap`     - The most bytes the transform may make.
/// * `f`       - The field, for the error.
///
/// # Returns
///
/// 0, or an `XTCE_PK_*` error code.
#[ffi_export]
pub fn xtce_pk_write_transform<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    start: usize,
    fn_: xtce_pk_binary_to_fn,
    has_raw: bool,
    raw: usize,
    cap: usize,
    f: Name,
) -> c_int {
    let t = bytes_to(fn_);
    w.run(f, |x| {
        x.transform_with(start, t, has_raw.then_some(raw), cap, FIELD)
    })
}

/// Replaces the bytes written from bit `start` with what a transform
/// makes of them, as `xtce_pk_write_transform` does, with a transform
/// given `ctx` first.
///
/// # Arguments
///
/// * `w`       - The writer.
/// * `start`   - The bit the bytes to transform start at.
/// * `fn_`     - The transform, or NULL when the document gives only the
///               other direction.
/// * `ctx`     - What `fn_` is given first, such as the inputs of its
///               algorithm; used only during the call.
/// * `has_raw` - Whether `raw` gives the encoded size.
/// * `raw`     - How many bytes the transform must make when `has_raw`.
/// * `cap`     - The most bytes the transform may make.
/// * `f`       - The field, for the error.
///
/// # Returns
///
/// 0, or an `XTCE_PK_*` error code.
#[allow(clippy::too_many_arguments)] // a C function's arguments, flat
#[ffi_export]
pub fn xtce_pk_write_transform_ctx<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    start: usize,
    fn_: xtce_pk_binary_to_ctx_fn,
    ctx: *const c_void,
    has_raw: bool,
    raw: usize,
    cap: usize,
    f: Name,
) -> c_int {
    let t = bytes_to_ctx(fn_, ctx);
    w.run(f, |x| {
        x.transform_with(start, t, has_raw.then_some(raw), cap, FIELD)
    })
}

/// Writes what a transform makes of some bytes, on a byte boundary.
///
/// # Arguments
///
/// * `w`       - The writer.
/// * `fn_`     - The transform, or NULL when the document gives only the
///               other direction.
/// * `data`    - The bytes to transform.
/// * `has_raw` - Whether `raw` gives the encoded size.
/// * `raw`     - How many bytes the transform must make when `has_raw`.
/// * `cap`     - The most bytes the transform may make.
/// * `f`       - The field, for the error.
///
/// # Returns
///
/// 0, or an `XTCE_PK_*` error code.
#[ffi_export]
pub fn xtce_pk_write_binary_to<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    fn_: xtce_pk_binary_to_fn,
    data: c_slice::Ref<'_, u8>,
    has_raw: bool,
    raw: usize,
    cap: usize,
    f: Name,
) -> c_int {
    let t = bytes_to(fn_);
    let data = data.as_slice();
    w.run(f, |x| {
        x.binary_to_with(t, data, has_raw.then_some(raw), cap, FIELD)
    })
}

/// Writes what a transform makes of some bytes, as
/// `xtce_pk_write_binary_to` does, with a transform given `ctx` first.
///
/// # Arguments
///
/// * `w`       - The writer.
/// * `fn_`     - The transform, or NULL when the document gives only the
///               other direction.
/// * `ctx`     - What `fn_` is given first, such as the inputs of its
///               algorithm; used only during the call.
/// * `data`    - The bytes to transform.
/// * `has_raw` - Whether `raw` gives the encoded size.
/// * `raw`     - How many bytes the transform must make when `has_raw`.
/// * `cap`     - The most bytes the transform may make.
/// * `f`       - The field, for the error.
///
/// # Returns
///
/// 0, or an `XTCE_PK_*` error code.
#[allow(clippy::too_many_arguments)] // a C function's arguments, flat
#[ffi_export]
pub fn xtce_pk_write_binary_to_ctx<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    fn_: xtce_pk_binary_to_ctx_fn,
    ctx: *const c_void,
    data: c_slice::Ref<'_, u8>,
    has_raw: bool,
    raw: usize,
    cap: usize,
    f: Name,
) -> c_int {
    let t = bytes_to_ctx(fn_, ctx);
    let data = data.as_slice();
    w.run(f, |x| {
        x.binary_to_with(t, data, has_raw.then_some(raw), cap, FIELD)
    })
}

/// Writes what a transform makes of a time, on a byte boundary.
///
/// # Arguments
///
/// * `w`       - The writer.
/// * `fn_`     - The transform, or NULL when the document gives only the
///               other direction.
/// * `s`       - The time, in seconds.
/// * `has_raw` - Whether `raw` gives the encoded size.
/// * `raw`     - How many bytes the transform must make when `has_raw`.
/// * `cap`     - The most bytes the transform may make.
/// * `f`       - The field, for the error.
///
/// # Returns
///
/// 0, or an `XTCE_PK_*` error code.
#[ffi_export]
pub fn xtce_pk_write_time_to<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    fn_: xtce_pk_time_to_fn,
    s: f64,
    has_raw: bool,
    raw: usize,
    cap: usize,
    f: Name,
) -> c_int {
    let t = time_by(fn_.map(|t| move |s, o, c| t(s, o, c)));
    w.run(f, |x| {
        x.time_to_with(t, s, has_raw.then_some(raw), cap, FIELD)
    })
}

/// Writes what a transform makes of a time, as `xtce_pk_write_time_to`
/// does, with a transform given `ctx` first.
///
/// # Arguments
///
/// * `w`       - The writer.
/// * `fn_`     - The transform, or NULL when the document gives only the
///               other direction.
/// * `ctx`     - What `fn_` is given first, such as the inputs of its
///               algorithm; used only during the call.
/// * `s`       - The time, in seconds.
/// * `has_raw` - Whether `raw` gives the encoded size.
/// * `raw`     - How many bytes the transform must make when `has_raw`.
/// * `cap`     - The most bytes the transform may make.
/// * `f`       - The field, for the error.
///
/// # Returns
///
/// 0, or an `XTCE_PK_*` error code.
#[allow(clippy::too_many_arguments)] // a C function's arguments, flat
#[ffi_export]
pub fn xtce_pk_write_time_to_ctx<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    fn_: xtce_pk_time_to_ctx_fn,
    ctx: *const c_void,
    s: f64,
    has_raw: bool,
    raw: usize,
    cap: usize,
    f: Name,
) -> c_int {
    let t = time_by(fn_.map(|t| move |s, o, c| t(ctx, s, o, c)));
    w.run(f, |x| {
        x.time_to_with(t, s, has_raw.then_some(raw), cap, FIELD)
    })
}

/// Lays out binary data whose size another value gives in bits, just
/// written with `xtce_pk_write_binary`, as its mode says (incomplete 6)
/// where that size isn't whole bytes, as
/// `xtce_pk_read_binary_span` reads it: under `XTCE_PK_SPAN_WHOLE` the
/// rest of its last byte is written as zeros.
///
/// # Arguments
///
/// * `w`    - The writer.
/// * `bits` - The data's size in bits.
/// * `mode` - How it is laid out: one of the `XTCE_PK_SPAN_` values.
/// * `f`    - The data's field, for the error.
///
/// # Returns
///
/// 0, `XTCE_PK_BINARY_SPAN`, `XTCE_PK_BAD_SIZE` as
/// `xtce_pk_read_binary_span` gives it, or `XTCE_PK_NO_SPACE`.
#[ffi_export]
pub fn xtce_pk_write_binary_span<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    bits: usize,
    mode: u8,
    f: Name,
) -> c_int {
    w.run(f, |x| x.binary_span(bits, mode, FIELD))
}

/// Writes zero bits, overwriting whatever a seek left there.
///
/// # Arguments
///
/// * `w`    - The writer.
/// * `bits` - How many zero bits to write.
///
/// # Returns
///
/// 0, or `XTCE_PK_NO_SPACE`.
#[ffi_export]
pub fn xtce_pk_write_zeros<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    bits: usize,
) -> c_int {
    w.run(None, |x| x.zeros(bits))
}

/// Writes zero bits up to a position, as a container whose size varies
/// ends.
///
/// # Arguments
///
/// * `w`   - The writer.
/// * `end` - The position, in bits from the packet's start.
/// * `f`   - The container, for the error.
///
/// # Returns
///
/// 0, `XTCE_PK_BAD_SIZE` if the writer is already past `end`, or
/// `XTCE_PK_NO_SPACE`.
#[ffi_export]
pub fn xtce_pk_write_zeros_to<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    end: usize,
    f: Name,
) -> c_int {
    w.run(f, |x| x.zeros_to(end, FIELD))
}

/// Gives the end of the packet written so far, in bits.
///
/// # Arguments
///
/// * `w` - The writer.
///
/// # Returns
///
/// The end.
#[ffi_export]
pub fn xtce_pk_write_packet_end<'a>(w: &'a xtce_pk_writer<'a>) -> usize {
    w.len * 8
}

/// Reads back a field of at most 64 bits already written, such as a
/// checksum field `xtce_pk_patch_checksum` has filled in, for criteria
/// that read it (`--resolve-open check-criteria:computed`).
///
/// # Arguments
///
/// * `w`    - The writer.
/// * `at`   - The field's position in bits.
/// * `bits` - Its size in bits, 1 to 64.
/// * `le`   - Whether it is little endian, in whole bytes.
///
/// # Returns
///
/// Its value; bits past what is written read as zero.
#[ffi_export]
pub fn xtce_pk_write_read_back<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    at: usize,
    bits: c_uint,
    le: bool,
) -> u64 {
    w.with(None, |x| Ok(x.read_back(at, bits, le))).unwrap_or(0)
}

/// Fills in a checksum field: the low `bits` bits of the checksum of the
/// bits from `start` to `end`.  The position is kept.
///
/// # Arguments
///
/// * `w`     - The writer.
/// * `spec`  - The algorithm and its parameters.
/// * `start` - The first bit the checksum covers.
/// * `end`   - The bit past the last it covers.
/// * `at`    - The bit the checksum field starts at.
/// * `bits`  - The checksum field's size in bits.
/// * `le`    - Whether the checksum field is little endian.
/// * `f`     - The checksum field, for the error.
///
/// # Returns
///
/// 0, or an error from `xtce_pk_checksum` or `xtce_pk_write_be_or_le`.
#[allow(clippy::too_many_arguments)] // a C function's arguments, flat
#[ffi_export]
pub fn xtce_pk_patch_checksum<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    spec: &xtce_pk_checksum_spec,
    start: usize,
    end: usize,
    at: usize,
    bits: c_uint,
    le: bool,
    f: Name,
) -> c_int {
    let mut sum = 0;
    let code = checksum::answer(
        spec,
        checksum::compute(spec, &w.buf[..], start, end),
        f,
        w.err.as_deref_mut(),
        &mut sum,
    );
    if code != 0 {
        return code;
    }
    w.run(f, |x| x.patch(at, bits, le, sum & packet::mask(bits)))
}

/// Fills in a checksum field: the low `bits` bits of the checksum of the
/// bits from `start` to `end` less those from `skip` for `skip_bits`, such
/// as the field's own, as `--resolve-open check-span:exclude-field` reads
/// what a check covers.  The position is kept.
///
/// # Arguments
///
/// * `w`         - The writer.
/// * `spec`      - The algorithm and its parameters; not
///                 `XTCE_PK_CUSTOM`.
/// * `start`     - The first bit the checksum covers.
/// * `end`       - The bit past the last it covers.
/// * `skip`      - The first bit of the hole.
/// * `skip_bits` - The bits of the hole.
/// * `at`        - The bit the checksum field starts at.
/// * `bits`      - The checksum field's size in bits.
/// * `le`        - Whether the checksum field is little endian.
/// * `f`         - The checksum field, for the error.
///
/// # Returns
///
/// 0, or an error from `xtce_pk_checksum` or `xtce_pk_write_be_or_le`;
/// `XTCE_PK_NO_ALGORITHM` for `XTCE_PK_CUSTOM` with a hole.
#[allow(clippy::too_many_arguments)] // a C function's arguments, flat
#[ffi_export]
pub fn xtce_pk_patch_checksum_skip<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    spec: &xtce_pk_checksum_spec,
    start: usize,
    end: usize,
    skip: usize,
    skip_bits: usize,
    at: usize,
    bits: c_uint,
    le: bool,
    f: Name,
) -> c_int {
    let mut sum = 0;
    let code = checksum::answer(
        spec,
        checksum::compute_skip(spec, &w.buf[..], start, end, skip, skip_bits),
        f,
        w.err.as_deref_mut(),
        &mut sum,
    );
    if code != 0 {
        return code;
    }
    w.run(f, |x| x.patch(at, bits, le, sum & packet::mask(bits)))
}

/// Fills in a checksum field with a custom checksum given `ctx`, as
/// `xtce_pk_patch_checksum` does one of kind `XTCE_PK_CUSTOM`.  The
/// position is kept.
///
/// # Arguments
///
/// * `w`     - The writer.
/// * `fn_`   - The checksum, or NULL when the application hasn't set it.
/// * `ctx`   - What `fn_` is given first, such as the inputs of its
///             algorithm; used only during the call.
/// * `start` - The first bit the checksum covers.
/// * `end`   - The bit past the last it covers.
/// * `at`    - The bit the checksum field starts at.
/// * `bits`  - The checksum field's size in bits.
/// * `le`    - Whether the checksum field is little endian.
/// * `f`     - The checksum field, for the error.
/// * `alg`   - The custom algorithm, for the error.
///
/// # Returns
///
/// 0, `XTCE_PK_NO_ALGORITHM` when `fn_` is NULL,
/// `XTCE_PK_CHECKSUM_FAILED`, naming `f` and `alg`, when it returns
/// false, or an error from `xtce_pk_write_be_or_le`.
#[allow(clippy::too_many_arguments)] // a C function's arguments, flat
#[ffi_export]
pub fn xtce_pk_patch_checksum_ctx<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    fn_: checksum::xtce_pk_checksum_ctx_fn,
    ctx: *const c_void,
    start: usize,
    end: usize,
    at: usize,
    bits: c_uint,
    le: bool,
    f: Name,
    alg: Name,
) -> c_int {
    let mut sum = 0;
    let got = checksum::compute_ctx(fn_, ctx, &w.buf[..], start, end);
    let code =
        checksum::answer_ctx(got, f, alg, w.err.as_deref_mut(), &mut sum);
    if code != 0 {
        return code;
    }
    w.run(f, |x| x.patch(at, bits, le, sum & packet::mask(bits)))
}

/// Fills in one segment of a checksum field split into segments: its
/// bits of the field's encoding, the low `total` bits of the checksum of
/// the bits from `start` to `end`.  The position is kept.
///
/// # Arguments
///
/// * `w`     - The writer.
/// * `spec`  - The algorithm and its parameters.
/// * `start` - The first bit the checksum covers.
/// * `end`   - The bit past the last it covers.
/// * `at`    - The bit the segment starts at.
/// * `bits`  - The segment's size in bits.
/// * `shift` - How far above the end of the field's encoding its bits lie.
/// * `total` - The checksum field's size in bits, 1 to 64.
/// * `le`    - Whether the checksum field is little endian.
/// * `f`     - The checksum field, for the error.
///
/// # Returns
///
/// 0, or an error from `xtce_pk_checksum` or `xtce_pk_write_be`.
#[allow(clippy::too_many_arguments)] // a C function's arguments, flat
#[ffi_export]
pub fn xtce_pk_patch_checksum_part<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    spec: &xtce_pk_checksum_spec,
    start: usize,
    end: usize,
    at: usize,
    bits: c_uint,
    shift: c_uint,
    total: c_uint,
    le: bool,
    f: Name,
) -> c_int {
    let mut sum = 0;
    let code = checksum::answer(
        spec,
        checksum::compute(spec, &w.buf[..], start, end),
        f,
        w.err.as_deref_mut(),
        &mut sum,
    );
    if code != 0 {
        return code;
    }
    w.run(f, |x| x.patch_part(at, bits, shift, total, le, sum))
}

/// Copies the bytes written from bit `start`, on a byte boundary, to the
/// position.
///
/// # Arguments
///
/// * `w`     - The writer.
/// * `start` - Where they start, in bits.
/// * `out`   - Where they go.
/// * `n`     - Filled in with how many there are.
/// * `f`     - The transformed data, for the error.
///
/// # Returns
///
/// 0, or `XTCE_PK_TOO_LONG` if there are more than `out` holds.
#[ffi_export]
pub fn xtce_pk_write_copy_out<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    start: usize,
    out: c_slice::Mut<'_, u8>,
    n: &mut usize,
    f: Name,
) -> c_int {
    let out = out.as_slice();
    match w.with(f, |x| x.copy_out(start, out, FIELD)) {
        Ok(m) => {
            *n = m;
            0
        }
        Err(code) => code,
    }
}

/// Starts laying a container over the containers laid from `start` so far,
/// which reach `far`, as the derived containers whose criteria hold are laid
/// (contradictory 22): saves their bits in `saved`, makes them zeros, and moves
/// to `start`.
///
/// # Arguments
///
/// * `w`     - The writer.
/// * `start` - Where the containers start, in bits.
/// * `far`   - Where the furthest laid so far ends, in bits; `start`
///             when none is.
/// * `saved` - Gets the bits: at least the packet's largest size.
/// * `f`     - The container the others derive from, for the error.
///
/// # Returns
///
/// 0, or `XTCE_PK_NO_SPACE` if `saved` or the buffer can't hold them.
#[ffi_export]
pub fn xtce_pk_write_overlay_open<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    start: usize,
    far: usize,
    saved: c_slice::Mut<'_, u8>,
    f: Name,
) -> c_int {
    let saved = saved.as_slice();
    w.run(f, |x| x.overlay_open(start, far, saved))
}

/// Ends laying a container that `xtce_pk_write_overlay_open` began: checks
/// that its bits are those saved wherever the containers laid before it
/// reached, and puts back the saved bits past its end.
///
/// # Arguments
///
/// * `w`     - The writer.
/// * `start` - Where the containers start, in bits.
/// * `far`   - Where the furthest laid before it ends, as given to
///             `xtce_pk_write_overlay_open`; filled in with where the
///             furthest laid so far ends.
/// * `saved` - What `xtce_pk_write_overlay_open` saved.
/// * `f`     - The container the others derive from, for the error.
///
/// # Returns
///
/// 0, `XTCE_PK_BAD_OVERLAY` if the containers' bits disagree where they
/// overlap, or `XTCE_PK_NO_SPACE`.
#[ffi_export]
pub fn xtce_pk_write_overlay_close<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    start: usize,
    far: &mut usize,
    saved: c_slice::Ref<'_, u8>,
    f: Name,
) -> c_int {
    let (was, saved) = (*far, saved.as_slice());
    match w.with(f, |x| x.overlay_close(start, was, saved, FIELD)) {
        Ok(got) => {
            *far = got;
            0
        }
        Err(code) => code,
    }
}

/// Fills in a checksum field in transformed data with the checksum of
/// bits after that data.  The position is kept.
///
/// # Arguments
///
/// * `w`     - The writer.
/// * `spec`  - The algorithm and its parameters.
/// * `start` - The first bit the checksum covers.
/// * `end`   - The bit past the last it covers.
/// * `plain` - The data's bytes before the transform.
/// * `at`    - The checksum field's position in `plain`, in bits.
/// * `bits`  - The checksum field's size in bits.
/// * `le`    - Whether the checksum field is little endian.
/// * `t`     - Where the transformed data is, in bits.
/// * `fn_`   - The transform, or NULL.
/// * `raw`   - The data's size on the wire, in bytes.
/// * `cap`   - The most bytes the transform may make.
/// * `f`     - The checksum field, for the error.
///
/// # Returns
///
/// 0, or an `XTCE_PK_*` error code.
#[allow(clippy::too_many_arguments)] // a C function's arguments, flat
#[ffi_export]
pub fn xtce_pk_patch_transformed_checksum<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    spec: &xtce_pk_checksum_spec,
    start: usize,
    end: usize,
    plain: c_slice::Ref<'_, u8>,
    at: usize,
    bits: c_uint,
    le: bool,
    t: usize,
    fn_: xtce_pk_binary_to_fn,
    raw: usize,
    cap: usize,
    f: Name,
) -> c_int {
    let mut sum = 0;
    let code = checksum::answer(
        spec,
        checksum::compute(spec, &w.buf[..], start, end),
        f,
        w.err.as_deref_mut(),
        &mut sum,
    );
    if code != 0 {
        return code;
    }
    let tf = bytes_to(fn_);
    let plain = plain.as_slice();
    w.run(f, |x| {
        x.patch_transformed_value(
            sum, plain, at, bits, le, t, tf, raw, cap, FIELD,
        )
    })
}

/// Writes the low bits of a wide integer in the order `xtce_pk_read_wide`
/// reads.
///
/// # Arguments
///
/// * `w`     - The writer.
/// * `bits`  - The field's size in bits.
/// * `lsb`   - Whether each group's first bit is its least significant.
/// * `order` - `XTCE_PK_BIG`, `XTCE_PK_LITTLE` or `XTCE_PK_LIST`.
/// * `list`  - For `XTCE_PK_LIST`, each group's significance in bytes.
/// * `v`     - The integer.
///
/// # Returns
///
/// 0, `XTCE_PK_NO_SPACE`, or `XTCE_PK_BAD_SIZE` for more than 128 bits.
#[ffi_export]
pub fn xtce_pk_write_wide<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    bits: c_uint,
    lsb: bool,
    order: c_int,
    list: c_slice::Ref<'_, u8>,
    v: crate::int128::xtce_u128,
) -> c_int {
    let order = flat::byte_order(order, list.as_slice());
    let v = u128::from(v).to_le_bytes();
    w.run(None, |x| {
        if bits > tcsxtce::packet::MAX_INT_BITS {
            return Err(tcsxtce::packet::PacketError::BadSize { field: FIELD });
        }
        x.wide(bits, lsb, order, &v)
    })
}
