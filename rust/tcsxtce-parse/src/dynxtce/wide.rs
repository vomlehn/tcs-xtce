//! Integers of more than 64 bits, up to tcs-xtce's limit of 128. The
//! runtime reads and writes them as `u128`s and `i128`s, as the code
//! generated for a mission does, and the interpreter holds the values as
//! [`WideInt`]s, which hold both, so that nothing is allocated for them.

use std::cmp::Ordering;

use crate::packet::{
    self as pk, BitReader, BitWriter, ByteOrder, IntEncoding, PacketError,
};
use num_bigint::{BigInt, Sign};

/// The bytes of a [`WideInt`]'s two's complement, from
/// [`WideInt::to_le_bytes`].
pub const WIDE_BYTES: usize = 24;

/// An integer of more than 64 bits, as the codec holds it: every value of
/// an `i128` and of a `u128`, as a 192-bit two's complement integer of a
/// high word and a low one. Its derived order compares the high word,
/// signed, and then the low one, unsigned, which is how two's complement
/// integers order.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WideInt {
    /// The top 64 bits: 0 or -1, the low word's sign extended, for every
    /// value the codec holds.
    hi: i64,
    /// The low 128 bits.
    lo: u128,
}

impl WideInt {
    /// Gives the integer's two's complement bytes.
    ///
    /// # Returns
    ///
    /// Its [`WIDE_BYTES`] bytes, least significant first.
    pub fn to_le_bytes(&self) -> [u8; WIDE_BYTES] {
        let mut out = [0u8; WIDE_BYTES];
        out[..16].copy_from_slice(&self.lo.to_le_bytes());
        out[16..].copy_from_slice(&self.hi.to_le_bytes());
        out
    }
}

/// Gives a signed integer as a wide one.
///
/// # Arguments
///
/// * `x` - The integer.
///
/// # Returns
///
/// It.
pub fn from_i128(x: i128) -> WideInt {
    WideInt {
        hi: if x < 0 { -1 } else { 0 },
        lo: x as u128,
    }
}

/// Gives an unsigned integer as a wide one.
///
/// # Arguments
///
/// * `x` - The integer.
///
/// # Returns
///
/// It.
pub fn from_u128(x: u128) -> WideInt {
    WideInt { hi: 0, lo: x }
}

/// Gives a wide integer as an `i128`.
///
/// # Arguments
///
/// * `w` - The integer.
///
/// # Returns
///
/// It, or `None` if an `i128` doesn't hold it.
pub fn to_i128(w: &WideInt) -> Option<i128> {
    let x = w.lo as i128;
    (from_i128(x) == *w).then_some(x)
}

/// Gives a wide integer as a `u128`.
///
/// # Arguments
///
/// * `w` - The integer.
///
/// # Returns
///
/// It, or `None` if a `u128` doesn't hold it.
pub fn to_u128(w: &WideInt) -> Option<u128> {
    (w.hi == 0).then_some(w.lo)
}

/// Gives a wide integer as an `i64`.
///
/// # Arguments
///
/// * `w` - The integer.
///
/// # Returns
///
/// It, or `None` if an `i64` doesn't hold it.
pub fn to_i64(w: &WideInt) -> Option<i64> {
    to_i128(w).and_then(|x| i64::try_from(x).ok())
}

/// Gives a wide integer as a `u64`.
///
/// # Arguments
///
/// * `w` - The integer.
///
/// # Returns
///
/// It, or `None` if a `u64` doesn't hold it.
pub fn to_u64(w: &WideInt) -> Option<u64> {
    to_u128(w).and_then(|x| u64::try_from(x).ok())
}

/// Gives a wide integer as a float.
///
/// # Arguments
///
/// * `w` - The integer.
///
/// # Returns
///
/// The nearest float, ties to even.
pub fn to_f64(w: &WideInt) -> f64 {
    if let Some(x) = to_i128(w) {
        x as f64
    } else if w.hi >= 0 {
        w.lo as f64
    } else if w.lo == 0 {
        // -2^128, the least the two words hold with a high word of -1.
        -(2f64.powi(128))
    } else {
        // Its magnitude, 2^128 - lo, rounded once.
        -(w.lo.wrapping_neg() as f64)
    }
}

