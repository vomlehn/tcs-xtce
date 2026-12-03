//! Runs the cases `tests/format_check.py` gives it through this crate, so
//! that the script can compare the results with the Python's.
//!
//! Usage: `format_check CASES RESULTS`. CASES is a JSON array of cases,
//! each an object with an `op` and its arguments:
//!
//! - `{"op": "wrap", "text": ..., "lang": "c"|"python"|"rust",
//!   "width": ...}`
//! - `{"op": "rustfmt", "text": ...}`
//! - `{"op": "split_rust_strings", "text": ...}`
//! - `{"op": "align", "text": ...}`
//! - `{"op": "textwrap", "text": ..., "width": ..., "initial_indent": ...,
//!   "subsequent_indent": ..., "break_long_words": ...,
//!   "break_on_hyphens": ...}`: [`textwrap::wrap`] when both breaks are
//!   on, which they are when left out, else [`textwrap::wrap_with`]
//!
//! RESULTS gets a JSON array of the results, in the same order: each
//! `{"ok": ...}`, a string or, for textwrap, a list of strings, or
//! `{"err": message}`.

#![forbid(unsafe_code)]

use std::process::ExitCode;

use serde_json::{json, Value};
use tcs_xtce_format::wrap::Lang;
use tcs_xtce_format::{pyalign, rustfmt, textwrap, wrap};

/// Gives a string argument of a case.
///
/// # Arguments
///
/// * `case` - The case.
/// * `name` - The argument's name.
///
/// # Returns
///
/// The argument, or "" if it is missing.
fn arg<'a>(case: &'a Value, name: &str) -> &'a str {
    case[name].as_str().unwrap_or("")
}

/// Gives a width argument of a case.
///
/// # Arguments
///
/// * `case` - The case.
///
/// # Returns
///
/// The width, or 80 if it is missing.
fn width(case: &Value) -> usize {
    case["width"].as_u64().map_or(80, |w| w as usize)
}

/// Gives a boolean argument of a case.
///
/// # Arguments
///
/// * `case` - The case.
/// * `name` - The argument's name.
///
/// # Returns
///
/// The argument, or true if it is missing.
fn flag(case: &Value, name: &str) -> bool {
    case[name].as_bool().unwrap_or(true)
}

/// Runs one case.
///
/// # Arguments
///
/// * `case` - The case.
///
/// # Returns
///
/// Its result: `{"ok": ...}` or `{"err": message}`.
fn run(case: &Value) -> Value {
    let text = arg(case, "text");
    let result = match arg(case, "op") {
        "wrap" => {
            let lang = match arg(case, "lang") {
                "c" => Lang::C,
                "python" => Lang::Python,
                "rust" => Lang::Rust,
                other => return json!({"err": format!("lang {other}")}),
            };
            Ok(json!(wrap::wrap(text, lang, width(case))))
        }
        "split_rust_strings" => Ok(json!(wrap::split_rust_strings(text))),
        "rustfmt" => rustfmt::rustfmt(text).map(|s| json!(s)),
        "align" => pyalign::align(text).map(|s| json!(s)),
        "textwrap" => {
            let opts = textwrap::Options {
                initial_indent: arg(case, "initial_indent"),
                subsequent_indent: arg(case, "subsequent_indent"),
                break_long_words: flag(case, "break_long_words"),
                break_on_hyphens: flag(case, "break_on_hyphens"),
            };
            let lines = if opts.break_long_words && opts.break_on_hyphens {
                textwrap::wrap(
                    text,
                    width(case),
                    opts.initial_indent,
                    opts.subsequent_indent,
                )
            } else {
                textwrap::wrap_with(text, width(case), &opts)
            };
            Ok(json!(lines))
        }
        other => return json!({"err": format!("op {other}")}),
    };
    match result {
        Ok(v) => json!({ "ok": v }),
        Err(e) => json!({"err": e.message}),
    }
}

/// Runs the cases named on the command line.
///
/// # Returns
///
/// 0, or 2 if the command line or the cases are wrong.
fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().collect();
    if argv.len() != 3 {
        eprintln!("usage: format_check CASES RESULTS");
        return ExitCode::from(2);
    }
    let cases: Vec<Value> = match std::fs::read(&argv[1])
        .map_err(|e| e.to_string())
        .and_then(|b| serde_json::from_slice(&b).map_err(|e| e.to_string()))
    {
        Ok(c) => c,
        Err(e) => {
            eprintln!("format_check: {}: {e}", argv[1]);
            return ExitCode::from(2);
        }
    };
    let results: Vec<Value> = cases.iter().map(run).collect();
    let out = serde_json::to_vec(&results).expect("results serialize");
    if let Err(e) = std::fs::write(&argv[2], out) {
        eprintln!("format_check: {}: {e}", argv[2]);
        return ExitCode::from(2);
    }
    ExitCode::SUCCESS
}
