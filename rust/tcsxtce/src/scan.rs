//! Reading back the canonical text that generated packets' `describe`
//! writes (Rust's `Display`): the one grammar of that text, which the
//! generated Rust `FromStr`, C `_parse` and Python `parse` all read
//! through, Rust directly, C through `libtcsxtce` and Python through its
//! extension module.
//!
//! The text is read strictly: every token must be exactly as `describe`
//! writes it, so that text describe could not have written is refused
//! rather than taken in part. An integer has no `+`, no leading zero and
//! no `-0`; a float is the shortest form that reads back as the same
//! value, as `describe` writes it; nothing has spaces but the `, ` that
//! separates fields, members and elements; nothing may follow the value.
//!
//! The grammar, in the manual's terms (`docs/tcs-xtce.rst`, "Canonical
//! text"):
//!
//! ```text
//! packet    = name "{" [field *(", " field)] "}"
//! field     = name "=" value
//! value     = "none" / integer / float / bool / string / bytes / enum
//!           / array / aggregate
//! integer   = "0" / ["-"] nonzero *digit
//! bool      = "true" / "false"
//! string    = DQUOTE *(char / "\" DQUOTE / "\\" / "\x" 2hexlower) DQUOTE
//! bytes     = "0x" *(2hexlower)
//! enum      = label / label "(" integer ")" / integer
//! label     = bare / string
//! bare      = (ALPHA / "_") *(ALPHA / DIGIT / "_")   ; but not "none"
//! array     = "[" [value *(", " value)] "]"
//! aggregate = "{" [field *(", " field)] "}"
//! ```
//!
//! A label is bare if it can be (see [`label_is_bare`]), and otherwise
//! quoted as a string is, so `2` is the number and `"2"` the label.
//!
//! A kind (a packet of an inheritance tree) is written as its member is.
//! `label "(" integer ")"` is for a label that names several values (by
//! a range, or several entries): the number says which.
//!
//! A [`Scanner`] keeps the first error it meets and does nothing after
//! it, so generated code reads a whole value without testing each step,
//! and the error stays where it was found. Nothing here allocates but
//! [`Scanner::string`] and [`Scanner::bytes`], which make a `String` and
//! a `Vec` for code generated with dynamic allocations.

use core::fmt::{self, Write as _};

use crate::fixed::{FixedBytes, FixedString, FixedVec};
use crate::packet::{describe_str, DESCRIBE_NONE};
use crate::value::write_double;
#[cfg(feature = "alloc")]
use alloc::{string::String, vec::Vec};

/// How many bytes of the text an error keeps from where it was found.
pub const FOUND: usize = 24;

/// What a text held where something else was expected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScanErrorKind {
    /// Not the exact text in `expected`, such as `, mode=`.
    Text,
    /// Not an integer as describe writes it, or one outside `lo` to `hi`.
    Integer,
    /// Not a float as describe writes it.
    Float,
    /// Neither `true` nor `false`.
    Bool,
    /// Not a string as describe writes it.
    String,
    /// Not bytes as describe writes them.
    Bytes,
    /// Neither a label of the enumeration `expected` nor a number.
    Label,
    /// A number the enumeration `expected` has a label for, which
    /// describe would have written as the label.
    Listed,
    /// A label that names several values, without `(` and one of them
    /// and `)` after it, or with a number it doesn't name; `expected` is
    /// the label.
    LabelValue,
    /// Not the name of a packet of the kind `expected` and `{`.
    Packet,
    /// More characters, bytes or elements than the field holds: at most
    /// `hi`, of what `expected` names.
    TooLong,
    /// Other than exactly `hi` bytes, which the field always holds.
    Length,
    /// Text after the value's end.
    Trailing,
}

impl ScanErrorKind {
    /// Gives the error's number, which C's `XTCE_PK_SCAN_*` constants
    /// name.
    ///
    /// # Returns
    ///
    /// 1 for [`ScanErrorKind::Text`] to 13 for
    /// [`ScanErrorKind::Trailing`]; 0 is no error.
    pub fn code(self) -> i32 {
        match self {
            Self::Text => 1,
            Self::Integer => 2,
            Self::Float => 3,
            Self::Bool => 4,
            Self::String => 5,
            Self::Bytes => 6,
            Self::Label => 7,
            Self::Listed => 8,
            Self::LabelValue => 9,
            Self::Packet => 10,
            Self::TooLong => 11,
            Self::Length => 12,
            Self::Trailing => 13,
        }
    }

    /// Gives the kind an error number names.
    ///
    /// # Arguments
    ///
    /// * `code` - A number [`ScanErrorKind::code`] gives.
    ///
    /// # Returns
    ///
    /// The kind, or `None` for 0 and numbers that name none.
    pub fn from_code(code: i32) -> Option<Self> {
        Some(match code {
            1 => Self::Text,
            2 => Self::Integer,
            3 => Self::Float,
            4 => Self::Bool,
            5 => Self::String,
            6 => Self::Bytes,
            7 => Self::Label,
            8 => Self::Listed,
            9 => Self::LabelValue,
            10 => Self::Packet,
            11 => Self::TooLong,
            12 => Self::Length,
            13 => Self::Trailing,
            _ => return None,
        })
    }
}

/// Why a text is not one a generated type's describe writes: what was
/// expected, where, and what was there instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScanError<'n> {
    /// What was wrong.
    pub kind: ScanErrorKind,
    /// Where, in bytes from the start of the text.
    pub at: usize,
    /// The field, member or element being read, as describe names it
    /// (`targets` or `where_`); empty when none is, as at the packet's
    /// name.
    pub field: &'n str,
    /// The text expected for [`ScanErrorKind::Text`], the enumeration
    /// for [`ScanErrorKind::Label`] and [`ScanErrorKind::Listed`], the
    /// label for [`ScanErrorKind::LabelValue`], the kind for
    /// [`ScanErrorKind::Packet`], and what is counted (`characters`,
    /// `bytes`, `elements`) for [`ScanErrorKind::TooLong`]; else empty.
    pub expected: &'n str,
    /// The least integer the field holds, for
    /// [`ScanErrorKind::Integer`].
    pub lo: i128,
    /// The greatest integer the field holds, for
    /// [`ScanErrorKind::Integer`], or the most a
    /// [`ScanErrorKind::TooLong`] field holds, or the exact count of a
    /// [`ScanErrorKind::Length`].
    pub hi: u128,
    /// The text from `at`, at most [`FOUND`] bytes of it.
    found: [u8; FOUND],
    /// How many bytes of `found` are kept.
    found_len: usize,
    /// Whether the text goes on after what `found` keeps.
    cut: bool,
}

