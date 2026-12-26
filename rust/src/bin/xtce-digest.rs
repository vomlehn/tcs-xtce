//! `xtce-digest [--set] FILE...`: prints the SHA-256 digest of what each
//! XTCE document means, `FILE: DIGEST`, in the order given, after checking
//! that it is valid XTCE. With `--set`, the documents are one mission split
//! across several files, and it prints the one digest of the set instead,
//! which doesn't depend on the order of the files. The first document that
//! can't be read or isn't valid XTCE is reported, and ends the command with
//! status 1; bad arguments end it with status 2.
//!
//! The command line only: the digest is `tcsxtce_parse::digest`'s.

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use tcsxtce_parse::digest::{checked_digest_with, digest_set};
use tcsxtce_parse::resolve::Resolutions;

/// The command line.
#[derive(Parser)]
#[command(
    name = "xtce-digest",
    about = "Prints the SHA-256 digest of what each XTCE document means"
)]
struct Args {
    /// Print the one digest of the set of documents.
    #[arg(long)]
    set: bool,
    /// A directory holding OMG's XTCE 1.3 schema as xtce-1.3.xsd, which
    /// each document is checked against, to look in first.
    #[arg(long, value_name = "DIR")]
    schema_dir: Option<PathBuf>,
    /// An XTCE document.
    #[arg(required = true, value_name = "FILE")]
    files: Vec<PathBuf>,
}

/// Reports why a document couldn't be digested.
///
/// # Arguments
///
/// * `name`    - The document's file name.
/// * `message` - What went wrong.
///
/// # Returns
///
/// The exit status for a document that fails, 1.
fn fail(name: &std::path::Path, message: impl std::fmt::Display) -> ExitCode {
    eprintln!("xtce-digest: {}: {message}", name.display());
    ExitCode::from(1)
}

/// Runs the command (see the module documentation).
///
/// # Returns
///
/// The exit status: 0 on success, 1 if a document can't be read or isn't
/// valid XTCE.
fn main() -> ExitCode {
    let args = Args::parse();
    let mut settings = Resolutions::default();
    settings.set_schema_dir(args.schema_dir.clone());
    if args.set {
        let mut documents = Vec::with_capacity(args.files.len());
        for name in &args.files {
            let data = match std::fs::read(name) {
                Ok(d) => d,
                Err(e) => return fail(name, e),
            };
            if let Err(e) = checked_digest_with(&data, &settings) {
                return fail(name, e);
            }
            documents.push(data);
        }
        return match digest_set(&documents) {
            Ok(d) => {
                println!("{d}");
                ExitCode::SUCCESS
            }
            Err(e) => fail(&args.files[0], e),
        };
    }
    let mut out = std::io::stdout().lock();
    for name in &args.files {
        let digest =
            std::fs::read(name)
                .map_err(|e| e.to_string())
                .and_then(|d| {
                    checked_digest_with(&d, &settings)
                        .map_err(|e| e.to_string())
                });
        match digest {
            Ok(d) => {
                // Flushed at once, so a failure later leaves it printed.
                let _ = writeln!(out, "{}: {d}", name.display());
                let _ = out.flush();
            }
            Err(e) => return fail(name, e),
        }
    }
    ExitCode::SUCCESS
}
