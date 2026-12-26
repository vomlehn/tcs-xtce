//! Text and descriptions: `xtce_pk_text` and its functions, on
//! [`tcsxtce::flat::text`].

use core::ffi::{c_char, c_int};

use safer_ffi::prelude::*;
use tcsxtce::flat::text::{self, Text};

use tcsxtce::packet::{self, Derived, OutputError};

use crate::algorithm::xtce_pk_alarm;
use crate::error::Name;
use crate::int128::xtce_i128;
use crate::number::rounding;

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

/// Appends an enumeration's label as describe writes it: as it is, or in
/// double quotes, escaped as `xtce_pk_text_str` escapes, where the label
/// could be taken for something else (see
/// `tcsxtce::scan::label_is_bare`).
///
/// # Arguments
///
/// * `t` - The text.
/// * `s` - The label.
#[ffi_export]
pub fn xtce_pk_text_label<'a>(t: &'a mut xtce_pk_text<'a>, s: char_p::Ref<'_>) {
    let b = s.to_bytes();
    if tcsxtce::scan::label_is_bare(b) {
        t.with(|x| x.put(b));
    } else {
        t.with(|x| x.quoted(b));
    }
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

/// The output of one MathAlgorithm or CustomAlgorithm: its value, unless
/// an input is absent or, under `--resolve-open algorithm-output:typed`,
/// the double the algorithm gave isn't a value of its parameter's type.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_pk_output {
    /// The output's name.
    pub name: Name,
    /// Whether it has a value.
    pub present: bool,
    /// The double the algorithm gave, if `present` or `error` is set: a
    /// float's value, and what the other forms were made of.
    pub value: f64,
    /// What it is: `XTCE_PK_OUTPUT_FLOAT`, `XTCE_PK_OUTPUT_INT`,
    /// `XTCE_PK_OUTPUT_ENUM` or `XTCE_PK_OUTPUT_BOOL`.
    pub form: c_int,
    /// An integer's value, an enumeration's value, or a boolean's 1 or 0,
    /// if `present`.
    pub integer: xtce_i128,
    /// An enumeration's label, if `present`; NULL otherwise.
    pub label: Name,
    /// 0; or, when the double isn't a value of the parameter's type,
    /// `XTCE_PK_OUT_OF_RANGE` for an integer, or `XTCE_PK_INVALID_VALUE`
    /// for an enumeration no label of which lists it; or
    /// `XTCE_PK_CALIBRATION` when the calibrator it goes through under
    /// `--resolve-open algorithm-output-value:raw` gives no value.
    pub error: c_int,
}

/// An output that is a double, `XTCE_PK_OUTPUT_FLOAT`.
pub const XTCE_PK_OUTPUT_FLOAT: c_int = 0;
/// An output that is an integer.
pub const XTCE_PK_OUTPUT_INT: c_int = 1;
/// An output that is an enumeration's value and label.
pub const XTCE_PK_OUTPUT_ENUM: c_int = 2;
/// An output that is a boolean.
pub const XTCE_PK_OUTPUT_BOOL: c_int = 3;

impl xtce_pk_output {
    /// Gives the output as the Rust runtime holds it.
    ///
    /// # Returns
    ///
    /// Its value.
    pub fn derived(&self) -> Derived<'static> {
        match self.error {
            0 => {}
            crate::error::XTCE_PK_INVALID_VALUE => {
                return Derived::Failed(OutputError::InvalidValue)
            }
            crate::error::XTCE_PK_CALIBRATION => {
                return Derived::Failed(OutputError::Calibration)
            }
            crate::error::XTCE_PK_UNDEFINED => {
                return Derived::Failed(OutputError::Undefined)
            }
            _ => return Derived::Failed(OutputError::OutOfRange),
        }
        if !self.present {
            return Derived::Absent;
        }
        let i = i128::from(self.integer);
        match self.form {
            XTCE_PK_OUTPUT_INT => Derived::Int(i),
            XTCE_PK_OUTPUT_ENUM => {
                Derived::Enum(i as i64, label_str(self.label))
            }
            XTCE_PK_OUTPUT_BOOL => Derived::Bool(i != 0),
            _ => Derived::Float(self.value),
        }
    }

    /// Sets the output's form, integer, label and error from a value the
    /// Rust runtime made of its double, and whether it is present.
    ///
    /// # Arguments
    ///
    /// * `form`   - The form, an `XTCE_PK_OUTPUT_*`.
    /// * `d`      - The value.
    /// * `labels` - The labels an enumeration's value was named by, whose
    ///              name `d` holds a copy of.
    pub fn set(
        &mut self,
        form: c_int,
        d: Derived<'_>,
        labels: &[xtce_pk_label],
    ) {
        self.form = form;
        self.present = d.present();
        self.integer = xtce_i128::from(0);
        self.label = None;
        self.error = 0;
        match d {
            Derived::Int(i) => self.integer = xtce_i128::from(i),
            Derived::Bool(b) => self.integer = xtce_i128::from(i128::from(b)),
            Derived::Enum(v, _) => {
                self.integer = xtce_i128::from(i128::from(v));
                self.label = labels
                    .iter()
                    .find(|l| l.lo <= v && v <= l.hi)
                    .and_then(|l| l.label);
            }
            Derived::Failed(e) => {
                self.error = crate::error::output_error_code(e)
            }
            _ => {}
        }
    }

    /// Gives the double the algorithm gave, if it gave one.
    ///
    /// # Returns
    ///
    /// `value`, or `None` unless `present`.
    fn double(&self) -> Option<f64> {
        self.present.then_some(self.value)
    }
}

