//! A packet written as hexadecimal text: two hexadecimal digits for each
//! octet, the first octet first, upper or lower case, with nothing
//! between them and nothing around them, as tests and tools write a
//! packet. Anything else is refused, saying what was found and where: an
//! odd number of digits, a space, a separator, a `0x` prefix, a sign or
//! any other character.
//!
//! This is apart from the hexBinary of an XTCE document's values, which
//! the parser reads with the rules of XML Schema's hexBinary.
//!
//! [`packet_from_hex_into`] allocates nothing: it writes into the
//! caller's buffer. [`packet_from_hex`], with the `alloc` feature, gives
//! a vector of its own.

use core::fmt;

/// Why a packet's hexadecimal text was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum HexError {
    /// The text is empty, which no packet is.
    Empty,
    /// A character that isn't a hexadecimal digit.
    NotHex {
        /// Its place in the text, in bytes from 0.
        at: usize,
        /// The character.
        found: char,
    },
    /// An odd number of digits: the last octet has only one.
    Odd {
        /// How many digits there are.
        digits: usize,
    },
    /// The caller's buffer is too small for the packet.
    TooLong {
        /// How many octets the packet has.
        need: usize,
        /// How many the buffer holds.
        room: usize,
    },
}

impl fmt::Display for HexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const FORM: &str = "a packet is written as two hexadecimal digits \
            for each octet, such as 01c0ff, with no 0x prefix and nothing \
            between or around the octets";
        match self {
            HexError::Empty => write!(f, "the packet is empty; {FORM}"),
            HexError::NotHex { at, found } => {
                let what = match found {
                    ' ' | '\t' | '\n' | '\r' => "white space",
                    'x' | 'X' => "an x, as of a 0x prefix,",
                    ':' | '-' | ',' | '_' | '.' => "a separator",
                    '+' => "a sign",
                    _ => "a character",
                };
                write!(
                    f,
                    "found {what} {found:?} at character {} of the packet, \
                     where a hexadecimal digit (0-9, a-f or A-F) belongs; \
                     {FORM}",
                    at + 1
                )
            }
            HexError::Odd { digits } => write!(
                f,
                "the packet has an odd number of hexadecimal digits, \
                 {digits}, so its last octet has only one; {FORM}"
            ),
            HexError::TooLong { need, room } => write!(
                f,
                "the packet has {need} octets, more than the {room} its \
                 buffer holds"
            ),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for HexError {}

/// Gives the value of a hexadecimal digit.
///
/// # Arguments
///
/// * `c` - The character, as a byte.
///
/// # Returns
///
/// Its value, or `None` if it isn't one of 0-9, a-f and A-F.
fn digit(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

/// Checks a packet's hexadecimal text, finding the first thing wrong with
/// it.
///
/// # Arguments
///
/// * `text` - The text.
///
/// # Returns
///
/// How many octets it holds.
///
/// # Errors
///
/// As [`packet_from_hex_into`]'s, but for `TooLong`.
fn check(text: &str) -> Result<usize, HexError> {
    if text.is_empty() {
        return Err(HexError::Empty);
    }
    if let Some((at, found)) = text
        .char_indices()
        .find(|(_, c)| !c.is_ascii() || digit(*c as u8).is_none())
    {
        return Err(HexError::NotHex { at, found });
    }
    // Every character is an ASCII digit, a byte each.
    if text.len() % 2 == 1 {
        return Err(HexError::Odd { digits: text.len() });
    }
    Ok(text.len() / 2)
}

/// Reads a packet written as hexadecimal text into a buffer, allocating
/// nothing.
///
/// # Arguments
///
/// * `text` - The text: two hexadecimal digits for each octet, upper or
///            lower case, and nothing else.
/// * `buf`  - Where the octets go.
///
/// # Returns
///
/// The octets, the start of `buf`.
///
/// # Errors
///
/// `Empty` for no text; `NotHex` for the first character that isn't a
/// hexadecimal digit, such as a space, a separator or the `x` of a `0x`
/// prefix; `Odd` for an odd number of digits; `TooLong` if `buf` is too
/// small. Nothing is written into `buf` unless the text is good.
pub fn packet_from_hex_into<'b>(
    text: &str,
    buf: &'b mut [u8],
) -> Result<&'b [u8], HexError> {
    let n = check(text)?;
    if n > buf.len() {
        return Err(HexError::TooLong {
            need: n,
            room: buf.len(),
        });
    }
    let b = text.as_bytes();
    for (i, o) in buf[..n].iter_mut().enumerate() {
        // check found every character a digit.
        let hi = digit(b[2 * i]).unwrap_or(0);
        let lo = digit(b[2 * i + 1]).unwrap_or(0);
        *o = (hi << 4) | lo;
    }
    Ok(&buf[..n])
}

