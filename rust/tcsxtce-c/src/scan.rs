//! Reading back the text that generated `_describe` functions write:
//! `xtce_pk_scan` and its functions, on [`tcsxtce::scan`], which holds
//! the grammar; this only turns C's arguments into the Rust scanner's and
//! its error into C's.

use core::ffi::c_int;
use core::fmt::Write as _;

use safer_ffi::prelude::*;
use tcsxtce::flat::Text;
use tcsxtce::scan::{
    names_several, LabelEntry, ScanError, ScanErrorKind, Scanner, FOUND,
};

use crate::error::Name;
use crate::int128::{xtce_i128, xtce_u128};
use crate::text::xtce_pk_label;

/// Not the exact text expected, such as `, mode=`.
pub const XTCE_PK_SCAN_TEXT: c_int = 1;
/// Not an integer as describe writes it, or one the field can't hold.
pub const XTCE_PK_SCAN_INTEGER: c_int = 2;
/// Not a float as describe writes it.
pub const XTCE_PK_SCAN_FLOAT: c_int = 3;
/// Neither `true` nor `false`.
pub const XTCE_PK_SCAN_BOOL: c_int = 4;
/// Not a string as describe writes it.
pub const XTCE_PK_SCAN_STRING: c_int = 5;
/// Not bytes as describe writes them.
pub const XTCE_PK_SCAN_BYTES: c_int = 6;
/// Neither a label of the enumeration nor a number.
pub const XTCE_PK_SCAN_LABEL: c_int = 7;
/// A number the enumeration has a label for.
pub const XTCE_PK_SCAN_LISTED: c_int = 8;
/// A label that names several values without one of them after it.
pub const XTCE_PK_SCAN_LABEL_VALUE: c_int = 9;
/// Not the name of a packet of the kind.
pub const XTCE_PK_SCAN_PACKET: c_int = 10;
/// More than the field holds.
pub const XTCE_PK_SCAN_TOO_LONG: c_int = 11;
/// Other than the bytes the field always holds.
pub const XTCE_PK_SCAN_LENGTH: c_int = 12;
/// Text after the value.
pub const XTCE_PK_SCAN_TRAILING: c_int = 13;

/// Why a text is not one a generated `_describe` writes: what was
/// expected, where, and what was there instead.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_pk_scan_error {
    /// An `XTCE_PK_SCAN_*` code; 0 for none.
    pub code: c_int,
    /// Where, in bytes from the start of the text.
    pub at: usize,
    /// The field, member or element being read, a string constant, or
    /// NULL.
    pub field: Name,
    /// The text expected (`XTCE_PK_SCAN_TEXT`), the enumeration
    /// (`_LABEL`, `_LISTED`), the label (`_LABEL_VALUE`), the kind
    /// (`_PACKET`) or what is counted (`_TOO_LONG`), a string constant,
    /// or NULL.
    pub expected: Name,
    /// The least integer the field holds (`_INTEGER`).
    pub lo: xtce_i128,
    /// The greatest integer the field holds (`_INTEGER`), the most it
    /// holds (`_TOO_LONG`), or the bytes it always holds (`_LENGTH`).
    pub hi: xtce_u128,
    /// The text from `at`: its first `found_len` bytes.
    pub found: [u8; FOUND],
    /// How many bytes of `found` are kept.
    pub found_len: usize,
    /// Whether the text goes on after them.
    pub found_cut: bool,
}

/// Reads describe's text: where reading has got to, and the first error
/// met, after which nothing more is read.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug)]
pub struct xtce_pk_scan<'a> {
    /// The text, and its length in bytes (C's `text` and `len`).
    pub text: c_slice::Ref<'a, u8>,
    /// Where reading has got to, in bytes from the start.
    pub pos: usize,
    /// The `XTCE_PK_SCAN_*` code of the first error; 0 until one.
    pub code: c_int,
    /// Where the error is described, or NULL.
    pub err: Option<&'a mut xtce_pk_scan_error>,
}

impl LabelEntry for xtce_pk_label {
    fn lo(&self) -> i64 {
        self.lo
    }

    fn hi(&self) -> i64 {
        self.hi
    }

    fn name(&self) -> &[u8] {
        name_bytes(self.label)
    }
}

