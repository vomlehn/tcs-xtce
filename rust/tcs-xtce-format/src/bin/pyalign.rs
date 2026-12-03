//! `pyalign [--check] FILE...`: lays out each Python file in the compact
//! aligned style, or with `--check` reports the files whose layout would
//! change. It takes the command line of `python3 -m
//! tcs_xtce.binding.pyalign` and gives its messages and exit statuses.

// Shared between threads by ownership alone.
#![forbid(unsafe_code)]

use std::process::ExitCode;

use tcs_xtce_format::pyalign::align;

/// The usage line, as Python's argparse writes it.
const USAGE: &str = "usage: pyalign [-h] [--check] FILE [FILE ...]";

/// The help text after the usage line: the Python module's docstring and
/// the arguments.
const HELP: &str = "
Lay out Python statements in the compact aligned style.

Continuation lines line up under the bracket they continue, items are
packed, and closers stay at the end of the last line.  A bracket whose
contents would need more lines aligned than hung, or that holds comments,
uses a compact hanging indent instead.  Long values after ``=`` or
``return``, and long ``if`` conditions, are put in parentheses so that they
can break, and long string literals are split at spaces and tags.

``align`` applies this to every statement that spans several lines.  It is
how the generators lay out the Python they write, after ``wrap`` has
broken lines that are too long, and it matches the style of the
hand-written Python.

The layout engine is a pretty-printer in the style of Wadler's \"prettier
printer\", with Prettier's ``fill`` and two additions: ``align``, which
indents to the current column, and ``choose``, which tries an aligned and
a hanging layout and keeps the better.

positional arguments:
  FILE

options:
  -h, --help  show this help message and exit
  --check     change nothing; fail if a file would change
";

/// What the command line asks for.
#[derive(Debug, Default)]
struct Args {
    /// Whether to check the files rather than change them.
    check: bool,
    /// The files.
    files: Vec<String>,
}

/// What parsing the command line ends in, other than arguments to run
/// with.
enum Stop {
    /// Help was asked for.
    Help,
    /// The command line is wrong; the message says why.
    Usage(String),
}

/// Parses the command line as Python's argparse parses pyalign's: `-h`,
/// `--help` and `--check`, long options abbreviated to any unambiguous
/// prefix, `--` ending the options.
///
/// # Arguments
///
/// * `argv` - The arguments, without the program's name.
///
/// # Returns
///
/// The arguments.
///
/// # Errors
///
/// Stops for help, or with argparse's message for a wrong command line.
fn parse(argv: &[String]) -> Result<Args, Stop> {
    let mut args = Args::default();
    let mut unknown: Vec<&str> = Vec::new();
    let mut options = true;
    for a in argv {
        if !options || a == "-" || !a.starts_with('-') {
            args.files.push(a.clone());
            continue;
        }
        if a == "--" {
            options = false;
            continue;
        }
        if a == "-h" {
            return Err(Stop::Help);
        }
        let (name, value) = match a.split_once('=') {
            Some((n, v)) if a.starts_with("--") => (n, Some(v)),
            _ => (a.as_str(), None),
        };
        let long = name.len() > 2 && name.starts_with("--");
        let check = long && "--check".starts_with(name);
        let help = long && "--help".starts_with(name);
        if check && !help {
            if let Some(v) = value {
                return Err(Stop::Usage(format!(
                    "argument --check: ignored explicit argument '{v}'"
                )));
            }
            args.check = true;
        } else if help && !check {
            if let Some(v) = value {
                return Err(Stop::Usage(format!(
                    "argument -h/--help: ignored explicit argument '{v}'"
                )));
            }
            return Err(Stop::Help);
        } else {
            unknown.push(a);
        }
    }
    if args.files.is_empty() {
        return Err(Stop::Usage(
            "the following arguments are required: FILE".to_string(),
        ));
    }
    if !unknown.is_empty() {
        return Err(Stop::Usage(format!(
            "unrecognized arguments: {}",
            unknown.join(" ")
        )));
    }
    Ok(args)
}

/// Reads a file as Python's text mode does: UTF-8, with `\r\n` and `\r`
/// read as `\n`.
///
/// # Arguments
///
/// * `name` - The file.
///
/// # Returns
///
/// Its text.
///
/// # Errors
///
/// Fails with a message if the file can't be read or isn't UTF-8.
fn read(name: &str) -> Result<String, String> {
    let bytes = std::fs::read(name).map_err(|e| format!("{name}: {e}"))?;
    let text = String::from_utf8(bytes).map_err(|e| format!("{name}: {e}"))?;
    Ok(text.replace("\r\n", "\n").replace('\r', "\n"))
}

/// Lays out the files, or checks them.
///
/// # Arguments
///
/// * `args` - What the command line asks for.
///
/// # Returns
///
/// The names of the files whose layout changes.
///
/// # Errors
///
/// Fails with a message if a file can't be read, written or laid out.
fn run(args: &Args) -> Result<Vec<String>, String> {
    let mut changed = Vec::new();
    for name in &args.files {
        let src = read(name)?;
        let new = align(&src).map_err(|e| format!("{name}: {e}"))?;
        if new != src {
            changed.push(name.clone());
            if !args.check {
                std::fs::write(name, new)
                    .map_err(|e| format!("{name}: {e}"))?;
            }
        }
    }
    Ok(changed)
}

/// Runs `pyalign [--check] FILE...`.
///
/// # Returns
///
/// The exit status: 1 if `--check` finds a file to change or something
/// fails, 2 for a wrong command line, else 0.
fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let args = match parse(&argv) {
        Ok(args) => args,
        Err(Stop::Help) => {
            print!("{USAGE}\n{HELP}");
            return ExitCode::SUCCESS;
        }
        Err(Stop::Usage(msg)) => {
            eprintln!("{USAGE}\npyalign: error: {msg}");
            return ExitCode::from(2);
        }
    };
    match run(&args) {
        Ok(changed) => {
            if args.check && !changed.is_empty() {
                for name in &changed {
                    eprintln!("pyalign: {name} is not laid out");
                }
                return ExitCode::from(1);
            }
            ExitCode::SUCCESS
        }
        Err(msg) => {
            eprintln!("pyalign: {msg}");
            ExitCode::from(1)
        }
    }
}
