//! Managed buffers, and Python's streams as Rust's readers and writers.

use std::io;

use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::types::{PyByteArray, PyBytes, PyMemoryView};

use crate::{bytes_of, view_of};

/// A preallocated, reusable byte buffer: the runtime's `Buffer`, which
/// `tcsxtce.ManagedBuffer` holds.
#[pyclass(module = "tcsxtce._native", name = "Buffer")]
pub(crate) struct Buffer {
    /// The buffer.
    pub(crate) b: tcsxtce::Buffer,
}

#[pymethods]
impl Buffer {
    /// Makes an empty buffer, preallocated.
    ///
    /// # Arguments
    ///
    /// * `capacity` - The bytes to allocate.
    ///
    /// # Returns
    ///
    /// The buffer.
    #[new]
    #[pyo3(signature = (capacity = tcsxtce::DEFAULT_CAPACITY))]
    fn new(capacity: usize) -> Self {
        Self {
            b: tcsxtce::Buffer::with_capacity(capacity),
        }
    }

    /// Gives the number of bytes the buffer holds.
    ///
    /// # Returns
    ///
    /// The bytes.
    fn __len__(&self) -> usize {
        self.b.len()
    }

    /// The bytes currently allocated, at least the length.
    #[getter]
    fn capacity(&self) -> usize {
        self.b.capacity()
    }

    /// Discards the contents but keeps the allocation.
    fn clear(&mut self) {
        self.b.clear();
    }

    /// Ensures room for more bytes past the length.
    ///
    /// # Arguments
    ///
    /// * `additional` - How many more must fit.
    fn reserve(&mut self, additional: usize) {
        self.b.reserve(additional);
    }

    /// Sets the length, zero filling any new bytes.
    ///
    /// # Arguments
    ///
    /// * `n` - The new length in bytes.
    fn resize(&mut self, n: usize) {
        self.b.resize(n);
    }

    /// Appends bytes.
    ///
    /// # Arguments
    ///
    /// * `data` - The bytes-like data.
    ///
    /// # Errors
    ///
    /// `TypeError` if it isn't bytes-like.
    fn write(&mut self, data: &Bound<'_, PyAny>) -> PyResult<()> {
        self.b.extend_from_slice(&bytes_of(data)?);
        Ok(())
    }

    /// Replaces the contents, reusing the allocation.
    ///
    /// # Arguments
    ///
    /// * `data` - The bytes-like data.
    ///
    /// # Errors
    ///
    /// `TypeError` if it isn't bytes-like.
    fn load(&mut self, data: &Bound<'_, PyAny>) -> PyResult<()> {
        self.b.load(&bytes_of(data)?);
        Ok(())
    }

    /// Replaces the contents with everything read from a binary stream.
    ///
    /// # Arguments
    ///
    /// * `stream` - The stream; its `read` is used if it has one, else
    ///              its `readinto`.
    /// * `chunk`  - Kept for the pure-Python runtime's callers: the buffer
    ///              grows as the runtime's does.
    ///
    /// # Returns
    ///
    /// The number of bytes read, the buffer's new length.
    ///
    /// # Errors
    ///
    /// What reading the stream raises.
    #[pyo3(signature = (stream, chunk = 64 * 1024))]
    fn load_from(
        &mut self,
        stream: &Bound<'_, PyAny>,
        chunk: usize,
    ) -> PyResult<usize> {
        let _ = chunk;
        let mut r = Stream::new(stream);
        let got = self.b.load_from(&mut r);
        r.result(got)
    }

    /// Gives a view of the contents: of a copy of them, which later
    /// changes to the buffer don't change.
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

    /// Gives a copy of the contents.
    ///
    /// # Returns
    ///
    /// The bytes.
    fn getvalue<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, self.b.as_bytes())
    }
}

/// A Python binary stream, as Rust's [`io::Read`] and [`io::Write`],
/// keeping the exception a call of it raises.
pub(crate) struct Stream<'a, 'py> {
    /// The stream.
    stream: &'a Bound<'py, PyAny>,
    /// The first exception it raised.
    err: Option<PyErr>,
    /// Bytes it gave beyond those asked for, given first next time.
    extra: Vec<u8>,
}

