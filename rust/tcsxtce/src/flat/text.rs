//! Text written into a buffer the caller owns, cut short where it doesn't
//! fit but counted whole, as C's `snprintf` counts it: the C interface's
//! `xtce_pk_text`, and its messages and descriptions.

use core::fmt::{self, Write};

use crate::fixed::FixedString;
use crate::packet::describe_bytes;

/// Text accumulated in a buffer of `buf.len()` bytes, NUL-terminated
/// whenever the buffer has room for anything; what doesn't fit is dropped
/// but counted in `len`.
#[derive(Debug)]
pub struct Text<'a> {
    /// The buffer.
    pub buf: &'a mut [u8],
    /// The whole text's length so far, which may be more than fits.
    pub len: usize,
}

impl<'a> Text<'a> {
    /// Makes an empty text in a buffer, which it NUL-terminates if the
    /// buffer has a byte.
    ///
    /// # Arguments
    ///
    /// * `buf` - The buffer.
    ///
    /// # Returns
    ///
    /// The text.
    pub fn new(buf: &'a mut [u8]) -> Self {
        if let Some(b) = buf.first_mut() {
            *b = 0;
        }
        Self { buf, len: 0 }
    }

    /// Appends bytes, keeping what fits before the NUL and counting all.
    ///
    /// # Arguments
    ///
    /// * `s` - The bytes.
    pub fn put(&mut self, s: &[u8]) {
        let cap = self.buf.len();
        if self.len + 1 < cap {
            let k = s.len().min(cap - 1 - self.len);
            self.buf[self.len..self.len + k].copy_from_slice(&s[..k]);
            self.buf[self.len + k] = 0;
        }
        self.len += s.len();
    }

    /// Appends a signed integer in decimal.
    ///
    /// # Arguments
    ///
    /// * `v` - The integer.
    pub fn int(&mut self, v: i64) {
        // Writing to a Text can't fail.
        let _ = write!(self, "{v}");
    }

    /// Appends an unsigned integer in decimal.
    ///
    /// # Arguments
    ///
    /// * `v` - The integer.
    pub fn uint(&mut self, v: u64) {
        let _ = write!(self, "{v}");
    }

    /// Appends the shortest round-trip form of a double in the style of
    /// Python's `repr`, as C's `xtce_pk_text_double` finds it: the fewest
    /// digits that, correctly rounded, read back as `x`; fixed notation
    /// for exponents in [-4, 16), otherwise scientific notation with a
    /// signed, at least two digit exponent; NaN, INF and -INF otherwise.
    ///
    /// # Arguments
    ///
    /// * `x` - The value.
    pub fn double(&mut self, x: f64) {
        if x.is_nan() {
            return self.put(b"NaN");
        }
        if x.is_infinite() {
            return self.put(if x > 0.0 { b"INF" } else { b"-INF" });
        }
        // At most 17 digits, a sign, a point and an exponent.
        let mut sci = FixedString::<48>::new();
        for prec in 0..17 {
            sci.clear();
            let _ = write!(sci, "{x:.prec$e}");
            if sci.parse::<f64>() == Ok(x) {
                break;
            }
        }
        let (mantissa, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
        let exp: i32 = exp.parse().unwrap_or(0);
        let mantissa = match mantissa.strip_prefix('-') {
            Some(m) => {
                self.put(b"-");
                m
            }
            None => mantissa,
        };
        let mut digits = [0u8; 24];
        let mut nd = 0;
        for &c in mantissa.as_bytes().iter().filter(|&&c| c != b'.') {
            if nd < digits.len() {
                digits[nd] = c;
                nd += 1;
            }
        }
        let digits = &digits[..nd];
        if (-4..16).contains(&exp) {
            if exp < 0 {
                self.put(b"0.");
                for _ in 0..(-exp - 1) {
                    self.put(b"0");
                }
                self.put(digits);
            } else {
                let point = exp as usize + 1;
                if nd <= point {
                    self.put(digits);
                    for _ in nd..point {
                        self.put(b"0");
                    }
                    self.put(b".0");
                } else {
                    self.put(&digits[..point]);
                    self.put(b".");
                    self.put(&digits[point..]);
                }
            }
        } else {
            self.put(&digits[..1]);
            if nd > 1 {
                self.put(b".");
                self.put(&digits[1..]);
            }
            let sign = if exp < 0 { '-' } else { '+' };
            let _ = write!(self, "e{sign}{:02}", exp.unsigned_abs());
        }
    }

    /// Appends a string in double quotes, with `"` and `\` escaped by a
    /// backslash and control characters as `\xHH`; other bytes, valid
    /// UTF-8 or not, as they are.
    ///
    /// # Arguments
    ///
    /// * `s` - The string's bytes.
    pub fn quoted(&mut self, s: &[u8]) {
        self.put(b"\"");
        for &c in s {
            match c {
                b'"' => self.put(b"\\\""),
                b'\\' => self.put(b"\\\\"),
                c if c < 0x20 || c == 0x7f => {
                    let _ = write!(self, "\\x{c:02x}");
                }
                c => self.put(&[c]),
            }
        }
        self.put(b"\"");
    }

    /// Appends bytes as "0x" followed by lower-case hex digits.
    ///
    /// # Arguments
    ///
    /// * `b` - The bytes.
    pub fn hex(&mut self, b: &[u8]) {
        let _ = describe_bytes(b, self);
    }
}

/// Writes an alarm's name: its pattern with each `[]` holding the next of
/// its indices, as [`crate::packet::write_alarm_name`] does; a pattern
/// that isn't UTF-8 is written as it is.
///
/// # Arguments
///
/// * `t`       - Where the text goes.
/// * `pattern` - The name with `[]` where each index goes.
/// * `index`   - The indices.
pub fn alarm_name(t: &mut Text, pattern: &[u8], index: &[u32]) {
    match core::str::from_utf8(pattern) {
        Ok(p) => {
            let _ = crate::packet::write_alarm_name(t, p, index);
        }
        Err(_) => t.put(pattern),
    }
}

/// Writes `name=level` for each alarm, `none` for a value that is absent,
/// separated by ", ", as every runtime writes them.
///
/// # Arguments
///
/// * `t`      - Where the text goes.
/// * `alarms` - Each alarm's pattern, indices and level, as
///              [`super::algorithm::alarm_name`] takes it.
pub fn describe_alarms<'x>(
    t: &mut Text,
    alarms: impl IntoIterator<Item = (&'x [u8], &'x [u32], i32)>,
) {
    for (i, (pattern, index, level)) in alarms.into_iter().enumerate() {
        if i > 0 {
            t.put(b", ");
        }
        alarm_name(t, pattern, index);
        t.put(b"=");
        t.put(super::algorithm::alarm_name(level).to_bytes());
    }
}

