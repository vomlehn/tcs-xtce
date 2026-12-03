//! Batches: several packets in one buffer, after their length.

use std::io;

use pyo3::exceptions::{PyEOFError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyMemoryView, PyString};

use tcsxtce::packet as pk;

use crate::buffer::{Buffer, Stream};
use crate::{bytes_of, packet_error, view_of, OrRaise, F};

/// Several packets in one buffer: the number of bytes that follow, as a
/// 32-bit big-endian integer, then the packets one after another; the
/// runtime's `Batch`, with packets of generated Python classes.
#[pyclass(module = "tcsxtce._native", name = "Batch")]
pub(crate) struct Batch {
    /// The batch.
    b: pk::Batch,
    /// Where each packet is encoded before it is added.
    scratch: Py<Buffer>,
}

/// Gives the `PacketError` a batch raises about itself.
///
/// # Arguments
///
/// * `py`   - The Python interpreter.
/// * `kind` - The error's name.
///
/// # Returns
///
/// The error, naming the batch.
fn batch_error(py: Python<'_>, kind: &str) -> PyErr {
    packet_error(py, kind, &[PyString::new(py, "batch").into_any()])
}

/// Gives the Python error of a batch's read or load.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
/// * `e`  - The runtime's error.
///
/// # Returns
///
/// `PacketError` `BadLength` for a batch whose length is wrong,
/// `EOFError` for one that ends early, and `OSError` for anything else.
fn io_error(py: Python<'_>, e: io::Error) -> PyErr {
    match e.kind() {
        io::ErrorKind::InvalidData => batch_error(py, "BadLength"),
        io::ErrorKind::UnexpectedEof => {
            PyEOFError::new_err("a batch ends early")
        }
        _ => e.into(),
    }
}

#[pymethods]
impl Batch {
    /// Makes an empty batch, preallocated.
    ///
    /// # Arguments
    ///
    /// * `py`       - The Python interpreter.
    /// * `capacity` - The most bytes of packets it holds: at most
    ///                2**32 - 1, which the batch's length can say.
    ///
    /// # Returns
    ///
    /// The batch.
    ///
    /// # Errors
    ///
    /// `ValueError` if the capacity is negative or more than 2**32 - 1.
    #[new]
    #[pyo3(signature = (capacity = None))]
    fn new(
        py: Python<'_>,
        capacity: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Self> {
        let Some(capacity) = capacity else {
            let default = (64u32 * 1024).into_pyobject(py)?.into_any();
            return Self::new(py, Some(&default));
        };
        let Some(cap) = capacity
            .extract::<u32>()
            .ok()
            .filter(|_| capacity.is_instance_of::<pyo3::types::PyInt>())
        else {
            return Err(PyValueError::new_err(format!(
                "a batch's capacity is 0 to 4294967295 bytes, not {capacity}"
            )));
        };
        Ok(Self {
            b: pk::Batch::with_capacity(cap as usize),
            scratch: Py::new(
                py,
                Buffer {
                    b: tcsxtce::Buffer::new(),
                },
            )?,
        })
    }

    /// Removes every packet, keeping the allocation.
    fn clear(&mut self) {
        self.b.clear();
    }

    /// The most bytes of packets the batch holds.
    #[getter]
    fn capacity(&self) -> usize {
        self.b.capacity()
    }

    /// Encodes a packet after the packets already in the batch.
    ///
    /// # Arguments
    ///
    /// * `packet` - The packet.
    ///
    /// # Errors
    ///
    /// `PacketError` `TooLong` if the batch would pass its capacity,
    /// leaving it as it was, or why the packet can't be encoded.
    fn push(&mut self, packet: &Bound<'_, PyAny>) -> PyResult<()> {
        let py = packet.py();
        let scratch = self.scratch.bind(py);
        packet.call_method1("encode", (scratch,))?;
        let s = scratch.try_borrow()?;
        self.b
            .push_bytes(s.b.as_bytes(), F)
            .or_raise(&packet.getattr("NAME")?)
    }

    /// Gives the number of bytes of packets, after the length.
    ///
    /// # Returns
    ///
    /// The bytes.
    fn __len__(&self) -> usize {
        self.b.len()
    }

    /// Gives the whole batch, length first, as it is sent: a view of a
    /// copy of it.
    ///
    /// # Returns
    ///
    /// The view.
    ///
    /// # Errors
    ///
    /// Fails if Python can't make it.
    fn view<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyMemoryView>> {
        view_of(py, self.b.as_bytes())
    }

    /// Gives a copy of the whole batch, length first.
    ///
    /// # Returns
    ///
    /// The bytes.
    fn getvalue<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, self.b.as_bytes())
    }

    /// Sends the batch with one write.
    ///
    /// # Arguments
    ///
    /// * `stream` - A binary stream.
    ///
    /// # Errors
    ///
    /// What writing to the stream raises.
    fn write_to(&self, stream: &Bound<'_, PyAny>) -> PyResult<()> {
        let mut w = Stream::new(stream);
        let r = self.b.write_to(&mut w);
        w.result(r)
    }

    /// Replaces the batch with one read from a binary stream: its length,
    /// then that many bytes.  On an error the batch is left empty.
    ///
    /// # Arguments
    ///
    /// * `stream` - The stream; its `read` is used if it has one, else
    ///              its `readinto`.
    ///
    /// # Errors
    ///
    /// `PacketError` `BadLength` if the length is above the capacity,
    /// `EOFError` if the stream ends before the batch does, and what
    /// reading the stream raises.
    fn read_from(&mut self, stream: &Bound<'_, PyAny>) -> PyResult<()> {
        let py = stream.py();
        let mut r = Stream::new(stream);
        let got = self.b.read_from(&mut r).map_err(|e| io_error(py, e));
        // The stream's own exception, if it raised one, is the error.
        r.result(Ok(())).and(got)
    }

    /// Replaces the batch with a whole batch received at once.
    ///
    /// # Arguments
    ///
    /// * `data` - The batch, length first, such as a datagram.
    ///
    /// # Errors
    ///
    /// `PacketError` `BadLength` unless its length is the number of bytes
    /// after it, and at most the capacity.
    fn load(&mut self, data: &Bound<'_, PyAny>) -> PyResult<()> {
        let d = bytes_of(data)?;
        self.b.load(&d).map_err(|e| io_error(data.py(), e))
    }

    /// Decodes the next packet in the batch.
    ///
    /// # Arguments
    ///
    /// * `packet_class` - The packet class, or kind, it must be.
    ///
    /// # Returns
    ///
    /// The packet.
    ///
    /// # Errors
    ///
    /// `PacketError`: why it can't be decoded.
    fn next<'py>(
        &mut self,
        packet_class: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let py = packet_class.py();
        self.b
            .next_with(|d| -> PyResult<(Bound<'py, PyAny>, usize)> {
                packet_class
                    .call_method1("decode_prefix", (PyBytes::new(py, d),))?
                    .extract::<(Bound<'py, PyAny>, usize)>()
            })
    }

    /// The bytes of packets not yet decoded.
    #[getter]
    fn remaining(&self) -> usize {
        self.b.remaining()
    }

    /// Checks that every packet has been decoded.
    ///
    /// # Errors
    ///
    /// `PacketError` `BadLength` if bytes are left over.
    fn finish(&self, py: Python<'_>) -> PyResult<()> {
        self.b.finish().map_err(|e| batch_error(py, e.kind()))
    }
}

/// Adds the batch class and its constant to the module.
///
/// # Arguments
///
/// * `m` - The module.
///
/// # Errors
///
/// Fails if one can't be added.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Batch>()
}
