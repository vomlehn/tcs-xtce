//! Runtime for packet codecs generated from a mission's XTCE document.
//!
//! `tcs-xtce` (`python/tcs_xtce/compiler`) turns the containers and
//! meta-commands of a mission database into Rust structs that implement
//! [`Packet`].  The
//! generated code reads packets with a [`BitReader`] and writes them with a
//! [`BitWriter`] into a managed [`Buffer`]; this module provides those and
//! the integer, float, string and calibration helpers they call.
//!
//! A [`Codec`] owns one input and one output buffer, preallocated for the
//! largest packet it will see and reused for every packet until the codec is
//! dropped.  A [`Batch`] carries several packets in one buffer, after their
//! length, so a receiver gets them all in two reads.
//!
//! Code generated with `--dynamic-allocations false` uses the
//! fixed-capacity types of [`crate::fixed`] for arrays, strings and binary
//! fields, and the `fixed_*` readers here, so it never allocates.  Encode it
//! with a `Codec` made by [`Codec::for_packet`], whose output buffer never
//! grows, and decode it from a slice with [`Packet::decode`].

use crate::buffer::Buffer;
pub use crate::fixed::{CapacityError, FixedBytes, FixedString, FixedVec};
use crate::value::write_double;
use std::fmt;
use std::io::{self, Read, Write};

