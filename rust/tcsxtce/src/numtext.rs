//! Numbers held as text, as `--resolve-open number-text:decimal-text` reads an
//! integer or float type with a StringDataEncoding (undefined 19): the
//! text is in the lexical form of XML Schema 1.0's `xs:integer` or
//! `xs:double`, all of it, with no space around it, and is written in
//! that type's canonical form.
//!
//! Nothing here allocates: text is read from a slice and written into a
//! buffer of [`NUMBER_TEXT_MAX`] bytes.

use core::fmt::Write;

use crate::packet::{PacketError, Result};

/// Room for the canonical text of a number: an integer of 128 bits takes
/// at most 40 bytes, and a double 24, such as
/// `-2.2250738585072014E-308`.
pub const NUMBER_TEXT_MAX: usize = 48;

/// Reads an integer written in the lexical form of `xs:integer`: an
/// optional `+` or `-`, then one or more decimal digits, and nothing else.
///
/// # Arguments
///
/// * `text`   - The text.
/// * `bits`   - The integer type's size in bits, 1 to 64.
/// * `signed` - Whether the type is signed.
/// * `field`  - The field's name, for errors.
///
/// # Returns
///
/// The integer.
///
/// # Errors
///
/// `InvalidValue` if the text isn't of that form, and `OutOfRange` if
/// the type can't hold its value.
pub fn int_from_text(
    text: &[u8],
    bits: u32,
    signed: bool,
    field: &'static str,
) -> Result<i128> {
    let (neg, digits) = match text.first() {
        Some(b'-') => (true, &text[1..]),
        Some(b'+') => (false, &text[1..]),
        _ => (false, text),
    };
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return Err(PacketError::InvalidValue { field });
    }
    let range = PacketError::OutOfRange { field };
    let mut v: u128 = 0;
    for d in digits {
        v = v
            .checked_mul(10)
            .and_then(|x| x.checked_add(u128::from(d - b'0')))
            .ok_or(range.clone())?;
    }
    // At most 2^64 in magnitude passes the bounds below.
    let mag = i128::try_from(v).map_err(|_| range.clone())?;
    let x = if neg { -mag } else { mag };
    in_range(x, bits, signed, field)
}

/// Checks that an integer type holds a value.
///
/// # Arguments
///
/// * `x`      - The value.
/// * `bits`   - The type's size in bits, 1 to 64.
/// * `signed` - Whether the type is signed.
/// * `field`  - The field's name, for errors.
///
/// # Returns
///
/// The value.
///
/// # Errors
///
/// `OutOfRange` if the type can't hold it.
fn in_range(
    x: i128,
    bits: u32,
    signed: bool,
    field: &'static str,
) -> Result<i128> {
    let bits = bits.clamp(1, 64);
    let (lo, hi): (i128, i128) = if signed {
        (-(1i128 << (bits - 1)), (1i128 << (bits - 1)) - 1)
    } else {
        (0, (1i128 << bits) - 1)
    };
    if x < lo || x > hi {
        return Err(PacketError::OutOfRange { field });
    }
    Ok(x)
}

/// Writes an integer in the canonical form of `xs:integer`: a `-` if it
/// is negative, then its decimal digits, with no leading zeros.
///
/// # Arguments
///
/// * `v`      - The integer.
/// * `bits`   - The integer type's size in bits, 1 to 64.
/// * `signed` - Whether the type is signed.
/// * `field`  - The field's name, for errors.
/// * `buf`    - Where the text goes.
///
/// # Returns
///
/// The text, in `buf`.
///
/// # Errors
///
/// `OutOfRange` if the type can't hold the integer.
pub fn int_to_text<'b>(
    v: i128,
    bits: u32,
    signed: bool,
    field: &'static str,
    buf: &'b mut [u8; NUMBER_TEXT_MAX],
) -> Result<&'b str> {
    in_range(v, bits, signed, field)?;
    let mut out = Out { buf, len: 0 };
    // An i128 has at most 40 characters, which the buffer holds.
    let _ = write!(out, "{v}");
    let len = out.len;
    Ok(core::str::from_utf8(&buf[..len]).unwrap_or(""))
}

/// Says whether text is in the lexical form of XML Schema 1.0's
/// `xs:double`: `INF`, `-INF` or `NaN`, or a decimal mantissa, an
/// optional `+` or `-` then digits with at most one `.` and at least one
/// digit, followed by an optional exponent, `E` or `e`, an optional `+`
/// or `-`, and one or more digits.
///
/// # Arguments
///
/// * `text` - The text.
///
/// # Returns
///
/// Whether it is.
fn is_double(text: &[u8]) -> bool {
    let mut i = 0;
    if matches!(text.first(), Some(b'+' | b'-')) {
        i = 1;
    }
    let (mut digits, mut point) = (0, false);
    while let Some(&c) = text.get(i) {
        match c {
            b'0'..=b'9' => digits += 1,
            b'.' if !point => point = true,
            _ => break,
        }
        i += 1;
    }
    if digits == 0 {
        return false;
    }
    if i == text.len() {
        return true;
    }
    if !matches!(text[i], b'E' | b'e') {
        return false;
    }
    i += 1;
    if matches!(text.get(i), Some(b'+' | b'-')) {
        i += 1;
    }
    i < text.len() && text[i..].iter().all(u8::is_ascii_digit)
}