/// Gives a label as text.
///
/// # Arguments
///
/// * `n` - The label, NULL or UTF-8, as generated code gives it.
///
/// # Returns
///
/// Its text; empty for NULL or what isn't UTF-8.
fn label_str(n: Name) -> &'static str {
    core::str::from_utf8(name_bytes(n)).unwrap_or("")
}

/// A label of an enumeration: the values `lo` to `hi` are `label`.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_pk_label {
    /// The first value.
    pub lo: i64,
    /// The last value.
    pub hi: i64,
    /// The label.
    pub label: Name,
}

/// Makes an output whose `present` and `value` are set a double, as
/// every output of a float parameter is, and every output under
/// `--resolve-open algorithm-output:double`.
///
/// # Arguments
///
/// * `o` - The output.
#[ffi_export]
pub fn xtce_pk_output_float(o: &mut xtce_pk_output) {
    o.set(XTCE_PK_OUTPUT_FLOAT, Derived::float(o.double()), &[]);
}

/// Makes the double of an output whose `present` and `value` are set an
/// integer of its parameter's type, under `--resolve-open
/// algorithm-output:typed`: rounded, then refused unless it lies from
/// `lo` to `hi`.
///
/// # Arguments
///
/// * `o`    - The output.
/// * `lo`   - The type's least integer, as the least double not below it.
/// * `hi`   - Its greatest, as the greatest double not above it.
/// * `mode` - How the double is rounded, an `XTCE_PK_ROUND_*`.
#[ffi_export]
pub fn xtce_pk_output_int(
    o: &mut xtce_pk_output,
    lo: f64,
    hi: f64,
    mode: c_int,
) {
    let d = packet::derive_int(o.double(), lo, hi, rounding(mode));
    o.set(XTCE_PK_OUTPUT_INT, d, &[]);
}

/// Makes the double of an output whose `present` and `value` are set a
/// value of its enumerated parameter's type, under `--resolve-open
/// algorithm-output:typed`: rounded, then named by the first label
/// holding it, and refused if none does.
///
/// # Arguments
///
/// * `o`      - The output.
/// * `mode`   - How the double is rounded, an `XTCE_PK_ROUND_*`.
/// * `labels` - The enumeration's labels, in the order it lists them.
#[ffi_export]
pub fn xtce_pk_output_enum(
    o: &mut xtce_pk_output,
    mode: c_int,
    labels: c_slice::Ref<'_, xtce_pk_label>,
) {
    let ls = labels.as_slice();
    let d = packet::derive_enum(
        o.double(),
        rounding(mode),
        ls.iter().map(|l| (l.lo, l.hi, label_str(l.label))),
    );
    o.set(XTCE_PK_OUTPUT_ENUM, d, ls);
}

/// Makes the double of an output whose `present` and `value` are set a
/// boolean, under `--resolve-open algorithm-output:typed`: true for any
/// value but 0, and refused as `XTCE_PK_INVALID_VALUE` if it is NaN.
///
/// # Arguments
///
/// * `o` - The output.
#[ffi_export]
pub fn xtce_pk_output_bool(o: &mut xtce_pk_output) {
    o.set(XTCE_PK_OUTPUT_BOOL, packet::derive_bool(o.double()), &[]);
}

/// Makes an output whose double the calibrator it goes through under
/// `--resolve-open algorithm-output-value:raw` (undefined 100) gave no
/// value for one that failed with `XTCE_PK_CALIBRATION`.
///
/// # Arguments
///
/// * `o`    - The output.
/// * `form` - What it would have been, an `XTCE_PK_OUTPUT_*`.
#[ffi_export]
pub fn xtce_pk_output_uncalibrated(o: &mut xtce_pk_output, form: c_int) {
    o.set(form, Derived::Failed(OutputError::Calibration), &[]);
}