/// Why a packet could not be decoded or encoded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PacketError {
    /// The packet ends before `field` does.
    Truncated { field: &'static str },
    /// A field position falls before the start of the packet.
    BadPosition { field: &'static str },
    /// No container or meta-command in the inheritance tree matches.
    NoMatch { container: &'static str },
    /// The packet does not satisfy a restriction criterion or argument
    /// assignment of the container being decoded or encoded.
    Mismatch {
        container: &'static str,
        criterion: &'static str,
    },
    /// A value is outside its type's valid range or does not fit its
    /// encoding.
    OutOfRange { field: &'static str },
    /// A string is not valid UTF-8 or contains its termination character.
    InvalidString { field: &'static str },
    /// A string or binary value is longer than its encoding allows.
    TooLong { field: &'static str },
    /// The value is outside the range covered by its spline calibrator.
    Calibration { field: &'static str },
    /// The field's calibrator cannot be inverted, so it cannot be encoded.
    NotInvertible { field: &'static str },
    /// An optional field is `None` although its include condition holds.
    Missing { field: &'static str },
    /// The size or count that another field gives `field` is not a whole
    /// number in range, or `field` does not have that size or count.
    BadSize { field: &'static str },
    /// The packet length field `field` does not match the packet's length.
    BadLength { field: &'static str },
    /// The bits of `field` are not a value of its encoding (a BCD digit
    /// above 9, or a DEC reserved operand).
    InvalidValue { field: &'static str },
    /// The checksum field `field` does not match the data it checks.
    BadChecksum { field: &'static str },
    /// No function is registered for the custom algorithm `name`.
    NoAlgorithm { name: &'static str },
    /// `field` has no value to pack: the run-time codec's store holds
    /// none, and it has no include condition (see `Missing`).
    Unset { field: &'static str },
    /// Bits that no entry occupies, before `field` or at the end of the
    /// packet, aren't zero, with `--resolve-open unused-bits:check`.
    Unused { field: &'static str },
}

impl PacketError {
    /// The name of every kind of error, as [`PacketError::kind`] gives
    /// them.
    pub const KINDS: [&'static str; 17] = [
        "Truncated",
        "BadPosition",
        "NoMatch",
        "Mismatch",
        "OutOfRange",
        "InvalidString",
        "TooLong",
        "Calibration",
        "NotInvertible",
        "Missing",
        "BadSize",
        "BadLength",
        "InvalidValue",
        "BadChecksum",
        "NoAlgorithm",
        "Unused",
        "Unset",
    ];

    /// Gives the error's name, identical in the Rust, C++ and Python
    /// runtimes.
    ///
    /// # Returns
    ///
    /// The variant's name, such as `"Truncated"`.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Truncated { .. } => "Truncated",
            Self::BadPosition { .. } => "BadPosition",
            Self::NoMatch { .. } => "NoMatch",
            Self::Mismatch { .. } => "Mismatch",
            Self::OutOfRange { .. } => "OutOfRange",
            Self::InvalidString { .. } => "InvalidString",
            Self::TooLong { .. } => "TooLong",
            Self::Calibration { .. } => "Calibration",
            Self::NotInvertible { .. } => "NotInvertible",
            Self::Missing { .. } => "Missing",
            Self::BadSize { .. } => "BadSize",
            Self::BadLength { .. } => "BadLength",
            Self::InvalidValue { .. } => "InvalidValue",
            Self::BadChecksum { .. } => "BadChecksum",
            Self::NoAlgorithm { .. } => "NoAlgorithm",
            Self::Unused { .. } => "Unused",
            Self::Unset { .. } => "Unset",
        }
    }
}

impl PacketError {
    /// Gives the names the error's message holds, in the order it holds
    /// them.
    ///
    /// # Returns
    ///
    /// The field, container or algorithm the error is about, and the
    /// criterion of a `Mismatch` (empty for every other error).
    pub fn names(&self) -> (&'static str, &'static str) {
        match *self {
            Self::Mismatch {
                container,
                criterion,
            } => (container, criterion),
            Self::NoMatch { container: n }
            | Self::NoAlgorithm { name: n }
            | Self::Truncated { field: n }
            | Self::BadPosition { field: n }
            | Self::OutOfRange { field: n }
            | Self::InvalidString { field: n }
            | Self::TooLong { field: n }
            | Self::Calibration { field: n }
            | Self::NotInvertible { field: n }
            | Self::Missing { field: n }
            | Self::BadSize { field: n }
            | Self::BadLength { field: n }
            | Self::InvalidValue { field: n }
            | Self::BadChecksum { field: n }
            | Self::Unset { field: n }
            | Self::Unused { field: n } => (n, ""),
        }
    }
}

/// Writes the message of an error of a kind, about names known only at
/// run time: [`PacketError`]'s own message, for runtimes, such as
/// Python's, whose names aren't `'static`.
///
/// # Arguments
///
/// * `kind`   - The error's name, as [`PacketError::kind`] gives it.
/// * `first`  - The field, container or algorithm it is about.
/// * `second` - The criterion of a `Mismatch`; ignored by the others.
/// * `f`      - Where the message is written.
///
/// # Returns
///
/// `None` if no error has that name, else whether writing succeeded.
pub fn write_error_message<W: fmt::Write + ?Sized>(
    kind: &str,
    first: &str,
    second: &str,
    f: &mut W,
) -> Option<fmt::Result> {
    let n = first;
    Some(match kind {
        "Truncated" => write!(f, "packet too short for {n}"),
        "BadPosition" => write!(f, "{n} is placed before the packet start"),
        "NoMatch" => write!(f, "no container derived from {n} matches"),
        "Mismatch" => write!(f, "{n} requires {second}"),
        "OutOfRange" => {
            write!(f, "value of {n} is outside its valid range or encoding")
        }
        "InvalidString" => write!(f, "invalid string in {n}"),
        "TooLong" => write!(f, "{n} is too long for its encoding"),
        "Calibration" => write!(f, "{n} is outside its calibration range"),
        "NotInvertible" => {
            write!(f, "the calibrator of {n} cannot be inverted for encoding")
        }
        "Missing" => write!(
            f,
            "{n} has no value, but its include condition requires one"
        ),
        "BadSize" => write!(f, "invalid size or count for {n}"),
        "BadLength" => {
            write!(f, "{n} does not match the length of the packet")
        }
        "InvalidValue" => {
            write!(f, "the bits of {n} are not a value of its encoding")
        }
        "BadChecksum" => write!(f, "{n} does not match the data it checks"),
        "Unset" => write!(f, "{n} has no value: set it before packing"),
        "Unused" => {
            write!(f, "bits that no entry occupies, at {n}, aren't zero")
        }
        "NoAlgorithm" => {
            write!(f, "no function is registered for the custom algorithm {n}")
        }
        _ => return None,
    })
}

impl fmt::Display for PacketError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (first, second) = self.names();
        write_error_message(self.kind(), first, second, f).unwrap_or(Ok(()))
    }
}

impl std::error::Error for PacketError {}

pub type Result<T> = std::result::Result<T, PacketError>;

/// A packet type generated from a sequence container or meta-command.
pub trait Packet: Sized {
    /// Qualified XTCE name of the container or meta-command.
    const NAME: &'static str;
    /// Upper bound on the encoded size, used to preallocate buffers.
    const MAX_BYTES: usize;

    /// Decodes a packet that starts at the first byte of `data`.  Bytes after
    /// the packet are ignored.
    fn decode(data: &[u8]) -> Result<Self> {
        Self::decode_prefix(data).map(|(p, _)| p)
    }

    /// Decodes a packet that starts at the first byte of `data`.
    ///
    /// # Arguments
    ///
    /// * `data` - The packet, possibly followed by other bytes.
    ///
    /// # Returns
    ///
    /// The packet and the number of bytes it takes.
    ///
    /// # Errors
    ///
    /// The [`PacketError`] that stopped decoding.
    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)>;

    /// Writes the packet with `w`.
    ///
    /// # Arguments
    ///
    /// * `w` - The writer, positioned at the start of the packet.
    ///
    /// # Errors
    ///
    /// The [`PacketError`] that stopped encoding.
    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()>;

    /// Replaces the contents of `buf` with the encoded packet.
    fn encode(&self, buf: &mut Buffer) -> Result<()> {
        let mut w = BitWriter::new(buf);
        self.encode_into(&mut w)
    }

    /// Encodes into a new vector.
    fn to_bytes(&self) -> Result<Vec<u8>> {
        let mut buf = Buffer::with_capacity(Self::MAX_BYTES);
        self.encode(&mut buf)?;
        Ok(buf.as_bytes().to_vec())
    }
}

/// Owns the managed input and output buffers for one kind of packet.
#[derive(Debug, Clone)]
pub struct Codec {
    input: Buffer,
    output: Buffer,
}

impl Codec {
    /// Creates a codec with both buffers preallocated.
    ///
    /// # Arguments
    ///
    /// * `capacity` - The bytes to preallocate for each buffer.
    ///
    /// # Returns
    ///
    /// The codec, with both buffers empty.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            input: Buffer::with_capacity(capacity),
            output: Buffer::with_capacity(capacity),
        }
    }

    /// Creates a codec whose buffers already fit the largest `P`.
    pub fn for_packet<P: Packet>() -> Self {
        Self::with_capacity(P::MAX_BYTES)
    }

    /// Copies `bytes` into the input buffer.
    pub fn load(&mut self, bytes: &[u8]) {
        self.input.load(bytes);
    }

    /// Fills the input buffer from `reader` until end of file.
    pub fn read_from<R: Read>(&mut self, reader: R) -> std::io::Result<usize> {
        self.input.load_from(reader)
    }

    /// The contents of the input buffer.
    pub fn input(&self) -> &[u8] {
        self.input.as_bytes()
    }

    /// Decodes the packet in the input buffer.
    pub fn decode<P: Packet>(&self) -> Result<P> {
        P::decode(self.input.as_bytes())
    }

    /// Encodes `packet` into the output buffer and returns a view of it.
    pub fn encode<P: Packet>(&mut self, packet: &P) -> Result<&[u8]> {
        packet.encode(&mut self.output)?;
        Ok(self.output.as_bytes())
    }

    pub fn input_capacity(&self) -> usize {
        self.input.capacity()
    }

    pub fn output_capacity(&self) -> usize {
        self.output.capacity()
    }
}

/// The bytes of the length that starts a [`Batch`].
pub const BATCH_LENGTH_BYTES: usize = 4;

/// Several packets in one buffer: the number of bytes that follow, as a
/// 32-bit big-endian integer, then the packets one after another.
///
/// The length is always sent, so a receiver reads it and then the rest of
/// the batch: two reads however many packets there are and however their
/// sizes vary.  The packets carry no tags, so the receiver decodes them in
/// the order the sender added them, with [`Batch::next`].  A packet with a
/// value that takes the rest of the packet, and no packet length field,
/// takes the rest of the batch, so it must come last.
///
/// The capacity bounds the bytes after the length on both sides: adding a
/// packet that would pass it fails with `TooLong`, and receiving a longer
/// batch fails with `InvalidData`, before the batch is read.
#[derive(Debug, Clone)]
pub struct Batch {
    buf: Buffer,
    scratch: Buffer,
    capacity: usize,
    pos: usize, // the next packet to decode, in bytes from the start
}

impl Batch {
    /// Creates an empty batch, preallocated.
    ///
    /// # Arguments
    ///
    /// * `capacity` - The most bytes of packets it holds: at most
    ///                `u32::MAX`, which the batch's length can say.
    ///
    /// # Returns
    ///
    /// The batch, holding only its zero length.
    ///
    /// # Panics
    ///
    /// If `capacity` is more than `u32::MAX`, as `Vec::with_capacity` panics
    /// on a capacity it cannot hold.
    pub fn with_capacity(capacity: usize) -> Self {
        assert!(
            capacity <= u32::MAX as usize,
            "a batch's capacity is at most {} bytes, not {capacity}",
            u32::MAX
        );
        let mut b = Self {
            buf: Buffer::with_capacity(BATCH_LENGTH_BYTES + capacity),
            scratch: Buffer::new(),
            capacity,
            pos: BATCH_LENGTH_BYTES,
        };
        b.clear();
        b
    }

    /// Removes every packet, keeping the allocation.
    pub fn clear(&mut self) {
        self.buf.load(&[0; BATCH_LENGTH_BYTES]);
        self.pos = BATCH_LENGTH_BYTES;
    }

    /// The most bytes of packets the batch holds.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Encodes a packet after the packets already in the batch and updates
    /// the batch's length.
    ///
    /// # Arguments
    ///
    /// * `packet` - The packet to add.
    ///
    /// # Errors
    ///
    /// The packet's encoding error, or `TooLong` if the batch would pass
    /// its capacity.  On error the batch is left as it was.
    pub fn push<P: Packet>(&mut self, packet: &P) -> Result<()> {
        packet.encode(&mut self.scratch)?;
        append_packet(
            &mut self.buf,
            self.capacity,
            self.scratch.as_bytes(),
            P::NAME,
        )
    }

    /// Adds an encoded packet after the packets already in the batch and
    /// updates the batch's length: [`Batch::push`] once the packet is
    /// encoded, for packets that are not Rust's own, such as Python's.
    ///
    /// # Arguments
    ///
    /// * `packet` - The packet's bytes.
    /// * `name`   - The packet's name, for errors.
    ///
    /// # Errors
    ///
    /// `TooLong` if the batch would pass its capacity, leaving it as it
    /// was.
    pub fn push_bytes(
        &mut self,
        packet: &[u8],
        name: &'static str,
    ) -> Result<()> {
        append_packet(&mut self.buf, self.capacity, packet, name)
    }

    /// The number of bytes of packets, after the length.
    pub fn len(&self) -> usize {
        self.buf.len() - BATCH_LENGTH_BYTES
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The whole batch, length first, as it is sent.
    pub fn as_bytes(&self) -> &[u8] {
        self.buf.as_bytes()
    }

    /// The packets, after the length.
    pub fn packets(&self) -> &[u8] {
        &self.buf.as_bytes()[BATCH_LENGTH_BYTES..]
    }

    /// Sends the batch with one write.
    pub fn write_to<W: Write>(&self, mut writer: W) -> io::Result<()> {
        writer.write_all(self.as_bytes())
    }

    /// Replaces the batch with one read from a reader: its length, then
    /// that many bytes.  Decoding starts again at the first packet.
    ///
    /// # Arguments
    ///
    /// * `reader` - Where the batch comes from.
    ///
    /// # Errors
    ///
    /// `InvalidData` if the length is above the capacity, `UnexpectedEof`
    /// (leaving the batch empty) if the batch ends early, or any other
    /// error from `reader`.
    pub fn read_from<R: Read>(&mut self, mut reader: R) -> io::Result<()> {
        let mut head = [0; BATCH_LENGTH_BYTES];
        reader.read_exact(&mut head)?;
        let len = self.check_length(head)?;
        self.buf.load(&head);
        self.buf.resize(BATCH_LENGTH_BYTES + len);
        self.pos = BATCH_LENGTH_BYTES;
        let r = reader
            .read_exact(&mut self.buf.as_mut_bytes()[BATCH_LENGTH_BYTES..]);
        if r.is_err() {
            self.clear();
        }
        r
    }

    /// Replaces the batch with a whole batch received at once (a datagram,
    /// say).  Decoding starts again at the first packet.
    ///
    /// # Arguments
    ///
    /// * `bytes` - The batch, length first.
    ///
    /// # Errors
    ///
    /// `InvalidData` unless the length is the number of bytes after it and
    /// at most the capacity.
    pub fn load(&mut self, bytes: &[u8]) -> io::Result<()> {
        let Some(head) = bytes.first_chunk::<BATCH_LENGTH_BYTES>() else {
            return Err(invalid_batch("a batch is shorter than its length"));
        };
        if self.check_length(*head)? != bytes.len() - BATCH_LENGTH_BYTES {
            return Err(invalid_batch(
                "a batch's length does not match its size",
            ));
        }
        self.buf.load(bytes);
        self.pos = BATCH_LENGTH_BYTES;
        Ok(())
    }

    /// Checks the length that starts a batch against the capacity.
    ///
    /// # Arguments
    ///
    /// * `head` - The length's bytes, big endian.
    ///
    /// # Returns
    ///
    /// The length.
    ///
    /// # Errors
    ///
    /// `InvalidData` if the length is above the capacity.
    fn check_length(
        &self,
        head: [u8; BATCH_LENGTH_BYTES],
    ) -> io::Result<usize> {
        let len = u32::from_be_bytes(head) as usize;
        if len > self.capacity {
            return Err(invalid_batch("a batch is longer than its capacity"));
        }
        Ok(len)
    }

    /// Decodes the next packet, which must be a `P`.
    pub fn next<P: Packet>(&mut self) -> Result<P> {
        self.next_with(P::decode_prefix)
    }

    /// Decodes the next packet with a decoder of its own: [`Batch::next`]
    /// for packets that are not Rust's own, such as Python's.
    ///
    /// # Arguments
    ///
    /// * `decode` - Decodes a packet that starts at the first of the bytes
    ///              it is given, giving the packet and the bytes it takes.
    ///
    /// # Returns
    ///
    /// The packet.
    ///
    /// # Errors
    ///
    /// Whatever `decode` gives; the batch is left where it was.
    pub fn next_with<T, E>(
        &mut self,
        decode: impl FnOnce(&[u8]) -> std::result::Result<(T, usize), E>,
    ) -> std::result::Result<T, E> {
        let (p, used) = decode(&self.buf.as_bytes()[self.pos..])?;
        self.pos = (self.pos + used).min(self.buf.len());
        Ok(p)
    }

    /// The bytes of packets not yet decoded.
    pub fn remaining(&self) -> usize {
        self.buf.len() - self.pos
    }

    /// Checks that every packet in the batch has been decoded.
    ///
    /// # Errors
    ///
    /// `BadLength` if bytes are left over.
    pub fn finish(&self) -> Result<()> {
        if self.remaining() != 0 {
            return Err(PacketError::BadLength { field: "batch" });
        }
        Ok(())
    }
}

/// Adds an encoded packet to the end of a batch's buffer and updates the
/// batch's length.
///
/// # Arguments
///
/// * `buf`      - The batch's buffer, its length first.
/// * `capacity` - The most bytes of packets the batch holds.
/// * `packet`   - The packet's bytes.
/// * `name`     - The packet's name, for errors.
///
/// # Errors
///
/// `TooLong` if the batch would pass its capacity, leaving it as it was.
fn append_packet(
    buf: &mut Buffer,
    capacity: usize,
    packet: &[u8],
    name: &'static str,
) -> Result<()> {
    let len = buf.len() - BATCH_LENGTH_BYTES + packet.len();
    if len > capacity {
        return Err(PacketError::TooLong { field: name });
    }
    buf.extend_from_slice(packet);
    buf.as_mut_bytes()[..BATCH_LENGTH_BYTES]
        .copy_from_slice(&(len as u32).to_be_bytes());
    Ok(())
}

fn invalid_batch(why: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, why)
}

/// Makes a mask of the low bits of a 64-bit word.
///
/// # Arguments
///
/// * `bits` - How many low bits to set; 64 or more sets them all.
///
/// # Returns
///
/// The mask.
fn mask(bits: u32) -> u64 {
    if bits >= 64 {
        u64::MAX
    } else {
        (1u64 << bits) - 1
    }
}

/// Adds a signed offset to a position in bits.
///
/// # Arguments
///
/// * `base`   - The position the offset is from, in bits.
/// * `offset` - The offset in bits, negative to move back.
/// * `field`  - The field's name, for errors.
///
/// # Returns
///
/// The new position.
///
/// # Errors
///
/// `BadPosition` if it is before the packet start.
fn position(base: usize, offset: i64, field: &'static str) -> Result<usize> {
    let p = base as i64 + offset;
    if p < 0 {
        Err(PacketError::BadPosition { field })
    } else {
        Ok(p as usize)
    }
}

/// Reads big-endian bit fields from a byte slice.
#[derive(Debug, Clone)]
pub struct BitReader<'a> {
    data: &'a [u8],
    pos: usize,
    end: usize,         // the furthest bit read
    lsb: bool, // strings and binary data are least significant bit first
    check_unused: bool, // bits no entry occupies must be zero
    // The bits of the packet a read that ran past its end wanted, for
    // BitReader::wanted.
    wanted: std::cell::Cell<usize>,
}

/// Where a [`BitReader`] is in its packet and how it reads, apart from
/// the packet's bytes: what [`BitReader::state`] gives and
/// [`BitReader::resume`] takes, so that a reader whose bytes are kept
/// elsewhere, such as Python's, can be made again for each call.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReaderState {
    /// The position, in bits from the packet's start.
    pub pos: usize,
    /// The furthest bit read.
    pub end: usize,
    /// Whether strings and binary data are least significant bit first.
    pub lsb: bool,
    /// Whether bits no entry occupies must be zero.
    pub check_unused: bool,
    /// The bits of the packet a read that ran past its end wanted.
    pub wanted: usize,
}

impl<'a> BitReader<'a> {
    /// Makes a reader again where another left off.
    ///
    /// # Arguments
    ///
    /// * `data`  - The packet's bytes, as [`BitReader::data`] gave them.
    /// * `state` - Where the reader was, as [`BitReader::state`] gave it.
    ///
    /// # Returns
    ///
    /// The reader.
    pub fn resume(data: &'a [u8], state: ReaderState) -> Self {
        Self {
            data,
            pos: state.pos,
            end: state.end,
            lsb: state.lsb,
            check_unused: state.check_unused,
            wanted: std::cell::Cell::new(state.wanted),
        }
    }

    /// Gives where the reader is, for [`BitReader::resume`].
    ///
    /// # Returns
    ///
    /// The state.
    pub fn state(&self) -> ReaderState {
        ReaderState {
            pos: self.pos,
            end: self.end,
            lsb: self.lsb,
            check_unused: self.check_unused,
            wanted: self.wanted.get(),
        }
    }

    /// Gives the packet's bytes: all those the reader was given, until a
    /// packet length field ends the packet sooner ([`BitReader::limit`]).
    ///
    /// # Returns
    ///
    /// The bytes.
    pub fn data(&self) -> &'a [u8] {
        self.data
    }

    /// Creates a reader at the start of a packet.
    ///
    /// # Arguments
    ///
    /// * `data` - The packet's bytes.
    ///
    /// # Returns
    ///
    /// The reader, positioned at bit 0, most significant bit first.
    pub fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            pos: 0,
            end: 0,
            lsb: false,
            check_unused: false,
            wanted: std::cell::Cell::new(0),
        }
    }

    /// Gives how many bytes the packet needed when a read ran past its
    /// end (failing with `Truncated`): at least that many, as later reads
    /// may need more.
    ///
    /// # Returns
    ///
    /// The bytes, or 0 if no read ran past the end.
    pub fn wanted(&self) -> usize {
        self.wanted.get().div_ceil(8)
    }

    /// Notes that a read wanted the packet to have a number of bits.
    ///
    /// # Arguments
    ///
    /// * `bits` - The bits, from the packet's start.
    fn want(&self, bits: usize) {
        self.wanted.set(self.wanted.get().max(bits));
    }

    /// Checks the bits that no entry occupies, for `--resolve-open
    /// unused-bits:check`: padding, gaps that locations leave, and the
    /// bits after the last entry in its byte must be zero.
    ///
    /// # Arguments
    ///
    /// * `check` - Whether to check them.
    pub fn set_check_unused(&mut self, check: bool) {
        self.check_unused = check;
    }

    /// Checks that bits no entry occupies are zero, when asked to.
    ///
    /// # Arguments
    ///
    /// * `from`  - The first of them, in bits.
    /// * `to`    - The bit after the last of them.
    /// * `field` - What they are before, for errors.
    ///
    /// # Errors
    ///
    /// `Unused` if one is not zero.
    fn unused(
        &self,
        from: usize,
        to: usize,
        field: &'static str,
    ) -> Result<()> {
        if !self.check_unused {
            return Ok(());
        }
        for k in from..to.min(self.data.len() * 8) {
            if (self.data[k / 8] >> (7 - k % 8)) & 1 != 0 {
                return Err(PacketError::Unused { field });
            }
        }
        Ok(())
    }

    /// The bytes of the packet read so far, as [`BitReader::used`] gives,
    /// after checking, when asked to, that the bits after the last entry
    /// in its byte are zero.
    ///
    /// # Arguments
    ///
    /// * `field` - The packet's name, for errors.
    ///
    /// # Returns
    ///
    /// The bytes.
    ///
    /// # Errors
    ///
    /// `Unused` if one of those bits is not zero.
    pub fn used_checked(&self, field: &'static str) -> Result<usize> {
        self.unused(self.end, self.end.div_ceil(8) * 8, field)?;
        Ok(self.used())
    }

    /// Current position in bits from the start of the packet.
    pub fn position(&self) -> usize {
        self.pos
    }

    /// The bytes of the packet read so far, up to the furthest bit read.
    pub fn used(&self) -> usize {
        self.end.div_ceil(8)
    }

    /// Moves to `offset` bits from `start`.  Bits skipped over count as
    /// part of the packet, as the writer fills them.
    ///
    /// # Arguments
    ///
    /// * `start`  - The position the offset is from, in bits.
    /// * `offset` - The offset in bits, negative to move back.
    /// * `field`  - The entry's name, for errors.
    ///
    /// # Errors
    ///
    /// `BadPosition` if the new position is before the packet start, and
    /// `Unused` if bits skipped over aren't zero when
    /// [`BitReader::set_check_unused`] asks.
    pub fn seek(
        &mut self,
        start: usize,
        offset: i64,
        field: &'static str,
    ) -> Result<()> {
        let p = position(start, offset, field)?;
        self.unused(self.end.max(self.pos), p, field)?;
        self.pos = p;
        self.end = self.end.max(self.pos);
        Ok(())
    }

    /// Moves to `offset` bits from `start`, as [`BitReader::seek`], but not
    /// back past the current position: for an entry located from the end
    /// of a container whose size another value gives, which must not
    /// overlap the entries before it.
    ///
    /// # Arguments
    ///
    /// * `start`  - The position the offset is from, in bits.
    /// * `offset` - The offset in bits, negative to move back.
    /// * `field`  - The entry's name, for errors.
    ///
    /// # Errors
    ///
    /// `BadPosition` if the new position is before the packet start or the
    /// current position.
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
        self.unused(self.end.max(self.pos), p, field)?;
        self.pos = p;
        self.end = self.end.max(p);
        Ok(())
    }

    /// Moves to a position before the end of the packet, which must not be
    /// before the current position.
    ///
    /// # Arguments
    ///
    /// * `back`  - How many bits before the end of the packet.
    /// * `field` - The entry's name, for errors.
    ///
    /// # Errors
    ///
    /// `BadPosition` if the position is before the packet start or the
    /// current position.
    pub fn seek_end(&mut self, back: usize, field: &'static str) -> Result<()> {
        match (self.data.len() * 8).checked_sub(back) {
            Some(p) if p >= self.pos => {
                self.unused(self.end.max(self.pos), p, field)?;
                self.pos = p;
                self.end = self.end.max(p);
                Ok(())
            }
            _ => Err(PacketError::BadPosition { field }),
        }
    }

    /// Moves `offset` bits from the current position.
    ///
    /// # Arguments
    ///
    /// * `offset` - The bits to move, negative to move back.
    /// * `field`  - The entry's name, for errors.
    ///
    /// # Errors
    ///
    /// `BadPosition` if the new position is before the packet start.
    pub fn skip(&mut self, offset: i64, field: &'static str) -> Result<()> {
        self.seek(self.pos, offset, field)
    }

    /// Checks that the packet has enough bits left after the position.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The bits about to be read.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first.
    fn need(&self, bits: usize, field: &'static str) -> Result<()> {
        // Even no bits are past the end once the position is, as the C
        // runtime has it.
        if self.pos > self.data.len() * 8
            || bits > self.data.len() * 8 - self.pos
        {
            self.want(self.pos.saturating_add(bits));
            Err(PacketError::Truncated { field })
        } else {
            Ok(())
        }
    }

    /// Reads an unsigned big-endian field of up to 64 bits.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits, 1 to 64.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The field's value.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first.
    pub fn uint(&mut self, bits: u32, field: &'static str) -> Result<u64> {
        self.need(bits as usize, field)?;
        let mut v = 0u64;
        let mut left = bits;
        while left > 0 {
            let byte = self.data[self.pos / 8];
            let avail = 8 - (self.pos % 8) as u32;
            let take = avail.min(left);
            let chunk = (byte >> (avail - take)) as u64 & mask(take);
            v = (v << take) | chunk;
            self.pos += take as usize;
            left -= take;
        }
        self.end = self.end.max(self.pos);
        Ok(v)
    }

    /// Reads a little-endian field as Yamcs lays one out, for
    /// `--resolve-open little-endian:yamcs`: bit `i` of the value is bit
    /// `p + i` of the packet counted from the least significant end of
    /// each byte, as C bit fields are on a little-endian machine.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits, 1 to 64.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The field's value.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first.
    pub fn uint_yamcs(
        &mut self,
        bits: u32,
        field: &'static str,
    ) -> Result<u64> {
        self.need(bits as usize, field)?;
        let mut v = 0u64;
        for i in 0..bits as usize {
            let k = self.pos + i;
            v |= u64::from((self.data[k / 8] >> (k % 8)) & 1) << i;
        }
        self.pos += bits as usize;
        self.end = self.end.max(self.pos);
        Ok(v)
    }

    /// Reads a little-endian field as space_packet_parser reads one, for
    /// `--resolve-open little-endian:spp`: the field as a big-endian bit
    /// string, then its bytes, padded to whole bytes, reversed.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits, 1 to 64.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The field's value, which may need more than `bits` bits.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first.
    pub fn uint_spp(&mut self, bits: u32, field: &'static str) -> Result<u64> {
        Ok(swap_bytes_padded(self.uint(bits, field)?, bits))
    }

    /// Reads an unsigned field, little endian when `le` (whole bytes only).
    pub fn uint_order(
        &mut self,
        bits: u32,
        le: bool,
        field: &'static str,
    ) -> Result<u64> {
        let v = self.uint(bits, field)?;
        Ok(if le { swap_bytes(v, bits) } else { v })
    }

    /// Reads an unsigned field of up to 128 bits in any bit and byte order.
    ///
    /// The field's bits are taken in groups of 8 (the last may be shorter),
    /// numbered as CCSDS numbers them: from the most significant bit of each
    /// byte, the first bit sent first.  Within a group, `lsb` false makes the
    /// group's first bit its most significant, and `lsb` true its least
    /// significant.  `order` combines the groups.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits, 1 to 128.
    /// * `lsb`   - Whether each group's first bit is its least
    ///             significant.
    /// * `order` - The order in which the groups combine.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The field's value.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first.
    pub fn uint_bits(
        &mut self,
        bits: u32,
        lsb: bool,
        order: ByteOrder,
        field: &'static str,
    ) -> Result<u128> {
        self.need(bits as usize, field)?;
        let mut groups = [(0u8, 0u32); 16];
        let mut q = self.pos;
        let mut left = bits;
        let mut k = 0;
        while left > 0 {
            let n = left.min(8);
            let mut g = 0u8;
            for i in 0..n as usize {
                let byte = self.data[(q + i) / 8];
                if lsb {
                    g |= ((byte >> (7 - (q + i) % 8)) & 1) << i;
                } else {
                    g = (g << 1) | ((byte >> (7 - (q + i) % 8)) & 1);
                }
            }
            groups[k] = (g, n);
            k += 1;
            q += n as usize;
            left -= n;
        }
        self.pos = q;
        self.end = self.end.max(q);
        Ok(combine(&groups[..k], order))
    }

    /// Reads an unsigned field as wide as `N` bytes hold, in the bit and
    /// byte order that [`BitReader::uint_bits`] reads.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits, at most `8 * N`.
    /// * `lsb`   - Whether each group's first bit is its least
    ///             significant.
    /// * `order` - The order in which the 8-bit groups combine.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The field's value.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first.
    pub fn wide<const N: usize>(
        &mut self,
        bits: u32,
        lsb: bool,
        order: ByteOrder,
        field: &'static str,
    ) -> Result<Uint<N>> {
        let mut out = [0u8; N];
        self.wide_into(bits, lsb, order, &mut out, field)?;
        Ok(Uint::<N>::from_le_bytes(out))
    }

    /// Reads an unsigned field of any size into little-endian bytes, as
    /// [`BitReader::wide`] reads one into an integer.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits, at most `8 * out.len()`.
    /// * `lsb`   - Whether each group's first bit is its least
    ///             significant.
    /// * `order` - The order in which the 8-bit groups combine.
    /// * `out`   - Gets the value, least significant byte first; it must
    ///             be zero.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first.
    pub fn wide_into(
        &mut self,
        bits: u32,
        lsb: bool,
        order: ByteOrder,
        out: &mut [u8],
        field: &'static str,
    ) -> Result<()> {
        self.need(bits as usize, field)?;
        let (mut q, mut done, mut j) = (self.pos, 0, 0);
        while done < bits {
            let n = (bits - done).min(8);
            let at = group_shift(bits, done, n, j, order);
            for i in 0..n as usize {
                let bit = (self.data[(q + i) / 8] >> (7 - (q + i) % 8)) & 1;
                // The group's first bit is its least significant when lsb.
                let k = at + if lsb { i as u32 } else { n - 1 - i as u32 };
                out[k as usize / 8] |= bit << (k % 8);
            }
            q += n as usize;
            done += n;
            j += 1;
        }
        self.pos = q;
        self.end = self.end.max(q);
        Ok(())
    }

    /// The end of the packet in bits: the end of the last byte read.
    pub fn packet_end(&self) -> usize {
        self.end.div_ceil(8) * 8
    }

    /// The checksum `spec` of the bits from `start` to `end`.
    pub fn checksum(
        &self,
        spec: &Checksum,
        start: usize,
        end: usize,
        field: &'static str,
    ) -> Result<u64> {
        checksum(spec, self.data, start, end, field)
    }

    /// Skips padding, which must be in the packet.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The padding's size in bits.
    /// * `field` - The padding's name, for errors.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first, and `Unused` if the padding
    /// isn't zero when [`BitReader::set_check_unused`] asks.
    pub fn pad(&mut self, bits: usize, field: &'static str) -> Result<()> {
        self.need(bits, field)?;
        self.unused(self.pos, self.pos + bits, field)?;
        self.pos += bits;
        self.end = self.end.max(self.pos);
        Ok(())
    }

    /// Ends the packet where a packet length field just read says:
    /// `v - adjust` bytes after the field.
    ///
    /// # Arguments
    ///
    /// * `v`      - The length field's value.
    /// * `adjust` - What to subtract from `v` to get the bytes after the
    ///              field.
    /// * `field`  - The length field's name, for errors.
    ///
    /// # Errors
    ///
    /// `BadLength` if `v - adjust` is negative, and `Truncated` if the data
    /// is shorter than the length says.
    pub fn limit(
        &mut self,
        v: u64,
        adjust: i64,
        field: &'static str,
    ) -> Result<()> {
        let after = v as i128 - adjust as i128;
        if after < 0 {
            return Err(PacketError::BadLength { field });
        }
        let total = self.pos.div_ceil(8) as i128 + after;
        if total > self.data.len() as i128 {
            self.want(usize::try_from(total * 8).unwrap_or(usize::MAX));
            return Err(PacketError::Truncated { field });
        }
        self.data = &self.data[..total as usize];
        Ok(())
    }

    /// Gives the next whole bytes without reading them.  They must start
    /// on a byte boundary.
    ///
    /// # Arguments
    ///
    /// * `n`     - How many bytes, or `None` for the rest of the packet.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The bytes.
    ///
    /// # Errors
    ///
    /// `BadPosition` if the position is not on a byte boundary, and
    /// `Truncated` if the packet has fewer than `n` bytes left.
    fn offer(&self, n: Option<usize>, field: &'static str) -> Result<&'a [u8]> {
        if self.pos % 8 != 0 {
            return Err(PacketError::BadPosition { field });
        }
        let start = self.pos / 8;
        let n = n.unwrap_or(self.data.len().saturating_sub(start));
        if start + n > self.data.len() {
            self.want((start + n) * 8);
            return Err(PacketError::Truncated { field });
        }
        let data: &'a [u8] = self.data;
        Ok(&data[start..start + n])
    }

    /// Moves past the bytes a transform took of those `offer` gave.
    ///
    /// # Arguments
    ///
    /// * `k`       - How many bytes the transform took.
    /// * `offered` - How many bytes `offer` gave it.
    /// * `raw`     - The bytes it must take, if the size is known.
    /// * `field`   - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// `BadSize` if `k` is more than `offered` or differs from `raw`.
    fn took(
        &mut self,
        k: usize,
        offered: usize,
        raw: Option<usize>,
        field: &'static str,
    ) -> Result<()> {
        if k > offered || raw.is_some_and(|r| r != k) {
            return Err(PacketError::BadSize { field });
        }
        self.pos += 8 * k;
        self.end = self.end.max(self.pos);
        Ok(())
    }

    /// Reads data that a transform decodes: offers it the next `raw`
    /// bytes, or the rest of the packet when None, and moves past those it
    /// says it takes, which must be all `raw` of them.
    ///
    /// # Arguments
    ///
    /// * `f`     - The transform, or `None` if the document gives only the
    ///             other direction.
    /// * `raw`   - The encoded size in bytes, or `None` for the rest of the
    ///             packet.
    /// * `out`   - Where the transform puts the decoded bytes.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// How many bytes the transform wrote to `out`.
    ///
    /// # Errors
    ///
    /// `NotInvertible` if `f` is `None`, `InvalidValue` if the transform
    /// fails, `TooLong` if it makes more than `out` holds, and the errors
    /// of offering and taking the bytes (`BadPosition`, `Truncated`,
    /// `BadSize`).
    pub fn binary_from(
        &mut self,
        f: Option<BinaryFromFn>,
        raw: Option<usize>,
        out: &mut [u8],
        field: &'static str,
    ) -> Result<usize> {
        let cap = out.len();
        self.binary_from_with(
            f.map(|f| move |d: &[u8]| f(d, out)),
            raw,
            cap,
            field,
        )
    }

    /// Reads data that a transform decodes, as [`BitReader::binary_from`]
    /// does, with a transform that keeps what it makes itself: a closure,
    /// such as one that calls Python.
    ///
    /// # Arguments
    ///
    /// * `f`     - The transform, or `None` if the document gives only the
    ///             other direction: given the bytes offered, it gives how
    ///             many it took and how many it made, or `None` if they
    ///             are invalid.
    /// * `raw`   - The encoded size in bytes, or `None` for the rest of the
    ///             packet.
    /// * `cap`   - The most bytes it may make.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// How many bytes the transform made.
    ///
    /// # Errors
    ///
    /// As [`BitReader::binary_from`].
    pub fn binary_from_with<F>(
        &mut self,
        f: Option<F>,
        raw: Option<usize>,
        cap: usize,
        field: &'static str,
    ) -> Result<usize>
    where
        F: FnOnce(&'a [u8]) -> Option<(usize, usize)>,
    {
        // None when the document gives only the other way.
        let f = f.ok_or(PacketError::NotInvertible { field })?;
        let data = self.offer(raw, field)?;
        let (k, n) = f(data).ok_or(PacketError::InvalidValue { field })?;
        if n > cap {
            return Err(PacketError::TooLong { field });
        }
        self.took(k, data.len(), raw, field)?;
        Ok(n)
    }

    /// Reads a time that a transform decodes, as `binary_from` reads
    /// bytes.
    ///
    /// # Arguments
    ///
    /// * `f`     - The transform, or `None` if the document gives only the
    ///             other direction.
    /// * `raw`   - The encoded size in bytes, or `None` for the rest of the
    ///             packet.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The time in seconds.
    ///
    /// # Errors
    ///
    /// `NotInvertible` if `f` is `None`, `InvalidValue` if the transform
    /// fails, and the errors of offering and taking the bytes
    /// (`BadPosition`, `Truncated`, `BadSize`).
    pub fn time_from(
        &mut self,
        f: Option<TimeFromFn>,
        raw: Option<usize>,
        field: &'static str,
    ) -> Result<f64> {
        self.time_from_with(f, raw, field)
    }

    /// Reads a time that a transform decodes, as [`BitReader::time_from`]
    /// does, with any function or closure as the transform.
    ///
    /// # Arguments
    ///
    /// * `f`     - The transform, or `None` if the document gives only the
    ///             other direction: given the bytes offered, it gives how
    ///             many it took and the time, or `None` if they are
    ///             invalid.
    /// * `raw`   - The encoded size in bytes, or `None` for the rest of the
    ///             packet.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The time in seconds.
    ///
    /// # Errors
    ///
    /// As [`BitReader::time_from`].
    pub fn time_from_with<F>(
        &mut self,
        f: Option<F>,
        raw: Option<usize>,
        field: &'static str,
    ) -> Result<f64>
    where
        F: FnOnce(&'a [u8]) -> Option<(usize, f64)>,
    {
        let f = f.ok_or(PacketError::NotInvertible { field })?;
        let data = self.offer(raw, field)?;
        let (k, s) = f(data).ok_or(PacketError::InvalidValue { field })?;
        self.took(k, data.len(), raw, field)?;
        Ok(s)
    }

    /// Finds where the container that a length field just read measures
    /// ends: `v - adjust` bytes after the field.
    ///
    /// # Arguments
    ///
    /// * `v`      - The length field's value.
    /// * `adjust` - What to subtract from `v` to get the bytes after the
    ///              field.
    /// * `field`  - The length field's name, for errors.
    ///
    /// # Returns
    ///
    /// The container's end, in bytes from the packet's start.
    ///
    /// # Errors
    ///
    /// `BadLength` if `v - adjust` is negative.
    pub fn span_end(
        &self,
        v: u64,
        adjust: i64,
        field: &'static str,
    ) -> Result<i128> {
        let after = v as i128 - adjust as i128;
        if after < 0 {
            return Err(PacketError::BadLength { field });
        }
        Ok(self.pos.div_ceil(8) as i128 + after)
    }

    /// Checks that the container a length field measures ends here.
    ///
    /// # Arguments
    ///
    /// * `end`   - Where the container must end, in bytes from the
    ///             packet's start, as `span_end` gave it.
    /// * `field` - The length field's name, for errors.
    ///
    /// # Errors
    ///
    /// `BadLength` unless the current position, rounded up to a byte, is
    /// `end`.
    pub fn check_span(&self, end: i128, field: &'static str) -> Result<()> {
        if self.pos.div_ceil(8) as i128 != end {
            return Err(PacketError::BadLength { field });
        }
        Ok(())
    }

    /// Checks that the packet's entries reach the end that the packet
    /// length field gave.
    ///
    /// # Arguments
    ///
    /// * `field` - The packet length field's name, for errors.
    ///
    /// # Errors
    ///
    /// `BadLength` unless the furthest bit read ends in the packet's last
    /// byte.
    pub fn finish(&self, field: &'static str) -> Result<()> {
        if self.end.div_ceil(8) != self.data.len() {
            return Err(PacketError::BadLength { field });
        }
        Ok(())
    }

    /// Counts the bytes from the current position to `tail` bits before
    /// the end of the packet, for a field that takes the rest of it but the
    /// `tail` bits of the entries after it.
    ///
    /// # Arguments
    ///
    /// * `max`   - The most bytes the field holds.
    /// * `tail`  - The bits of the entries after the field.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The field's size in bytes.
    ///
    /// # Errors
    ///
    /// `BadSize` unless the bits are whole bytes, at most `max` of them.
    pub fn rest_bytes(
        &self,
        max: usize,
        tail: usize,
        field: &'static str,
    ) -> Result<usize> {
        let bits = (self.data.len() * 8).saturating_sub(self.pos + tail);
        if bits % 8 != 0 || bits / 8 > max {
            return Err(PacketError::BadSize { field });
        }
        Ok(bits / 8)
    }

    /// Gives the size of the CCSDS packet that starts here, from its
    /// packet length field, for an embedded packet (Yamcs:EmbeddedTc),
    /// without moving.
    ///
    /// # Arguments
    ///
    /// * `max`   - The most bytes the embedded packet may take.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The embedded packet's size in bytes.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends before the length field, and
    /// `TooLong` if the size is more than `max` bytes.
    pub fn embedded_bytes(
        &self,
        max: usize,
        field: &'static str,
    ) -> Result<usize> {
        let mut p = self.clone();
        p.pad(32, field)?;
        let n = p.uint(16, field)? as usize + 7;
        if n > max {
            return Err(PacketError::TooLong { field });
        }
        Ok(n)
    }

    /// Reads whole bytes, which need not be byte aligned.
    ///
    /// # Arguments
    ///
    /// * `n`     - How many bytes.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The bytes, in a new vector.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first.
    pub fn bytes(&mut self, n: usize, field: &'static str) -> Result<Vec<u8>> {
        let mut out = Vec::new();
        self.bytes_into(n, &mut out, field)?;
        Ok(out)
    }

    /// Reads whole bytes, which need not be byte aligned, into a
    /// fixed-capacity vector.
    ///
    /// # Arguments
    ///
    /// * `n`     - How many bytes.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The bytes.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first, and `TooLong` if the bytes do
    /// not fit in `N`.
    pub fn fixed_bytes<const N: usize>(
        &mut self,
        n: usize,
        field: &'static str,
    ) -> Result<FixedBytes<N>> {
        let mut out = FixedBytes::new();
        self.bytes_into(n, &mut out, field)?;
        Ok(out)
    }

    /// Reads the bytes of strings and binary data, and their size tags,
    /// least significant bit first when `lsb`: each byte is a group of 8
    /// bits read as [`BitReader::uint_bits`] reads one, so its first bit
    /// is its least significant, wherever it starts.
    pub fn set_lsb(&mut self, lsb: bool) {
        self.lsb = lsb;
    }

    /// Reads one byte of a string or binary value, in its bit order.
    ///
    /// # Arguments
    ///
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The byte.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first.
    fn byte(&mut self, field: &'static str) -> Result<u8> {
        Ok(if self.lsb {
            self.uint_bits(8, true, ByteOrder::Big, field)? as u8
        } else {
            self.uint(8, field)? as u8
        })
    }

    /// Reads a string's size tag, in its bit order.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The tag's size in bits, 1 to 64.
    /// * `field` - The string's name, for errors.
    ///
    /// # Returns
    ///
    /// The tag's value.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first.
    pub fn tag(&mut self, bits: u32, field: &'static str) -> Result<u64> {
        if self.lsb {
            Ok(self.uint_bits(bits, true, ByteOrder::Big, field)? as u64)
        } else {
            self.uint(bits, field)
        }
    }

    /// Reads whole bytes, which need not be byte aligned, into storage the
    /// caller keeps, as [`BitReader::bytes`] does: nothing is allocated
    /// when the storage has room for them.
    ///
    /// # Arguments
    ///
    /// * `n`     - How many bytes.
    /// * `out`   - Where they go; what it held is replaced.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first.
    pub fn bytes_reuse(
        &mut self,
        n: usize,
        out: &mut Vec<u8>,
        field: &'static str,
    ) -> Result<()> {
        out.clear();
        self.bytes_into(n, out, field)
    }

    /// Reads whole bytes, which need not be byte aligned, and appends them
    /// to a sink.
    ///
    /// # Arguments
    ///
    /// * `n`     - How many bytes.
    /// * `out`   - Where to append them.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first, and `TooLong` if `out` cannot
    /// hold them.
    fn bytes_into<S: ByteSink>(
        &mut self,
        n: usize,
        out: &mut S,
        field: &'static str,
    ) -> Result<()> {
        self.need(n.checked_mul(8).unwrap_or(usize::MAX), field)?;
        if self.pos % 8 == 0 && !self.lsb {
            let start = self.pos / 8;
            out.append(&self.data[start..start + n], field)?;
            self.pos += n * 8;
            self.end = self.end.max(self.pos);
            return Ok(());
        }
        for _ in 0..n {
            let b = self.byte(field)?;
            out.append(&[b], field)?;
        }
        Ok(())
    }
}

/// Where [`BitReader`] puts the bytes it reads: a `Vec`, or a
/// [`FixedBytes`] that never allocates.
trait ByteSink {
    /// Appends bytes to the sink.
    ///
    /// # Arguments
    ///
    /// * `bytes` - The bytes to append.
    /// * `field` - The field they belong to, for errors.
    ///
    /// # Errors
    ///
    /// `TooLong` if the sink cannot hold them.
    fn append(&mut self, bytes: &[u8], field: &'static str) -> Result<()>;

    /// Counts the bytes in the sink.
    ///
    /// # Returns
    ///
    /// How many bytes it holds.
    fn len(&self) -> usize;

    /// Shortens the sink, dropping the bytes past a length.
    ///
    /// # Arguments
    ///
    /// * `len` - The length to keep, in bytes.
    fn truncate(&mut self, len: usize);

    /// Gives the bytes in the sink.
    ///
    /// # Returns
    ///
    /// The bytes.
    fn bytes(&self) -> &[u8];
}

impl ByteSink for Vec<u8> {
    fn append(&mut self, bytes: &[u8], _field: &'static str) -> Result<()> {
        self.extend_from_slice(bytes);
        Ok(())
    }
    fn len(&self) -> usize {
        Vec::len(self)
    }
    fn truncate(&mut self, len: usize) {
        Vec::truncate(self, len);
    }
    fn bytes(&self) -> &[u8] {
        self
    }
}

impl<const N: usize> ByteSink for FixedBytes<N> {
    fn append(&mut self, bytes: &[u8], field: &'static str) -> Result<()> {
        self.extend_from_slice(bytes)
            .map_err(|_| PacketError::TooLong { field })
    }
    fn len(&self) -> usize {
        self.as_slice().len()
    }
    fn truncate(&mut self, len: usize) {
        FixedVec::truncate(self, len);
    }
    fn bytes(&self) -> &[u8] {
        self
    }
}

/// What [`BitWriter::stash`] saved while a value split into segments is
/// encoded.
#[derive(Debug, Clone, Copy)]
pub struct Stash {
    pos: usize,
    at: usize,
    len: usize,
    bits: u32,
    saved: u64,
}

/// A reader of a value's `total`-bit encoding, which its segments gathered
/// into `raw` (the encoding's last bit least significant), held in `buf`.
pub fn segment_reader(
    buf: &mut [u8; 8],
    raw: u64,
    total: u32,
) -> BitReader<'_> {
    *buf = segment_bytes(raw, total);
    BitReader::new(buf)
}

/// Lays out a value's `total`-bit encoding, which its segments gathered
/// into `raw`, as [`segment_reader`] reads it.
///
/// # Arguments
///
/// * `raw`   - The encoding, its last bit least significant.
/// * `total` - Its size in bits, 1 to 64.
///
/// # Returns
///
/// The encoding's bits from the first byte's most significant bit on.
pub fn segment_bytes(raw: u64, total: u32) -> [u8; 8] {
    raw.checked_shl(64 - total).unwrap_or(0).to_be_bytes()
}

/// Writes big-endian bit fields into a managed [`Buffer`].
///
/// The buffer is cleared when the writer is created and grows (zero filled)
/// to cover the furthest bit written; its allocation is reused.
#[derive(Debug)]
pub struct BitWriter<'a> {
    buf: &'a mut Buffer,
    pos: usize,
    lsb: bool, // strings and binary data are least significant bit first
}

impl<'a> BitWriter<'a> {
    /// Creates a writer that writes a packet into a buffer, clearing it.
    ///
    /// # Arguments
    ///
    /// * `buf` - The buffer the packet goes in; its allocation is reused.
    ///
    /// # Returns
    ///
    /// The writer, positioned at bit 0, most significant bit first.
    pub fn new(buf: &'a mut Buffer) -> Self {
        buf.clear();
        Self::resume(buf, 0, false)
    }

    /// Makes a writer again where another left off, leaving what the
    /// buffer holds: for a writer whose position is kept elsewhere, such
    /// as Python's, between calls.
    ///
    /// # Arguments
    ///
    /// * `buf` - The buffer the packet goes in.
    /// * `pos` - The position, in bits from the packet's start.
    /// * `lsb` - Whether strings and binary data are least significant bit
    ///           first.
    ///
    /// # Returns
    ///
    /// The writer.
    pub fn resume(buf: &'a mut Buffer, pos: usize, lsb: bool) -> Self {
        Self { buf, pos, lsb }
    }

    /// Writes the bytes of strings and binary data, and their size tags,
    /// least significant bit first when `lsb`, as [`BitReader::set_lsb`]
    /// reads them.
    pub fn set_lsb(&mut self, lsb: bool) {
        self.lsb = lsb;
    }

    /// Writes one byte of a string or binary value, in its bit order.
    ///
    /// # Arguments
    ///
    /// * `b` - The byte.
    fn byte(&mut self, b: u8) {
        if self.lsb {
            self.uint_bits(8, true, ByteOrder::Big, u128::from(b));
        } else {
            self.uint(8, u64::from(b));
        }
    }

    /// Writes a string's size tag, in its bit order.
    ///
    /// # Arguments
    ///
    /// * `bits` - The tag's size in bits, 1 to 64.
    /// * `v`    - The tag's value.
    pub fn tag(&mut self, bits: u32, v: u64) {
        if self.lsb {
            self.uint_bits(bits, true, ByteOrder::Big, u128::from(v));
        } else {
            self.uint(bits, v);
        }
    }

    pub fn position(&self) -> usize {
        self.pos
    }

    pub fn seek(
        &mut self,
        start: usize,
        offset: i64,
        field: &'static str,
    ) -> Result<()> {
        self.pos = position(start, offset, field)?;
        Ok(())
    }

    /// Moves to `offset` bits from `start`, as [`BitWriter::seek`], but not
    /// back past the current position, as [`BitReader::seek_ahead`] does.
    ///
    /// # Arguments
    ///
    /// * `start`  - The position the offset is from, in bits.
    /// * `offset` - The offset in bits, negative to move back.
    /// * `field`  - The entry's name, for errors.
    ///
    /// # Errors
    ///
    /// `BadPosition` if the new position is before the packet start or the
    /// current position.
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

    /// Moves forward the fewest bits (zeros) that put the end of the
    /// packet, `back` bits on, on a byte boundary: where decoding finds an
    /// entry located from the packet's end.
    pub fn seek_tail(&mut self, back: usize) {
        self.pos += (8 - (self.pos + back) % 8) % 8;
    }

    pub fn skip(&mut self, offset: i64, field: &'static str) -> Result<()> {
        self.seek(self.pos, offset, field)
    }

    /// Writes an unsigned field of up to 64 bits, big endian, growing the
    /// buffer to hold it.
    ///
    /// # Arguments
    ///
    /// * `bits` - The field's size in bits, 0 to 64.
    /// * `v`    - The value; only its low `bits` bits are written.
    pub fn uint(&mut self, bits: u32, v: u64) {
        let end = (self.pos + bits as usize).div_ceil(8);
        if self.buf.len() < end {
            self.buf.resize(end);
        }
        let data = self.buf.as_mut_bytes();
        let mut left = bits;
        while left > 0 {
            let avail = 8 - (self.pos % 8) as u32;
            let take = avail.min(left);
            let chunk = ((v >> (left - take)) & mask(take)) as u8;
            let shift = avail - take;
            let m = (mask(take) as u8) << shift;
            let b = &mut data[self.pos / 8];
            *b = (*b & !m) | (chunk << shift);
            self.pos += take as usize;
            left -= take;
        }
    }

    /// Writes a little-endian field as Yamcs lays one out, as
    /// [`BitReader::uint_yamcs`] reads it.
    ///
    /// # Arguments
    ///
    /// * `bits` - The field's size in bits, 1 to 64.
    /// * `v`    - The value; only its low `bits` bits are written.
    pub fn uint_yamcs(&mut self, bits: u32, v: u64) {
        let end = (self.pos + bits as usize).div_ceil(8);
        if self.buf.len() < end {
            self.buf.resize(end);
        }
        let data = self.buf.as_mut_bytes();
        for i in 0..bits as usize {
            let k = self.pos + i;
            let bit = ((v >> i) & 1) as u8;
            data[k / 8] = (data[k / 8] & !(1 << (k % 8))) | (bit << (k % 8));
        }
        self.pos += bits as usize;
    }

    /// Writes a little-endian field as space_packet_parser would read it,
    /// as [`BitReader::uint_spp`] reads it. space_packet_parser can't
    /// encode, so this is the inverse of its reading, where there is one.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits, 1 to 64.
    /// * `v`     - The value.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// `OutOfRange` if no `bits` bits read as `v`.
    pub fn uint_spp(
        &mut self,
        bits: u32,
        v: u64,
        field: &'static str,
    ) -> Result<()> {
        let w = swap_bytes_padded(v, bits);
        if bits < 64 && (w >> bits != 0 || v >> (bits.div_ceil(8) * 8) != 0) {
            return Err(PacketError::OutOfRange { field });
        }
        self.uint(bits, w);
        Ok(())
    }

    /// Writes the low `bits` bits of `v`, big endian, or little endian
    /// (whole bytes only) when `le`.
    ///
    /// # Arguments
    ///
    /// * `bits` - The bits of the field: past 64, `v` with zeros above
    ///            it, for a packet length or checksum field of more than
    ///            64 bits.
    /// * `le`   - Whether the field is little endian.
    /// * `v`    - The value.
    pub fn uint_order(&mut self, bits: u32, le: bool, v: u64) {
        if bits > 64 {
            if le {
                self.uint(64, swap_bytes(v, 64));
                self.zeros(bits as usize - 64);
            } else {
                self.zeros(bits as usize - 64);
                self.uint(64, v);
            }
            return;
        }
        self.uint(bits, if le { swap_bytes(v, bits) } else { v });
    }

    /// Writes an unsigned field of up to 128 bits in the bit and byte
    /// order that [`BitReader::uint_bits`] reads, growing the buffer to
    /// hold it.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits, 0 to 128.
    /// * `lsb`   - Whether each group's first bit is its least
    ///             significant.
    /// * `order` - The order in which the 8-bit groups combine.
    /// * `v`     - The value; only its low `bits` bits are written.
    pub fn uint_bits(
        &mut self,
        bits: u32,
        lsb: bool,
        order: ByteOrder,
        v: u128,
    ) {
        let end = (self.pos + bits as usize).div_ceil(8);
        if self.buf.len() < end {
            self.buf.resize(end);
        }
        let mut lengths = [0u32; 16];
        let k = bits.div_ceil(8) as usize;
        for (i, n) in lengths.iter_mut().enumerate().take(k) {
            *n = if (i + 1) * 8 <= bits as usize {
                8
            } else {
                bits % 8
            };
        }
        let data = self.buf.as_mut_bytes();
        let mut q = self.pos;
        for j in 0..k {
            let (g, n) = (split(v, &lengths[..k], j, order), lengths[j]);
            for i in 0..n as usize {
                let bit = if lsb {
                    (g >> i) & 1
                } else {
                    (g >> (n as usize - 1 - i)) & 1
                };
                let shift = 7 - (q + i) % 8;
                let b = &mut data[(q + i) / 8];
                *b = (*b & !(1 << shift)) | (bit << shift);
            }
            q += n as usize;
        }
        self.pos = q;
    }

    /// Writes a wide unsigned field in the order [`BitReader::wide`]
    /// reads, growing the buffer to hold it.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits, at most `8 * v.len()`.
    /// * `lsb`   - Whether each group's first bit is its least
    ///             significant.
    /// * `order` - The order in which the 8-bit groups combine.
    /// * `v`     - The value's bytes, least significant first; only its
    ///             low `bits` bits are written.
    pub fn wide(&mut self, bits: u32, lsb: bool, order: ByteOrder, v: &[u8]) {
        let end = (self.pos + bits as usize).div_ceil(8);
        if self.buf.len() < end {
            self.buf.resize(end);
        }
        let data = self.buf.as_mut_bytes();
        let (mut q, mut done, mut j) = (self.pos, 0, 0);
        while done < bits {
            let n = (bits - done).min(8);
            let at = group_shift(bits, done, n, j, order);
            for i in 0..n as usize {
                let k = at + if lsb { i as u32 } else { n - 1 - i as u32 };
                let bit = (v[k as usize / 8] >> (k % 8)) & 1;
                let shift = 7 - (q + i) % 8;
                let b = &mut data[(q + i) / 8];
                *b = (*b & !(1 << shift)) | (bit << shift);
            }
            q += n as usize;
            done += n;
            j += 1;
        }
        self.pos = q;
    }

    /// Writes whole bytes, which need not be byte aligned, in the string
    /// and binary bit order.
    ///
    /// # Arguments
    ///
    /// * `data` - The bytes.
    pub fn bytes(&mut self, data: &[u8]) {
        if data.is_empty() {
            return;
        }
        if self.pos % 8 != 0 || self.lsb {
            for &b in data {
                self.byte(b);
            }
            return;
        }
        let start = self.pos / 8;
        self.span(start, data.len()).copy_from_slice(data);
        self.pos += data.len() * 8;
    }

    /// Fills in a packet length field once the whole packet is written:
    /// the number of bytes after the field plus `adjust`.
    ///
    /// # Arguments
    ///
    /// * `at`     - The field's position in bits.
    /// * `bits`   - The field's size in bits.
    /// * `le`     - Whether the field is little endian.
    /// * `adjust` - What to add to the bytes after the field.
    /// * `field`  - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// `OutOfRange` if the length is negative or does not fit in `bits`
    /// bits.
    pub fn patch_length(
        &mut self,
        at: usize,
        bits: u32,
        le: bool,
        adjust: i64,
        field: &'static str,
    ) -> Result<()> {
        let v = self.buf.len() as i128
            - (at + bits as usize).div_ceil(8) as i128
            + adjust as i128;
        if v < 0 || v > mask(bits) as i128 {
            return Err(PacketError::OutOfRange { field });
        }
        self.patch_uint(at, bits, le, v as u64);
        Ok(())
    }

    /// Replaces the bytes written from a byte boundary with what a
    /// transform makes of them.  It works in the buffer, past what is
    /// written.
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
    /// `NotInvertible` if `f` is `None`, `InvalidValue` if the transform
    /// fails, `TooLong` if it makes more than `cap` bytes, and `BadSize`
    /// if it does not make `raw` bytes.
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

    /// Replaces the bytes written from `start` with what a transform makes
    /// of them, as [`BitWriter::transform`] does, with any function or
    /// closure as the transform.
    ///
    /// # Arguments
    ///
    /// * `start` - Where the bytes start, in bits, on a byte boundary.
    /// * `f`     - The transform, or `None` if the document gives only the
    ///             other direction: given the bytes and room for `cap`
    ///             bytes, it gives how many it made, or `None` if it
    ///             can't make them.
    /// * `raw`   - The size it must make, or `None` for any size.
    /// * `cap`   - The most bytes it may make.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// As [`BitWriter::transform`].
    pub fn transform_with<F>(
        &mut self,
        start: usize,
        f: Option<F>,
        raw: Option<usize>,
        cap: usize,
        field: &'static str,
    ) -> Result<()>
    where
        F: FnOnce(&[u8], &mut [u8]) -> Option<usize>,
    {
        // None when the document gives only the other way.
        let f = f.ok_or(PacketError::NotInvertible { field })?;
        let (a, b) = (start / 8, self.pos.div_ceil(8));
        self.buf.resize(b + cap);
        let (head, tail) = self.buf.as_mut_bytes().split_at_mut(b);
        let n =
            f(&head[a..b], tail).ok_or(PacketError::InvalidValue { field })?;
        if n > cap {
            return Err(PacketError::TooLong { field });
        }
        if raw.is_some_and(|r| r != n) {
            return Err(PacketError::BadSize { field });
        }
        self.buf.as_mut_bytes().copy_within(b..b + n, a);
        self.buf.resize(a + n);
        self.pos = 8 * (a + n);
        Ok(())
    }

    /// Writes what a transform makes of some bytes, as `transform` does,
    /// on a byte boundary.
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
    /// `BadPosition` if the writer is not on a byte boundary, and the
    /// errors of [`BitWriter::transform`].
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

    /// Writes what a transform makes of bytes, as [`BitWriter::binary_to`]
    /// does, with any function or closure as the transform.
    ///
    /// # Arguments
    ///
    /// * `f`     - The transform, as [`BitWriter::transform_with`] takes
    ///             it.
    /// * `data`  - The bytes to transform.
    /// * `raw`   - The size it must make, or `None` for any size.
    /// * `cap`   - The most bytes it may make.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// As [`BitWriter::binary_to`].
    pub fn binary_to_with<F>(
        &mut self,
        f: Option<F>,
        data: &[u8],
        raw: Option<usize>,
        cap: usize,
        field: &'static str,
    ) -> Result<()>
    where
        F: FnOnce(&[u8], &mut [u8]) -> Option<usize>,
    {
        if self.pos % 8 != 0 {
            return Err(PacketError::BadPosition { field });
        }
        let start = self.pos;
        self.bytes(data);
        self.transform_with(start, f, raw, cap, field)
    }

    /// Writes what a transform makes of a time, on a byte boundary.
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
    /// `NotInvertible` if `f` is `None`, `BadPosition` if the writer is
    /// not on a byte boundary, `InvalidValue` if the transform fails,
    /// `TooLong` if it makes more than `cap` bytes, and `BadSize` if it
    /// does not make `raw` bytes.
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

    /// Writes what a transform makes of a time, as [`BitWriter::time_to`]
    /// does, with any function or closure as the transform.
    ///
    /// # Arguments
    ///
    /// * `f`     - The transform, or `None` if the document gives only the
    ///             other direction: given the time and room for `cap`
    ///             bytes, it gives how many it made, or `None` if it can't
    ///             make them.
    /// * `s`     - The time in seconds.
    /// * `raw`   - The size it must make, or `None` for any size.
    /// * `cap`   - The most bytes it may make.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// As [`BitWriter::time_to`].
    pub fn time_to_with<F>(
        &mut self,
        f: Option<F>,
        s: f64,
        raw: Option<usize>,
        cap: usize,
        field: &'static str,
    ) -> Result<()>
    where
        F: FnOnce(f64, &mut [u8]) -> Option<usize>,
    {
        let f = f.ok_or(PacketError::NotInvertible { field })?;
        if self.pos % 8 != 0 {
            return Err(PacketError::BadPosition { field });
        }
        let a = self.pos / 8;
        self.buf.resize(a + cap);
        let n = f(s, &mut self.buf.as_mut_bytes()[a..])
            .ok_or(PacketError::InvalidValue { field })?;
        if n > cap {
            return Err(PacketError::TooLong { field });
        }
        if raw.is_some_and(|r| r != n) {
            return Err(PacketError::BadSize { field });
        }
        self.buf.resize(a + n);
        self.pos = 8 * (a + n);
        Ok(())
    }

    /// Fills in a length field that measures an included container that
    /// ends here: the bytes after the field plus `adjust`.
    ///
    /// # Arguments
    ///
    /// * `at`     - The field's position in bits.
    /// * `bits`   - The field's size in bits.
    /// * `le`     - Whether the field is little endian.
    /// * `adjust` - What to add to the bytes after the field.
    /// * `field`  - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// `OutOfRange` if the length is negative or does not fit in `bits`
    /// bits.
    pub fn patch_span(
        &mut self,
        at: usize,
        bits: u32,
        le: bool,
        adjust: i64,
        field: &'static str,
    ) -> Result<()> {
        let v = self.pos.div_ceil(8) as i128
            - (at + bits as usize).div_ceil(8) as i128
            + adjust as i128;
        if v < 0 || v > mask(bits) as i128 {
            return Err(PacketError::OutOfRange { field });
        }
        self.patch_uint(at, bits, le, v as u64);
        Ok(())
    }

    /// The end of the packet written so far, in bits.
    pub fn packet_end(&self) -> usize {
        self.buf.len() * 8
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
    /// The errors of computing the checksum (see [`checksum`]).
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
        let v = checksum(spec, self.buf.as_bytes(), start, end, field)?;
        self.patch_uint(at, bits, le, v & mask(bits));
        Ok(())
    }

    /// Gives the encoding of a value of at most 64 bits that the writer
    /// holds, to split into segments: the inverse of [`segment_bytes`].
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
        let d = self.buf.as_bytes();
        let n = d.len().min(8);
        b[..n].copy_from_slice(&d[..n]);
        u64::from_be_bytes(b).checked_shr(64 - total).unwrap_or(0)
    }

    /// Writes a value over a field already written, keeping the position:
    /// a length or checksum once what it measures is written.
    ///
    /// # Arguments
    ///
    /// * `at`   - The field's position in bits.
    /// * `bits` - Its size in bits.
    /// * `le`   - Whether it is little endian.
    /// * `v`    - The value, which must fit in `bits` bits.
    pub fn patch_uint(&mut self, at: usize, bits: u32, le: bool, v: u64) {
        let end = self.pos;
        self.pos = at;
        self.uint_order(bits, le, v);
        self.pos = end;
    }

    /// Copies the bytes written from bit `start`, on a byte boundary, to
    /// the position: transformed data before its transform, for
    /// [`BitWriter::patch_transformed_checksum`].
    ///
    /// # Arguments
    ///
    /// * `start` - Where they start, in bits.
    /// * `out`   - Where they go.
    /// * `field` - The transformed data's name, for errors.
    ///
    /// # Returns
    ///
    /// How many bytes were copied.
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
        let b = self.pos.div_ceil(8).min(self.buf.len());
        let a = (start / 8).min(b);
        let n = b - a;
        if n > out.len() {
            return Err(PacketError::TooLong { field });
        }
        out[..n].copy_from_slice(&self.buf.as_bytes()[a..b]);
        Ok(n)
    }

    /// Fills in a checksum field in transformed data with the checksum of
    /// bits after that data: puts it in the data's bytes before the
    /// transform, transforms them again and writes what that makes in
    /// their place, which has to be the same size. The position is kept.
    ///
    /// # Arguments
    ///
    /// * `spec`  - The checksum algorithm.
    /// * `start` - Where the checked data starts, in bits.
    /// * `end`   - Where it ends, in bits.
    /// * `plain` - The data's bytes before the transform, as
    ///             [`BitWriter::copy_out`] gave them.
    /// * `at`    - The checksum field's position in `plain`, in bits.
    /// * `bits`  - The checksum field's size in bits.
    /// * `le`    - Whether the field is little endian.
    /// * `t`     - Where the transformed data is, in bits.
    /// * `f`     - The transform, or `None` if the document gives only the
    ///             other direction.
    /// * `raw`   - The data's size on the wire, in bytes.
    /// * `cap`   - The most bytes the transform may make.
    /// * `field` - The checksum field's name, for errors.
    ///
    /// # Errors
    ///
    /// The errors of computing the checksum (see [`checksum`]), and
    /// `NotInvertible`, `InvalidValue`, `TooLong` and `BadSize` as for
    /// [`BitWriter::transform`].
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
        let v = checksum(spec, self.buf.as_bytes(), start, end, field)?;
        self.patch_transformed_value(
            v, plain, at, bits, le, t, f, raw, cap, field,
        )
    }

    /// Fills in a field in transformed data, as
    /// [`BitWriter::patch_transformed_checksum`] fills in a checksum, with
    /// a value already worked out and any function or closure as the
    /// transform: for a checksum that a function of the application's,
    /// such as Python's, computes.
    ///
    /// # Arguments
    ///
    /// * `v`     - The value; its low `bits` bits are written.
    /// * `plain` - The data's bytes before the transform, as
    ///             [`BitWriter::copy_out`] gave them.
    /// * `at`    - The field's position in `plain`, in bits.
    /// * `bits`  - Its size in bits.
    /// * `le`    - Whether it is little endian.
    /// * `t`     - Where the transformed data is, in bits.
    /// * `f`     - The transform, as [`BitWriter::transform_with`] takes
    ///             it.
    /// * `raw`   - The data's size on the wire, in bytes.
    /// * `cap`   - The most bytes the transform may make.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// As [`BitWriter::patch_transformed_checksum`], but for the
    /// checksum's own errors.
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
        F: FnOnce(&[u8], &mut [u8]) -> Option<usize>,
    {
        let f = f.ok_or(PacketError::NotInvertible { field })?;
        let (len, pos, n) = (self.buf.len(), self.pos, plain.len());
        // The bytes go after the packet, so the field is written in them
        // as it was the first time, and what the transform makes after
        // them.
        self.buf.resize(len + n + cap);
        self.buf.as_mut_bytes()[len..len + n].copy_from_slice(plain);
        self.pos = 8 * len + at;
        self.uint_order(bits, le, v & mask(bits));
        let (head, tail) = self.buf.as_mut_bytes().split_at_mut(len + n);
        let made = match f(&head[len..], tail) {
            None => Err(PacketError::InvalidValue { field }),
            Some(m) if m > cap => Err(PacketError::TooLong { field }),
            Some(m) if m != raw => Err(PacketError::BadSize { field }),
            Some(m) => Ok(m),
        };
        if let Ok(m) = made {
            self.buf
                .as_mut_bytes()
                .copy_within(len + n..len + n + m, t / 8);
        }
        self.buf.resize(len);
        self.pos = pos;
        made.map(|_| ())
    }

    /// Prepares to encode a value that is split into segments: the writer
    /// moves to the byte boundary at or before its position, so the value
    /// is encoded as it would be at the start of a buffer, over bits that
    /// [`BitWriter::unstash`] restores.
    ///
    /// # Arguments
    ///
    /// * `bits` - The value's encoded size in bits, at most 64.
    ///
    /// # Returns
    ///
    /// What [`BitWriter::unstash`] needs to restore the writer.
    pub fn stash(&mut self, bits: u32) -> Stash {
        let at = self.pos / 8 * 8;
        let s = Stash {
            pos: self.pos,
            at,
            len: self.buf.len(),
            bits,
            saved: self.peek(at, bits),
        };
        self.pos = at;
        s
    }

    /// Takes the value encoded since [`BitWriter::stash`] and restores the
    /// bits and position it saved.
    ///
    /// # Arguments
    ///
    /// * `s` - What [`BitWriter::stash`] saved.
    ///
    /// # Returns
    ///
    /// The value encoded since, its last bit least significant.
    pub fn unstash(&mut self, s: Stash) -> u64 {
        let v = self.peek(s.at, s.bits);
        self.pos = s.at;
        self.uint(s.bits, s.saved);
        if self.buf.len() > s.len {
            self.buf.resize(s.len);
        }
        self.pos = s.pos;
        v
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
    /// The bits, the last least significant; those past the buffer's end
    /// read as zero.
    fn peek(&self, pos: usize, bits: u32) -> u64 {
        let data = self.buf.as_bytes();
        (pos..pos + bits as usize).fold(0, |v, p| {
            let b = data.get(p / 8).map_or(0, |b| (b >> (7 - p % 8)) & 1);
            (v << 1) | u64::from(b)
        })
    }

    /// Writes zero bits, overwriting whatever a seek left there.
    ///
    /// # Arguments
    ///
    /// * `bits` - How many zero bits to write.
    pub fn zeros(&mut self, bits: usize) {
        if bits == 0 {
            return;
        }
        let lead = ((8 - self.pos % 8) % 8).min(bits);
        if lead > 0 {
            self.uint(lead as u32, 0);
        }
        let whole = (bits - lead) / 8;
        if whole > 0 {
            let start = self.pos / 8;
            self.span(start, whole).fill(0);
            self.pos += whole * 8;
        }
        let tail = (bits - lead) % 8;
        if tail > 0 {
            self.uint(tail as u32, 0);
        }
    }

    /// Gives bytes of the buffer, growing it to cover them.
    ///
    /// # Arguments
    ///
    /// * `start` - The first byte's index.
    /// * `n`     - How many bytes.
    ///
    /// # Returns
    ///
    /// Bytes `start..start + n` of the buffer.
    fn span(&mut self, start: usize, n: usize) -> &mut [u8] {
        if self.buf.len() < start + n {
            self.buf.resize(start + n);
        }
        &mut self.buf.as_mut_bytes()[start..start + n]
    }
}

fn swap_bytes(v: u64, bits: u32) -> u64 {
    v.swap_bytes() >> (64 - bits)
}

/// How the groups of 8 bits of a field combine (see
/// [`BitReader::uint_bits`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ByteOrder<'a> {
    /// The first group is the most significant (big endian).
    Big,
    /// The first group is the least significant (little endian).
    Little,
    /// The significance of each (whole) byte, as an XTCE byte order list
    /// gives it: 0 for the least significant. Generated code gives a
    /// constant; a program that reads a mission when it runs can borrow
    /// the list from it.
    List(&'a [u8]),
}

/// Reverses the bytes of a value of `bits` bits, padded to whole bytes,
/// as space_packet_parser does to read a little-endian value.
///
/// # Arguments
///
/// * `v`    - The value, in the low `8 * ceil(bits / 8)` bits.
/// * `bits` - Its size in bits, 1 to 64.
///
/// # Returns
///
/// The value with those bytes in the other order.
fn swap_bytes_padded(v: u64, bits: u32) -> u64 {
    let n = bits.div_ceil(8) as usize;
    let b = v.to_le_bytes();
    let mut out = 0u64;
    for &x in &b[..n] {
        out = (out << 8) | u64::from(x);
    }
    out
}

/// Combines groups of bits into one value.
///
/// # Arguments
///
/// * `groups` - The groups as (value, length in bits), in stream order.
/// * `order`  - How the groups combine.
///
/// # Returns
///
/// The combined value.
fn combine(groups: &[(u8, u32)], order: ByteOrder) -> u128 {
    let mut v = 0u128;
    match order {
        ByteOrder::Big => {
            for &(g, n) in groups {
                v = (v << n) | g as u128;
            }
        }
        ByteOrder::Little => {
            let mut shift = 0;
            for &(g, n) in groups {
                v |= (g as u128) << shift;
                shift += n;
            }
        }
        ByteOrder::List(sig) => {
            for (&(g, _), &s) in groups.iter().zip(sig) {
                v |= (g as u128) << (8 * s as u32);
            }
        }
    }
    v
}

/// Finds the significance of the lowest bit of one 8-bit group of a
/// field.
///
/// # Arguments
///
/// * `bits`  - The field's size in bits.
/// * `done`  - The bits in the groups before this one.
/// * `n`     - The bits in this group, 1 to 8.
/// * `j`     - The group's index, in stream order.
/// * `order` - How the groups combine.
///
/// # Returns
///
/// The bit number, 0 for least significant, of the group's lowest bit.
fn group_shift(
    bits: u32,
    done: u32,
    n: u32,
    j: usize,
    order: ByteOrder,
) -> u32 {
    match order {
        ByteOrder::Big => bits - done - n,
        ByteOrder::Little => done,
        ByteOrder::List(sig) => 8 * sig[j] as u32,
    }
}

/// Takes one group of bits out of a value: the inverse of [`combine`].
///
/// # Arguments
///
/// * `v`       - The value.
/// * `lengths` - The lengths in bits of its groups, in stream order.
/// * `j`       - The index of the group to take.
/// * `order`   - How the groups combine.
///
/// # Returns
///
/// The group's bits.
fn split(v: u128, lengths: &[u32], j: usize, order: ByteOrder) -> u8 {
    let n = lengths[j];
    let shift: u32 = match order {
        ByteOrder::Big => lengths[j + 1..].iter().sum(),
        ByteOrder::Little => lengths[..j].iter().sum(),
        ByteOrder::List(sig) => 8 * sig[j] as u32,
    };
    ((v >> shift) & ((1u128 << n) - 1)) as u8
}

// --- error detection ---------------------------------------------------------

/// An XTCE ErrorDetectCorrect algorithm; the manual describes each.
#[derive(Debug, Clone, Copy)]
pub enum Checksum {
    /// A CRC of `width` (1 to 64) bits.
    Crc {
        width: u32,
        poly: u64,
        init: u64,
        final_xor: u64,
        reflect_data: bool,
        reflect_remainder: bool,
    },
    /// The sum of the bytes, modulo 2 to the given number of bits.
    Sum(u32),
    /// The BSD `sum` checksum.
    UnixSum,
    /// Fletcher's checksum of the given number of bits.
    Fletcher(u32),
    Adler32,
    /// Check digits of decimal digits, one in every 4 bits.
    Luhn,
    Verhoeff,
    Damm,
    /// The exclusive or of words of the given number of bits.
    Xor(u32),
    /// The parity bit; true for odd parity.
    Parity(bool),
    /// The application's function, given the packet's bytes and the range
    /// of bits it covers.
    Custom(fn(&[u8], usize, usize) -> u64),
}

const VERHOEFF_D: [[u8; 10]; 10] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
    [1, 2, 3, 4, 0, 6, 7, 8, 9, 5],
    [2, 3, 4, 0, 1, 7, 8, 9, 5, 6],
    [3, 4, 0, 1, 2, 8, 9, 5, 6, 7],
    [4, 0, 1, 2, 3, 9, 5, 6, 7, 8],
    [5, 9, 8, 7, 6, 0, 4, 3, 2, 1],
    [6, 5, 9, 8, 7, 1, 0, 4, 3, 2],
    [7, 6, 5, 9, 8, 2, 1, 0, 4, 3],
    [8, 7, 6, 5, 9, 3, 2, 1, 0, 4],
    [9, 8, 7, 6, 5, 4, 3, 2, 1, 0],
];
const VERHOEFF_P: [[u8; 10]; 8] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
    [1, 5, 7, 6, 2, 8, 3, 0, 9, 4],
    [5, 8, 0, 3, 7, 9, 6, 1, 4, 2],
    [8, 9, 1, 6, 0, 4, 3, 5, 2, 7],
    [9, 4, 5, 3, 1, 2, 6, 8, 7, 0],
    [4, 2, 8, 6, 5, 7, 3, 9, 0, 1],
    [2, 7, 9, 3, 8, 0, 6, 4, 1, 5],
    [7, 0, 4, 6, 9, 1, 3, 2, 5, 8],
];
const VERHOEFF_INV: [u8; 10] = [0, 4, 3, 2, 1, 5, 6, 7, 8, 9];
const DAMM: [[u8; 10]; 10] = [
    [0, 3, 1, 7, 5, 9, 8, 6, 4, 2],
    [7, 0, 9, 2, 1, 5, 4, 8, 6, 3],
    [4, 2, 0, 6, 8, 7, 1, 3, 5, 9],
    [1, 7, 5, 0, 9, 8, 3, 4, 2, 6],
    [6, 1, 2, 3, 0, 4, 5, 9, 7, 8],
    [3, 6, 7, 4, 2, 0, 9, 5, 8, 1],
    [5, 8, 6, 9, 7, 2, 0, 1, 3, 4],
    [8, 9, 4, 5, 3, 6, 2, 0, 1, 7],
    [9, 4, 3, 8, 6, 1, 7, 2, 0, 5],
    [2, 5, 8, 1, 4, 3, 6, 7, 9, 0],
];