/// Reads a number written in the lexical form of XML Schema 1.0's
/// `xs:double`, rounded to the nearest double.
///
/// # Arguments
///
/// * `text`  - The text.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The number.
///
/// # Errors
///
/// `InvalidValue` if the text isn't of that form, and `OutOfRange` if it
/// is a finite number too large for a double, which `INF` stands for
/// only when written so.
pub fn float_from_text(text: &[u8], field: &'static str) -> Result<f64> {
    let x = double_lexical(text).ok_or(PacketError::InvalidValue { field })?;
    if x.is_infinite() && !matches!(text, b"INF" | b"-INF") {
        return Err(PacketError::OutOfRange { field });
    }
    Ok(x)
}

/// What [`double_lexical`] takes, in words, for messages that refuse a
/// number: XML Schema 1.0's lexical form of `xs:double`.
pub const DOUBLE_FORM: &str = "XML Schema 1.0's form for a double: decimal \
     digits with an optional + or - sign, at most one decimal point and an \
     optional exponent (E or e, an optional sign and digits), such as \
     -1.5E3, or one of INF, -INF and NaN, spelled so";

/// Reads a number written in the lexical form of XML Schema 1.0's
/// `xs:double`, all of the text and nothing else: no space, `_`, base
/// prefix, or other spelling of infinity or NaN. `+INF` is XML Schema
/// 1.1's, not 1.0's, and is refused. A finite number too large for a
/// double reads as an infinity of its sign.
///
/// # Arguments
///
/// * `text` - The text.
///
/// # Returns
///
/// The number, rounded to the nearest double, or `None` if the text isn't
/// in that form.
pub fn double_lexical(text: &[u8]) -> Option<f64> {
    match text {
        b"INF" => return Some(f64::INFINITY),
        b"-INF" => return Some(f64::NEG_INFINITY),
        b"NaN" => return Some(f64::NAN),
        _ => {}
    }
    if !is_double(text) {
        return None;
    }
    // Only ASCII passed, which core reads with the same meaning.
    core::str::from_utf8(text).ok()?.parse().ok()
}

/// Drops the white space XML Schema's `collapse` facet drops from the
/// ends of a value: spaces, tabs, carriage returns and line feeds, and no
/// other character Unicode calls space.
///
/// # Arguments
///
/// * `s` - The value as written.
///
/// # Returns
///
/// The value without them.
pub fn xml_trim(s: &str) -> &str {
    s.trim_matches([' ', '\t', '\r', '\n'])
}

/// Reads a value whose schema type is `xs:double`: [`double_lexical`]
/// after [`xml_trim`], as the type's `whiteSpace` facet, `collapse`, says.
///
/// # Arguments
///
/// * `s` - The value as written.
///
/// # Returns
///
/// The number, or `None` if the value isn't one in that form.
pub fn xs_double(s: &str) -> Option<f64> {
    double_lexical(xml_trim(s).as_bytes())
}

/// Says whether a value read as an `xs:double` is a finite number too
/// large for a double, which [`double_lexical`] reads as an infinity of
/// its sign: XML Schema 1.0 doesn't say what such a number is.
///
/// # Arguments
///
/// * `s` - The value as written.
/// * `x` - What it was read as.
///
/// # Returns
///
/// Whether `x` is an infinity that `s` doesn't spell as `INF` or `-INF`.
pub fn double_overflowed(s: &str, x: f64) -> bool {
    x.is_infinite() && !matches!(xml_trim(s), "INF" | "-INF")
}

/// The largest finite double, in words, for messages that refuse a
/// number beyond it.
pub const DOUBLE_MAX_TEXT: &str = "the largest 64-bit float (about 1.8E308)";

/// Writes a number in the canonical form of XML Schema 1.0's
/// `xs:double`: `INF`, `-INF` or `NaN`; `0.0E0` for zero (`-0.0E0` for
/// negative zero); else a `-` if negative, one non-zero digit, a `.`,
/// at least one digit, `E` and the exponent, with no `+` and no leading
/// zeros. The digits are the fewest that read back as the same double.
///
/// # Arguments
///
/// * `x`   - The number.
/// * `buf` - Where the text goes.
///
/// # Returns
///
/// The text, in `buf`.
pub fn float_to_text(x: f64, buf: &mut [u8; NUMBER_TEXT_MAX]) -> &str {
    let mut out = Out { buf, len: 0 };
    // At most 26 characters, which the buffer holds.
    let _ = if x.is_nan() {
        out.write_str("NaN")
    } else if x.is_infinite() {
        out.write_str(if x > 0.0 { "INF" } else { "-INF" })
    } else if x == 0.0 {
        out.write_str(if x.is_sign_negative() {
            "-0.0E0"
        } else {
            "0.0E0"
        })
    } else {
        write!(out, "{x:E}")
    };
    let mut len = out.len;
    // Rust writes `1E2` for 100: the canonical form has `1.0E2`.
    if let Some(e) = buf[..len].iter().position(|&c| c == b'E') {
        if !buf[..e].contains(&b'.') {
            buf.copy_within(e..len, e + 2);
            buf[e] = b'.';
            buf[e + 1] = b'0';
            len += 2;
        }
    }
    core::str::from_utf8(&buf[..len]).unwrap_or("")
}

