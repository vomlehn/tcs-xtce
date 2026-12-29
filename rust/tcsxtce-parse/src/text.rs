//! Strings in the character sets XTCE names, as the parser checks the
//! fixed strings a document gives.

use crate::model::{Encoding, StringEnc, VType};

/// Gives the bytes in one code unit of an XTCE string encoding.
///
/// # Arguments
///
/// * `charset` - The encoding, such as `UTF-16LE`.
///
/// # Returns
///
/// 2 for UTF-16, 4 for UTF-32, and 1 otherwise.
pub fn code_unit(charset: &str) -> usize {
    if charset.contains("16") {
        2
    } else if charset.contains("32") {
        4
    } else {
        1
    }
}

/// The characters Windows-1252 puts at 0x80 to 0x9F, `None` where it has
/// none.
const CP1252_HIGH: [Option<char>; 32] = [
    Some('\u{20AC}'),
    None,
    Some('\u{201A}'),
    Some('\u{0192}'),
    Some('\u{201E}'),
    Some('\u{2026}'),
    Some('\u{2020}'),
    Some('\u{2021}'),
    Some('\u{02C6}'),
    Some('\u{2030}'),
    Some('\u{0160}'),
    Some('\u{2039}'),
    Some('\u{0152}'),
    None,
    Some('\u{017D}'),
    None,
    None,
    Some('\u{2018}'),
    Some('\u{2019}'),
    Some('\u{201C}'),
    Some('\u{201D}'),
    Some('\u{2022}'),
    Some('\u{2013}'),
    Some('\u{2014}'),
    Some('\u{02DC}'),
    Some('\u{2122}'),
    Some('\u{0161}'),
    Some('\u{203A}'),
    Some('\u{0153}'),
    None,
    Some('\u{017E}'),
    Some('\u{0178}'),
];

/// Turns code units of an XTCE character set into the characters they
/// encode.
///
/// # Arguments
///
/// * `units`   - The code units, each of [`code_unit`] bytes.
/// * `charset` - The character set, as [`encode_text`] takes it.
///
/// # Returns
///
/// The characters, or `None` if the units aren't text in the set, such as
/// half a UTF-8 sequence or a byte US-ASCII doesn't have.
pub fn decode_units(units: &[u32], charset: &str) -> Option<String> {
    match code_unit(charset) {
        2 => {
            let u16s: Vec<u16> = units
                .iter()
                .map(|u| u16::try_from(*u).ok())
                .collect::<Option<_>>()?;
            char::decode_utf16(u16s).collect::<Result<String, _>>().ok()
        }
        4 => units.iter().map(|u| char::from_u32(*u)).collect(),
        _ => {
            let bytes: Vec<u8> = units
                .iter()
                .map(|u| u8::try_from(*u).ok())
                .collect::<Option<_>>()?;
            match charset {
                "UTF-8" => String::from_utf8(bytes).ok(),
                "US-ASCII" => bytes
                    .iter()
                    .map(|b| b.is_ascii().then_some(*b as char))
                    .collect(),
                "ISO-8859-1" => {
                    Some(bytes.iter().map(|b| *b as char).collect())
                }
                "Windows-1252" => bytes
                    .iter()
                    .map(|b| match b {
                        0x80..=0x9f => CP1252_HIGH[(b - 0x80) as usize],
                        _ => Some(*b as char),
                    })
                    .collect(),
                _ => None,
            }
        }
    }
}

/// Encodes a string in an XTCE character set.
///
/// # Arguments
///
/// * `s`       - The string.
/// * `charset` - The character set: UTF-8, US-ASCII, ISO-8859-1, Windows-1252,
///               or UTF-16 or UTF-32 in either byte order. `UTF-16` and
///               `UTF-32` start with a byte order mark, then are big
///               endian, or little endian as `UTF-16/LE` and `UTF-32/LE`.
///
/// # Returns
///
/// Its bytes, or `None` if the set can't hold one of its characters.
pub fn encode_text(s: &str, charset: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    match charset {
        "UTF-8" => out.extend_from_slice(s.as_bytes()),
        "US-ASCII" | "ISO-8859-1" => {
            let top = if charset == "US-ASCII" { 0x7f } else { 0xff };
            for c in s.chars() {
                if c as u32 > top {
                    return None;
                }
                out.push(c as u8);
            }
        }
        "Windows-1252" => {
            for c in s.chars() {
                let u = c as u32;
                if u < 0x80 || (0xa0..=0xff).contains(&u) {
                    out.push(u as u8);
                } else {
                    let i = CP1252_HIGH.iter().position(|h| *h == Some(c))?;
                    out.push(0x80 + i as u8);
                }
            }
        }
        "UTF-16" | "UTF-16/LE" | "UTF-16/J" | "UTF-16BE" | "UTF-16LE" => {
            let le = charset.ends_with("LE");
            // XTCE's UTF-16 starts with a byte order mark, as Java's does.
            let bom = charset.len() == 6 || charset.contains('/');
            for u in bom.then_some(0xfeff).into_iter().chain(s.encode_utf16()) {
                if le {
                    out.extend_from_slice(&u.to_le_bytes());
                } else {
                    out.extend_from_slice(&u.to_be_bytes());
                }
            }
        }
        "UTF-32" | "UTF-32/LE" | "UTF-32/J" | "UTF-32BE" | "UTF-32LE" => {
            let le = charset.ends_with("LE");
            // XTCE's UTF-32 starts with a byte order mark; Java's has none.
            let bom = charset.len() == 6 || charset == "UTF-32/LE";
            for u in bom
                .then_some(0xfeff)
                .into_iter()
                .chain(s.chars().map(|c| c as u32))
            {
                if le {
                    out.extend_from_slice(&u.to_le_bytes());
                } else {
                    out.extend_from_slice(&u.to_be_bytes());
                }
            }
        }
        _ => return None,
    }
    Some(out)
}

