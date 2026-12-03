//! Writes the code that `tcs-xtce --lang LANG` generates for a mission
//! before it is laid out (before rustfmt or wrapping), for comparing with
//! the Python generators' text: `emit_raw [--lang=LANG]
//! [--dynamic-allocations=false] [--prefix=P] [--skip-unsupported]
//! [--dialect=D] [--resolve-open=R]... INPUT...`, LANG `rust` (the
//! default), `c`, `c++` or `python`. The generated header names the
//! documents as `tcs-xtce` does by default. It exits with 1, saying why,
//! if the mission doesn't compile or the generator fails, and 2 for bad
//! arguments.

use std::process::ExitCode;

use tcsxtce_parse::compile::compile_documents;
use tcsxtce_parse::resolve::Resolutions;
use tcsxtce_parse::Document;

/// Reads the documents named on the command line and writes their Rust.
///
/// # Returns
///
/// Success, or failure after saying why on standard error.
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (opts, files): (Vec<&String>, Vec<&String>) =
        args.iter().partition(|a| a.starts_with("--"));
    let value = |name: &str| {
        opts.iter()
            .filter_map(|o| o.strip_prefix(&format!("--{name}=")))
            .collect::<Vec<_>>()
    };
    if files.is_empty() {
        eprintln!(
            "usage: emit_raw [--lang=LANG] [--dynamic-allocations=false] \
             [--prefix=P] [--skip-unsupported] [--dialect=D] \
             [--resolve-open=R]... INPUT..."
        );
        return ExitCode::from(2);
    }
    let alloc = value("dynamic-allocations").last() != Some(&"false");
    let lang = value("lang").last().copied().unwrap_or("rust");
    let prefix = value("prefix").last().copied();
    let skip = opts.iter().any(|o| *o == "--skip-unsupported");
    let dialect = value("dialect").last().copied();
    let resolve = match Resolutions::parse(value("resolve-open")) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("emit_raw: {e}");
            return ExitCode::from(2);
        }
    };
    let mut docs = Vec::new();
    for f in &files {
        let read = std::fs::read(f).map_err(|e| e.to_string());
        match read
            .and_then(|b| Document::from_bytes(&b).map_err(|e| e.to_string()))
        {
            Ok(d) => docs.push(d),
            Err(e) => {
                eprintln!("emit_raw: {f}: {e}");
                return ExitCode::FAILURE;
            }
        }
    }
    let roots = docs.iter().map(|d| &d.root).collect();
    let mission = match compile_documents(roots, skip, dialect, resolve) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("emit_raw: {e}");
            return ExitCode::FAILURE;
        }
    };
    let source: Vec<&str> = files
        .iter()
        .map(|f| f.rsplit('/').next().unwrap_or(f))
        .collect();
    let source = source.join(", ");
    let code = match lang {
        "rust" => Ok(tcs_xtce::emit::rust::emit(&mission, &source, alloc)),
        "python" => tcs_xtce::emit::python::emit(&mission, &source),
        "c" | "c++" => tcs_xtce::emit::c::emit(&mission, &source, prefix),
        l => {
            eprintln!("emit_raw: unknown language {l}");
            return ExitCode::from(2);
        }
    };
    match code {
        Ok(c) => {
            print!("{c}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("emit_raw: {e}");
            ExitCode::FAILURE
        }
    }
}