/// A writer of text into a buffer, dropping what doesn't fit.
struct Out<'a> {
    /// The buffer.
    buf: &'a mut [u8; NUMBER_TEXT_MAX],
    /// The bytes written so far.
    len: usize,
}

impl Write for Out<'_> {
    /// Appends text, as much of it as fits.
    ///
    /// # Arguments
    ///
    /// * `s` - The text.
    ///
    /// # Returns
    ///
    /// Ok, always.
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let n = s.len().min(self.buf.len() - self.len);
        self.buf[self.len..self.len + n].copy_from_slice(&s.as_bytes()[..n]);
        self.len += n;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integers_read_only_their_lexical_form() {
        let f = "f";
        assert_eq!(int_from_text(b"42", 8, false, f), Ok(42));
        assert_eq!(int_from_text(b"+007", 8, false, f), Ok(7));
        assert_eq!(int_from_text(b"-128", 8, true, f), Ok(-128));
        assert_eq!(int_from_text(b"-0", 8, false, f), Ok(0));
        let max = b"18446744073709551615";
        assert_eq!(int_from_text(max, 64, false, f), Ok(u64::MAX as i128));
        for bad in [&b""[..], b"-", b"+", b" 1", b"1 ", b"1.0", b"123O", b"0x1"]
        {
            assert_eq!(
                int_from_text(bad, 8, true, f),
                Err(PacketError::InvalidValue { field: f }),
                "{bad:?}"
            );
        }
        for big in [
            &b"128"[..],
            b"-129",
            b"99999999999999999999999999999999999999999",
        ] {
            assert_eq!(
                int_from_text(big, 8, true, f),
                Err(PacketError::OutOfRange { field: f }),
                "{big:?}"
            );
        }
        assert_eq!(
            int_from_text(b"-1", 8, false, f),
            Err(PacketError::OutOfRange { field: f })
        );
    }

    #[test]
    fn integers_write_their_canonical_form() {
        let mut b = [0u8; NUMBER_TEXT_MAX];
        let f = "f";
        assert_eq!(int_to_text(0, 8, false, f, &mut b), Ok("0"));
        assert_eq!(int_to_text(-42, 8, true, f, &mut b), Ok("-42"));
        let min = i64::MIN.into();
        assert_eq!(
            int_to_text(min, 64, true, f, &mut b),
            Ok("-9223372036854775808")
        );
        for (v, bits, signed) in
            [(256, 8, false), (-1, 8, false), (128, 8, true)]
        {
            assert_eq!(
                int_to_text(v, bits, signed, f, &mut b),
                Err(PacketError::OutOfRange { field: f }),
                "{v} {bits} {signed}"
            );
        }
    }

    #[test]
    fn doubles_read_only_their_lexical_form() {
        let f = "f";
        for (text, x) in [
            (&b"1.5"[..], 1.5),
            (b"-.5", -0.5),
            (b"+1.", 1.0),
            (b"1e3", 1000.0),
            (b"1.0E-2", 0.01),
            (b"0012", 12.0),
            (b"INF", f64::INFINITY),
            (b"-INF", f64::NEG_INFINITY),
        ] {
            assert_eq!(float_from_text(text, f), Ok(x), "{text:?}");
        }
        assert!(float_from_text(b"NaN", f).unwrap().is_nan());
        for bad in [
            &b""[..],
            b".",
            b"+",
            b"1e",
            b"1e+",
            b"e5",
            b" 1",
            b"1 ",
            b"1.2.3",
            b"inf",
            b"+INF",
            b"nan",
            b"Infinity",
            b"0x1p3",
            b"1_000",
        ] {
            assert_eq!(
                float_from_text(bad, f),
                Err(PacketError::InvalidValue { field: f }),
                "{bad:?}"
            );
        }
        assert_eq!(
            float_from_text(b"1E400", f),
            Err(PacketError::OutOfRange { field: f })
        );
    }

    #[test]
    fn doubles_write_their_canonical_form() {
        let mut b = [0u8; NUMBER_TEXT_MAX];
        for (x, text) in [
            (0.0, "0.0E0"),
            (-0.0, "-0.0E0"),
            (1.0, "1.0E0"),
            (100.0, "1.0E2"),
            (-1.5, "-1.5E0"),
            (0.1, "1.0E-1"),
            (1234.5, "1.2345E3"),
            (f64::INFINITY, "INF"),
            (f64::NEG_INFINITY, "-INF"),
            (f64::NAN, "NaN"),
            (f64::MIN_POSITIVE, "2.2250738585072014E-308"),
            (-f64::MAX, "-1.7976931348623157E308"),
        ] {
            assert_eq!(float_to_text(x, &mut b), text, "{x}");
        }
    }
}
