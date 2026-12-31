//! `tcsxtce._native`: the tcsxtce crate, the packet runtime, for Python.
//!
//! The Python code tcs-xtce generates runs on the `tcsxtce` package,
//! whose modules are thin layers over this one: its bit reader and
//! writer, buffers, batches, alarm monitors and frame synchronizers are
//! the crate's, and so are its integer, float, string, checksum and
//! calibrator functions. Nothing here decides how a packet is laid out;
//! the crate does. What is here turns Python's values into the crate's
//! and back: integers of any size, bytes, the tuples generated code
//! describes strings, checksums and automata with, and the Python
//! functions an application gives for its algorithms.
//!
//! Every class may be shared between threads: each holds only data that
//! is `Send` and `Sync`, and PyO3 checks each use of one.

// Shared between threads by ownership alone.
#![forbid(unsafe_code)]

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::pybacked::PyBackedBytes;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyBytes, PyDict, PyInt, PyMemoryView, PyString, PyTuple};

use tcsxtce::packet as pk;

mod alarms;
mod batch;
mod bits;
mod buffer;
mod calib;
mod format;
mod numbers;
mod scan;
mod streams;
mod strings;

/// The name the runtime is given for the field it reads or writes: it
/// names nothing, since the bridge names the field itself, with Python's
/// string, in the errors it raises.
pub(crate) const F: &str = "";

/// Python's `PacketError`, `tcsxtce.packet.PacketError`, once found.
static PACKET_ERROR: PyOnceLock<Py<PyAny>> = PyOnceLock::new();

/// Makes Python's `PacketError`.
///
/// # Arguments
///
/// * `py`   - The Python interpreter.
/// * `kind` - The error's name, such as `Truncated`.
/// * `what` - The names its message holds: a field, or a container and
///            a criterion.
///
/// # Returns
///
/// The exception, or the one finding the class raised.
pub(crate) fn packet_error(
    py: Python<'_>,
    kind: &str,
    what: &[Bound<'_, PyAny>],
) -> PyErr {
    let made = PACKET_ERROR
        .get_or_try_init(py, || -> PyResult<Py<PyAny>> {
            Ok(py
                .import("tcsxtce.packet")?
                .getattr("PacketError")?
                .unbind())
        })
        .and_then(|class| {
            let mut args = vec![PyString::new(py, kind).into_any()];
            args.extend(what.iter().cloned());
            class.bind(py).call1(PyTuple::new(py, args)?)
        });
    match made {
        Ok(e) => PyErr::from_value(e),
        Err(e) => e,
    }
}

/// Turns the runtime's errors into Python's `PacketError`.
pub(crate) trait OrRaise<T> {
    /// Gives the value, or raises the error naming a field.
    ///
    /// # Arguments
    ///
    /// * `field` - The name the error gives, a Python string.
    ///
    /// # Returns
    ///
    /// The value.
    ///
    /// # Errors
    ///
    /// `PacketError`, of the runtime error's kind.
    fn or_raise(self, field: &Bound<'_, PyAny>) -> PyResult<T>;
}

impl<T> OrRaise<T> for pk::Result<T> {
    fn or_raise(self, field: &Bound<'_, PyAny>) -> PyResult<T> {
        self.map_err(|e| {
            let py = field.py();
            match e {
                // Its message holds the numbers, after an empty second
                // name.
                pk::PacketError::PartWord { .. }
                | pk::PacketError::ShortArray { .. } => {
                    let (first, second) = e.numbers();
                    let what = [
                        field.clone(),
                        PyString::new(py, "").into_any(),
                        PyInt::new(py, first).into_any(),
                        PyInt::new(py, second).into_any(),
                    ];
                    packet_error(py, e.kind(), &what)
                }
                _ => packet_error(py, e.kind(), std::slice::from_ref(field)),
            }
        })
    }
}

/// Raises `PacketError` of a kind about a field.
///
/// # Arguments
///
/// * `kind`  - The error's name.
/// * `field` - The field, a Python string.
///
/// # Returns
///
/// The error, to return.
pub(crate) fn raise(kind: &str, field: &Bound<'_, PyAny>) -> PyErr {
    packet_error(field.py(), kind, std::slice::from_ref(field))
}

/// Takes an integer a Python function answered as the byte the runtime
/// takes, through the runtime's own check, `pk::hook_byte`.
///
/// # Arguments
///
/// * `of`     - What the function was asked.
/// * `answer` - What it answered.
///
/// # Returns
///
/// The byte.
///
/// # Errors
///
/// `ValueError`, with the runtime's message, for an answer below 0 or
/// above 255.
pub(crate) fn hook_byte(of: pk::HookAnswer, answer: i64) -> PyResult<u8> {
    pk::hook_byte(of, answer).map_err(|w| PyValueError::new_err(w.to_string()))
}

/// Gives the bytes of a bytes-like object: `bytes` and `bytearray` as
/// they are, anything else that has the buffer protocol copied.
///
/// # Arguments
///
/// * `o` - The object.
///
/// # Returns
///
/// The bytes.
///
/// # Errors
///
/// `TypeError` if it isn't bytes-like.
pub(crate) fn bytes_of(o: &Bound<'_, PyAny>) -> PyResult<PyBackedBytes> {
    if let Ok(b) = o.extract::<PyBackedBytes>() {
        return Ok(b);
    }
    let copy = PyMemoryView::from(o)?.call_method0("tobytes")?;
    Ok(copy.extract::<PyBackedBytes>()?)
}

/// Gives a memoryview of a copy of bytes, as Python's buffers give views
/// of their contents.
///
/// # Arguments
///
/// * `py`   - The Python interpreter.
/// * `data` - The bytes.
///
/// # Returns
///
/// The view.
///
/// # Errors
///
/// Fails if Python can't make it.
pub(crate) fn view_of<'py>(
    py: Python<'py>,
    data: &[u8],
) -> PyResult<Bound<'py, PyMemoryView>> {
    PyMemoryView::from(PyBytes::new(py, data).as_any())
}

