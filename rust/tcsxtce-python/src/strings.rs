//! Strings and binary values, and the canonical text every runtime
//! describes values in.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::pybacked::PyBackedBytes;
use pyo3::types::{PyBytes, PyString, PyTuple};

use tcsxtce::packet as pk;

use crate::bits::{Reader, Writer};
use crate::{bytes_of, raise, OrRaise, F};

/// Looks up a string encoding by its name.
///
/// # Arguments
///
/// * `name` - The name, as generated code gives it.
///
/// # Returns
///
/// The encoding.
///
/// # Errors
///
/// `ValueError` for a name that isn't one.
fn charset(name: &str) -> PyResult<pk::Charset> {
    pk::Charset::from_name(name).ok_or_else(|| {
        PyValueError::new_err(format!("{name:?} is not a string encoding"))
    })
}

/// A string's layout as generated code gives it, with the terminator's
/// bytes it borrows.
struct Spec {
    /// The field's size in bits, or `None` if it varies.
    fixed: Option<usize>,
    /// The most bits it may take.
    max_bits: usize,
    /// The terminator's bytes, if it has one.
    term: Option<PyBackedBytes>,
    /// The size tag's bits, 0 for none.
    tag: u32,
    /// Whether a size tag of more than a byte, least significant bit
    /// first, has its 8-bit groups combined least significant first.
    tag_little: bool,
    /// The encoding.
    charset: pk::Charset,
    /// What the size tag counts.
    tag_unit: pk::TagUnit,
    /// Whether encoding refuses a string that doesn't fill a fixed size
    /// with neither a terminator nor a size tag.
    must_fill: bool,
    /// Whether a terminator always follows the characters, even where
    /// they fill the field.
    always_terminated: bool,
    /// Whether another value gives the field's size, as `sized` makes
    /// it (see `pk::StringSpec::sized`).
    sized: bool,
}

impl Spec {
    /// Reads a layout.
    ///
    /// # Arguments
    ///
    /// * `spec` - `(fixed_bits, max_bits, terminator, size_tag_bits,
    ///            charset)`, or that and whether a size tag that isn't
    ///            whole bytes, least significant bit first, has its 8-bit
    ///            groups combined least significant first, which is
    ///            otherwise false; or those six and whether the size tag
    ///            counts bits, whether a fixed string must fill its field
    ///            and whether a terminator always follows it, each
    ///            otherwise false; or those nine and whether another value
    ///            gives its size, as `sized` makes it, otherwise false.
    ///
    /// # Returns
    ///
    /// The layout.
    ///
    /// # Errors
    ///
    /// `TypeError` or `ValueError` for a malformed tuple.
    fn from_py(spec: &Bound<'_, PyAny>) -> PyResult<Self> {
        type Six<'py> =
            (Option<usize>, usize, Bound<'py, PyAny>, u32, String, bool);
        // The unit a size tag counts, 0 bytes, 1 bits, 2 characters, and
        // must_fill, always_terminated and sized.
        type Flags = (i32, bool, bool, bool);
        let ((fixed, max_bits, term, tag, cs, tag_little), flags): (
            Six<'_>,
            Flags,
        ) = match spec.len()? {
            10 => {
                let (a, b, c, d, e, f, g, h, i, j) = spec.extract()?;
                ((a, b, c, d, e, f), (g, h, i, j))
            }
            9 => {
                let (a, b, c, d, e, f, g, h, i) = spec.extract()?;
                ((a, b, c, d, e, f), (g, h, i, false))
            }
            6 => (spec.extract()?, (0, false, false, false)),
            _ => {
                let (a, b, c, d, e) = spec.extract()?;
                ((a, b, c, d, e, false), (0, false, false, false))
            }
        };
        let (unit, must_fill, always_terminated, sized) = flags;
        let tag_unit = pk::TagUnit::from_code(unit).ok_or_else(|| {
            PyValueError::new_err(format!(
                "a string spec's size tag unit is {unit}; expected 0 \
                 (bytes), 1 (bits) or 2 (characters)"
            ))
        })?;
        Ok(Self {
            fixed,
            max_bits,
            term: if term.is_none() {
                None
            } else {
                Some(bytes_of(&term)?)
            },
            tag,
            tag_little,
            charset: charset(&cs)?,
            tag_unit,
            must_fill,
            always_terminated,
            sized,
        })
    }

    /// Gives the runtime's layout.
    ///
    /// # Returns
    ///
    /// The layout, borrowing the terminator.
    fn get(&self) -> pk::StringSpec<'_> {
        pk::StringSpec {
            fixed_bits: self.fixed,
            max_bits: self.max_bits,
            terminator: self.term.as_deref(),
            size_tag_bits: self.tag,
            tag_little: self.tag_little,
            charset: self.charset,
            tag_unit: self.tag_unit,
            must_fill: self.must_fill,
            always_terminated: self.always_terminated,
            sized: self.sized,
        }
    }
}

