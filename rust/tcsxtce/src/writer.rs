//! Writing a packet: [`Writer`], which writes bit fields into a [`Sink`],
//! the bytes that hold the packet. A [`FlatWriter`] writes into a buffer
//! the caller owns, which never grows: C's `xtce_pk_writer`. A
//! [`BitWriter`] writes into a [`Buffer`], which grows as the packet
//! does: the writer of generated Rust.
//!
//! The two are one writer, so they write every field alike; they differ
//! only in what happens when the packet outgrows its bytes.

use core::ops::DerefMut;

#[cfg(feature = "alloc")]
use crate::buffer::Buffer;
use crate::flat::swap_bytes;
use crate::packet::{
    checksum, group_shift, mask, position, segment_bits, swap_bytes_padded,
    BinaryToFn, ByteOrder, Checksum, PacketError, Result, TimeToFn,
};

/// The field a writer names when its buffer can't hold what it writes.
pub const PACKET: &str = "packet";

/// The bytes a [`Writer`] writes a packet into, which it sees as a slice:
/// the packet, and any bytes the sink holds past it.
pub trait Sink: DerefMut<Target = [u8]> {
    /// Makes the slice at least `size` bytes long, if the sink can.
    ///
    /// # Arguments
    ///
    /// * `size` - The bytes needed.
    ///
    /// # Errors
    ///
    /// `NoSpace`, naming [`PACKET`], if the sink can't hold so many.
    fn room(&mut self, size: usize) -> Result<()>;

    /// Told the packet's length after a write that used bytes past the
    /// packet as scratch space, so that a sink that grew to hold them
    /// shrinks to the packet again.
    ///
    /// # Arguments
    ///
    /// * `_len` - The bytes of the packet.
    fn fit(&mut self, _len: usize) {}
}

/// A buffer the caller owns, which never grows: its size is the most the
/// packet may have.
impl Sink for &mut [u8] {
    fn room(&mut self, size: usize) -> Result<()> {
        if size > self.len() {
            return Err(PacketError::NoSpace { field: PACKET });
        }
        Ok(())
    }
}

/// A [`Buffer`] that a [`BitWriter`] writes into, which grows as the packet
/// does: it allocates only when the packet outgrows the capacity it was
/// made with. Between writes, the buffer holds the packet alone.
#[cfg(feature = "alloc")]
#[derive(Debug)]
pub struct Growing<'a>(
    /// The buffer.
    pub &'a mut Buffer,
);

#[cfg(feature = "alloc")]
impl core::ops::Deref for Growing<'_> {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        self.0.as_bytes()
    }
}

#[cfg(feature = "alloc")]
impl DerefMut for Growing<'_> {
    fn deref_mut(&mut self) -> &mut [u8] {
        self.0.as_mut_bytes()
    }
}

#[cfg(feature = "alloc")]
impl Sink for Growing<'_> {
    fn room(&mut self, size: usize) -> Result<()> {
        if self.0.len() < size {
            self.0.resize(size);
        }
        Ok(())
    }

    fn fit(&mut self, len: usize) {
        self.0.resize(len);
    }
}

/// Writes bit fields, big endian unless a method says otherwise, into a
/// [`Sink`]. The packet grows, zero filled, to cover the furthest bit
/// written; when the sink can't hold it, a write fails with
/// [`PacketError::NoSpace`], naming [`PACKET`].
///
/// Its fields are the C writer's, which the C interface copies in for
/// each call and back out after it.
#[derive(Debug)]
pub struct Writer<S: Sink> {
    /// The bytes the packet is written into.
    pub buf: S,
    /// The bytes of the packet written so far.
    pub len: usize,
    /// The position, in bits from the start of the packet.
    pub pos: usize,
    /// Whether strings and binary data are written least significant bit
    /// first.
    pub lsb: bool,
}

/// What [`Writer::stash`] saved while a value split into segments is
/// encoded.
#[derive(Debug, Clone, Copy)]
pub struct Stash {
    /// The position when the value began.
    pos: usize,
    /// The byte boundary the value is encoded from, in bits.
    at: usize,
    /// The packet's length then, in bytes.
    len: usize,
    /// The value's encoded size in bits.
    bits: u32,
    /// The bits the value is encoded over, to restore.
    saved: u64,
}

/// Writes a packet into a buffer the caller owns, which never grows: C's
/// writer.
pub type FlatWriter<'a> = Writer<&'a mut [u8]>;

/// Writes a packet into a [`Buffer`], which grows as the packet does: the
/// writer of generated Rust.
#[cfg(feature = "alloc")]
pub type BitWriter<'a> = Writer<Growing<'a>>;

/// What a transform that makes bytes of bytes makes of them: how many it
/// made, or `None` if it can't.  It may make more than its output holds,
/// having written nothing.
pub type Made = Option<usize>;

impl<'a> FlatWriter<'a> {
    /// Makes a writer into a buffer, positioned at its first bit, with
    /// nothing written.
    ///
    /// # Arguments
    ///
    /// * `buf` - The buffer.
    ///
    /// # Returns
    ///
    /// The writer.
    pub fn new(buf: &'a mut [u8]) -> Self {
        Self {
            buf,
            len: 0,
            pos: 0,
            lsb: false,
        }
    }
}

