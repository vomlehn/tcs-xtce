//! Conversion of scalar values to and from their XML lexical forms.
//!
//! The formats are identical in the Rust, C++ and Python libraries so that
//! all three serialize a given document to the same bytes.

use crate::fixed::FixedString;
#[cfg(feature = "alloc")]
use alloc::{borrow::ToOwned, format, string::String};
use core::fmt::{self, Write as _};

#[cfg(feature = "alloc")]
/// A value that appears as attribute text or simple element content.
pub trait Value: Sized {
    /// Parses the XML lexical form.
    ///
    /// # Arguments
    ///
    /// * `s` - The attribute text or element content.
    ///
    /// # Returns
    ///
    /// The value.
    ///
    /// # Errors
    ///
    /// A message saying why `s` is not a valid one.
    fn parse_xml(s: &str) -> Result<Self, String>;
    /// Says whether [`Value::parse_xml`] read `s` as this value only by
    /// taking a finite number too large for the type as an infinity,
    /// which XML Schema 1.0 leaves open, so that a reader can refuse it.
    ///
    /// # Arguments
    ///
    /// * `s` - The text the value was read from.
    ///
    /// # Returns
    ///
    /// Whether it overflowed; never, for a type that isn't a float.
    fn overflowed(&self, s: &str) -> bool {
        let _ = s;
        false
    }
    /// Appends the canonical XML lexical form to `out`.
    ///
    /// # Arguments
    ///
    /// * `out` - The string the form is appended to.
    fn fmt_xml(&self, out: &mut String);
}

#[cfg(feature = "alloc")]
impl Value for String {
    fn parse_xml(s: &str) -> Result<Self, String> {
        Ok(s.to_owned())
    }

    fn fmt_xml(&self, out: &mut String) {
        out.push_str(self);
    }
}

#[cfg(feature = "alloc")]
impl Value for bool {
    fn parse_xml(s: &str) -> Result<Self, String> {
        match crate::numtext::xml_trim(s) {
            "true" | "1" => Ok(true),
            "false" | "0" => Ok(false),
            other => Err(format!(
                "{other:?} is not one of the values XML Schema allows for a \
                 boolean, which are \"true\", \"false\", \"1\" and \"0\"; \
                 use one of them"
            )),
        }
    }

    fn fmt_xml(&self, out: &mut String) {
        out.push_str(if *self { "true" } else { "false" });
    }
}

#[cfg(feature = "alloc")]
macro_rules! integer_value {
    ($($t:ty => $bits:expr, $signed:expr, $xs:expr);* $(;)?) => {$(
        impl Value for $t {
            fn parse_xml(s: &str) -> Result<Self, String> {
                integer_xml(s, $bits, $signed, $xs)
                    .and_then(|v| <$t>::try_from(v).map_err(|_| {
                        out_of_range(s, $xs)
                    }))
            }

            fn fmt_xml(&self, out: &mut String) {
                use core::fmt::Write;
                let _ = write!(out, "{self}");
            }
        }
    )*};
}

#[cfg(feature = "alloc")]
integer_value!(
    i32 => 32, true, "xs:int";
    i64 => 64, true, "xs:long or xs:integer";
    u16 => 16, false, "xs:unsignedShort";
);

#[cfg(feature = "alloc")]
/// Reads a value whose schema type is one of XML Schema 1.0's integers:
/// after the `collapse` facet's white space is dropped from its ends, an
/// optional `+` or `-` and decimal digits, and nothing else.
///
/// # Arguments
///
/// * `s`      - The value as written.
/// * `bits`   - The size of the type that holds it, in bits.
/// * `signed` - Whether that type is signed.
/// * `xs`     - The schema type's name, for messages.
///
/// # Returns
///
/// The integer.
///
/// # Errors
///
/// A message saying what was found and what is expected, if the value
/// isn't in that form or the type can't hold it.
fn integer_xml(
    s: &str,
    bits: u32,
    signed: bool,
    xs: &str,
) -> Result<i128, String> {
    let t = crate::numtext::xml_trim(s);
    crate::numtext::int_from_text(t.as_bytes(), bits, signed, "value").map_err(
        |e| match e {
            crate::packet::PacketError::OutOfRange { .. } => {
                out_of_range(s, xs)
            }
            _ => format!(
                "{s:?} is not an integer in XML Schema 1.0's form for \
                 {xs}: decimal digits with an optional + or - sign, and \
                 nothing else (no _, base prefix, decimal point or \
                 exponent); write it in that form"
            ),
        },
    )
}

