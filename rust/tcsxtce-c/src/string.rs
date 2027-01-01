//! Strings: `xtce_pk_string_spec` and the string functions, on
//! [`tcsxtce::flat::string`].

use core::ffi::{c_int, c_uint};

use safer_ffi::prelude::*;
use tcsxtce::flat::string;
use tcsxtce::packet::{PacketError, Result, StringSpec, TagUnit};

use crate::error::{status, xtce_pk_error, Name, FIELD};
use crate::reader::xtce_pk_reader;
use crate::writer::xtce_pk_writer;

/// Layout of a string field, as C code lays it out; at most one of the
/// terminator and the size tag is used.  The terminator is found only
/// where a code unit starts.  A fixed size with neither (`size_tag_bits`
/// 0) is the string's own: all of its bytes, zeros too.
///
/// C sets `terminator` to NULL when `has_terminator` is false, so it is
/// read only when `has_terminator` is true, and the struct is never
/// copied whole.
#[derive_ReprC]
#[repr(C)]
pub struct xtce_pk_string_spec<'a> {
    /// Whether the field always occupies `fixed_bits`.
    pub has_fixed: bool,
    /// The bits the field always occupies, if `has_fixed`.
    pub fixed_bits: usize,
    /// Upper bound on the field's bits.
    pub max_bits: usize,
    /// Whether a terminator ends the string.
    pub has_terminator: bool,
    /// The terminator's bytes, and how many there are (C's `terminator`
    /// and `term_len`); NULL unless `has_terminator`.
    pub terminator: c_slice::Ref<'a, u8>,
    /// The size of the size tag in bits, or 0 for none.
    pub size_tag_bits: c_uint,
    /// The character set, `XTCE_PK_UTF8` and so on.
    pub charset: c_int,
    /// Whether a size tag of more than a byte, least significant bit
    /// first, has its 8-bit groups combined least significant first.
    pub tag_little: bool,
    /// What the size tag counts: `XTCE_PK_TAG_BYTES`, `XTCE_PK_TAG_BITS`
    /// or `XTCE_PK_TAG_CHARACTERS`.
    pub tag_unit: c_int,
    /// Whether a fixed size with neither a terminator nor a size tag must
    /// be filled: encoding refuses a shorter string.
    pub must_fill: bool,
    /// Whether a terminator always follows the string, even one that
    /// fills a fixed size or a size another value gives: decoding a field
    /// without one fails with `XTCE_PK_UNTERMINATED`.
    pub always_terminated: bool,
    /// Whether another value gives the field's size, as
    /// `xtce_pk_string_spec_sized` makes it: the bytes after its
    /// terminator are then bits no entry occupies, which decoding checks
    /// are zero when the reader is asked to (undefined 6).
    pub sized: bool,
}

impl<'a> xtce_pk_string_spec<'a> {
    /// Gives the string's terminator.
    ///
    /// # Returns
    ///
    /// The terminator, read only if there is one, or `None`.
    fn terminator(&self) -> Option<&'a [u8]> {
        self.has_terminator.then(|| self.terminator.as_slice())
    }

    /// Gives the Rust runtime's form of a string's layout.
    ///
    /// # Returns
    ///
    /// The layout.
    ///
    /// # Errors
    ///
    /// `InvalidString` if its charset is none of `XTCE_PK_UTF8` and the
    /// rest; `InvalidValue` if its tag unit is none of
    /// `XTCE_PK_TAG_BYTES` and the rest.
    fn spec(&self) -> Result<StringSpec<'a>> {
        Ok(StringSpec {
            fixed_bits: self.has_fixed.then_some(self.fixed_bits),
            max_bits: self.max_bits,
            terminator: self.terminator(),
            size_tag_bits: self.size_tag_bits,
            tag_little: self.tag_little,
            charset: string::charset(self.charset, FIELD)?,
            tag_unit: TagUnit::from_code(self.tag_unit)
                .ok_or(PacketError::InvalidValue { field: FIELD })?,
            must_fill: self.must_fill,
            always_terminated: self.always_terminated,
            sized: self.sized,
        })
    }
}