/// The bit at position `q` of `data`, most significant bit first.
fn bit_at(data: &[u8], q: usize) -> u64 {
    ((data[q / 8] >> (7 - q % 8)) & 1) as u64
}

/// Calls a function with each word of a range of bits; a last partial
/// word is padded with zero bits.
///
/// # Arguments
///
/// * `data`  - The bytes the bits are in, most significant bit first.
/// * `start` - The first bit.
/// * `end`   - The bit after the last.
/// * `width` - The word size in bits, 1 to 64.
/// * `f`     - Called with each word and how many of its bits are data.
fn for_words(
    data: &[u8],
    start: usize,
    end: usize,
    width: u32,
    mut f: impl FnMut(u64, u32),
) {
    let mut q = start;
    while q < end {
        let n = (end - q).min(width as usize) as u32;
        let mut w = 0u64;
        for i in 0..n as usize {
            w = (w << 1) | bit_at(data, q + i);
        }
        f(w << (width - n), n);
        q += n as usize;
    }
}

/// Reverses the order of the low bits of a word.
///
/// # Arguments
///
/// * `v`    - The word.
/// * `bits` - How many low bits to reverse, 0 to 64.
///
/// # Returns
///
/// The reversed bits; those above `bits` are zero.
fn reflect(v: u64, bits: u32) -> u64 {
    if bits == 0 {
        0
    } else {
        v.reverse_bits() >> (64 - bits)
    }
}

/// Calls a function with each decimal digit, one in every 4 bits, of a
/// range of bits.
///
/// # Arguments
///
/// * `data`  - The bytes the digits are in.
/// * `start` - The first bit.
/// * `end`   - The bit after the last.
/// * `field` - The checksum field's name, for errors.
/// * `f`     - Called with each digit, even one above 9.
///
/// # Errors
///
/// `InvalidValue` if any digit is above 9.
fn digits(
    data: &[u8],
    start: usize,
    end: usize,
    field: &'static str,
    mut f: impl FnMut(u64),
) -> Result<()> {
    let mut bad = false;
    for_words(data, start, end, 4, |d, _| {
        bad |= d > 9;
        f(d);
    });
    if bad {
        Err(PacketError::InvalidValue { field })
    } else {
        Ok(())
    }
}

/// Computes an XTCE ErrorDetectCorrect algorithm over a range of bits.
///
/// # Arguments
///
/// * `spec`  - The algorithm.
/// * `data`  - The bytes the bits are in.
/// * `start` - The first bit.
/// * `end`   - The bit after the last; before `start` means none.
/// * `field` - The checksum field's name, for errors.
///
/// # Returns
///
/// The checksum.
///
/// # Errors
///
/// `InvalidValue` if a Luhn, Verhoeff or Damm digit is above 9.
pub fn checksum(
    spec: &Checksum,
    data: &[u8],
    start: usize,
    end: usize,
    field: &'static str,
) -> Result<u64> {
    let end = end.max(start);
    Ok(match *spec {
        Checksum::Crc {
            width,
            poly,
            init,
            final_xor,
            reflect_data,
            reflect_remainder,
        } => {
            let (top, m) = (1u64 << (width - 1), mask(width));
            let mut reg = init;
            for_words(data, start, end, 8, |g, n| {
                let g = g >> (8 - n);
                let g = if reflect_data { reflect(g, n) } else { g };
                for i in (0..n).rev() {
                    let carry = (reg & top != 0) != ((g >> i) & 1 == 1);
                    reg = (reg << 1) & m;
                    if carry {
                        reg ^= poly;
                    }
                }
            });
            if reflect_remainder {
                reg = reflect(reg, width);
            }
            reg ^ final_xor
        }
        Checksum::Sum(bits) => {
            let mut c = 0u64;
            for_words(data, start, end, 8, |b, _| c = c.wrapping_add(b));
            c & mask(bits)
        }
        Checksum::UnixSum => {
            let mut c = 0u64;
            for_words(data, start, end, 8, |b, _| {
                c = ((c >> 1) + ((c & 1) << 15) + b) & 0xffff;
            });
            c
        }
        Checksum::Fletcher(bits) => {
            let half = bits / 2;
            let m = mask(half);
            let (mut a, mut b) = (0u64, 0u64);
            for_words(data, start, end, half, |w, _| {
                a = (a + w) % m;
                b = (b + a) % m;
            });
            (b << half) | a
        }
        Checksum::Adler32 => {
            let (mut a, mut b) = (1u64, 0u64);
            for_words(data, start, end, 8, |w, _| {
                a = (a + w) % 65521;
                b = (b + a) % 65521;
            });
            (b << 16) | a
        }
        Checksum::Luhn => {
            // The digits are counted from the right; there is one in every
            // 4 bits, the last padded.
            let n = (end - start).div_ceil(4);
            let (mut k, mut total) = (0usize, 0u64);
            digits(data, start, end, field, |d| {
                let mut d = d;
                if (n - 1 - k) % 2 == 0 {
                    d *= 2;
                    if d > 9 {
                        d -= 9;
                    }
                }
                total += d;
                k += 1;
            })?;
            (10 - total % 10) % 10
        }
        Checksum::Verhoeff => {
            // Verhoeff walks the digits from the right, reading each where
            // it lies; a last partial digit is padded.
            let n = (end - start).div_ceil(4);
            let mut c = 0usize;
            for i in 0..n {
                let q = start + 4 * (n - 1 - i);
                let mut d = 0usize;
                for b in 0..4 {
                    let bit = if q + b < end { bit_at(data, q + b) } else { 0 };
                    d = (d << 1) | bit as usize;
                }
                if d > 9 {
                    return Err(PacketError::InvalidValue { field });
                }
                c = VERHOEFF_D[c][VERHOEFF_P[(i + 1) % 8][d] as usize] as usize;
            }
            VERHOEFF_INV[c] as u64
        }
        Checksum::Damm => {
            let mut c = 0usize;
            digits(data, start, end, field, |d| {
                c = DAMM[c][(d as usize).min(9)] as usize;
            })?;
            c as u64
        }
        Checksum::Xor(bits) => {
            let mut c = 0u64;
            for_words(data, start, end, bits, |w, _| c ^= w);
            c
        }
        Checksum::Parity(odd) => {
            let mut ones = odd as u64;
            for_words(data, start, end, 8, |b, _| {
                ones += b.count_ones() as u64
            });
            ones & 1
        }
        Checksum::Custom(f) => f(data, start, end),
    })
}

