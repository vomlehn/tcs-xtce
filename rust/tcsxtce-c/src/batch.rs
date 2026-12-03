//! Batches: `xtce_pk_batch` and its functions, on
//! [`tcsxtce::flat::batch`].

use core::ffi::{c_int, c_void};

use safer_ffi::prelude::*;
use tcsxtce::flat::batch::FlatBatch;
use tcsxtce::packet::Result;

use crate::error::{give, status, xtce_pk_error, Name};

/// The field a batch's errors name, as C names it.
const BATCH: Name = Some(c!("batch"));

/// Several packets in a buffer the caller owns: the number of bytes that
/// follow, as a 32-bit big-endian integer, then the packets one after
/// another.  Generated code reads `buf` and `pos` and moves `pos`.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug)]
pub struct xtce_pk_batch<'a> {
    /// The buffer, length and packets, and its size (C's `buf` and
    /// `cap`).
    pub buf: c_slice::Mut<'a, u8>,
    /// The size of the whole batch, length included.
    pub len: usize,
    /// Where the next packet to decode starts, in bytes from the start.
    pub pos: usize,
}

/// Reads exactly the bytes asked for: what the application gave, then
/// where they go and how many, returning 0, or nonzero if it can't.
pub type xtce_pk_read_fn =
    Option<extern "C" fn(*mut c_void, *mut u8, usize) -> c_int>;

impl xtce_pk_batch<'_> {
    /// Gives the batch as the Rust runtime reads it.
    ///
    /// # Returns
    ///
    /// The batch, over the same bytes.
    fn view(&self) -> FlatBatch<&[u8]> {
        FlatBatch {
            buf: &self.buf,
            len: self.len,
            pos: self.pos,
        }
    }

    /// Runs a function of the Rust runtime's batch on this one, keeping
    /// where it leaves the batch.
    ///
    /// # Arguments
    ///
    /// * `op` - What to do with the Rust batch.
    ///
    /// # Returns
    ///
    /// What `op` gave.
    fn with<T>(
        &mut self,
        op: impl FnOnce(&mut FlatBatch<&mut [u8]>) -> T,
    ) -> T {
        let mut b = FlatBatch {
            buf: &mut *self.buf,
            len: self.len,
            pos: self.pos,
        };
        let got = op(&mut b);
        self.len = b.len;
        self.pos = b.pos;
        got
    }
}

/// Removes every packet.
///
/// # Arguments
///
/// * `b` - The batch.
#[ffi_export]
pub fn xtce_pk_batch_clear<'a>(b: &'a mut xtce_pk_batch<'a>) {
    b.with(|r| r.clear());
}

/// Makes an empty batch in a buffer.
///
/// # Arguments
///
/// * `b`   - The batch.
/// * `buf` - Where the batch is kept, length and packets: at least
///           `XTCE_PK_BATCH_LENGTH_BYTES`.  Bytes past what the length
///           can count are not used.
/// * `err` - The error to fill in, or NULL.
///
/// # Returns
///
/// 0, or `XTCE_PK_NO_SPACE`, leaving `b` as it was, if `buf` is too small
/// to hold the length.
#[ffi_export]
pub fn xtce_pk_batch_init<'a>(
    b: Out<'a, xtce_pk_batch<'a>>,
    mut buf: c_slice::Mut<'a, u8>,
    err: Option<&mut xtce_pk_error>,
) -> c_int {
    let made: Result<(usize, usize)> =
        FlatBatch::new(&mut *buf).map(|r| (r.len, r.pos));
    let got = made.map(|(len, pos)| {
        b.write(xtce_pk_batch { buf, len, pos });
    });
    status(err, got, BATCH)
}

/// Finds where the next packet goes.
///
/// # Arguments
///
/// * `b` - The batch.
///
/// # Returns
///
/// The byte after the batch's last.
#[ffi_export]
pub fn xtce_pk_batch_tail<'a>(b: &'a xtce_pk_batch<'a>) -> *mut u8 {
    b.view().tail()
}

/// Finds the bytes there are for the next packet: never more than the
/// length can count.
///
/// # Arguments
///
/// * `b` - The batch.
///
/// # Returns
///
/// How many bytes there are at `xtce_pk_batch_tail`.
#[ffi_export]
pub fn xtce_pk_batch_room<'a>(b: &'a xtce_pk_batch<'a>) -> usize {
    b.view().room()
}

