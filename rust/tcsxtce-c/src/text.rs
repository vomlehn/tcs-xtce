//! Text and descriptions: `xtce_pk_text` and its functions, on
//! [`tcsxtce::flat::text`].

use core::ffi::{c_char, c_int};

use safer_ffi::prelude::*;
use tcsxtce::flat::text::{self, Text};

use crate::algorithm::xtce_pk_alarm;
use crate::error::Name;

/// Copies text and a terminating NUL into a caller's buffer, if it fits.
///
/// # Arguments
///
/// * `text` - The text.
/// * `out`  - The buffer.
///
/// # Returns
///
/// The text's length, without the NUL. If `out` can't hold the text and
/// its NUL, it gets an empty string, if it has room for one.
pub(crate) fn copy_text(text: &[u8], out: &mut [u8]) -> usize {
    if out.len() > text.len() {
        out[..text.len()].copy_from_slice(text);
        out[text.len()] = 0;
    } else if let Some(first) = out.first_mut() {
        *first = 0;
    }
    text.len()
}

/// Accumulates text into a buffer, cutting short what does not fit but
/// counting it in `len`, like snprintf.
///
/// `buf` is never NULL when the text is made by `xtce_pk_text_init`,
/// whose macro gives an empty buffer for C's NULL.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug)]
pub struct xtce_pk_text<'a> {
    /// The buffer, and its size in bytes (C's `buf` and `cap`).
    pub buf: c_slice::Mut<'a, u8>,
    /// The text's whole length so far, which may be more than fits.
    pub len: usize,
}

impl xtce_pk_text<'_> {
    /// Runs a function of the Rust runtime's text on this one, keeping
    /// the length it leaves.
    ///
    /// # Arguments
    ///
    /// * `op` - What to do with the Rust text.
    fn with(&mut self, op: impl FnOnce(&mut Text)) {
        let mut t = Text::resume(&mut self.buf[..], self.len);
        op(&mut t);
        self.len = t.len;
    }
}

/// Makes an empty text accumulator.
///
/// # Arguments
///
/// * `buf` - Where the text goes, NUL-terminated.
///
/// # Returns
///
/// The accumulator.
#[ffi_export]
pub fn xtce_pk_text_init<'a>(
    mut buf: c_slice::Mut<'a, u8>,
) -> xtce_pk_text<'a> {
    Text::new(&mut buf[..]);
    xtce_pk_text { buf, len: 0 }
}

/// Appends bytes to a text, cutting short what does not fit but counting
/// it.
///
/// # Arguments
///
/// * `t` - The text.
/// * `s` - The bytes.
#[ffi_export]
pub fn xtce_pk_text_putn<'a>(
    t: &'a mut xtce_pk_text<'a>,
    s: c_slice::Ref<'_, u8>,
) {
    t.with(|x| x.put(s.as_slice()));
}

/// Appends a NUL-terminated string to a text.
///
/// # Arguments
///
/// * `t` - The text.
/// * `s` - The string.
#[ffi_export]
pub fn xtce_pk_text_puts<'a>(t: &'a mut xtce_pk_text<'a>, s: char_p::Ref<'_>) {
    t.with(|x| x.put(s.to_bytes()));
}

/// Appends a character to a text.
///
/// # Arguments
///
/// * `t` - The text.
/// * `c` - The character.
#[ffi_export]
pub fn xtce_pk_text_putc<'a>(t: &'a mut xtce_pk_text<'a>, c: c_char) {
    t.with(|x| x.put(&[c as u8]));
}

/// Appends a signed integer in decimal.
///
/// # Arguments
///
/// * `t` - The text.
/// * `v` - The integer.
#[ffi_export]
pub fn xtce_pk_text_int<'a>(t: &'a mut xtce_pk_text<'a>, v: i64) {
    t.with(|x| x.int(v));
}

/// Appends an unsigned integer in decimal.
///
/// # Arguments
///
/// * `t` - The text.
/// * `v` - The integer.
#[ffi_export]
pub fn xtce_pk_text_uint<'a>(t: &'a mut xtce_pk_text<'a>, v: u64) {
    t.with(|x| x.uint(v));
}

/// Appends the shortest round-trip form of `x` in the style of Python's
/// `repr`: fixed notation for exponents in [-4, 16), otherwise scientific
/// notation with a signed, at least two digit exponent; NaN, INF and -INF
/// otherwise.
///
/// # Arguments
///
/// * `t` - The text.
/// * `x` - The value.
#[ffi_export]
pub fn xtce_pk_text_double<'a>(t: &'a mut xtce_pk_text<'a>, x: f64) {
    t.with(|y| y.double(x));
}

