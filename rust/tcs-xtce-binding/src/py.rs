//! Python's spellings of values, which the Python generator wrote with
//! `repr` and its generated Python and messages keep.

/// Says whether Python's `str.isprintable` holds for a character outside
/// ASCII: not a control, format, separator (other than space), surrogate,
/// private-use or unassigned character. Those Unicode categories are
/// approximated by the characters of them that are likely in a schema.
///
/// # Arguments
///
/// * `c` - The character.
///
/// # Returns
///
/// Whether Python prints it as it is in a `repr`.
fn printable(c: char) -> bool {
    !(c.is_control()
        || (c.is_whitespace() && c != ' ')
        || matches!(c,
            '\u{ad}' | '\u{600}'..='\u{605}' | '\u{61c}' | '\u{6dd}'
            | '\u{70f}' | '\u{180e}' | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}'
            | '\u{feff}' | '\u{fff9}'..='\u{fffb}'
            | '\u{e000}'..='\u{f8ff}'))
}

/// Spells a string as Python's `repr` does.
///
/// # Arguments
///
/// * `s` - The string.
///
/// # Returns
///
/// The string literal: in single quotes, unless the string holds a single
/// quote and no double one, with backslashes, the quote and characters
/// that don't print escaped.
pub fn repr(s: &str) -> String {
    let quote = if s.contains('\'') && !s.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::with_capacity(s.len() + 2);
    out.push(quote);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                out += &format!("\\x{:02x}", c as u32)
            }
            c if (c as u32) < 0x7f || printable(c) => out.push(c),
            c if (c as u32) <= 0xff => out += &format!("\\x{:02x}", c as u32),
            c if (c as u32) <= 0xffff => out += &format!("\\u{:04x}", c as u32),
            c => out += &format!("\\U{:08x}", c as u32),
        }
    }
    out.push(quote);
    out
}

/// Spells a list of strings as Python's `repr` does.
///
/// # Arguments
///
/// * `items` - The strings.
///
/// # Returns
///
/// The list: `['a', 'b']`.
pub fn list<S: AsRef<str>>(items: &[S]) -> String {
    let items: Vec<String> = items.iter().map(|s| repr(s.as_ref())).collect();
    format!("[{}]", items.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repr_matches_python() {
        assert_eq!(repr("abc"), "'abc'");
        assert_eq!(repr("it's"), "\"it's\"");
        assert_eq!(repr("a'b\"c"), "'a\\'b\"c'");
        assert_eq!(repr("x\\y\n\t\u{1}"), "'x\\\\y\\n\\t\\x01'");
        assert_eq!(repr("üñï"), "'üñï'");
        assert_eq!(repr("\u{a0}"), "'\\xa0'");
        assert_eq!(list(&["a", "b"]), "['a', 'b']");
    }
}