/// Gives the bytes of a C string constant.
///
/// # Arguments
///
/// * `n` - The string, or NULL.
///
/// # Returns
///
/// Its bytes; none for NULL.
fn name_bytes(n: Name) -> &'static [u8] {
    n.map_or(&[], |n| n.to_bytes())
}

/// Gives a C string constant as Rust text, for the Rust scanner's errors.
///
/// # Arguments
///
/// * `n` - The string, or NULL.
///
/// # Returns
///
/// The text; empty for NULL or a string that isn't UTF-8.
fn name_str(n: Name) -> &'static str {
    core::str::from_utf8(name_bytes(n)).unwrap_or("")
}

impl<'a> xtce_pk_scan<'a> {
    /// Runs a step of the Rust scanner on this scan, unless it has met an
    /// error, and records any error it meets.
    ///
    /// # Arguments
    ///
    /// * `field`    - The C caller's field, which the error names.
    /// * `expected` - Gives the C string an error's `expected` names.
    /// * `op`       - The step.
    ///
    /// # Returns
    ///
    /// What the step gives, or the default after an error.
    fn run<'n, T: Default>(
        &mut self,
        field: Name,
        expected: impl FnOnce(&ScanError<'n>) -> Name,
        op: impl for<'t> FnOnce(&mut Scanner<'t, 'n>) -> T,
    ) -> T {
        if self.code != 0 {
            return T::default();
        }
        let mut s = Scanner::resume(self.text.as_slice(), self.pos, None);
        let v = op(&mut s);
        self.pos = s.pos();
        match s.error() {
            None => v,
            Some(e) => {
                self.record(e, field, expected(e));
                T::default()
            }
        }
    }

    /// Records an error of the Rust scanner in C's terms.
    ///
    /// # Arguments
    ///
    /// * `e`        - The error.
    /// * `field`    - The C field it names.
    /// * `expected` - The C string it names as expected.
    fn record(&mut self, e: &ScanError<'_>, field: Name, expected: Name) {
        self.code = e.kind.code();
        if let Some(out) = self.err.as_deref_mut() {
            let found = e.found();
            let mut kept = [0u8; FOUND];
            kept[..found.len()].copy_from_slice(found);
            *out = xtce_pk_scan_error {
                code: self.code,
                at: e.at,
                field,
                expected,
                lo: e.lo.into(),
                hi: e.hi.into(),
                found: kept,
                found_len: found.len(),
                found_cut: e.found_cut(),
            };
        }
    }
}

/// Gives what an error counts, as a C string constant.
///
/// # Arguments
///
/// * `e` - The error.
///
/// # Returns
///
/// `bytes` or `elements` for one that is too long, else NULL.
fn counted(e: &ScanError<'_>) -> Name {
    match (e.kind, e.expected) {
        (ScanErrorKind::TooLong, "bytes") => Some(c!("bytes")),
        (ScanErrorKind::TooLong, _) => Some(c!("elements")),
        _ => None,
    }
}

/// Makes a scan at the start of a text, with no error.
///
/// # Arguments
///
/// * `text` - The text, as a `_describe` function wrote it.
/// * `err`  - Where the first error is described, or NULL; its code is
///            set to 0.
///
/// # Returns
///
/// The scan.
#[ffi_export]
pub fn xtce_pk_scan_init<'a>(
    text: c_slice::Ref<'a, u8>,
    mut err: Option<&'a mut xtce_pk_scan_error>,
) -> xtce_pk_scan<'a> {
    if let Some(e) = err.as_deref_mut() {
        e.code = 0;
    }
    xtce_pk_scan {
        text,
        pos: 0,
        code: 0,
        err,
    }
}

/// Ends a scan: refuses text after the value.
///
/// # Arguments
///
/// * `s` - The scan.
///
/// # Returns
///
/// 0 if the whole text was read without an error, else the
/// `XTCE_PK_SCAN_*` code of the first error.
#[ffi_export]
pub fn xtce_pk_scan_end<'a>(s: &'a mut xtce_pk_scan<'a>) -> c_int {
    if s.code == 0 && s.pos != s.text.len() {
        let e = ScanError::new(
            ScanErrorKind::Trailing,
            s.text.as_slice(),
            s.pos,
            "",
            "",
        );
        s.record(&e, None, None);
    }
    s.code
}

