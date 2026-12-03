//! `tcs-xtce INPUT... OUTPUT --lang {c,c++,rust,python}`: reads a mission's
//! XTCE documents and writes their packet codecs in one language, or with
//! `--size-report` or a `--dump-*` option something else about them (see
//! `tcs_xtce::cli::HELP`).
//!
//! The command line only: it is `tcs_xtce::cli::run`'s.

use std::process::ExitCode;

/// Runs the command.
///
/// # Returns
///
/// The exit status: 0 on success, 1 on failure, 2 for bad arguments.
fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let status = tcs_xtce::cli::run(
        &argv,
        &mut std::io::stdout().lock(),
        &mut std::io::stderr().lock(),
    );
    ExitCode::from(u8::try_from(status).unwrap_or(1))
}
