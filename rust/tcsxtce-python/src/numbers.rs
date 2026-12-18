//! Integers and floats: Python's integers of any size as the runtime's,
//! and the runtime's encodings of them.

use pyo3::exceptions::{PyOverflowError, PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict, PyFloat, PyInt};
use pyo3::IntoPyObjectExt;

use tcsxtce::packet as pk;
use tcsxtce::packet::{IntEncoding, Rounding};

use crate::{raise, OrRaise, F};

/// Checks that an integer encoding is within tcs-xtce's limit of 128
/// bits.
///
/// # Arguments
///
/// * `bits` - The encoding's bits.
///
/// # Errors
///
/// `OverflowError` for more than 128 bits.
fn check_wide(bits: u32) -> PyResult<()> {
    if bits > pk::MAX_INT_BITS {
        return Err(PyOverflowError::new_err(format!(
            "an integer encoding of {bits} bits; tcs-xtce holds integers of \
             at most 128 bits, a limitation of its own (see Limitations in \
             its manual)"
        )));
    }
    Ok(())
}

/// Gives the bytes that hold a number of bits.
///
/// # Arguments
///
/// * `bits` - The bits.
///
/// # Returns
///
/// The bytes.
fn bytes_for(bits: u32) -> usize {
    bits.div_ceil(8) as usize
}

/// Makes the keyword arguments of `int.to_bytes` and `int.from_bytes`.
///
/// # Arguments
///
/// * `py`     - The Python interpreter.
/// * `signed` - Whether the integer is two's complement.
///
/// # Returns
///
/// `{"signed": signed}`.
///
/// # Errors
///
/// Fails if Python can't make it.
fn signed_kw(py: Python<'_>, signed: bool) -> PyResult<Bound<'_, PyDict>> {
    let kw = PyDict::new(py);
    kw.set_item("signed", signed)?;
    Ok(kw)
}

/// Gives a Python integer's little-endian bytes.
///
/// # Arguments
///
/// * `v`      - The integer.
/// * `n`      - How many bytes.
/// * `signed` - Whether they are two's complement.
///
/// # Returns
///
/// The bytes, or `None` if `n` bytes don't hold it.
///
/// # Errors
///
/// `TypeError` if `v` isn't an integer.
fn le_bytes(
    v: &Bound<'_, PyAny>,
    n: usize,
    signed: bool,
) -> PyResult<Option<Vec<u8>>> {
    let py = v.py();
    match v.call_method(
        "to_bytes",
        (n, "little"),
        Some(&signed_kw(py, signed)?),
    ) {
        Ok(b) => Ok(Some(b.cast::<PyBytes>()?.as_bytes().to_vec())),
        Err(e) if e.is_instance_of::<PyOverflowError>(py) => Ok(None),
        Err(e) => Err(e),
    }
}

/// Makes a Python integer of little-endian bytes.
///
/// # Arguments
///
/// * `py`     - The Python interpreter.
/// * `b`      - The bytes.
/// * `signed` - Whether they are two's complement.
///
/// # Returns
///
/// The integer.
///
/// # Errors
///
/// Fails if Python can't make it.
pub(crate) fn int_from_le<'py>(
    py: Python<'py>,
    b: &[u8],
    signed: bool,
) -> PyResult<Bound<'py, PyAny>> {
    py.get_type::<PyInt>().call_method(
        "from_bytes",
        (PyBytes::new(py, b), "little"),
        Some(&signed_kw(py, signed)?),
    )
}

/// Makes a Python object of a Rust value.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
/// * `v`  - The value.
///
/// # Returns
///
/// The object.
///
/// # Errors
///
/// Fails if Python can't make it.
fn py_of<'py, T: IntoPyObjectExt<'py>>(
    py: Python<'py>,
    v: T,
) -> PyResult<Bound<'py, PyAny>> {
    v.into_bound_py_any(py)
}

