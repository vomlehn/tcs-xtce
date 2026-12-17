//! `tcsxtce_parse._native.digest`: the digest of what an XTCE document
//! means, `tcsxtce_parse::digest`, for Python, which `tcsxtce_parse.digest`
//! gives. A thin layer: a document is `bytes` (or any bytes-like object)
//! or `str`, a file's path is a `str` or `os.PathLike`, a digest is 32
//! `bytes` or their lowercase hex, and failures are raised: `XtceError`
//! for a document that can't be read, `OSError` for a file that can't.

use std::path::PathBuf;

use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyFrozenSet};
use tcsxtce_parse::digest as d;

use crate::{doc, error, Doc};

/// Reads a file holding a document.
///
/// # Arguments
///
/// * `path` - The file.
///
/// # Returns
///
/// Its bytes.
///
/// # Errors
///
/// The `OSError` reading it raised.
fn read(path: &PathBuf) -> PyResult<Vec<u8>> {
    Ok(std::fs::read(path)?)
}

/// Computes the digest of a document, as 32 bytes: what programs send
/// each other to compare.
///
/// # Arguments
///
/// * `py`   - The Python interpreter.
/// * `data` - The document's XML, as `str` or bytes-like UTF-8
///            or UTF-16.
///
/// # Returns
///
/// The digest.
///
/// # Errors
///
/// `XtceError`, if the document can't be read.
#[pyfunction]
fn digest_bytes<'py>(
    py: Python<'py>,
    data: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyBytes>> {
    let d = d::digest_bytes(&doc(data)?.bytes()?).map_err(error)?;
    Ok(PyBytes::new(py, &d))
}

/// Computes the digest of a document, in lowercase hex.
///
/// # Arguments
///
/// * `data` - The document's XML, as `str` or bytes-like UTF-8
///            or UTF-16.
///
/// # Returns
///
/// The digest.
///
/// # Errors
///
/// `XtceError`, if the document can't be read.
#[pyfunction]
fn digest(data: &Bound<'_, PyAny>) -> PyResult<String> {
    d::digest(&doc(data)?.bytes()?).map_err(error)
}

/// Computes the digest of a document, in lowercase hex: the same as
/// `digest`.
///
/// # Arguments
///
/// * `text` - The document's XML, as `str` or bytes-like UTF-8
///            or UTF-16.
///
/// # Returns
///
/// The digest.
///
/// # Errors
///
/// `XtceError`, if the document can't be read.
#[pyfunction]
fn digest_string(text: &Bound<'_, PyAny>) -> PyResult<String> {
    digest(text)
}

/// Computes the digest of the document in a file, as 32 bytes.
///
/// # Arguments
///
/// * `py`   - The Python interpreter.
/// * `path` - The file.
///
/// # Returns
///
/// The digest.
///
/// # Errors
///
/// `OSError`, if the file can't be read, and `XtceError`, if the
/// document can't.
#[pyfunction]
fn digest_file_bytes(
    py: Python<'_>,
    path: PathBuf,
) -> PyResult<Bound<'_, PyBytes>> {
    let d = d::digest_bytes(&read(&path)?).map_err(error)?;
    Ok(PyBytes::new(py, &d))
}

/// Computes the digest of the document in a file, in lowercase hex.
///
/// # Arguments
///
/// * `path` - The file.
///
/// # Returns
///
/// The digest.
///
/// # Errors
///
/// `OSError`, if the file can't be read, and `XtceError`, if the
/// document can't.
#[pyfunction]
fn digest_file(path: PathBuf) -> PyResult<String> {
    d::digest(&read(&path)?).map_err(error)
}

/// Takes a set of documents as Python gives them.
///
/// # Arguments
///
/// * `documents` - Any iterable of documents, each `str` or bytes-like.
///
/// # Returns
///
/// The documents.
///
/// # Errors
///
/// `TypeError`, if it isn't iterable or a document is neither text nor
/// bytes-like.
fn docs<'py>(documents: &Bound<'py, PyAny>) -> PyResult<Vec<Doc<'py>>> {
    documents.try_iter()?.map(|o| doc(&o?)).collect()
}

/// Computes the digest of a set of documents, as 32 bytes.
///
/// # Arguments
///
/// * `py`        - The Python interpreter.
/// * `documents` - The documents, each `str` or bytes-like, in any order.
///
/// # Returns
///
/// The digest of the set.
///
/// # Errors
///
/// `XtceError`, if a document can't be read.
#[pyfunction]
fn digest_set_bytes<'py>(
    py: Python<'py>,
    documents: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyBytes>> {
    let docs = docs(documents)?;
    let bytes = docs.iter().map(Doc::bytes).collect::<PyResult<Vec<_>>>()?;
    let d = d::digest_set_bytes(&bytes).map_err(error)?;
    Ok(PyBytes::new(py, &d))
}

