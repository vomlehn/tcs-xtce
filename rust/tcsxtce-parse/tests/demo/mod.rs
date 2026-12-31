//! The `--resolve-open` readings the demo mission is read with, from
//! the files of `tests/mission/demo-resolve-open/`, one an issue, which
//! the Makefile and the tests of every language read too.

use std::path::PathBuf;

use tcsxtce_parse::resolve::Resolutions;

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
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/mission/demo-resolve-open"
    );
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .expect("the demo's readings")
        .map(|e| e.expect("the demo's readings").path())
        .filter(|p| p.extension().is_some_and(|x| x == "txt"))
        .collect();
    files.sort();
    let mut out = Vec::new();
    for f in files {
        let text = std::fs::read_to_string(f).expect("a demo reading");
        out.extend(
            text.lines()
                .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
                .map(str::to_owned),
        );
    }
    out.join(",")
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