#[cfg(feature = "alloc")]
/// Says that an integer is outside what its type holds.
///
/// # Arguments
///
/// * `s`  - The value as written.
/// * `xs` - The schema type's name.
///
/// # Returns
///
/// The message.
fn out_of_range(s: &str, xs: &str) -> String {
    format!(
        "{s:?} is outside the range of {xs} that this reader holds; give a \
         value within it"
    )
}

#[cfg(feature = "alloc")]
impl Value for f64 {
    fn parse_xml(s: &str) -> Result<Self, String> {
        crate::numtext::xs_double(s).ok_or_else(|| {
            format!(
                "{s:?} is not a number in {}; write it in that form",
                crate::numtext::DOUBLE_FORM
            )
        })
    }

    fn overflowed(&self, s: &str) -> bool {
        crate::numtext::double_overflowed(s, *self)
    }

    fn fmt_xml(&self, out: &mut String) {
        format_double(*self, out);
    }
}

#[cfg(feature = "alloc")]
/// Formats a double as the shortest round-trip string, in the style of
/// Python's `repr`: fixed notation for exponents in [-4, 16), otherwise
/// scientific notation with a signed, at least two digit exponent.
pub fn format_double(x: f64, out: &mut String) {
    // Writing to a String cannot fail.
    let _ = write_double(x, out);
}