// --- integers ----------------------------------------------------------------

/// How a signed integer is laid out on the wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntEncoding {
    Unsigned,
    TwosComplement,
    SignMagnitude,
    OnesComplement,
}

impl IntEncoding {
    /// Looks up an integer encoding by its XTCE name.
    ///
    /// # Arguments
    ///
    /// * `name` - The name, such as `twosComplement`.
    ///
    /// # Returns
    ///
    /// The encoding, or `None` for a name that is not one.
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "unsigned" => Self::Unsigned,
            "twosComplement" => Self::TwosComplement,
            "signMagnitude" => Self::SignMagnitude,
            "onesComplement" => Self::OnesComplement,
            _ => return None,
        })
    }
}

/// Converts a raw field to its signed value.
///
/// # Arguments
///
/// * `raw`  - The raw field.
/// * `bits` - The field's size in bits, 1 to 64.
/// * `enc`  - Its integer encoding.
///
/// # Returns
///
/// The signed value.
pub fn to_signed(raw: u64, bits: u32, enc: IntEncoding) -> i64 {
    let sign = bits < 64 && (raw >> (bits - 1)) & 1 == 1
        || bits == 64 && (raw >> 63) == 1;
    let magnitude = raw & mask(bits - 1);
    match enc {
        IntEncoding::Unsigned => raw as i64,
        IntEncoding::TwosComplement => {
            if sign && bits < 64 {
                (raw | !mask(bits)) as i64
            } else {
                raw as i64
            }
        }
        IntEncoding::SignMagnitude => {
            if sign {
                -(magnitude as i64)
            } else {
                magnitude as i64
            }
        }
        IntEncoding::OnesComplement => {
            if sign {
                -((!raw & mask(bits - 1)) as i64)
            } else {
                magnitude as i64
            }
        }
    }
}

/// Converts a signed value to its raw field, checking that it fits.
///
/// # Arguments
///
/// * `v`     - The value.
/// * `bits`  - The field's size in bits, 1 to 64.
/// * `enc`   - Its integer encoding.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The raw field.
///
/// # Errors
///
/// `OutOfRange` if the field cannot hold the value.
pub fn from_signed(
    v: i64,
    bits: u32,
    enc: IntEncoding,
    field: &'static str,
) -> Result<u64> {
    let out = Err(PacketError::OutOfRange { field });
    let limit = mask(bits - 1);
    match enc {
        IntEncoding::Unsigned => {
            if v < 0 {
                out
            } else {
                from_unsigned(v as u64, bits, field)
            }
        }
        IntEncoding::TwosComplement => {
            let lo = -(limit as i128) - 1;
            if (v as i128) < lo || (v as i128) > limit as i128 {
                out
            } else {
                Ok(v as u64 & mask(bits))
            }
        }
        IntEncoding::SignMagnitude | IntEncoding::OnesComplement => {
            let m = v.unsigned_abs();
            if m > limit {
                out
            } else if v >= 0 {
                Ok(m)
            } else if enc == IntEncoding::SignMagnitude {
                Ok((1 << (bits - 1)) | m)
            } else {
                Ok(!m & mask(bits))
            }
        }
    }
}

/// Checks that an unsigned value fits in a field.
///
/// # Arguments
///
/// * `v`     - The value.
/// * `bits`  - The field's size in bits.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The value, unchanged.
///
/// # Errors
///
/// `OutOfRange` if it does not fit in `bits` bits.
pub fn from_unsigned(v: u64, bits: u32, field: &'static str) -> Result<u64> {
    if v > mask(bits) {
        Err(PacketError::OutOfRange { field })
    } else {
        Ok(v)
    }
}

/// Decodes a raw integer as unsigned or signed, as a float.
///
/// # Arguments
///
/// * `raw`  - The raw field.
/// * `bits` - The field's size in bits, 1 to 64.
/// * `enc`  - Its integer encoding.
///
/// # Returns
///
/// The field's value as a double.
pub fn int_to_f64(raw: u64, bits: u32, enc: IntEncoding) -> f64 {
    match enc {
        IntEncoding::Unsigned => raw as f64,
        _ => to_signed(raw, bits, enc) as f64,
    }
}

/// Decodes a BCD field: packed BCD has a decimal digit in every 4 bits,
/// and (unpacked) BCD one in the low 4 bits of every byte, whose high 4
/// bits are zero; the first digit is the most significant.
///
/// # Arguments
///
/// * `raw`    - The raw field.
/// * `bits`   - The field's size in bits.
/// * `packed` - Whether it is packed BCD.
/// * `field`  - The field's name, for errors.
///
/// # Returns
///
/// The field's value.
///
/// # Errors
///
/// `InvalidValue` if a digit is above 9 or an unpacked byte's high bits
/// are not zero.
pub fn bcd_decode(
    raw: u64,
    bits: u32,
    packed: bool,
    field: &'static str,
) -> Result<u64> {
    let width = if packed { 4 } else { 8 };
    let mut v = 0u64;
    let mut shift = bits;
    while shift >= width {
        shift -= width;
        let d = (raw >> shift) & mask(width);
        if d > 9 {
            return Err(PacketError::InvalidValue { field });
        }
        v = v * 10 + d;
    }
    Ok(v)
}

/// Encodes a value as a BCD field, as [`bcd_decode`] decodes it.
///
/// # Arguments
///
/// * `v`      - The value.
/// * `bits`   - The field's size in bits.
/// * `packed` - Whether it is packed BCD.
/// * `field`  - The field's name, for errors.
///
/// # Returns
///
/// The raw field.
///
/// # Errors
///
/// `OutOfRange` unless the field's digits hold the value.
pub fn bcd_encode(
    v: u64,
    bits: u32,
    packed: bool,
    field: &'static str,
) -> Result<u64> {
    let width = if packed { 4 } else { 8 };
    let digits = bits / width;
    if digits < 20 && v >= 10u64.pow(digits) {
        return Err(PacketError::OutOfRange { field });
    }
    let (mut raw, mut v) = (0u64, v);
    for i in 0..digits {
        raw |= (v % 10) << (i * width);
        v /= 10;
    }
    Ok(raw)
}

// --- integers of more than 64 bits -------------------------------------------

/// The bnum crate, whose integers hold values of more than 128 bits.
pub use bnum;
/// An unsigned integer of `N` bytes, least significant first.
pub type Uint<const N: usize> = bnum::Uint<N>;
/// A signed integer of `N` bytes, two's complement.
pub type Int<const N: usize> = bnum::Int<N>;

/// A small number as an unsigned integer of `N` bytes (bnum's From is
/// only for sizes it knows can hold the number).
fn small<const N: usize>(x: u64) -> Uint<N> {
    bnum::cast::CastFrom::cast_from(x)
}

/// The low `k` bits set.
fn wide_mask<const N: usize>(k: u32) -> Uint<N> {
    Uint::<N>::MAX.unbounded_shr(8 * N as u32 - k)
}

/// Converts a raw field of more than 64 bits to its signed value, as
/// [`to_signed`] does.
///
/// # Arguments
///
/// * `raw`  - The raw field.
/// * `bits` - The field's size in bits, 1 to `8 * N`.
/// * `enc`  - Its integer encoding.
///
/// # Returns
///
/// The signed value.
pub fn wide_to_signed<const N: usize>(
    raw: Uint<N>,
    bits: u32,
    enc: IntEncoding,
) -> Int<N> {
    if enc == IntEncoding::Unsigned || !raw.bit(bits - 1) {
        return raw.cast_signed();
    }
    let low = match enc {
        IntEncoding::TwosComplement => {
            let k = 8 * N as u32 - bits;
            return raw.cast_signed().wrapping_shl(k).wrapping_shr(k);
        }
        IntEncoding::SignMagnitude => raw,
        _ => !raw,
    };
    (low & wide_mask(bits - 1)).cast_signed().wrapping_neg()
}

/// Converts a signed value to its raw field of more than 64 bits,
/// checking that it fits, as [`from_signed`] does.
///
/// # Arguments
///
/// * `v`     - The value.
/// * `bits`  - The field's size in bits, 1 to `8 * N`.
/// * `enc`   - Its integer encoding.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The raw field.
///
/// # Errors
///
/// `OutOfRange` if the field cannot hold the value.
pub fn wide_from_signed<const N: usize>(
    v: Int<N>,
    bits: u32,
    enc: IntEncoding,
    field: &'static str,
) -> Result<Uint<N>> {
    let out = Err(PacketError::OutOfRange { field });
    let limit = wide_mask::<N>(bits - 1);
    match enc {
        IntEncoding::Unsigned => {
            if v.is_negative() {
                out
            } else {
                wide_from_unsigned(v.cast_unsigned(), bits, field)
            }
        }
        IntEncoding::TwosComplement => {
            let hi = limit.cast_signed();
            if v > hi
                || v < hi
                    .wrapping_neg()
                    .wrapping_sub(small::<N>(1).cast_signed())
            {
                out
            } else {
                Ok(v.cast_unsigned() & wide_mask(bits))
            }
        }
        _ => {
            let m = v.unsigned_abs();
            if m > limit {
                out
            } else if !v.is_negative() {
                Ok(m)
            } else if enc == IntEncoding::SignMagnitude {
                Ok(m | small::<N>(1).wrapping_shl(bits - 1))
            } else {
                Ok(!m & wide_mask(bits))
            }
        }
    }
}

/// An integer of more than 64 bits as a double, for a calibrator, an
/// algorithm or an alarm: rounded to the nearest, ties to even, and
/// infinite past the largest double.
///
/// # Arguments
///
/// * `x` - The integer: a u128, an i128 or one of bnum's.
///
/// # Returns
///
/// The double, as bnum converts it.
pub fn wide_f64<T>(x: T) -> f64
where
    f64: bnum::cast::CastFrom<T>,
{
    <f64 as bnum::cast::CastFrom<T>>::cast_from(x)
}

/// An integer of more than 64 bits as a u64, for a packet length or
/// checksum field.
///
/// # Arguments
///
/// * `x` - The field's value: a u128 or one of bnum's integers.
///
/// # Returns
///
/// The value, if a u64 holds it, or None.
pub fn fits_u64<T>(x: T) -> Option<u64>
where
    T: Copy + PartialEq + bnum::cast::CastFrom<u64>,
    u64: bnum::cast::CastFrom<T>,
{
    use bnum::cast::CastFrom;
    let small = u64::cast_from(x);
    if T::cast_from(small) == x {
        Some(small)
    } else {
        None
    }
}

/// [`int_to_f64`] for fields of more than 64 bits: rounded to the nearest
/// double, ties to even, as bnum converts.
///
/// # Arguments
///
/// * `raw`  - The raw field.
/// * `bits` - The bits of the field.
/// * `enc`  - Its integer encoding.
///
/// # Returns
///
/// The field's value as a double.
pub fn wide_int_to_f64<const N: usize>(
    raw: Uint<N>,
    bits: u32,
    enc: IntEncoding,
) -> f64 {
    use bnum::cast::As;
    match enc {
        IntEncoding::Unsigned => raw.as_::<f64>(),
        _ => wide_to_signed(raw, bits, enc).as_::<f64>(),
    }
}

/// How a value is rounded to an integer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rounding {
    /// Half away from zero, tcs-xtce's `rounding:half-away`.
    HalfAway,
    /// Half up, towards +infinity, with negatives made 0 for an unsigned
    /// integer, as Java's `Math.round` and Yamcs's calibrators do.
    HalfUp,
    /// Towards zero, as a Java cast does.
    Trunc,
}

/// Rounds a value to an integer.
///
/// # Arguments
///
/// * `x`        - The value.
/// * `mode`     - How.
/// * `unsigned` - Whether the integer is unsigned, which makes a finite
///                negative value 0 with [`Rounding::HalfUp`].
///
/// # Returns
///
/// The integer, as a double; an infinity or NaN stays one.
pub fn rounded(x: f64, mode: Rounding, unsigned: bool) -> f64 {
    match mode {
        Rounding::HalfAway => x.round(),
        Rounding::Trunc => x.trunc(),
        Rounding::HalfUp => {
            if unsigned && x.is_finite() && x < 0.0 {
                return 0.0;
            }
            let i = x.floor();
            if x - i >= 0.5 {
                i + 1.0
            } else {
                i
            }
        }
    }
}

/// [`f64_to_int`] for fields of more than 64 bits: rounds an engineering
/// value to a raw field.
///
/// # Arguments
///
/// * `x`     - The engineering value, after any inverse calibrator.
/// * `bits`  - The bits of the field.
/// * `enc`   - Its integer encoding.
/// * `field` - The field's name, for errors.
/// * `mode`  - How it is rounded.
///
/// # Returns
///
/// The raw field.
///
/// # Errors
///
/// `OutOfRange` unless the field holds the rounded value.
pub fn f64_to_wide<const N: usize>(
    x: f64,
    bits: u32,
    enc: IntEncoding,
    field: &'static str,
    mode: Rounding,
) -> Result<Uint<N>> {
    use bnum::cast::CastFrom;
    let r = rounded(x, mode, enc == IntEncoding::Unsigned);
    // 2 to the power of the bits in N bytes, past any double from 1024.
    let lim = if 8 * N < 1024 {
        2f64.powi(8 * N as i32)
    } else {
        f64::INFINITY
    };
    let out = Err(PacketError::OutOfRange { field });
    if !r.is_finite() {
        return out;
    }
    if enc == IntEncoding::Unsigned {
        if r < 0.0 || r >= lim {
            return out;
        }
        wide_from_unsigned(Uint::<N>::cast_from(r), bits, field)
    } else {
        if r < -lim / 2.0 || r >= lim / 2.0 {
            return out;
        }
        wide_from_signed(Int::<N>::cast_from(r), bits, enc, field)
    }
}

/// Checks that an unsigned value of more than 64 bits fits in a field.
///
/// # Arguments
///
/// * `v`     - The value.
/// * `bits`  - The field's size in bits.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The value, unchanged.
///
/// # Errors
///
/// `OutOfRange` if it does not fit in `bits` bits.
pub fn wide_from_unsigned<const N: usize>(
    v: Uint<N>,
    bits: u32,
    field: &'static str,
) -> Result<Uint<N>> {
    if v > wide_mask(bits) {
        Err(PacketError::OutOfRange { field })
    } else {
        Ok(v)
    }
}

/// Decodes a BCD field of more than 64 bits, as [`bcd_decode`] does.
///
/// # Arguments
///
/// * `raw`    - The raw field.
/// * `bits`   - The field's size in bits.
/// * `packed` - Whether it is packed BCD.
/// * `field`  - The field's name, for errors.
///
/// # Returns
///
/// The field's value.
///
/// # Errors
///
/// `InvalidValue` if a digit is above 9 or an unpacked byte's high bits
/// are not zero.
pub fn wide_bcd_decode<const N: usize>(
    raw: Uint<N>,
    bits: u32,
    packed: bool,
    field: &'static str,
) -> Result<Uint<N>> {
    let width = if packed { 4 } else { 8 };
    let (ten, digit) = (small::<N>(10), wide_mask::<N>(width));
    let mut v = small::<N>(0);
    let mut shift = bits;
    while shift >= width {
        shift -= width;
        let d = raw.unbounded_shr(shift) & digit;
        if d > small(9) {
            return Err(PacketError::InvalidValue { field });
        }
        v = v.wrapping_mul(ten).wrapping_add(d);
    }
    Ok(v)
}

/// Encodes a value as a BCD field of more than 64 bits, as
/// [`bcd_encode`] does.
///
/// # Arguments
///
/// * `v`      - The value.
/// * `bits`   - The field's size in bits.
/// * `packed` - Whether it is packed BCD.
/// * `field`  - The field's name, for errors.
///
/// # Returns
///
/// The raw field.
///
/// # Errors
///
/// `OutOfRange` unless the field's digits hold the value.
pub fn wide_bcd_encode<const N: usize>(
    v: Uint<N>,
    bits: u32,
    packed: bool,
    field: &'static str,
) -> Result<Uint<N>> {
    let width = if packed { 4 } else { 8 };
    let ten = small::<N>(10);
    let (mut raw, mut v) = (small::<N>(0), v);
    for i in 0..bits / width {
        raw = raw | (v % ten).unbounded_shl(i * width);
        v = v / ten;
    }
    // Whatever is left is more than the digits hold.
    if v.is_zero() {
        Ok(raw)
    } else {
        Err(PacketError::OutOfRange { field })
    }
}

/// An integer as one of `M` bytes, so that integers of different types
/// compare.
pub fn widen<const M: usize, T>(x: T) -> Int<M>
where
    Int<M>: bnum::cast::CastFrom<T>,
{
    <Int<M> as bnum::cast::CastFrom<T>>::cast_from(x)
}

/// Writes an unsigned integer of more than 128 bits (so `N` is at least 8)
/// in decimal, without allocating, as bnum formats only with its `alloc`
/// feature.
///
/// # Arguments
///
/// * `v` - The integer.
/// * `f` - Where to write it.
///
/// # Returns
///
/// `Ok(())` once the text is written.
///
/// # Errors
///
/// Any error from `f`.
pub fn write_uint<W: fmt::Write + ?Sized, const N: usize>(
    v: Uint<N>,
    f: &mut W,
) -> fmt::Result {
    // 19 digits at a time, the most significant first.
    let chunk = small::<N>(10_000_000_000_000_000_000);
    let low = |x: Uint<N>| {
        u64::from_le_bytes(x.to_le_bytes()[..8].try_into().unwrap())
    };
    if v < chunk {
        return write!(f, "{}", low(v));
    }
    write_uint(v / chunk, f)?;
    write!(f, "{:019}", low(v % chunk))
}

/// Writes a signed integer of more than 128 bits in decimal, as
/// [`write_uint`] does.
///
/// # Arguments
///
/// * `v` - The integer.
/// * `f` - Where to write it.
///
/// # Returns
///
/// `Ok(())` once the text is written.
///
/// # Errors
///
/// Any error from `f`.
pub fn write_int<W: fmt::Write + ?Sized, const N: usize>(
    v: Int<N>,
    f: &mut W,
) -> fmt::Result {
    if v.is_negative() {
        f.write_char('-')?;
    }
    write_uint(v.unsigned_abs(), f)
}

/// Rounds an engineering value (half away from zero) to a raw integer
/// field.
///
/// # Arguments
///
/// * `x`     - The engineering value, after any inverse calibrator.
/// * `bits`  - The field's size in bits, 1 to 64.
/// * `enc`   - Its integer encoding.
/// * `field` - The field's name, for errors.
/// * `mode`  - How it is rounded.
///
/// # Returns
///
/// The raw field.
///
/// # Errors
///
/// `OutOfRange` unless the value is finite and the field holds it
/// rounded.
pub fn f64_to_int(
    x: f64,
    bits: u32,
    enc: IntEncoding,
    field: &'static str,
    mode: Rounding,
) -> Result<u64> {
    let r = rounded(x, mode, enc == IntEncoding::Unsigned);
    if !r.is_finite() || r.abs() >= 18446744073709551616.0 {
        return Err(PacketError::OutOfRange { field });
    }
    if enc == IntEncoding::Unsigned {
        if r < 0.0 {
            return Err(PacketError::OutOfRange { field });
        }
        from_unsigned(r as u64, bits, field)
    } else {
        if r < -9223372036854775808.0 || r >= 9223372036854775808.0 {
            return Err(PacketError::OutOfRange { field });
        }
        from_signed(r as i64, bits, enc, field)
    }
}

/// Rounds a calibrated value to an integer in a range.
///
/// # Arguments
///
/// * `y`     - The value.
/// * `lo`    - The least integer allowed; one of 0 or more is unsigned.
/// * `lim`   - The integer just past the greatest allowed.
/// * `field` - The field's name, for errors.
/// * `mode`  - How it is rounded.
///
/// # Returns
///
/// The rounded value, from `lo` up to but not including `lim`.
///
/// # Errors
///
/// `OutOfRange` if the rounded value is outside that range or NaN.
pub fn round_to_int(
    y: f64,
    lo: f64,
    lim: f64,
    field: &'static str,
    mode: Rounding,
) -> Result<f64> {
    let r = rounded(y, mode, lo >= 0.0);
    if r >= lo && r < lim {
        Ok(r)
    } else {
        Err(PacketError::OutOfRange { field })
    }
}

// --- floats ------------------------------------------------------------------

/// Converts the bits of an IEEE single or double to its value.
///
/// # Arguments
///
/// * `raw`  - The bits.
/// * `bits` - 32 for a single, anything else for a double.
///
/// # Returns
///
/// The value as a double.
pub fn float_from_raw(raw: u64, bits: u32) -> f64 {
    if bits == 32 {
        f32::from_bits(raw as u32) as f64
    } else {
        f64::from_bits(raw)
    }
}

/// Converts a value to the bits of an IEEE single or double.
///
/// # Arguments
///
/// * `v`    - The value; for a single it is rounded to the nearest.
/// * `bits` - 32 for a single, anything else for a double.
///
/// # Returns
///
/// The bits, in the low 32 for a single.
pub fn float_to_raw(v: f64, bits: u32) -> u64 {
    if bits == 32 {
        (v as f32).to_bits() as u64
    } else {
        v.to_bits()
    }
}

/// A floating-point encoding of XTCE's `FloatDataEncoding`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FloatFormat {
    /// IEEE 754 binary formats: 16, 32, 64, 80 (x87 extended) or 128 bits.
    Ieee,
    /// MIL-STD-1750A: 32 or 48 bits.
    Mil1750a,
    /// DEC (VAX): 32 bits for F_floating, 64 for D_floating.
    Dec,
    /// IBM hexadecimal: 32, 64 or 128 bits.
    Ibm,
    /// TI TMS320C3x: 16, 32 or 40 bits.
    Ti,
}

impl FloatFormat {
    /// Looks up a float encoding by the name the runtimes give it, XTCE's
    /// but for IEEE 754's.
    ///
    /// # Arguments
    ///
    /// * `name` - The name: `IEEE754`, `MILSTD_1750A`, `DEC`, `IBM` or
    ///            `TI`.
    ///
    /// # Returns
    ///
    /// The format, or `None` for a name that is not one.
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "IEEE754" => Self::Ieee,
            "MILSTD_1750A" => Self::Mil1750a,
            "DEC" => Self::Dec,
            "IBM" => Self::Ibm,
            "TI" => Self::Ti,
            _ => return None,
        })
    }
}

/// Shifts an integer right, rounding to the nearest, ties to even.
///
/// # Arguments
///
/// * `m`     - The integer.
/// * `shift` - The bits to shift right; negative shifts left.
///
/// # Returns
///
/// `m / 2**shift` rounded to the nearest integer, ties to even, or
/// `m * 2**-shift` when `shift` is negative.
fn round_shift(m: u128, shift: i32) -> u128 {
    if shift <= 0 {
        return m << (-shift) as u32;
    }
    if shift > 128 {
        return 0;
    }
    let (q, r, half) = if shift == 128 {
        (0, m, 1u128 << 127)
    } else {
        (m >> shift, m & ((1u128 << shift) - 1), 1u128 << (shift - 1))
    };
    q + (r > half || (r == half && q & 1 == 1)) as u128
}

/// Rounds a sign, integer and power of two to the nearest double.
///
/// # Arguments
///
/// * `neg` - Whether the value is negative.
/// * `m`   - Its magnitude, scaled by `2**-e`.
/// * `e`   - The power of two that scales `m`.
///
/// # Returns
///
/// `(-1)**neg * m * 2**e` rounded to the nearest double, ties to even;
/// infinite when too large.
fn to_f64(neg: bool, m: u128, e: i32) -> f64 {
    let sign = if neg { -1.0 } else { 1.0 };
    if m == 0 {
        return 0.0 * sign;
    }
    let top = e + 127 - m.leading_zeros() as i32; // m * 2**e < 2**(top + 1)
    if top > 1023 {
        return f64::INFINITY * sign;
    }
    let mut low = top.max(-1022) - 52;
    let mut q = round_shift(m, low - e);
    if q >> 53 != 0 {
        q >>= 1;
        low += 1;
    }
    let bits = if q >> 52 == 0 {
        q as u64 // subnormal
    } else {
        let biased = low + 52 + 1023;
        if biased >= 2047 {
            return f64::INFINITY * sign;
        }
        ((biased as u64) << 52) | (q as u64 & ((1 << 52) - 1))
    };
    f64::from_bits(bits) * sign
}

/// Splits a double into an integer and a power of two.
///
/// # Arguments
///
/// * `x` - The double, finite and nonzero.
///
/// # Returns
///
/// `(m, e, power)`: `|x| == m * 2**e` with `m` of 53 bits, and whether
/// `|x|` is a power of two.
fn magnitude(x: f64) -> (u128, i32, bool) {
    let b = x.to_bits();
    let exp = ((b >> 52) & 0x7ff) as i32;
    let frac = (b & ((1 << 52) - 1)) as u128;
    let (mut m, mut e) = if exp == 0 {
        (frac, -1074)
    } else {
        (frac | (1 << 52), exp - 1075)
    };
    let shift = m.leading_zeros() as i32 - 75; // to 53 bits
    m <<= shift;
    e -= shift;
    (m, e, m == 1 << 52)
}

fn signed(raw: u128, bits: u32) -> i128 {
    let shift = 128 - bits;
    ((raw << shift) as i128) >> shift
}

/// Gives the layout of an IEEE 754 binary format.
///
/// # Arguments
///
/// * `bits` - The format's size: 16, 32, 64, 80, or anything else for
///            128.
///
/// # Returns
///
/// The exponent's bits, the fraction's bits, and whether the integer
/// bit is explicit (x87 extended).
fn ieee_params(bits: u32) -> (u32, u32, bool) {
    match bits {
        16 => (5, 10, false),
        32 => (8, 23, false),
        64 => (11, 52, false),
        80 => (15, 64, true),
        _ => (15, 112, false),
    }
}

/// Decodes an IEEE 754 binary float.
///
/// # Arguments
///
/// * `raw`  - The field's bits.
/// * `bits` - The format's size, as [`ieee_params`] takes it.
///
/// # Returns
///
/// The value rounded to the nearest double; NaN and infinities are kept.
fn ieee_decode(raw: u128, bits: u32) -> f64 {
    let (ebits, fbits, explicit) = ieee_params(bits);
    let neg = (raw >> (bits - 1)) & 1 == 1;
    let exp = ((raw >> fbits) & ((1 << ebits) - 1)) as i32;
    let mut frac = raw & ((1u128 << fbits) - 1);
    let bias = (1 << (ebits - 1)) - 1;
    if exp == (1 << ebits) - 1 {
        if explicit {
            frac &= (1 << 63) - 1;
        }
        if frac != 0 {
            return f64::NAN;
        }
        return if neg {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        };
    }
    if explicit {
        return to_f64(neg, frac, exp.max(1) - bias - 63);
    }
    if exp == 0 {
        return to_f64(neg, frac, 1 - bias - fbits as i32);
    }
    to_f64(neg, frac | (1 << fbits), exp - bias - fbits as i32)
}

/// Encodes a double as an IEEE 754 binary float, rounding to the nearest,
/// ties to even.
///
/// # Arguments
///
/// * `x`    - The value.
/// * `bits` - The format's size, as [`ieee_params`] takes it.
///
/// # Returns
///
/// The field's bits; values too large become infinite, and NaN a quiet
/// NaN.
fn ieee_encode(x: f64, bits: u32) -> u128 {
    let (ebits, fbits, explicit) = ieee_params(bits);
    let sign = if x.is_sign_negative() {
        1u128 << (bits - 1)
    } else {
        0
    };
    let top = (1u128 << ebits) - 1;
    let integer = if explicit { 1u128 << 63 } else { 0 };
    if x.is_nan() {
        return sign
            | (top << fbits)
            | integer
            | (1u128 << (fbits - 1 - explicit as u32));
    }
    if x.is_infinite() {
        return sign | (top << fbits) | integer;
    }
    if x == 0.0 {
        return sign;
    }
    let bias = (1i32 << (ebits - 1)) - 1;
    let p = (fbits + !explicit as u32) as i32;
    let (m, e, _) = magnitude(x);
    let mut low = (e + 52).max(1 - bias) - (p - 1);
    let mut q = round_shift(m, low - e);
    if q >> p != 0 {
        q >>= 1;
        low += 1;
    }
    if q >> (p - 1) == 0 {
        return sign | q;
    }
    let biased = (low + p - 1 + bias) as u128;
    if biased >= top {
        return sign | (top << fbits) | integer;
    }
    let f = if explicit { q } else { q - (1u128 << fbits) };
    sign | (biased << fbits) | f
}

