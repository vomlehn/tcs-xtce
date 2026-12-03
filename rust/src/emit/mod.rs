//! The generators: each writes one language's definitions of a mission's
//! packets from its resolved model.

pub mod c;
pub mod common;
pub mod python;
pub mod rust;

use std::fmt;

/// Why a generator could not write a mission's definitions.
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