/// Adds the packet just encoded at `xtce_pk_batch_tail`, updating the
/// length.
///
/// # Arguments
///
/// * `b` - The batch.
/// * `n` - The packet's size in bytes.
#[ffi_export]
pub fn xtce_pk_batch_added<'a>(b: &'a mut xtce_pk_batch<'a>, n: usize) {
    b.with(|r| r.added(n));
}

/// Finds the bytes of packets not yet decoded.
///
/// # Arguments
///
/// * `b` - The batch.
///
/// # Returns
///
/// How many there are.
#[ffi_export]
pub fn xtce_pk_batch_remaining<'a>(b: &'a xtce_pk_batch<'a>) -> usize {
    b.view().remaining()
}

/// Checks the length at the start of the buffer.
///
/// # Arguments
///
/// * `b`   - The batch.
/// * `n`   - Filled in with the number of bytes after the length.
/// * `err` - The error to fill in, or NULL.
///
/// # Returns
///
/// 0, or `XTCE_PK_BAD_LENGTH` if they don't fit in the buffer.
#[ffi_export]
pub fn xtce_pk_batch_length<'a>(
    b: &'a xtce_pk_batch<'a>,
    n: &mut usize,
    err: Option<&mut xtce_pk_error>,
) -> c_int {
    give(err, b.view().length(), BATCH, n)
}

/// Replaces the batch with two calls of `fn`: one for its length, one for
/// that many bytes.  On failure the batch is left empty.
///
/// # Arguments
///
/// * `b`   - The batch.
/// * `fn_` - Reads the bytes.
/// * `ctx` - What to pass `fn_`.
/// * `err` - The error to fill in, or NULL.
///
/// # Returns
///
/// 0; `XTCE_PK_BAD_LENGTH`, before the second call, if the length is more
/// than the buffer holds; or `XTCE_PK_TRUNCATED` if `fn_` fails.
#[ffi_export]
pub fn xtce_pk_batch_read<'a>(
    b: &'a mut xtce_pk_batch<'a>,
    fn_: xtce_pk_read_fn,
    ctx: *mut c_void,
    err: Option<&mut xtce_pk_error>,
) -> c_int {
    let got = b.with(|r| {
        r.read(|out| match fn_ {
            Some(f) => f(ctx, out.as_mut_ptr(), out.len()) == 0,
            None => false,
        })
    });
    status(err, got, BATCH)
}

/// Takes the bytes the caller put at the start of the buffer as a whole
/// batch received at once (a datagram, say).
///
/// # Arguments
///
/// * `b`   - The batch.
/// * `n`   - How many bytes there are.
/// * `err` - The error to fill in, or NULL.
///
/// # Returns
///
/// 0, or `XTCE_PK_BAD_LENGTH`, leaving the batch empty, unless its length
/// is the number of bytes after it.
#[ffi_export]
pub fn xtce_pk_batch_received<'a>(
    b: &'a mut xtce_pk_batch<'a>,
    n: usize,
    err: Option<&mut xtce_pk_error>,
) -> c_int {
    let got = b.with(|r| r.received(n));
    status(err, got, BATCH)
}

/// Replaces the batch with a copy of a whole batch received elsewhere (a
/// datagram, say).  Decoding starts again at the first packet.
///
/// # Arguments
///
/// * `b`    - The batch.
/// * `data` - The batch, length first; it must not overlap the batch's
///            buffer.
/// * `err`  - The error to fill in, or NULL.
///
/// # Returns
///
/// 0, or `XTCE_PK_BAD_LENGTH`, leaving the batch as it was, unless its
/// length is the number of bytes after it and they fit in the buffer.
#[ffi_export]
pub fn xtce_pk_batch_load<'a>(
    b: &'a mut xtce_pk_batch<'a>,
    data: c_slice::Ref<'_, u8>,
    err: Option<&mut xtce_pk_error>,
) -> c_int {
    let got = b.with(|r| r.load(data.as_slice()));
    status(err, got, BATCH)
}

/// Checks that every packet has been decoded.
///
/// # Arguments
///
/// * `b`   - The batch.
/// * `err` - The error to fill in, or NULL.
///
/// # Returns
///
/// 0, or `XTCE_PK_BAD_LENGTH` if bytes are left over.
#[ffi_export]
pub fn xtce_pk_batch_finish<'a>(
    b: &'a xtce_pk_batch<'a>,
    err: Option<&mut xtce_pk_error>,
) -> c_int {
    status(err, b.view().finish(), BATCH)
}