/// Keeps the first exception a Python function an application gave
/// raised while the runtime ran it, to raise once the runtime returns.
#[derive(Default)]
pub(crate) struct Kept(Option<PyErr>);

impl Kept {
    /// Gives a Python function's result, keeping its exception.
    ///
    /// # Arguments
    ///
    /// * `r` - The result.
    ///
    /// # Returns
    ///
    /// The value, or `None` if it raised.
    pub(crate) fn keep<T>(&mut self, r: PyResult<T>) -> Option<T> {
        match r {
            Ok(v) => Some(v),
            Err(e) => {
                self.0.get_or_insert(e);
                None
            }
        }
    }

    /// Raises the exception kept, if there is one.
    ///
    /// # Returns
    ///
    /// Nothing.
    ///
    /// # Errors
    ///
    /// The exception kept.
    pub(crate) fn raise(self) -> PyResult<()> {
        match self.0 {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }
}

/// Gives the message templates of `PacketError`: each kind's message with
/// `{0}` and `{1}` for the names it holds and `{2}` and `{3}` for the
/// numbers, for `str.format`.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
///
/// # Returns
///
/// A dictionary from each kind's name to its template.
///
/// # Errors
///
/// Fails if Python can't make it.
#[pyfunction]
fn packet_messages(py: Python<'_>) -> PyResult<Bound<'_, PyDict>> {
    let d = PyDict::new(py);
    for kind in pk::PacketError::KINDS {
        let mut text = String::new();
        if let Some(Ok(())) = pk::write_error_message(
            kind,
            "{0}",
            "{1}",
            [&"{2}", &"{3}"],
            &mut text,
        ) {
            d.set_item(kind, text)?;
        }
    }
    Ok(d)
}

/// The module `tcsxtce._native`.
///
/// # Arguments
///
/// * `m` - The module, to add the functions, classes and constants to.
///
/// # Errors
///
/// Fails if one can't be added.
#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("DEFAULT_CAPACITY", tcsxtce::DEFAULT_CAPACITY)?;
    m.add("BATCH_LENGTH_BYTES", pk::BATCH_LENGTH_BYTES)?;
    // How BitReader.binary_span and BitWriter.binary_span lay out binary
    // data that isn't whole bytes (incomplete 6).
    m.add("SPAN_EXACT", pk::SPAN_EXACT)?;
    m.add("SPAN_WHOLE", pk::SPAN_WHOLE)?;
    m.add("SPAN_REJECT", pk::SPAN_REJECT)?;
    m.add("SPAN_REJECT_NOW", pk::SPAN_REJECT_NOW)?;
    m.add_function(wrap_pyfunction!(packet_messages, m)?)?;
    buffer::register(m)?;
    batch::register(m)?;
    bits::register(m)?;
    numbers::register(m)?;
    calib::register(m)?;
    format::register(m)?;
    strings::register(m)?;
    alarms::register(m)?;
    streams::register(m)?;
    scan::register(m)?;
    Ok(())
}
