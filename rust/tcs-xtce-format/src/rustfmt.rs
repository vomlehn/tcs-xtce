//! Formats Rust as `cargo fmt` would: the binding generator's `rustfmt`,
//! which runs the `rustfmt` program found on the `PATH`.

use std::io::Write;
use std::process::{Command, Stdio};

use crate::wrap::{
    split_rust_strings, split_wide_rust_strings, wrap, Lang, WIDTH,
};
use crate::Error;

/// Formats Rust with rustfmt at the project's line width, then wraps what
/// rustfmt leaves too long, and formats it again.
///
/// # Arguments
///
/// * `text` - The Rust source.
///
/// # Returns
///
/// The formatted source, as cargo fmt would leave it.
///
/// # Errors
///
/// Fails if rustfmt is missing or fails; the message is what the Python
/// exits with, less its `error: `.
pub fn rustfmt(text: &str) -> Result<String, Error> {
    // Once rustfmt has laid out the code, split the literals still too
    // wide, wrap what it left too long, and format it again, so that it is
    // what cargo fmt would make of it.
    let text = split_wide_rust_strings(&run(&split_rust_strings(text))?, WIDTH);
    let text = wrap(&text, Lang::Rust, WIDTH);
    Ok(wrap(
        &split_wide_rust_strings(&run(&text)?, WIDTH),
        Lang::Rust,
        WIDTH,
    ))
}

/// Runs rustfmt once over Rust source, at the project's line width.
///
/// # Arguments
///
/// * `text` - The Rust source.
///
/// # Returns
///
/// The source as rustfmt lays it out.
///
/// # Errors
///
/// Fails if rustfmt can't be found or run, or fails.
fn run(text: &str) -> Result<String, Error> {
    let missing = || Error {
        message: "rustfmt is required to generate Rust code".to_string(),
    };
    let exe = which::which("rustfmt").map_err(|_| missing())?;
    let width = format!("max_width={WIDTH}");
    let mut child = Command::new(exe)
        .args(["--edition", "2021", "--config", &width, "--emit", "stdout"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| missing())?;
    // Feed rustfmt from a thread of its own, so that a large output can't
    // block it while its input is being written.
    let mut stdin = child.stdin.take().expect("stdin is piped");
    let input = text.to_string();
    let feeder = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
    let out = child.wait_with_output().map_err(|e| Error {
        message: format!("rustfmt failed:\n{e}"),
    })?;
    // A write error means rustfmt stopped reading; its status says why.
    let _ = feeder.join();
    if !out.status.success() {
        return Err(Error {
            message: format!(
                "rustfmt failed:\n{}",
                String::from_utf8_lossy(&out.stderr)
            ),
        });
    }
    String::from_utf8(out.stdout).map_err(|e| Error {
        message: format!("rustfmt failed:\nits output isn't UTF-8: {e}"),
    })
}