/// Gives a Python string's text.
///
/// # Arguments
///
/// * `s`     - The string.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The text.
///
/// # Errors
///
/// `TypeError` if `s` isn't a string, and `PacketError` `InvalidString`
/// if it has characters no encoding holds (lone surrogates).
fn text<'a>(
    s: &'a Bound<'_, PyAny>,
    field: &Bound<'_, PyAny>,
) -> PyResult<&'a str> {
    s.cast::<PyString>()?
        .to_str()
        .map_err(|_| raise("InvalidString", field))
}

/// Gives the bytes in one code unit of a string encoding.
///
/// # Arguments
///
/// * `charset` - The XTCE string encoding.
///
/// # Returns
///
/// The bytes.
///
/// # Errors
///
/// `ValueError` for a name that isn't one.
#[pyfunction]
fn code_unit(charset: &str) -> PyResult<usize> {
    Ok(self::charset(charset)?.unit())
}

/// Decodes a string's bytes: XTCE's UTF-16 and UTF-32 must start with a
/// byte order mark, and the rest is in the byte order it gives.
///
/// # Arguments
///
/// * `b`       - The bytes.
/// * `charset` - The XTCE string encoding.
/// * `field`   - The field's name, for errors.
///
/// # Returns
///
/// The string.
///
/// # Errors
///
/// `PacketError` `InvalidString` if the bytes aren't valid, or lack a
/// byte order mark the encoding requires.
#[pyfunction]
fn decode_text(
    b: &Bound<'_, PyAny>,
    charset: &str,
    field: &Bound<'_, PyAny>,
) -> PyResult<String> {
    pk::decode_string(self::charset(charset)?, &bytes_of(b)?, F).or_raise(field)
}

/// Encodes a string's bytes, a byte order mark first where the encoding
/// has one.
///
/// # Arguments
///
/// * `s`       - The string.
/// * `charset` - The XTCE string encoding.
/// * `field`   - The field's name, for errors.
///
/// # Returns
///
/// The bytes.
///
/// # Errors
///
/// `PacketError` `InvalidString` if the encoding can't hold a character.
#[pyfunction]
fn encode_text<'py>(
    s: &Bound<'py, PyAny>,
    charset: &str,
    field: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyBytes>> {
    let s = text(s, field)?;
    let b = pk::encode_string(self::charset(charset)?, s, F).or_raise(field)?;
    Ok(PyBytes::new(field.py(), &b))
}

/// Gives the layout of a string whose size another field gives: exactly
/// a number of bytes, marked as sized so (see `pk::StringSpec::sized`).
///
/// # Arguments
///
/// * `spec` - The string's layout, as `read_string` takes it.
/// * `n`    - The bytes.
///
/// # Returns
///
/// The layout.
///
/// # Errors
///
/// `TypeError` or `ValueError` for a malformed layout.
#[pyfunction]
fn sized<'py>(
    spec: &Bound<'py, PyAny>,
    n: usize,
) -> PyResult<Bound<'py, PyTuple>> {
    let s = Spec::from_py(spec)?;
    let s = s.get().sized(n);
    let mut items = vec![
        s.fixed_bits.into_pyobject(spec.py())?.into_any(),
        s.max_bits.into_pyobject(spec.py())?.into_any(),
    ];
    // The terminator, size tag and charset as given, then every flag, the
    // last whether another value gives the size.
    for i in 2..5 {
        items.push(spec.get_item(i)?);
    }
    let py = spec.py();
    let flags = [s.tag_little, s.must_fill, s.always_terminated, s.sized];
    items.push(flags[0].into_pyobject(py)?.to_owned().into_any());
    items.push((s.tag_unit as i32).into_pyobject(py)?.into_any());
    for f in &flags[1..] {
        items.push(f.into_pyobject(py)?.to_owned().into_any());
    }
    PyTuple::new(py, items)
}

