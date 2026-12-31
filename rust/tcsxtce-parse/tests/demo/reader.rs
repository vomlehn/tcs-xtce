//! Reads the `--resolve-open` readings the demo mission is read with from
//! the files of `tests/mission/demo-resolve-open/`, one an issue. Shared
//! by the tests of tcsxtce-parse (through `demo/mod.rs`) and of the
//! tcs-xtce crate (through `rust/tests/support/mod.rs`), each giving the
//! directory, which they find from their own crate's directory; the
//! Makefile and the tests of every other language read the files too.

use std::path::{Path, PathBuf};

/// Gives the demo mission's readings, as one `--resolve-open` value: every
/// `*.txt` file of a directory, in the order of their names, lines
/// starting with `#` and empty lines left out.
///
/// # Arguments
///
/// * `dir` - The directory: `tests/mission/demo-resolve-open`.
///
/// # Returns
///
/// The readings, separated by commas.
///
/// # Panics
///
/// If the directory or a file in it can't be read.
pub fn read(dir: &Path) -> String {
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
