//! Strings: their character sets, layouts, reading and writing, as the C
//! interface's string functions give them.
//!
//! The C interface names a character set by a number, `XTCE_PK_UTF8` and
//! so on, and takes any number: these functions do with a number that is
//! no character set what C's did, which [`crate::packet::Charset`] can't
//! say.  They differ from [`crate::packet`]'s string functions in what
//! they do when a buffer is too small, which is the caller's here, and in
//! the order they find errors in, which is C's.

use super::FlatWriter;
use crate::packet::{mask, BitReader, PacketError, Result, WINDOWS_1252};

/// UTF-8: `XTCE_PK_UTF8`.
pub const UTF8: i32 = 0;
/// US-ASCII: `XTCE_PK_ASCII`.
pub const ASCII: i32 = 1;
/// ISO-8859-1: `XTCE_PK_LATIN1`.
pub const LATIN1: i32 = 2;
/// Windows-1252: `XTCE_PK_WINDOWS1252`.
pub const WINDOWS1252: i32 = 3;
/// UTF-16 with a byte order mark, written big endian: `XTCE_PK_UTF16`.
pub const UTF16: i32 = 4;
/// UTF-16BE: `XTCE_PK_UTF16BE`.
pub const UTF16BE: i32 = 5;
/// UTF-16LE: `XTCE_PK_UTF16LE`.
pub const UTF16LE: i32 = 6;
/// UTF-16 with a byte order mark, written little endian:
/// `XTCE_PK_UTF16_BOM_LE`.
pub const UTF16_BOM_LE: i32 = 7;
/// UTF-16 as Java has it: `XTCE_PK_UTF16_JAVA`.
pub const UTF16_JAVA: i32 = 8;
/// UTF-32 with a byte order mark, written big endian: `XTCE_PK_UTF32`.
pub const UTF32: i32 = 9;
/// UTF-32BE: `XTCE_PK_UTF32BE`.
pub const UTF32BE: i32 = 10;
/// UTF-32LE: `XTCE_PK_UTF32LE`.
pub const UTF32LE: i32 = 11;
/// UTF-32 with a byte order mark, written little endian:
/// `XTCE_PK_UTF32_BOM_LE`.
pub const UTF32_BOM_LE: i32 = 12;
/// UTF-32 as Java has it: `XTCE_PK_UTF32_JAVA`.
pub const UTF32_JAVA: i32 = 13;

/// The most bytes a terminator may have.  C's window on the bytes read or
/// written holds no more; a longer one is refused with
/// [`PacketError::BadSize`] where C's would overrun it.
pub const MAX_TERMINATOR: usize = 16;

/// Gives the bytes in one code unit of a character set.
///
/// # Arguments
///
/// * `cs` - The character set's number.
///
/// # Returns
///
/// 4 from [`UTF32`] on, 2 from [`UTF16`], else 1.
pub fn code_unit(cs: i32) -> usize {
    if cs >= UTF32 {
        4
    } else if cs >= UTF16 {
        2
    } else {
        1
    }
}

/// Tells whether a character set may start with a byte order mark, which
/// then gives its byte order, though it need not.
///
/// # Arguments
///
/// * `cs` - The character set's number.
///
/// # Returns
///
/// Whether it may: Java's UTF-16 and UTF-32.
pub fn optional_bom(cs: i32) -> bool {
    cs == UTF16_JAVA || cs == UTF32_JAVA
}

/// Tells whether a character set must start with a byte order mark.
///
/// # Arguments
///
/// * `cs` - The character set's number.
///
/// # Returns
///
/// Whether it must: XTCE's UTF-16 and UTF-32.
pub fn has_bom(cs: i32) -> bool {
    matches!(cs, UTF16 | UTF16_BOM_LE | UTF32 | UTF32_BOM_LE)
}

/// Tells whether a character set is written little endian.
///
/// # Arguments
///
/// * `cs` - The character set's number.
///
/// # Returns
///
/// Whether it is.
pub fn little(cs: i32) -> bool {
    matches!(cs, UTF16LE | UTF32LE | UTF16_BOM_LE | UTF32_BOM_LE)
}

/// Layout of a string field, as the C interface's `xtce_pk_string_spec`
/// gives it.  At most one of `terminator` and `size_tag_bits` is used; a
/// fixed size with neither (`size_tag_bits` 0) is the string's own: all
/// of its bytes, zeros too.
#[derive(Debug, Clone, Copy)]
pub struct Spec<'a> {
    /// Bits the field always occupies, or `None` for a variable size.
    pub fixed_bits: Option<usize>,
    /// Upper bound on the bits the field occupies.
    pub max_bits: usize,
    /// The bytes that end the string, found only where a code unit
    /// starts, or `None`.
    pub terminator: Option<&'a [u8]>,
    /// The size of the size tag in bits, or 0 for none.
    pub size_tag_bits: u32,
    /// The character set's number, [`UTF8`] and so on.
    pub charset: i32,
}

