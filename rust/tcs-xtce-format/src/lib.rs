//! Lays out the C, Python and Rust that the tcs-xtce parser and the
//! binding generator write, as the project's style asks: a port of the
//! Python `tcs_xtce.binding.wrap`, `tcs_xtce.binding.pyalign`, the
//! binding's `rustfmt` and Python's `textwrap.wrap`, giving the same bytes.
//!
//! PLACEHOLDER: until the port lands, each function returns its input
//! unchanged, so that the generators being ported beside it can be built
//! and compared before layout.

// Shared between threads by ownership alone.
#![forbid(unsafe_code)]

use std::fmt;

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

/// Wraps what is too wide in generated code: `tcs_xtce.binding.wrap`.
pub mod wrap {
    /// The project's line width.
    pub const WIDTH: usize = 80;

    /// The language of the code being wrapped.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Lang {
        /// C and C++.
        C,
        /// Python.
        Python,
        /// Rust.
        Rust,
    }

    /// Wraps the lines of `text` that are wider than `width`.
    ///
    /// # Arguments
    ///
    /// * `text`  - The code.
    /// * `lang`  - Its language.
    /// * `width` - The widest a line may be.
    ///
    /// # Returns
    ///
    /// The code, wrapped.
    pub fn wrap(text: &str, lang: Lang, width: usize) -> String {
        let _ = (lang, width);
        text.to_string()
    }

    /// Splits Rust string literals too long for a line, before rustfmt.
    ///
    /// # Arguments
    ///
    /// * `text` - The Rust source.
    ///
    /// # Returns
    ///
    /// The source, its long literals split.
    pub fn split_rust_strings(text: &str) -> String {
        text.to_string()
    }
}

/// Formats Rust as `cargo fmt` would: the binding's `rustfmt`.
pub mod rustfmt {
    use crate::Error;

    /// Formats Rust with rustfmt at the project's line width, then wraps
    /// what rustfmt leaves too long, and formats it again.
    ///
    /// # Arguments
    ///
    /// * `text` - The Rust source.
    ///
    /// # Returns
    ///
    /// The formatted source.
    ///
    /// # Errors
    ///
    /// Fails if rustfmt is missing or fails.
    pub fn rustfmt(text: &str) -> Result<String, Error> {
        Ok(text.to_string())
    }
}

/// Lays out Python with aligned continuations: `tcs_xtce.binding.pyalign`.
pub mod pyalign {
    use crate::Error;

    /// Lays out Python source.
    ///
    /// # Arguments
    ///
    /// * `src` - The source.
    ///
    /// # Returns
    ///
    /// The source, laid out.
    ///
    /// # Errors
    ///
    /// Fails if the source can't be tokenized.
    pub fn align(src: &str) -> Result<String, Error> {
        Ok(src.to_string())
    }
}

/// Python's `textwrap.wrap`, with its defaults.
pub mod textwrap {
    /// Fills `text` into lines no wider than `width`, as Python's
    /// `textwrap.wrap(text, width, initial_indent=..., subsequent_indent=...)`
    /// does with its other arguments left at their defaults.
    ///
    /// # Arguments
    ///
    /// * `text`              - The text.
    /// * `width`             - The widest a line may be.
    /// * `initial_indent`    - What the first line starts with.
    /// * `subsequent_indent` - What every other line starts with.
    ///
    /// # Returns
    ///
    /// The lines, without line ends.
    pub fn wrap(
        text: &str,
        width: usize,
        initial_indent: &str,
        subsequent_indent: &str,
    ) -> Vec<String> {
        let _ = (width, subsequent_indent);
        vec![format!("{initial_indent}{text}")]
    }
}
