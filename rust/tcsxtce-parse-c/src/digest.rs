//! The digest of what an XTCE document means: the `xtce_digest_`
//! functions, on [`tcsxtce_parse::digest`].
//!
//! Each function that can fail returns `XTCE_PARSE_OK`, or
//! `XTCE_PARSE_FAILED` after filling in the `xtce_parse_error` it was
//! given, which may be NULL. A digest is 32 bytes, or 64 lowercase hex
//! digits and a NUL; a buffer C gives for one that is smaller is an
//! error.

use core::ffi::c_int;
use std::ffi::CString;
use std::sync::OnceLock;

use safer_ffi::prelude::*;
use tcsxtce_parse::digest;
use tcsxtce_parse::Error;

use crate::error::{give, xtce_parse_error, XTCE_PARSE_FAILED, XTCE_PARSE_OK};

/// The bytes of a digest.
const BYTES: usize = digest::DIGEST_SIZE;
/// The size of a digest in hex, with its NUL.
const HEX: usize = 2 * BYTES + 1;

/// Copies a digest into C's buffer.
///
/// # Arguments
///
/// * `d`   - The digest.
/// * `out` - C's buffer.
///
/// # Errors
///
/// Fails if the buffer is smaller than a digest.
fn put_bytes(d: [u8; BYTES], out: &mut [u8]) -> Result<(), Error> {
    let out = out
        .get_mut(..BYTES)
        .ok_or_else(|| Error::new("a buffer too small for a digest"))?;
    out.copy_from_slice(&d);
    Ok(())
}

/// Copies a digest into C's buffer as lowercase hex and a NUL.
///
/// # Arguments
///
/// * `d`   - The digest.
/// * `out` - C's buffer.
///
/// # Errors
///
/// Fails if the buffer is smaller than a digest in hex.
fn put_hex(d: [u8; BYTES], out: &mut [u8]) -> Result<(), Error> {
    if out.len() < HEX {
        return Err(Error::new("a buffer too small for a digest in hex"));
    }
    let hex = digest::hex(&d);
    out[..HEX - 1].copy_from_slice(hex.as_bytes());
    out[HEX - 1] = 0;
    Ok(())
}

/// Gives a C string as Rust's.
///
/// # Arguments
///
/// * `s` - The string.
///
/// # Returns
///
/// The string.
///
/// # Errors
///
/// Fails if it isn't UTF-8.
fn utf8(s: char_p::Ref<'_>) -> Result<&str, Error> {
    std::str::from_utf8(s.to_bytes())
        .map_err(|_| Error::new("a file name that isn't UTF-8"))
}

/// Gives the status of a result to C.
///
/// # Arguments
///
/// * `r`   - The result.
/// * `err` - The error to fill in on failure, or NULL.
///
/// # Returns
///
/// `XTCE_PARSE_OK`, or `XTCE_PARSE_FAILED` after filling in `err`.
fn status(r: Result<(), Error>, err: Option<&mut xtce_parse_error>) -> c_int {
    give(r.map(|()| XTCE_PARSE_OK), err, XTCE_PARSE_FAILED)
}

/// Computes the SHA-256 hash (FIPS 180-4) of bytes.
///
/// # Arguments
///
/// * `data` - The bytes.
/// * `out`  - Where the 32 bytes of the hash go; if it is smaller,
///            nothing is written.
#[ffi_export]
pub fn xtce_sha256(data: c_slice::Ref<'_, u8>, out: c_slice::Mut<'_, u8>) {
    let _ = put_bytes(digest::sha256(data.as_slice()), out.as_slice());
}

/// Writes a digest as lowercase hex.
///
/// # Arguments
///
/// * `d`   - The digest: its first 32 bytes.
/// * `hex` - Where the 64 hex digits and a NUL go; if it is smaller, or
///           `d` is, nothing is written.
#[ffi_export]
pub fn xtce_digest_hex(d: c_slice::Ref<'_, u8>, hex: c_slice::Mut<'_, u8>) {
    if let Some(Ok(d)) = d.as_slice().get(..BYTES).map(<[u8; BYTES]>::try_from)
    {
        let _ = put_hex(d, hex.as_slice());
    }
}

/// Computes the digest of an XTCE document, as 32 bytes.
///
/// # Arguments
///
/// * `data` - The document.
/// * `out`  - Where the digest goes.
/// * `err`  - Filled in on failure; may be NULL.
///
/// # Returns
///
/// `XTCE_PARSE_OK`, or `XTCE_PARSE_FAILED` after filling in `err`.
#[ffi_export]
pub fn xtce_digest_bytes(
    data: c_slice::Ref<'_, u8>,
    out: c_slice::Mut<'_, u8>,
    err: Option<&mut xtce_parse_error>,
) -> c_int {
    let r = digest::digest_bytes(data.as_slice());
    status(r.and_then(|d| put_bytes(d, out.as_slice())), err)
}

