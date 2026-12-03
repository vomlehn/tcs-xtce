//! `tcs-xtce-binding --xsd SCHEMA [--rust FILE] [--python FILE]
//! [--pyo3 FILE] [--c-rust FILE] [--c-header FILE] [--sample DIR]`:
//! generates the XTCE binding from the schema: tcsxtce-parse's Rust
//! types, reader and typed callbacks, the Python binding, and the C
//! binding of libtcsxtce-parse. Each file is written only if it changes,
//! and its name printed when it is.
//!
//! The command line only: the generator is the `tcs_xtce_binding`
//! library's.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use tcs_xtce_binding::{generate, write_if_changed, Request};

/// The command line.
#[derive(Parser)]
#[command(
    name = "tcs-xtce-binding",
    about = "Generates the XTCE XML binding from the XTCE schema"
)]
struct Args {
    /// Path to SpaceSystem.xsd.
    #[arg(long, value_name = "XSD")]
    xsd: PathBuf,
    /// Output path of the generated Rust module.
    #[arg(long, value_name = "FILE")]
    rust: Option<PathBuf>,
    /// Output path of the generated Python module.
    #[arg(long, value_name = "FILE")]
    python: Option<PathBuf>,
    /// Output path of the generated Rust conversions between the Rust and
    /// Python bindings.
    #[arg(long, value_name = "FILE")]
    pyo3: Option<PathBuf>,
    /// Output path of the Rust of the C binding: tcsxtce-parse-c's
    /// generated module.
    #[arg(long, value_name = "FILE")]
    c_rust: Option<PathBuf>,
    /// The C header whose marked part the C binding's declarations
    /// replace.
    #[arg(long, value_name = "FILE")]
    c_header: Option<PathBuf>,
    /// Write schema-covering sample documents to this directory.
    #[arg(long, value_name = "DIR")]
    sample: Option<PathBuf>,
    /// Write the code as the emitters make it, without laying it out.
    #[arg(long)]
    no_layout: bool,
}

/// Runs the command (see the module documentation).
///
/// # Returns
///
/// The exit status: 0 on success, 1 if the schema can't be read or
/// bound, or a file can't be written.
fn main() -> ExitCode {
    let args = Args::parse();
    let req = Request {
        rust: args.rust,
        python: args.python,
        pyo3: args.pyo3,
        sample: args.sample,
        c_rust: args.c_rust,
        c_header: args.c_header,
        layout: !args.no_layout,
    };
    let run = || -> Result<(), tcs_xtce_binding::Error> {
        for (path, text) in generate(&args.xsd, &req)? {
            if write_if_changed(&path, &text)? {
                println!("generated {}", path.display());
            }
        }
        Ok(())
    };
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("tcs-xtce-binding: error: {e}");
            ExitCode::from(1)
        }
    }
}