/// Computes the digest of a set of documents, in lowercase hex.
///
/// # Arguments
///
/// * `documents` - The documents, each `str` or bytes-like, in any order.
///
/// # Returns
///
/// The digest of the set.
///
/// # Errors
///
/// `XtceError`, if a document can't be read.
#[pyfunction]
fn digest_set(documents: &Bound<'_, PyAny>) -> PyResult<String> {
    let docs = docs(documents)?;
    let bytes = docs.iter().map(Doc::bytes).collect::<PyResult<Vec<_>>>()?;
    d::digest_set(&bytes).map_err(error)
}

/// Reads the files holding a set of documents.
///
/// # Arguments
///
/// * `paths` - Any iterable of the files, each a `str` or `os.PathLike`.
///
/// # Returns
///
/// Each one's bytes.
///
/// # Errors
///
/// `TypeError`, if it isn't iterable or an item isn't a path, and the
/// `OSError` reading the first file that can't be read raised.
fn read_all(paths: &Bound<'_, PyAny>) -> PyResult<Vec<Vec<u8>>> {
    paths
        .try_iter()?
        .map(|p| read(&p?.extract::<PathBuf>()?))
        .collect()
}

/// Computes the digest of the set of documents in some files, as 32
/// bytes.
///
/// # Arguments
///
/// * `py`    - The Python interpreter.
/// * `paths` - The files, in any order.
///
/// # Returns
///
/// The digest of the set.
///
/// # Errors
///
/// `OSError`, if a file can't be read, and `XtceError`, if a document
/// can't.
#[pyfunction]
fn digest_files_bytes<'py>(
    py: Python<'py>,
    paths: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyBytes>> {
    let d = d::digest_set_bytes(&read_all(paths)?).map_err(error)?;
    Ok(PyBytes::new(py, &d))
}

/// Computes the digest of the set of documents in some files, in
/// lowercase hex.
///
/// # Arguments
///
/// * `paths` - The files, in any order.
///
/// # Returns
///
/// The digest of the set.
///
/// # Errors
///
/// `OSError`, if a file can't be read, and `XtceError`, if a document
/// can't.
#[pyfunction]
fn digest_files(paths: &Bound<'_, PyAny>) -> PyResult<String> {
    d::digest_set(&read_all(paths)?).map_err(error)
}

/// Computes the digest of a document, in lowercase hex, after checking
/// that it is valid XTCE: what `xtce-digest` prints.
///
/// # Arguments
///
/// * `data` - The document's XML, as `str` or bytes-like UTF-8
///            or UTF-16.
///
/// # Returns
///
/// The digest.
///
/// # Errors
///
/// `XtceError`, if the document isn't valid XTCE.
#[pyfunction]
fn checked_digest(data: &Bound<'_, PyAny>) -> PyResult<String> {
    d::checked_digest(&doc(data)?.bytes()?).map_err(error)
}

/// Computes the canonical encoding of a document, whose SHA-256 hash is its
/// digest.
///
/// # Arguments
///
/// * `py`   - The Python interpreter.
/// * `data` - The document's XML, as `str` or bytes-like UTF-8
///            or UTF-16.
///
/// # Returns
///
/// The encoding.
///
/// # Errors
///
/// `XtceError`, if the document can't be read.
#[pyfunction]
fn encoding<'py>(
    py: Python<'py>,
    data: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyBytes>> {
    let e = d::encoding(&doc(data)?.bytes()?).map_err(error)?;
    Ok(PyBytes::new(py, &e))
}

/// Makes the module `tcsxtce_parse._native.digest`.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
///
/// # Returns
///
/// The module, with its functions, `DIGEST_SIZE`, the bytes of a digest,
/// and `UNORDERED`, the local names of the elements whose children may
/// come in any order, as a `frozenset`.
///
/// # Errors
///
/// Fails if a function or a constant can't be added.
pub fn module(py: Python<'_>) -> PyResult<Bound<'_, PyModule>> {
    let m = PyModule::new(py, "digest")?;
    m.add_function(wrap_pyfunction!(digest_bytes, &m)?)?;
    m.add_function(wrap_pyfunction!(digest, &m)?)?;
    m.add_function(wrap_pyfunction!(digest_string, &m)?)?;
    m.add_function(wrap_pyfunction!(digest_file_bytes, &m)?)?;
    m.add_function(wrap_pyfunction!(digest_file, &m)?)?;
    m.add_function(wrap_pyfunction!(digest_set_bytes, &m)?)?;
    m.add_function(wrap_pyfunction!(digest_set, &m)?)?;
    m.add_function(wrap_pyfunction!(digest_files_bytes, &m)?)?;
    m.add_function(wrap_pyfunction!(digest_files, &m)?)?;
    m.add_function(wrap_pyfunction!(checked_digest, &m)?)?;
    m.add_function(wrap_pyfunction!(encoding, &m)?)?;
    m.add("DIGEST_SIZE", d::DIGEST_SIZE)?;
    m.add("UNORDERED", PyFrozenSet::new(py, d::UNORDERED)?)?;
    Ok(m)
}