/// Reads a packet written as hexadecimal text, as
/// [`packet_from_hex_into`] does, into a vector of its own.
///
/// # Arguments
///
/// * `text` - The text.
///
/// # Returns
///
/// The octets.
///
/// # Errors
///
/// As [`packet_from_hex_into`]'s, but never `TooLong`.
#[cfg(feature = "alloc")]
pub fn packet_from_hex(text: &str) -> Result<alloc::vec::Vec<u8>, HexError> {
    let mut out = alloc::vec![0; check(text)?];
    packet_from_hex_into(text, &mut out)?;
    Ok(out)
}

#[cfg(all(test, feature = "alloc"))]
mod tests {
    use super::*;

    #[test]
    fn reads_pairs_of_either_case() {
        assert_eq!(packet_from_hex("01c0ff"), Ok(vec![0x01, 0xc0, 0xff]));
        assert_eq!(packet_from_hex("01C0Ff"), Ok(vec![0x01, 0xc0, 0xff]));
        let mut buf = [0u8; 4];
        assert_eq!(packet_from_hex_into("a5", &mut buf), Ok(&[0xa5][..]));
    }

    #[test]
    fn refuses_anything_else_saying_where() {
        assert_eq!(packet_from_hex(""), Err(HexError::Empty));
        assert_eq!(packet_from_hex("0"), Err(HexError::Odd { digits: 1 }));
        assert_eq!(packet_from_hex("abc"), Err(HexError::Odd { digits: 3 }));
        for (text, at, found) in [
            ("01 c0", 2, ' '),
            (" 01", 0, ' '),
            ("01\n", 2, '\n'),
            ("0x01", 1, 'x'),
            ("01:02", 2, ':'),
            ("01-02", 2, '-'),
            ("+f", 0, '+'),
            ("-1", 0, '-'),
            ("0g", 1, 'g'),
            ("123O", 3, 'O'),
            ("0é", 1, 'é'),
        ] {
            assert_eq!(
                packet_from_hex(text),
                Err(HexError::NotHex { at, found }),
                "{text:?}"
            );
        }
    }

    #[test]
    fn a_small_buffer_is_refused_untouched() {
        let mut buf = [7u8; 1];
        assert_eq!(
            packet_from_hex_into("0102", &mut buf),
            Err(HexError::TooLong { need: 2, room: 1 })
        );
        assert_eq!(buf, [7]);
        assert_eq!(
            packet_from_hex_into("01 2", &mut buf).map(|_| ()),
            Err(HexError::NotHex { at: 2, found: ' ' })
        );
        assert_eq!(buf, [7]);
    }

    #[test]
    fn messages_say_what_and_where() {
        let e = packet_from_hex("01 02").unwrap_err().to_string();
        assert!(e.contains("white space ' ' at character 3"), "{e}");
        let e = packet_from_hex("0x01").unwrap_err().to_string();
        assert!(e.contains("0x prefix"), "{e}");
        let e = packet_from_hex("012").unwrap_err().to_string();
        assert!(e.contains("odd number"), "{e}");
    }
}