impl<'n> ScanError<'n> {
    /// Makes an error, keeping the text from where it was found.
    ///
    /// # Arguments
    ///
    /// * `kind`     - What was wrong.
    /// * `text`     - The whole text.
    /// * `at`       - Where, in bytes from its start.
    /// * `field`    - The field being read, or "".
    /// * `expected` - As [`ScanError::expected`] says.
    ///
    /// # Returns
    ///
    /// The error, with `lo` and `hi` 0.
    pub fn new(
        kind: ScanErrorKind,
        text: &[u8],
        at: usize,
        field: &'n str,
        expected: &'n str,
    ) -> Self {
        let rest = text.get(at..).unwrap_or(&[]);
        // Whole characters only, so that the text kept stays UTF-8 when
        // the text was.
        let mut n = rest.len().min(FOUND);
        while n < rest.len() && n > 0 && (rest[n] & 0xc0) == 0x80 {
            n -= 1;
        }
        let mut found = [0u8; FOUND];
        found[..n].copy_from_slice(&rest[..n]);
        Self {
            kind,
            at,
            field,
            expected,
            lo: 0,
            hi: 0,
            found,
            found_len: n,
            cut: n < rest.len(),
        }
    }

    /// Makes an error from its parts, as C's `xtce_pk_scan_error` keeps
    /// them.
    ///
    /// # Arguments
    ///
    /// * `kind`     - What was wrong.
    /// * `at`       - Where, in bytes from the start of the text.
    /// * `field`    - The field being read, or "".
    /// * `expected` - As [`ScanError::expected`] says.
    /// * `found`    - The text from `at`; only [`FOUND`] bytes are kept.
    /// * `cut`      - Whether the text went on after `found`.
    ///
    /// # Returns
    ///
    /// The error, with `lo` and `hi` 0.
    pub fn from_parts(
        kind: ScanErrorKind,
        at: usize,
        field: &'n str,
        expected: &'n str,
        found: &[u8],
        cut: bool,
    ) -> Self {
        let mut e = Self::new(kind, found, 0, field, expected);
        e.at = at;
        e.cut |= cut;
        e
    }

    /// Gives the text found where the error is, as much as is kept.
    ///
    /// # Returns
    ///
    /// Up to [`FOUND`] bytes from `at`; none at the end of the text.
    pub fn found(&self) -> &[u8] {
        &self.found[..self.found_len]
    }

    /// Says whether the text goes on after what [`ScanError::found`]
    /// keeps.
    ///
    /// # Returns
    ///
    /// True if it was cut short.
    pub fn found_cut(&self) -> bool {
        self.cut
    }

    /// Writes what was expected, in plain words.
    ///
    /// # Arguments
    ///
    /// * `f` - Where to write it.
    ///
    /// # Errors
    ///
    /// The writer's, if it can't take the text.
    fn write_expected(&self, f: &mut dyn fmt::Write) -> fmt::Result {
        let e = self.expected;
        match self.kind {
            ScanErrorKind::Text => write!(f, "`{e}`"),
            ScanErrorKind::Integer => write!(
                f,
                "a whole number from {} to {}, in decimal with no `+`, no \
                 leading zero and no spaces",
                self.lo, self.hi
            ),
            ScanErrorKind::Float => f.write_str(
                "a number as describe writes it: the fewest digits that \
                 read back as the same value, such as `1.5`, `0.0001`, \
                 `1e-05` or `1.5e+16`, or `NaN`, `INF` or `-INF`",
            ),
            ScanErrorKind::Bool => f.write_str("`true` or `false`"),
            ScanErrorKind::String => f.write_str(
                "a string in double quotes, whose only escapes are `\\\"`, \
                 `\\\\` and `\\x` with two lower-case hex digits for a \
                 control character",
            ),
            ScanErrorKind::Bytes => {
                f.write_str("`0x` and two lower-case hex digits for each byte")
            }
            ScanErrorKind::Label => write!(
                f,
                "a label of enumeration `{e}`, or a number it has no \
                 label for"
            ),
            ScanErrorKind::Listed => write!(
                f,
                "the label enumeration `{e}` gives this number, which \
                 describe writes in place of the number"
            ),
            ScanErrorKind::LabelValue => write!(
                f,
                "`(`, one of the values the label `{e}` names, and `)`, \
                 as it names several"
            ),
            ScanErrorKind::Packet => write!(
                f,
                "the name of one of the packets of `{e}`, followed by `{{`"
            ),
            ScanErrorKind::TooLong => {
                write!(f, "at most {} {e}, all the field holds", self.hi)
            }
            ScanErrorKind::Length => {
                write!(
                    f,
                    "exactly {} bytes, as the field always holds",
                    self.hi
                )
            }
            ScanErrorKind::Trailing => f.write_str("the end of the text"),
        }
    }
}

impl fmt::Display for ScanError<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "at byte {} of the text", self.at)?;
        if !self.field.is_empty() {
            write!(f, ", in `{}`", self.field)?;
        }
        f.write_str(": expected ")?;
        self.write_expected(f)?;
        f.write_str(", but found ")?;
        if self.found_len == 0 {
            return f.write_str("the end of the text");
        }
        f.write_char('`')?;
        for c in self.found().utf8_chunks() {
            for ch in c.valid().chars() {
                if ch.is_control() {
                    write!(f, "\\x{:02x}", ch as u32)?;
                } else {
                    f.write_char(ch)?;
                }
            }
            for b in c.invalid() {
                write!(f, "\\x{b:02x}")?;
            }
        }
        f.write_str(if self.cut { "...`" } else { "`" })
    }
}

impl core::error::Error for ScanError<'_> {}

/// A label of an enumeration, as a scanner reads them: the values `lo` to
/// `hi` are `name`.
pub trait LabelEntry {
    /// Gives the first value the entry names.
    ///
    /// # Returns
    ///
    /// The value.
    fn lo(&self) -> i64;

    /// Gives the last value the entry names.
    ///
    /// # Returns
    ///
    /// The value.
    fn hi(&self) -> i64;

    /// Gives the label, as describe writes it.
    ///
    /// # Returns
    ///
    /// Its bytes.
    fn name(&self) -> &[u8];
}

/// A label of an enumeration, as generated Rust lists them in `LABELS`:
/// the values `lo` to `hi` are `name`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Label {
    /// The label.
    pub name: &'static str,
    /// The first value it names here.
    pub lo: i64,
    /// The last value it names here.
    pub hi: i64,
}

impl LabelEntry for Label {
    fn lo(&self) -> i64 {
        self.lo
    }

    fn hi(&self) -> i64 {
        self.hi
    }

    fn name(&self) -> &[u8] {
        self.name.as_bytes()
    }
}

/// Finds the label of a value: the first entry that holds it, as each
/// language's `label` finds it.
///
/// # Arguments
///
/// * `labels` - The enumeration's entries, in the order it lists them.
/// * `v`      - The value; one outside `i64` has no label.
///
/// # Returns
///
/// The entry, or `None` if the enumeration doesn't list the value.
pub fn find_label<L: LabelEntry>(labels: &[L], v: i128) -> Option<&L> {
    labels
        .iter()
        .find(|l| i128::from(l.lo()) <= v && v <= i128::from(l.hi()))
}