/// Reads a string.
///
/// # Arguments
///
/// * `r`     - The reader.
/// * `spec`  - `(fixed_bits, max_bits, terminator, size_tag_bits,
///             charset)`: the field's size in bits or None if it varies,
///             the most bits it may take, the terminator's bytes or None,
///             the size tag's bits, and the XTCE string encoding.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The string.
///
/// # Errors
///
/// `PacketError` `Truncated` if the packet ends first, `TooLong` if the
/// string passes its size, `InvalidString` if its bytes aren't valid.
#[pyfunction]
fn read_string(
    r: &Bound<'_, Reader>,
    spec: &Bound<'_, PyAny>,
    field: &Bound<'_, PyAny>,
) -> PyResult<String> {
    let s = Spec::from_py(spec)?;
    let mut r = r.try_borrow_mut()?;
    r.with(|r| pk::read_string(r, &s.get(), F)).or_raise(field)
}

/// Writes a string, as `read_string` reads it.
///
/// # Arguments
///
/// * `w`     - The writer.
/// * `spec`  - The string's layout, as `read_string` takes it.
/// * `s`     - The string.
/// * `field` - The field's name, for errors.
///
/// # Errors
///
/// `PacketError` `InvalidString` if the encoding can't hold it or it
/// holds the terminator, `TooLong` if it doesn't fit.
#[pyfunction]
fn write_string(
    w: &Bound<'_, Writer>,
    spec: &Bound<'_, PyAny>,
    s: &Bound<'_, PyAny>,
    field: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let s = text(s, field)?;
    let sp = Spec::from_py(spec)?;
    let py = w.py();
    w.try_borrow_mut()?
        .with(py, |w| pk::write_string(w, &sp.get(), s, F))?
        .or_raise(field)
}

/// Writes binary data of a fixed size.
///
/// # Arguments
///
/// * `w`     - The writer.
/// * `b`     - The data.
/// * `n`     - Its size in bytes.
/// * `field` - The field's name, for errors.
///
/// # Errors
///
/// `PacketError` `TooLong` if it is longer, `OutOfRange` if shorter.
#[pyfunction]
fn write_binary(
    w: &Bound<'_, Writer>,
    b: &Bound<'_, PyAny>,
    n: usize,
    field: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let b = bytes_of(b)?;
    let py = w.py();
    w.try_borrow_mut()?
        .with(py, |w| pk::write_binary(w, &b, n, F))?
        .or_raise(field)
}

/// Writes binary data that takes the rest of the packet (the Yamcs
/// reading of a SizeInBits of -1): all of it, which ends the packet.
///
/// # Arguments
///
/// * `w`     - The writer.
/// * `b`     - The data.
/// * `max_`  - The most bytes it may take.
/// * `field` - The field's name, for errors.
///
/// # Errors
///
/// `PacketError` `TooLong` if it is more than `max_` bytes.
#[pyfunction]
fn write_rest(
    w: &Bound<'_, Writer>,
    b: &Bound<'_, PyAny>,
    max_: usize,
    field: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let b = bytes_of(b)?;
    let py = w.py();
    w.try_borrow_mut()?
        .with(py, |w| pk::write_rest(w, &b, max_, F))?
        .or_raise(field)
}

/// Writes binary data of a fixed size in bits, held right-aligned: its
/// first byte has zeros above the bits that don't make a whole byte.
///
/// # Arguments
///
/// * `w`     - The writer.
/// * `b`     - The data, in `(bits + 7) // 8` bytes.
/// * `bits`  - Its size in bits.
/// * `field` - The field's name, for errors.
///
/// # Errors
///
/// `PacketError` `TooLong` if it is longer, `OutOfRange` if shorter or if
/// a bit above the field's bits is set.
#[pyfunction]
fn write_binary_bits(
    w: &Bound<'_, Writer>,
    b: &Bound<'_, PyAny>,
    bits: usize,
    field: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let b = bytes_of(b)?;
    let py = w.py();
    w.try_borrow_mut()?
        .with(py, |w| pk::write_binary_bits(w, &b, bits, F))?
        .or_raise(field)
}