#[cfg(feature = "alloc")]
impl<'a> BitWriter<'a> {
    /// Makes a writer that writes a packet into a buffer, clearing it.
    ///
    /// # Arguments
    ///
    /// * `buf` - The buffer, which keeps its capacity.
    ///
    /// # Returns
    ///
    /// The writer, at the packet's first bit.
    pub fn new(buf: &'a mut Buffer) -> Self {
        buf.clear();
        Self::resume(buf, 0, false)
    }

    /// Makes a writer that goes on writing the packet a buffer holds.
    ///
    /// # Arguments
    ///
    /// * `buf` - The buffer, holding the packet so far.
    /// * `pos` - The position, in bits from the packet's start.
    /// * `lsb` - Whether strings and binary data are written least
    ///           significant bit first.
    ///
    /// # Returns
    ///
    /// The writer.
    pub fn resume(buf: &'a mut Buffer, pos: usize, lsb: bool) -> Self {
        let len = buf.len();
        Self {
            buf: Growing(buf),
            len,
            pos,
            lsb,
        }
    }
}

impl<S: Sink> Writer<S> {
    /// The end of the packet written so far, in bits.
    ///
    /// # Returns
    ///
    /// Eight times the bytes written.
    pub fn packet_end(&self) -> usize {
        self.len * 8
    }

    /// Moves to `offset` bits from `start`.
    ///
    /// # Arguments
    ///
    /// * `start`  - The position the offset is from, in bits.
    /// * `offset` - The offset in bits, negative to move back.
    /// * `field`  - The entry's name, for errors.
    ///
    /// # Errors
    ///
    /// `BadPosition` if that is before the packet's start.
    pub fn seek(
        &mut self,
        start: usize,
        offset: i64,
        field: &'static str,
    ) -> Result<()> {
        self.pos = position(start, offset, field)?;
        Ok(())
    }

    /// Moves `offset` bits from the position.
    ///
    /// # Arguments
    ///
    /// * `offset` - The offset in bits, negative to move back.
    /// * `field`  - The entry's name, for errors.
    ///
    /// # Errors
    ///
    /// `BadPosition` if that is before the packet's start.
    pub fn skip(&mut self, offset: i64, field: &'static str) -> Result<()> {
        self.seek(self.pos, offset, field)
    }

    /// Moves to `offset` bits from `start`, as [`Writer::seek`], but not
    /// back past the position.
    ///
    /// # Arguments
    ///
    /// * `start`  - The position the offset is from, in bits.
    /// * `offset` - The offset in bits, negative to move back.
    /// * `field`  - The entry's name, for errors.
    ///
    /// # Errors
    ///
    /// `BadPosition` if that is before the packet's start or the position.
    pub fn seek_ahead(
        &mut self,
        start: usize,
        offset: i64,
        field: &'static str,
    ) -> Result<()> {
        let p = position(start, offset, field)?;
        if p < self.pos {
            return Err(PacketError::BadPosition { field });
        }
        self.pos = p;
        Ok(())
    }

    /// Moves forward the fewest bits that put the end of the packet,
    /// `back` bits on, on a byte boundary: where decoding finds an entry
    /// located from the packet's end.
    ///
    /// # Arguments
    ///
    /// * `back` - The bits from here to the packet's end.
    pub fn seek_tail(&mut self, back: usize) {
        self.pos += (8 - (self.pos + back) % 8) % 8;
    }

    /// Makes the packet at least `end` bytes long, zero filled.
    ///
    /// # Arguments
    ///
    /// * `end` - The bytes the packet must have.
    ///
    /// # Errors
    ///
    /// `NoSpace` if the buffer is smaller.
    fn extend(&mut self, end: usize) -> Result<()> {
        self.buf.room(end)?;
        if self.len < end {
            self.buf[self.len..end].fill(0);
            self.len = end;
        }
        Ok(())
    }

    /// Writes an unsigned big-endian field at the position.
    ///
    /// # Arguments
    ///
    /// * `bits` - The field's size in bits, 0 to 64.
    /// * `v`    - The value; only its low `bits` bits are written.
    ///
    /// # Errors
    ///
    /// `NoSpace` if the buffer can't hold it.
    fn put(&mut self, bits: u32, v: u64) -> Result<()> {
        self.extend((self.pos + bits as usize).div_ceil(8))?;
        let mut left = bits;
        while left > 0 {
            let avail = 8 - (self.pos % 8) as u32;
            let take = avail.min(left);
            let chunk = ((v >> (left - take)) & mask(take)) as u8;
            let shift = avail - take;
            let m = (mask(take) as u8) << shift;
            let b = &mut self.buf[self.pos / 8];
            *b = (*b & !m) | (chunk << shift);
            self.pos += take as usize;
            left -= take;
        }
        Ok(())
    }