/// Appends a string in double quotes, with `"` and `\` escaped by a
/// backslash and control characters as `\xHH`.
///
/// # Arguments
///
/// * `t` - The text.
/// * `s` - The string's bytes.
#[ffi_export]
pub fn xtce_pk_text_str<'a>(
    t: &'a mut xtce_pk_text<'a>,
    s: c_slice::Ref<'_, u8>,
) {
    t.with(|x| x.quoted(s.as_slice()));
}

/// Appends bytes as "0x" followed by lower-case hex digits.
///
/// # Arguments
///
/// * `t` - The text.
/// * `b` - The bytes.
#[ffi_export]
pub fn xtce_pk_text_bytes<'a>(
    t: &'a mut xtce_pk_text<'a>,
    b: c_slice::Ref<'_, u8>,
) {
    t.with(|x| x.hex(b.as_slice()));
}

/// Gives the bytes of a name C gives.
///
/// # Arguments
///
/// * `n` - The name, or NULL.
///
/// # Returns
///
/// Its bytes; none for NULL.
fn name_bytes(n: Name) -> &'static [u8] {
    n.map_or(&[], |n| n.to_bytes())
}

/// Writes an alarm's name, its pattern with each `[]` holding the next of
/// its indices, like snprintf.
///
/// # Arguments
///
/// * `a`   - The alarm.
/// * `buf` - Where the name goes, NUL-terminated.
///
/// # Returns
///
/// The name's whole length, which is the size of `buf` or more if it was
/// cut short.
#[ffi_export]
pub fn xtce_pk_alarm_text(
    a: &xtce_pk_alarm,
    buf: c_slice::Mut<'_, u8>,
) -> usize {
    let mut t = Text::new(buf.as_slice());
    text::alarm_name(&mut t, name_bytes(a.pattern), a.indices());
    t.len
}

/// Writes `name=level` for each alarm, `none` for a value that is absent,
/// separated by ", ", as every runtime writes them, like snprintf.
///
/// # Arguments
///
/// * `a`   - The alarms.
/// * `buf` - Where the text goes, NUL-terminated.
///
/// # Returns
///
/// The text's whole length, which is the size of `buf` or more if it was
/// cut short.
#[ffi_export]
pub fn xtce_pk_describe_alarms(
    a: c_slice::Ref<'_, xtce_pk_alarm>,
    buf: c_slice::Mut<'_, u8>,
) -> usize {
    let mut t = Text::new(buf.as_slice());
    let alarms = a
        .as_slice()
        .iter()
        .map(|x| (name_bytes(x.pattern), x.indices(), x.level));
    text::describe_alarms(&mut t, alarms);
    t.len
}

/// The validity of one field: 1 if its ValidityCondition holds, 0 if it
/// doesn't, or `XTCE_PK_ABSENT` when the field or a value the condition
/// reads is absent.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_pk_validity {
    /// The field's name.
    pub field: Name,
    /// 1, 0 or `XTCE_PK_ABSENT`.
    pub valid: c_int,
}

/// Writes `field=valid`, `field=invalid` or `field=none` for each field,
/// separated by ", ", as every runtime writes them, like snprintf.
///
/// # Arguments
///
/// * `v`   - Each field's validity.
/// * `buf` - Where the text goes, NUL-terminated.
///
/// # Returns
///
/// The text's whole length, which is the size of `buf` or more if it was
/// cut short.
#[ffi_export]
pub fn xtce_pk_describe_validity(
    v: c_slice::Ref<'_, xtce_pk_validity>,
    buf: c_slice::Mut<'_, u8>,
) -> usize {
    let mut t = Text::new(buf.as_slice());
    let items = v.as_slice().iter().map(|x| {
        let valid = match x.valid {
            1 => Some(true),
            0 => Some(false),
            _ => None,
        };
        (name_bytes(x.field), valid)
    });
    text::describe_validity(&mut t, items);
    t.len
}

/// The output of one MathAlgorithm: its value, unless an input is
/// absent.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_pk_output {
    /// The output's name.
    pub name: Name,
    /// Whether it has a value.
    pub present: bool,
    /// Its value, if `present`.
    pub value: f64,
}

/// Writes `name=value` for each output, `none` for one that is absent,
/// separated by ", ", as every runtime writes them, like snprintf.
///
/// # Arguments
///
/// * `o`   - The outputs.
/// * `buf` - Where the text goes, NUL-terminated.
///
/// # Returns
///
/// The text's whole length, which is the size of `buf` or more if it was
/// cut short.
#[ffi_export]
pub fn xtce_pk_describe_outputs(
    o: c_slice::Ref<'_, xtce_pk_output>,
    buf: c_slice::Mut<'_, u8>,
) -> usize {
    let mut t = Text::new(buf.as_slice());
    let outputs = o
        .as_slice()
        .iter()
        .map(|x| (name_bytes(x.name), x.present.then_some(x.value)));
    text::describe_outputs(&mut t, outputs);
    t.len
}