impl<'a> Spec<'a> {
    /// Makes the spec of a string whose size another field gives.
    ///
    /// # Arguments
    ///
    /// * `bytes` - The string's size in bytes.
    ///
    /// # Returns
    ///
    /// This spec, with the field exactly `bytes` bytes.
    pub fn sized(&self, bytes: usize) -> Spec<'a> {
        Spec {
            fixed_bits: Some(bytes.wrapping_mul(8)),
            max_bits: bytes.wrapping_mul(8),
            ..*self
        }
    }
}

/// Checks that bytes are well-formed UTF-8: no overlongs, surrogates or
/// values beyond U+10FFFF.
///
/// # Arguments
///
/// * `s` - The bytes.
///
/// # Returns
///
/// Whether they are.
pub fn valid_utf8(s: &[u8]) -> bool {
    core::str::from_utf8(s).is_ok()
}

/// Finds a string's terminator where a code unit starts.
///
/// # Arguments
///
/// * `b`    - The string's bytes.
/// * `term` - The terminator's bytes.
/// * `unit` - The bytes in one code unit.
///
/// # Returns
///
/// The first position of `term` in `b` that starts a code unit, or the
/// length of `b` if there is none.
pub fn find_unit(b: &[u8], term: &[u8], unit: usize) -> usize {
    let mut i = 0;
    while i + term.len() <= b.len() {
        if &b[i..i + term.len()] == term {
            return i;
        }
        if unit == 0 {
            break;
        }
        i += unit;
    }
    b.len()
}

/// Gives the error for a string that is too long.
///
/// # Arguments
///
/// * `field` - The string's name.
///
/// # Returns
///
/// `TooLong`, naming it.
fn too_long(field: &'static str) -> PacketError {
    PacketError::TooLong { field }
}

/// Reads the bytes of a string's content, before its terminator, as they
/// are in the packet.
///
/// # Arguments
///
/// * `r`     - The reader, at the field.
/// * `spec`  - The string's layout.
/// * `field` - The string's name, for errors.
/// * `b`     - Filled in with the content's bytes; its size is the most
///             there may be.
/// * `n`     - Set to how many bytes of content there are (0 first, and
///             as far as it got if reading fails).
///
/// # Errors
///
/// `TooLong` if the content doesn't fit in `b` or its size tag exceeds
/// the field, `Truncated` if the packet ends first, and `BadSize` if the
/// terminator of a variable-size string is longer than
/// [`MAX_TERMINATOR`].
pub fn read_wire(
    r: &mut BitReader<'_>,
    spec: &Spec,
    field: &'static str,
    b: &mut [u8],
    n: &mut usize,
) -> Result<()> {
    let start = r.position();
    let unit = code_unit(spec.charset);
    let cap = b.len();
    let tag = spec.size_tag_bits;
    *n = 0;
    match (spec.fixed_bits, spec.terminator) {
        (Some(bits), Some(term)) => {
            let len = bits / 8;
            if len > cap {
                return Err(too_long(field));
            }
            r.bytes_to(&mut b[..len], field)?;
            *n = find_unit(&b[..len], term, unit);
        }
        (Some(bits), None) if tag == 0 => {
            // Neither a terminator nor a size tag: the whole field, zeros
            // too.
            let len = bits / 8;
            if len > cap {
                return Err(too_long(field));
            }
            r.bytes_to(&mut b[..len], field)?;
            *n = len;
        }
        (Some(bits), None) => {
            let v = r.tag(tag, field)?;
            if v > cap as u64
                || v.wrapping_mul(8).wrapping_add(u64::from(tag)) > bits as u64
            {
                return Err(too_long(field));
            }
            *n = v as usize;
            r.bytes_to(&mut b[..*n], field)?;
            r.seek(start, bits as i64, field)?;
        }
        (None, Some(term)) => read_terminated(r, spec, term, field, b, n)?,
        (None, None) => {
            let v = r.tag(tag, field)?;
            if v > cap as u64
                || v.wrapping_mul(8).wrapping_add(u64::from(tag))
                    > spec.max_bits as u64
            {
                return Err(too_long(field));
            }
            *n = v as usize;
            r.bytes_to(&mut b[..*n], field)?;
        }
    }
    Ok(())
}

/// Reads the content of a variable-size string that a terminator ends, a
/// code unit at a time.  The last bytes read wait in a window until it is
/// clear that they don't start the terminator.
///
/// # Arguments
///
/// * `r`     - The reader, at the field.
/// * `spec`  - The string's layout.
/// * `term`  - Its terminator.
/// * `field` - The string's name, for errors.
/// * `b`     - Filled in with the content's bytes.
/// * `n`     - Set to how many bytes of content there are.
///
/// # Errors
///
/// As [`read_wire`]'s.
fn read_terminated(
    r: &mut BitReader<'_>,
    spec: &Spec,
    term: &[u8],
    field: &'static str,
    b: &mut [u8],
    n: &mut usize,
) -> Result<()> {
    let unit = code_unit(spec.charset);
    let t = term.len();
    if t > MAX_TERMINATOR {
        return Err(PacketError::BadSize { field });
    }
    let mut win = [0u8; MAX_TERMINATOR + 4];
    let (mut total, mut wn) = (0usize, 0usize);
    loop {
        if (total + unit) * 8 > spec.max_bits {
            return Err(too_long(field));
        }
        r.bytes_to(&mut win[wn..wn + unit], field)?;
        wn += unit;
        total += unit;
        if wn >= t && (total - t) % unit == 0 && &win[wn - t..wn] == term {
            wn -= t;
            break;
        }
        let mut k = 0;
        while wn >= t && k + t <= wn {
            if *n == b.len() {
                return Err(too_long(field));
            }
            b[*n] = win[k];
            *n += 1;
            k += 1;
        }
        if k > 0 {
            win.copy_within(k..wn, 0);
            wn -= k;
        }
    }
    if *n + wn > b.len() {
        return Err(too_long(field));
    }
    b[*n..*n + wn].copy_from_slice(&win[..wn]);
    *n += wn;
    Ok(())
}