/// Gives the bytes in one code unit of a charset.
///
/// # Arguments
///
/// * `cs` - The charset, `XTCE_PK_UTF8` and so on.
///
/// # Returns
///
/// 1, 2 or 4, or 0 for a number that is no charset.
#[ffi_export]
pub fn xtce_pk_code_unit(cs: c_int) -> usize {
    string::code_unit(cs)
}

/// Tells whether a charset may start with a byte order mark, which then
/// gives its byte order, though it need not.
///
/// # Arguments
///
/// * `cs` - The charset.
///
/// # Returns
///
/// Whether it may.
#[ffi_export]
pub fn xtce_pk_optional_bom(cs: c_int) -> bool {
    string::optional_bom(cs)
}

/// Tells whether a charset must start with a byte order mark.
///
/// # Arguments
///
/// * `cs` - The charset.
///
/// # Returns
///
/// Whether it must.
#[ffi_export]
pub fn xtce_pk_has_bom(cs: c_int) -> bool {
    string::has_bom(cs)
}

/// Tells whether a charset is written little endian.
///
/// # Arguments
///
/// * `cs` - The charset.
///
/// # Returns
///
/// Whether it is.
#[ffi_export]
pub fn xtce_pk_little(cs: c_int) -> bool {
    string::little(cs)
}

/// Makes the spec of a string whose size another field gives.
///
/// # Arguments
///
/// * `spec`  - The string's spec.
/// * `bytes` - The string's size in bytes.
///
/// # Returns
///
/// `spec`, with the field exactly `bytes` bytes and `sized` set; its
/// terminator is an empty one, not NULL, if it has none.
#[ffi_export]
pub fn xtce_pk_string_spec_sized<'a>(
    spec: &'a xtce_pk_string_spec<'a>,
    bytes: usize,
) -> xtce_pk_string_spec<'a> {
    let bits = bytes.wrapping_mul(8);
    xtce_pk_string_spec {
        has_fixed: true,
        fixed_bits: bits,
        max_bits: bits,
        has_terminator: spec.has_terminator,
        terminator: spec.terminator().unwrap_or(&[]).into(),
        size_tag_bits: spec.size_tag_bits,
        charset: spec.charset,
        tag_little: spec.tag_little,
        tag_unit: spec.tag_unit,
        must_fill: spec.must_fill,
        always_terminated: spec.always_terminated,
        sized: true,
    }
}

/// Checks that bytes are well-formed UTF-8 (no overlongs, surrogates or
/// values beyond U+10FFFF), matching the Rust and Python decoders.
///
/// # Arguments
///
/// * `s` - The bytes.
///
/// # Returns
///
/// True when they are well-formed UTF-8.
#[ffi_export]
pub fn xtce_pk_valid_utf8(s: c_slice::Ref<'_, u8>) -> bool {
    string::valid_utf8(s.as_slice())
}

/// Counts the characters (Unicode code points) of a UTF-8 string.
///
/// # Arguments
///
/// * `s` - The string's bytes, well-formed UTF-8.
///
/// # Returns
///
/// How many characters it has: the bytes that start one.
#[ffi_export]
pub fn xtce_pk_utf8_chars(s: c_slice::Ref<'_, u8>) -> usize {
    s.as_slice().iter().filter(|b| (**b & 0xC0) != 0x80).count()
}