/// Computes the digest of an XTCE document, as lowercase hex.
///
/// # Arguments
///
/// * `data` - The document.
/// * `hex`  - Where the 64 hex digits and a NUL go.
/// * `err`  - Filled in on failure; may be NULL.
///
/// # Returns
///
/// `XTCE_PARSE_OK`, or `XTCE_PARSE_FAILED` after filling in `err`.
#[ffi_export]
pub fn xtce_digest(
    data: c_slice::Ref<'_, u8>,
    hex: c_slice::Mut<'_, u8>,
    err: Option<&mut xtce_parse_error>,
) -> c_int {
    let r = digest::digest_bytes(data.as_slice());
    status(r.and_then(|d| put_hex(d, hex.as_slice())), err)
}

/// Computes the digest of an XTCE document held as a C string, as
/// lowercase hex.
///
/// # Arguments
///
/// * `text` - The document, NUL-terminated.
/// * `hex`  - Where the 64 hex digits and a NUL go.
/// * `err`  - Filled in on failure; may be NULL.
///
/// # Returns
///
/// `XTCE_PARSE_OK`, or `XTCE_PARSE_FAILED` after filling in `err`.
#[ffi_export]
pub fn xtce_digest_string(
    text: char_p::Ref<'_>,
    hex: c_slice::Mut<'_, u8>,
    err: Option<&mut xtce_parse_error>,
) -> c_int {
    let r = digest::digest_bytes(text.to_bytes());
    status(r.and_then(|d| put_hex(d, hex.as_slice())), err)
}

/// Computes the digest of the XTCE document in a file, as 32 bytes.
///
/// # Arguments
///
/// * `path` - The file's name.
/// * `out`  - Where the digest goes.
/// * `err`  - Filled in on failure; may be NULL.
///
/// # Returns
///
/// `XTCE_PARSE_OK`, or `XTCE_PARSE_FAILED` after filling in `err`.
#[ffi_export]
pub fn xtce_digest_file_bytes(
    path: char_p::Ref<'_>,
    out: c_slice::Mut<'_, u8>,
    err: Option<&mut xtce_parse_error>,
) -> c_int {
    let r = utf8(path).and_then(digest::digest_file_bytes);
    status(r.and_then(|d| put_bytes(d, out.as_slice())), err)
}

/// Computes the digest of the XTCE document in a file, as lowercase hex.
///
/// # Arguments
///
/// * `path` - The file's name.
/// * `hex`  - Where the 64 hex digits and a NUL go.
/// * `err`  - Filled in on failure; may be NULL.
///
/// # Returns
///
/// `XTCE_PARSE_OK`, or `XTCE_PARSE_FAILED` after filling in `err`.
#[ffi_export]
pub fn xtce_digest_file(
    path: char_p::Ref<'_>,
    hex: c_slice::Mut<'_, u8>,
    err: Option<&mut xtce_parse_error>,
) -> c_int {
    let r = utf8(path).and_then(digest::digest_file_bytes);
    status(r.and_then(|d| put_hex(d, hex.as_slice())), err)
}

/// Computes the digest of a set of XTCE documents.
///
/// # Arguments
///
/// * `docs` - The documents, in any order.
///
/// # Returns
///
/// The digest.
///
/// # Errors
///
/// Fails on the first document that can't be read.
fn set_bytes(
    docs: c_slice::Ref<'_, c_slice::Ref<'_, u8>>,
) -> Result<[u8; BYTES], Error> {
    let docs: Vec<&[u8]> =
        docs.as_slice().iter().map(|d| d.as_slice()).collect();
    digest::digest_set_bytes(&docs)
}

/// Computes the digest of a set of XTCE documents, as 32 bytes.
///
/// # Arguments
///
/// * `docs` - The documents, in any order.
/// * `out`  - Where the digest goes.
/// * `err`  - Filled in on failure; may be NULL.
///
/// # Returns
///
/// `XTCE_PARSE_OK`, or `XTCE_PARSE_FAILED` after filling in `err`.
#[ffi_export]
pub fn xtce_digest_set_bytes(
    docs: c_slice::Ref<'_, c_slice::Ref<'_, u8>>,
    out: c_slice::Mut<'_, u8>,
    err: Option<&mut xtce_parse_error>,
) -> c_int {
    let r = set_bytes(docs);
    status(r.and_then(|d| put_bytes(d, out.as_slice())), err)
}