/// Gives the low bits of a Python integer, as Python's `&` does for one
/// of any size or sign.
///
/// # Arguments
///
/// * `v`    - The integer.
/// * `bits` - How many bits, at most 64.
///
/// # Returns
///
/// The bits.
///
/// # Errors
///
/// `TypeError` if `v` isn't an integer.
pub(crate) fn low_u64(v: &Bound<'_, PyAny>, bits: u32) -> PyResult<u64> {
    let mask = u64::MAX.checked_shr(64 - bits).unwrap_or(0);
    if let Ok(x) = v.extract::<u64>() {
        return Ok(x & mask);
    }
    if let Ok(x) = v.extract::<i64>() {
        return Ok(x as u64 & mask);
    }
    Ok(v.bitand(u64::MAX)?.extract::<u64>()? & mask)
}

/// Gives the low bits of a Python integer, as `low_u64` does, up to 128.
///
/// # Arguments
///
/// * `v`    - The integer.
/// * `bits` - How many bits, at most 128.
///
/// # Returns
///
/// The bits.
///
/// # Errors
///
/// `TypeError` if `v` isn't an integer.
pub(crate) fn low_u128(v: &Bound<'_, PyAny>, bits: u32) -> PyResult<u128> {
    let mask = u128::MAX.checked_shr(128 - bits).unwrap_or(0);
    if let Ok(x) = v.extract::<u64>() {
        return Ok(u128::from(x) & mask);
    }
    Ok(v.bitand(u128::MAX)?.extract::<u128>()? & mask)
}

/// Gives the low bits of a Python integer of any size, as `low_u64`
/// does, in little-endian bytes.
///
/// # Arguments
///
/// * `v`    - The integer.
/// * `bits` - How many bits.
///
/// # Returns
///
/// The bits, in as many bytes as hold them.
///
/// # Errors
///
/// `TypeError` if `v` isn't an integer.
pub(crate) fn low_bits(v: &Bound<'_, PyAny>, bits: u32) -> PyResult<Vec<u8>> {
    let py = v.py();
    let mask = 1u8.into_pyobject(py)?.lshift(bits)?.sub(1u8)?;
    let low = v.bitand(mask)?;
    Ok(le_bytes(&low, bytes_for(bits), false)?.unwrap_or_default())
}

/// Gives a value as a Python integer, as `int(v)` does: integers, and the
/// `IntEnum` and `bool` values that are integers, as they are.
///
/// # Arguments
///
/// * `v` - The value.
///
/// # Returns
///
/// The integer.
///
/// # Errors
///
/// What `int(v)` raises.
fn as_int<'py>(v: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    if v.is_instance_of::<PyInt>() {
        return Ok(v.clone());
    }
    v.py().get_type::<PyInt>().call1((v,))
}

/// Looks up an integer encoding by its XTCE name.
///
/// # Arguments
///
/// * `enc` - The name.
///
/// # Returns
///
/// The encoding.
///
/// # Errors
///
/// `ValueError` for a name that isn't one.
fn encoding(enc: &str) -> PyResult<IntEncoding> {
    IntEncoding::from_name(enc).ok_or_else(|| {
        PyValueError::new_err(format!("{enc:?} is not an integer encoding"))
    })
}

/// Gives the runtime's rounding of the mode generated code gives.
///
/// # Arguments
///
/// * `mode` - `ROUND_HALF_AWAY`, `ROUND_HALF_UP`, `ROUND_TRUNC` or
///            `ROUND_HALF_EVEN`.
///
/// # Returns
///
/// The rounding.
///
/// # Errors
///
/// `ValueError` for any other mode.
pub(crate) fn rounding(mode: u8) -> PyResult<Rounding> {
    match mode {
        0 => Ok(Rounding::HalfAway),
        1 => Ok(Rounding::HalfUp),
        2 => Ok(Rounding::Trunc),
        3 => Ok(Rounding::HalfEven),
        _ => Err(PyValueError::new_err(format!("{mode} is not a rounding"))),
    }
}

/// Makes a Python integer of a whole double.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
/// * `x`  - The double, a whole number.
///
/// # Returns
///
/// The integer.
///
/// # Errors
///
/// `OverflowError` for an infinity and `ValueError` for NaN, as `int`
/// raises.
fn whole<'py>(py: Python<'py>, x: f64) -> PyResult<Bound<'py, PyAny>> {
    if x.abs() < 9.2e18 {
        return py_of(py, x as i64);
    }
    py.get_type::<PyInt>().call1((PyFloat::new(py, x),))
}