/// Gives a document's integer as a wide one, without allocating.
///
/// # Arguments
///
/// * `b` - The integer.
///
/// # Returns
///
/// It, or `None` if neither an `i128` nor a `u128` holds it.
pub fn from_big(b: &BigInt) -> Option<WideInt> {
    if let Ok(x) = i128::try_from(b) {
        return Some(from_i128(x));
    }
    u128::try_from(b).ok().map(from_u128)
}

/// Gives an integer of two's complement, least significant byte first,
/// as a wide one, without allocating.
///
/// # Arguments
///
/// * `b` - The bytes.
///
/// # Returns
///
/// It, or `None` if neither an `i128` nor a `u128` holds it.
pub fn from_le_bytes(b: &[u8]) -> Option<WideInt> {
    let negative = b.last().is_some_and(|x| x & 0x80 != 0);
    let fill = if negative { 0xff } else { 0 };
    // Past 16 bytes, everything must be the sign's.
    if b.len() > 16 && b[16..].iter().any(|&x| x != fill) {
        return None;
    }
    let mut lo = [fill; 16];
    let n = b.len().min(16);
    lo[..n].copy_from_slice(&b[..n]);
    let lo = u128::from_le_bytes(lo);
    if !negative {
        return Some(from_u128(lo));
    }
    // A negative value an i128 holds has its top bit set.
    (lo >> 127 != 0).then(|| from_i128(lo as i128))
}

/// Gives a wide integer as a `BigInt`, which allocates.
///
/// # Arguments
///
/// * `w` - The integer.
///
/// # Returns
///
/// It.
pub fn to_big(w: &WideInt) -> BigInt {
    BigInt::from_signed_bytes_le(&w.to_le_bytes())
}

/// Compares a wide integer with a document's integer, without
/// allocating.
///
/// # Arguments
///
/// * `w` - The wide integer.
/// * `b` - The document's.
///
/// # Returns
///
/// How the first compares with the second.
pub fn cmp_big(w: &WideInt, b: &BigInt) -> Ordering {
    match from_big(b) {
        Some(v) => w.cmp(&v),
        // Past every wide integer.
        None if b.sign() == Sign::Minus => Ordering::Greater,
        None => Ordering::Less,
    }
}

/// The name the interpreter gives the runtime's helpers for a field.
const F: &str = "field";

/// The most bytes a wide field may take: tcs-xtce's limit of 128 bits
/// (`MAX_INT_BITS`), which the parser holds documents to.
pub const MAX_BYTES: usize = 16;

/// How a wide integer is encoded.
#[derive(Debug, Clone, Copy)]
pub struct Wide<'a> {
    /// Its bits.
    pub bits: u32,
    /// Whether its bits are least significant first.
    pub lsb: bool,
    /// Its byte order.
    pub order: ByteOrder<'a>,
    /// Whether it is little endian as space_packet_parser reads it
    /// (`--resolve-open partial-byte-order:padded-bytes-reversed`), which
    /// `order` doesn't say.
    pub spp: bool,
    /// Its integer encoding.
    pub enc: IntEncoding,
    /// Whether it is BCD, and if so packed.
    pub bcd: Option<bool>,
    /// Whether its value is signed.
    pub signed: bool,
}

/// Gives a wide integer as the value an encoding is written from.
///
/// # Arguments
///
/// * `v`      - The integer.
/// * `signed` - Whether the encoding's value is signed.
///
/// # Returns
///
/// It as a signed value, or else as an unsigned one.
///
/// # Errors
///
/// OutOfRange, if neither holds it: past an `i128` when signed, or
/// negative when not.
fn value_of(v: &WideInt, signed: bool) -> pk::Result<Result<i128, u128>> {
    let bad = PacketError::OutOfRange { field: F };
    if signed {
        to_i128(v).map(Ok).ok_or(bad)
    } else {
        to_u128(v).map(Err).ok_or(bad)
    }
}

/// Reads a raw field of more than 64 bits, decoding any BCD.
///
/// # Arguments
///
/// * `r` - The reader.
/// * `e` - How it is encoded.
///
/// # Returns
///
/// The raw field, or the BCD's value.
///
/// # Errors
///
/// The runtime's.
fn read_raw(r: &mut BitReader<'_>, e: Wide) -> pk::Result<u128> {
    let x = if e.spp {
        r.le_spp_wide(e.bits, F)?
    } else {
        r.wide(e.bits, e.lsb, e.order, F)?
    };
    match e.bcd {
        Some(packed) => pk::wide_bcd_decode(x, e.bits, packed, F),
        None => Ok(x),
    }
}