/// Decodes a MIL-STD-1750A float.
///
/// # Arguments
///
/// * `raw`  - The field's bits.
/// * `bits` - 32, or anything else for the 48-bit format.
///
/// # Returns
///
/// The value rounded to the nearest double.
fn mil1750a_decode(raw: u128, bits: u32) -> f64 {
    let (mant, exp, mbits) = if bits == 32 {
        (raw >> 8, raw & 0xff, 24)
    } else {
        (((raw >> 24) << 16) | (raw & 0xffff), (raw >> 16) & 0xff, 40)
    };
    let mant = signed(mant, mbits);
    let exp = signed(exp, 8) as i32;
    to_f64(mant < 0, mant.unsigned_abs(), exp - (mbits as i32 - 1))
}

/// Encodes a finite double as a MIL-STD-1750A float, rounding to the
/// nearest; values too small to normalize are unnormalized.
///
/// # Arguments
///
/// * `x`     - The value, finite.
/// * `bits`  - 32, or anything else for the 48-bit format.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The field's bits.
///
/// # Errors
///
/// `OutOfRange` if the value is too large for the format.
fn mil1750a_encode(x: f64, bits: u32, field: &'static str) -> Result<u128> {
    let mbits = if bits == 32 { 24 } else { 40 };
    let f = mbits - 1;
    if x == 0.0 {
        return Ok(0);
    }
    let (m, e, power) = magnitude(x);
    let top = e + 52;
    let (mant, exp) = if x > 0.0 {
        let mut exp = top + 1;
        let mut mag = round_shift(m, exp - f - e);
        if mag == 1 << f {
            mag >>= 1;
            exp += 1;
        }
        (mag as i128, exp)
    } else {
        // Negative mantissas are normalized to [-1, -1/2).
        let mut exp = if power { top } else { top + 1 };
        let mut mag = round_shift(m, exp - f - e);
        if mag == 1 << (f - 1) {
            mag = 1 << f;
            exp -= 1;
        }
        (-(mag as i128), exp)
    };
    if exp > 127 {
        return Err(PacketError::OutOfRange { field });
    }
    let (mant, exp) = if exp < -128 {
        // Too small to normalize: unnormalized at the smallest exponent.
        let mag = round_shift(m, -128 - f - e) as i128;
        (if x > 0.0 { mag } else { -mag }, -128)
    } else {
        (mant, exp)
    };
    let mant = (mant as u128) & ((1 << mbits) - 1);
    let exp = (exp as u128) & 0xff;
    Ok(if bits == 32 {
        (mant << 8) | exp
    } else {
        ((mant >> 16) << 24) | (exp << 16) | (mant & 0xffff)
    })
}

/// Decodes a DEC (VAX) F_floating or D_floating float.
///
/// # Arguments
///
/// * `raw`   - The field's bits.
/// * `bits`  - 32 for F_floating, anything else for D_floating.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The value rounded to the nearest double.
///
/// # Errors
///
/// `InvalidValue` for a reserved operand (sign set, exponent zero).
fn dec_decode(raw: u128, bits: u32, field: &'static str) -> Result<f64> {
    let f = if bits == 32 { 23 } else { 55 };
    let neg = raw >> (bits - 1) == 1;
    let exp = ((raw >> f) & 0xff) as i32;
    if exp == 0 {
        if neg {
            return Err(PacketError::InvalidValue { field }); // reserved
        }
        return Ok(0.0);
    }
    let frac = (raw & ((1 << f) - 1)) | (1 << f);
    Ok(to_f64(neg, frac, exp - 129 - f as i32))
}

/// Encodes a finite double as a DEC (VAX) float, rounding to the
/// nearest; values too small for it become zero.
///
/// # Arguments
///
/// * `x`     - The value, finite.
/// * `bits`  - 32 for F_floating, anything else for D_floating.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The field's bits.
///
/// # Errors
///
/// `OutOfRange` if the value is too large for the format.
fn dec_encode(x: f64, bits: u32, field: &'static str) -> Result<u128> {
    let f = if bits == 32 { 23 } else { 55 };
    if x == 0.0 {
        return Ok(0);
    }
    let (m, e, _) = magnitude(x);
    let mut top = e + 52;
    let mut q = round_shift(m, top - f - e);
    if q >> (f + 1) != 0 {
        q >>= 1;
        top += 1;
    }
    let exp = top + 129;
    if exp > 255 {
        return Err(PacketError::OutOfRange { field });
    }
    if exp < 1 {
        return Ok(0);
    }
    let sign = ((x < 0.0) as u128) << (bits - 1);
    Ok(sign | ((exp as u128) << f) | (q - (1 << f)))
}

/// Decodes an IBM hexadecimal float.
///
/// # Arguments
///
/// * `raw`  - The field's bits.
/// * `bits` - The format's size: 32, 64 or 128.
///
/// # Returns
///
/// The value rounded to the nearest double.
fn ibm_decode(raw: u128, bits: u32) -> f64 {
    let neg = raw >> (bits - 1) == 1;
    let hi = if bits == 128 { raw >> 64 } else { raw };
    let exp = ((hi >> (bits.min(64) - 8)) & 0x7f) as i32;
    let (frac, f) = if bits == 128 {
        let m56 = (1u128 << 56) - 1;
        (((hi & m56) << 56) | (raw & m56), 112)
    } else {
        (raw & ((1 << (bits - 8)) - 1), bits as i32 - 8)
    };
    to_f64(neg, frac, 4 * (exp - 64) - f)
}

/// Encodes a finite double as an IBM hexadecimal float, rounding to the
/// nearest; values too small to normalize are unnormalized.
///
/// # Arguments
///
/// * `x`     - The value, finite.
/// * `bits`  - The format's size: 32, 64 or 128.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The field's bits.
///
/// # Errors
///
/// `OutOfRange` if the value is too large for the format.
fn ibm_encode(x: f64, bits: u32, field: &'static str) -> Result<u128> {
    let f = if bits == 128 { 112 } else { bits as i32 - 8 };
    if x == 0.0 {
        return Ok(0);
    }
    let (m, e, _) = magnitude(x);
    let mut h = (e + 52).div_euclid(4) + 1;
    let mut q = round_shift(m, 4 * h - f - e);
    if q >> f != 0 {
        q >>= 4;
        h += 1;
    }
    let mut exp = h + 64;
    if exp > 127 {
        return Err(PacketError::OutOfRange { field });
    }
    if exp < 0 {
        // Too small to normalize: unnormalized at the smallest exponent.
        exp = 0;
        q = round_shift(m, -256 - f - e);
    }
    let sign = (x < 0.0) as u128;
    if bits != 128 {
        return Ok((sign << (bits - 1)) | ((exp as u128) << f) | q);
    }
    // The low half has the sign, and a characteristic 14 less (modulo 128).
    let m56 = (1u128 << 56) - 1;
    let hi = (sign << 63) | ((exp as u128) << 56) | (q >> 56);
    let lo = (sign << 63) | ((((exp - 14) & 0x7f) as u128) << 56) | (q & m56);
    Ok((hi << 64) | lo)
}

/// Gives the layout of a TI TMS320C3x float.
///
/// # Arguments
///
/// * `bits` - The format's size: 16, 32, or anything else for 40.
///
/// # Returns
///
/// The exponent's bits and the fraction's bits.
fn ti_params(bits: u32) -> (u32, u32) {
    match bits {
        16 => (4, 11),
        32 => (8, 23),
        _ => (8, 31),
    }
}

/// Decodes a TI TMS320C3x float.
///
/// # Arguments
///
/// * `raw`  - The field's bits.
/// * `bits` - The format's size, as [`ti_params`] takes it.
///
/// # Returns
///
/// The value rounded to the nearest double; the least exponent is zero.
fn ti_decode(raw: u128, bits: u32) -> f64 {
    let (ebits, f) = ti_params(bits);
    let exp = signed(raw >> (f + 1), ebits) as i32;
    if exp == -(1 << (ebits - 1)) {
        return 0.0;
    }
    let frac = raw & ((1 << f) - 1);
    if (raw >> f) & 1 == 1 {
        to_f64(true, (2u128 << f) - frac, exp - f as i32)
    } else {
        to_f64(false, (1u128 << f) | frac, exp - f as i32)
    }
}

/// Encodes a finite double as a TI TMS320C3x float, rounding to the
/// nearest; values too small for it become zero.
///
/// # Arguments
///
/// * `x`     - The value, finite.
/// * `bits`  - The format's size, as [`ti_params`] takes it.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The field's bits.
///
/// # Errors
///
/// `OutOfRange` if the value is too large for the format.
fn ti_encode(x: f64, bits: u32, field: &'static str) -> Result<u128> {
    let (ebits, f) = ti_params(bits);
    let lo = -(1i32 << (ebits - 1)); // the exponent of zero
    let emask = (1u128 << ebits) - 1;
    let zero = ((lo as u128) & emask) << (f + 1);
    if x == 0.0 {
        return Ok(zero);
    }
    let (m, e, power) = magnitude(x);
    let top = e + 52;
    let fi = f as i32;
    let (sign, frac, exp) = if x > 0.0 {
        let mut exp = top;
        let mut q = round_shift(m, exp - fi - e);
        if q >> (f + 1) != 0 {
            q >>= 1;
            exp += 1;
        }
        (0u128, q - (1 << f), exp)
    } else {
        // |x| / 2**exp is in (1, 2]: x == (-2 + frac) * 2**exp.
        let mut exp = if power { top - 1 } else { top };
        let mut q = round_shift(m, exp - fi - e);
        if q == 1 << f {
            exp -= 1;
            q = 2 << f;
        }
        (1u128, (2u128 << f) - q, exp)
    };
    if exp > -lo - 1 {
        return Err(PacketError::OutOfRange { field });
    }
    if exp <= lo {
        return Ok(zero);
    }
    Ok((((exp as u128) & emask) << (f + 1)) | (sign << f) | frac)
}

/// Decodes a float field, rounding to the nearest double.
///
/// # Arguments
///
/// * `fmt`   - The field's float format.
/// * `bits`  - The field's size in bits, one the format has.
/// * `raw`   - The field's bits.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The field's value.
///
/// # Errors
///
/// `InvalidValue` for a DEC reserved operand.
pub fn float_decode(
    fmt: FloatFormat,
    bits: u32,
    raw: u128,
    field: &'static str,
) -> Result<f64> {
    Ok(match fmt {
        FloatFormat::Ieee => ieee_decode(raw, bits),
        FloatFormat::Mil1750a => mil1750a_decode(raw, bits),
        FloatFormat::Dec => return dec_decode(raw, bits, field),
        FloatFormat::Ibm => ibm_decode(raw, bits),
        FloatFormat::Ti => ti_decode(raw, bits),
    })
}

/// Encodes the float field nearest a value (ties to even), as
/// [`float_decode`] reads it.  IEEE formats overflow to infinity; the
/// others, which have no infinity or NaN, encode values too small for
/// them as zero.
///
/// # Arguments
///
/// * `fmt`   - The field's float format.
/// * `bits`  - The field's size in bits, one the format has.
/// * `x`     - The value.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The field's bits.
///
/// # Errors
///
/// `OutOfRange`, for formats other than IEEE, for infinities, NaN and
/// values too large for the format.
pub fn float_encode(
    fmt: FloatFormat,
    bits: u32,
    x: f64,
    field: &'static str,
) -> Result<u128> {
    if fmt == FloatFormat::Ieee {
        return Ok(ieee_encode(x, bits));
    }
    if !x.is_finite() {
        return Err(PacketError::OutOfRange { field });
    }
    match fmt {
        FloatFormat::Mil1750a => mil1750a_encode(x, bits, field),
        FloatFormat::Dec => dec_encode(x, bits, field),
        FloatFormat::Ibm => ibm_encode(x, bits, field),
        _ => ti_encode(x, bits, field),
    }
}

// --- calibrators -------------------------------------------------------------

/// Evaluates a polynomial calibrator.
///
/// # Arguments
///
/// * `x`     - The value to calibrate.
/// * `terms` - The polynomial as (coefficient, exponent) terms.
///
/// # Returns
///
/// The sum of the terms at `x`.
pub fn polynomial(x: f64, terms: &[(f64, i32)]) -> f64 {
    let mut y = 0.0;
    for &(c, e) in terms {
        y += match e {
            0 => c,
            1 => c * x,
            _ => c * x.powf(e as f64),
        };
    }
    y
}

/// Inverts a polynomial calibrator of degree one.
pub fn polynomial_inverse(y: f64, intercept: f64, slope: f64) -> f64 {
    (y - intercept) / slope
}

fn lerp(x: f64, (x0, y0): (f64, f64), (x1, y1): (f64, f64)) -> f64 {
    y0 + (x - x0) * (y1 - y0) / (x1 - x0)
}

/// Evaluates a spline calibrator of order 0 or 1.
///
/// # Arguments
///
/// * `x`           - The raw value.
/// * `points`      - The (raw, calibrated) points, sorted by raw.
/// * `order`       - 0 for steps, anything else for straight lines.
/// * `extrapolate` - Whether values outside the points extend the first
///                   or last segment.
/// * `field`       - The field's name, for errors.
///
/// # Returns
///
/// The calibrated value.
///
/// # Errors
///
/// `Calibration` if `x` is outside the points and `extrapolate` is
/// false.
///
/// # Panics
///
/// Can panic if `points` has fewer than two points, which XTCE does not
/// allow.
pub fn spline(
    x: f64,
    points: &[(f64, f64)],
    order: u32,
    extrapolate: bool,
    field: &'static str,
) -> Result<f64> {
    let n = points.len();
    let (first, last) = (points[0], points[n - 1]);
    if x < first.0 || x > last.0 {
        if !extrapolate {
            return Err(PacketError::Calibration { field });
        }
        if order == 0 {
            return Ok(if x < first.0 { first.1 } else { last.1 });
        }
        return Ok(if x < first.0 {
            lerp(x, first, points[1])
        } else {
            lerp(x, points[n - 2], last)
        });
    }
    for i in 0..n - 1 {
        if x < points[i + 1].0 {
            return Ok(if order == 0 {
                points[i].1
            } else {
                lerp(x, points[i], points[i + 1])
            });
        }
    }
    Ok(last.1)
}

/// Evaluates a spline whose segments have their own orders: the segment
/// from point `i` has order `orders[i]`, and one of order k interpolates
/// through k + 1 points, starting at point `i` or as close after it as
/// the points allow.  Outside the points, the first or last segment
/// extrapolates.
///
/// # Arguments
///
/// * `x`           - The raw value.
/// * `points`      - The (raw, calibrated) points, sorted by raw.
/// * `orders`      - The order of the segment from each point.
/// * `extrapolate` - Whether values outside the points are allowed.
/// * `field`       - The field's name, for errors.
///
/// # Returns
///
/// The calibrated value.
///
/// # Errors
///
/// `Calibration` if `x` is outside the points and `extrapolate` is
/// false.
///
/// # Panics
///
/// Can panic if `points` has fewer than two points, which XTCE does not
/// allow.
pub fn spline_orders(
    x: f64,
    points: &[(f64, f64)],
    orders: &[u32],
    extrapolate: bool,
    field: &'static str,
) -> Result<f64> {
    let n = points.len();
    if (x < points[0].0 || x > points[n - 1].0) && !extrapolate {
        return Err(PacketError::Calibration { field });
    }
    let mut i = 0;
    while i + 2 < n && x >= points[i + 1].0 {
        i += 1;
    }
    let k = orders[i] as usize;
    if k == 0 {
        return Ok(if x >= points[n - 1].0 {
            points[n - 1].1
        } else {
            points[i].1
        });
    }
    let k = k.min(n - 1);
    let j = i.min(n - 1 - k);
    let mut y = 0.0;
    for m in j..=j + k {
        let mut t = points[m].1;
        for q in j..=j + k {
            if q != m {
                t *= (x - points[q].0) / (points[m].0 - points[q].0);
            }
        }
        y += t;
    }
    Ok(y)
}

/// An operator of a MathOperationCalibrator, for [`math`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MathOperator {
    Div,
    Mod,
    Pow,
    RevPow,
    Ln,
    Log10,
    Exp,
    Inv,
    Factorial,
    Tan,
    Cos,
    Sin,
    Atan,
    Atan2,
    Acos,
    Asin,
    Tanh,
    Cosh,
    Sinh,
    Atanh,
    Acosh,
    Asinh,
    Shl,
    Shr,
    BitAnd,
    BitOr,
    BitXor,
    BitNot,
    And,
    Or,
    Not,
    Abs,
    EuclidDiv,
    Trunc,
    Gt,
    Ge,
    Lt,
    Le,
    Eq,
    Ne,
    Min,
    Max,
}

impl MathOperator {
    /// Looks up a MathOperationCalibrator operator by its XTCE symbol.
    ///
    /// # Arguments
    ///
    /// * `name` - The symbol, such as `y^x`.
    ///
    /// # Returns
    ///
    /// The operator, or `None` for a symbol that is not one.
    pub fn from_name(name: &str) -> Option<Self> {
        use MathOperator::*;
        Some(match name {
            "/" => Div,
            "%" => Mod,
            "^" => Pow,
            "y^x" => RevPow,
            "ln" => Ln,
            "log" => Log10,
            "e^x" => Exp,
            "1/x" => Inv,
            "x!" => Factorial,
            "tan" => Tan,
            "cos" => Cos,
            "sin" => Sin,
            "atan" => Atan,
            "atan2" => Atan2,
            "acos" => Acos,
            "asin" => Asin,
            "tanh" => Tanh,
            "cosh" => Cosh,
            "sinh" => Sinh,
            "atanh" => Atanh,
            "acosh" => Acosh,
            "asinh" => Asinh,
            "<<" => Shl,
            ">>" => Shr,
            "&" => BitAnd,
            "|" => BitOr,
            "xor" => BitXor,
            "~" => BitNot,
            "&&" => And,
            "||" => Or,
            "!" => Not,
            "abs" => Abs,
            "div" => EuclidDiv,
            "int" => Trunc,
            ">" => Gt,
            ">=" => Ge,
            "<" => Lt,
            "<=" => Le,
            "==" => Eq,
            "!=" => Ne,
            "min" => Min,
            "max" => Max,
            _ => return None,
        })
    }
}

// Rust's standard library computes these three with its own formulas,
// which differ from the C library's in the last bit.  CORE-MATH's are
// correctly rounded, as the C library's are where it uses CORE-MATH (glibc
// from 2.43), so the result is the same on every platform.  Every other
// function of `math` calls the C library already.
use core_math::{acosh, asinh, atanh};

/// Truncates a double to a 64-bit integer.
///
/// # Arguments
///
/// * `x` - The double.
///
/// # Returns
///
/// `x` truncated, or `None` if it is not finite or an i64 can't hold it.
fn to_i64(x: f64) -> Option<i64> {
    if x.is_finite()
        && (-9223372036854775808.0..9223372036854775808.0).contains(&x)
    {
        Some(x.trunc() as i64)
    } else {
        None
    }
}

/// Converts a boolean to the double a calibrator uses for it.
///
/// # Arguments
///
/// * `b` - The boolean.
///
/// # Returns
///
/// 1.0 for true, 0.0 for false.
fn truth(b: bool) -> f64 {
    if b {
        1.0
    } else {
        0.0
    }
}

/// Applies a MathOperationCalibrator operator, identically in every
/// runtime.  `+`, `-` and `*` are written as plain arithmetic.
///
/// # Arguments
///
/// * `op` - The operator.
/// * `a`  - The first operand.
/// * `b`  - The second operand, ignored by unary operators.
///
/// # Returns
///
/// The result; NaN where the operation has no value (such as a
/// bitwise operator on a value an i64 can't hold).
pub fn math(op: MathOperator, a: f64, b: f64) -> f64 {
    use MathOperator::*;
    match op {
        Div => a / b,
        Mod => {
            let mut m = if b != 0.0 && a.is_finite() {
                a % b
            } else {
                f64::NAN
            };
            if m != 0.0 && (m < 0.0) != (b < 0.0) {
                m += b;
            }
            m
        }
        EuclidDiv => {
            if b == 0.0 || !a.is_finite() || !b.is_finite() {
                return f64::NAN;
            }
            let mut r = a % b;
            if r < 0.0 {
                r += b.abs();
            }
            ((a - r) / b).round()
        }
        Pow => a.powf(b),
        RevPow => b.powf(a),
        Ln => a.ln(),
        Log10 => a.log10(),
        Exp => a.exp(),
        Inv => 1.0 / a,
        Factorial => {
            if !(a >= 0.0) || a != a.floor() {
                return f64::NAN;
            }
            if a > 170.0 {
                return f64::INFINITY;
            }
            let mut r = 1.0;
            for i in 2..=(a as u32) {
                r *= i as f64;
            }
            r
        }
        Tan => a.tan(),
        Cos => a.cos(),
        Sin => a.sin(),
        Atan => a.atan(),
        Atan2 => b.atan2(a),
        Acos => a.acos(),
        Asin => a.asin(),
        Tanh => a.tanh(),
        Cosh => a.cosh(),
        Sinh => a.sinh(),
        Atanh => atanh(a),
        Acosh => acosh(a),
        Asinh => asinh(a),
        Abs => a.abs(),
        Trunc => a.trunc(),
        Not => truth(a == 0.0),
        And => truth(a != 0.0 && b != 0.0),
        Or => truth(a != 0.0 || b != 0.0),
        Gt => truth(a > b),
        Ge => truth(a >= b),
        Lt => truth(a < b),
        Le => truth(a <= b),
        Eq => truth(a == b),
        Ne => truth(a != b),
        Min => {
            if b < a {
                b
            } else {
                a
            }
        }
        Max => {
            if b > a {
                b
            } else {
                a
            }
        }
        BitNot => to_i64(a).map_or(f64::NAN, |i| !i as f64),
        _ => match (to_i64(a), to_i64(b)) {
            (Some(i), Some(j)) => match op {
                Shl | Shr if !(0..64).contains(&j) => f64::NAN,
                Shl => i.wrapping_shl(j as u32) as f64,
                Shr => (i >> j) as f64,
                BitAnd => (i & j) as f64,
                BitOr => (i | j) as f64,
                _ => (i ^ j) as f64,
            },
            _ => f64::NAN,
        },
    }
}

/// Inverts a linear spline whose calibrated values are strictly monotonic.
///
/// # Arguments
///
/// * `y`           - The calibrated value.
/// * `points`      - The spline's (raw, calibrated) points.
/// * `extrapolate` - Whether values outside the points extend the first
///                   or last segment.
/// * `field`       - The field's name, for errors.
///
/// # Returns
///
/// The raw value.
///
/// # Errors
///
/// `Calibration` if `y` is outside the points and `extrapolate` is
/// false.
///
/// # Panics
///
/// Can panic if `points` has fewer than two points, which XTCE does not
/// allow.
pub fn spline_inverse(
    y: f64,
    points: &[(f64, f64)],
    extrapolate: bool,
    field: &'static str,
) -> Result<f64> {
    let n = points.len();
    let flip = |(a, b): (f64, f64)| (b, a);
    for i in 0..n - 1 {
        let (a, b) = (points[i].1, points[i + 1].1);
        if (a <= y && y <= b) || (b <= y && y <= a) {
            return Ok(lerp(y, flip(points[i]), flip(points[i + 1])));
        }
    }
    if !extrapolate {
        return Err(PacketError::Calibration { field });
    }
    let increasing = points[n - 1].1 > points[0].1;
    let before = (y < points[0].1) == increasing;
    Ok(if before {
        lerp(y, flip(points[0]), flip(points[1]))
    } else {
        lerp(y, flip(points[n - 2]), flip(points[n - 1]))
    })
}

// --- sizes from other fields -------------------------------------------------

/// Computes a size or count that another field gives (an XTCE
/// `DynamicValue`): `(slope * x + intercept) / unit`.
///
/// # Arguments
///
/// * `x`         - The other field's value.
/// * `slope`     - The linear adjustment's slope.
/// * `intercept` - The linear adjustment's intercept.
/// * `unit`      - 8 for a size in bits used in whole bytes, otherwise 1.
/// * `max`       - The largest size or count allowed.
/// * `field`     - The sized field's name, for errors.
///
/// # Returns
///
/// The size or count.
///
/// # Errors
///
/// `BadSize` unless the result is a whole number from 0 to `max`.
pub fn dynamic_size(
    x: f64,
    slope: f64,
    intercept: f64,
    unit: u32,
    max: usize,
    field: &'static str,
) -> Result<usize> {
    let y = slope * x + intercept;
    let unit = unit as f64;
    if !(y >= 0.0)
        || y.fract() != 0.0
        || (y / unit).fract() != 0.0
        || y / unit > max as f64
    {
        return Err(PacketError::BadSize { field });
    }
    Ok((y / unit) as usize)
}

/// Measures an entry of `count` pieces, for a location from an end.
///
/// # Arguments
///
/// * `count` - How many pieces it has.
/// * `each`  - The bits of each piece.
/// * `gap`   - The bits between each two pieces.
///
/// # Returns
///
/// Its bits: none for no pieces.
pub fn span_bits(count: usize, each: usize, gap: usize) -> usize {
    if count == 0 {
        0
    } else {
        count * each + (count - 1) * gap
    }
}

/// Element `i` of `v`, an array whose count another field gives.  Fails with
/// `BadSize`, naming `field`, if `v` has no element `i`.
pub fn element<'a, T>(
    v: &'a [T],
    i: usize,
    field: &'static str,
) -> Result<&'a T> {
    v.get(i).ok_or(PacketError::BadSize { field })
}

/// Gives an element of a multi-dimensional array whose count varies in a
/// dimension after the first.
///
/// # Arguments
///
/// * `v`      - The array, flattened.
/// * `i`      - The element's index apart from the varying dimension.
/// * `stride` - What one step in the varying dimension adds to `i`, as
///              a multiple of that dimension's count.
/// * `per`    - The elements for each step of the varying dimension, so
///              that it has `d = v.len() / per` steps.
/// * `need`   - The least `d` the reference needs.
/// * `field`  - The array's name, for errors.
///
/// # Returns
///
/// Element `i + stride * d` of `v`.
///
/// # Errors
///
/// `BadSize` unless `d` is at least `need` and `v` has that element.
pub fn element_at<'a, T>(
    v: &'a [T],
    i: usize,
    stride: usize,
    per: usize,
    need: usize,
    field: &'static str,
) -> Result<&'a T> {
    let d = v.len() / per;
    if d < need {
        return Err(PacketError::BadSize { field });
    }
    v.get(i + stride * d).ok_or(PacketError::BadSize { field })
}

/// Checks a RepeatEntry count, which XTCE says "must be positive".
///
/// # Arguments
///
/// * `n`     - The count.
/// * `field` - The repeated field's name, for errors.
///
/// # Returns
///
/// `n`.
///
/// # Errors
///
/// `BadSize` if `n` is 0.
pub fn positive(n: usize, field: &'static str) -> Result<usize> {
    if n == 0 {
        return Err(PacketError::BadSize { field });
    }
    Ok(n)
}

/// Computes the value of the field that gives a size or count (the
/// inverse of [`dynamic_size`] followed by multiplying by `factor`), for
/// encoding a field computed from the length of the value it sizes.
///
/// # Arguments
///
/// * `n`         - The size or count.
/// * `slope`     - The linear adjustment's slope.
/// * `intercept` - The linear adjustment's intercept.
/// * `unit`      - 8 for a size in bits used in whole bytes, otherwise 1.
/// * `factor`    - What the decoded size or count is multiplied by.
/// * `field`     - The sized value's name, for errors.
///
/// # Returns
///
/// The source field's value.
///
/// # Errors
///
/// `BadSize` when no whole number gives exactly `n`.
pub fn size_source(
    n: usize,
    slope: f64,
    intercept: f64,
    unit: u32,
    factor: usize,
    field: &'static str,
) -> Result<i64> {
    let bad = PacketError::BadSize { field };
    if n % factor != 0 {
        return Err(bad);
    }
    let y = ((n / factor) as f64) * unit as f64;
    let v = (y - intercept) / slope;
    if !(v.abs() < 9.2e18) {
        return Err(bad);
    }
    let x = (v + 0.5).floor();
    // Accept only a value that decoding maps back to exactly `n`.
    if slope * x + intercept != y {
        return Err(bad);
    }
    Ok(x as i64)
}

// --- strings -----------------------------------------------------------------

/// A character set of XTCE's `StringDataEncoding`.  XTCE's UTF-16 and
/// UTF-32 start with a byte order mark and are read in the byte order it
/// gives; they are written big endian, or little endian for the `BomLe`
/// ones (a `leastSignificantByteFirst` byte order).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Charset {
    /// UTF-8.
    Utf8,
    /// US-ASCII.
    Ascii,
    /// ISO-8859-1.
    Latin1,
    /// Windows-1252.
    Windows1252,
    /// UTF-16, with a byte order mark, written big endian.
    Utf16,
    /// UTF-16, with a byte order mark, written little endian.
    Utf16BomLe,
    /// UTF-16BE.
    Utf16Be,
    /// UTF-16LE.
    Utf16Le,
    /// UTF-32, with a byte order mark, written big endian.
    Utf32,
    /// UTF-32, with a byte order mark, written little endian.
    Utf32BomLe,
    /// UTF-16 as Java reads and writes it, for `--resolve-open
    /// byte-order-mark:yamcs`: written big endian after a byte order mark,
    /// read in the order a mark gives, or big endian without one.
    Utf16Java,
    /// UTF-32 as Java reads and writes it: written big endian with no
    /// byte order mark, read in the order a mark gives, or big endian
    /// without one.
    Utf32Java,
    /// UTF-32BE.
    Utf32Be,
    /// UTF-32LE.
    Utf32Le,
}