/// Says whether a label names several values, by one entry's range or by
/// several entries, so that describe writes the value after it.
///
/// # Arguments
///
/// * `labels` - The enumeration's entries.
/// * `name`   - The label.
///
/// # Returns
///
/// True if its entries hold more than one value.
pub fn names_several<L: LabelEntry>(labels: &[L], name: &[u8]) -> bool {
    let mut count: u128 = 0;
    for l in labels.iter().filter(|l| l.name() == name) {
        let n = (i128::from(l.hi()) - i128::from(l.lo())).max(-1) + 1;
        count += n as u128;
    }
    count > 1
}

/// Says whether a byte may be in a label that describe writes as it is.
///
/// # Arguments
///
/// * `b` - The byte.
///
/// # Returns
///
/// True for an ASCII letter, digit or `_`.
fn bare_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Says whether describe writes a label as it is, rather than quoted: a
/// label is bare if it starts with an ASCII letter or `_`, has only ASCII
/// letters, digits and `_`, and is not `none`, which describe writes for
/// an absent value. Any other label, such as `2`, `LOW POWER` or `none`,
/// is quoted as describe quotes strings, so that no label can be taken
/// for a number, for `none`, or for the end of the value.
///
/// # Arguments
///
/// * `name` - The label.
///
/// # Returns
///
/// True if it is written bare.
pub fn label_is_bare(name: &[u8]) -> bool {
    match name.split_first() {
        Some((&first, rest)) => {
            (first.is_ascii_alphabetic() || first == b'_')
                && rest.iter().all(|&b| bare_byte(b))
                && name != DESCRIBE_NONE.as_bytes()
        }
        None => false,
    }
}

/// Writes a label as describe does: bare, or quoted as a string where
/// [`label_is_bare`] says it must be.
///
/// # Arguments
///
/// * `name` - The label.
/// * `out`  - Where to write it.
///
/// # Returns
///
/// `Ok(())` once written.
///
/// # Errors
///
/// Any error from `out`.
pub fn write_label<W: fmt::Write + ?Sized>(
    name: &str,
    out: &mut W,
) -> fmt::Result {
    if label_is_bare(name.as_bytes()) {
        out.write_str(name)
    } else {
        describe_str(name, out)
    }
}

/// Gives the length of the quoted string text starts with, quotes
/// included: up to the first `"` that no `\` escapes.
///
/// # Arguments
///
/// * `text` - The text, which starts with `"`.
///
/// # Returns
///
/// The length; 0 if the string does not end.
fn quoted_len(text: &[u8]) -> usize {
    let mut i = 1;
    while let Some(&b) = text.get(i) {
        match b {
            b'"' => return i + 1,
            b'\\' => i += 2,
            _ => i += 1,
        }
    }
    0
}

/// Compares what is written with the bytes expected, keeping no copy.
struct Compare<'a> {
    /// The bytes expected.
    want: &'a [u8],
    /// How many of them have been matched.
    at: usize,
    /// Whether everything written so far matched.
    same: bool,
}

impl fmt::Write for Compare<'_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let end = self.at + s.len();
        self.same &= self.want.get(self.at..end) == Some(s.as_bytes());
        self.at = end;
        Ok(())
    }
}

/// Says whether a quoted string is the one describe writes for a label.
///
/// # Arguments
///
/// * `text` - The quoted string, quotes included.
/// * `name` - The label.
///
/// # Returns
///
/// True if describe writes the label as `text`.
fn quoted_is(text: &[u8], name: &[u8]) -> bool {
    let Ok(name) = core::str::from_utf8(name) else {
        return false;
    };
    let mut c = Compare {
        want: text,
        at: 0,
        same: true,
    };
    describe_str(name, &mut c).is_ok() && c.same && c.at == text.len()
}

/// Writes a value of an enumeration as describe does: its label; its
/// label and the value in parentheses, `Error(17)`, where the label
/// names several values; or the number, where it has no label.
///
/// # Arguments
///
/// * `labels` - The enumeration's entries, in the order it lists them.
/// * `v`      - The value.
/// * `out`    - Where to write it.
///
/// # Returns
///
/// `Ok(())` once written.
///
/// # Errors
///
/// Any error from `out`.
pub fn describe_enum<L, T, W>(labels: &[L], v: T, out: &mut W) -> fmt::Result
where
    L: LabelEntry,
    T: Copy + fmt::Display + TryInto<i128>,
    W: fmt::Write + ?Sized,
{
    let found = v.try_into().ok().and_then(|w| find_label(labels, w));
    match found {
        Some(l) => {
            let name = core::str::from_utf8(l.name()).unwrap_or("");
            write_label(name, out)?;
            if names_several(labels, l.name()) {
                write!(out, "({v})")?;
            }
            Ok(())
        }
        None => write!(out, "{v}"),
    }
}

/// An integer type a scanner reads, with its range.
pub trait ScanInt: Copy {
    /// The least value.
    const LO: i128;
    /// The greatest value.
    const HI: u128;
    /// Makes the value from its sign and magnitude, which the type's
    /// range holds.
    ///
    /// # Arguments
    ///
    /// * `neg` - Whether it is negative.
    /// * `mag` - Its magnitude.
    ///
    /// # Returns
    ///
    /// The value.
    fn make(neg: bool, mag: u128) -> Self;
}

/// Implements [`ScanInt`] for primitive integers.
macro_rules! scan_int {
    ($($t:ty),*) => {$(
        impl ScanInt for $t {
            const LO: i128 = <$t>::MIN as i128;
            const HI: u128 = <$t>::MAX as u128;
            fn make(neg: bool, mag: u128) -> Self {
                if neg {
                    // The range check leaves mag at most 2^127.
                    (0i128.wrapping_sub_unsigned(mag)) as $t
                } else {
                    mag as $t
                }
            }
        }
    )*};
}
scan_int!(u8, u16, u32, u64, u128, i8, i16, i32, i64, i128);

/// Says whether a byte may be part of a token: a number, a float, a
/// boolean, `none` or a packet's name.
///
/// # Arguments
///
/// * `b` - The byte.
///
/// # Returns
///
/// True for letters, digits, `_`, `.`, `+` and `-`.
fn token_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'+' | b'-')
}

/// Says whether a byte, or the end of the text, may follow a value: `,`
/// before the next field or element, `}` or `]` at the end of a packet,
/// aggregate or array.
///
/// # Arguments
///
/// * `b` - The byte, or `None` at the end of the text.
///
/// # Returns
///
/// True if a value may end before it.
fn ends_value(b: Option<u8>) -> bool {
    matches!(b, None | Some(b',' | b'}' | b']'))
}

/// Reads the text describe writes, keeping the first error it meets and
/// doing nothing once it has one.
#[derive(Debug, Clone)]
pub struct Scanner<'t, 'n> {
    /// The whole text.
    text: &'t [u8],
    /// Where reading has got to, in bytes from the start.
    pos: usize,
    /// The first error, once there is one.
    err: Option<ScanError<'n>>,
}

impl<'t, 'n> Scanner<'t, 'n> {
    /// Makes a scanner at the start of a text.
    ///
    /// # Arguments
    ///
    /// * `text` - The text, as describe wrote it.
    ///
    /// # Returns
    ///
    /// The scanner.
    pub fn new(text: &'t [u8]) -> Self {
        Self::resume(text, 0, None)
    }