/// Writes a raw field of more than 64 bits, encoding it as BCD first if
/// it is.
///
/// # Arguments
///
/// * `w`   - The writer.
/// * `e`   - How it is encoded.
/// * `raw` - The raw field, or the BCD's value.
///
/// # Errors
///
/// The runtime's.
fn write_raw(w: &mut BitWriter<'_>, e: Wide, raw: u128) -> pk::Result<()> {
    let raw = match e.bcd {
        Some(packed) => pk::wide_bcd_encode(raw, e.bits, packed, F)?,
        None => raw,
    };
    if e.spp {
        w.le_spp_wide(e.bits, raw, F)?;
    } else {
        w.wide(e.bits, e.lsb, e.order, &raw.to_le_bytes())?;
    }
    Ok(())
}

/// Reads a wide integer.
///
/// # Arguments
///
/// * `r` - The reader.
/// * `e` - How it is encoded.
///
/// # Returns
///
/// The value.
///
/// # Errors
///
/// The runtime's.
pub fn read(r: &mut BitReader<'_>, e: Wide) -> pk::Result<WideInt> {
    let x = read_raw(r, e)?;
    Ok(if e.signed {
        from_i128(pk::wide_to_signed(x, e.bits, e.enc))
    } else {
        from_u128(x)
    })
}

/// Writes a wide integer.
///
/// # Arguments
///
/// * `w` - The writer.
/// * `e` - How it is encoded.
/// * `v` - The value.
///
/// # Errors
///
/// OutOfRange, if the encoding can't hold it.
pub fn write(w: &mut BitWriter<'_>, e: Wide, v: &WideInt) -> pk::Result<()> {
    let raw = match value_of(v, e.signed && e.bcd.is_none())? {
        Ok(s) => pk::wide_from_signed(s, e.bits, e.enc, F)?,
        Err(u) if e.bcd.is_some() => u,
        Err(u) => pk::wide_from_unsigned(u, e.bits, F)?,
    };
    write_raw(w, e, raw)
}

/// Gives the raw value of more than 64 bits that a float is written as,
/// rounded, for a float or calibrated integer.
///
/// # Arguments
///
/// * `e`    - How it is encoded.
/// * `y`    - The value, after any inverse calibrator.
/// * `mode` - How it is rounded.
///
/// # Returns
///
/// The raw value, signed when the encoding is.
///
/// # Errors
///
/// OutOfRange, if the encoding can't hold the rounded value.
pub fn raw_of_f64(e: Wide, y: f64, mode: pk::Rounding) -> pk::Result<WideInt> {
    let raw = pk::f64_to_wide(y, e.bits, e.enc, F, mode)?;
    Ok(if e.signed {
        from_i128(pk::wide_to_signed(raw, e.bits, e.enc))
    } else {
        from_u128(raw)
    })
}

/// Reads the raw integer encoding of more than 64 bits of a float or
/// calibrated integer as a float.
///
/// # Arguments
///
/// * `r` - The reader.
/// * `e` - How it is encoded.
///
/// # Returns
///
/// The raw value as a float.
///
/// # Errors
///
/// The runtime's.
pub fn read_f64(r: &mut BitReader<'_>, e: Wide) -> pk::Result<f64> {
    let x = read_raw(r, e)?;
    Ok(pk::wide_int_to_f64(x, e.bits, e.enc))
}

/// Writes a float, rounded, as the raw integer encoding of more than 64
/// bits of a float or calibrated integer.
///
/// # Arguments
///
/// * `w`    - The writer.
/// * `e`    - How it is encoded.
/// * `y`    - The value, after any inverse calibrator.
/// * `mode` - How it is rounded.
///
/// # Errors
///
/// OutOfRange, if the encoding can't hold the rounded value.
pub fn write_f64(
    w: &mut BitWriter<'_>,
    e: Wide,
    y: f64,
    mode: pk::Rounding,
) -> pk::Result<()> {
    let raw = pk::f64_to_wide(y, e.bits, e.enc, F, mode)?;
    write_raw(w, e, raw)
}