/// Makes an output one of whose operations XTCE leaves undefined, such as
/// `/` by 0, under `--resolve-open undefined-arithmetic:runtime-error`
/// (undefined 47): `error` `XTCE_PK_UNDEFINED` and `present` false.
///
/// # Arguments
///
/// * `o`    - The output.
/// * `form` - What it would have been, an `XTCE_PK_OUTPUT_*`.
#[ffi_export]
pub fn xtce_pk_output_undefined(o: &mut xtce_pk_output, form: c_int) {
    o.set(form, Derived::Failed(OutputError::Undefined), &[]);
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
        .map(|x| (name_bytes(x.name), x.derived()));
    text::describe_outputs(&mut t, outputs);
    t.len
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::{XTCE_PK_INVALID_VALUE, XTCE_PK_OUT_OF_RANGE};
    use crate::number::{XTCE_PK_ROUND_HALF_AWAY, XTCE_PK_ROUND_TRUNC};

    /// Makes an output of a double the algorithm gave.
    ///
    /// # Arguments
    ///
    /// * `x` - The double, or `None` for none.
    ///
    /// # Returns
    ///
    /// The output, a float until made another form.
    fn output(x: Option<f64>) -> xtce_pk_output {
        xtce_pk_output {
            name: Some(c"o".into()),
            present: x.is_some(),
            value: x.unwrap_or(0.0),
            form: XTCE_PK_OUTPUT_FLOAT,
            integer: xtce_i128::from(0),
            label: None,
            error: 0,
        }
    }

    #[test]
    fn outputs_take_their_types() {
        // Undefined 48, under --resolve-open algorithm-output:typed.
        let mut o = output(Some(-2.5));
        xtce_pk_output_int(&mut o, -64.0, 63.0, XTCE_PK_ROUND_TRUNC);
        assert_eq!((o.form, o.error), (XTCE_PK_OUTPUT_INT, 0));
        assert_eq!(i128::from(o.integer), -2);
        assert_eq!(o.value, -2.5, "the double the algorithm gave stays");
        let mut o = output(Some(-2.5));
        xtce_pk_output_int(&mut o, -64.0, 63.0, XTCE_PK_ROUND_HALF_AWAY);
        assert_eq!(i128::from(o.integer), -3);
        let mut o = output(Some(63.5));
        xtce_pk_output_int(&mut o, -64.0, 63.0, XTCE_PK_ROUND_HALF_AWAY);
        assert_eq!(o.error, XTCE_PK_OUT_OF_RANGE);
        assert!(!o.present);
        let labels = [
            xtce_pk_label {
                lo: 0,
                hi: 0,
                label: Some(c"OFF".into()),
            },
            xtce_pk_label {
                lo: 1,
                hi: 2,
                label: Some(c"ON".into()),
            },
        ];
        let mut o = output(Some(1.75));
        xtce_pk_output_enum(&mut o, XTCE_PK_ROUND_TRUNC, (&labels[..]).into());
        assert_eq!((o.form, o.error), (XTCE_PK_OUTPUT_ENUM, 0));
        assert_eq!(i128::from(o.integer), 1);
        assert_eq!(label_str(o.label), "ON");
        let mut o = output(Some(3.0));
        xtce_pk_output_enum(&mut o, XTCE_PK_ROUND_TRUNC, (&labels[..]).into());
        assert_eq!(o.error, XTCE_PK_INVALID_VALUE);
        for (x, b) in [(0.0, 0), (-1.0, 1), (0.25, 1)] {
            let mut o = output(Some(x));
            xtce_pk_output_bool(&mut o);
            assert_eq!(
                (o.form, i128::from(o.integer)),
                (XTCE_PK_OUTPUT_BOOL, b)
            );
        }
        let mut o = output(None);
        xtce_pk_output_bool(&mut o);
        assert!(!o.present && o.error == 0);
        let mut all = [output(Some(-2.5)), output(Some(1.0)), output(None)];
        xtce_pk_output_int(&mut all[0], -64.0, 63.0, XTCE_PK_ROUND_TRUNC);
        xtce_pk_output_enum(
            &mut all[1],
            XTCE_PK_ROUND_TRUNC,
            (&labels[..]).into(),
        );
        all[2].value = 64.0;
        all[2].present = true;
        xtce_pk_output_int(&mut all[2], -64.0, 63.0, XTCE_PK_ROUND_TRUNC);
        let mut buf = [0u8; 64];
        let n =
            xtce_pk_describe_outputs((&all[..]).into(), (&mut buf[..]).into());
        assert_eq!(&buf[..n], b"o=-2, o=ON, o=error(OutOfRange)");
    }

    #[test]
    fn an_uncalibrated_output_fails() {
        // Undefined 100, under algorithm-output-value:raw.
        let mut o = output(Some(2.0));
        xtce_pk_output_uncalibrated(&mut o, XTCE_PK_OUTPUT_INT);
        assert_eq!((o.form, o.present), (XTCE_PK_OUTPUT_INT, false));
        assert_eq!(o.error, crate::error::XTCE_PK_CALIBRATION);
        assert_eq!(o.derived(), Derived::Failed(OutputError::Calibration));
    }
}