/// Computes the digest of a set of XTCE documents, as lowercase hex.
///
/// # Arguments
///
/// * `docs` - The documents, in any order.
/// * `hex`  - Where the 64 hex digits and a NUL go.
/// * `err`  - Filled in on failure; may be NULL.
///
/// # Returns
///
/// `XTCE_PARSE_OK`, or `XTCE_PARSE_FAILED` after filling in `err`.
#[ffi_export]
pub fn xtce_digest_set(
    docs: c_slice::Ref<'_, c_slice::Ref<'_, u8>>,
    hex: c_slice::Mut<'_, u8>,
    err: Option<&mut xtce_parse_error>,
) -> c_int {
    let r = set_bytes(docs);
    status(r.and_then(|d| put_hex(d, hex.as_slice())), err)
}

/// Computes the digest of the set of XTCE documents in some files.
///
/// # Arguments
///
/// * `paths` - The files' names, in any order.
///
/// # Returns
///
/// The digest.
///
/// # Errors
///
/// Fails on the first name that isn't UTF-8 or file that can't be read.
fn files_bytes(
    paths: c_slice::Ref<'_, char_p::Ref<'_>>,
) -> Result<[u8; BYTES], Error> {
    let paths = paths
        .as_slice()
        .iter()
        .map(|p| utf8(*p))
        .collect::<Result<Vec<&str>, Error>>()?;
    digest::digest_files_bytes(&paths)
}

/// Computes the digest of the set of XTCE documents in some files, as 32
/// bytes.
///
/// # Arguments
///
/// * `paths` - The files' names, in any order.
/// * `out`   - Where the digest goes.
/// * `err`   - Filled in on failure; may be NULL.
///
/// # Returns
///
/// `XTCE_PARSE_OK`, or `XTCE_PARSE_FAILED` after filling in `err`.
#[ffi_export]
pub fn xtce_digest_files_bytes(
    paths: c_slice::Ref<'_, char_p::Ref<'_>>,
    out: c_slice::Mut<'_, u8>,
    err: Option<&mut xtce_parse_error>,
) -> c_int {
    let r = files_bytes(paths);
    status(r.and_then(|d| put_bytes(d, out.as_slice())), err)
}

/// Computes the digest of the set of XTCE documents in some files, as
/// lowercase hex.
///
/// # Arguments
///
/// * `paths` - The files' names, in any order.
/// * `hex`   - Where the 64 hex digits and a NUL go.
/// * `err`   - Filled in on failure; may be NULL.
///
/// # Returns
///
/// `XTCE_PARSE_OK`, or `XTCE_PARSE_FAILED` after filling in `err`.
#[ffi_export]
pub fn xtce_digest_files(
    paths: c_slice::Ref<'_, char_p::Ref<'_>>,
    hex: c_slice::Mut<'_, u8>,
    err: Option<&mut xtce_parse_error>,
) -> c_int {
    let r = files_bytes(paths);
    status(r.and_then(|d| put_hex(d, hex.as_slice())), err)
}

/// Computes the canonical encoding of an XTCE document, whose SHA-256 hash
/// is its digest, copying as much of it as fits into a buffer.
///
/// # Arguments
///
/// * `data` - The document.
/// * `out`  - Where the encoding goes; it may be empty.
/// * `len`  - Set to the encoding's whole length, which is more than the
///            buffer's size if it was cut short.
/// * `err`  - Filled in on failure; may be NULL.
///
/// # Returns
///
/// `XTCE_PARSE_OK`, or `XTCE_PARSE_FAILED` after filling in `err`.
#[ffi_export]
pub fn xtce_digest_encoding(
    data: c_slice::Ref<'_, u8>,
    out: c_slice::Mut<'_, u8>,
    len: &mut usize,
    err: Option<&mut xtce_parse_error>,
) -> c_int {
    let r = digest::encoding(data.as_slice()).map(|e| {
        let out = out.as_slice();
        let n = e.len().min(out.len());
        out[..n].copy_from_slice(&e[..n]);
        *len = e.len();
    });
    status(r, err)
}

/// Gives the name of an element whose children may come in any order
/// without changing what a document means, as every runtime lists them.
///
/// # Arguments
///
/// * `i` - Its place in the list, from 0.
///
/// # Returns
///
/// The name, or NULL past the end of the list.
#[ffi_export]
pub fn xtce_digest_unordered(i: usize) -> Option<char_p::Ref<'static>> {
    static NAMES: OnceLock<Vec<CString>> = OnceLock::new();
    let names = NAMES.get_or_init(|| {
        digest::UNORDERED
            .iter()
            .filter_map(|n| CString::new(*n).ok())
            .collect()
    });
    names.get(i).map(|n| n.as_c_str().into())
}