    /// Writes a little-endian field as Yamcs lays one out: bit `i` of the
    /// value is bit `p + i` of the packet, counted from the least
    /// significant end of each byte.
    ///
    /// # Arguments
    ///
    /// * `bits` - The field's size in bits, 1 to 64.
    /// * `v`    - The value; only its low `bits` bits are written.
    ///
    /// # Errors
    ///
    /// `NoSpace` if the buffer can't hold it.
    pub fn le_yamcs(&mut self, bits: u32, v: u64) -> Result<()> {
        self.extend((self.pos + bits as usize).div_ceil(8))?;
        for i in 0..bits as usize {
            let k = self.pos + i;
            let bit = ((v >> i) & 1) as u8;
            let b = &mut self.buf[k / 8];
            *b = (*b & !(1 << (k % 8))) | (bit << (k % 8));
        }
        self.pos += bits as usize;
        Ok(())
    }

    /// Writes a little-endian field as space_packet_parser would read it:
    /// the inverse of its reading, where there is one.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits, 1 to 64.
    /// * `v`     - The value.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// `OutOfRange` if no `bits` bits read as `v`, and `NoSpace` if the
    /// buffer can't hold it.
    pub fn le_spp(
        &mut self,
        bits: u32,
        v: u64,
        field: &'static str,
    ) -> Result<()> {
        let n = bits.div_ceil(8);
        let s = swap_bytes_padded(v, bits);
        if bits < 64 && ((n < 8 && v >> (8 * n) != 0) || s >> bits != 0) {
            return Err(PacketError::OutOfRange { field });
        }
        self.put(bits, s)
    }

    /// Writes the low `bits` bits of `v`, big endian, or little endian
    /// (whole bytes only) when `le`.
    ///
    /// # Arguments
    ///
    /// * `bits` - The field's size in bits: past 64, `v` with zeros above
    ///            it, for a length or checksum field of more than 64 bits.
    /// * `le`   - Whether the field is little endian.
    /// * `v`    - The value.
    ///
    /// # Errors
    ///
    /// `NoSpace` if the buffer can't hold it.
    pub fn be_or_le(&mut self, bits: u32, le: bool, v: u64) -> Result<()> {
        if bits <= 64 {
            return self.put(bits, if le { swap_bytes(v, bits) } else { v });
        }
        if le {
            self.put(64, swap_bytes(v, 64))?;
        }
        let mut k = bits - 64;
        while k > 0 {
            let n = k.min(64);
            self.put(n, 0)?;
            k -= n;
        }
        if !le {
            self.put(64, v)?;
        }
        Ok(())
    }

    /// Writes the low `bits` bits of a value of up to 128 bits in any bit
    /// and byte order, as [`crate::packet::BitReader::ordered`] reads
    /// it.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits, 1 to 128.
    /// * `lsb`   - Whether each group's first bit is its least
    ///             significant.
    /// * `order` - The order in which the groups combine.
    /// * `v`     - The value.
    ///
    /// # Errors
    ///
    /// `NoSpace` if the buffer can't hold it.
    pub fn ordered(
        &mut self,
        bits: u32,
        lsb: bool,
        order: ByteOrder,
        v: u128,
    ) -> Result<()> {
        self.extend((self.pos + bits as usize).div_ceil(8))?;
        let (mut q, mut before) = (self.pos, 0u32);
        for j in 0..bits.div_ceil(8) as usize {
            let n = if (j as u32 + 1) * 8 <= bits {
                8
            } else {
                bits % 8
            };
            let shift = match order {
                ByteOrder::Big => bits - before - n,
                ByteOrder::Little => before,
                ByteOrder::List(list) => 8 * u32::from(list[j]),
            };
            let g = (v.checked_shr(shift).unwrap_or(0) as u64) & mask(n);
            for i in 0..n as usize {
                let bit = if lsb {
                    (g >> i) & 1
                } else {
                    (g >> (n as usize - 1 - i)) & 1
                } as u8;
                let at = 7 - (q + i) % 8;
                let b = &mut self.buf[(q + i) / 8];
                *b = (*b & !(1 << at)) | (bit << at);
            }
            q += n as usize;
            before += n;
        }
        self.pos = q;
        Ok(())
    }

    /// Writes the low bits of an integer of any size, least significant
    /// byte first, in the order [`crate::packet::BitReader::wide_into`]
    /// reads.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits, at most `8 * v.len()`.
    /// * `lsb`   - Whether each group's first bit is its least
    ///             significant.
    /// * `order` - The order in which the groups combine.
    /// * `v`     - The integer, least significant byte first.
    ///
    /// # Errors
    ///
    /// `NoSpace` if the buffer can't hold it.
    pub fn wide(
        &mut self,
        bits: u32,
        lsb: bool,
        order: ByteOrder,
        v: &[u8],
    ) -> Result<()> {
        self.extend((self.pos + bits as usize).div_ceil(8))?;
        let (mut q, mut done, mut j) = (self.pos, 0u32, 0usize);
        while done < bits {
            let n = (bits - done).min(8);
            let at = group_shift(bits, done, n, j, order);
            for i in 0..n {
                let k = at + if lsb { i } else { n - 1 - i };
                let bit = (v[k as usize / 8] >> (k % 8)) & 1;
                let sh = 7 - (q + i as usize) % 8;
                let b = &mut self.buf[(q + i as usize) / 8];
                *b = (*b & !(1 << sh)) | (bit << sh);
            }
            q += n as usize;
            done += n;
            j += 1;
        }
        self.pos = q;
        Ok(())
    }