    /// Takes up a scan where it left off, as C's `xtce_pk_scan` and
    /// Python's scanner keep it between calls.
    ///
    /// # Arguments
    ///
    /// * `text` - The whole text.
    /// * `pos`  - Where reading had got to.
    /// * `err`  - The error it had met, if any.
    ///
    /// # Returns
    ///
    /// The scanner.
    pub fn resume(
        text: &'t [u8],
        pos: usize,
        err: Option<ScanError<'n>>,
    ) -> Self {
        Self { text, pos, err }
    }

    /// Gives where reading has got to.
    ///
    /// # Returns
    ///
    /// The position, in bytes from the start of the text.
    pub fn pos(&self) -> usize {
        self.pos
    }

    /// Gives the first error met.
    ///
    /// # Returns
    ///
    /// The error, or `None` while there is none.
    pub fn error(&self) -> Option<&ScanError<'n>> {
        self.err.as_ref()
    }

    /// Says whether reading has gone well so far.
    ///
    /// # Returns
    ///
    /// True while there is no error.
    pub fn ok(&self) -> bool {
        self.err.is_none()
    }

    /// Records an error, unless one was met before.
    ///
    /// # Arguments
    ///
    /// * `kind`     - What was wrong.
    /// * `at`       - Where.
    /// * `field`    - The field being read.
    /// * `expected` - As [`ScanError::expected`] says.
    /// * `lo`       - As [`ScanError::lo`] says.
    /// * `hi`       - As [`ScanError::hi`] says.
    fn fail(
        &mut self,
        kind: ScanErrorKind,
        at: usize,
        field: &'n str,
        expected: &'n str,
        lo: i128,
        hi: u128,
    ) {
        if self.err.is_none() {
            let mut e = ScanError::new(kind, self.text, at, field, expected);
            e.lo = lo;
            e.hi = hi;
            self.err = Some(e);
        }
    }

    /// Gives the byte at the position.
    ///
    /// # Returns
    ///
    /// The byte, or `None` at the end of the text.
    fn peek(&self) -> Option<u8> {
        self.text.get(self.pos).copied()
    }

    /// Gives the token at the position, without moving past it: the
    /// bytes up to the first that [`token_byte`] refuses.
    ///
    /// # Returns
    ///
    /// The token, which may be empty.
    fn token(&self) -> &'t [u8] {
        let rest = self.text.get(self.pos..).unwrap_or(&[]);
        let n = rest.iter().take_while(|&&b| token_byte(b)).count();
        &rest[..n]
    }

    /// Ends the scan: refuses text after the value.
    ///
    /// # Returns
    ///
    /// `Ok(())` if the whole text was read without an error.
    ///
    /// # Errors
    ///
    /// The first error met, or [`ScanErrorKind::Trailing`].
    pub fn finish(mut self) -> Result<(), ScanError<'n>> {
        if self.err.is_none() && self.pos != self.text.len() {
            self.fail(ScanErrorKind::Trailing, self.pos, "", "", 0, 0);
        }
        match self.err {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }

    /// Reads an exact text, such as a packet's name and `{`, or `, ` and
    /// a field's name and `=`.
    ///
    /// # Arguments
    ///
    /// * `s`     - The text.
    /// * `field` - The field it begins or ends, for the error.
    ///
    /// # Returns
    ///
    /// True if it was there and was read.
    pub fn lit(&mut self, s: &'n str, field: &'n str) -> bool {
        if !self.ok() {
            return false;
        }
        if self.text[self.pos..].starts_with(s.as_bytes()) {
            self.pos += s.len();
            true
        } else {
            self.fail(ScanErrorKind::Text, self.pos, field, s, 0, 0);
            false
        }
    }

    /// Reads `none`, the text of an absent optional value, if it is
    /// there.
    ///
    /// # Returns
    ///
    /// True if it was read; false, reading nothing, if something else
    /// is there, or after an error.
    pub fn none(&mut self) -> bool {
        if !self.ok() || self.token() != b"none" {
            return false;
        }
        if !ends_value(self.text.get(self.pos + 4).copied()) {
            return false;
        }
        self.pos += 4;
        true
    }

    /// Reads an integer as describe writes it, `0` or an optional `-`
    /// and digits without a leading zero, which must lie from `lo` to
    /// `hi`.
    ///
    /// # Arguments
    ///
    /// * `field` - The field, for the error.
    /// * `lo`    - The least value the field holds.
    /// * `hi`    - The greatest.
    ///
    /// # Returns
    ///
    /// Whether it is negative, and its magnitude; `None` on an error.
    pub fn integer(
        &mut self,
        field: &'n str,
        lo: i128,
        hi: u128,
    ) -> Option<(bool, u128)> {
        if !self.ok() {
            return None;
        }
        let tok = self.token();
        let parsed = parse_integer(tok);
        let fits = match parsed {
            Some((true, m)) => lo < 0 && m <= lo.unsigned_abs(),
            Some((false, m)) => m <= hi,
            None => false,
        };
        if !fits {
            self.fail(ScanErrorKind::Integer, self.pos, field, "", lo, hi);
            return None;
        }
        self.pos += tok.len();
        parsed
    }

    /// Reads an integer of a Rust integer type, in its whole range.
    ///
    /// # Arguments
    ///
    /// * `field` - The field, for the error.
    ///
    /// # Returns
    ///
    /// The value; 0 on an error.
    pub fn int<T: ScanInt>(&mut self, field: &'n str) -> T {
        match self.integer(field, T::LO, T::HI) {
            Some((neg, m)) => T::make(neg, m),
            None => T::make(false, 0),
        }
    }

    /// Reads a float as describe writes it: the shortest digits that
    /// read back as the same double, `NaN`, `INF` or `-INF`.
    ///
    /// # Arguments
    ///
    /// * `field` - The field, for the error.
    ///
    /// # Returns
    ///
    /// The value; 0 on an error.
    pub fn float(&mut self, field: &'n str) -> f64 {
        if !self.ok() {
            return 0.0;
        }
        let tok = self.token();
        match parse_float(tok) {
            Some(x) => {
                self.pos += tok.len();
                x
            }
            None => {
                self.fail(ScanErrorKind::Float, self.pos, field, "", 0, 0);
                0.0
            }
        }
    }

    /// Reads `true` or `false`.
    ///
    /// # Arguments
    ///
    /// * `field` - The field, for the error.
    ///
    /// # Returns
    ///
    /// The value; false on an error.
    pub fn boolean(&mut self, field: &'n str) -> bool {
        if !self.ok() {
            return false;
        }
        let tok = self.token();
        let v = match tok {
            b"true" => true,
            b"false" => false,
            _ => {
                self.fail(ScanErrorKind::Bool, self.pos, field, "", 0, 0);
                return false;
            }
        };
        self.pos += tok.len();
        v
    }

    /// Reads a string in double quotes as describe writes it, checking
    /// its escapes, and gives its text still escaped, for [`unescape`].
    ///
    /// # Arguments
    ///
    /// * `field` - The field, for the error.
    /// * `max`   - The most bytes the field holds once unescaped.
    ///
    /// # Returns
    ///
    /// The bytes between the quotes; `None` on an error.
    pub fn quoted(&mut self, field: &'n str, max: usize) -> Option<&'t [u8]> {
        if !self.ok() {
            return None;
        }
        let start = self.pos;
        let t = self.text;
        if t.get(start) != Some(&b'"') {
            self.fail(ScanErrorKind::String, start, field, "", 0, 0);
            return None;
        }
        let mut i = start + 1;
        let mut len = 0usize;
        loop {
            let Some(&c) = t.get(i) else {
                // The closing quote is missing.
                self.fail(ScanErrorKind::String, start, field, "", 0, 0);
                return None;
            };
            let step = match c {
                b'"' => break,
                b'\\' => match t.get(i + 1) {
                    Some(b'"' | b'\\') => 2,
                    Some(b'x') => match t.get(i + 2..i + 4) {
                        Some(h) if hex_byte(h).is_some_and(is_control) => 4,
                        _ => 0,
                    },
                    _ => 0,
                },
                c if is_control(c) => 0,
                _ => 1,
            };
            if step == 0 {
                // An escape describe doesn't write, or a control character
                // it would have escaped.
                self.fail(ScanErrorKind::String, i, field, "", 0, 0);
                return None;
            }
            if len == max {
                self.fail(
                    ScanErrorKind::TooLong,
                    start,
                    field,
                    "bytes",
                    0,
                    max as u128,
                );
                return None;
            }
            len += 1;
            i += step;
        }
        self.pos = i + 1;
        Some(&t[start + 1..i])
    }

    /// Reads bytes as describe writes them, `0x` then two lower-case hex
    /// digits a byte, and gives the digits, for [`unhex`].
    ///
    /// # Arguments
    ///
    /// * `field` - The field, for the error.
    /// * `max`   - The most bytes the field holds.
    /// * `exact` - Whether the field always holds `max` bytes, no fewer.
    ///
    /// # Returns
    ///
    /// The hex digits; `None` on an error.
    pub fn hex(
        &mut self,
        field: &'n str,
        max: usize,
        exact: bool,
    ) -> Option<&'t [u8]> {
        if !self.ok() {
            return None;
        }
        let tok = self.token();
        let digits = match tok.strip_prefix(b"0x") {
            Some(d)
                if d.len() % 2 == 0
                    && d.iter().all(|&b| lower_hex(b).is_some()) =>
            {
                d
            }
            _ => {
                self.fail(ScanErrorKind::Bytes, self.pos, field, "", 0, 0);
                return None;
            }
        };
        let n = digits.len() / 2;
        if exact && n != max {
            self.fail(
                ScanErrorKind::Length,
                self.pos,
                field,
                "",
                0,
                max as u128,
            );
            return None;
        }
        if n > max {
            self.fail(
                ScanErrorKind::TooLong,
                self.pos,
                field,
                "bytes",
                0,
                max as u128,
            );
            return None;
        }
        self.pos += tok.len();
        Some(digits)
    }

    /// Steps through an array's elements: call it before each one, with
    /// how many have been read, after reading the `[`. It reads the `, `
    /// before every element but the first, and the `]` at the end.
    ///
    /// # Arguments
    ///
    /// * `n`     - How many elements have been read.
    /// * `max`   - The most the field holds.
    /// * `field` - The field, for the error.
    ///
    /// # Returns
    ///
    /// True if an element follows; false at the `]`, which it has read,
    /// or on an error.
    pub fn next(&mut self, n: usize, max: usize, field: &'n str) -> bool {
        if !self.ok() {
            return false;
        }
        if self.peek() == Some(b']') {
            self.pos += 1;
            return false;
        }
        if n > 0 && !self.lit(", ", field) {
            // Neither `]` nor `, `: name both.
            if let Some(e) = self.err.as_mut() {
                e.expected = "]` or `, ";
            }
            return false;
        }
        if n >= max {
            self.fail(
                ScanErrorKind::TooLong,
                self.pos,
                field,
                "elements",
                0,
                max as u128,
            );
            return false;
        }
        true
    }

    /// Reads a label of an enumeration, if one is there, with its value
    /// in parentheses where it names several; if a number is there
    /// instead, checks that the enumeration has no label for it, and
    /// leaves it for the caller to read as the field's integer.
    ///
    /// # Arguments
    ///
    /// * `field`  - The field, for the error.
    /// * `ty`     - The enumeration's name, for the error.
    /// * `labels` - Its entries, in the order it lists them.
    ///
    /// # Returns
    ///
    /// The value of the label read; `None` if a number follows, or on an
    /// error.
    pub fn label<L: LabelEntry>(
        &mut self,
        field: &'n str,
        ty: &'n str,
        labels: &'n [L],
    ) -> Option<i64> {
        if !self.ok() {
            return None;
        }
        let rest = &self.text[self.pos..];
        // The longest label the text starts with that ends where a value
        // may end, or before `(` for one that names several.
        // The label's text: a quoted string, or a run of the bytes a
        // bare label has.
        let quoted = rest.first() == Some(&b'"');
        let len = if quoted {
            quoted_len(rest)
        } else {
            rest.iter().take_while(|&&b| bare_byte(b)).count()
        };
        let mut best: Option<&'n L> = None;
        // A label that names several values, written without its value.
        let mut bare: Option<&'n L> = None;
        for l in labels {
            let name = l.name();
            if len == 0 || label_is_bare(name) == quoted {
                continue;
            }
            let same = if quoted {
                quoted_is(&rest[..len], name)
            } else {
                &rest[..len] == name
            };
            if !same {
                continue;
            }
            let after = rest.get(len).copied();
            if !names_several(labels, name) {
                if ends_value(after) {
                    best = Some(l);
                }
            } else if after == Some(b'(') {
                best = Some(l);
            } else if ends_value(after) {
                bare = Some(l);
            }
        }
        if let (None, Some(l)) = (best, bare) {
            let at = self.pos + len;
            // Names are given as `&'n str` by every caller but C, whose
            // names are checked UTF-8 when its table is read.
            let label = core::str::from_utf8(l.name()).unwrap_or(ty);
            self.fail(ScanErrorKind::LabelValue, at, field, label, 0, 0);
            return None;
        }
        if quoted && best.is_none() {
            // Only labels are quoted, so this is none of them.
            self.fail(ScanErrorKind::Label, self.pos, field, ty, 0, 0);
            return None;
        }
        let Some(l) = best else {
            // A number: refuse one a label names.
            let tok = self.token();
            match parse_integer(tok) {
                Some((neg, m)) => {
                    let v = if neg {
                        0i128.checked_sub_unsigned(m)
                    } else {
                        i128::try_from(m).ok()
                    };
                    if v.and_then(|v| find_label(labels, v)).is_some() {
                        self.fail(
                            ScanErrorKind::Listed,
                            self.pos,
                            field,
                            ty,
                            0,
                            0,
                        );
                    }
                }
                None => {
                    self.fail(ScanErrorKind::Label, self.pos, field, ty, 0, 0)
                }
            }
            return None;
        };
        let name = l.name();
        self.pos += len;
        if !names_several(labels, name) {
            return Some(l.lo());
        }
        // `(`, a value the label names, `)`.
        let at = self.pos;
        let tok = self.text.get(at + 1..).map_or(&[][..], |r| {
            &r[..r.iter().take_while(|&&b| token_byte(b)).count()]
        });
        let v = parse_integer(tok).and_then(|(neg, m)| {
            if neg {
                0i128.checked_sub_unsigned(m)
            } else {
                i128::try_from(m).ok()
            }
        });
        let close = at + 1 + tok.len();
        let named = v.and_then(|v| find_label(labels, v));
        let good = self.text.get(at) == Some(&b'(')
            && self.text.get(close) == Some(&b')')
            && named.is_some_and(|x| x.name() == name);
        match (good, v) {
            (true, Some(v)) => {
                self.pos = close + 1;
                // A label's values are i64s.
                i64::try_from(v).ok()
            }
            _ => {
                let expected = core::str::from_utf8(name).unwrap_or(ty);
                self.fail(ScanErrorKind::LabelValue, at, field, expected, 0, 0);
                None
            }
        }
    }

    /// Reads a value of an enumeration held as a Rust integer type: a
    /// label, or a number it has no label for.
    ///
    /// # Arguments
    ///
    /// * `field`  - The field, for the error.
    /// * `ty`     - The enumeration's name, for the error.
    /// * `labels` - Its entries, in the order it lists them.
    ///
    /// # Returns
    ///
    /// The value; 0 on an error.
    pub fn enumerated<T: ScanInt, L: LabelEntry>(
        &mut self,
        field: &'n str,
        ty: &'n str,
        labels: &'n [L],
    ) -> T {
        match self.label(field, ty, labels) {
            Some(v) => T::make(v < 0, v.unsigned_abs().into()),
            None => self.int(field),
        }
    }

    /// Finds which packet of a kind the text describes, from the name
    /// before its `{`, without reading it.
    ///
    /// # Arguments
    ///
    /// * `kind`  - The kind's name, for the error.
    /// * `names` - The names of its packets, as describe writes them.
    ///
    /// # Returns
    ///
    /// The index of the name; `None` on an error.
    pub fn packet<'x>(
        &mut self,
        kind: &'n str,
        names: impl IntoIterator<Item = &'x [u8]>,
    ) -> Option<usize> {
        if !self.ok() {
            return None;
        }
        let tok = self.token();
        let found = names.into_iter().position(|n| n == tok);
        if found.is_none() || self.text.get(self.pos + tok.len()) != Some(&b'{')
        {
            self.fail(ScanErrorKind::Packet, self.pos, "", kind, 0, 0);
            return None;
        }
        found
    }

    /// Reads a string into a [`FixedString`].
    ///
    /// # Arguments
    ///
    /// * `field` - The field, for the error.
    ///
    /// # Returns
    ///
    /// The string; empty on an error.
    pub fn fixed_string<const N: usize>(
        &mut self,
        field: &'n str,
    ) -> FixedString<N> {
        let mut b = FixedBytes::<N>::new();
        if let Some(raw) = self.quoted(field, N) {
            unescape(raw, |x| {
                // quoted() has checked that it fits.
                let _ = b.extend_from_slice(x);
            });
        }
        self.utf8(b, field)
    }

    /// Makes a [`FixedString`] of bytes that must be UTF-8, as a text
    /// that was UTF-8 gives.
    ///
    /// # Arguments
    ///
    /// * `b`     - The bytes.
    /// * `field` - The field, for the error.
    ///
    /// # Returns
    ///
    /// The string; empty, with an error, if the bytes aren't UTF-8.
    fn utf8<const N: usize>(
        &mut self,
        b: FixedBytes<N>,
        field: &'n str,
    ) -> FixedString<N> {
        match FixedString::from_utf8(b) {
            Ok(s) => s,
            Err(_) => {
                self.fail(ScanErrorKind::String, self.pos, field, "", 0, 0);
                FixedString::new()
            }
        }
    }

    /// Reads bytes into a [`FixedBytes`] of up to `N`.
    ///
    /// # Arguments
    ///
    /// * `field` - The field, for the error.
    ///
    /// # Returns
    ///
    /// The bytes; none on an error.
    pub fn fixed_bytes<const N: usize>(
        &mut self,
        field: &'n str,
    ) -> FixedBytes<N> {
        let mut b = FixedBytes::<N>::new();
        if let Some(raw) = self.hex(field, N, false) {
            unhex(raw, |x| {
                // hex() has checked that they fit.
                let _ = b.push(x);
            });
        }
        b
    }

    /// Reads an array's elements into a [`FixedVec`], after its `[`.
    ///
    /// # Arguments
    ///
    /// * `field` - The field, for the error.
    /// * `elem`  - Reads one element.
    ///
    /// # Returns
    ///
    /// The elements read.
    pub fn fixed_list<T, const N: usize>(
        &mut self,
        field: &'n str,
        mut elem: impl FnMut(&mut Self) -> T,
    ) -> FixedVec<T, N>
    where
        T: Default,
    {
        let mut v = FixedVec::<T, N>::new();
        if self.lit("[", field) {
            let mut n = 0;
            while self.next(n, N, field) {
                let e = elem(self);
                // next() has checked that it fits.
                let _ = v.push(e);
                n += 1;
            }
        }
        v
    }

    /// Reads a string into a `String`.
    ///
    /// # Arguments
    ///
    /// * `field` - The field, for the error.
    ///
    /// # Returns
    ///
    /// The string; empty on an error.
    #[cfg(feature = "alloc")]
    pub fn string(&mut self, field: &'n str) -> String {
        let mut b = Vec::new();
        if let Some(raw) = self.quoted(field, usize::MAX) {
            unescape(raw, |x| b.extend_from_slice(x));
        }
        match String::from_utf8(b) {
            Ok(s) => s,
            Err(_) => {
                self.fail(ScanErrorKind::String, self.pos, field, "", 0, 0);
                String::new()
            }
        }
    }

    /// Reads bytes into a `Vec`.
    ///
    /// # Arguments
    ///
    /// * `field` - The field, for the error.
    ///
    /// # Returns
    ///
    /// The bytes; none on an error.
    #[cfg(feature = "alloc")]
    pub fn bytes(&mut self, field: &'n str) -> Vec<u8> {
        let mut b = Vec::new();
        if let Some(raw) = self.hex(field, usize::MAX, false) {
            unhex(raw, |x| b.push(x));
        }
        b
    }

    /// Reads an array's elements into a `Vec`, after its `[`.
    ///
    /// # Arguments
    ///
    /// * `field` - The field, for the error.
    /// * `elem`  - Reads one element.
    ///
    /// # Returns
    ///
    /// The elements read.
    #[cfg(feature = "alloc")]
    pub fn list<T>(
        &mut self,
        field: &'n str,
        mut elem: impl FnMut(&mut Self) -> T,
    ) -> Vec<T> {
        let mut v = Vec::new();
        if self.lit("[", field) {
            while self.next(v.len(), usize::MAX, field) {
                v.push(elem(self));
            }
        }
        v
    }
}