/// Appends a code point to a string as UTF-8.
///
/// # Arguments
///
/// * `c`   - The code point.
/// * `out` - The string's buffer; its size is the most bytes it holds.
/// * `len` - The string's length in bytes, increased by the bytes
///           appended.
///
/// # Returns
///
/// True, or false, appending nothing, if `c` is not a Unicode scalar
/// value or doesn't fit.
pub fn put_utf8(c: u32, out: &mut [u8], len: &mut usize) -> bool {
    let Some(ch) = char::from_u32(c) else {
        return false;
    };
    let k = ch.len_utf8();
    match out.get_mut(*len..len.saturating_add(k)) {
        Some(o) if *len <= usize::MAX - k => {
            ch.encode_utf8(o);
            *len += k;
            true
        }
        _ => false,
    }
}

/// Decodes one UTF-8 sequence, as C's `xtce_pk_next_utf8` does: the
/// bytes are taken to be valid UTF-8, and a byte past the end of `s` is
/// read as 0.
///
/// # Arguments
///
/// * `s` - Valid UTF-8.
/// * `i` - The position of the sequence in `s`, advanced past it.
///
/// # Returns
///
/// The sequence's code point.
pub fn next_utf8(s: &[u8], i: &mut usize) -> u32 {
    let at = |j: usize| u32::from(s.get(j).copied().unwrap_or(0));
    let mut c = at(*i);
    let more = if c < 0x80 {
        0
    } else if c < 0xe0 {
        1
    } else if c < 0xf0 {
        2
    } else {
        3
    };
    if more > 0 {
        c &= 0x3f >> more;
    }
    for k in 1..=more {
        c = (c << 6) | (at(*i + k) & 0x3f);
    }
    *i += more + 1;
    c
}

/// Where the bytes a decoding takes are.
#[derive(Clone, Copy)]
enum Src<'b> {
    /// In the output buffer, from this position, at or after where their
    /// own conversion ends.
    At(usize),
    /// In a buffer of their own.
    In(&'b [u8]),
}

/// Gives a byte of a decoding's input.
///
/// # Arguments
///
/// * `out` - The output buffer.
/// * `src` - Where the input is.
/// * `i`   - The byte's position in the input.
///
/// # Returns
///
/// The byte, or 0 past the end of the buffer.
fn src_byte(out: &[u8], src: Src<'_>, i: usize) -> u8 {
    match src {
        Src::At(a) => out.get(a + i).copied().unwrap_or(0),
        Src::In(b) => b.get(i).copied().unwrap_or(0),
    }
}