/// Reads an exact text, such as a packet's name and `{`.
///
/// # Arguments
///
/// * `s`     - The scan.
/// * `lit`   - The text, a string constant.
/// * `field` - The field it begins or ends, or NULL.
///
/// # Returns
///
/// True if it was there and was read.
#[ffi_export]
pub fn xtce_pk_scan_lit<'a>(
    s: &'a mut xtce_pk_scan<'a>,
    lit: char_p::Ref<'static>,
    field: Name,
) -> bool {
    s.run(
        field,
        |_| Some(lit),
        |x| x.lit(name_str(Some(lit)), name_str(field)),
    )
}

/// Reads `none`, an absent optional value's text, if it is there.
///
/// # Arguments
///
/// * `s` - The scan.
///
/// # Returns
///
/// True if it was read; false, reading nothing, if something else is
/// there or after an error.
#[ffi_export]
pub fn xtce_pk_scan_none<'a>(s: &'a mut xtce_pk_scan<'a>) -> bool {
    s.run(None, |_| None, |x| x.none())
}

/// Reads an integer from `lo` to `hi`, as describe writes it.
///
/// # Arguments
///
/// * `s`     - The scan.
/// * `lo`    - The least value the field holds.
/// * `hi`    - The greatest.
/// * `field` - The field.
///
/// # Returns
///
/// The value; 0 after an error.
#[ffi_export]
pub fn xtce_pk_scan_int<'a>(
    s: &'a mut xtce_pk_scan<'a>,
    lo: i64,
    hi: i64,
    field: Name,
) -> i64 {
    let hi = u128::try_from(hi).unwrap_or(0);
    s.run(
        field,
        |_| None,
        |x| {
            match x.integer(name_str(field), lo.into(), hi) {
                // The range check keeps it within i64.
                Some((neg, m)) => {
                    if neg {
                        0i128.wrapping_sub_unsigned(m) as i64
                    } else {
                        m as i64
                    }
                }
                None => 0,
            }
        },
    )
}

/// Reads an integer from 0 to `hi`, as describe writes it.
///
/// # Arguments
///
/// * `s`     - The scan.
/// * `hi`    - The greatest value the field holds.
/// * `field` - The field.
///
/// # Returns
///
/// The value; 0 after an error.
#[ffi_export]
pub fn xtce_pk_scan_uint<'a>(
    s: &'a mut xtce_pk_scan<'a>,
    hi: u64,
    field: Name,
) -> u64 {
    s.run(
        field,
        |_| None,
        |x| {
            x.integer(name_str(field), 0, hi.into())
                .map_or(0, |(_, m)| m as u64)
        },
    )
}

/// Reads a signed integer of 128 bits, as describe writes it.
///
/// # Arguments
///
/// * `s`     - The scan.
/// * `field` - The field.
///
/// # Returns
///
/// The value; 0 after an error.
#[ffi_export]
pub fn xtce_pk_scan_i128<'a>(
    s: &'a mut xtce_pk_scan<'a>,
    field: Name,
) -> xtce_i128 {
    let v: i128 = s.run(field, |_| None, |x| x.int(name_str(field)));
    v.into()
}

/// Reads an unsigned integer of 128 bits, as describe writes it.
///
/// # Arguments
///
/// * `s`     - The scan.
/// * `field` - The field.
///
/// # Returns
///
/// The value; 0 after an error.
#[ffi_export]
pub fn xtce_pk_scan_u128<'a>(
    s: &'a mut xtce_pk_scan<'a>,
    field: Name,
) -> xtce_u128 {
    let v: u128 = s.run(field, |_| None, |x| x.int(name_str(field)));
    v.into()
}

/// Reads a float as describe writes it.
///
/// # Arguments
///
/// * `s`     - The scan.
/// * `field` - The field.
///
/// # Returns
///
/// The value; 0 after an error.
#[ffi_export]
pub fn xtce_pk_scan_double<'a>(
    s: &'a mut xtce_pk_scan<'a>,
    field: Name,
) -> f64 {
    s.run(field, |_| None, |x| x.float(name_str(field)))
}