/// Decodes the string a string field encoded as binary holds.
///
/// # Arguments
///
/// * `b`     - All of the field's bytes, which must be UTF-8.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The string.
///
/// # Errors
///
/// `PacketError` `InvalidString` if the bytes aren't UTF-8.
#[pyfunction]
fn string_from_bytes(
    b: &Bound<'_, PyAny>,
    field: &Bound<'_, PyAny>,
) -> PyResult<String> {
    pk::string_from_bytes(bytes_of(b)?.to_vec(), F).or_raise(field)
}

/// Decodes a boolean encoded as one of two strings.
///
/// # Arguments
///
/// * `s`     - The string read.
/// * `one`   - The string for True.
/// * `zero`  - The string for False.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The boolean.
///
/// # Errors
///
/// `PacketError` `OutOfRange` for any other string.
#[pyfunction]
fn bool_from_string(
    s: &str,
    one: &str,
    zero: &str,
    field: &Bound<'_, PyAny>,
) -> PyResult<bool> {
    pk::bool_from_string(s, one, zero, F).or_raise(field)
}

/// Formats a double in the shortest form that reads back the same, as
/// every runtime does.
///
/// # Arguments
///
/// * `v` - The value.
///
/// # Returns
///
/// Its text: `NaN`, `INF`, `-INF`, or the shortest digits.
#[pyfunction]
pub(crate) fn f_double(v: f64) -> String {
    let mut s = String::new();
    tcsxtce::value::format_double(v, &mut s);
    s
}

/// Writes a string as every runtime describes it.
///
/// # Arguments
///
/// * `s` - The string.
///
/// # Returns
///
/// `s` in double quotes, with double quotes and backslashes escaped by a
/// backslash and control characters as a backslash, `x` and two hex
/// digits.
#[pyfunction]
fn describe_str(s: &str) -> String {
    let mut out = String::new();
    // Writing to a String can't fail.
    let _ = pk::describe_str(s, &mut out);
    out
}

/// Writes bytes as every runtime describes them.
///
/// # Arguments
///
/// * `b` - The bytes.
///
/// # Returns
///
/// `0x` and two hex digits for each byte.
///
/// # Errors
///
/// `TypeError` if `b` isn't bytes-like.
#[pyfunction]
fn describe_bytes(b: &Bound<'_, PyAny>) -> PyResult<String> {
    let mut out = String::new();
    // Writing to a String can't fail.
    let _ = pk::describe_bytes(&bytes_of(b)?, &mut out);
    Ok(out)
}

/// Compares the canonical text of the value a packet holds of a constant
/// parameter with that of its current value, its initialValue, as
/// generated code checks it under `--resolve-open
/// constant-changed:runtime-error` (undefined 176).
///
/// # Arguments
///
/// * `expected` - The canonical text of the initialValue.
/// * `text`     - The canonical text of the packet's value.
///
/// # Returns
///
/// `None` if they are the same, else the start of `text` as the error
/// `Changed` holds it: what every runtime keeps of it.
#[pyfunction]
fn changed_text(expected: &str, text: &str) -> Option<String> {
    let mut same = pk::SameText::new(expected);
    // Writing to a SameText never fails.
    let _ = core::fmt::Write::write_str(&mut same, text);
    same.changed().map(|f| f.as_str().to_string())
}

/// Adds the functions to the module.
///
/// # Arguments
///
/// * `m` - The module.
///
/// # Errors
///
/// Fails if one can't be added.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(code_unit, m)?)?;
    m.add_function(wrap_pyfunction!(decode_text, m)?)?;
    m.add_function(wrap_pyfunction!(encode_text, m)?)?;
    m.add_function(wrap_pyfunction!(sized, m)?)?;
    m.add_function(wrap_pyfunction!(read_string, m)?)?;
    m.add_function(wrap_pyfunction!(write_string, m)?)?;
    m.add_function(wrap_pyfunction!(write_binary, m)?)?;
    m.add_function(wrap_pyfunction!(write_rest, m)?)?;
    m.add_function(wrap_pyfunction!(write_binary_bits, m)?)?;
    m.add_function(wrap_pyfunction!(string_from_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(bool_from_string, m)?)?;
    m.add_function(wrap_pyfunction!(f_double, m)?)?;
    m.add_function(wrap_pyfunction!(describe_str, m)?)?;
    m.add_function(wrap_pyfunction!(describe_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(changed_text, m)?)?;
    Ok(())
}