/// Converts a raw field to its value.
///
/// # Arguments
///
/// * `raw`  - The raw field.
/// * `bits` - Its size in bits.
/// * `enc`  - Its integer encoding, as in the XTCE schema.
///
/// # Returns
///
/// The value; for `unsigned`, `raw` itself.
///
/// # Errors
///
/// `ValueError` for an encoding there is none of, and `TypeError` if
/// `raw` isn't an integer.
#[pyfunction]
fn to_signed<'py>(
    raw: &Bound<'py, PyAny>,
    bits: u32,
    enc: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let py = raw.py();
    let enc = encoding(enc)?;
    if enc == IntEncoding::Unsigned {
        return Ok(raw.clone());
    }
    if bits <= 64 {
        return py_of(py, pk::to_signed(low_u64(raw, bits)?, bits, enc));
    }
    check_wide(bits)?;
    py_of(py, pk::wide_to_signed(low_u128(raw, bits)?, bits, enc))
}

/// Converts a value to its raw field, checking that it fits.
///
/// # Arguments
///
/// * `v`     - The value: an integer, or what `int` takes.
/// * `bits`  - The field's size in bits.
/// * `enc`   - Its integer encoding, as in the XTCE schema.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The raw field.
///
/// # Errors
///
/// `PacketError` `OutOfRange` if the encoding can't hold the value.
#[pyfunction]
fn from_signed<'py>(
    v: &Bound<'py, PyAny>,
    bits: u32,
    enc: &str,
    field: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let py = v.py();
    let enc = encoding(enc)?;
    let v = as_int(v)?;
    if enc == IntEncoding::Unsigned {
        return from_unsigned_int(&v, bits, field);
    }
    if bits <= 64 {
        let Ok(x) = v.extract::<i64>() else {
            return Err(raise("OutOfRange", field));
        };
        return py_of(py, pk::from_signed(x, bits, enc, F).or_raise(field)?);
    }
    check_wide(bits)?;
    let Ok(x) = v.extract::<i128>() else {
        return Err(raise("OutOfRange", field));
    };
    py_of(py, pk::wide_from_signed(x, bits, enc, F).or_raise(field)?)
}

/// Checks that an unsigned field holds a value.
///
/// # Arguments
///
/// * `v`     - The value: an integer, or what `int` takes.
/// * `bits`  - The field's size in bits.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The value, as an integer.
///
/// # Errors
///
/// `PacketError` `OutOfRange` unless it is from 0 to 2**bits - 1.
#[pyfunction]
fn from_unsigned<'py>(
    v: &Bound<'py, PyAny>,
    bits: u32,
    field: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    from_unsigned_int(&as_int(v)?, bits, field)
}

/// Checks that an unsigned field holds an integer, as `from_unsigned`
/// does.
///
/// # Arguments
///
/// * `v`     - The integer.
/// * `bits`  - The field's size in bits.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The integer.
///
/// # Errors
///
/// `PacketError` `OutOfRange` unless it is from 0 to 2**bits - 1.
fn from_unsigned_int<'py>(
    v: &Bound<'py, PyAny>,
    bits: u32,
    field: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let py = v.py();
    if bits <= 64 {
        let Ok(x) = v.extract::<u64>() else {
            return Err(raise("OutOfRange", field));
        };
        return py_of(py, pk::from_unsigned(x, bits, F).or_raise(field)?);
    }
    check_wide(bits)?;
    let Ok(x) = v.extract::<u128>() else {
        return Err(raise("OutOfRange", field));
    };
    py_of(py, pk::wide_from_unsigned(x, bits, F).or_raise(field)?)
}