impl<'a, 'py> Stream<'a, 'py> {
    /// Wraps a stream.
    ///
    /// # Arguments
    ///
    /// * `stream` - The stream.
    ///
    /// # Returns
    ///
    /// The wrapper.
    pub(crate) fn new(stream: &'a Bound<'py, PyAny>) -> Self {
        Self {
            stream,
            err: None,
            extra: Vec::new(),
        }
    }

    /// Gives the result of reading or writing the stream, with Python's
    /// exception if the stream raised one.
    ///
    /// # Arguments
    ///
    /// * `r` - What the runtime gave.
    ///
    /// # Returns
    ///
    /// Its value.
    ///
    /// # Errors
    ///
    /// The stream's exception, or `OSError` for the runtime's error.
    pub(crate) fn result<T>(self, r: io::Result<T>) -> PyResult<T> {
        match (self.err, r) {
            (Some(e), _) => Err(e),
            (None, Ok(v)) => Ok(v),
            (None, Err(e)) => Err(e.into()),
        }
    }

    /// Keeps an exception, giving the runtime an error in its place.
    ///
    /// # Arguments
    ///
    /// * `e` - The exception.
    ///
    /// # Returns
    ///
    /// The error.
    fn keep(&mut self, e: PyErr) -> io::Error {
        self.err.get_or_insert(e);
        io::Error::other("the stream raised an exception")
    }

    /// Reads up to a number of bytes from the stream.
    ///
    /// # Arguments
    ///
    /// * `n` - The most bytes to read.
    ///
    /// # Returns
    ///
    /// The bytes; none at the end of the stream.
    ///
    /// # Errors
    ///
    /// What the stream raises, and `TypeError` if it gives no bytes.
    fn read_some(&self, n: usize) -> PyResult<Vec<u8>> {
        let s = self.stream;
        if s.hasattr("read")? {
            let got = s.call_method1("read", (n,))?;
            return got.extract::<&[u8]>().map(<[u8]>::to_vec).or_else(
                |_| -> PyResult<Vec<u8>> { Ok(bytes_of(&got)?.to_vec()) },
            );
        }
        let room = PyByteArray::new_with(s.py(), n, |_| Ok(()))?;
        let k = s.call_method1("readinto", (&room,))?;
        let k = if k.is_none() {
            0
        } else {
            k.extract::<usize>()?
        };
        let mut out = room.to_vec();
        if k > out.len() {
            return Err(PyTypeError::new_err("readinto gave too many bytes"));
        }
        out.truncate(k);
        Ok(out)
    }
}

impl io::Read for Stream<'_, '_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.extra.is_empty() {
            match self.read_some(buf.len()) {
                Ok(b) => self.extra = b,
                Err(e) => return Err(self.keep(e)),
            }
        }
        let n = self.extra.len().min(buf.len());
        buf[..n].copy_from_slice(&self.extra[..n]);
        self.extra.drain(..n);
        Ok(n)
    }
}

impl io::Write for Stream<'_, '_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let py = self.stream.py();
        match self
            .stream
            .call_method1("write", (PyBytes::new(py, buf),))
            .and_then(|n| {
                if n.is_none() {
                    Ok(buf.len())
                } else {
                    n.extract::<usize>()
                }
            }) {
            Ok(n) => Ok(n.min(buf.len())),
            Err(e) => Err(self.keep(e)),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Gives the runtime's buffer that a Python object holds: a `Buffer`, or
/// a `tcsxtce.ManagedBuffer`, whose `_data` is one.
///
/// # Arguments
///
/// * `o` - The object.
///
/// # Returns
///
/// The `Buffer`.
///
/// # Errors
///
/// `TypeError` if it is neither.
pub(crate) fn buffer_of(o: &Bound<'_, PyAny>) -> PyResult<Py<Buffer>> {
    if let Ok(b) = o.cast::<Buffer>() {
        return Ok(b.clone().unbind());
    }
    let inner = o.getattr("_data").map_err(|_| {
        PyTypeError::new_err("a ManagedBuffer, to write a packet into")
    })?;
    Ok(inner.cast::<Buffer>()?.clone().unbind())
}

/// Adds the buffer class to the module.
///
/// # Arguments
///
/// * `m` - The module.
///
/// # Errors
///
/// Fails if it can't be added.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Buffer>()
}