    /// Gives bytes of the buffer to fill in directly, making the packet
    /// long enough (zero filled) to cover them.
    ///
    /// # Arguments
    ///
    /// * `start` - The first byte's offset in the buffer.
    /// * `n`     - How many bytes.
    ///
    /// # Returns
    ///
    /// The bytes.
    ///
    /// # Errors
    ///
    /// `NoSpace` if they don't fit in the buffer.
    pub fn span(&mut self, start: usize, n: usize) -> Result<&mut [u8]> {
        let end = start
            .checked_add(n)
            .ok_or(PacketError::NoSpace { field: PACKET })?;
        self.extend(end)?;
        Ok(&mut self.buf[start..start + n])
    }

    /// Writes a string's size tag in the writer's bit order.
    ///
    /// # Arguments
    ///
    /// * `bits` - The tag's size in bits, 1 to 64.
    /// * `v`    - The tag's value.
    ///
    /// # Errors
    ///
    /// `NoSpace` if the buffer can't hold it.
    pub fn tag(&mut self, bits: u32, v: u64) -> Result<()> {
        if self.lsb {
            self.ordered(bits, true, ByteOrder::Big, u128::from(v))
        } else {
            self.put(bits, v)
        }
    }

    /// Writes whole bytes, which need not be byte aligned, in the writer's
    /// bit order.
    ///
    /// # Arguments
    ///
    /// * `data` - The bytes.
    ///
    /// # Errors
    ///
    /// `NoSpace` if the buffer can't hold them.
    pub fn bytes(&mut self, data: &[u8]) -> Result<()> {
        if self.pos % 8 != 0 || self.lsb {
            for &b in data {
                self.tag(8, u64::from(b))?;
            }
            return Ok(());
        }
        if data.is_empty() {
            return Ok(());
        }
        let start = self.pos / 8;
        self.span(start, data.len())?.copy_from_slice(data);
        self.pos += data.len() * 8;
        Ok(())
    }

    /// Writes zero bits, overwriting whatever a seek left there.
    ///
    /// # Arguments
    ///
    /// * `bits` - How many.
    ///
    /// # Errors
    ///
    /// `NoSpace` if the buffer can't hold them.
    pub fn zeros(&mut self, bits: usize) -> Result<()> {
        let lead = ((8 - self.pos % 8) % 8).min(bits);
        if lead > 0 {
            self.put(lead as u32, 0)?;
        }
        let whole = (bits - lead) / 8;
        if whole > 0 {
            let start = self.pos / 8;
            self.span(start, whole)?.fill(0);
            self.pos += whole * 8;
        }
        let tail = (bits - lead) % 8;
        if tail > 0 {
            self.put(tail as u32, 0)?;
        }
        Ok(())
    }

    /// Replaces the bytes written from bit `start`, on a byte boundary,
    /// with what a transform makes of them.  It works in the buffer past
    /// what is written, so the buffer needs `cap` bytes more.
    ///
    /// # Arguments
    ///
    /// * `start` - The bit the bytes to transform start at.
    /// * `f`     - The transform, given the bytes and room for what it
    ///             makes, or `None` if the document gives only the other
    ///             direction.
    /// * `raw`   - How many bytes the transform must make, if that is
    ///             given.
    /// * `cap`   - The most bytes it may make.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// `NotInvertible` if `f` is `None`, `NoSpace` if the buffer lacks
    /// `cap` bytes more, `InvalidValue` if the transform can't encode the
    /// bytes, `TooLong` if it makes more than `cap`, and `BadSize` if it
    /// makes other than `raw`.
    pub fn transform_with<F>(
        &mut self,
        start: usize,
        f: Option<F>,
        raw: Option<usize>,
        cap: usize,
        field: &'static str,
    ) -> Result<()>
    where
        F: FnOnce(&[u8], &mut [u8]) -> Made,
    {
        let (a, b) = (start / 8, self.pos.div_ceil(8));
        let f = f.ok_or(PacketError::NotInvertible { field })?;
        self.buf.room(
            b.checked_add(cap)
                .ok_or(PacketError::NoSpace { field: PACKET })?,
        )?;
        self.extend(b)?;
        let (head, tail) = self.buf.split_at_mut(b);
        let n = f(&head[a..], &mut tail[..cap])
            .ok_or(PacketError::InvalidValue { field })?;
        if n > cap {
            return Err(PacketError::TooLong { field });
        }
        if raw.is_some_and(|r| r != n) {
            return Err(PacketError::BadSize { field });
        }
        self.buf.copy_within(b..b + n, a);
        self.len = a + n;
        self.buf.fit(self.len);
        self.pos = 8 * (a + n);
        Ok(())
    }