/// Gives an integer as a double, as the runtime converts it.
///
/// # Arguments
///
/// * `v` - The integer, of any size, or a float.
///
/// # Returns
///
/// The nearest double, ties to even, or an infinity past the largest.
///
/// # Errors
///
/// `TypeError` if `v` is neither.
#[pyfunction]
pub(crate) fn int_float(v: &Bound<'_, PyAny>) -> PyResult<f64> {
    if let Ok(x) = v.extract::<i64>() {
        return Ok(x as f64);
    }
    if let Ok(x) = v.extract::<u64>() {
        return Ok(x as f64);
    }
    if !v.is_instance_of::<PyInt>() {
        return v.extract::<f64>();
    }
    if let Ok(x) = v.extract::<i128>() {
        return Ok(x as f64);
    }
    if let Ok(x) = v.extract::<u128>() {
        return Ok(x as f64);
    }
    // Wider still: Python's float() rounds it the same way, to the
    // nearest, ties to even, and raises past the largest double.
    match v.call_method0("__float__") {
        Ok(x) => x.extract::<f64>(),
        Err(e) if e.is_instance_of::<PyOverflowError>(v.py()) => {
            Ok(if v.lt(0u8)? {
                f64::NEG_INFINITY
            } else {
                f64::INFINITY
            })
        }
        Err(e) => Err(e),
    }
}

/// Gives a raw field's value as a double.
///
/// # Arguments
///
/// * `raw`  - The raw field.
/// * `bits` - Its size in bits.
/// * `enc`  - Its integer encoding, as in the XTCE schema.
///
/// # Returns
///
/// Its value, as `int_float` converts it.
///
/// # Errors
///
/// `ValueError` for an encoding there is none of.
#[pyfunction]
fn int_to_float(raw: &Bound<'_, PyAny>, bits: u32, enc: &str) -> PyResult<f64> {
    let enc = encoding(enc)?;
    if bits <= 64 {
        return Ok(pk::int_to_f64(low_u64(raw, bits)?, bits, enc));
    }
    check_wide(bits)?;
    Ok(pk::wide_int_to_f64(low_u128(raw, bits)?, bits, enc))
}

/// Decodes a BCD field.
///
/// # Arguments
///
/// * `raw`    - The raw field.
/// * `bits`   - Its size in bits.
/// * `packed` - Whether it is packed BCD.
/// * `field`  - Its name, for errors.
///
/// # Returns
///
/// The value.
///
/// # Errors
///
/// `PacketError` `InvalidValue` for a digit above 9.
#[pyfunction]
fn bcd_decode<'py>(
    raw: &Bound<'py, PyAny>,
    bits: u32,
    packed: bool,
    field: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let py = raw.py();
    if bits <= 64 {
        let v = pk::bcd_decode(low_u64(raw, bits)?, bits, packed, F);
        return py_of(py, v.or_raise(field)?);
    }
    check_wide(bits)?;
    let r = low_u128(raw, bits)?;
    py_of(py, pk::wide_bcd_decode(r, bits, packed, F).or_raise(field)?)
}

/// Encodes a value as a BCD field, as `bcd_decode` decodes it.
///
/// # Arguments
///
/// * `v`      - The value: an integer, or what `int` takes.
/// * `bits`   - The field's size in bits.
/// * `packed` - Whether it is packed BCD.
/// * `field`  - Its name, for errors.
///
/// # Returns
///
/// The raw field.
///
/// # Errors
///
/// `PacketError` `OutOfRange` unless `v` is from 0 to the most the
/// field's digits hold.
#[pyfunction]
fn bcd_encode<'py>(
    v: &Bound<'py, PyAny>,
    bits: u32,
    packed: bool,
    field: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let py = v.py();
    let v = as_int(v)?;
    if bits <= 64 {
        let Ok(x) = v.extract::<u64>() else {
            return Err(raise("OutOfRange", field));
        };
        return py_of(py, pk::bcd_encode(x, bits, packed, F).or_raise(field)?);
    }
    check_wide(bits)?;
    let Ok(x) = v.extract::<u128>() else {
        return Err(raise("OutOfRange", field));
    };
    py_of(py, pk::wide_bcd_encode(x, bits, packed, F).or_raise(field)?)
}