/// Writes `field=valid`, `field=invalid` or `field=none` for each field
/// with a ValidityCondition, separated by ", ", as every runtime writes
/// them.
///
/// # Arguments
///
/// * `t`     - Where the text goes.
/// * `items` - Each field's name and whether its condition holds, `None`
///             if that can't be told.
pub fn describe_validity<'x>(
    t: &mut Text,
    items: impl IntoIterator<Item = (&'x [u8], Option<bool>)>,
) {
    for (i, (field, valid)) in items.into_iter().enumerate() {
        if i > 0 {
            t.put(b", ");
        }
        t.put(field);
        t.put(b"=");
        t.put(crate::packet::validity_name(valid).as_bytes());
    }
}

/// Writes `name=value` for each output of the MathAlgorithms, `none` for
/// one that is absent, separated by ", ", as every runtime writes them.
///
/// # Arguments
///
/// * `t`       - Where the text goes.
/// * `outputs` - Each output's name and value, or `None` if it is absent.
pub fn describe_outputs<'x>(
    t: &mut Text,
    outputs: impl IntoIterator<Item = (&'x [u8], Option<f64>)>,
) {
    for (i, (name, value)) in outputs.into_iter().enumerate() {
        if i > 0 {
            t.put(b", ");
        }
        t.put(name);
        t.put(b"=");
        match value {
            Some(v) => t.double(v),
            None => t.put(b"none"),
        }
    }
}

impl fmt::Write for Text<'_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.put(s.as_bytes());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Gives what a function writes into a text.
    ///
    /// # Arguments
    ///
    /// * `f` - The function.
    ///
    /// # Returns
    ///
    /// The text.
    fn text(f: impl FnOnce(&mut Text)) -> String {
        let mut buf = [0u8; 128];
        let mut t = Text::new(&mut buf);
        f(&mut t);
        let n = t.len;
        String::from_utf8(buf[..n].to_vec()).unwrap()
    }

    #[test]
    fn doubles() {
        let cases = [
            (0.0, "0.0"),
            (-0.0, "-0.0"),
            (1.5, "1.5"),
            (0.1, "0.1"),
            (100.0, "100.0"),
            (1e16, "1e+16"),
            (1e15, "1000000000000000.0"),
            (1.25e-7, "1.25e-07"),
            (0.0001, "0.0001"),
            (-1.7976931348623157e308, "-1.7976931348623157e+308"),
            (5e-324, "5e-324"),
            (f64::NAN, "NaN"),
            (f64::NEG_INFINITY, "-INF"),
            (f64::from_bits(3), "1.5e-323"),
        ];
        for (x, want) in cases {
            assert_eq!(text(|t| t.double(x)), want);
        }
    }

    #[test]
    fn same_as_write_double() {
        // A cheap generator, for values of every magnitude.
        let mut s = 0x9e3779b97f4a7c15u64;
        for _ in 0..20000 {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            let x = f64::from_bits(s);
            let mut want = String::new();
            crate::value::write_double(x, &mut want).unwrap();
            assert_eq!(text(|t| t.double(x)), want, "{x:e}");
        }
    }

    #[test]
    fn strings_and_bytes() {
        assert_eq!(
            text(|t| t.quoted(b"a\"b\\c\n\x7f\xc3\xa9")),
            "\"a\\\"b\\\\c\\x0a\\x7fé\""
        );
        assert_eq!(text(|t| t.hex(&[0, 0xab])), "0xab".replace("0x", "0x00"));
        assert_eq!(text(|t| t.int(-12)), "-12");
        assert_eq!(text(|t| t.uint(u64::MAX)), "18446744073709551615");
        assert_eq!(
            text(|t| describe_alarms(
                t,
                [(&b"a"[..], &[][..], 2), (b"g[][]", &[2, 5], -1)]
            )),
            "a=warning, g[2][5]=none"
        );
        assert_eq!(
            text(|t| describe_outputs(
                t,
                [(&b"x"[..], Some(2.0)), (b"y", None)]
            )),
            "x=2.0, y=none"
        );
    }

    #[test]
    fn cut_short() {
        let mut buf = [0xffu8; 4];
        let mut t = Text::new(&mut buf);
        t.quoted(b"abcdef");
        assert_eq!(t.len, 8);
        assert_eq!(&buf, b"\"ab\0");
        let mut t = Text::new(&mut []);
        t.double(1.5);
        assert_eq!(t.len, 3);
    }
}