impl Charset {
    /// Looks up a string encoding by the name the runtimes give it: XTCE's,
    /// or for the byte order mark's variants `UTF-16/LE` and `UTF-32/LE`
    /// (little endian after the mark) and `UTF-16/J` and `UTF-32/J`
    /// (Java's, whose mark is optional).
    ///
    /// # Arguments
    ///
    /// * `name` - The name, such as `UTF-8`.
    ///
    /// # Returns
    ///
    /// The encoding, or `None` for a name that is not one.
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "UTF-8" => Self::Utf8,
            "US-ASCII" => Self::Ascii,
            "ISO-8859-1" => Self::Latin1,
            "Windows-1252" => Self::Windows1252,
            "UTF-16" => Self::Utf16,
            "UTF-16/LE" => Self::Utf16BomLe,
            "UTF-16BE" => Self::Utf16Be,
            "UTF-16LE" => Self::Utf16Le,
            "UTF-32" => Self::Utf32,
            "UTF-32/LE" => Self::Utf32BomLe,
            "UTF-16/J" => Self::Utf16Java,
            "UTF-32/J" => Self::Utf32Java,
            "UTF-32BE" => Self::Utf32Be,
            "UTF-32LE" => Self::Utf32Le,
            _ => return None,
        })
    }

    /// Gives the bytes in one code unit.
    ///
    /// # Returns
    ///
    /// 1, 2 or 4.
    pub fn unit(self) -> usize {
        match self {
            Charset::Utf16
            | Charset::Utf16BomLe
            | Charset::Utf16Java
            | Charset::Utf16Be
            | Charset::Utf16Le => 2,
            Charset::Utf32
            | Charset::Utf32BomLe
            | Charset::Utf32Java
            | Charset::Utf32Be
            | Charset::Utf32Le => 4,
            _ => 1,
        }
    }

    /// Tells whether text in the set must start with a byte order mark.
    ///
    /// # Returns
    ///
    /// Whether it must: XTCE's UTF-16 and UTF-32.
    pub fn has_bom(self) -> bool {
        matches!(
            self,
            Charset::Utf16
                | Charset::Utf16BomLe
                | Charset::Utf32
                | Charset::Utf32BomLe
        )
    }

    /// Tells whether text in the set may start with a byte order mark,
    /// which then gives its byte order, as Java's UTF-16 and UTF-32 may.
    ///
    /// # Returns
    ///
    /// Whether it may, though it need not.
    pub fn optional_bom(self) -> bool {
        matches!(self, Charset::Utf16Java | Charset::Utf32Java)
    }

    /// Tells whether text in the set is written with a byte order mark.
    ///
    /// # Returns
    ///
    /// Whether it is.
    pub fn writes_bom(self) -> bool {
        self.has_bom() || self == Charset::Utf16Java
    }

    /// Tells whether text in the set is written little endian.
    ///
    /// # Returns
    ///
    /// Whether it is.
    pub fn little(self) -> bool {
        matches!(
            self,
            Charset::Utf16Le
                | Charset::Utf16BomLe
                | Charset::Utf32Le
                | Charset::Utf32BomLe
        )
    }
}

/// Unicode code points of Windows-1252 bytes 0x80 to 0x9f; 0 for the five
/// bytes it leaves undefined.
const WINDOWS_1252: [u16; 32] = [
    0x20ac, 0, 0x201a, 0x0192, 0x201e, 0x2026, 0x2020, 0x2021, 0x02c6, 0x2030,
    0x0160, 0x2039, 0x0152, 0, 0x017d, 0, 0, 0x2018, 0x2019, 0x201c, 0x201d,
    0x2022, 0x2013, 0x2014, 0x02dc, 0x2122, 0x0161, 0x203a, 0x0153, 0, 0x017e,
    0x0178,
];

/// Layout of a string field.  At most one of `terminator` and
/// `size_tag_bits` is set; a fixed size with neither (`size_tag_bits` 0) is
/// the string's own: all of its bytes, zeros too.
#[derive(Debug, Clone, Copy)]
pub struct StringSpec<'a> {
    /// Bits the field always occupies, or `None` for variable-size strings.
    pub fixed_bits: Option<usize>,
    /// Upper bound on the bits the field occupies.
    pub max_bits: usize,
    /// The bytes that end the string, found only where a code unit starts.
    pub terminator: Option<&'a [u8]>,
    pub size_tag_bits: u32,
    pub charset: Charset,
}

impl<'a> StringSpec<'a> {
    /// Makes the spec of a string whose size another field gives.
    ///
    /// # Arguments
    ///
    /// * `bytes` - The bytes the string occupies.
    ///
    /// # Returns
    ///
    /// This spec, but occupying exactly `bytes` bytes.
    pub fn sized(&self, bytes: usize) -> StringSpec<'a> {
        StringSpec {
            fixed_bits: Some(bytes * 8),
            max_bits: bytes * 8,
            ..*self
        }
    }
}

/// Whether `n` bytes after a `tag`-bit size tag fit in `bits` bits.  Avoids
/// `n * 8`, which can overflow `usize` for a size tag read from a packet.
fn fits(n: u64, tag: u32, bits: usize) -> bool {
    let tag = tag as usize;
    tag <= bits && n <= ((bits - tag) / 8) as u64
}

/// The first position of `term` in `b` that starts a code unit of `unit`
/// bytes.
fn find_unit(b: &[u8], term: &[u8], unit: usize) -> Option<usize> {
    (0..=b.len().checked_sub(term.len())?)
        .step_by(unit)
        .find(|&i| &b[i..i + term.len()] == term)
}

/// Reads a string field.
///
/// # Arguments
///
/// * `r`     - The reader, at the field.
/// * `spec`  - The field's layout.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The string, without its terminator or size tag.
///
/// # Errors
///
/// `Truncated` if the packet ends first, `TooLong` if the string is
/// longer than its encoding allows, and `InvalidString` if its bytes are
/// not valid in its character set or not valid UTF-8.
pub fn read_string(
    r: &mut BitReader<'_>,
    spec: &StringSpec,
    field: &'static str,
) -> Result<String> {
    let mut wire = Vec::new();
    let mut out = String::new();
    read_string_into(r, spec, &mut wire, &mut out, field)?;
    Ok(out)
}

/// Reads a string field, as [`read_string`] does, into storage the
/// caller keeps, which it allocates nothing for when the storage has room
/// for the field: a program that reads many packets can then read
/// without allocating.
///
/// # Arguments
///
/// * `r`     - The reader, at the field.
/// * `spec`  - How the string is encoded.
/// * `wire`  - Storage for the field's bytes as they are on the wire; what
///             it held is replaced.
/// * `out`   - Where the text goes, as UTF-8; what it held is replaced, and it
///             is left empty if reading fails.
/// * `field` - The field's name, for errors.
///
/// # Errors
///
/// As [`read_string`]'s.
pub fn read_string_into(
    r: &mut BitReader<'_>,
    spec: &StringSpec,
    wire: &mut Vec<u8>,
    out: &mut String,
    field: &'static str,
) -> Result<()> {
    wire.clear();
    let mut b = std::mem::take(out).into_bytes();
    b.clear();
    let got = read_wire(r, spec, wire, field)
        .and_then(|()| decode_text(spec.charset, wire, &mut b, field));
    let bad = got.is_err() || std::str::from_utf8(&b).is_err();
    if bad {
        b.clear();
    }
    // The bytes are UTF-8 now, or none, so this keeps their storage.
    *out = String::from_utf8(b).unwrap_or_default();
    match got {
        Err(e) => Err(e),
        Ok(()) if bad => Err(PacketError::InvalidString { field }),
        Ok(()) => Ok(()),
    }
}

/// Reads a string field, as [`read_string`] does, into a string of at
/// most `N` bytes, from at most `W` bytes on the wire.
///
/// # Arguments
///
/// * `r`     - The reader, at the field.
/// * `spec`  - The field's layout.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The string, without its terminator or size tag.
///
/// # Errors
///
/// As [`read_string`], and `TooLong` if the string does not fit in `N`
/// bytes or `W` bytes on the wire.
pub fn read_fixed_string<const N: usize, const W: usize>(
    r: &mut BitReader<'_>,
    spec: &StringSpec,
    field: &'static str,
) -> Result<FixedString<N>> {
    let mut wire = FixedBytes::<W>::new();
    read_wire(r, spec, &mut wire, field)?;
    let mut b = FixedBytes::new();
    decode_text(spec.charset, &wire, &mut b, field)?;
    FixedString::from_utf8(b).map_err(|_| PacketError::InvalidString { field })
}

/// Reads the bytes of a string's content, before its terminator, and
/// moves past the whole field.
///
/// # Arguments
///
/// * `r`     - The reader, at the field.
/// * `spec`  - The field's layout.
/// * `b`     - Where to append the content's bytes.
/// * `field` - The field's name, for errors.
///
/// # Errors
///
/// `Truncated` if the packet ends first, and `TooLong` if the size tag
/// or the bytes before the terminator pass the field's size or `b`'s
/// capacity.
fn read_wire<S: ByteSink>(
    r: &mut BitReader<'_>,
    spec: &StringSpec,
    b: &mut S,
    field: &'static str,
) -> Result<()> {
    let start = r.position();
    let unit = spec.charset.unit();
    match (spec.fixed_bits, spec.terminator) {
        (Some(bits), Some(term)) => {
            r.bytes_into(bits / 8, b, field)?;
            if let Some(i) = find_unit(b.bytes(), term, unit) {
                b.truncate(i);
            }
        }
        (Some(bits), None) if spec.size_tag_bits == 0 => {
            // Neither a terminator nor a size tag: the whole field.
            r.bytes_into(bits / 8, b, field)?;
        }
        (Some(bits), None) => {
            let n = r.tag(spec.size_tag_bits, field)?;
            if !fits(n, spec.size_tag_bits, bits) {
                return Err(PacketError::TooLong { field });
            }
            r.bytes_into(n as usize, b, field)?;
            r.seek(start, bits as i64, field)?;
        }
        (None, Some(term)) => loop {
            if (b.len() + unit) * 8 > spec.max_bits {
                return Err(PacketError::TooLong { field });
            }
            r.bytes_into(unit, b, field)?;
            if let Some(k) = b.len().checked_sub(term.len()) {
                if k % unit == 0 && &b.bytes()[k..] == term {
                    b.truncate(k);
                    break;
                }
            }
        },
        (None, None) => {
            let n = r.tag(spec.size_tag_bits, field)?;
            if !fits(n, spec.size_tag_bits, spec.max_bits) {
                return Err(PacketError::TooLong { field });
            }
            r.bytes_into(n as usize, b, field)?;
        }
    }
    Ok(())
}

fn push_char<S: ByteSink>(
    out: &mut S,
    c: Option<char>,
    field: &'static str,
) -> Result<()> {
    let c = c.ok_or(PacketError::InvalidString { field })?;
    let mut buf = [0u8; 4];
    out.append(c.encode_utf8(&mut buf).as_bytes(), field)
}

/// Converts a string's bytes in its character set to UTF-8.  XTCE's
/// UTF-16 and UTF-32 must start with a byte order mark, which gives the
/// byte order of the rest.
///
/// # Arguments
///
/// * `cs`    - The character set.
/// * `b`     - The string's bytes in `cs`.
/// * `out`   - Where to append the UTF-8.
/// * `field` - The field's name, for errors.
///
/// # Errors
///
/// `InvalidString` if the bytes are not valid in `cs`, or a UTF-16 or
/// UTF-32 string has no byte order mark, and `TooLong` if `out` cannot
/// hold the UTF-8.
fn decode_text<S: ByteSink>(
    cs: Charset,
    b: &[u8],
    out: &mut S,
    field: &'static str,
) -> Result<()> {
    let bad = PacketError::InvalidString { field };
    match cs {
        Charset::Utf8 => {
            std::str::from_utf8(b).map_err(|_| bad)?;
            out.append(b, field)
        }
        Charset::Ascii => {
            if !b.is_ascii() {
                return Err(bad);
            }
            out.append(b, field)
        }
        Charset::Latin1 => {
            for &c in b {
                push_char(out, Some(c as char), field)?;
            }
            Ok(())
        }
        Charset::Windows1252 => {
            for &c in b {
                let u = match c {
                    0x80..=0x9f => WINDOWS_1252[c as usize - 0x80] as u32,
                    _ => c as u32,
                };
                push_char(
                    out,
                    if u == 0 && c != 0 {
                        None
                    } else {
                        char::from_u32(u)
                    },
                    field,
                )?;
            }
            Ok(())
        }
        Charset::Utf16
        | Charset::Utf16BomLe
        | Charset::Utf16Java
        | Charset::Utf16Be
        | Charset::Utf16Le => {
            let (mut b, mut le) = (b, cs.little());
            if cs.has_bom() || cs.optional_bom() {
                if b.starts_with(&[0xfe, 0xff]) {
                    le = false;
                    b = &b[2..];
                } else if b.starts_with(&[0xff, 0xfe]) {
                    le = true;
                    b = &b[2..];
                } else if cs.has_bom() {
                    return Err(bad);
                }
            }
            if b.len() % 2 != 0 {
                return Err(bad);
            }
            let units = b.chunks(2).map(|u| {
                if le {
                    u16::from_le_bytes([u[0], u[1]])
                } else {
                    u16::from_be_bytes([u[0], u[1]])
                }
            });
            for c in char::decode_utf16(units) {
                push_char(out, c.ok(), field)?;
            }
            Ok(())
        }
        _ => {
            let (mut b, mut le) = (b, cs.little());
            if cs.has_bom() || cs.optional_bom() {
                if b.starts_with(&[0, 0, 0xfe, 0xff]) {
                    le = false;
                    b = &b[4..];
                } else if b.starts_with(&[0xff, 0xfe, 0, 0]) {
                    le = true;
                    b = &b[4..];
                } else if cs.has_bom() {
                    return Err(bad);
                }
            }
            if b.len() % 4 != 0 {
                return Err(bad);
            }
            for u in b.chunks(4) {
                let u = [u[0], u[1], u[2], u[3]];
                let v = if le {
                    u32::from_le_bytes(u)
                } else {
                    u32::from_be_bytes(u)
                };
                push_char(out, char::from_u32(v), field)?;
            }
            Ok(())
        }
    }
}

/// Finds a character's byte in an 8-bit character set.
///
/// # Arguments
///
/// * `cs` - The character set: ASCII, Latin-1 or Windows-1252.
/// * `c`  - The character.
///
/// # Returns
///
/// The byte, or `None` if `cs` has no byte for `c` or is not one of
/// those character sets.
fn byte_of(cs: Charset, c: char) -> Option<u8> {
    let u = c as u32;
    match cs {
        Charset::Ascii if u < 0x80 => Some(u as u8),
        Charset::Latin1 if u < 0x100 => Some(u as u8),
        Charset::Windows1252 if u < 0x80 || (0xa0..0x100).contains(&u) => {
            Some(u as u8)
        }
        Charset::Windows1252 => WINDOWS_1252
            .iter()
            .position(|&w| w != 0 && w as u32 == u)
            .map(|i| 0x80 + i as u8),
        _ => None,
    }
}

/// Encodes a string in a character set, a byte at a time.
///
/// # Arguments
///
/// * `cs`    - The character set; XTCE's UTF-16 and UTF-32 start with a
///             byte order mark.
/// * `s`     - The string.
/// * `f`     - Called with each byte, in order.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// How many bytes there are.
///
/// # Errors
///
/// `InvalidString` if `cs` can't hold a character of `s`.
fn wire_bytes(
    cs: Charset,
    s: &str,
    mut f: impl FnMut(u8),
    field: &'static str,
) -> Result<usize> {
    let mut n = 0;
    let mut put = |bytes: &[u8]| {
        for &b in bytes {
            f(b);
        }
        n += bytes.len();
    };
    match cs {
        Charset::Utf8 => put(s.as_bytes()),
        Charset::Ascii | Charset::Latin1 | Charset::Windows1252 => {
            for c in s.chars() {
                let b = byte_of(cs, c)
                    .ok_or(PacketError::InvalidString { field })?;
                put(&[b]);
            }
        }
        Charset::Utf16
        | Charset::Utf16BomLe
        | Charset::Utf16Java
        | Charset::Utf16Be
        | Charset::Utf16Le => {
            let mut buf = [0u16; 2];
            let bom = cs.writes_bom().then_some('\u{feff}');
            for c in bom.into_iter().chain(s.chars()) {
                for &u in c.encode_utf16(&mut buf).iter() {
                    put(&if cs.little() {
                        u.to_le_bytes()
                    } else {
                        u.to_be_bytes()
                    });
                }
            }
        }
        _ => {
            let bom = cs.writes_bom().then_some('\u{feff}');
            for c in bom.into_iter().chain(s.chars()) {
                let u = c as u32;
                put(&if cs.little() {
                    u.to_le_bytes()
                } else {
                    u.to_be_bytes()
                });
            }
        }
    }
    Ok(n)
}

/// Checks whether a terminator occurs in a string's encoding where a code
/// unit starts.
///
/// # Arguments
///
/// * `cs`   - The character set.
/// * `s`    - The string.
/// * `term` - The terminator's bytes, at most 16.
///
/// # Returns
///
/// Whether `term` occurs in the bytes of `s` in `cs`.
///
/// # Errors
///
/// `InvalidString` if `cs` can't hold a character of `s`.
fn contains_term(cs: Charset, s: &str, term: &[u8]) -> Result<bool> {
    let (unit, t) = (cs.unit(), term.len());
    let mut window = [0u8; 16];
    let (mut i, mut found) = (0usize, false);
    wire_bytes(
        cs,
        s,
        |b| {
            window.copy_within(1.., 0);
            window[15] = b;
            i += 1;
            if i >= t && (i - t) % unit == 0 && &window[16 - t..] == term {
                found = true;
            }
        },
        "",
    )?;
    Ok(found)
}

/// Writes a string field, with its terminator or size tag, padding a
/// fixed-size field with zeros.
///
/// # Arguments
///
/// * `w`     - The writer, at the field.
/// * `spec`  - The field's layout.
/// * `s`     - The string.
/// * `field` - The field's name, for errors.
///
/// # Errors
///
/// `InvalidString` if the character set can't hold a character of `s`
/// or `s` contains the terminator, and `TooLong` if it does not fit in
/// the field or its size tag.  A fixed size with neither a terminator nor
/// a size tag is the whole field: a shorter string is followed by zeros,
/// as Yamcs writes it.
pub fn write_string(
    w: &mut BitWriter<'_>,
    spec: &StringSpec,
    s: &str,
    field: &'static str,
) -> Result<()> {
    let cs = spec.charset;
    let len = wire_bytes(cs, s, |_| {}, field)?;
    let tag = spec.size_tag_bits as usize;
    match spec.terminator {
        None if tag == 0 && spec.fixed_bits.is_some() => {
            // Neither a terminator nor a size tag: the string is the
            // whole field.
            let room = spec.fixed_bits.unwrap_or(0) / 8;
            if len > room {
                return Err(PacketError::TooLong { field });
            }
            write_wire(w, cs, s);
            w.zeros((room - len) * 8);
        }
        Some(term) => {
            if contains_term(cs, s, term).unwrap_or(true) {
                return Err(PacketError::InvalidString { field });
            }
            let room = spec.fixed_bits.unwrap_or(spec.max_bits) / 8;
            // A fixed-size string may fill its field; otherwise the
            // terminator follows it.
            let need = if spec.fixed_bits.is_some() && len == room {
                room
            } else {
                len + term.len()
            };
            if need > room {
                return Err(PacketError::TooLong { field });
            }
            write_wire(w, cs, s);
            if len < room {
                w.bytes(term);
            }
            if spec.fixed_bits.is_some() {
                w.zeros((room - need) * 8);
            }
        }
        None => {
            let room = spec.fixed_bits.unwrap_or(spec.max_bits);
            if len * 8 + tag > room || len as u64 > mask(spec.size_tag_bits) {
                return Err(PacketError::TooLong { field });
            }
            w.tag(spec.size_tag_bits, len as u64);
            write_wire(w, cs, s);
            if let Some(bits) = spec.fixed_bits {
                w.zeros(bits - tag - len * 8);
            }
        }
    }
    Ok(())
}

/// Writes a string's bytes in a character set.
///
/// # Arguments
///
/// * `w`  - The writer.
/// * `cs` - The character set, which can hold every character of `s`.
/// * `s`  - The string.
fn write_wire(w: &mut BitWriter<'_>, cs: Charset, s: &str) {
    if cs == Charset::Utf8 {
        w.bytes(s.as_bytes());
    } else {
        let _ = wire_bytes(cs, s, |b| w.byte(b), "");
    }
}

/// Decodes a string's bytes in an XTCE string encoding, as
/// [`read_string`] does once it has them.
///
/// # Arguments
///
/// * `cs`    - The encoding.
/// * `b`     - The bytes: after a byte order mark, if the encoding has
///             one.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The string.
///
/// # Errors
///
/// `InvalidString` if the bytes aren't valid in the encoding, or lack a
/// byte order mark it requires.
pub fn decode_string(
    cs: Charset,
    b: &[u8],
    field: &'static str,
) -> Result<String> {
    let mut out = Vec::new();
    decode_text(cs, b, &mut out, field)?;
    String::from_utf8(out).map_err(|_| PacketError::InvalidString { field })
}

/// Encodes a string in an XTCE string encoding, as [`write_string`]
/// writes it, a byte order mark first where the encoding writes one.
///
/// # Arguments
///
/// * `cs`    - The encoding.
/// * `s`     - The string.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The bytes.
///
/// # Errors
///
/// `InvalidString` if the encoding can't hold a character of `s`.
pub fn encode_string(
    cs: Charset,
    s: &str,
    field: &'static str,
) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    wire_bytes(cs, s, |b| out.push(b), field)?;
    Ok(out)
}

/// Decodes a boolean encoded as one of two strings.
///
/// # Arguments
///
/// * `s`     - The string read.
/// * `one`   - The string for true.
/// * `zero`  - The string for false.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The boolean.
///
/// # Errors
///
/// `OutOfRange` for any other string.
pub fn bool_from_string(
    s: &str,
    one: &str,
    zero: &str,
    field: &'static str,
) -> Result<bool> {
    if s == one {
        Ok(true)
    } else if s == zero {
        Ok(false)
    } else {
        Err(PacketError::OutOfRange { field })
    }
}

/// The string a string field encoded as binary holds: all of its bytes,
/// which must be UTF-8.
pub fn string_from_bytes(b: Vec<u8>, field: &'static str) -> Result<String> {
    String::from_utf8(b).map_err(|_| PacketError::InvalidString { field })
}

/// [`string_from_bytes`] for a string of at most `N` bytes.
pub fn fixed_string_from_bytes<const N: usize>(
    b: FixedBytes<N>,
    field: &'static str,
) -> Result<FixedString<N>> {
    FixedString::from_utf8(b).map_err(|_| PacketError::InvalidString { field })
}

/// Writes a fixed-size binary field.
///
/// # Arguments
///
/// * `w`     - The writer, at the field.
/// * `b`     - The field's value.
/// * `n`     - The field's size in bytes.
/// * `field` - The field's name, for errors.
///
/// # Errors
///
/// `TooLong` if `b` is longer than `n` bytes, and `OutOfRange` if it is
/// shorter.
pub fn write_binary(
    w: &mut BitWriter<'_>,
    b: &[u8],
    n: usize,
    field: &'static str,
) -> Result<()> {
    if b.len() != n {
        return Err(if b.len() > n {
            PacketError::TooLong { field }
        } else {
            PacketError::OutOfRange { field }
        });
    }
    w.bytes(b);
    Ok(())
}

/// Writes a binary field that takes the rest of the packet.
///
/// # Arguments
///
/// * `w`     - The writer, at the field.
/// * `b`     - The field's value, all of which is written.
/// * `max`   - The most bytes the field may take.
/// * `field` - The field's name, for errors.
///
/// # Errors
///
/// `TooLong` if `b` is more than `max` bytes.
pub fn write_rest(
    w: &mut BitWriter<'_>,
    b: &[u8],
    max: usize,
    field: &'static str,
) -> Result<()> {
    if b.len() > max {
        return Err(PacketError::TooLong { field });
    }
    w.bytes(b);
    Ok(())
}

/// Writes an embedded CCSDS packet (Yamcs:EmbeddedTc) with its packet
/// length field set to its size.
///
/// # Arguments
///
/// * `w`     - The writer, at the field.
/// * `b`     - The packet, header first.
/// * `max`   - The most bytes it may take.
/// * `field` - The field's name, for errors.
///
/// # Errors
///
/// `TooLong` if `b` is more than `max` bytes, and `BadSize` unless it
/// is 7 to 65542 bytes, as a packet length field can give.
pub fn write_embedded(
    w: &mut BitWriter<'_>,
    b: &[u8],
    max: usize,
    field: &'static str,
) -> Result<()> {
    if b.len() > max {
        return Err(PacketError::TooLong { field });
    }
    let n = u16::try_from(b.len().wrapping_sub(7))
        .map_err(|_| PacketError::BadSize { field })?;
    w.bytes(&b[..4]);
    w.bytes(&n.to_be_bytes());
    w.bytes(&b[6..]);
    Ok(())
}

// --- canonical text ----------------------------------------------------------
//
// `describe` output is identical in every language so that the runtimes can be
// compared byte for byte.

/// XTCE's concern levels, least to most.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AlarmLevel {
    Normal,
    Watch,
    Warning,
    Distress,
    Critical,
    Severe,
}

impl AlarmLevel {
    /// Gives the level with an index.
    ///
    /// # Arguments
    ///
    /// * `i` - The index, 0 for `Normal`; 5 and above are `Severe`.
    ///
    /// # Returns
    ///
    /// The level.
    pub fn from_index(i: u8) -> Self {
        match i {
            0 => Self::Normal,
            1 => Self::Watch,
            2 => Self::Warning,
            3 => Self::Distress,
            4 => Self::Critical,
            _ => Self::Severe,
        }
    }

    /// Gives XTCE's name for the level.
    ///
    /// # Returns
    ///
    /// The name, in lower case, such as `"warning"`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Watch => "watch",
            Self::Warning => "warning",
            Self::Distress => "distress",
            Self::Critical => "critical",
            Self::Severe => "severe",
        }
    }
}

impl fmt::Display for AlarmLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The alarm of one field: its level, or `None` when the field is absent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Alarm {
    pub field: &'static str,
    pub level: Option<AlarmLevel>,
}

/// The alarms of a packet's fields, at most `N` of them.
#[derive(Debug, Clone, Copy)]
pub struct Alarms<const N: usize> {
    items: [Alarm; N],
    len: usize,
}

impl<const N: usize> Default for Alarms<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> Alarms<N> {
    /// Creates an empty list of alarms.
    ///
    /// # Returns
    ///
    /// The list, with room for `N` alarms.
    pub fn new() -> Self {
        Self {
            items: [Alarm {
                field: "",
                level: None,
            }; N],
            len: 0,
        }
    }

    pub fn push(&mut self, field: &'static str, level: Option<AlarmLevel>) {
        self.items[self.len] = Alarm { field, level };
        self.len += 1;
    }

    pub fn as_slice(&self) -> &[Alarm] {
        &self.items[..self.len]
    }

    /// The most severe level among the fields present, if any is.
    pub fn worst(&self) -> Option<AlarmLevel> {
        self.as_slice().iter().filter_map(|a| a.level).max()
    }
}

/// `field=level` for each alarm, `none` when the field is absent, as every
/// runtime writes it.
impl<const N: usize> fmt::Display for Alarms<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_alarms(self.as_slice().iter().map(|a| (a.field, a.level)), f)
    }
}

/// Writes alarms as [`Alarms`] describes them, `field=level` (`none` when
/// the field is absent) for each, separated by `, `: for alarms whose
/// fields are named at run time, such as Python's.
///
/// # Arguments
///
/// * `alarms` - Each alarm's field and level.
/// * `f`      - Where they are written.
///
/// # Returns
///
/// `Ok(())` once they are written.
///
/// # Errors
///
/// Fails if `f` does.
pub fn write_alarms<'a, W: fmt::Write + ?Sized>(
    alarms: impl IntoIterator<Item = (&'a str, Option<AlarmLevel>)>,
    f: &mut W,
) -> fmt::Result {
    for (i, (field, level)) in alarms.into_iter().enumerate() {
        if i > 0 {
            f.write_str(", ")?;
        }
        match level {
            Some(l) => write!(f, "{field}={l}")?,
            None => write!(f, "{field}={DESCRIBE_NONE}")?,
        }
    }
    Ok(())
}

/// What an alarm monitor keeps for one parameter: whether it is in alarm,
/// its runs of samples in and out of alarm, and its last `H` values and
/// their times, for change ranges.
pub type AlarmState<const H: usize> = AlarmStateIn<[f64; H]>;