/// Rounds a value to an integer.
///
/// # Arguments
///
/// * `py`       - The Python interpreter.
/// * `x`        - The value, finite.
/// * `mode`     - How: `ROUND_HALF_AWAY`, `ROUND_HALF_UP`, `ROUND_TRUNC`
///                or `ROUND_HALF_EVEN`.
/// * `unsigned` - Whether the integer is unsigned, which makes a negative
///                value 0 with `ROUND_HALF_UP`: true only where a decoded
///                value is rounded, never where a raw value is encoded.
///
/// # Returns
///
/// The integer.
///
/// # Errors
///
/// `OverflowError` or `ValueError` for a value that isn't finite.
#[pyfunction]
fn rounded(
    py: Python<'_>,
    x: f64,
    mode: u8,
    unsigned: bool,
) -> PyResult<Bound<'_, PyAny>> {
    whole(py, pk::rounded(x, rounding(mode)?, unsigned))
}

/// Rounds an engineering value to a raw integer field of at most 64
/// bits.
///
/// # Arguments
///
/// * `x`     - The value, after any inverse calibrator.
/// * `bits`  - The field's size in bits.
/// * `enc`   - Its integer encoding, as in the XTCE schema.
/// * `field` - Its name, for errors.
/// * `mode`  - How it is rounded (see `rounded`).
///
/// # Returns
///
/// The raw field.
///
/// # Errors
///
/// `PacketError` `OutOfRange` unless the field holds the value rounded;
/// for an unsigned field, under every rounding, if it rounds below 0.
#[pyfunction]
#[pyo3(signature = (x, bits, enc, field, mode = 0))]
fn float_to_int(
    x: f64,
    bits: u32,
    enc: &str,
    field: &Bound<'_, PyAny>,
    mode: u8,
) -> PyResult<u64> {
    pk::f64_to_int(x, bits, encoding(enc)?, F, rounding(mode)?).or_raise(field)
}

/// Rounds an engineering value to a raw integer field of more than 64
/// bits.
///
/// # Arguments
///
/// * `x`     - The value, after any inverse calibrator.
/// * `bits`  - The field's size in bits.
/// * `enc`   - Its integer encoding, as in the XTCE schema.
/// * `field` - Its name, for errors.
/// * `mode`  - How it is rounded (see `rounded`).
///
/// # Returns
///
/// The raw field.
///
/// # Errors
///
/// `PacketError` `OutOfRange` unless the field holds the value rounded.
#[pyfunction]
#[pyo3(signature = (x, bits, enc, field, mode = 0))]
fn float_to_wide<'py>(
    x: f64,
    bits: u32,
    enc: &str,
    field: &Bound<'py, PyAny>,
    mode: u8,
) -> PyResult<Bound<'py, PyAny>> {
    let (enc, mode) = (encoding(enc)?, rounding(mode)?);
    check_wide(bits)?;
    let r = pk::f64_to_wide(x, bits, enc, F, mode).or_raise(field)?;
    py_of(field.py(), r)
}

/// Rounds a calibrated value to an integer in a range.
///
/// # Arguments
///
/// * `y`     - The value.
/// * `lo`    - The smallest integer allowed; one of 0 or more is
///             unsigned.
/// * `lim`   - The integer after the largest allowed.
/// * `field` - The field's name, for errors.
/// * `mode`  - How it is rounded (see `rounded`).
///
/// # Returns
///
/// The integer.
///
/// # Errors
///
/// `PacketError` `OutOfRange` if it is not finite or out of range.
#[pyfunction]
#[pyo3(signature = (y, lo, lim, field, mode = 0))]
fn round_to_int<'py>(
    y: f64,
    lo: f64,
    lim: f64,
    field: &Bound<'py, PyAny>,
    mode: u8,
) -> PyResult<Bound<'py, PyAny>> {
    let r = pk::round_to_int(y, lo, lim, F, rounding(mode)?).or_raise(field)?;
    whole(field.py(), r)
}

/// Gives the value of the bits of a binary32 or binary64 float.
///
/// # Arguments
///
/// * `raw`  - The raw field.
/// * `bits` - 32, or 64.
///
/// # Returns
///
/// The value.
#[pyfunction]
fn float_from_raw(raw: u64, bits: u32) -> f64 {
    pk::float_from_raw(raw, bits)
}

/// Gives the bits of a binary32 or binary64 float.
///
/// # Arguments
///
/// * `v`    - The value; a binary32 too large for its range rounds to
///            infinity.
/// * `bits` - 32, or 64.
///
/// # Returns
///
/// The raw field.
#[pyfunction]
fn float_to_raw(v: f64, bits: u32) -> u64 {
    pk::float_to_raw(v, bits)
}