/// Says whether a byte is one describe writes as `\xNN` in a string.
///
/// # Arguments
///
/// * `c` - The byte.
///
/// # Returns
///
/// True for 0 to 0x1f and 0x7f.
fn is_control(c: u8) -> bool {
    c < 0x20 || c == 0x7f
}

/// Gives a lower-case hex digit's value.
///
/// # Arguments
///
/// * `b` - The digit.
///
/// # Returns
///
/// Its value, or `None` if it isn't `0`-`9` or `a`-`f`.
fn lower_hex(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        _ => None,
    }
}

/// Gives the byte two lower-case hex digits write.
///
/// # Arguments
///
/// * `h` - The two digits.
///
/// # Returns
///
/// The byte, or `None` if they aren't two lower-case hex digits.
fn hex_byte(h: &[u8]) -> Option<u8> {
    match h {
        [a, b] => Some(lower_hex(*a)? << 4 | lower_hex(*b)?),
        _ => None,
    }
}

/// Undoes the escapes of a string [`Scanner::quoted`] has checked,
/// giving its bytes in runs.
///
/// # Arguments
///
/// * `raw` - The text between the quotes.
/// * `put` - Given each run of bytes in turn.
pub fn unescape(raw: &[u8], mut put: impl FnMut(&[u8])) {
    let mut i = 0;
    while i < raw.len() {
        let run = raw[i..].iter().take_while(|&&b| b != b'\\').count();
        if run > 0 {
            put(&raw[i..i + run]);
            i += run;
            continue;
        }
        match raw.get(i + 1) {
            Some(b'x') => {
                if let Some(b) = raw.get(i + 2..i + 4).and_then(hex_byte) {
                    put(&[b]);
                }
                i += 4;
            }
            Some(&c) => {
                put(&[c]);
                i += 2;
            }
            None => i += 1,
        }
    }
}