/// An [`AlarmState`] that keeps its samples in `S`: an array, as
/// `AlarmState`'s are, or vectors sized when it is made, for runtimes
/// that know how many samples to keep only then, such as Python's.
#[derive(Debug, Clone, Copy)]
pub struct AlarmStateIn<S> {
    /// The samples in alarm in a row.
    violations: u32,
    /// The samples out of alarm in a row.
    conformances: u32,
    /// The level reported, 0 for none.
    level: u8,
    /// The last samples' values, a ring.
    values: S,
    /// Their times, in seconds.
    times: S,
    /// How many samples are kept.
    len: usize,
    /// Where the next sample goes in the ring.
    next: usize,
}

impl<const H: usize> Default for AlarmState<H> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const H: usize> AlarmState<H> {
    /// Creates the state of a parameter not in alarm, with no samples.
    ///
    /// # Returns
    ///
    /// The state.
    pub fn new() -> Self {
        Self::with_storage([0.0; H], [0.0; H])
    }
}

impl<S: AsRef<[f64]> + AsMut<[f64]>> AlarmStateIn<S> {
    /// Creates the state of a parameter not in alarm, with no samples,
    /// keeping as many samples as its storage holds.
    ///
    /// # Arguments
    ///
    /// * `values` - Where the samples' values go.
    /// * `times`  - Where their times go: as many as `values`.
    ///
    /// # Returns
    ///
    /// The state.
    pub fn with_storage(values: S, times: S) -> Self {
        Self {
            violations: 0,
            conformances: 0,
            level: 0,
            values,
            times,
            len: 0,
            next: 0,
        }
    }

    /// Gives the level last reported.
    ///
    /// # Returns
    ///
    /// The level, 0 for none.
    pub fn level(&self) -> u8 {
        self.level
    }

    /// Gives the runs of samples in and out of alarm.
    ///
    /// # Returns
    ///
    /// The samples in alarm in a row, and those out of alarm in a row.
    pub fn runs(&self) -> (u32, u32) {
        (self.violations, self.conformances)
    }

    /// Gives the samples kept, for change ranges.
    ///
    /// # Returns
    ///
    /// Each sample's value and time, the oldest first.
    pub fn samples(&self) -> impl Iterator<Item = (f64, f64)> + '_ {
        let h = self.values.as_ref().len();
        (0..self.len).map(move |j| {
            let i = (self.next + h - self.len + j) % h;
            (self.values.as_ref()[i], self.times.as_ref()[i])
        })
    }

    /// Takes a sample's own level and decides the level to report: an
    /// alarm is raised after `min_violations` samples in a row are in
    /// alarm, and cleared after `min_conformance` in a row are not; in
    /// between, the last level raised stands.
    ///
    /// # Arguments
    ///
    /// * `level`           - The sample's own level, 0 for none.
    /// * `min_violations`  - The samples in alarm in a row that raise it.
    /// * `min_conformance` - The samples out of alarm in a row that clear
    ///                       it.
    ///
    /// # Returns
    ///
    /// The level to report, 0 for none.
    pub fn update(
        &mut self,
        level: u8,
        min_violations: u32,
        min_conformance: u32,
    ) -> u8 {
        if level > 0 {
            self.violations += 1;
            self.conformances = 0;
            if self.level > 0 || self.violations >= min_violations {
                self.level = level;
            }
        } else {
            self.conformances += 1;
            self.violations = 0;
            if self.level > 0 && self.conformances >= min_conformance {
                self.level = 0;
            }
        }
        self.level
    }

    /// Works out how much a value changed since an earlier sample.
    ///
    /// # Arguments
    ///
    /// * `x`          - The value.
    /// * `t`          - Its time, in seconds.
    /// * `k`          - How many samples back the earlier one is, 1 to
    ///                  the most kept.
    /// * `per_second` - Whether to divide the change by the time between.
    /// * `percent`    - Whether the change is a percentage of the earlier
    ///                  value.
    ///
    /// # Returns
    ///
    /// The change, or `None` when there is no such sample or no change can
    /// be worked out (no time between them, or a percentage of 0).
    pub fn change(
        &self,
        x: f64,
        t: f64,
        k: usize,
        per_second: bool,
        percent: bool,
    ) -> Option<f64> {
        if k == 0 || self.len < k {
            return None;
        }
        let h = self.values.as_ref().len();
        let i = (self.next + h - k) % h;
        let (then, t_then) = (self.values.as_ref()[i], self.times.as_ref()[i]);
        let mut d = x - then;
        if percent {
            if then == 0.0 {
                return None;
            }
            d = d / then.abs() * 100.0;
        }
        if per_second {
            let dt = t - t_then;
            if !(dt > 0.0) {
                return None;
            }
            d /= dt;
        }
        Some(d)
    }

    /// Remembers a sample, for change ranges, forgetting the oldest once
    /// `H` are kept.
    ///
    /// # Arguments
    ///
    /// * `x` - The value.
    /// * `t` - Its time, in seconds.
    pub fn push(&mut self, x: f64, t: f64) {
        let h = self.values.as_ref().len();
        if h == 0 {
            return;
        }
        self.values.as_mut()[self.next] = x;
        self.times.as_mut()[self.next] = t;
        self.next = (self.next + 1) % h;
        self.len = (self.len + 1).min(h);
    }
}

/// How a PCM stream's levels become data bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pcm {
    /// The level is the bit.
    Nrzl,
    /// A one is a change of level.
    Nrzm,
    /// A zero is a change of level.
    Nrzs,
    /// Bi-phase-L (Manchester): each bit is two half bits, a one high then
    /// low and a zero low then high; the first half is the bit.
    BiphaseL,
    /// Bi-phase-M: a one has a change of level in mid bit.
    BiphaseM,
    /// Bi-phase-S: a zero has a change of level in mid bit.
    BiphaseS,
}

impl Pcm {
    /// Looks up a PCM type by its XTCE name.
    ///
    /// # Arguments
    ///
    /// * `name` - The name, such as `BiPhaseL`.
    ///
    /// # Returns
    ///
    /// The PCM type, or `None` for a name that is not one.
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "NRZL" => Self::Nrzl,
            "NRZM" => Self::Nrzm,
            "NRZS" => Self::Nrzs,
            "BiPhaseL" => Self::BiphaseL,
            "BiPhaseM" => Self::BiphaseM,
            "BiPhaseS" => Self::BiphaseS,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy)]
struct LineDecoder {
    pcm: Pcm,
    inverted: bool,
    prev: u8,
    // The first half of a bi-phase bit, once read.
    half: Option<u8>,
}

impl LineDecoder {
    /// Creates a decoder at the start of a stream.
    ///
    /// # Arguments
    ///
    /// * `pcm`      - How the levels become bits.
    /// * `inverted` - Whether the levels are inverted first.
    ///
    /// # Returns
    ///
    /// The decoder.
    fn new(pcm: Pcm, inverted: bool) -> Self {
        Self {
            pcm,
            inverted,
            prev: 0,
            half: None,
        }
    }

    /// Takes the next level of the stream; a bi-phase bit takes two
    /// levels, the stream starting on a bit's first half.
    ///
    /// # Arguments
    ///
    /// * `raw` - The level, 0 or 1.
    ///
    /// # Returns
    ///
    /// The data bit that the level completes, if any.
    fn decode(&mut self, raw: u8) -> Option<u8> {
        let level = raw ^ u8::from(self.inverted);
        let bit = match self.pcm {
            Pcm::Nrzl => level,
            Pcm::Nrzm => level ^ self.prev,
            Pcm::Nrzs => 1 ^ level ^ self.prev,
            _ => {
                let Some(first) = self.half.take() else {
                    self.half = Some(level);
                    return None;
                };
                match self.pcm {
                    Pcm::BiphaseL => first,
                    Pcm::BiphaseM => first ^ level,
                    _ => 1 ^ first ^ level,
                }
            }
        };
        self.prev = level;
        Some(bit)
    }
}

/// Packs bits into bytes, most significant first, padding the last byte
/// with zeros.
///
/// # Arguments
///
/// * `bits` - The bits, each 0 or 1.
/// * `out`  - Where the bytes go, from its start; it must hold them.
///
/// # Returns
///
/// The bytes used.
fn pack_bits(bits: impl Iterator<Item = u8>, out: &mut [u8]) -> usize {
    let mut n = 0;
    for (i, b) in bits.enumerate() {
        if i % 8 == 0 {
            out[i / 8] = 0;
        }
        out[i / 8] |= b << (7 - i % 8);
        n = i + 1;
    }
    n.div_ceil(8)
}

/// The parameters of a FixedFrameStream; see [`FrameSync`].
#[derive(Debug, Clone, Copy)]
pub struct FrameSpec<'a> {
    pub frame_bits: usize,
    /// The sync pattern's `pattern_bits` bits, right-aligned in bytes, most
    /// significant first; and the mask of the bits compared.
    pub pattern: &'a [u8],
    pub mask: &'a [u8],
    pub pattern_bits: u32,
    pub location: usize,
    pub max_errors: u32,
    pub aperture: usize,
    pub verify: u32,
    pub check: u32,
    pub invert_after: u64,
    pub pcm: Pcm,
    pub inverted: bool,
}

impl FrameSpec<'_> {
    /// Gives how many bits a synchronizer of the stream keeps, as the
    /// generated stream types size it: enough for its state machine to
    /// look as far ahead as it does.
    ///
    /// # Returns
    ///
    /// The bits.
    pub fn kept_bits(&self) -> usize {
        (self.verify.max(2) as usize + 2) * self.frame_bits
            + 2 * self.aperture
            + self.location
            + self.pattern_bits as usize
            + 16
    }
}

const SEARCH: u8 = 0;
const VERIFY: u8 = 1;
const LOCK: u8 = 2;
const CHECK: u8 = 3;

/// Finds the frames of a FixedFrameStream in a stream of bytes, by the
/// state machine XTCE describes: in Search, it looks for the sync pattern at
/// every bit; in Verify, it needs `verify` frames in a row whose patterns are
/// where the frame length (give or take `aperture` bits) says, then it
/// locks; in Lock, it gives each frame whose pattern it found, and a missed
/// pattern sends it to Check, where `check` good patterns in a row lock it
/// again and a missed one sends it back to Search.  Searching `invert_after`
/// bits (when not 0) without finding a pattern inverts the bits.  It keeps
/// up to `BITS` bits and gives frames of `BYTES` bytes; the generated stream
/// types choose both.
pub type FrameSync<'a, const BITS: usize, const BYTES: usize> =
    FrameSyncIn<'a, [u8; BITS], [u8; BYTES]>;

/// A [`FrameSync`] that keeps its bits in `B` and its frame in `F`, which
/// may be arrays, as `FrameSync`'s are, or vectors sized when it is made,
/// for runtimes whose streams are sized only then, such as Python's.
#[derive(Debug, Clone)]
pub struct FrameSyncIn<'a, B, F> {
    /// The stream's parameters.
    spec: FrameSpec<'a>,
    /// Turns the stream's levels into data bits.
    line: LineDecoder,
    /// The bits kept, from the stream's bit `base` on.
    bits: B,
    /// How many of `bits` are kept.
    len: usize,
    /// The stream position of `bits[0]`.
    base: usize,
    /// SEARCH, VERIFY, LOCK or CHECK.
    state: u8,
    /// Where Search looks next.
    pos: usize,
    /// The pattern that started Verify.
    first: usize,
    /// The start of the current frame.
    cur: usize,
    /// Whether the current frame's pattern was found.
    cur_good: bool,
    /// The last pattern found.
    last: usize,
    /// The patterns found in a row in Verify or Check.
    good: u32,
    /// The bits searched since a pattern, or since the bits were
    /// inverted.
    searched: u64,
    /// 1 once AutoInvert has inverted the stream.
    flip: u8,
    /// What a bit is once the stream is inverted, in place of its
    /// complement.
    invert: Option<BitInvert>,
    /// The last frame found.
    frame: F,
}

/// A FromBinaryTransformAlgorithm that makes bytes: given the bytes on
/// the wire, puts what it makes of the first of them into the second
/// argument and gives how many it took and how many it made (more than the
/// second argument holds when they don't fit, having written nothing), or
/// None if it can't.
pub type BinaryFromFn = fn(&[u8], &mut [u8]) -> Option<(usize, usize)>;

/// A ToBinaryTransformAlgorithm that makes bytes of bytes: puts what it
/// makes of the bytes given into the second argument, and gives how many
/// bytes that is (more than the second argument holds when it doesn't fit,
/// having written nothing), or None if it can't.
pub type BinaryToFn = fn(&[u8], &mut [u8]) -> Option<usize>;

/// A FromBinaryTransformAlgorithm that makes a time: given the bytes on
/// the wire, gives how many of them it took and the time they hold, in
/// seconds, or None if it can't.
pub type TimeFromFn = fn(&[u8]) -> Option<(usize, f64)>;

/// A ToBinaryTransformAlgorithm that encodes a time, in seconds: puts its
/// bytes into the second argument and gives how many it wrote (more than
/// it holds when they don't fit, having written nothing), or None if it
/// can't.
pub type TimeToFn = fn(f64, &mut [u8]) -> Option<usize>;

/// Reads binary data that a transform decodes, as
/// [`BitReader::binary_from`] does.
///
/// # Arguments
///
/// * `r`     - The reader, at the field.
/// * `f`     - The transform, or `None` if the document gives only the
///             other direction.
/// * `raw`   - The encoded size in bytes, or `None` for the rest of the
///             packet.
/// * `cap`   - The most bytes the decoded data may take.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The decoded bytes.
///
/// # Errors
///
/// As [`BitReader::binary_from`].
pub fn read_binary_from(
    r: &mut BitReader<'_>,
    f: Option<BinaryFromFn>,
    raw: Option<usize>,
    cap: usize,
    field: &'static str,
) -> Result<Vec<u8>> {
    let mut out = vec![0u8; cap];
    let n = r.binary_from(f, raw, &mut out, field)?;
    out.truncate(n);
    Ok(out)
}

/// Reads binary data that the transform `f` decodes into a fixed-capacity
/// vector.
pub fn read_fixed_binary_from<const N: usize>(
    r: &mut BitReader<'_>,
    f: Option<BinaryFromFn>,
    raw: Option<usize>,
    field: &'static str,
) -> Result<FixedBytes<N>> {
    let mut out = FixedBytes::<N>::new();
    out.fill(|b| r.binary_from(f, raw, b, field))?;
    Ok(out)
}

/// An InvertAlgorithm: what a bit is once AutoInvert has inverted the
/// stream, in place of the bit's complement.
pub type BitInvert = fn(u8) -> u8;

/// A CustomStream's DecodingAlgorithm: gives `out` the decoded bytes of
/// the next bytes of the encoded stream, in pieces of any size.
pub type StreamDecode = fn(&[u8], &mut dyn FnMut(&[u8]));

impl<'a, const BITS: usize, const BYTES: usize> FrameSync<'a, BITS, BYTES> {
    /// Creates a synchronizer in Search, with no bits.
    ///
    /// # Arguments
    ///
    /// * `spec` - The stream's parameters.
    ///
    /// # Returns
    ///
    /// The synchronizer, complementing bits when AutoInvert inverts.
    pub fn new(spec: FrameSpec<'a>) -> Self {
        Self::with_storage(spec, [0; BITS], [0; BYTES])
    }
}

impl<'a, B, F> FrameSyncIn<'a, B, F>
where
    B: AsRef<[u8]> + AsMut<[u8]>,
    F: AsRef<[u8]> + AsMut<[u8]>,
{
    /// The synchronizer, inverting bits with `f` rather than complementing
    /// them once AutoInvert inverts the stream.
    pub fn with_invert(mut self, f: BitInvert) -> Self {
        self.invert = Some(f);
        self
    }

    /// Creates a synchronizer in Search, with no bits, in storage of the
    /// caller's.
    ///
    /// # Arguments
    ///
    /// * `spec`  - The stream's parameters.
    /// * `bits`  - Where it keeps bits, one per byte: as many as the
    ///             generator's stream types keep.
    /// * `frame` - Where it puts a frame: `(frame_bits + 7) / 8` bytes.
    ///
    /// # Returns
    ///
    /// The synchronizer, complementing bits when AutoInvert inverts.
    pub fn with_storage(spec: FrameSpec<'a>, bits: B, frame: F) -> Self {
        Self {
            spec,
            line: LineDecoder::new(spec.pcm, spec.inverted),
            bits,
            len: 0,
            base: 0,
            state: SEARCH,
            pos: 0,
            first: 0,
            cur: 0,
            cur_good: false,
            last: 0,
            good: 0,
            searched: 0,
            flip: 0,
            invert: None,
            frame,
        }
    }

    /// Takes the next bytes of the stream, and gives `f` each frame they
    /// complete (its bits padded with zeros).
    ///
    /// # Arguments
    ///
    /// * `data` - The next bytes, most significant bit first.
    /// * `f`    - Called with each frame.
    pub fn push(&mut self, data: &[u8], f: impl FnMut(&[u8])) {
        match self.invert {
            Some(inv) => self.push_inverting(data, Some(&inv), f),
            None => self.push_inverting(data, None::<&BitInvert>, f),
        }
    }

    /// Takes the next bytes of the stream, as [`FrameSyncIn::push`] does,
    /// with any function or closure as the InvertAlgorithm in place of the
    /// synchronizer's own.
    ///
    /// # Arguments
    ///
    /// * `data`   - The next bytes, most significant bit first.
    /// * `invert` - What a bit is once AutoInvert inverts the stream, or
    ///              `None` to complement it.
    /// * `f`      - Called with each frame.
    pub fn push_inverting<I: Fn(u8) -> u8>(
        &mut self,
        data: &[u8],
        invert: Option<&I>,
        mut f: impl FnMut(&[u8]),
    ) {
        for &byte in data {
            for k in (0..8).rev() {
                let Some(b) = self.line.decode((byte >> k) & 1) else {
                    continue;
                };
                if self.len == self.bits.as_ref().len() {
                    // Never, with the capacity the generator gives; start
                    // again rather than overrun.
                    self.base += self.len;
                    self.len = 0;
                    self.state = SEARCH;
                    self.pos = self.base;
                }
                self.bits.as_mut()[self.len] = b;
                self.len += 1;
            }
            self.run(invert, &mut f);
        }
    }

    /// Gives a kept bit, inverted if AutoInvert has inverted the stream.
    ///
    /// # Arguments
    ///
    /// * `i`      - The bit's position in the stream, at least the base.
    /// * `invert` - What a bit is once the stream is inverted, or `None`
    ///              to complement it.
    ///
    /// # Returns
    ///
    /// The bit.
    fn bit<I: Fn(u8) -> u8>(&self, i: usize, invert: Option<&I>) -> u8 {
        sync_bit(self.bits.as_ref(), self.base, self.flip, invert, i)
    }

    /// Checks for the sync pattern in a frame, allowing `max_errors`
    /// bits that differ under the mask.
    ///
    /// # Arguments
    ///
    /// * `s`      - Where the frame starts, in bits of the stream.
    /// * `invert` - What a bit is once the stream is inverted, or `None`
    ///              to complement it.
    ///
    /// # Returns
    ///
    /// Whether the pattern is at its location in the frame.
    fn matches<I: Fn(u8) -> u8>(&self, s: usize, invert: Option<&I>) -> bool {
        let n = self.spec.pattern_bits;
        let at = s + self.spec.location;
        let mut errors = 0;
        // Bit k (0 the least significant) of right-aligned bytes.
        let get =
            |b: &[u8], k: u32| (b[b.len() - 1 - k as usize / 8] >> (k % 8)) & 1;
        for j in 0..n {
            let shift = n - 1 - j;
            if get(self.spec.mask, shift) == 1
                && self.bit(at + j as usize, invert)
                    != get(self.spec.pattern, shift)
            {
                errors += 1;
                if errors > self.spec.max_errors {
                    return false;
                }
            }
        }
        true
    }

    /// Packs a frame into bytes and gives it to `f`.
    ///
    /// # Arguments
    ///
    /// * `s`      - Where the frame starts, in bits of the stream.
    /// * `invert` - What a bit is once the stream is inverted, or `None`
    ///              to complement it.
    /// * `f`      - Called with the frame.
    fn emit<I: Fn(u8) -> u8>(
        &mut self,
        s: usize,
        invert: Option<&I>,
        f: &mut impl FnMut(&[u8]),
    ) {
        let (bits, base, flip) = (self.bits.as_ref(), self.base, self.flip);
        let n = pack_bits(
            (0..self.spec.frame_bits)
                .map(|i| sync_bit(bits, base, flip, invert, s + i)),
            self.frame.as_mut(),
        );
        f(&self.frame.as_ref()[..n]);
    }

    /// Runs the state machine over the bits kept, giving `f` each frame
    /// found, until it needs more bits; then drops the bits it no longer
    /// needs.
    ///
    /// # Arguments
    ///
    /// * `invert` - What a bit is once the stream is inverted, or `None`
    ///              to complement it.
    /// * `f`      - Called with each frame.
    fn run<I: Fn(u8) -> u8>(
        &mut self,
        invert: Option<&I>,
        f: &mut impl FnMut(&[u8]),
    ) {
        let span = self.spec.location + self.spec.pattern_bits as usize;
        loop {
            let end = self.base + self.len;
            if self.state == SEARCH {
                if self.pos + span > end {
                    break;
                }
                if self.matches(self.pos, invert) {
                    self.first = self.pos;
                    self.last = self.pos;
                    self.cur = self.pos;
                    self.cur_good = true;
                    self.good = 1;
                    self.searched = 0;
                    self.state =
                        if self.spec.verify <= 1 { LOCK } else { VERIFY };
                } else {
                    self.pos += 1;
                    self.searched += 1;
                    if self.spec.invert_after != 0
                        && self.searched >= self.spec.invert_after
                    {
                        self.flip ^= 1;
                        self.searched = 0;
                    }
                }
                continue;
            }
            let next = self.cur + self.spec.frame_bits;
            if next + self.spec.aperture + span > end {
                break;
            }
            let mut found = None;
            'search: for d in 0..=self.spec.aperture {
                // After the current frame's pattern, which a wide aperture
                // could reach back to.
                let back = (d < next - self.cur).then(|| next - d);
                for at in [back, Some(next + d)].into_iter().flatten() {
                    if self.matches(at, invert) {
                        found = Some(at);
                        break 'search;
                    }
                    if d == 0 {
                        break;
                    }
                }
            }
            if let Some(at) = found {
                if self.state != LOCK {
                    self.good += 1;
                    let need = if self.state == VERIFY {
                        self.spec.verify
                    } else {
                        self.spec.check
                    };
                    if self.good >= need {
                        self.state = LOCK;
                    }
                }
                if self.state == LOCK && self.cur_good {
                    self.emit(self.cur, invert, f);
                }
                self.cur = at;
                self.last = at;
                self.cur_good = true;
            } else if self.state == LOCK {
                if self.cur_good {
                    self.emit(self.cur, invert, f);
                }
                self.state = CHECK;
                self.good = 0;
                self.cur = next;
                self.cur_good = false;
            } else {
                self.pos = if self.state == VERIFY {
                    self.first
                } else {
                    self.last
                } + 1;
                self.state = SEARCH;
                self.searched = 0;
            }
        }
        let keep = match self.state {
            SEARCH => self.pos,
            VERIFY => self.first,
            _ => self.last,
        };
        let drop = keep - self.base;
        self.bits.as_mut().copy_within(drop..self.len, 0);
        self.len -= drop;
        self.base = keep;
    }
}

/// Gives a bit a [`FrameSyncIn`] keeps, inverted if AutoInvert has inverted
/// the stream.
///
/// # Arguments
///
/// * `bits`   - The bits kept.
/// * `base`   - The stream position of `bits[0]`.
/// * `flip`   - 1 once the stream is inverted, else 0.
/// * `invert` - What a bit is once the stream is inverted, or `None` to
///              complement it.
/// * `i`      - The bit's position in the stream, at least `base`.
///
/// # Returns
///
/// The bit.
fn sync_bit<I: Fn(u8) -> u8>(
    bits: &[u8],
    base: usize,
    flip: u8,
    invert: Option<&I>,
    i: usize,
) -> u8 {
    let b = bits[i - base];
    match invert {
        Some(f) if flip == 1 => f(b),
        _ => b ^ flip,
    }
}

/// The parameters of a VariableFrameStream; see [`FlagSync`].
#[derive(Debug, Clone, Copy)]
pub struct FlagSpec {
    pub flag_bits: u32,
    pub flag_ones: bool,
    pub max_bits: usize,
    pub pcm: Pcm,
    pub inverted: bool,
}

impl FlagSpec {
    /// Gives how many bits a synchronizer of the stream keeps, as the
    /// generated stream types size it: a frame's, with a flag after it.
    ///
    /// # Returns
    ///
    /// The bits.
    pub fn kept_bits(&self) -> usize {
        self.max_bits + self.flag_bits as usize + 2
    }
}

/// Finds the frames of a VariableFrameStream in a stream of bytes: frames
/// lie between flags, each `flag_bits` ones (or zeros, unless `flag_ones`)
/// with a bit of the other kind on either side, and a bit of the other kind
/// is stuffed into a frame after `flag_bits - 1` in a row, which this
/// removes.  More than `flag_bits` in a row abort the frame, as does a frame
/// of more than `max_bits`; frames are found again from the next flag.  It
/// keeps up to `BITS` bits (`max_bits + flag_bits + 2`) and gives frames of
/// up to `BYTES` bytes.
pub type FlagSync<const BITS: usize, const BYTES: usize> =
    FlagSyncIn<[u8; BITS], [u8; BYTES]>;

/// A [`FlagSync`] that keeps its bits in `B` and its frame in `F`, which
/// may be arrays, as `FlagSync`'s are, or vectors sized when it is made,
/// for runtimes whose streams are sized only then, such as Python's.
#[derive(Debug, Clone)]
pub struct FlagSyncIn<B, F> {
    /// The stream's parameters.
    spec: FlagSpec,
    /// Turns the stream's levels into data bits.
    line: LineDecoder,
    /// The bits of the frame so far, one per byte.
    bits: B,
    /// How many bits the frame has so far.
    len: usize,
    /// The flag bits in a row just taken.
    run: u32,
    /// Whether it is looking for a flag, outside any frame.
    hunting: bool,
    /// The last frame found.
    frame: F,
}

impl<const BITS: usize, const BYTES: usize> FlagSync<BITS, BYTES> {
    /// Creates a synchronizer hunting for a flag.
    ///
    /// # Arguments
    ///
    /// * `spec` - The stream's parameters.
    ///
    /// # Returns
    ///
    /// The synchronizer.
    pub fn new(spec: FlagSpec) -> Self {
        Self::with_storage(spec, [0; BITS], [0; BYTES])
    }
}

impl<B, F> FlagSyncIn<B, F>
where
    B: AsRef<[u8]> + AsMut<[u8]>,
    F: AsRef<[u8]> + AsMut<[u8]>,
{
    /// Creates a synchronizer hunting for a flag, in storage of the
    /// caller's.
    ///
    /// # Arguments
    ///
    /// * `spec`  - The stream's parameters.
    /// * `bits`  - Where it keeps a frame's bits, one per byte:
    ///             `max_bits + flag_bits + 2`.
    /// * `frame` - Where it puts a frame: `(max_bits + 8) / 8` bytes.
    ///
    /// # Returns
    ///
    /// The synchronizer.
    pub fn with_storage(spec: FlagSpec, bits: B, frame: F) -> Self {
        Self {
            spec,
            line: LineDecoder::new(spec.pcm, spec.inverted),
            bits,
            len: 0,
            run: 0,
            hunting: true,
            frame,
        }
    }

    /// Takes the next bytes of the stream, and gives `f` each frame they
    /// complete (its bits padded with zeros).
    ///
    /// # Arguments
    ///
    /// * `data` - The next bytes, most significant bit first.
    /// * `f`    - Called with each frame.
    pub fn push(&mut self, data: &[u8], mut f: impl FnMut(&[u8])) {
        for &byte in data {
            for k in (0..8).rev() {
                if let Some(b) = self.line.decode((byte >> k) & 1) {
                    self.bit(b, &mut f);
                }
            }
        }
    }

    /// Takes the next data bit: counts runs of flag bits, removes stuffed
    /// bits, and gives `f` the frame a flag ends.
    ///
    /// # Arguments
    ///
    /// * `b` - The bit, 0 or 1.
    /// * `f` - Called with each frame.
    fn bit(&mut self, b: u8, f: &mut impl FnMut(&[u8])) {
        let flag = u8::from(self.spec.flag_ones);
        let fb = self.spec.flag_bits;
        if b == flag {
            self.run += 1;
            if self.run > fb {
                self.hunting = true;
            }
            if !self.hunting {
                if let Some(x) = self.bits.as_mut().get_mut(self.len) {
                    *x = b;
                }
                self.len += 1;
                if self.len > self.spec.max_bits + fb as usize + 1 {
                    self.hunting = true;
                }
            }
            if self.hunting {
                self.len = 0;
            }
            return;
        }
        if self.run == fb {
            if !self.hunting {
                let mut n = self.len - fb as usize;
                if n > 0 && self.bits.as_ref()[n - 1] != flag {
                    n -= 1;
                }
                if n > 0 {
                    let bytes = pack_bits(
                        self.bits.as_ref()[..n].iter().copied(),
                        self.frame.as_mut(),
                    );
                    f(&self.frame.as_ref()[..bytes]);
                }
            }
            self.hunting = false;
            self.len = 0;
        } else if self.run == fb - 1 && !self.hunting {
            // a stuffed bit
        } else if !self.hunting {
            if let Some(x) = self.bits.as_mut().get_mut(self.len) {
                *x = b;
            }
            self.len += 1;
            if self.len > self.spec.max_bits + fb as usize + 1 {
                self.hunting = true;
                self.len = 0;
            }
        }
        self.run = 0;
    }
}