/// Converts a string in a character set to UTF-8, as C's
/// `xtce_pk_decode_text` does, reading its input where `src` says.
///
/// # Arguments
///
/// * `cs`    - The character set's number.
/// * `src`   - Where the string's bytes are.
/// * `n`     - How many bytes there are.
/// * `out`   - Filled in with the UTF-8, not NUL-terminated; its size is
///             the most it holds.
/// * `len`   - Set to the UTF-8's length in bytes (0 first, and as far as
///             it got if decoding fails).
/// * `field` - The string's name, for errors.
///
/// # Errors
///
/// `InvalidString` if the bytes are not a string in `cs` or the UTF-8
/// doesn't fit, and `TooLong` if UTF-8 or ASCII input doesn't fit.
fn decode(
    cs: i32,
    src: Src<'_>,
    n: usize,
    out: &mut [u8],
    len: &mut usize,
    field: &'static str,
) -> Result<()> {
    let bad = PacketError::InvalidString { field };
    let unit = code_unit(cs);
    let mut le = little(cs);
    let mut i = 0;
    *len = 0;
    if cs == UTF8 || cs == ASCII {
        let ok = {
            let b: &[u8] = match src {
                Src::At(a) => out.get(a..a + n).unwrap_or(&[]),
                Src::In(b) => b,
            };
            if cs == UTF8 {
                valid_utf8(b)
            } else {
                b.is_ascii()
            }
        };
        if !ok {
            return Err(bad);
        }
        if n > out.len() {
            return Err(too_long(field));
        }
        match src {
            Src::At(a) => out.copy_within(a..a + n, 0),
            Src::In(b) => out[..n].copy_from_slice(&b[..n]),
        }
        *len = n;
        return Ok(());
    }
    let b = |o: &[u8], k: usize| src_byte(o, src, k);
    let o: &[u8] = out;
    if !has_bom(cs) && !optional_bom(cs) {
        // No mark.
    } else if unit == 2 && n >= 2 && b(o, 0) == 0xfe && b(o, 1) == 0xff {
        i = 2;
        le = false;
    } else if unit == 2 && n >= 2 && b(o, 0) == 0xff && b(o, 1) == 0xfe {
        i = 2;
        le = true;
    } else if unit == 4
        && n >= 4
        && b(o, 0) == 0
        && b(o, 1) == 0
        && b(o, 2) == 0xfe
        && b(o, 3) == 0xff
    {
        i = 4;
        le = false;
    } else if unit == 4
        && n >= 4
        && b(o, 0) == 0xff
        && b(o, 1) == 0xfe
        && b(o, 2) == 0
        && b(o, 3) == 0
    {
        i = 4;
        le = true;
    } else if has_bom(cs) {
        // XTCE requires the mark.
        return Err(bad);
    }
    if (n - i) % unit != 0 {
        return Err(bad);
    }
    // A code unit of `k` bytes at `at`, in the string's byte order.
    let word = |o: &[u8], at: usize, k: usize| {
        (0..k).fold(0u32, |w, j| {
            let x = u32::from(b(o, at + j));
            if le {
                w | x << (8 * j)
            } else {
                w << 8 | x
            }
        })
    };
    while i < n {
        let mut c;
        if unit == 1 {
            c = u32::from(b(out, i));
            i += 1;
            if cs == WINDOWS1252 && (0x80..0xa0).contains(&c) {
                c = u32::from(WINDOWS_1252[c as usize - 0x80]);
                if c == 0 {
                    // Undefined: invalid.
                    c = 0xd800;
                }
            }
        } else if unit == 2 {
            c = word(out, i, 2);
            i += 2;
            if (0xd800..0xdc00).contains(&c) && i + 2 <= n {
                let d = word(out, i, 2);
                if (0xdc00..0xe000).contains(&d) {
                    c = 0x10000 + ((c - 0xd800) << 10) + (d - 0xdc00);
                    i += 2;
                }
            }
        } else {
            c = word(out, i, 4);
            i += 4;
        }
        if !put_utf8(c, out, len) {
            return Err(bad);
        }
    }
    Ok(())
}

/// Converts a string in a character set to UTF-8.  Unlike C's, the input
/// can't lie in the output: [`read_string`] converts in place.
///
/// # Arguments
///
/// * `cs`    - The string's character set's number.
/// * `b`     - The string's bytes.
/// * `out`   - Filled in with the UTF-8, not NUL-terminated; its size is
///             the most it holds.
/// * `len`   - Set to the UTF-8's length in bytes.
/// * `field` - The string's name, for errors.
///
/// # Errors
///
/// `InvalidString` if the bytes are not a string in `cs` or the UTF-8
/// doesn't fit, and `TooLong` if UTF-8 or ASCII input doesn't fit.
pub fn decode_text(
    cs: i32,
    b: &[u8],
    out: &mut [u8],
    len: &mut usize,
    field: &'static str,
) -> Result<()> {
    decode(cs, Src::In(b), b.len(), out, len, field)
}

/// Reads a string as UTF-8.  In a character set other than UTF-8 and
/// US-ASCII, the bytes read go at the end of `out`, and convert into its
/// start.
///
/// # Arguments
///
/// * `r`     - The reader, at the field.
/// * `spec`  - The string's layout.
/// * `field` - The string's name, for errors.
/// * `out`   - Filled in with the string and a terminating NUL that is
///             always written: its size less one is the most bytes of
///             content it holds, which must be at least the most UTF-8
///             bytes the most bytes the field holds can give.
/// * `len`   - Set to the content's length in bytes.
///
/// # Errors
///
/// As [`read_wire`]'s and [`decode_text`]'s; `TooLong` if `out` is
/// empty.
pub fn read_string(
    r: &mut BitReader<'_>,
    spec: &Spec,
    field: &'static str,
    out: &mut [u8],
    len: &mut usize,
) -> Result<()> {
    let cap = out.len().checked_sub(1).ok_or(too_long(field))?;
    let wire = spec.fixed_bits.unwrap_or(spec.max_bits) / 8;
    let cs = spec.charset;
    let at = if cs != UTF8 && cs != ASCII && wire < cap {
        cap - wire
    } else {
        0
    };
    let mut n = 0;
    read_wire(r, spec, field, &mut out[at..cap], &mut n)?;
    decode(cs, Src::At(at), n, &mut out[..cap], len, field)?;
    out[*len] = 0;
    Ok(())
}

/// Reads a string field encoded as binary: bytes that must be UTF-8.
///
/// # Arguments
///
/// * `r`     - The reader, at the field.
/// * `field` - The field's name, for errors.
/// * `out`   - Filled in with the bytes, NUL-terminated: its size less
///             one is how many bytes to read.
/// * `len`   - Set to how many bytes were read, even if they are not
///             UTF-8.
///
/// # Errors
///
/// `Truncated` if the packet ends first, `InvalidString` if the bytes
/// are not UTF-8, and `TooLong` if `out` is empty.
pub fn read_utf8(
    r: &mut BitReader<'_>,
    field: &'static str,
    out: &mut [u8],
    len: &mut usize,
) -> Result<()> {
    let n = out.len().checked_sub(1).ok_or(too_long(field))?;
    r.bytes_to(&mut out[..n], field)?;
    out[n] = 0;
    *len = n;
    if !valid_utf8(&out[..n]) {
        return Err(PacketError::InvalidString { field });
    }
    Ok(())
}

