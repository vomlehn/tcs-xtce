//! Lays out the C, Python and Rust that the tcs-xtce parser and the
//! binding generator write, as the project's style asks: a port of the
//! Python `tcs_xtce.binding.wrap`, `tcs_xtce.binding.pyalign`, the
//! binding's `rustfmt` and Python's `textwrap.wrap`, giving the same bytes.
//!
//! - [`wrap`] wraps generated code to the line width.
//! - [`rustfmt`] runs the `rustfmt` program over generated Rust, then
//!   wraps what it leaves too long.
//! - [`pyalign`] lays out Python statements in the compact aligned style;
//!   the `pyalign` program applies it to files, or checks them.
//! - [`textwrap`] fills text into lines, as Python's `textwrap.wrap`
//!   does.
//!
//! Lengths and indices count characters (Unicode code points), as
//! Python's do.

// Shared between threads by ownership alone.
#![forbid(unsafe_code)]

use std::fmt;

pub mod pyalign;
mod pystr;
pub mod rustfmt;
pub mod textwrap;
pub mod wrap;

/// Why text could not be laid out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    /// What went wrong.
    pub message: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}