/// Tells whether every character of a UTF-8 string has a Unicode code
/// point in a range, as a SizeRangeInCharacters restricts a string type's
/// character set (contradictory 8).
///
/// # Arguments
///
/// * `s`  - The string's bytes.
/// * `lo` - The least code point allowed.
/// * `hi` - The most code point allowed.
///
/// # Returns
///
/// True when the bytes are well-formed UTF-8 and each character's code
/// point lies from `lo` to `hi`, both included.
#[ffi_export]
pub fn xtce_pk_utf8_in_range(
    s: c_slice::Ref<'_, u8>,
    lo: i64,
    hi: i64,
) -> bool {
    core::str::from_utf8(s.as_slice()).is_ok_and(|t| {
        t.chars()
            .all(|c| (lo..=hi).contains(&i64::from(u32::from(c))))
    })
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
/// The first position of the terminator in `b` that starts a code unit,
/// or the size of `b` if there is none.
#[ffi_export]
pub fn xtce_pk_find_unit(
    b: c_slice::Ref<'_, u8>,
    term: c_slice::Ref<'_, u8>,
    unit: usize,
) -> usize {
    string::find_unit(b.as_slice(), term.as_slice(), unit)
}

/// Reads the bytes of a string's content, before its terminator, as they
/// are in the packet.
///
/// # Arguments
///
/// * `r`    - The reader.
/// * `spec` - The string's layout.
/// * `f`    - The string, for the error.
/// * `b`    - Filled in with the content's bytes.
/// * `n`    - Filled in with how many bytes of content there are.
///
/// # Returns
///
/// 0; `XTCE_PK_TOO_LONG` if the content doesn't fit in `b` or its size
/// tag exceeds the field; `XTCE_PK_TRUNCATED` if the packet ends first;
/// or `XTCE_PK_BAD_SIZE` for a terminator of more than 16 bytes.
#[ffi_export]
pub fn xtce_pk_read_wire<'a, 's>(
    r: &'a mut xtce_pk_reader<'a>,
    spec: &'s xtce_pk_string_spec<'s>,
    f: Name,
    b: c_slice::Mut<'_, u8>,
    n: &mut usize,
) -> c_int {
    let b = b.as_slice();
    r.with(f, |x| string::read_wire(x, &spec.spec()?, FIELD, b, n))
        .err()
        .unwrap_or(0)
}

/// Appends a code point to a string as UTF-8.
///
/// # Arguments
///
/// * `c`   - The code point.
/// * `out` - The string's buffer.
/// * `len` - The string's length in bytes, increased by the bytes
///           appended.
///
/// # Returns
///
/// True, or false, appending nothing, if `c` is not a Unicode scalar
/// value or doesn't fit.
#[ffi_export]
pub fn xtce_pk_put_utf8(
    c: u32,
    out: c_slice::Mut<'_, u8>,
    len: &mut usize,
) -> bool {
    string::put_utf8(c, out.as_slice(), len)
}

/// Decodes one UTF-8 sequence.
///
/// # Arguments
///
/// * `s` - Valid UTF-8, to the end of the sequence at least.
/// * `i` - The position of the sequence in `s`, advanced past it.
///
/// # Returns
///
/// The sequence's code point.
#[ffi_export]
pub fn xtce_pk_next_utf8(s: c_slice::Ref<'_, u8>, i: &mut usize) -> u32 {
    string::next_utf8(s.as_slice(), i)
}

/// Converts a string in a charset to UTF-8.  Unlike the old C function,
/// the input must not overlap the output.
///
/// # Arguments
///
/// * `cs`  - The string's charset, `XTCE_PK_UTF8` and so on.
/// * `b`   - The string's bytes.
/// * `out` - Filled in with the UTF-8, not NUL-terminated.
/// * `len` - Filled in with the UTF-8's length in bytes.
/// * `f`   - The string, for the error.
/// * `err` - The error to fill in, or NULL.
///
/// # Returns
///
/// 0; `XTCE_PK_INVALID_STRING` if `cs` is no charset or the bytes are
/// not a string in it; or `XTCE_PK_TOO_LONG` if the UTF-8 doesn't fit.
#[ffi_export]
pub fn xtce_pk_decode_text(
    cs: c_int,
    b: c_slice::Ref<'_, u8>,
    out: c_slice::Mut<'_, u8>,
    len: &mut usize,
    f: Name,
    err: Option<&mut xtce_pk_error>,
) -> c_int {
    let got = string::decode_text(cs, b.as_slice(), out.as_slice(), len, FIELD);
    status(err, got, f)
}

/// Reads a string as UTF-8.
///
/// # Arguments
///
/// * `r`    - The reader.
/// * `spec` - The string's layout.
/// * `f`    - The string, for the error.
/// * `out`  - Filled in with the string and a terminating NUL that is
///            always written: its size less one is the most bytes of
///            content it holds, at least the most UTF-8 bytes the most
///            bytes the field holds can give.
/// * `len`  - Filled in with the content's length in bytes.
///
/// # Returns
///
/// 0, or an error from `xtce_pk_read_wire` or `xtce_pk_decode_text`.
#[ffi_export]
pub fn xtce_pk_read_string<'a, 's>(
    r: &'a mut xtce_pk_reader<'a>,
    spec: &'s xtce_pk_string_spec<'s>,
    f: Name,
    out: c_slice::Mut<'_, u8>,
    len: &mut usize,
) -> c_int {
    let out = out.as_slice();
    r.with(f, |x| {
        string::read_string(x, &spec.spec()?, FIELD, out, len)
    })
    .err()
    .unwrap_or(0)
}

/// Reads a string field encoded as binary: bytes that must be UTF-8.
///
/// # Arguments
///
/// * `r`   - The reader.
/// * `f`   - The field, for the error.
/// * `out` - Filled in with the bytes, NUL-terminated: its size less one
///           is how many bytes to read.
/// * `len` - Filled in with how many bytes were read.
///
/// # Returns
///
/// 0; `XTCE_PK_TRUNCATED` if the packet ends first; or
/// `XTCE_PK_INVALID_STRING` if the bytes are not UTF-8.
#[ffi_export]
pub fn xtce_pk_read_utf8<'a>(
    r: &'a mut xtce_pk_reader<'a>,
    f: Name,
    out: c_slice::Mut<'_, u8>,
    len: &mut usize,
) -> c_int {
    let out = out.as_slice();
    r.with(f, |x| string::read_utf8(x, FIELD, out, len))
        .err()
        .unwrap_or(0)
}