/// Writes a string field encoded as binary: bytes of UTF-8.
///
/// # Arguments
///
/// * `w`     - The writer, at the field.
/// * `s`     - The bytes.
/// * `field` - The field's name, for errors.
///
/// # Errors
///
/// `InvalidString` if `s` is not UTF-8, and `NoSpace` if the buffer
/// can't hold it.
pub fn write_utf8(
    w: &mut FlatWriter<'_>,
    s: &[u8],
    field: &'static str,
) -> Result<()> {
    if !valid_utf8(s) {
        return Err(PacketError::InvalidString { field });
    }
    w.bytes(s)
}

/// Encodes a code point in an 8-bit character set.
///
/// # Arguments
///
/// * `cs` - The character set's number: [`ASCII`], [`LATIN1`], or
///          another, taken as [`WINDOWS1252`].
/// * `c`  - The code point.
///
/// # Returns
///
/// Its byte, or -1 if `cs` can't hold it.
pub fn byte_of(cs: i32, c: u32) -> i32 {
    if c < 0x80 {
        return c as i32;
    }
    if cs == ASCII {
        return -1;
    }
    if cs == LATIN1 {
        return if c < 0x100 { c as i32 } else { -1 };
    }
    if (0xa0..0x100).contains(&c) {
        return c as i32;
    }
    WINDOWS_1252
        .iter()
        .position(|&w| w != 0 && u32::from(w) == c)
        .map_or(-1, |i| 0x80 + i as i32)
}

/// Encodes a code point in a character set other than UTF-8.
///
/// # Arguments
///
/// * `cs` - The character set's number.
/// * `c`  - The code point, a Unicode scalar value.
///
/// # Returns
///
/// Its bytes, and how many there are: 0 if `cs` can't hold `c`.
pub fn char_bytes(cs: i32, c: u32) -> ([u8; 4], usize) {
    let unit = code_unit(cs);
    let le = little(cs);
    let mut out = [0u8; 4];
    if unit == 1 {
        let b = byte_of(cs, c);
        if b < 0 {
            return (out, 0);
        }
        out[0] = b as u8;
        return (out, 1);
    }
    if unit == 4 || c < 0x10000 {
        for k in 0..unit {
            out[if le { k } else { unit - 1 - k }] = (c >> (8 * k)) as u8;
        }
        return (out, unit);
    }
    let c = c.wrapping_sub(0x10000);
    let hi = 0xd800u32.wrapping_add(c >> 10);
    let lo = 0xdc00 + (c & 0x3ff);
    let (h, l) = if le { (0, 2) } else { (1, 3) };
    out[h] = hi as u8;
    out[h ^ 1] = (hi >> 8) as u8;
    out[l] = lo as u8;
    out[l ^ 1] = (lo >> 8) as u8;
    (out, 4)
}

/// Converts a UTF-8 string to its bytes in a character set, giving each
/// to `put`, and measures them.  XTCE's UTF-16 and UTF-32, and Java's
/// UTF-16, start with a byte order mark.
///
/// # Arguments
///
/// * `cs`       - The character set's number.
/// * `s`        - The string, valid UTF-8.
/// * `term`     - The string's terminator, or `None`.
/// * `put`      - Given each byte, in order.
/// * `field`    - The string's name, for errors.
/// * `len`      - Set to how many bytes there are in `cs` (as far as it
///                got if it fails).
/// * `has_term` - Set to whether `term` occurs in them where a code unit
///                starts.
///
/// # Errors
///
/// `InvalidString` if `cs` can't hold a character of `s`, `BadSize` if
/// `term` is longer than [`MAX_TERMINATOR`], and what `put` gives.
pub fn wire_bytes(
    cs: i32,
    s: &[u8],
    term: Option<&[u8]>,
    mut put: impl FnMut(u8) -> Result<()>,
    field: &'static str,
    len: &mut usize,
    has_term: &mut bool,
) -> Result<()> {
    let unit = code_unit(cs);
    let mut window = [0u8; MAX_TERMINATOR];
    let mut bom = has_bom(cs) || cs == UTF16_JAVA;
    let mut i = 0;
    *len = 0;
    *has_term = false;
    if term.is_some_and(|t| t.len() > MAX_TERMINATOR) {
        return Err(PacketError::BadSize { field });
    }
    while bom || i < s.len() {
        let (bytes, count) = if bom {
            bom = false;
            char_bytes(cs, 0xfeff)
        } else if cs == UTF8 {
            i += 1;
            ([s[i - 1], 0, 0, 0], 1)
        } else {
            let got = char_bytes(cs, next_utf8(s, &mut i));
            if got.1 == 0 {
                return Err(PacketError::InvalidString { field });
            }
            got
        };
        for &x in &bytes[..count] {
            window.copy_within(1.., 0);
            window[MAX_TERMINATOR - 1] = x;
            *len += 1;
            if let Some(term) = term {
                let t = term.len();
                if *len >= t
                    && (*len - t) % unit == 0
                    && &window[MAX_TERMINATOR - t..] == term
                {
                    *has_term = true;
                }
            }
            put(x)?;
        }
    }
    Ok(())
}