    /// Writes an embedded CCSDS packet (Yamcs:EmbeddedTc), with its packet
    /// length field set to its size.
    ///
    /// # Arguments
    ///
    /// * `data`  - The embedded packet's bytes; its length field is
    ///             ignored.
    /// * `max`   - The most bytes the embedded packet may have.
    /// * `field` - The field holding it, for errors.
    ///
    /// # Errors
    ///
    /// `TooLong` if it has more than `max` bytes, `BadSize` if it has
    /// fewer than 7 or too many for the length field, and `NoSpace` if the
    /// buffer can't hold it.
    pub fn embedded(
        &mut self,
        data: &[u8],
        max: usize,
        field: &'static str,
    ) -> Result<()> {
        let n = data.len();
        if n > max {
            return Err(PacketError::TooLong { field });
        }
        if n < 7 || n - 7 > 0xFFFF {
            return Err(PacketError::BadSize { field });
        }
        self.bytes(&data[..4])?;
        self.bytes(&[((n - 7) >> 8) as u8, (n - 7) as u8])?;
        self.bytes(&data[6..])
    }

    /// Writes what a transform makes of some bytes, as
    /// [`Writer::transform`] does, on a byte boundary.
    ///
    /// # Arguments
    ///
    /// * `f`     - The transform, or `None` if the document gives only the
    ///             other direction.
    /// * `data`  - The bytes to transform.
    /// * `raw`   - How many bytes the transform must make, if that is
    ///             given.
    /// * `cap`   - The most bytes it may make.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// `BadPosition` if the position is not on a byte boundary, and the
    /// errors of [`Writer::bytes`] and [`Writer::transform`].
    pub fn binary_to_with<F>(
        &mut self,
        f: Option<F>,
        data: &[u8],
        raw: Option<usize>,
        cap: usize,
        field: &'static str,
    ) -> Result<()>
    where
        F: FnOnce(&[u8], &mut [u8]) -> Made,
    {
        let start = self.pos;
        if self.pos % 8 != 0 {
            return Err(PacketError::BadPosition { field });
        }
        self.bytes(data)?;
        self.transform_with(start, f, raw, cap, field)
    }

    /// Writes what a transform makes of a time, on a byte boundary.
    ///
    /// # Arguments
    ///
    /// * `f`     - The transform, given the time and room for what it
    ///             makes, or `None` if the document gives only the other
    ///             direction.
    /// * `s`     - The time, in seconds.
    /// * `raw`   - How many bytes the transform must make, if that is
    ///             given.
    /// * `cap`   - The most bytes it may make.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// `NotInvertible` if `f` is `None`, `BadPosition` if the position is
    /// not on a byte boundary, `NoSpace` if the buffer lacks `cap` bytes
    /// there, `InvalidValue` if the transform can't encode the time,
    /// `TooLong` if it makes more than `cap`, and `BadSize` if it makes
    /// other than `raw`.
    pub fn time_to_with<F>(
        &mut self,
        f: Option<F>,
        s: f64,
        raw: Option<usize>,
        cap: usize,
        field: &'static str,
    ) -> Result<()>
    where
        F: FnOnce(f64, &mut [u8]) -> Made,
    {
        let a = self.pos / 8;
        let f = f.ok_or(PacketError::NotInvertible { field })?;
        if self.pos % 8 != 0 {
            return Err(PacketError::BadPosition { field });
        }
        self.buf.room(
            a.checked_add(cap)
                .ok_or(PacketError::NoSpace { field: PACKET })?,
        )?;
        self.extend(a)?;
        let n = f(s, &mut self.buf[a..a + cap])
            .ok_or(PacketError::InvalidValue { field })?;
        if n > cap {
            return Err(PacketError::TooLong { field });
        }
        if raw.is_some_and(|r| r != n) {
            return Err(PacketError::BadSize { field });
        }
        self.len = a + n;
        self.buf.fit(self.len);
        self.pos = 8 * (a + n);
        Ok(())
    }

    /// Writes `v` at bit `at`, keeping the position.
    ///
    /// # Arguments
    ///
    /// * `at`   - Where the field starts, in bits.
    /// * `bits` - The field's size in bits.
    /// * `le`   - Whether the field is little endian.
    /// * `v`    - The value.
    ///
    /// # Errors
    ///
    /// `NoSpace` if the buffer can't hold it.
    pub fn patch(
        &mut self,
        at: usize,
        bits: u32,
        le: bool,
        v: u64,
    ) -> Result<()> {
        let end = self.pos;
        self.pos = at;
        let done = self.be_or_le(bits, le, v);
        // The C writer keeps the position it failed at.
        if done.is_ok() {
            self.pos = end;
        }
        done
    }

