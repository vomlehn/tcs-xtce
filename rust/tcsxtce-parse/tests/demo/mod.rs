//! The `--resolve-open` readings the demo mission is read with, from
//! `tests/mission/demo-resolve-open.txt`, which the Makefile and the
//! tests of every language read too.

use tcsxtce_parse::resolve::Resolutions;

/// Gives the demo mission's readings, as one `--resolve-open` value.
///
/// # Returns
///
/// The readings, separated by commas.
///
/// # Panics
///
/// If the file can't be read.
pub fn readings() -> String {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/mission/demo-resolve-open.txt"
    );
    let text = std::fs::read_to_string(path).expect("the demo's readings");
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .collect::<Vec<_>>()
        .join(",")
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