/// Writes a string's bytes in its character set.
///
/// # Arguments
///
/// * `w`     - The writer.
/// * `spec`  - The string's layout.
/// * `s`     - The string, valid UTF-8 that the character set can hold.
/// * `field` - The string's name, for errors.
///
/// # Errors
///
/// `NoSpace` if the buffer can't hold them.
fn write_body(
    w: &mut FlatWriter<'_>,
    spec: &Spec,
    s: &[u8],
    field: &'static str,
) -> Result<()> {
    if spec.charset == UTF8 {
        return w.bytes(s);
    }
    let (mut len, mut has_term) = (0, false);
    wire_bytes(
        spec.charset,
        s,
        spec.terminator,
        |b| w.tag(8, u64::from(b)),
        field,
        &mut len,
        &mut has_term,
    )
}

/// Writes a string in its field's character set and layout: with its
/// terminator (unless a fixed-size field is full) and zero padding, or
/// after its size tag.
///
/// # Arguments
///
/// * `w`     - The writer, at the field.
/// * `spec`  - The string's layout.
/// * `s`     - The string, which must be UTF-8.
/// * `field` - The string's name, for errors.
///
/// # Errors
///
/// `InvalidString` if `s` is not UTF-8, the character set can't hold it
/// or it holds the terminator; `TooLong` if it doesn't fit in its field
/// or size tag (a fixed size with neither a terminator nor a size tag is
/// the whole field: a shorter string is followed by zeros, as Yamcs
/// writes it); `BadSize` for a terminator longer than
/// [`MAX_TERMINATOR`]; or `NoSpace` when the buffer can't hold it.
pub fn write_string(
    w: &mut FlatWriter<'_>,
    spec: &Spec,
    s: &[u8],
    field: &'static str,
) -> Result<()> {
    let tag = spec.size_tag_bits;
    let (mut len, mut has_term) = (0, false);
    if !valid_utf8(s) {
        return Err(PacketError::InvalidString { field });
    }
    wire_bytes(
        spec.charset,
        s,
        spec.terminator,
        |_| Ok(()),
        field,
        &mut len,
        &mut has_term,
    )?;
    match (spec.fixed_bits, spec.terminator) {
        (Some(bits), None) if tag == 0 => {
            // Neither a terminator nor a size tag: the string is the whole
            // field.
            if len > bits / 8 {
                return Err(too_long(field));
            }
            write_body(w, spec, s, field)?;
            w.zeros(bits - 8 * len)?;
        }
        (fixed, Some(term)) => {
            let room = fixed.unwrap_or(spec.max_bits) / 8;
            // A fixed-size string may fill its field; otherwise the
            // terminator follows it.
            let need = if fixed.is_some() && len == room {
                room
            } else {
                len + term.len()
            };
            if has_term {
                return Err(PacketError::InvalidString { field });
            }
            if need > room {
                return Err(too_long(field));
            }
            write_body(w, spec, s, field)?;
            if len < room {
                w.bytes(term)?;
            }
            if fixed.is_some() && need < room {
                w.zeros((room - need) * 8)?;
            }
        }
        (fixed, None) => {
            let room = fixed.unwrap_or(spec.max_bits);
            if len.wrapping_mul(8).wrapping_add(tag as usize) > room
                || len as u64 > mask(tag)
            {
                return Err(too_long(field));
            }
            w.tag(tag, len as u64)?;
            write_body(w, spec, s, field)?;
            if let Some(bits) = fixed {
                w.zeros(bits - tag as usize - len * 8)?;
            }
        }
    }
    Ok(())
}