    /// Fills in a length field that measures an included container that
    /// ends here: the bytes after the field plus `adjust`.  The position
    /// is kept.
    ///
    /// # Arguments
    ///
    /// * `at`     - The bit the length field starts at.
    /// * `bits`   - The length field's size in bits.
    /// * `le`     - Whether the length field is little endian.
    /// * `adjust` - What to add to the bytes after the field.
    /// * `field`  - The length field's name, for errors.
    ///
    /// # Errors
    ///
    /// `OutOfRange` if the value is negative or doesn't fit in `bits`
    /// bits, and `NoSpace` if the buffer can't hold the field.
    pub fn patch_span(
        &mut self,
        at: usize,
        bits: u32,
        le: bool,
        adjust: i64,
        field: &'static str,
    ) -> Result<()> {
        let v = (self.pos.div_ceil(8) as i64)
            .wrapping_sub((at + bits as usize).div_ceil(8) as i64)
            .wrapping_add(adjust);
        if v < 0 || v as u64 > mask(bits) {
            return Err(PacketError::OutOfRange { field });
        }
        self.patch(at, bits, le, v as u64)
    }

    /// Fills in a packet length field once the whole packet is written:
    /// the bytes after the field plus `adjust`.  The position is kept.
    ///
    /// # Arguments
    ///
    /// * `at`     - The bit the length field starts at.
    /// * `bits`   - The length field's size in bits.
    /// * `le`     - Whether the length field is little endian.
    /// * `adjust` - What to add to the bytes after the field; may be
    ///              negative.
    /// * `field`  - The length field's name, for errors.
    ///
    /// # Errors
    ///
    /// `OutOfRange` if the value is negative or doesn't fit in `bits`
    /// bits, and `NoSpace` if the buffer can't hold the field.
    pub fn patch_length(
        &mut self,
        at: usize,
        bits: u32,
        le: bool,
        adjust: i64,
        field: &'static str,
    ) -> Result<()> {
        let after = self.len.wrapping_sub((at + bits as usize).div_ceil(8));
        let v = if adjust >= 0 {
            (after as u64)
                .checked_add(adjust as u64)
                .ok_or(PacketError::OutOfRange { field })?
        } else {
            (after as u64)
                .checked_sub(adjust.unsigned_abs())
                .ok_or(PacketError::OutOfRange { field })?
        };
        if v > mask(bits) {
            return Err(PacketError::OutOfRange { field });
        }
        self.patch(at, bits, le, v)
    }

    /// Copies the bytes written from bit `start`, on a byte boundary, to
    /// the position, with zeros for any passed over but not written:
    /// transformed data before its transform, for
    /// [`Writer::patch_transformed_checksum`].
    ///
    /// # Arguments
    ///
    /// * `start` - Where they start, in bits.
    /// * `out`   - Where they go.
    /// * `field` - The transformed data's name, for errors.
    ///
    /// # Returns
    ///
    /// How many bytes there are.
    ///
    /// # Errors
    ///
    /// `TooLong` if there are more than `out` holds.
    pub fn copy_out(
        &self,
        start: usize,
        out: &mut [u8],
        field: &'static str,
    ) -> Result<usize> {
        let (a, b) = (start / 8, self.pos.div_ceil(8));
        let n = b.wrapping_sub(a);
        if n > out.len() {
            return Err(PacketError::TooLong { field });
        }
        // Bits passed over but not written are zeros, as the transform
        // would read them.
        let have = if self.len >= b {
            n
        } else {
            self.len.saturating_sub(a)
        };
        out[..have].copy_from_slice(&self.buf[a..a + have]);
        out[have..n].fill(0);
        Ok(n)
    }

    /// Fills in a checksum field in transformed data, as
    /// [`Writer::patch_transformed_value`] does, with the checksum `spec`
    /// gives of bits `start` to `end` of the packet.
    ///
    /// # Arguments
    ///
    /// * `spec`  - The checksum's algorithm.
    /// * `start` - Where the summed bits start.
    /// * `end`   - Where they end.
    /// * `plain` - The data's bytes before the transform.
    /// * `at`    - The checksum field's position in `plain`, in bits.
    /// * `bits`  - The checksum field's size in bits.
    /// * `le`    - Whether the checksum field is little endian.
    /// * `t`     - Where the transformed data is, in bits.
    /// * `f`     - The transform, or `None`.
    /// * `raw`   - The data's size on the wire, in bytes.
    /// * `cap`   - The most bytes the transform may make.
    /// * `field` - The checksum field's name, for errors.
    ///
    /// # Errors
    ///
    /// Those of [`checksum`] and of [`Writer::patch_transformed_value`].
    #[allow(clippy::too_many_arguments)]
    pub fn patch_transformed_checksum(
        &mut self,
        spec: &Checksum,
        start: usize,
        end: usize,
        plain: &[u8],
        at: usize,
        bits: u32,
        le: bool,
        t: usize,
        f: Option<BinaryToFn>,
        raw: usize,
        cap: usize,
        field: &'static str,
    ) -> Result<()> {
        let v = checksum(spec, &self.buf[..self.len], start, end, field)?;
        self.patch_transformed_value(
            v, plain, at, bits, le, t, f, raw, cap, field,
        )
    }