/// Writes a string field encoded as binary: bytes of UTF-8.
///
/// # Arguments
///
/// * `w` - The writer.
/// * `s` - The bytes.
/// * `f` - The field, for the error.
///
/// # Returns
///
/// 0; `XTCE_PK_INVALID_STRING` if `s` is not UTF-8; or
/// `XTCE_PK_NO_SPACE` when the buffer can't hold it.
#[ffi_export]
pub fn xtce_pk_write_utf8<'a>(
    w: &'a mut xtce_pk_writer<'a>,
    s: c_slice::Ref<'_, u8>,
    f: Name,
) -> c_int {
    w.with(f, |x| string::write_utf8(x, s.as_slice(), FIELD))
        .err()
        .unwrap_or(0)
}

/// Encodes a code point in an 8-bit charset.
///
/// # Arguments
///
/// * `cs` - The charset: `XTCE_PK_ASCII`, `XTCE_PK_LATIN1` or
///          `XTCE_PK_WINDOWS1252`.
/// * `c`  - The code point.
///
/// # Returns
///
/// Its byte, or -1 if `cs` can't hold it.
#[ffi_export]
pub fn xtce_pk_byte_of(cs: c_int, c: u32) -> c_int {
    string::byte_of(cs, c)
}

/// Encodes a code point in a charset other than UTF-8.
///
/// # Arguments
///
/// * `cs`  - The charset.
/// * `c`   - The code point, a Unicode scalar value.
/// * `out` - Filled in with its bytes, at most 4.
///
/// # Returns
///
/// How many bytes there are, or 0 if `cs` can't hold `c` or is no
/// charset.
#[ffi_export]
pub fn xtce_pk_char_bytes(
    cs: c_int,
    c: u32,
    out: c_slice::Mut<'_, u8>,
) -> usize {
    let (bytes, n) = string::char_bytes(cs, c);
    let out = out.as_slice();
    let k = n.min(out.len());
    out[..k].copy_from_slice(&bytes[..k]);
    n
}