/// Compares byte strings, shorter first on a common prefix.
///
/// # Arguments
///
/// * `a` - The first.
/// * `b` - The second.
///
/// # Returns
///
/// -1, 0 or 1 as `a` sorts before, with or after `b`.
pub fn bytes_cmp(a: &[u8], b: &[u8]) -> i32 {
    a.cmp(b) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Makes a spec with nothing but a character set and a size tag.
    ///
    /// # Arguments
    ///
    /// * `cs`       - The character set's number.
    /// * `tag`      - The size tag's size in bits.
    /// * `max_bits` - The most bits the field occupies.
    ///
    /// # Returns
    ///
    /// The spec.
    fn tagged(cs: i32, tag: u32, max_bits: usize) -> Spec<'static> {
        Spec {
            fixed_bits: None,
            max_bits,
            terminator: None,
            size_tag_bits: tag,
            charset: cs,
        }
    }

    /// Writes a string and reads it back.
    ///
    /// # Arguments
    ///
    /// * `spec` - The string's layout.
    /// * `s`    - The string.
    ///
    /// # Returns
    ///
    /// The bytes written, and the string read back.
    fn round_trip(spec: &Spec, s: &str) -> (Vec<u8>, Vec<u8>) {
        let mut buf = [0u8; 64];
        let mut w = FlatWriter::new(&mut buf);
        write_string(&mut w, spec, s.as_bytes(), "f").unwrap();
        let n = w.len;
        let wire = buf[..n].to_vec();
        let mut r = BitReader::new(&buf[..n]);
        let mut out = [0u8; 41];
        let mut len = 0;
        read_string(&mut r, spec, "f", &mut out, &mut len).unwrap();
        assert_eq!(out[len], 0);
        (wire, out[..len].to_vec())
    }

    #[test]
    fn charsets() {
        assert_eq!(code_unit(-1), 1);
        assert_eq!(code_unit(UTF16_JAVA), 2);
        assert_eq!(code_unit(99), 4);
        assert!(has_bom(UTF32_BOM_LE) && !has_bom(UTF32_JAVA));
        assert!(optional_bom(UTF32_JAVA));
        assert!(little(UTF16LE) && !little(UTF16));
    }

    #[test]
    fn utf8_helpers() {
        assert!(valid_utf8("héllo €".as_bytes()));
        assert!(!valid_utf8(&[0xc0, 0x80]));
        assert!(!valid_utf8(&[0xed, 0xa0, 0x80]));
        let mut out = [0u8; 4];
        let mut len = 0;
        assert!(put_utf8(0x20ac, &mut out, &mut len));
        assert_eq!(&out[..len], "€".as_bytes());
        assert!(!put_utf8(0x41, &mut out[..3], &mut len));
        assert!(!put_utf8(0xd800, &mut out, &mut 0));
        let s = "a€😀".as_bytes();
        let mut i = 0;
        assert_eq!(next_utf8(s, &mut i), 0x61);
        assert_eq!(next_utf8(s, &mut i), 0x20ac);
        assert_eq!(next_utf8(s, &mut i), 0x1f600);
        assert_eq!(i, s.len());
        assert_eq!(find_unit(b"a\0\0bc", b"\0\0", 2), 5);
        assert_eq!(find_unit(b"a\0\0\0c", b"\0\0", 2), 2);
        assert_eq!(bytes_cmp(b"ab", b"abc"), -1);
        assert_eq!(bytes_cmp(b"b", b"abc"), 1);
        assert_eq!(bytes_cmp(b"ab", b"ab"), 0);
    }

    #[test]
    fn eight_bit_sets() {
        assert_eq!(byte_of(ASCII, 0xe9), -1);
        assert_eq!(byte_of(LATIN1, 0xe9), 0xe9);
        assert_eq!(byte_of(WINDOWS1252, 0x20ac), 0x80);
        assert_eq!(byte_of(LATIN1, 0x20ac), -1);
        let mut out = [0u8; 8];
        let mut len = 0;
        decode_text(WINDOWS1252, &[0x80, 0x41], &mut out, &mut len, "f")
            .unwrap();
        assert_eq!(&out[..len], "€A".as_bytes());
        let e = decode_text(WINDOWS1252, &[0x81], &mut out, &mut len, "f");
        assert_eq!(e, Err(PacketError::InvalidString { field: "f" }));
        let e = decode_text(ASCII, &[0x81], &mut out, &mut len, "f");
        assert_eq!(e, Err(PacketError::InvalidString { field: "f" }));
        let e = decode_text(ASCII, b"abcdefghi", &mut out, &mut len, "f");
        assert_eq!(e, Err(PacketError::TooLong { field: "f" }));
        // UTF-8 that doesn't fit is invalid, not too long, in other sets.
        let e = decode_text(LATIN1, &[0xe9; 5], &mut out, &mut len, "f");
        assert_eq!(e, Err(PacketError::InvalidString { field: "f" }));
        assert_eq!(len, 8);
    }

    #[test]
    fn byte_order_marks() {
        let mut out = [0u8; 8];
        let mut len = 0;
        decode_text(UTF16, &[0xff, 0xfe, 0x41, 0], &mut out, &mut len, "f")
            .unwrap();
        assert_eq!(&out[..len], b"A");
        let e = decode_text(UTF16, &[0, 0x41], &mut out, &mut len, "f");
        assert_eq!(e, Err(PacketError::InvalidString { field: "f" }));
        decode_text(UTF16_JAVA, &[0, 0x41], &mut out, &mut len, "f").unwrap();
        assert_eq!(&out[..len], b"A");
        decode_text(
            UTF32_JAVA,
            &[0xff, 0xfe, 0, 0, 0x41, 0, 0, 0],
            &mut out,
            &mut len,
            "f",
        )
        .unwrap();
        assert_eq!(&out[..len], b"A");
        let (b, n) = char_bytes(UTF16LE, 0x1f600);
        assert_eq!(&b[..n], &[0x3d, 0xd8, 0x00, 0xde]);
        let (b, n) = char_bytes(UTF16, 0x1f600);
        assert_eq!(&b[..n], &[0xd8, 0x3d, 0xde, 0x00]);
        let mut wire = [0u8; 16];
        let (mut k, mut len, mut has) = (0, 0, false);
        wire_bytes(
            UTF16,
            b"A",
            Some(&[0, 0]),
            |b| {
                wire[k] = b;
                k += 1;
                Ok(())
            },
            "f",
            &mut len,
            &mut has,
        )
        .unwrap();
        assert_eq!(&wire[..k], &[0xfe, 0xff, 0, 0x41]);
        assert!(!has);
    }

    #[test]
    fn layouts() {
        let term = Spec {
            fixed_bits: None,
            max_bits: 128,
            terminator: Some(&[0]),
            size_tag_bits: 0,
            charset: UTF8,
        };
        let (wire, s) = round_trip(&term, "héllo");
        assert_eq!(wire, b"h\xc3\xa9llo\0");
        assert_eq!(s, "héllo".as_bytes());
        let fixed = term.sized(8);
        let (wire, s) = round_trip(&fixed, "abc");
        assert_eq!(wire, b"abc\0\0\0\0\0");
        assert_eq!(s, b"abc");
        let (wire, s) = round_trip(&fixed, "abcdefgh");
        assert_eq!(wire, b"abcdefgh");
        assert_eq!(s, b"abcdefgh");
        let (wire, s) = round_trip(&tagged(UTF16, 8, 128), "A€");
        assert_eq!(wire, &[6, 0xfe, 0xff, 0, 0x41, 0x20, 0xac]);
        assert_eq!(s, "A€".as_bytes());
        let wide = Spec {
            terminator: Some(&[0, 0]),
            ..tagged(UTF16LE, 0, 160)
        };
        let (wire, s) = round_trip(&wide, "A😀");
        assert_eq!(wire, &[0x41, 0, 0x3d, 0xd8, 0x00, 0xde, 0, 0]);
        assert_eq!(s, "A😀".as_bytes());
        let whole = Spec {
            fixed_bits: Some(32),
            max_bits: 32,
            ..tagged(LATIN1, 0, 0)
        };
        let (wire, s) = round_trip(&whole, "é");
        assert_eq!(wire, &[0xe9, 0, 0, 0]);
        assert_eq!(s, &[0xc3, 0xa9, 0, 0, 0]);
    }

    #[test]
    fn write_errors() {
        let mut buf = [0u8; 4];
        let mut w = FlatWriter::new(&mut buf);
        let term = Spec {
            terminator: Some(&[b'x']),
            ..tagged(UTF8, 0, 64)
        };
        let e = write_string(&mut w, &term, b"axb", "f");
        assert_eq!(e, Err(PacketError::InvalidString { field: "f" }));
        let e = write_string(&mut w, &term, b"\xff", "f");
        assert_eq!(e, Err(PacketError::InvalidString { field: "f" }));
        let e =
            write_string(&mut w, &tagged(ASCII, 8, 64), "é".as_bytes(), "f");
        assert_eq!(e, Err(PacketError::InvalidString { field: "f" }));
        let e = write_string(&mut w, &tagged(UTF8, 8, 64), b"abcdefgh", "f");
        assert_eq!(e, Err(PacketError::TooLong { field: "f" }));
        let e = write_string(&mut w, &tagged(UTF8, 8, 128), b"abcdefgh", "f");
        assert!(matches!(e, Err(PacketError::NoSpace { .. })));
        let mut w = FlatWriter::new(&mut buf);
        write_utf8(&mut w, b"ab", "f").unwrap();
        let e = write_utf8(&mut w, b"\xff", "f");
        assert_eq!(e, Err(PacketError::InvalidString { field: "f" }));
    }

    #[test]
    fn read_errors() {
        let data = [3u8, b'a', b'b'];
        let mut out = [0u8; 9];
        let mut len = 0;
        let e = read_string(
            &mut BitReader::new(&data),
            &tagged(UTF8, 8, 64),
            "f",
            &mut out,
            &mut len,
        );
        assert_eq!(e, Err(PacketError::Truncated { field: "f" }));
        let e = read_string(
            &mut BitReader::new(&data),
            &tagged(UTF8, 8, 16),
            "f",
            &mut out,
            &mut len,
        );
        assert_eq!(e, Err(PacketError::TooLong { field: "f" }));
        let e = read_string(
            &mut BitReader::new(&data),
            &tagged(UTF8, 8, 64),
            "f",
            &mut out[..3],
            &mut len,
        );
        assert_eq!(e, Err(PacketError::TooLong { field: "f" }));
        let term = Spec {
            terminator: Some(&[0]),
            ..tagged(UTF8, 0, 64)
        };
        let e = read_string(
            &mut BitReader::new(b"abc"),
            &term,
            "f",
            &mut out,
            &mut len,
        );
        assert_eq!(e, Err(PacketError::Truncated { field: "f" }));
        let mut n = 0;
        let e = read_wire(
            &mut BitReader::new(b"abc\0"),
            &term,
            "f",
            &mut out[..2],
            &mut n,
        );
        assert_eq!(e, Err(PacketError::TooLong { field: "f" }));
        let mut r = BitReader::new(b"ab\xff");
        read_utf8(&mut r, "f", &mut out[..3], &mut len).unwrap();
        assert_eq!(&out[..3], b"ab\0");
        let e = read_utf8(&mut r, "f", &mut out[..2], &mut len);
        assert_eq!(e, Err(PacketError::InvalidString { field: "f" }));
        assert_eq!(len, 1);
    }
}