/// Reads `true` or `false`.
///
/// # Arguments
///
/// * `s`     - The scan.
/// * `field` - The field.
///
/// # Returns
///
/// The value; false after an error.
#[ffi_export]
pub fn xtce_pk_scan_bool<'a>(s: &'a mut xtce_pk_scan<'a>, field: Name) -> bool {
    s.run(field, |_| None, |x| x.boolean(name_str(field)))
}

/// Reads a string in double quotes, as describe writes it, into a
/// buffer, NUL-terminated.
///
/// # Arguments
///
/// * `s`     - The scan.
/// * `out`   - The buffer: one byte more than the most the field holds.
/// * `field` - The field.
///
/// # Returns
///
/// The string's length in bytes, without the NUL; 0 after an error.
#[ffi_export]
pub fn xtce_pk_scan_str<'a>(
    s: &'a mut xtce_pk_scan<'a>,
    out: c_slice::Mut<'_, u8>,
    field: Name,
) -> usize {
    let out = out.as_slice();
    let max = out.len().saturating_sub(1);
    let n = s.run(field, counted, |x| {
        let mut n = 0;
        if let Some(raw) = x.quoted(name_str(field), max) {
            tcsxtce::scan::unescape(raw, |b| {
                out[n..n + b.len()].copy_from_slice(b);
                n += b.len();
            });
        }
        n
    });
    if let Some(nul) = out.get_mut(n) {
        *nul = 0;
    }
    n
}

/// Reads bytes as describe writes them into a buffer.
///
/// # Arguments
///
/// * `s`     - The scan.
/// * `out`   - The buffer: the most bytes the field holds.
/// * `exact` - Whether the field always holds as many bytes as `out`.
/// * `field` - The field.
///
/// # Returns
///
/// How many bytes were read; 0 after an error.
#[ffi_export]
pub fn xtce_pk_scan_bytes<'a>(
    s: &'a mut xtce_pk_scan<'a>,
    out: c_slice::Mut<'_, u8>,
    exact: bool,
    field: Name,
) -> usize {
    let out = out.as_slice();
    let max = out.len();
    s.run(field, counted, |x| {
        let mut n = 0;
        if let Some(raw) = x.hex(name_str(field), max, exact) {
            tcsxtce::scan::unhex(raw, |b| {
                out[n] = b;
                n += 1;
            });
        }
        n
    })
}

/// Steps through an array's elements, after its `[`: call it before
/// each, with how many have been read. It reads the `, ` before every
/// element but the first, and the `]` at the end.
///
/// # Arguments
///
/// * `s`     - The scan.
/// * `n`     - How many elements have been read.
/// * `max`   - The most the field holds.
/// * `field` - The field.
///
/// # Returns
///
/// True if an element follows; false at the `]`, which it has read, or
/// after an error.
#[ffi_export]
pub fn xtce_pk_scan_next<'a>(
    s: &'a mut xtce_pk_scan<'a>,
    n: usize,
    max: usize,
    field: Name,
) -> bool {
    s.run(
        field,
        |e| match e.kind {
            ScanErrorKind::Text => Some(c!("]` or `, ")),
            _ => counted(e),
        },
        |x| x.next(n, max, name_str(field)),
    )
}

/// Reads a label of an enumeration, with its value in parentheses where
/// it names several, if one is there; if a number is there instead,
/// checks that the enumeration has no label for it and leaves it to be
/// read as the field's integer.
///
/// # Arguments
///
/// * `s`      - The scan.
/// * `labels` - The enumeration's labels, in the order it lists them.
/// * `ty`     - The enumeration's name, a string constant.
/// * `field`  - The field.
/// * `out`    - Set to the label's value when one is read.
///
/// # Returns
///
/// True if a label was read; false if a number follows, or after an
/// error.
#[ffi_export]
pub fn xtce_pk_scan_label<'a>(
    s: &'a mut xtce_pk_scan<'a>,
    labels: c_slice::Ref<'_, xtce_pk_label>,
    ty: Name,
    field: Name,
    out: &mut i64,
) -> bool {
    let ls = labels.as_slice();
    let named = |e: &ScanError<'_>| match e.kind {
        ScanErrorKind::LabelValue => ls
            .iter()
            .find(|l| l.name() == e.expected.as_bytes())
            .and_then(|l| l.label),
        _ => ty,
    };
    let v = s.run(field, named, |x| x.label(name_str(field), name_str(ty), ls));
    if let Some(v) = v {
        *out = v;
    }
    v.is_some()
}