/// The output of one MathAlgorithm: its value, or `None` when an input is
/// absent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Output {
    pub name: &'static str,
    pub value: Option<f64>,
}

/// The outputs of the MathAlgorithms a packet evaluates, at most `N`.
#[derive(Debug, Clone, Copy)]
pub struct Outputs<const N: usize> {
    items: [Output; N],
    len: usize,
}

impl<const N: usize> Default for Outputs<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> Outputs<N> {
    /// Creates an empty list of outputs.
    ///
    /// # Returns
    ///
    /// The list, with room for `N` outputs.
    pub fn new() -> Self {
        Self {
            items: [Output {
                name: "",
                value: None,
            }; N],
            len: 0,
        }
    }

    pub fn push(&mut self, name: &'static str, value: Option<f64>) {
        self.items[self.len] = Output { name, value };
        self.len += 1;
    }

    pub fn as_slice(&self) -> &[Output] {
        &self.items[..self.len]
    }
}

/// `name=value` for each output, `none` when it is absent, as every runtime
/// writes it.
impl<const N: usize> fmt::Display for Outputs<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_outputs(self.as_slice().iter().map(|o| (o.name, o.value)), f)
    }
}

/// Writes MathAlgorithm outputs as [`Outputs`] describes them,
/// `name=value` (`none` when it is absent) for each, separated by `, `:
/// for outputs named at run time, such as Python's.
///
/// # Arguments
///
/// * `outputs` - Each output's name and value.
/// * `f`       - Where they are written.
///
/// # Returns
///
/// `Ok(())` once they are written.
///
/// # Errors
///
/// Fails if `f` does.
pub fn write_outputs<'a, W: fmt::Write + ?Sized>(
    outputs: impl IntoIterator<Item = (&'a str, Option<f64>)>,
    f: &mut W,
) -> fmt::Result {
    for (i, (name, value)) in outputs.into_iter().enumerate() {
        if i > 0 {
            f.write_str(", ")?;
        }
        write!(f, "{name}=")?;
        match value {
            Some(v) => write_double(v, f)?,
            None => f.write_str(DESCRIBE_NONE)?,
        }
    }
    Ok(())
}

/// Whether `x` lies in an alarm range; a bound of `None` is infinite.
pub fn in_band<T: PartialOrd>(
    x: T,
    lo: Option<T>,
    lo_incl: bool,
    hi: Option<T>,
    hi_incl: bool,
) -> bool {
    lo.is_none_or(|lo| if lo_incl { x >= lo } else { x > lo })
        && hi.is_none_or(|hi| if hi_incl { x <= hi } else { x < hi })
}

/// Finds the alarm level of an enumeration value.
///
/// # Arguments
///
/// * `x`       - The value: an `i64`, or the wider integer that an
///               enumeration with an integer encoding of more than 64 bits
///               holds.
/// * `labels`  - (first value, last value, level) ranges, in order.
/// * `default` - The level when no range holds `x`.
///
/// # Returns
///
/// The level of the first range holding `x`, else `default`.
pub fn enum_alarm<T: PartialOrd + Copy>(
    x: T,
    labels: &[(T, T, u8)],
    default: u8,
) -> u8 {
    labels
        .iter()
        .find(|&&(lo, hi, _)| lo <= x && x <= hi)
        .map_or(default, |l| l.2)
}

/// An automaton over UTF-8 bytes that a string alarm's pattern compiles to:
/// state `q`'s transitions are `trans[starts[q]..starts[q + 1]]`, each
/// (first byte, last byte, next state).
pub struct Dfa {
    pub starts: &'static [u16],
    pub trans: &'static [(u8, u8, u16)],
    pub accept: &'static [bool],
}

/// Runs an automaton over bytes.
///
/// # Arguments
///
/// * `dfa`  - The automaton; it starts in state 0.
/// * `data` - The bytes.
///
/// # Returns
///
/// Whether `dfa` accepts all of `data`.
pub fn dfa_match(dfa: &Dfa, data: &[u8]) -> bool {
    dfa_accepts(dfa.starts, dfa.trans, dfa.accept, data)
}

/// Runs an automaton, given by its parts, over bytes, as [`dfa_match`]
/// runs a [`Dfa`]: for automata made at run time, such as Python's.
///
/// # Arguments
///
/// * `starts` - Where each state's transitions start in `trans`, and
///              where the last state's end.
/// * `trans`  - Each transition: the lowest and highest byte it takes,
///              and the state it goes to.
/// * `accept` - Whether each state accepts.
/// * `data`   - The bytes.
///
/// # Returns
///
/// Whether the automaton accepts `data`; false if it is malformed.
pub fn dfa_accepts(
    starts: &[u16],
    trans: &[(u8, u8, u16)],
    accept: &[bool],
    data: &[u8],
) -> bool {
    let mut q = 0usize;
    for &b in data {
        let (Some(&a), Some(&z)) = (starts.get(q), starts.get(q + 1)) else {
            return false;
        };
        let Some(row) = trans.get(a as usize..z as usize) else {
            return false;
        };
        match row.iter().find(|&&(lo, hi, _)| lo <= b && b <= hi) {
            Some(&(_, _, next)) => q = next as usize,
            None => return false,
        }
    }
    accept.get(q).copied().unwrap_or(false)
}

/// Finds the alarm level of a string.
///
/// # Arguments
///
/// * `s`        - The string.
/// * `patterns` - (automaton, level) pairs, in order.
/// * `default`  - The level when no automaton matches `s`.
///
/// # Returns
///
/// The level of the first automaton that accepts all of `s`, else
/// `default`.
pub fn pattern_alarm(s: &str, patterns: &[(&Dfa, u8)], default: u8) -> u8 {
    patterns
        .iter()
        .find(|(d, _)| dfa_match(d, s.as_bytes()))
        .map_or(default, |p| p.1)
}

pub fn describe_f64<W: fmt::Write + ?Sized>(
    x: f64,
    out: &mut W,
) -> fmt::Result {
    write_double(x, out)
}

/// Writes a string as every runtime's `describe` does: in double quotes,
/// with `"` and backslash escaped by a backslash and control characters as
/// `\xNN`.
///
/// # Arguments
///
/// * `s`   - The string.
/// * `out` - Where to write it.
///
/// # Returns
///
/// `Ok(())` once the text is written.
///
/// # Errors
///
/// Any error from `out`.
pub fn describe_str<W: fmt::Write + ?Sized>(
    s: &str,
    out: &mut W,
) -> fmt::Result {
    out.write_char('"')?;
    for c in s.chars() {
        match c {
            '"' => out.write_str("\\\"")?,
            '\\' => out.write_str("\\\\")?,
            c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                write!(out, "\\x{:02x}", c as u32)?
            }
            c => out.write_char(c)?,
        }
    }
    out.write_char('"')
}

/// Text for an optional field that is absent.
pub const DESCRIBE_NONE: &str = "none";

/// Writes bytes as every runtime's `describe` does: `0x` then two lower
/// case hex digits a byte.
///
/// # Arguments
///
/// * `b`   - The bytes.
/// * `out` - Where to write them.
///
/// # Returns
///
/// `Ok(())` once the text is written.
///
/// # Errors
///
/// Any error from `out`.
pub fn describe_bytes<W: fmt::Write + ?Sized>(
    b: &[u8],
    out: &mut W,
) -> fmt::Result {
    out.write_str("0x")?;
    for x in b {
        write!(out, "{x:02x}")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounding_modes() {
        use Rounding::*;
        let cases = [
            (2.5, HalfAway, 3.0),
            (-2.5, HalfAway, -3.0),
            (-0.5, HalfAway, -1.0),
            (2.5, HalfUp, 3.0),
            (-2.5, HalfUp, -2.0),
            (-0.5, HalfUp, 0.0),
            (0.5, HalfUp, 1.0),
            (2.7, Trunc, 2.0),
            (-2.7, Trunc, -2.0),
            (-0.5, Trunc, 0.0),
        ];
        for (x, mode, want) in cases {
            assert_eq!(rounded(x, mode, false), want, "{x} {mode:?}");
        }
        // Negatives into unsigned integers: 0 as Yamcs makes them, or out
        // of range.
        assert_eq!(rounded(-3.7, HalfUp, true), 0.0);
        assert_eq!(round_to_int(-3.7, 0.0, 256.0, "x", HalfUp).unwrap(), 0.0);
        assert!(round_to_int(-3.7, 0.0, 256.0, "x", HalfAway).is_err());
        let u = IntEncoding::Unsigned;
        assert_eq!(f64_to_int(-3.7, 8, u, "x", HalfUp).unwrap(), 0);
        assert!(f64_to_int(-3.7, 8, u, "x", Trunc).is_err());
        assert!(f64_to_int(-3.7, 8, u, "x", HalfAway).is_err());
        assert_eq!(f64_to_int(2.5, 8, u, "x", Trunc).unwrap(), 2);
        assert!(rounded(f64::NEG_INFINITY, HalfUp, true).is_infinite());
    }

    /// A batch's 32-bit length bounds its capacity, and a larger one is
    /// refused rather than lowered.
    #[test]
    fn a_batch_holds_what_its_length_can_say() {
        assert_eq!(Batch::with_capacity(0).capacity(), 0);
    }

    /// See [`a_batch_holds_what_its_length_can_say`].
    #[cfg(target_pointer_width = "64")]
    #[test]
    #[should_panic(expected = "a batch's capacity is at most")]
    fn a_batch_larger_than_its_length_can_say_is_refused() {
        Batch::with_capacity(u32::MAX as usize + 1);
    }

    #[test]
    fn bit_fields_round_trip() {
        let mut buf = Buffer::with_capacity(16);
        let mut w = BitWriter::new(&mut buf);
        w.uint(3, 5);
        w.uint(11, 0x5a5);
        w.uint_order(32, true, 0x0102_0304);
        w.uint(64, u64::MAX - 1);
        let mut r = BitReader::new(buf.as_bytes());
        assert_eq!(r.uint(3, "a").unwrap(), 5);
        assert_eq!(r.uint(11, "b").unwrap(), 0x5a5);
        assert_eq!(r.uint_order(32, true, "c").unwrap(), 0x0102_0304);
        assert_eq!(r.uint(64, "d").unwrap(), u64::MAX - 1);
        assert_eq!(r.uint(8, "e"), Err(PacketError::Truncated { field: "e" }));
    }

    #[test]
    fn signed_encodings() {
        use IntEncoding::*;
        for enc in [TwosComplement, SignMagnitude, OnesComplement] {
            for v in [-127i64, -1, 0, 1, 127] {
                let raw = from_signed(v, 8, enc, "x").unwrap();
                assert_eq!(to_signed(raw, 8, enc), v, "{enc:?} {v}");
            }
            assert!(from_signed(128, 8, enc, "x").is_err());
        }
        assert_eq!(from_signed(-128, 8, TwosComplement, "x"), Ok(0x80));
        assert_eq!(to_signed(u64::MAX, 64, TwosComplement), -1);
    }

    #[test]
    fn bytes_and_zeros_overwrite() {
        // Aligned and unaligned, and over bits written before a seek back.
        let mut buf = Buffer::with_capacity(16);
        let mut w = BitWriter::new(&mut buf);
        w.bytes(&[0xff; 6]);
        w.seek(0, 0, "x").unwrap();
        w.bytes(&[0x12, 0x34]);
        w.uint(3, 0b101);
        w.bytes(&[0xab]);
        w.zeros(13);
        w.uint(4, 0);
        assert_eq!(buf.as_bytes(), &[0x12, 0x34, 0xb5, 0x60, 0x00, 0x0f]);
        let mut w = BitWriter::new(&mut buf);
        w.uint(4, 0xf);
        w.zeros(2);
        // Writing nothing past the end does not extend the packet.
        w.skip(18, "x").unwrap();
        w.zeros(0);
        w.bytes(&[]);
        assert_eq!(buf.as_bytes(), &[0xf0]);
    }

    #[test]
    fn huge_lengths_are_truncated() {
        // n * 8 would overflow usize; this must be an error, not a panic.
        let data = [0u8; 4];
        let mut r = BitReader::new(&data);
        assert_eq!(
            r.bytes(1 << 61, "x"),
            Err(PacketError::Truncated { field: "x" })
        );
        assert_eq!(
            r.bytes(usize::MAX, "x"),
            Err(PacketError::Truncated { field: "x" })
        );
        // A 32-bit size tag claiming 4 GiB is too long for a 64-bit field.
        let data = [0xff, 0xff, 0xff, 0xff, 0, 0, 0, 0];
        let spec = StringSpec {
            fixed_bits: Some(64),
            max_bits: 64,
            terminator: None,
            size_tag_bits: 32,
            charset: Charset::Utf8,
        };
        assert_eq!(
            read_string(&mut BitReader::new(&data), &spec, "s"),
            Err(PacketError::TooLong { field: "s" })
        );
    }

    #[test]
    fn binary32_rounding() {
        // The C and Python runtimes must give the same bits.
        assert_eq!(float_to_raw(3.4028235e38, 32), 0x7f7f_ffff);
        assert_eq!(float_to_raw(-3.4028235e38, 32), 0xff7f_ffff);
        assert_eq!(float_to_raw(3.402_823_567_797_336_2e38, 32), 0x7f7f_ffff);
        assert_eq!(float_to_raw(3.402_823_567_797_336_6e38, 32), 0x7f80_0000);
        assert_eq!(float_to_raw(1e39, 32), 0x7f80_0000);
        assert_eq!(float_to_raw(-1e39, 32), 0xff80_0000);
    }

    #[test]
    fn float_formats_match_their_standards() {
        use FloatFormat::*;
        let u = 2f64.powi(-23);
        // MIL-STD-1750A's own examples.
        for (x, raw) in [
            ((1.0 - u) * 2f64.powi(127), 0x7fff_ff7f),
            (0.625 * 16.0, 0x5000_0004),
            (0.25, 0x4000_00ff),
            (0.5 * 2f64.powi(-128), 0x4000_0080),
            (-1.0, 0x8000_0000),
            (-(0.5 + u) * 2f64.powi(-128), 0xbfff_ff80),
            (-(0.75 + u) * 16.0, 0x9fff_ff04),
        ] {
            assert_eq!(float_encode(Mil1750a, 32, x, "f"), Ok(raw), "{x}");
            assert_eq!(float_decode(Mil1750a, 32, raw, "f"), Ok(x));
        }
        assert_eq!(float_encode(Mil1750a, 48, -1.0, "f"), Ok(0x8000_0000_0000));
        assert_eq!(float_encode(Ibm, 32, -118.625, "f"), Ok(0xc276_a000));
        assert_eq!(float_encode(Dec, 32, 1.0, "f"), Ok(0x4080_0000));
        assert_eq!(
            float_decode(Dec, 32, 0x8000_0000, "f"),
            Err(PacketError::InvalidValue { field: "f" })
        );
        assert_eq!(float_encode(Ti, 32, -1.0, "f"), Ok(0xff80_0000));
        assert_eq!(float_encode(Ti, 32, 0.0, "f"), Ok(0x8000_0000));
        assert_eq!(
            float_encode(Ieee, 80, 1.0, "f"),
            Ok(0x3fff_8000_0000_0000_0000)
        );
        assert_eq!(float_encode(Ieee, 16, 65520.0, "f"), Ok(0x7c00));
        for x in [1.0 / 3.0, -2.5e-310, 1e300] {
            for bits in [80, 128] {
                let raw = float_encode(Ieee, bits, x, "f").unwrap();
                assert_eq!(float_decode(Ieee, bits, raw, "f"), Ok(x));
            }
        }
    }

    /// The bit at position `t` of a field, by the rule XTCE and the CCSDS
    /// Green Book give, worked out bit by bit apart from the runtime's
    /// group-at-a-time code.
    ///
    /// # Arguments
    ///
    /// * `v`     - The value.
    /// * `n`     - The field's size in bits.
    /// * `t`     - The position in the field, 0 first.
    /// * `lsb`   - Whether each group's first bit is its least significant.
    /// * `order` - The order in which the groups combine.
    ///
    /// # Returns
    ///
    /// The bit, 0 or 1.
    fn oracle_bit(v: u128, n: u32, t: u32, lsb: bool, order: ByteOrder) -> u8 {
        let (j, i, groups) = (t / 8, t % 8, n.div_ceil(8));
        let m = if j + 1 < groups || n % 8 == 0 {
            8
        } else {
            n % 8
        };
        let low = match order {
            ByteOrder::Big if j + 1 == groups => 0,
            ByteOrder::Big => n - 8 * (j + 1),
            ByteOrder::Little => 8 * j,
            ByteOrder::List(l) => 8 * u32::from(l[j as usize]),
        };
        ((v >> (low + if lsb { i } else { m - 1 - i })) & 1) as u8
    }

    /// Checks one field against `oracle_bit`: written between ones at bit
    /// `p`, then read back.
    ///
    /// # Arguments
    ///
    /// * `v`     - The value; only its low `n` bits count.
    /// * `n`     - The field's size in bits, 1 to 128.
    /// * `p`     - Where it starts, in bits.
    /// * `lsb`   - Whether each group's first bit is its least significant.
    /// * `order` - The order in which the groups combine.
    fn order_case(v: u128, n: u32, p: usize, lsb: bool, order: ByteOrder) {
        let v = if n == 128 { v } else { v & ((1u128 << n) - 1) };
        let mut buf = Buffer::with_capacity(32);
        let mut w = BitWriter::new(&mut buf);
        for _ in 0..p {
            w.uint(1, 1);
        }
        w.uint_bits(n, lsb, order, v);
        w.uint(8, 0xff);
        let total = p + n as usize + 8;
        let mut want = vec![0u8; total.div_ceil(8)];
        for k in 0..total {
            let bit = if k < p || k >= p + n as usize {
                1
            } else {
                oracle_bit(v, n, (k - p) as u32, lsb, order)
            };
            want[k / 8] |= bit << (7 - k % 8);
        }
        let what = format!("{n} bits at {p}, lsb {lsb}, {order:?}");
        assert_eq!(buf.as_bytes(), &want[..], "{what}");
        let mut r = BitReader::new(buf.as_bytes());
        r.seek(0, p as i64, "f").unwrap();
        assert_eq!(r.uint_bits(n, lsb, order, "f"), Ok(v), "{what}");
    }

    /// Every bit and byte order XTCE allows, for sizes 1 to 128 at every
    /// start within two bytes: big endian and most significant bit first
    /// at any size, and the other orders, and byte order lists, for whole
    /// bytes or a byte or less.
    #[test]
    fn every_bit_and_byte_order() {
        let lists: [&[u8]; 5] =
            [&[0, 1], &[1, 2, 0], &[2, 3, 0, 1], &[4, 0, 3, 1, 2], &[]];
        let mut seed = 0x9e37_79b9_7f4a_7c15_f39c_c060_5ced_c834u128;
        for n in 1..=128u32 {
            for p in 0..16 {
                seed = seed
                    .wrapping_mul(0x2360_ed05_1fc6_5da4_4385_df64_9fcc_f645)
                    .wrapping_add(0x5851_f42d_4c95_7f2d_1405_7b7e_f767_814f);
                let v = seed;
                order_case(v, n, p, false, ByteOrder::Big);
                if n <= 8 || n % 8 == 0 {
                    order_case(v, n, p, true, ByteOrder::Big);
                    order_case(v, n, p, false, ByteOrder::Little);
                    order_case(v, n, p, true, ByteOrder::Little);
                }
                if let Some(l) = lists.get((n / 8).wrapping_sub(2) as usize) {
                    if n % 8 == 0 && !l.is_empty() {
                        order_case(v, n, p, false, ByteOrder::List(l));
                        order_case(v, n, p, true, ByteOrder::List(l));
                    }
                }
            }
        }
        // The Green Book's example: 24 bits, least significant bit first,
        // bytes most significant first: each byte reversed in the stream.
        let mut buf = Buffer::with_capacity(4);
        let mut w = BitWriter::new(&mut buf);
        w.uint_bits(24, true, ByteOrder::List(&[2, 1, 0]), 0x01_0203);
        assert_eq!(buf.as_bytes(), &[0x80, 0x40, 0xc0]);
    }

    /// Yamcs's and space_packet_parser's little-endian layouts, for
    /// `--resolve-open little-endian`, give the values those tools gave
    /// for tests/interop's orders.xtce (Yamcs 5.14.1 and
    /// space_packet_parser 6.2.0).
    #[test]
    fn yamcs_and_spp_little_endian() {
        const SIZES: [u32; 8] = [3, 13, 12, 4, 8, 16, 5, 11];
        let data = [0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef, 0x01];
        let yamcs = [0x1, 0x460, 0x745, 0x6, 0x89, 0xcdab, 0xf, 0xf];
        let spp = [0x0, 0x2301, 0x5604, 0x7, 0x89, 0xcdab, 0x1d, 0x107];
        let mut r = BitReader::new(&data);
        for (n, v) in SIZES.iter().zip(yamcs) {
            assert_eq!(r.uint_yamcs(*n, "f"), Ok(v), "{n}");
        }
        let mut buf = Buffer::with_capacity(9);
        let mut w = BitWriter::new(&mut buf);
        for (n, v) in SIZES.iter().zip(yamcs) {
            w.uint_yamcs(*n, v);
        }
        assert_eq!(buf.as_bytes(), &data);
        let mut r = BitReader::new(&data);
        for (n, v) in SIZES.iter().zip(spp) {
            assert_eq!(r.uint_spp(*n, "f"), Ok(v), "{n}");
        }
        // 13 bits read as 0x2301 (0x0123 swapped), but none as 0x00ff,
        // whose bytes swapped need 16 bits.
        let mut buf = Buffer::with_capacity(4);
        let mut w = BitWriter::new(&mut buf);
        assert_eq!(w.uint_spp(13, 0x2301, "f"), Ok(()));
        assert_eq!(
            w.uint_spp(13, 0x00ff, "f"),
            Err(PacketError::OutOfRange { field: "f" })
        );
        let mut r = BitReader::new(buf.as_bytes());
        assert_eq!(r.uint_spp(13, "f"), Ok(0x2301));
    }

    #[test]
    fn byte_and_bit_orders() {
        let mut buf = Buffer::with_capacity(16);
        let mut w = BitWriter::new(&mut buf);
        // Least significant bit first, little endian, in CCSDS bit
        // numbering: each field's first bit sent is its least significant.
        w.uint_bits(3, true, ByteOrder::Little, 0b101);
        w.uint_bits(13, true, ByteOrder::Little, 0x1abc);
        w.uint_bits(32, false, ByteOrder::List(&[2, 3, 0, 1]), 0x0a0b_0c0d);
        assert_eq!(buf.as_bytes(), &[0xa7, 0xab, 0x0b, 0x0a, 0x0d, 0x0c]);
        let mut r = BitReader::new(buf.as_bytes());
        assert_eq!(r.uint_bits(3, true, ByteOrder::Little, "a"), Ok(0b101));
        assert_eq!(r.uint_bits(13, true, ByteOrder::Little, "b"), Ok(0x1abc));
        assert_eq!(
            r.uint_bits(32, false, ByteOrder::List(&[2, 3, 0, 1]), "c"),
            Ok(0x0a0b_0c0d)
        );
    }

    #[test]
    fn bcd() {
        assert_eq!(bcd_decode(0x1234, 16, true, "x"), Ok(1234));
        assert_eq!(bcd_decode(0x0102, 16, false, "x"), Ok(12));
        assert_eq!(
            bcd_decode(0x1a, 8, true, "x"),
            Err(PacketError::InvalidValue { field: "x" })
        );
        assert_eq!(bcd_encode(1234, 16, true, "x"), Ok(0x1234));
        assert_eq!(bcd_encode(99, 16, false, "x"), Ok(0x0909));
        assert!(bcd_encode(100, 16, false, "x").is_err());
    }

    #[test]
    fn dynamic_sizes() {
        assert_eq!(dynamic_size(5.0, 1.0, -1.0, 1, 10, "f"), Ok(4));
        assert_eq!(dynamic_size(24.0, 1.0, 0.0, 8, 3, "f"), Ok(3));
        assert_eq!(dynamic_size(3.0, 8.0, 0.0, 8, 3, "f"), Ok(3));
        for (x, slope, unit, max) in [
            (0.0, 1.0, 1, 10),      // negative after the intercept
            (12.0, 1.0, 1, 10),     // more than max
            (5.0, 0.5, 1, 10),      // not whole
            (12.0, 1.0, 8, 10),     // not whole bytes
            (f64::NAN, 1.0, 1, 10), // not a number
        ] {
            let intercept = if x == 0.0 { -1.0 } else { 0.0 };
            assert_eq!(
                dynamic_size(x, slope, intercept, unit, max, "f"),
                Err(PacketError::BadSize { field: "f" })
            );
        }
    }

    #[test]
    fn splines_invert() {
        let pts = [(0.0, -50.0), (128.0, 0.0), (255.0, 100.0)];
        let y = spline(200.0, &pts, 1, false, "t").unwrap();
        let x = spline_inverse(y, &pts, false, "t").unwrap();
        assert!((x - 200.0).abs() < 1e-9);
        assert!(spline(300.0, &pts, 1, false, "t").is_err());
        assert_eq!(spline(10.0, &pts, 0, false, "t").unwrap(), -50.0);
    }

    #[test]
    fn messages_for_names_known_only_at_run_time() {
        let errors = [
            PacketError::Truncated { field: "f" },
            PacketError::Mismatch {
                container: "c",
                criterion: "x == 1",
            },
            PacketError::NoAlgorithm { name: "h" },
            PacketError::Unset { field: "f" },
        ];
        for e in errors {
            let (a, b) = e.names();
            let mut text = String::new();
            write_error_message(e.kind(), a, b, &mut text)
                .unwrap()
                .unwrap();
            assert_eq!(text, e.to_string());
            assert!(PacketError::KINDS.contains(&e.kind()));
        }
        let mut text = String::new();
        assert!(write_error_message("Nonsense", "", "", &mut text).is_none());
    }

    #[test]
    fn nothing_is_read_past_the_end() {
        let data = [0u8; 2];
        let mut r = BitReader::new(&data);
        r.seek(24, 0, "s").unwrap();
        let truncated = PacketError::Truncated { field: "f" };
        assert_eq!(r.bytes(0, "f"), Err(truncated.clone()));
        assert_eq!(r.uint(0, "f"), Err(truncated));
        let mut r = BitReader::new(&data);
        r.seek(16, 0, "s").unwrap();
        assert_eq!(r.bytes(0, "f"), Ok(Vec::new()));
    }

    #[test]
    fn a_reader_resumes_where_it_was() {
        let data = [0xab, 0xcd, 0xef];
        let mut r = BitReader::new(&data);
        assert_eq!(r.uint(4, "f"), Ok(0xa));
        r.set_lsb(true);
        let (d, st) = (r.data(), r.state());
        let mut again = BitReader::resume(d, st);
        assert_eq!(again.uint(8, "f"), Ok(0xbc));
        assert_eq!(again.state().pos, 12);
        assert!(again.state().lsb);
    }

    #[test]
    fn a_writer_resumes_where_it_was() {
        let mut buf = Buffer::with_capacity(4);
        let pos = {
            let mut w = BitWriter::new(&mut buf);
            w.uint(4, 0xa);
            w.position()
        };
        let mut w = BitWriter::resume(&mut buf, pos, false);
        w.uint(12, 0xbcd);
        assert_eq!(buf.as_bytes(), [0xab, 0xcd]);
    }

    #[test]
    fn segments_lay_out_as_they_are_gathered() {
        let b = segment_bytes(0x2d, 6);
        assert_eq!(b, [0xb4, 0, 0, 0, 0, 0, 0, 0]);
        let mut buf = Buffer::with_capacity(8);
        let mut w = BitWriter::new(&mut buf);
        w.uint(6, 0x2d);
        assert_eq!(w.segment_bits(6), 0x2d);
    }

    #[test]
    fn alarm_states_keep_their_samples_in_any_storage() {
        let mut a = AlarmState::<2>::new();
        let mut v = AlarmStateIn::with_storage(vec![0.0; 2], vec![0.0; 2]);
        for (x, t) in [(1.0, 0.0), (2.0, 1.0), (4.0, 2.0)] {
            a.push(x, t);
            v.push(x, t);
        }
        assert_eq!(a.change(8.0, 3.0, 2, true, false), Some(3.0));
        assert_eq!(v.change(8.0, 3.0, 2, true, false), Some(3.0));
        let kept: Vec<_> = v.samples().collect();
        assert_eq!(kept, [(2.0, 1.0), (4.0, 2.0)]);
        assert_eq!(v.update(2, 1, 1), 2);
        assert_eq!((v.level(), v.runs()), (2, (1, 0)));
    }

    #[test]
    fn synchronizers_find_the_same_frames_in_any_storage() {
        let spec = FrameSpec {
            frame_bits: 16,
            pattern: &[0xa5],
            mask: &[0xff],
            pattern_bits: 8,
            location: 0,
            max_errors: 0,
            aperture: 0,
            verify: 1,
            check: 1,
            invert_after: 0,
            pcm: Pcm::Nrzl,
            inverted: false,
        };
        let data = [0x00, 0xa5, 0x01, 0xa5, 0x02, 0xa5, 0x03];
        let mut fixed = FrameSync::<128, 2>::new(spec);
        let bits = vec![0u8; spec.kept_bits()];
        let mut sized = FrameSyncIn::with_storage(spec, bits, vec![0u8; 2]);
        let (mut a, mut b) = (Vec::new(), Vec::new());
        fixed.push(&data, |f| a.push(f.to_vec()));
        sized.push(&data, |f| b.push(f.to_vec()));
        assert_eq!(a, [vec![0xa5, 0x01], vec![0xa5, 0x02]]);
        assert_eq!(a, b);
    }
}