/// Converts a UTF-8 string to its bytes in a charset, measuring them and
/// writing them if asked.
///
/// # Arguments
///
/// * `cs`       - The charset.
/// * `s`        - The string, valid UTF-8.
/// * `spec`     - The string's layout, for its terminator.
/// * `w`        - The writer that gets each byte, or NULL to only
///                measure; it records its own errors.
/// * `f`        - The string, for the error.
/// * `err`      - The error to fill in, or NULL.
/// * `len`      - Filled in with how many bytes there are in `cs`.
/// * `has_term` - Filled in with whether the terminator occurs in them
///                where a code unit starts.
///
/// # Returns
///
/// 0; `XTCE_PK_INVALID_STRING` if `cs` is no charset, `s` is not UTF-8
/// or `cs` can't hold a character of it; `XTCE_PK_BAD_SIZE` for a
/// terminator of more than 16 bytes; or `XTCE_PK_NO_SPACE` when the
/// buffer can't hold the bytes.
#[ffi_export]
#[allow(clippy::too_many_arguments)] // a C function's arguments, flat
pub fn xtce_pk_wire_bytes<'a, 's>(
    cs: c_int,
    s: c_slice::Ref<'_, u8>,
    spec: &'s xtce_pk_string_spec<'s>,
    w: Option<&'a mut xtce_pk_writer<'a>>,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    len: &mut usize,
    has_term: &mut bool,
) -> c_int {
    let term = spec.terminator();
    let s = s.as_slice();
    let Some(w) = w else {
        let got =
            string::wire_bytes(cs, s, term, |_| Ok(()), FIELD, len, has_term);
        return status(err, got, f);
    };
    // The writer's errors go in its own error, as C's xtce_pk_write_tag
    // records them; the rest go in `err`.
    let written = w.with(None, |x| {
        let put = |b| x.tag(8, u64::from(b));
        match string::wire_bytes(cs, s, term, put, FIELD, len, has_term) {
            Err(e @ PacketError::NoSpace { .. }) => Err(e),
            got => Ok(got),
        }
    });
    match written {
        Err(code) => code,
        Ok(got) => status(err, got, f),
    }
}

/// Writes a string in its field's charset and layout: with its terminator
/// (unless a fixed-size field is full) and zero padding, or after its
/// size tag.
///
/// # Arguments
///
/// * `w`    - The writer.
/// * `spec` - The string's layout.
/// * `s`    - The string, which must be UTF-8.
/// * `f`    - The string, for the error.
///
/// # Returns
///
/// 0; `XTCE_PK_INVALID_STRING` if `s` is not UTF-8, the charset can't
/// hold it or it holds the terminator; `XTCE_PK_TOO_LONG` if it doesn't
/// fit in its field or size tag (a fixed size with neither a terminator
/// nor a size tag is the whole field: a shorter string is followed by
/// zeros, as Yamcs writes it); `XTCE_PK_BAD_SIZE` for a terminator of
/// more than 16 bytes; or `XTCE_PK_NO_SPACE` when the buffer can't hold
/// it.
#[ffi_export]
pub fn xtce_pk_write_string<'a, 's>(
    w: &'a mut xtce_pk_writer<'a>,
    spec: &'s xtce_pk_string_spec<'s>,
    s: c_slice::Ref<'_, u8>,
    f: Name,
) -> c_int {
    let s = s.as_slice();
    w.with(f, |x| string::write_string(x, &spec.spec()?, s, FIELD))
        .err()
        .unwrap_or(0)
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
#[ffi_export]
pub fn xtce_pk_bytes_cmp(
    a: c_slice::Ref<'_, u8>,
    b: c_slice::Ref<'_, u8>,
) -> c_int {
    string::bytes_cmp(a.as_slice(), b.as_slice())
}