/// [`format_double`] for any [`fmt::Write`]; it allocates nothing.
///
/// # Arguments
///
/// * `x`   - The value to format.
/// * `out` - Where the text is written.
///
/// # Returns
///
/// `Ok(())` once the text is written.
///
/// # Errors
///
/// Fails if `out` does.
pub fn write_double<W: fmt::Write + ?Sized>(
    x: f64,
    out: &mut W,
) -> fmt::Result {
    if x.is_nan() {
        return out.write_str("NaN");
    }
    if x.is_infinite() {
        return out.write_str(if x > 0.0 { "INF" } else { "-INF" });
    }
    // `{:e}` yields the shortest round-trip digit count, e.g. "-1.25e-7", but
    // when two candidates of that length are equally close it may pick
    // either.  Reformatting at that precision rounds the exact value half to
    // even, which is what Python's `repr` and C++'s `to_chars` produce.
    // Both fit easily in 32 bytes ("-1.7976931348623157e308" is the longest).
    let mut shortest = FixedString::<32>::new();
    write!(shortest, "{x:e}")?;
    let digits = shortest
        .split('e')
        .next()
        .unwrap_or("")
        .chars()
        .filter(char::is_ascii_digit)
        .count();
    let mut sci = FixedString::<32>::new();
    write!(sci, "{:.*e}", digits.saturating_sub(1), x)?;
    let (mantissa, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
    let exp: i32 = exp.parse().unwrap_or(0);
    let (neg, mantissa) = match mantissa.strip_prefix('-') {
        Some(m) => (true, m),
        None => (false, mantissa),
    };
    let mut digits = FixedString::<32>::new();
    for c in mantissa.chars().filter(|c| *c != '.') {
        digits.write_char(c)?;
    }
    let digits = digits.as_str();
    if neg {
        out.write_char('-')?;
    }
    if (-4..16).contains(&exp) {
        if exp < 0 {
            out.write_str("0.")?;
            for _ in 0..(-exp - 1) {
                out.write_char('0')?;
            }
            out.write_str(digits)?;
        } else {
            let point = exp as usize + 1;
            if digits.len() <= point {
                out.write_str(digits)?;
                for _ in digits.len()..point {
                    out.write_char('0')?;
                }
                out.write_str(".0")?;
            } else {
                out.write_str(&digits[..point])?;
                out.write_char('.')?;
                out.write_str(&digits[point..])?;
            }
        }
    } else {
        out.write_str(&digits[..1])?;
        if digits.len() > 1 {
            out.write_char('.')?;
            out.write_str(&digits[1..])?;
        }
        out.write_char('e')?;
        out.write_char(if exp < 0 { '-' } else { '+' })?;
        write!(out, "{:02}", exp.unsigned_abs())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fmt(x: f64) -> String {
        let mut s = String::new();
        format_double(x, &mut s);
        s
    }

    #[test]
    fn doubles_match_python_repr() {
        assert_eq!(fmt(1.0), "1.0");
        assert_eq!(fmt(1.5), "1.5");
        assert_eq!(fmt(-0.25), "-0.25");
        assert_eq!(fmt(0.0001), "0.0001");
        assert_eq!(fmt(0.00001), "1e-05");
        assert_eq!(fmt(1e16), "1e+16");
        assert_eq!(fmt(1234567890123456.0), "1234567890123456.0");
        assert_eq!(fmt(1.5e300), "1.5e+300");
        assert_eq!(fmt(100.0), "100.0");
        assert_eq!(fmt(f64::INFINITY), "INF");
        // Two shortest candidates are equally close; Python picks the even one.
        assert_eq!(fmt(-830.722_961_425_781_3), "-830.7229614257812");
        assert_eq!(fmt(5e-324), "5e-324");
        assert_eq!(fmt(-0.0), "-0.0");
    }

    #[test]
    fn rejects_non_xml_doubles() {
        assert!(f64::parse_xml("inf").is_err());
        assert_eq!(f64::parse_xml(" -INF ").unwrap(), f64::NEG_INFINITY);
        assert_eq!(f64::parse_xml("1E3").unwrap(), 1000.0);
    }

    /// A double attribute takes XML Schema 1.0's forms, with the space
    /// `collapse` drops around them, and refuses Python's, Rust's and XML
    /// Schema 1.1's others.
    #[test]
    fn doubles_take_only_xml_schema_1_0_forms() {
        for (text, x) in [
            ("1.5", 1.5),
            ("\t\r\n 1.5 ", 1.5),
            ("-.5", -0.5),
            ("+1.", 1.0),
            ("1e3", 1000.0),
            ("1.0E-2", 0.01),
            ("INF", f64::INFINITY),
            ("-INF", f64::NEG_INFINITY),
        ] {
            assert_eq!(f64::parse_xml(text), Ok(x), "{text:?}");
        }
        assert!(f64::parse_xml("NaN").unwrap().is_nan());
        for bad in [
            "1_000.5",
            "1e",
            "0x10",
            "inf",
            "Infinity",
            "+INF",
            "nan",
            "NAN",
            "1.5\u{a0}",
            "\u{2003}1.5",
            "",
            ".",
            "1.2.3",
            "0x1p3",
        ] {
            let e = f64::parse_xml(bad).unwrap_err();
            assert!(e.contains("XML Schema 1.0's form for a double"), "{e}");
        }
    }

    /// An integer attribute takes an optional sign and digits, and
    /// nothing else; before, `++5` and `+-5` passed, as one `+` was
    /// dropped before Rust's own reader, which takes a sign too.
    #[test]
    fn integers_take_only_xml_schema_forms() {
        assert_eq!(i32::parse_xml(" +5\n"), Ok(5));
        assert_eq!(i64::parse_xml("-9223372036854775808"), Ok(i64::MIN));
        assert_eq!(u16::parse_xml("-0"), Ok(0));
        assert_eq!(u16::parse_xml("65535"), Ok(65535));
        for bad in ["++5", "+-5", "1_000", "0x10", "1.0", "1e3", "5\u{a0}"] {
            let e = i32::parse_xml(bad).unwrap_err();
            assert!(e.contains("is not an integer"), "{bad:?}: {e}");
        }
        assert!(u16::parse_xml("65536").unwrap_err().contains("outside"));
        assert!(i32::parse_xml("2147483648")
            .unwrap_err()
            .contains("outside"));
    }

    /// A boolean that is none of XML Schema's four is refused, listing
    /// them.
    #[test]
    fn a_bad_boolean_lists_the_allowed() {
        assert_eq!(
            bool::parse_xml("yes").unwrap_err(),
            "\"yes\" is not one of the values XML Schema allows for a \
             boolean, which are \"true\", \"false\", \"1\" and \"0\"; use \
             one of them"
        );
    }
}