/// Gives the bytes of hex digits [`Scanner::hex`] has checked.
///
/// # Arguments
///
/// * `raw` - The digits, two a byte.
/// * `put` - Given each byte in turn.
pub fn unhex(raw: &[u8], mut put: impl FnMut(u8)) {
    for h in raw.chunks(2) {
        if let Some(b) = hex_byte(h) {
            put(b);
        }
    }
}

/// Reads an integer as describe writes it.
///
/// # Arguments
///
/// * `tok` - The token.
///
/// # Returns
///
/// Whether it is negative and its magnitude, or `None` unless the token
/// is `0` or an optional `-` and digits without a leading zero whose
/// magnitude fits 128 bits.
fn parse_integer(tok: &[u8]) -> Option<(bool, u128)> {
    let (neg, digits) = match tok.strip_prefix(b"-") {
        Some(d) => (true, d),
        None => (false, tok),
    };
    let canonical = match digits {
        [] => false,
        [b'0'] => !neg,
        [b'0', ..] => false,
        _ => digits.iter().all(u8::is_ascii_digit),
    };
    if !canonical {
        return None;
    }
    let mut m: u128 = 0;
    for &d in digits {
        m = m.checked_mul(10)?.checked_add(u128::from(d - b'0'))?;
    }
    Some((neg, m))
}