    /// Fills in a checksum field in transformed data with `v`, the
    /// checksum of bits after that data: puts it in the data's bytes before the
    /// transform, transforms them again and writes what that makes in
    /// their place, which has to be the same size.  The position is kept.
    ///
    /// # Arguments
    ///
    /// * `v`     - The checksum.
    /// * `plain` - The data's bytes before the transform, as
    ///             [`Writer::copy_out`] gave them.
    /// * `at`    - The checksum field's position in `plain`, in bits.
    /// * `bits`  - The checksum field's size in bits.
    /// * `le`    - Whether the checksum field is little endian.
    /// * `t`     - Where the transformed data is, in bits.
    /// * `f`     - The transform, or `None` if the document gives only the
    ///             other direction.
    /// * `raw`   - The data's size on the wire, in bytes.
    /// * `cap`   - The most bytes the transform may make.
    /// * `field` - The checksum field's name, for errors.
    ///
    /// # Errors
    ///
    /// `NotInvertible` if `f` is `None`; `NoSpace` if
    /// the buffer can't hold `plain` and what the transform makes after
    /// the packet; and `InvalidValue`, `TooLong` or `BadSize` as for
    /// [`Writer::transform`].
    #[allow(clippy::too_many_arguments)]
    pub fn patch_transformed_value<F>(
        &mut self,
        v: u64,
        plain: &[u8],
        at: usize,
        bits: u32,
        le: bool,
        t: usize,
        f: Option<F>,
        raw: usize,
        cap: usize,
        field: &'static str,
    ) -> Result<()>
    where
        F: FnOnce(&[u8], &mut [u8]) -> Made,
    {
        let f = f.ok_or(PacketError::NotInvertible { field })?;
        let (len, pos, n) = (self.len, self.pos, plain.len());
        self.buf.room(
            len.checked_add(n)
                .and_then(|m| m.checked_add(cap))
                .ok_or(PacketError::NoSpace { field: PACKET })?,
        )?;
        // The bytes go after the packet, so the field is written in them
        // as it was the first time, and what the transform makes after
        // them.
        self.buf[len..len + n].copy_from_slice(plain);
        self.len = len + n;
        self.pos = 8 * len + at;
        let done = self.be_or_le(bits, le, v & mask(bits));
        let made = match done {
            Ok(()) => {
                let (head, tail) = self.buf.split_at_mut(len + n);
                f(&head[len..], &mut tail[..cap])
            }
            Err(_) => Some(0),
        };
        self.len = len;
        self.pos = pos;
        done?;
        let m = made.ok_or(PacketError::InvalidValue { field })?;
        if m > cap {
            return Err(PacketError::TooLong { field });
        }
        if m != raw {
            return Err(PacketError::BadSize { field });
        }
        self.buf.copy_within(len + n..len + n + m, t / 8);
        self.buf.fit(self.len);
        Ok(())
    }
    /// Writes the bytes of strings and binary data, and their size tags,
    /// least significant bit first when `lsb`, as
    /// [`BitReader::set_lsb`](crate::packet::BitReader::set_lsb) reads
    /// them.
    ///
    /// # Arguments
    ///
    /// * `lsb` - Whether they are least significant bit first.
    pub fn set_lsb(&mut self, lsb: bool) {
        self.lsb = lsb;
    }

    /// The position.
    ///
    /// # Returns
    ///
    /// The position, in bits from the packet's start.
    pub fn position(&self) -> usize {
        self.pos
    }

    /// Writes an unsigned big-endian field at the position.
    ///
    /// # Arguments
    ///
    /// * `bits` - The field's size in bits: past 64, `v` with zeros above
    ///            it, for a length or checksum field of more than 64 bits.
    /// * `v`    - The value; only its low `bits` bits are written.
    ///
    /// # Errors
    ///
    /// `NoSpace` if the buffer can't hold it.
    pub fn be(&mut self, bits: u32, v: u64) -> Result<()> {
        self.be_or_le(bits, false, v)
    }

    /// Writes an unsigned little-endian field of whole bytes at the
    /// position.
    ///
    /// # Arguments
    ///
    /// * `bits` - The field's size in bits: past 64, `v` with zeros above
    ///            it.
    /// * `v`    - The value; only its low `bits` bits are written.
    ///
    /// # Errors
    ///
    /// `NoSpace` if the buffer can't hold it.
    pub fn le(&mut self, bits: u32, v: u64) -> Result<()> {
        self.be_or_le(bits, true, v)
    }

    /// Replaces the bytes written from a byte boundary with what a
    /// transform makes of them, as [`Writer::transform_with`] does, with a
    /// transform generated code names.
    ///
    /// # Arguments
    ///
    /// * `start` - Where the bytes start, in bits, on a byte boundary.
    /// * `f`     - The transform, or `None` if the document gives only the
    ///             other direction.
    /// * `raw`   - The size the result must have in bytes, if fixed.
    /// * `cap`   - The most bytes the result may take.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// Those of [`Writer::transform_with`].
    pub fn transform(
        &mut self,
        start: usize,
        f: Option<BinaryToFn>,
        raw: Option<usize>,
        cap: usize,
        field: &'static str,
    ) -> Result<()> {
        self.transform_with(start, f, raw, cap, field)
    }

