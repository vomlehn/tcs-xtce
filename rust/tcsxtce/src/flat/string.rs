//! Strings as the C interface's string functions give them: on
//! [`crate::packet`]'s string functions, with C's conventions.  C names a
//! character set by a number, `XTCE_PK_UTF8` and so on, gives its
//! buffers, which these fill without allocating, and ends a string read
//! with a NUL.

use super::FlatWriter;
use crate::packet::{
    self, BitReader, Charset, PacketError, Result, StringSpec,
};

/// Looks up a character set by its number.
///
/// # Arguments
///
/// * `cs`    - The character set's number.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The character set.
///
/// # Errors
///
/// `InvalidString` for a number that is no character set.
pub fn charset(cs: i32, field: &'static str) -> Result<Charset> {
    Charset::from_code(cs).ok_or(PacketError::InvalidString { field })
}

/// Gives the bytes in one code unit of a character set.
///
/// # Arguments
///
/// * `cs` - The character set's number.
///
/// # Returns
///
/// 1, 2 or 4, or 0 for a number that is no character set.
pub fn code_unit(cs: i32) -> usize {
    Charset::from_code(cs).map_or(0, Charset::unit)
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
    Charset::from_code(cs).is_some_and(Charset::optional_bom)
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
    Charset::from_code(cs).is_some_and(Charset::has_bom)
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
    Charset::from_code(cs).is_some_and(Charset::little)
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

/// Gives bytes as a string, if they are UTF-8.
///
/// # Arguments
///
/// * `s`     - The bytes.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The string.
///
/// # Errors
///
/// `InvalidString` if they are not UTF-8.
fn utf8<'s>(s: &'s [u8], field: &'static str) -> Result<&'s str> {
    core::str::from_utf8(s).map_err(|_| PacketError::InvalidString { field })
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
    packet::find_unit(b, term, unit).unwrap_or(b.len())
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
/// * `n`     - Set to how many bytes of content there are, as far as it
///             got if reading fails.
///
/// # Errors
///
/// As [`packet::read_wire_to`]'s.
pub fn read_wire(
    r: &mut BitReader<'_>,
    spec: &StringSpec,
    field: &'static str,
    b: &mut [u8],
    n: &mut usize,
) -> Result<()> {
    packet::read_wire_to(r, spec, b, n, field)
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

/// Converts a string in a character set to UTF-8.
///
/// # Arguments
///
/// * `cs`    - The character set's number.
/// * `b`     - The string's bytes.
/// * `out`   - Filled in with the UTF-8, not NUL-terminated; its size is
///             the most it holds.
/// * `len`   - Set to the UTF-8's length in bytes, 0 if it fails.
/// * `field` - The string's name, for errors.
///
/// # Errors
///
/// `InvalidString` if `cs` is no character set or the bytes are not a
/// string in it, and `TooLong` if the UTF-8 doesn't fit.
pub fn decode_text(
    cs: i32,
    b: &[u8],
    out: &mut [u8],
    len: &mut usize,
    field: &'static str,
) -> Result<()> {
    *len = 0;
    *len = packet::decode_to(charset(cs, field)?, b, out, field)?;
    Ok(())
}

/// Reads a string as UTF-8, followed by a NUL.
///
/// # Arguments
///
/// * `r`     - The reader, at the field.
/// * `spec`  - The string's layout.
/// * `field` - The string's name, for errors.
/// * `out`   - Filled in with the string and a terminating NUL: its size
///             less one is the most bytes of content it holds, which must
///             be at least the most UTF-8 bytes the most bytes the field
///             holds can give.
/// * `len`   - Set to the content's length in bytes.
///
/// # Errors
///
/// As [`packet::read_string_to`]'s; `TooLong` if `out` is empty.
pub fn read_string(
    r: &mut BitReader<'_>,
    spec: &StringSpec,
    field: &'static str,
    out: &mut [u8],
    len: &mut usize,
) -> Result<()> {
    let too_long = PacketError::TooLong { field };
    let cap = out.len().checked_sub(1).ok_or(too_long)?;
    *len = packet::read_string_to(r, spec, &mut out[..cap], field)?;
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
    let n = out
        .len()
        .checked_sub(1)
        .ok_or(PacketError::TooLong { field })?;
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
/// * `cs` - The character set's number: US-ASCII, ISO-8859-1 or
///          Windows-1252.
/// * `c`  - The code point.
///
/// # Returns
///
/// Its byte, or -1 if `cs` can't hold it or is not one of those.
pub fn byte_of(cs: i32, c: u32) -> i32 {
    Charset::from_code(cs)
        .zip(char::from_u32(c))
        .and_then(|(cs, c)| packet::byte_of(cs, c))
        .map_or(-1, i32::from)
}

/// Encodes a code point in a character set.
///
/// # Arguments
///
/// * `cs` - The character set's number.
/// * `c`  - The code point.
///
/// # Returns
///
/// Its bytes, and how many there are: 0 if `cs` can't hold `c`, `c` is
/// not a Unicode scalar value or `cs` is no character set.
pub fn char_bytes(cs: i32, c: u32) -> ([u8; 4], usize) {
    Charset::from_code(cs)
        .zip(char::from_u32(c))
        .and_then(|(cs, c)| packet::char_bytes(cs, c))
        .unwrap_or(([0; 4], 0))
}

/// Converts a UTF-8 string to its bytes in a character set, giving each
/// to `put`, and measures them, as [`packet::wire_bytes`] does.
///
/// # Arguments
///
/// * `cs`       - The character set's number.
/// * `s`        - The string, which must be UTF-8.
/// * `term`     - The string's terminator, or `None`.
/// * `put`      - Given each byte, in order.
/// * `field`    - The string's name, for errors.
/// * `len`      - Set to how many bytes there are in `cs`, as far as it
///                got if it fails.
/// * `has_term` - Set to whether `term` occurs in them where a code unit
///                starts.
///
/// # Errors
///
/// `InvalidString` if `cs` is no character set, `s` is not UTF-8 or `cs`
/// can't hold a character of it; `BadSize` if `term` is longer than
/// [`packet::MAX_TERMINATOR`]; and what `put` gives.
pub fn wire_bytes(
    cs: i32,
    s: &[u8],
    term: Option<&[u8]>,
    mut put: impl FnMut(u8) -> Result<()>,
    field: &'static str,
    len: &mut usize,
    has_term: &mut bool,
) -> Result<()> {
    *len = 0;
    *has_term = false;
    let (cs, s) = (charset(cs, field)?, utf8(s, field)?);
    let counted = |b| {
        *len += 1;
        put(b)
    };
    (_, *has_term) = packet::wire_bytes(cs, s, term, counted, field)?;
    Ok(())
}

/// Writes a string in its field's character set and layout, as
/// [`packet::write_string`] does.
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
/// `InvalidString` if `s` is not UTF-8, and as
/// [`packet::write_string`]'s.
pub fn write_string(
    w: &mut FlatWriter<'_>,
    spec: &StringSpec,
    s: &[u8],
    field: &'static str,
) -> Result<()> {
    packet::write_string(w, spec, utf8(s, field)?, field)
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

    /// The C interface's numbers of the character sets the tests use.
    mod cs {
        /// US-ASCII.
        pub const ASCII: i32 = 1;
        /// ISO-8859-1.
        pub const LATIN1: i32 = 2;
        /// Windows-1252.
        pub const WINDOWS1252: i32 = 3;
        /// UTF-16, with a byte order mark.
        pub const UTF16: i32 = 4;
        /// UTF-16LE.
        pub const UTF16LE: i32 = 6;
        /// Java's UTF-16.
        pub const UTF16_JAVA: i32 = 8;
        /// UTF-32, with a byte order mark, written little endian.
        pub const UTF32_BOM_LE: i32 = 12;
        /// Java's UTF-32.
        pub const UTF32_JAVA: i32 = 13;
    }

    /// Makes a spec with nothing but a character set and a size tag.
    ///
    /// # Arguments
    ///
    /// * `cs`       - The character set.
    /// * `tag`      - The size tag's size in bits.
    /// * `max_bits` - The most bits the field occupies.
    ///
    /// # Returns
    ///
    /// The spec.
    fn tagged(cs: Charset, tag: u32, max_bits: usize) -> StringSpec<'static> {
        StringSpec {
            fixed_bits: None,
            max_bits,
            terminator: None,
            size_tag_bits: tag,
            tag_little: false,
            tag_unit: crate::packet::TagUnit::Bytes,
            must_fill: false,
            always_terminated: false,
            sized: false,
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
    fn round_trip(spec: &StringSpec, s: &str) -> (Vec<u8>, Vec<u8>) {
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
        assert_eq!(code_unit(-1), 0);
        assert_eq!(code_unit(cs::UTF16_JAVA), 2);
        assert_eq!(code_unit(cs::UTF32_JAVA), 4);
        assert_eq!(code_unit(99), 0);
        assert_eq!(byte_of(99, 0x41), -1);
        assert!(has_bom(cs::UTF32_BOM_LE) && !has_bom(cs::UTF32_JAVA));
        assert!(optional_bom(cs::UTF32_JAVA));
        assert!(little(cs::UTF16LE) && !little(cs::UTF16));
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
        assert_eq!(byte_of(cs::ASCII, 0xe9), -1);
        assert_eq!(byte_of(cs::LATIN1, 0xe9), 0xe9);
        assert_eq!(byte_of(cs::WINDOWS1252, 0x20ac), 0x80);
        assert_eq!(byte_of(cs::LATIN1, 0x20ac), -1);
        let mut out = [0u8; 8];
        let mut len = 0;
        decode_text(cs::WINDOWS1252, &[0x80, 0x41], &mut out, &mut len, "f")
            .unwrap();
        assert_eq!(&out[..len], "€A".as_bytes());
        let e = decode_text(cs::WINDOWS1252, &[0x81], &mut out, &mut len, "f");
        assert_eq!(e, Err(PacketError::InvalidString { field: "f" }));
        let e = decode_text(cs::ASCII, &[0x81], &mut out, &mut len, "f");
        assert_eq!(e, Err(PacketError::InvalidString { field: "f" }));
        let e = decode_text(cs::ASCII, b"abcdefghi", &mut out, &mut len, "f");
        assert_eq!(e, Err(PacketError::TooLong { field: "f" }));
        let e = decode_text(cs::LATIN1, &[0xe9; 5], &mut out, &mut len, "f");
        assert_eq!(e, Err(PacketError::TooLong { field: "f" }));
        let e = decode_text(99, b"a", &mut out, &mut len, "f");
        assert_eq!(e, Err(PacketError::InvalidString { field: "f" }));
    }

    #[test]
    fn byte_order_marks() {
        let mut out = [0u8; 8];
        let mut len = 0;
        decode_text(cs::UTF16, &[0xff, 0xfe, 0x41, 0], &mut out, &mut len, "f")
            .unwrap();
        assert_eq!(&out[..len], b"A");
        let e = decode_text(cs::UTF16, &[0, 0x41], &mut out, &mut len, "f");
        assert_eq!(e, Err(PacketError::InvalidString { field: "f" }));
        decode_text(cs::UTF16_JAVA, &[0, 0x41], &mut out, &mut len, "f")
            .unwrap();
        assert_eq!(&out[..len], b"A");
        decode_text(
            cs::UTF32_JAVA,
            &[0xff, 0xfe, 0, 0, 0x41, 0, 0, 0],
            &mut out,
            &mut len,
            "f",
        )
        .unwrap();
        assert_eq!(&out[..len], b"A");
        let (b, n) = char_bytes(cs::UTF16LE, 0x1f600);
        assert_eq!(&b[..n], &[0x3d, 0xd8, 0x00, 0xde]);
        let (b, n) = char_bytes(cs::UTF16, 0x1f600);
        assert_eq!(&b[..n], &[0xd8, 0x3d, 0xde, 0x00]);
        let mut wire = [0u8; 16];
        let (mut k, mut len, mut has) = (0, 0, false);
        wire_bytes(
            cs::UTF16,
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
        let term = StringSpec {
            fixed_bits: None,
            max_bits: 128,
            terminator: Some(&[0]),
            size_tag_bits: 0,
            tag_little: false,
            tag_unit: crate::packet::TagUnit::Bytes,
            must_fill: false,
            always_terminated: false,
            sized: false,
            charset: Charset::Utf8,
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
        let (wire, s) = round_trip(&tagged(Charset::Utf16, 8, 128), "A€");
        assert_eq!(wire, &[6, 0xfe, 0xff, 0, 0x41, 0x20, 0xac]);
        assert_eq!(s, "A€".as_bytes());
        let wide = StringSpec {
            terminator: Some(&[0, 0]),
            ..tagged(Charset::Utf16Le, 0, 160)
        };
        let (wire, s) = round_trip(&wide, "A😀");
        assert_eq!(wire, &[0x41, 0, 0x3d, 0xd8, 0x00, 0xde, 0, 0]);
        assert_eq!(s, "A😀".as_bytes());
        let whole = StringSpec {
            fixed_bits: Some(32),
            max_bits: 32,
            ..tagged(Charset::Latin1, 0, 0)
        };
        let (wire, s) = round_trip(&whole, "é");
        assert_eq!(wire, &[0xe9, 0, 0, 0]);
        assert_eq!(s, &[0xc3, 0xa9, 0, 0, 0]);
    }

    #[test]
    fn write_errors() {
        let mut buf = [0u8; 4];
        let mut w = FlatWriter::new(&mut buf);
        let term = StringSpec {
            terminator: Some(b"x"),
            ..tagged(Charset::Utf8, 0, 64)
        };
        let e = write_string(&mut w, &term, b"axb", "f");
        assert_eq!(e, Err(PacketError::InvalidString { field: "f" }));
        let e = write_string(&mut w, &term, b"\xff", "f");
        assert_eq!(e, Err(PacketError::InvalidString { field: "f" }));
        let e = write_string(
            &mut w,
            &tagged(Charset::Ascii, 8, 64),
            "é".as_bytes(),
            "f",
        );
        assert_eq!(e, Err(PacketError::InvalidString { field: "f" }));
        let e = write_string(
            &mut w,
            &tagged(Charset::Utf8, 8, 64),
            b"abcdefgh",
            "f",
        );
        assert_eq!(e, Err(PacketError::TooLong { field: "f" }));
        let e = write_string(
            &mut w,
            &tagged(Charset::Utf8, 8, 128),
            b"abcdefgh",
            "f",
        );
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
            &tagged(Charset::Utf8, 8, 64),
            "f",
            &mut out,
            &mut len,
        );
        assert_eq!(e, Err(PacketError::Truncated { field: "f" }));
        let e = read_string(
            &mut BitReader::new(&data),
            &tagged(Charset::Utf8, 8, 16),
            "f",
            &mut out,
            &mut len,
        );
        assert_eq!(e, Err(PacketError::TooLong { field: "f" }));
        let e = read_string(
            &mut BitReader::new(b"\x03abc"),
            &tagged(Charset::Utf8, 8, 64),
            "f",
            &mut out[..3],
            &mut len,
        );
        assert_eq!(e, Err(PacketError::TooLong { field: "f" }));
        let term = StringSpec {
            terminator: Some(&[0]),
            ..tagged(Charset::Utf8, 0, 64)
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
