//! Python's `str` methods on text held as characters, so that lengths and
//! indices count code points, as Python's do.

/// Says whether Python's `str.isspace` holds for a character: Unicode
/// white space, and the four information separators U+001C to U+001F,
/// which Rust doesn't count.
///
/// # Arguments
///
/// * `c` - The character.
///
/// # Returns
///
/// Whether it is white space to Python.
pub fn is_space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

/// Says whether Python's `str.isalnum` holds for a character, as Rust's
/// alphabetic and numeric classes give it.
///
/// # Arguments
///
/// * `c` - The character.
///
/// # Returns
///
/// Whether it is a letter or a digit.
pub fn is_alnum(c: char) -> bool {
    c.is_alphanumeric()
}

/// Says whether a one-character string is an identifier to Python.
///
/// # Arguments
///
/// * `c` - The character.
///
/// # Returns
///
/// Whether it can start an identifier.
pub fn is_identifier_start(c: char) -> bool {
    c == '_' || unicode_ident::is_xid_start(c)
}

/// Turns text into its characters.
///
/// # Arguments
///
/// * `s` - The text.
///
/// # Returns
///
/// Its characters.
pub fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

/// Turns characters back into text.
///
/// # Arguments
///
/// * `s` - The characters.
///
/// # Returns
///
/// The text.
pub fn text(s: &[char]) -> String {
    s.iter().collect()
}

/// Counts the characters of text, as Python's `len` does.
///
/// # Arguments
///
/// * `s` - The text.
///
/// # Returns
///
/// The number of code points.
pub fn len(s: &str) -> usize {
    s.chars().count()
}

/// Drops white space from both ends: `str.strip()`.
///
/// # Arguments
///
/// * `s` - The characters.
///
/// # Returns
///
/// What is left.
pub fn strip(s: &[char]) -> &[char] {
    rstrip(lstrip(s))
}

/// Drops white space from the start: `str.lstrip()`.
///
/// # Arguments
///
/// * `s` - The characters.
///
/// # Returns
///
/// What is left.
pub fn lstrip(s: &[char]) -> &[char] {
    let n = s.iter().take_while(|&&c| is_space(c)).count();
    &s[n..]
}

/// Drops white space from the end: `str.rstrip()`.
///
/// # Arguments
///
/// * `s` - The characters.
///
/// # Returns
///
/// What is left.
pub fn rstrip(s: &[char]) -> &[char] {
    let n = s.iter().rev().take_while(|&&c| is_space(c)).count();
    &s[..s.len() - n]
}

/// Counts the spaces that start a line: the length of its indentation,
/// `len(line) - len(line.lstrip(" "))`.
///
/// # Arguments
///
/// * `s` - The characters.
///
/// # Returns
///
/// The number of leading spaces.
pub fn indent_len(s: &[char]) -> usize {
    s.iter().take_while(|&&c| c == ' ').count()
}

/// Says whether text starts at an index with a pattern:
/// `str.startswith(pat, i)`.
///
/// # Arguments
///
/// * `s`   - The characters.
/// * `i`   - The index.
/// * `pat` - The pattern.
///
/// # Returns
///
/// Whether `pat` is at `i`.
pub fn starts_with_at(s: &[char], i: usize, pat: &str) -> bool {
    let mut rest = s.get(i..).unwrap_or(&[]).iter();
    pat.chars().all(|c| rest.next() == Some(&c))
}

/// Finds a pattern at or after an index: `str.find(pat, i)`.
///
/// # Arguments
///
/// * `s`   - The characters.
/// * `pat` - The pattern.
/// * `i`   - Where to start looking.
///
/// # Returns
///
/// The index of the first match, or None.
pub fn find(s: &[char], pat: &str, i: usize) -> Option<usize> {
    (i..s.len()).find(|&j| starts_with_at(s, j, pat))
}

/// Says whether a pattern occurs in text: `pat in s`.
///
/// # Arguments
///
/// * `s`   - The characters.
/// * `pat` - The pattern.
///
/// # Returns
///
/// Whether it does.
pub fn contains(s: &[char], pat: &str) -> bool {
    find(s, pat, 0).is_some()
}

/// Finds the last occurrence of a pattern: `str.rfind(pat)`.
///
/// # Arguments
///
/// * `s`   - The characters.
/// * `pat` - The pattern.
///
/// # Returns
///
/// The index of the last match, or None.
pub fn rfind(s: &[char], pat: &str) -> Option<usize> {
    (0..s.len()).rev().find(|&j| starts_with_at(s, j, pat))
}

/// Gives the characters from `a` to `b`, clamped to the text, as a
/// Python slice does.
///
/// # Arguments
///
/// * `s` - The characters.
/// * `a` - Where the slice starts.
/// * `b` - Where it ends, exclusive.
///
/// # Returns
///
/// The slice, empty if `a` is at or past `b`.
pub fn slice(s: &[char], a: usize, b: usize) -> &[char] {
    let b = b.min(s.len());
    if a >= b {
        &[]
    } else {
        &s[a..b]
    }
}

/// Splits text at line ends as Python's `str.splitlines(keepends=True)`
/// does: after `\n`, `\r\n`, `\r`, `\v`, `\f`, the separators U+001C to
/// U+001E, U+0085 and U+2028 and U+2029.
///
/// # Arguments
///
/// * `s` - The text.
///
/// # Returns
///
/// The lines, each with its line end.
pub fn splitlines_keepends(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        cur.push(c);
        let end = match c {
            '\r' => {
                if it.peek() == Some(&'\n') {
                    cur.push('\n');
                    it.next();
                }
                true
            }
            '\n' | '\u{b}' | '\u{c}' | '\u{1c}' | '\u{1d}' | '\u{1e}'
            | '\u{85}' | '\u{2028}' | '\u{2029}' => true,
            _ => false,
        };
        if end {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}