/// Refuses a finite value that an IEEE 754 encoding would hold as an
/// infinity, as `--resolve-open float-overflow:reject` refuses it.
///
/// # Arguments
///
/// * `x`     - The value, as it is to be encoded.
/// * `bits`  - The IEEE encoding's size in bits.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The value, unchanged.
///
/// # Errors
///
/// `PacketError` `OutOfRange`, if `x` is finite and the encoding holds it
/// as an infinity.
#[pyfunction]
fn float_fit(x: f64, bits: u32, field: &Bound<'_, PyAny>) -> PyResult<f64> {
    pk::float_fit(x, bits, F).or_raise(field)
}

/// Looks up a float encoding by its name.
///
/// # Arguments
///
/// * `fmt` - `IEEE754`, `MILSTD_1750A`, `DEC`, `IBM` or `TI`.
///
/// # Returns
///
/// The format.
///
/// # Errors
///
/// `ValueError` for any other name.
fn float_format(fmt: &str) -> PyResult<pk::FloatFormat> {
    pk::FloatFormat::from_name(fmt).ok_or_else(|| {
        PyValueError::new_err(format!("{fmt:?} is not a float encoding"))
    })
}

/// Reads an integer type's value held as text, in the lexical form of
/// `xs:integer` (`--resolve-open number-text:decimal-text`).
///
/// # Arguments
///
/// * `text`   - The text, all of it the number.
/// * `bits`   - The type's size in bits, 1 to 64.
/// * `signed` - Whether the type is signed.
/// * `field`  - The field's name, for errors.
///
/// # Returns
///
/// The value.
///
/// # Errors
///
/// `PacketError` `InvalidValue` if the text isn't of that form, and
/// `OutOfRange` if the type can't hold its value.
#[pyfunction]
fn int_from_text(
    text: &str,
    bits: u32,
    signed: bool,
    field: &Bound<'_, PyAny>,
) -> PyResult<i128> {
    pk::int_from_text(text.as_bytes(), bits, signed, F).or_raise(field)
}

/// Reads a float type's value held as text, in the lexical form of
/// `xs:double` (`--resolve-open number-text:decimal-text`).
///
/// # Arguments
///
/// * `text`  - The text, all of it the number.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The value.
///
/// # Errors
///
/// `PacketError` `InvalidValue` if the text isn't of that form, and
/// `OutOfRange` if it is a finite number too large for a double.
#[pyfunction]
fn float_from_text(text: &str, field: &Bound<'_, PyAny>) -> PyResult<f64> {
    pk::float_from_text(text.as_bytes(), F).or_raise(field)
}

/// Writes an integer type's value as text, in the canonical form of
/// `xs:integer`.
///
/// # Arguments
///
/// * `v`      - The value.
/// * `bits`   - The type's size in bits, 1 to 64.
/// * `signed` - Whether the type is signed.
/// * `field`  - The field's name, for errors.
///
/// # Returns
///
/// The text.
///
/// # Errors
///
/// `PacketError` `OutOfRange` if the type can't hold the value.
#[pyfunction]
fn int_to_text(
    v: &Bound<'_, PyAny>,
    bits: u32,
    signed: bool,
    field: &Bound<'_, PyAny>,
) -> PyResult<String> {
    let Ok(v) = v.extract::<i128>() else {
        return Err(raise("OutOfRange", field));
    };
    let mut buf = [0u8; pk::NUMBER_TEXT_MAX];
    let text = pk::int_to_text(v, bits, signed, F, &mut buf).or_raise(field)?;
    Ok(text.to_string())
}

/// Writes a float type's value as text, in the canonical form of
/// `xs:double`.
///
/// # Arguments
///
/// * `x` - The value.
///
/// # Returns
///
/// The text.
#[pyfunction]
fn float_to_text(x: f64) -> String {
    let mut buf = [0u8; pk::NUMBER_TEXT_MAX];
    pk::float_to_text(x, &mut buf).to_string()
}