    /// Writes what a transform makes of some bytes, as
    /// [`Writer::binary_to_with`] does, with a transform generated code
    /// names.
    ///
    /// # Arguments
    ///
    /// * `f`     - The transform, or `None` if the document gives only the
    ///             other direction.
    /// * `data`  - The bytes to transform.
    /// * `raw`   - The size the result must have in bytes, if fixed.
    /// * `cap`   - The most bytes the result may take.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// Those of [`Writer::binary_to_with`].
    pub fn binary_to(
        &mut self,
        f: Option<BinaryToFn>,
        data: &[u8],
        raw: Option<usize>,
        cap: usize,
        field: &'static str,
    ) -> Result<()> {
        self.binary_to_with(f, data, raw, cap, field)
    }

    /// Writes what a transform makes of a time, as
    /// [`Writer::time_to_with`] does, with a transform generated code
    /// names.
    ///
    /// # Arguments
    ///
    /// * `f`     - The transform, or `None` if the document gives only the
    ///             other direction.
    /// * `s`     - The time in seconds.
    /// * `raw`   - The size the result must have in bytes, if fixed.
    /// * `cap`   - The most bytes the result may take.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// Those of [`Writer::time_to_with`].
    pub fn time_to(
        &mut self,
        f: Option<TimeToFn>,
        s: f64,
        raw: Option<usize>,
        cap: usize,
        field: &'static str,
    ) -> Result<()> {
        self.time_to_with(f, s, raw, cap, field)
    }

    /// Fills in a checksum field with the low bits of the checksum of the
    /// bits written from `start` to `end`.
    ///
    /// # Arguments
    ///
    /// * `spec`  - The checksum algorithm.
    /// * `start` - Where the checked data starts, in bits.
    /// * `end`   - Where it ends, in bits.
    /// * `at`    - The checksum field's position in bits.
    /// * `bits`  - The checksum field's size in bits.
    /// * `le`    - Whether the field is little endian.
    /// * `field` - The checksum field's name, for errors.
    ///
    /// # Errors
    ///
    /// The errors of computing the checksum (see [`checksum`]), and
    /// `NoSpace` if the buffer can't hold the field.
    #[allow(clippy::too_many_arguments)]
    pub fn patch_checksum(
        &mut self,
        spec: &Checksum,
        start: usize,
        end: usize,
        at: usize,
        bits: u32,
        le: bool,
        field: &'static str,
    ) -> Result<()> {
        let v = checksum(spec, &self.buf[..self.len], start, end, field)?;
        self.patch(at, bits, le, v & mask(bits))
    }

    /// Gives the encoding of a value of at most 64 bits that the writer
    /// holds, to split into segments: the inverse of
    /// [`segment_bytes`](crate::packet::segment_bytes).
    ///
    /// # Arguments
    ///
    /// * `total` - The encoding's size in bits, 1 to 64.
    ///
    /// # Returns
    ///
    /// The encoding, its last bit least significant.
    pub fn segment_bits(&self, total: u32) -> u64 {
        let mut b = [0u8; 8];
        let n = self.len.min(8);
        b[..n].copy_from_slice(&self.buf[..n]);
        segment_bits(b, total)
    }

    /// Prepares to encode a value that is split into segments: the writer
    /// moves to the byte boundary at or before its position, so the value
    /// is encoded as it would be at the start of a buffer, over bits that
    /// [`Writer::unstash`] restores.
    ///
    /// # Arguments
    ///
    /// * `bits` - The value's encoded size in bits, at most 64.
    ///
    /// # Returns
    ///
    /// What [`Writer::unstash`] needs to restore the writer.
    pub fn stash(&mut self, bits: u32) -> Stash {
        let at = self.pos / 8 * 8;
        let s = Stash {
            pos: self.pos,
            at,
            len: self.len,
            bits,
            saved: self.peek(at, bits),
        };
        self.pos = at;
        s
    }

    /// Takes the value encoded since [`Writer::stash`] and restores the
    /// bits and position it saved.
    ///
    /// # Arguments
    ///
    /// * `s` - What [`Writer::stash`] saved.
    ///
    /// # Returns
    ///
    /// The value encoded since, its last bit least significant.
    ///
    /// # Errors
    ///
    /// `NoSpace` if the buffer can't hold the bits restored.
    pub fn unstash(&mut self, s: Stash) -> Result<u64> {
        let v = self.peek(s.at, s.bits);
        self.pos = s.at;
        self.put(s.bits, s.saved)?;
        self.len = self.len.min(s.len);
        self.buf.fit(self.len);
        self.pos = s.pos;
        Ok(v)
    }

    /// Reads bits already written, without moving.
    ///
    /// # Arguments
    ///
    /// * `pos`  - Where the bits start, in bits.
    /// * `bits` - How many bits, at most 64.
    ///
    /// # Returns
    ///
    /// The bits, the last least significant; those past the packet's end
    /// read as zero.
    fn peek(&self, pos: usize, bits: u32) -> u64 {
        let data = &self.buf[..self.len];
        (pos..pos + bits as usize).fold(0, |v, p| {
            let b = data.get(p / 8).map_or(0, |b| (b >> (7 - p % 8)) & 1);
            (v << 1) | u64::from(b)
        })
    }
}
