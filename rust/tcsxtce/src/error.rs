//! The error the digest and tcs-xtce's XML reader and writer give: XTCE that
//! cannot be read or written, and where.

use alloc::format;
use alloc::string::String;

use crate::setting::{render, Spelling};
use core::fmt;

/// Error raised while reading or writing XML.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    /// What is wrong.
    pub message: String,
    /// 1-based line in the input, or 0 when not tied to an input position.
    pub line: usize,
    /// 1-based column in the input, or 0 when not tied to an input position
    /// or, with a line, when only the line is known.
    pub column: usize,
}

impl Error {
    /// Makes an error not tied to a position in the input.
    ///
    /// # Arguments
    ///
    /// * `message` - What is wrong.
    ///
    /// # Returns
    ///
    /// The error, with line and column 0.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            line: 0,
            column: 0,
        }
    }
}

impl Error {
    /// Writes the error as [`Display`](fmt::Display) does, naming each
    /// setting its message names, such as `--resolve-open`, in a front
    /// end's terms; the message keeps the marks
    /// [`crate::setting`] reads them by.
    ///
    /// # Arguments
    ///
    /// * `spelling` - The front end's terms.
    ///
    /// # Returns
    ///
    /// The text: `LINE:COLUMN: MESSAGE`, `LINE: MESSAGE` where only the
    /// line is known, or the message alone where it isn't tied to a
    /// position.
    pub fn render(&self, spelling: Spelling) -> String {
        let message = render(&self.message, spelling);
        if self.line > 0 && self.column > 0 {
            format!("{}:{}: {message}", self.line, self.column)
        } else if self.line > 0 {
            format!("{}: {message}", self.line)
        } else {
            message
        }
    }
}

impl fmt::Display for Error {
    /// Writes the error, naming settings in the Rust library's terms.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.render(Spelling::Library))
    }
}

impl core::error::Error for Error {}

/// What reading or writing XTCE gives: its value, or the [`Error`] that
/// stopped it.
pub type Result<T> = core::result::Result<T, Error>;