/// Decodes a float field.
///
/// # Arguments
///
/// * `fmt`   - The XTCE encoding: `IEEE754` (16, 32, 64, 80 or 128 bits),
///             `MILSTD_1750A` (32 or 48), `DEC` (32 or 64), `IBM` (32, 64
///             or 128) or `TI` (16, 32 or 40).
/// * `bits`  - The field's size in bits.
/// * `raw`   - The raw field.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The value, rounded to the nearest double.
///
/// # Errors
///
/// `PacketError` `InvalidValue` for a DEC reserved operand; `OutOfRange`
/// for a finite 80- or 128-bit IEEE value beyond a double's range.
#[pyfunction]
fn float_decode(
    fmt: &str,
    bits: u32,
    raw: &Bound<'_, PyAny>,
    field: &Bound<'_, PyAny>,
) -> PyResult<f64> {
    let raw = low_u128(raw, bits.min(128))?;
    pk::float_decode(float_format(fmt)?, bits, raw, F).or_raise(field)
}

/// Encodes a float field, as `float_decode` reads it.
///
/// # Arguments
///
/// * `fmt`   - The XTCE encoding, as for `float_decode`.
/// * `bits`  - The field's size in bits.
/// * `x`     - The value.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The raw field nearest `x`, ties to even.
///
/// # Errors
///
/// `PacketError` `OutOfRange`, for a format other than IEEE, for values
/// too large for it and for infinities and NaN.
#[pyfunction]
fn float_encode(
    fmt: &str,
    bits: u32,
    x: f64,
    field: &Bound<'_, PyAny>,
) -> PyResult<u128> {
    pk::float_encode(float_format(fmt)?, bits, x, F).or_raise(field)
}

/// Gives a number as a double: an integer as `int_float` converts it.
///
/// # Arguments
///
/// * `x` - The number.
///
/// # Returns
///
/// The double.
///
/// # Errors
///
/// `TypeError` if it isn't a number.
pub(crate) fn number(x: &Bound<'_, PyAny>) -> PyResult<f64> {
    if x.is_instance_of::<PyInt>() {
        return int_float(x);
    }
    x.extract::<f64>()
        .map_err(|_| PyTypeError::new_err("a number"))
}

/// Adds the functions and constants to the module.
///
/// # Arguments
///
/// * `m` - The module.
///
/// # Errors
///
/// Fails if one can't be added.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("ROUND_HALF_AWAY", 0u8)?;
    m.add("ROUND_HALF_UP", 1u8)?;
    m.add("ROUND_TRUNC", 2u8)?;
    m.add("ROUND_HALF_EVEN", 3u8)?;
    m.add_function(wrap_pyfunction!(to_signed, m)?)?;
    m.add_function(wrap_pyfunction!(from_signed, m)?)?;
    m.add_function(wrap_pyfunction!(from_unsigned, m)?)?;
    m.add_function(wrap_pyfunction!(int_float, m)?)?;
    m.add_function(wrap_pyfunction!(int_to_float, m)?)?;
    m.add_function(wrap_pyfunction!(bcd_decode, m)?)?;
    m.add_function(wrap_pyfunction!(bcd_encode, m)?)?;
    m.add_function(wrap_pyfunction!(rounded, m)?)?;
    m.add_function(wrap_pyfunction!(float_to_int, m)?)?;
    m.add_function(wrap_pyfunction!(float_to_wide, m)?)?;
    m.add_function(wrap_pyfunction!(round_to_int, m)?)?;
    m.add_function(wrap_pyfunction!(float_from_raw, m)?)?;
    m.add_function(wrap_pyfunction!(float_to_raw, m)?)?;
    m.add_function(wrap_pyfunction!(float_fit, m)?)?;
    m.add_function(wrap_pyfunction!(float_decode, m)?)?;
    m.add_function(wrap_pyfunction!(float_encode, m)?)?;
    m.add_function(wrap_pyfunction!(int_from_text, m)?)?;
    m.add_function(wrap_pyfunction!(float_from_text, m)?)?;
    m.add_function(wrap_pyfunction!(int_to_text, m)?)?;
    m.add_function(wrap_pyfunction!(float_to_text, m)?)?;
    Ok(())
}
