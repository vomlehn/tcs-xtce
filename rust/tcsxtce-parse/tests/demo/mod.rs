//! The `--resolve-open` readings the demo mission is read with, from
//! the files of `tests/mission/demo-resolve-open/`, one an issue, which
//! the Makefile and the tests of every language read too.

use std::path::Path;

use tcsxtce_parse::resolve::Resolutions;

mod reader;

/// Gives the demo mission's readings, as one `--resolve-open` value: every
/// `*.txt` file of `tests/mission/demo-resolve-open/`, in the order of
/// their names, lines starting with `#` and empty lines left out.
///
/// # Returns
///
/// The readings, separated by commas.
///
/// # Panics
///
/// If the directory or a file in it can't be read.
pub fn readings() -> String {
    reader::read(Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/mission/demo-resolve-open"
    )))
}

/// Gives the demo mission's readings as resolutions.
///
/// # Returns
///
/// The resolutions.
///
/// # Panics
///
/// If the file can't be read, or a reading is refused.
pub fn resolutions() -> Resolutions {
    Resolutions::parse([readings().as_str()]).expect("valid readings")
}