/// Finds which packet of a kind the text describes, from the name before
/// its `{`, without reading it.
///
/// # Arguments
///
/// * `s`     - The scan.
/// * `kind`  - The kind's name, a string constant.
/// * `names` - The names of its packets, string constants.
///
/// # Returns
///
/// The index of the name; the count of names after an error.
#[ffi_export]
pub fn xtce_pk_scan_packet<'a>(
    s: &'a mut xtce_pk_scan<'a>,
    kind: Name,
    names: c_slice::Ref<'_, Name>,
) -> usize {
    let ns = names.as_slice();
    s.run(
        None,
        |_| kind,
        |x| {
            x.packet(name_str(kind), ns.iter().map(|n| name_bytes(*n)))
                .unwrap_or(ns.len())
        },
    )
}

/// Says whether a label of an enumeration names several values, so that
/// describe writes the value in parentheses after it.
///
/// # Arguments
///
/// * `labels` - The enumeration's labels.
/// * `label`  - The label.
///
/// # Returns
///
/// True if its entries hold more than one value.
#[ffi_export]
pub fn xtce_pk_labels_several(
    labels: c_slice::Ref<'_, xtce_pk_label>,
    label: Name,
) -> bool {
    names_several(labels.as_slice(), name_bytes(label))
}

/// Writes an error's message into a buffer, as snprintf does: where, in
/// which field, what was expected and what was found.
///
/// # Arguments
///
/// * `e`   - The error.
/// * `buf` - Where to write the message, NUL-terminated.
///
/// # Returns
///
/// The message's length, as snprintf returns it: more than the buffer's
/// size less one if it was cut short.
#[ffi_export]
pub fn xtce_pk_scan_error_message(
    e: &xtce_pk_scan_error,
    buf: c_slice::Mut<'_, u8>,
) -> c_int {
    let mut t = Text::new(buf.as_slice());
    let kept = &e.found[..e.found_len.min(FOUND)];
    let _ = match ScanErrorKind::from_code(e.code) {
        Some(kind) => {
            let mut r = ScanError::from_parts(
                kind,
                e.at,
                name_str(e.field),
                name_str(e.expected),
                kept,
                e.found_cut,
            );
            r.lo = e.lo.into();
            r.hi = e.hi.into();
            write!(t, "{r}")
        }
        None => write!(t, "no error"),
    };
    c_int::try_from(t.len).unwrap_or(c_int::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Makes a label table like generated code's.
    ///
    /// # Returns
    ///
    /// The table: Safe names 0, and Error names 16 to 31.
    fn modes() -> [xtce_pk_label; 2] {
        [
            xtce_pk_label {
                lo: 0,
                hi: 0,
                label: Some(c!("Safe")),
            },
            xtce_pk_label {
                lo: 16,
                hi: 31,
                label: Some(c!("Error")),
            },
        ]
    }

    #[test]
    fn labels_naming_several() {
        let ls = modes();
        assert!(xtce_pk_labels_several((&ls[..]).into(), Some(c!("Error"))));
        assert!(!xtce_pk_labels_several((&ls[..]).into(), Some(c!("Safe"))));
    }

    #[test]
    fn message_from_the_c_error() {
        let mut found = [0u8; FOUND];
        found[..9].copy_from_slice(b"123O, y=2");
        let e = xtce_pk_scan_error {
            code: XTCE_PK_SCAN_INTEGER,
            at: 2,
            field: Some(c!("x")),
            expected: None,
            lo: 0i128.into(),
            hi: 255u128.into(),
            found,
            found_len: 9,
            found_cut: false,
        };
        let mut buf = [0u8; 400];
        let n = xtce_pk_scan_error_message(&e, (&mut buf[..]).into());
        assert_eq!(
            core::str::from_utf8(&buf[..n as usize]).unwrap(),
            "at byte 2 of the text, in `x`: expected a whole number from 0 \
             to 255, in decimal with no `+`, no leading zero and no spaces, \
             but found `123O, y=2`"
        );
    }
}