/// Finds a terminator in a string's bytes.
///
/// # Arguments
///
/// * `b`    - The string's bytes.
/// * `term` - The terminator's bytes.
/// * `unit` - The bytes in one code unit of the string's encoding.
///
/// # Returns
///
/// The first position of `term` in `b` that starts a code unit, or
/// `None` if there is none.
pub fn find_unit(b: &[u8], term: &[u8], unit: usize) -> Option<usize> {
    if term.is_empty() {
        return Some(0);
    }
    (0..b.len().saturating_sub(term.len() - 1))
        .find(|&i| i % unit == 0 && b[i..].starts_with(term))
}

/// Says whether a string encoding is a fixed size with neither a
/// terminator nor a size tag, so that the string is the whole field.
///
/// # Arguments
///
/// * `e` - The encoding.
///
/// # Returns
///
/// Whether it is.
pub fn whole_field(e: &StringEnc) -> bool {
    e.fixed_bits.is_some()
        && e.dyn_.is_none()
        && e.terminator.is_none()
        && e.size_tag_bits.is_none()
}

/// Says how much content a string field can hold on the wire.
///
/// # Arguments
///
/// * `vt` - The type of a string field, of a boolean encoded as a string, or of
///          a string encoded as binary.
///
/// # Returns
///
/// The most bytes of content, in its charset, that the field can hold.
pub fn wire_cap(vt: &VType) -> i64 {
    if let Encoding::String(e) = &vt.enc {
        if whole_field(e) {
            return e.fixed_bits.unwrap_or(0).div_euclid(8);
        }
    }
    let e: &StringEnc = match &vt.enc {
        Encoding::Binary(b) => return b.bytes(),
        Encoding::String(s) => s,
        _ => panic!("wire_cap of a type that is not a string"),
    };
    let mut fixed = e.fixed_bits;
    let mx = e.max_bits;
    let tag = e.size_tag_bits.unwrap_or(0);
    if e.dyn_.is_some() {
        fixed = Some(mx);
    }
    // A size tag bounds the content by the most it can count; with no
    // tag, as a session variable's string has, only the bits do.
    let tag_cap = |bits: i64| {
        let most = if tag == 0 || tag >= 63 {
            i64::MAX
        } else {
            (1i64 << tag) - 1
        };
        ((bits - tag).div_euclid(8)).min(most).max(0)
    };
    match (fixed, &e.terminator) {
        (Some(f), Some(_)) => f.div_euclid(8),
        (Some(f), None) => tag_cap(f),
        (None, Some(t)) => (mx.div_euclid(8) - t.len() as i64).max(0),
        (None, None) => tag_cap(mx),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn character_sets_encode_as_python_does() {
        assert_eq!(encode_text("é", "UTF-8").unwrap(), vec![0xc3, 0xa9]);
        assert_eq!(encode_text("é", "US-ASCII"), None);
        assert_eq!(encode_text("€", "Windows-1252").unwrap(), vec![0x80]);
        assert_eq!(encode_text("\u{81}", "Windows-1252"), None);
        assert_eq!(encode_text("A", "UTF-16LE").unwrap(), vec![0x41, 0]);
        assert_eq!(
            encode_text("A", "UTF-32").unwrap(),
            vec![0, 0, 0xfe, 0xff, 0, 0, 0, 0x41]
        );
        assert_eq!(
            encode_text("A", "UTF-16/LE").unwrap(),
            vec![0xff, 0xfe, 0x41, 0]
        );
    }

    #[test]
    fn a_terminator_is_found_only_where_a_unit_starts() {
        assert_eq!(find_unit(&[0x41, 0, 0, 0x42], &[0, 0], 2), None);
        assert_eq!(find_unit(&[0x41, 0, 0, 0], &[0, 0], 2), Some(2));
        assert_eq!(find_unit(b"ab", b"b", 1), Some(1));
    }
}
