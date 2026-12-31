//! Why a document couldn't be read or written: `xtce_parse_error`.

use core::ffi::{c_char, c_int};

use safer_ffi::prelude::*;
use tcsxtce_parse::setting::{render, Spelling};
use tcsxtce_parse::Error;

use crate::text::put_chars;

/// The longest message an `xtce_parse_error` holds, with its NUL; a
/// longer one is cut short.
pub const XTCE_PARSE_MESSAGE_SIZE: usize = 256;

/// The function succeeded.
pub const XTCE_PARSE_OK: c_int = 0;
/// The document couldn't be read, or written, or a value C gave is
/// invalid.
pub const XTCE_PARSE_FAILED: c_int = -1;

/// Why a document couldn't be read or written, as C lays it out and
/// reads it.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_parse_error {
    /// What is wrong, NUL-terminated, cut short if need be.
    pub message: [c_char; XTCE_PARSE_MESSAGE_SIZE],
    /// The 1-based line in the document, or 0 when not tied to one.
    pub line: usize,
    /// The 1-based column in the document, or 0 when not tied to one or
    /// when only the line is known.
    pub column: usize,
}

/// Fills in the error C gave, if it gave one.
///
/// # Arguments
///
/// * `err` - The error to fill in, or `None` for C's NULL.
/// * `e`   - What went wrong.
pub fn fill(err: Option<&mut xtce_parse_error>, e: &Error) {
    if let Some(err) = err {
        // A setting the message names, such as --resolve-open, is named
        // as this library's argument.
        let message = render(&e.message, Spelling::C);
        put_chars(&mut err.message, message.as_bytes());
        err.line = e.line;
        err.column = e.column;
    }
}

/// Gives the result of a fallible function to C: its value, or a value
/// for failure after filling in the error.
///
/// # Arguments
///
/// * `r`    - The result.
/// * `err`  - The error to fill in on failure, or `None`.
/// * `fail` - What to give C on failure.
///
/// # Returns
///
/// The value, or `fail`.
pub fn give<T>(
    r: Result<T, Error>,
    err: Option<&mut xtce_parse_error>,
    fail: T,
) -> T {
    r.unwrap_or_else(|e| {
        fill(err, &e);
        fail
    })
}