/// Reads a float as describe writes it.
///
/// # Arguments
///
/// * `tok` - The token.
///
/// # Returns
///
/// The value, or `None` unless describe writes it as exactly the token.
fn parse_float(tok: &[u8]) -> Option<f64> {
    let s = core::str::from_utf8(tok).ok()?;
    let x = match s {
        "NaN" => f64::NAN,
        "INF" => f64::INFINITY,
        "-INF" => f64::NEG_INFINITY,
        // Rust also reads "inf", "nan" and "infinity", which describe
        // never writes; the comparison below refuses those.
        _ => s.parse::<f64>().ok()?,
    };
    // Exactly the text describe writes for the value, and no other.
    let mut again = FixedString::<32>::new();
    write_double(x, &mut again).ok()?;
    (again.as_str() == s).then_some(x)
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    /// The demo's ModeType: Error names 16 to 31.
    const MODE: &[Label] = &[
        Label {
            name: "Safe",
            lo: 0,
            hi: 0,
        },
        Label {
            name: "Nominal",
            lo: 1,
            hi: 1,
        },
        Label {
            name: "Science",
            lo: 2,
            hi: 2,
        },
        Label {
            name: "Error",
            lo: 16,
            hi: 31,
        },
    ];

    /// Reads a whole text with one function.
    ///
    /// # Arguments
    ///
    /// * `text` - The text.
    /// * `f`    - Reads the value.
    ///
    /// # Returns
    ///
    /// The value, or the error's message.
    fn read<T>(
        text: &str,
        f: impl FnOnce(&mut Scanner<'_, 'static>) -> T,
    ) -> Result<T, String> {
        let mut s = Scanner::new(text.as_bytes());
        let v = f(&mut s);
        s.finish().map(|()| v).map_err(|e| e.to_string())
    }

    #[test]
    fn integers_exactly_as_written() {
        assert_eq!(read("0", |s| s.int::<u8>("f")), Ok(0));
        assert_eq!(read("255", |s| s.int::<u8>("f")), Ok(255));
        assert_eq!(read("-128", |s| s.int::<i8>("f")), Ok(-128));
        assert_eq!(
            read("-170141183460469231731687303715884105728", |s| s
                .int::<i128>("f")),
            Ok(i128::MIN)
        );
        assert_eq!(
            read("340282366920938463463374607431768211455", |s| s
                .int::<u128>("f")),
            Ok(u128::MAX)
        );
        for bad in [
            "256", "-1", "+1", "007", "-0", "", "123O", "1 ", " 1", "1_0",
        ] {
            assert!(read(bad, |s| s.int::<u8>("f")).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn integer_error_names_the_range() {
        let e = read("123O", |s| s.int::<u8>("count")).unwrap_err();
        assert_eq!(
            e,
            "at byte 0 of the text, in `count`: expected a whole number \
             from 0 to 255, in decimal with no `+`, no leading zero and no \
             spaces, but found `123O`"
        );
    }

    #[test]
    fn floats_exactly_as_written() {
        for good in ["1.0", "-0.0", "0.0001", "1e-05", "1.5e+16", "INF"] {
            let x = read(good, |s| s.float("f")).unwrap();
            let mut again = String::new();
            write_double(x, &mut again).unwrap();
            assert_eq!(again, good);
        }
        assert!(read("NaN", |s| s.float("f")).unwrap().is_nan());
        for bad in ["1", "1.50", "+1.0", "1e5", "inf", "nan", "0.1e1", "1.0 "] {
            assert!(read(bad, |s| s.float("f")).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn strings_and_escapes() {
        let s = read(r#""a\"\\\x01é""#, |s| s.string("f")).unwrap();
        assert_eq!(s, "a\"\\\u{1}é");
        // Escapes describe doesn't write, a raw control character, and no
        // closing quote.
        for bad in [r#""\x41""#, r#""\n""#, "\"\u{1}\"", r#""abc"#, r#""\x0A""#]
        {
            assert!(read(bad, |s| s.string("f")).is_err(), "{bad:?}");
        }
        assert_eq!(
            read(r#""abc""#, |s| s.fixed_string::<3>("f")).unwrap(),
            "abc"
        );
        assert!(read(r#""abcd""#, |s| s.fixed_string::<3>("f")).is_err());
    }

    #[test]
    fn bytes_lower_case_hex() {
        assert_eq!(read("0x", |s| s.bytes("f")), Ok(alloc::vec![]));
        assert_eq!(
            read("0xdead", |s| s.bytes("f")),
            Ok(alloc::vec![0xde, 0xad])
        );
        for bad in ["0xDEAD", "0xdea", "dead", "0X00", "0x0g"] {
            assert!(read(bad, |s| s.bytes("f")).is_err(), "{bad:?}");
        }
        let mut s = Scanner::new(b"0xdead");
        assert!(s.hex("f", 3, true).is_none());
        assert_eq!(s.error().map(|e| e.kind), Some(ScanErrorKind::Length));
    }

    #[test]
    fn lists_and_optionals() {
        let v = read("[1, 2, 3]", |s| s.list("f", |s| s.int::<u8>("f")));
        assert_eq!(v, Ok(alloc::vec![1, 2, 3]));
        assert_eq!(
            read("[]", |s| s.list("f", |s| s.int::<u8>("f"))),
            Ok(alloc::vec![])
        );
        for bad in ["[1,2]", "[1, 2,]", "[ 1]", "[1", "[1, ]"] {
            let r = read(bad, |s| s.list("f", |s| s.int::<u8>("f")));
            assert!(r.is_err(), "{bad:?}");
        }
        let r =
            read("[1, 2, 3]", |s| s.fixed_list::<u8, 2>("f", |s| s.int("f")));
        assert!(r.unwrap_err().contains("at most 2 elements"));
        let mut s = Scanner::new(b"none}");
        assert!(s.none());
        let mut s = Scanner::new(b"nonesuch");
        assert!(!s.none());
    }

    #[test]
    fn enumerations() {
        let e = |t: &str| {
            read(t, |s| s.enumerated::<i64, _>("m", "/Demo/ModeType", MODE))
        };
        assert_eq!(e("Nominal"), Ok(1));
        assert_eq!(e("Error(17)"), Ok(17));
        assert_eq!(e("Error(16)"), Ok(16));
        assert_eq!(e("5"), Ok(5));
        assert_eq!(e("-3"), Ok(-3));
        // A number a label names, a label that names several without its
        // value or with one it doesn't name, and no label at all.
        for bad in ["1", "Error", "Error(5)", "Error()", "Error(17", "Bogus"] {
            assert!(e(bad).is_err(), "{bad:?}");
        }
        let mut out = String::new();
        describe_enum(MODE, 17i64, &mut out).unwrap();
        describe_enum(MODE, 1i64, &mut out).unwrap();
        describe_enum(MODE, 99i64, &mut out).unwrap();
        assert_eq!(out, "Error(17)Nominal99");
        // Several entries make a label name several values too.
        let two = &[
            Label {
                name: "A",
                lo: 1,
                hi: 1,
            },
            Label {
                name: "A",
                lo: 3,
                hi: 3,
            },
        ];
        assert!(names_several(two, b"A"));
        assert!(!names_several(MODE, b"Safe"));
    }

    #[test]
    fn labels_that_need_quotes() {
        const ODD: &[Label] = &[
            Label {
                name: "2",
                lo: 0,
                hi: 0,
            },
            Label {
                name: "none",
                lo: 1,
                hi: 1,
            },
            Label {
                name: "LOW POWER",
                lo: 2,
                hi: 2,
            },
            Label {
                name: "a\"b,}",
                lo: 3,
                hi: 4,
            },
            Label {
                name: "OK_2",
                lo: 5,
                hi: 5,
            },
        ];
        let mut out = String::new();
        for v in [0i64, 1, 2, 4, 5, 2_000] {
            describe_enum(ODD, v, &mut out).unwrap();
            out.push(' ');
        }
        assert_eq!(
            out,
            "\"2\" \"none\" \"LOW POWER\" \"a\\\"b,}\"(4) OK_2 2000 "
        );
        let e = |t: &str| read(t, |s| s.enumerated::<i64, _>("m", "T", ODD));
        assert_eq!(e("\"2\""), Ok(0));
        assert_eq!(e("7"), Ok(7));
        assert_eq!(e("\"none\""), Ok(1));
        assert_eq!(e("\"LOW POWER\""), Ok(2));
        assert_eq!(e("\"a\\\"b,}\"(3)"), Ok(3));
        assert_eq!(e("OK_2"), Ok(5));
        // A label that may be bare is not quoted, and one that may not is.
        for bad in ["\"OK_2\"", "none", "LOW", "2", "\"3\"", "\"a\\\"b,}\""] {
            assert!(e(bad).is_err(), "{bad:?}");
        }
        assert!(label_is_bare(b"_x9") && !label_is_bare(b"9x"));
        assert!(!label_is_bare(b"") && !label_is_bare(b"a-b"));
    }

    #[test]
    fn packets_of_a_kind_and_trailing_text() {
        let mut s = Scanner::new(b"Two{}");
        assert_eq!(s.packet("K", [&b"One"[..], b"Two"]), Some(1));
        assert!(s.lit("Two{", "") && s.lit("}", ""));
        assert!(s.finish().is_ok());
        let mut s = Scanner::new(b"Three{}");
        assert_eq!(s.packet("K", [&b"One"[..], b"Two"]), None);
        let mut s = Scanner::new(b"x ");
        s.lit("x", "");
        let e = s.finish().unwrap_err();
        assert_eq!(e.kind, ScanErrorKind::Trailing);
        assert_eq!(e.at, 1);
    }

    #[test]
    fn errors_stay_where_found() {
        let mut s = Scanner::new(b"P{a=1, b=x}");
        s.lit("P{", "");
        s.lit("a=", "a");
        let _: u8 = s.int("a");
        s.lit(", b=", "b");
        let _: u8 = s.int("b");
        s.lit("}", "");
        let e = s.finish().unwrap_err();
        assert_eq!((e.kind, e.at, e.field), (ScanErrorKind::Integer, 9, "b"));
        assert_eq!(e.found(), b"x}");
    }

    #[test]
    fn codes_round_trip() {
        for c in 1..=13 {
            assert_eq!(ScanErrorKind::from_code(c).map(|k| k.code()), Some(c));
        }
        assert_eq!(ScanErrorKind::from_code(0), None);
    }
}
