//! The `tcs-xtce` command line: the parser's options, messages, warnings,
//! exit statuses and rules for writing files, in the form of the Python
//! command it replaced, whose argparse set them. [`HELP`] says what it
//! does.
//!
//! This is the command line only: it reads the documents with
//! `tcsxtce-parse`, and the work is the generators' ([`crate::emit`]), the
//! size report's ([`crate::report`]) and the parser's dumps of its model.
//! [`run`] takes the arguments and the output streams, so that tests can
//! run it.

use std::io::Write;
use std::path::Path;

use clap::error::{ContextKind, ContextValue, ErrorKind};
use clap::{Arg, ArgAction, ArgMatches, Command};
use tcsxtce_parse::behaviour::Allowed;
use tcsxtce_parse::compile::{Compiler, SourceDocument};
use tcsxtce_parse::leap::LeapTable;
use tcsxtce_parse::model::{DocumentName, Mission};
use tcsxtce_parse::resolve::Resolutions;
use tcsxtce_parse::setting::{render, Spelling};
use tcsxtce_parse::{dump, pyfmt, stages, Document};

use crate::emit::{generate, LANGS};
use crate::report::report;

/// The usage line of every usage error, in argparse's form at 80 columns.
pub const USAGE: &str = "\
usage: tcs-xtce [-h] [--lang {c,c++,rust,python}] [--prefix PREFIX]
                [--skip-unsupported]
                [--resolve-open ISSUE:RESOLUTION[,...]]
                [--match-implementation DEPARTURE:IMPLEMENTATION[,...]]
                [--allow-behaviour KIND[,...]]
                [--size-report] [--dump-model] [--dump-types]
                [--dump-containers]
                [--dump-commands] [--dynamic-allocations {true,false}]
                [--fatal-warnings] [--source-name SOURCE_NAME]
                [--leap-seconds FILE] [--schema-dir DIR]
                [--download-schemas] [--list-dropped]
                INPUT... OUTPUT [INPUT... OUTPUT ...]
";

/// What `--help` prints, in argparse's form at 80 columns.
pub const HELP: &str = "\
usage: tcs-xtce [-h] [--lang {c,c++,rust,python}] [--prefix PREFIX]
                [--skip-unsupported]
                [--resolve-open ISSUE:RESOLUTION[,...]]
                [--match-implementation DEPARTURE:IMPLEMENTATION[,...]]
                [--allow-behaviour KIND[,...]]
                [--size-report] [--dump-model] [--dump-types]
                [--dump-containers]
                [--dump-commands] [--dynamic-allocations {true,false}]
                [--fatal-warnings] [--source-name SOURCE_NAME]
                [--leap-seconds FILE] [--schema-dir DIR]
                [--download-schemas] [--list-dropped]
                INPUT... OUTPUT [INPUT... OUTPUT ...]

Command line: ``tcs-xtce INPUT... OUTPUT --lang {c,c++,rust,python}``.

Reads the mission's XTCE documents INPUT... and writes their packet codecs
to OUTPUT in one language; OUTPUT ``-`` is standard output.  ``c`` and
``c++`` write the same header, which compiles both as C11 and as C++.

A mission may be split across several documents, as Yamcs allows: each
document's root SpaceSystem sits at the top of one tree, so a reference
such as ``/PUS/pus-tm`` can name a container in the document whose root
SpaceSystem is ``PUS``.  Code is written for the packets of every document.
List the documents that others build on first: the mission, and the
default C prefix, are named for the last.

``--dynamic-allocations false`` generates code that allocates no heap memory
after initialization: Rust gets fixed-capacity arrays, strings and binary
fields, and C and C++ never allocate either way.  Python allocates every
object on the heap, so it accepts only ``true``.

Warnings go to standard error, and the code is written all the same:
binary data whose size another value gives, with nothing in the document
to bound it below the maximum field size has no maximum size, and the
generated code's buffer for it is the maximum field size instead.
``--fatal-warnings`` makes any warning fail the run, as GNU ld's does:
each is still printed, the output is not written, and the exit status
is 1.

A loop in the document -- a type, container or meta-command that inherits
from or includes itself, or streams that feed one another -- is always an
error, which ``--skip-unsupported`` does not skip.  Nor does it skip an
issue in the documents, such as a reference that names nothing or a type
that doesn't fit what uses it: the run fails, listing each under ``issues in
the XTCE documents``.

``tcs-xtce INPUT... [OUTPUT] --size-report`` instead reports, for each
packet, the bits every field uses on the wire and the bits the document says
it needs.  It refuses what generating code refuses; with
``--skip-unsupported`` it lists what it leaves out.  OUTPUT may be left out
when there is only one INPUT, and the report goes to standard output.

``tcs-xtce INPUT... [OUTPUT] --dump-model`` instead writes the resolved model
the code would be generated from, as canonical text.  OUTPUT may be left out,
as for ``--size-report``.  ``--dump-types`` writes each parameter and
argument type alone instead, resolved whether or not the rest of the mission
compiles; ``--dump-containers`` writes each telemetry container as it is
compiled alone; and ``--dump-commands`` each meta-command and message,
compiled after the containers.

positional arguments:
  INPUT... OUTPUT       the mission's XTCE documents, then the file to write
                        (- for standard output; with --size-report and one
                        INPUT, it may be left out)

options:
  -h, --help            show this help message and exit
  --lang {c,c++,rust,python}
                        language to generate; c and c++ both write a header
                        usable from C and C++
  --prefix PREFIX       prefix of every C/C++ name (default: the root
                        SpaceSystem name in snake_case, then _)
  --skip-unsupported    leave out containers and meta-commands that use
                        unsupported XTCE features instead of failing
  --resolve-open ISSUE:RESOLUTION[,...]
                        how to resolve what XTCE leaves undefined, ambiguous
                        or contradictory, such as overlap:runtime-error; may be
                        given more than once, a later one winning (see
                        'Resolving open issues: --resolve-open' in the
                        manual)
  --match-implementation DEPARTURE:IMPLEMENTATION[,...]
                        copy another implementation's departure from XTCE,
                        such as element-namespace:yamcs; may be given more
                        than once (see 'Matching other implementations:
                        --match-implementation' in the manual)
  --allow-behaviour KIND[,...]
                        in a build without the behaviour feature, read
                        documents with these kinds of behaviour, leaving them
                        unevaluated, instead of refusing them: alarms,
                        algorithms, calibrators, verifiers or all; may be
                        given more than once (see 'Structure and behaviour:
                        --allow-behaviour' in the manual)
  --size-report         instead of code, report the bits each packet field
                        uses and the bits the document says it needs
  --dump-model          instead of code, write the resolved model as canonical
                        text
  --dump-types          instead of code, write each parameter and argument
                        type, resolved alone, as canonical text
  --dump-containers     instead of code, write each telemetry container,
                        compiled alone, as canonical text
  --dump-commands       instead of code, write each meta-command and message,
                        compiled after the containers, as canonical text
  --dynamic-allocations {true,false}
                        whether the generated code may allocate heap memory at
                        any time (true, the default) or only during
                        initialization (false)
  --fatal-warnings      fail, writing nothing, if there is any warning, after
                        printing them all
  --source-name SOURCE_NAME
                        name of the input recorded in the generated header
                        comment (default: the INPUT file names)
  --leap-seconds FILE   a leap-seconds.list, as the IERS, NIST and IANA
                        publish it, to convert dates and times written for
                        times counted from the TAI, GPS or J2000 epochs with,
                        instead of the table built in
  --schema-dir DIR      a directory holding OMG's XTCE 1.3 schema as
                        xtce-1.3.xsd, which every document is checked
                        against, to look in before the user's data
                        directory (see 'Finding OMG's schema' in the manual)
  --download-schemas    download from OMG any XTCE schema that reading an
                        XTCE 1.2 document needs and this machine hasn't,
                        rather than stopping (see 'Reading XTCE 1.2' in the
                        manual)
  --list-dropped        list each descriptive item of an XTCE 1.2 document
                        that XTCE 1.3 has no place for, and so is left out,
                        instead of only counting them
";

/// The options that take a value, with the choices of those that have
/// them.
const VALUED: [(&str, Option<&[&str]>); 9] = [
    ("lang", Some(&LANGS)),
    ("prefix", None),
    ("resolve-open", None),
    ("match-implementation", None),
    ("allow-behaviour", None),
    ("dynamic-allocations", Some(&["true", "false"])),
    ("source-name", None),
    ("leap-seconds", None),
    ("schema-dir", None),
];

/// The options that take no value.
const FLAGS: [&str; 9] = [
    "skip-unsupported",
    "download-schemas",
    "list-dropped",
    "size-report",
    "dump-model",
    "dump-types",
    "dump-containers",
    "dump-commands",
    "fatal-warnings",
];

/// The options that write something other than code, in the order the
/// Python names them.
const NO_CODE: [&str; 5] = [
    "size-report",
    "dump-model",
    "dump-types",
    "dump-containers",
    "dump-commands",
];

/// The exit status of a usage error.
pub const USAGE_STATUS: i32 = 2;

/// Why the command stops early: a usage error, or the exit status after
/// what it has written.
enum Stop {
    /// A usage error, with what it says.
    Usage(String),
    /// The exit status.
    Status(i32),
}

/// Builds the command line's parser.
///
/// # Returns
///
/// The clap command: its own help and errors are replaced by argparse's
/// (see [`clap_message`]).
fn command() -> Command {
    let mut cmd = Command::new("tcs-xtce")
        .disable_help_flag(true)
        .disable_version_flag(true)
        .infer_long_args(true)
        .args_override_self(true)
        .arg(
            Arg::new("files")
                .value_name("INPUT... OUTPUT")
                .num_args(0..)
                .action(ArgAction::Append),
        );
    for (name, _) in VALUED {
        let action = if matches!(
            name,
            "resolve-open" | "match-implementation" | "allow-behaviour"
        ) {
            ArgAction::Append
        } else {
            ArgAction::Set
        };
        cmd = cmd.arg(
            Arg::new(name)
                .long(name)
                .num_args(1)
                .allow_hyphen_values(false)
                .action(action),
        );
    }
    for name in FLAGS {
        cmd = cmd.arg(Arg::new(name).long(name).action(ArgAction::SetTrue));
    }
    cmd
}

/// Lists the long options a prefix could name, as argparse's
/// abbreviations do.
///
/// # Arguments
///
/// * `prefix` - The option as given, with its leading `--`.
///
/// # Returns
///
/// Each option it is a prefix of, with its `--`, in the order argparse
/// lists them.
fn matching(prefix: &str) -> Vec<String> {
    let all = std::iter::once("help")
        .chain(VALUED.iter().map(|v| v.0))
        .chain(FLAGS)
        .map(|o| format!("--{o}"));
    let mut out: Vec<String> = all.filter(|o| o.starts_with(prefix)).collect();
    // argparse lists them in the order they were added: --help, --lang,
    // --prefix, --skip-unsupported, --resolve-open,
    // --match-implementation, --allow-behaviour, --size-report, the dumps,
    // --dynamic-allocations, --fatal-warnings, --source-name,
    // --leap-seconds, --schema-dir.
    let order = [
        "--help",
        "--lang",
        "--prefix",
        "--skip-unsupported",
        "--resolve-open",
        "--match-implementation",
        "--allow-behaviour",
        "--size-report",
        "--dump-model",
        "--dump-types",
        "--dump-containers",
        "--dump-commands",
        "--dynamic-allocations",
        "--fatal-warnings",
        "--source-name",
        "--leap-seconds",
        "--schema-dir",
        "--download-schemas",
        "--list-dropped",
    ];
    out.sort_by_key(|o| order.iter().position(|x| x == o));
    out
}

/// Lists the options of a command line that argparse doesn't know, as it
/// reports them: all together, after the first that is ambiguous.
///
/// # Arguments
///
/// * `argv` - The arguments, without the program name.
///
/// # Returns
///
/// What argparse says of them.
fn unrecognized(argv: &[String]) -> String {
    let mut unknown = Vec::new();
    for a in argv.iter().take_while(|a| *a != "--") {
        if !a.starts_with('-') || a == "-" {
            continue;
        }
        let name = a.split('=').next().unwrap_or(a);
        let m = if name.starts_with("--") {
            matching(name)
        } else {
            Vec::new()
        };
        if m.len() > 1 {
            return format!(
                "ambiguous option: {a} could match {}",
                m.join(", ")
            );
        }
        if m.is_empty() {
            unknown.push(a.as_str());
        }
    }
    format!("unrecognized arguments: {}", unknown.join(" "))
}

/// Turns a clap error into what argparse says of the same mistake.
///
/// # Arguments
///
/// * `e`    - The error.
/// * `argv` - The arguments, without the program name.
///
/// # Returns
///
/// The message, without argparse's `tcs-xtce: error: `.
fn clap_message(e: &clap::Error, argv: &[String]) -> String {
    let arg = match e.get(ContextKind::InvalidArg) {
        Some(ContextValue::String(s)) => s.clone(),
        _ => String::new(),
    };
    // clap names an option with its value's name: `--lang <lang>`.
    let opt = arg.split_whitespace().next().unwrap_or("").to_string();
    match e.kind() {
        ErrorKind::UnknownArgument => unrecognized(argv),
        ErrorKind::InvalidValue
        | ErrorKind::NoEquals
        | ErrorKind::WrongNumberOfValues
        | ErrorKind::TooFewValues => {
            format!("argument {opt}: expected one argument")
        }
        ErrorKind::ArgumentConflict | ErrorKind::TooManyValues => {
            format!("unrecognized arguments: {arg}")
        }
        _ => {
            let text = e.to_string();
            let first = text.lines().next().unwrap_or("").to_string();
            first.trim_start_matches("error: ").to_string()
        }
    }
}

/// Checks that each option with choices was given one, in the order they
/// were given, as argparse does.
///
/// # Arguments
///
/// * `m` - The parsed arguments.
///
/// # Returns
///
/// What argparse says of the first that wasn't, if any.
fn check_choices(m: &ArgMatches) -> Option<String> {
    let mut given: Vec<(usize, String)> = Vec::new();
    for (name, choices) in VALUED {
        let (Some(choices), Some(v)) = (choices, m.get_one::<String>(name))
        else {
            continue;
        };
        if choices.contains(&v.as_str()) {
            continue;
        }
        let at = m.index_of(name).unwrap_or(0);
        given.push((
            at,
            format!(
                "argument --{name}: invalid choice: {} (choose from {})",
                pyfmt::repr(v),
                choices.join(", ")
            ),
        ));
    }
    given.sort();
    given.into_iter().next().map(|g| g.1)
}

/// Gives a path's last component, as Python's `PurePosixPath.name` does.
///
/// # Arguments
///
/// * `p` - The path.
///
/// # Returns
///
/// The last component that isn't `.`, or nothing for the root or `.`.
fn path_name(p: &str) -> &str {
    p.split('/')
        .rfind(|c| !c.is_empty() && *c != ".")
        .unwrap_or("")
}

/// Gives a path's extension, as Python's `PurePath.suffix` does.
///
/// # Arguments
///
/// * `p` - The path.
///
/// # Returns
///
/// The last `.` of its name and what follows, or nothing if the name
/// starts with its only `.` or ends with a `.`.
fn suffix(p: &str) -> &str {
    let name = path_name(p);
    match name.rfind('.') {
        Some(i) if i > 0 && i < name.len() - 1 => &name[i..],
        _ => "",
    }
}

/// Describes an error reading a file as Python's `OSError` does.
///
/// # Arguments
///
/// * `e`    - The error.
/// * `name` - The file's name.
///
/// # Returns
///
/// `[Errno N] what: 'name'`, or the error's own text if it isn't the
/// operating system's.
fn os_error(e: &std::io::Error, name: &str) -> String {
    match e.raw_os_error() {
        Some(n) => {
            let text = e.to_string();
            let what = text
                .strip_suffix(&format!(" (os error {n})"))
                .unwrap_or(&text);
            format!("[Errno {n}] {what}: {}", pyfmt::repr(name))
        }
        None => e.to_string(),
    }
}

/// Describes a document the binding can't read as Python's `XtceError`
/// does.
///
/// # Arguments
///
/// * `e` - The error.
///
/// # Returns
///
/// The line it is on and what is wrong, or only what is wrong if it is
/// on no line.
fn xtce_error(e: &tcsxtce_parse::Error) -> String {
    if e.line == 0 {
        e.message.clone()
    } else {
        format!("{}: {}", e.line, e.message)
    }
}

/// Writes text to a file, or to standard output. An unchanged file is
/// left alone, so make doesn't rebuild what depends on it.
///
/// # Arguments
///
/// * `path` - The file, its directories made as needed, or `None` for
///            standard output.
/// * `text` - What to write.
/// * `out`  - Standard output.
///
/// # Errors
///
/// If the directories or the file can't be made or written.
pub fn write(
    path: Option<&str>,
    text: &str,
    out: &mut dyn Write,
) -> std::io::Result<()> {
    let Some(path) = path else {
        return out.write_all(text.as_bytes());
    };
    let p = Path::new(path);
    if let Some(dir) = p.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)?;
    }
    if std::fs::read(p).ok().as_deref() != Some(text.as_bytes()) {
        std::fs::write(p, text)?;
    }
    Ok(())
}

/// Runs the command (see [`HELP`]).
///
/// # Arguments
///
/// * `argv` - The arguments, without the program name.
/// * `out`  - Standard output.
/// * `err`  - Standard error.
///
/// # Returns
///
/// The exit status: 0 on success, 1 if a document can't be read, has a
/// loop or an issue in it or uses something unsupported, or there was a
/// warning and `--fatal-warnings` was given. Bad arguments give 2.
pub fn run(argv: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    match main(argv, out, err) {
        Ok(()) => 0,
        Err(Stop::Status(s)) => s,
        Err(Stop::Usage(msg)) => {
            let msg = render(&msg, Spelling::CommandLine);
            let _ = writeln!(err, "{USAGE}tcs-xtce: error: {msg}");
            USAGE_STATUS
        }
    }
}

/// Tells what reading a document of an earlier XTCE version left out: a
/// note counting the items, or each item under `--list-dropped`.
///
/// # Arguments
///
/// * `err`   - Standard error.
/// * `name`  - The document's file, as given.
/// * `older` - The document read.
/// * `list`  - Whether `--list-dropped` asks for each item.
fn dropped(
    err: &mut dyn Write,
    name: &str,
    older: &crate::older::Older,
    list: bool,
) {
    let n = older.dropped.len();
    if n == 0 {
        return;
    }
    if list {
        for d in &older.dropped {
            let _ = writeln!(err, "tcs-xtce: {name}: left out: {d}");
        }
        return;
    }
    let v = older.version;
    let _ = writeln!(
        err,
        "tcs-xtce: {name}: note: {n} descriptive item{s} of this XTCE {v} \
         document, such as names, descriptions and ancillary data, {have} \
         no place in XTCE 1.3 and {were} left out; --list-dropped lists \
         them (see {m})",
        s = if n == 1 { "" } else { "s" },
        have = if n == 1 { "has" } else { "have" },
        were = if n == 1 { "was" } else { "were" },
        m = crate::older::MANUAL
    );
}

/// Says why the command failed, and gives its exit status, 1.
///
/// # Arguments
///
/// * `err` - Standard error.
/// * `msg` - What went wrong, with any setting it names marked, as the
///           library's messages are: it is named as an option.
///
/// # Returns
///
/// The failure, to return.
fn fail(err: &mut dyn Write, msg: &str) -> Stop {
    let msg = render(msg, Spelling::CommandLine);
    let _ = writeln!(err, "tcs-xtce: {msg}");
    Stop::Status(1)
}

/// Runs the command, as [`run`] does.
///
/// # Arguments
///
/// * `argv` - The arguments, without the program name.
/// * `out`  - Standard output.
/// * `err`  - Standard error.
///
/// # Errors
///
/// Why it stopped: a usage error, or the exit status of a failure it has
/// reported.
fn main(
    argv: &[String],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<(), Stop> {
    // argparse's -h, which its abbreviations --h, --he and --hel give too.
    let options = argv.iter().take_while(|a| *a != "--");
    if options.into_iter().any(|a| {
        a == "-h" || (a.len() >= 3 && "--help".starts_with(a.as_str()))
    }) {
        let _ = out.write_all(HELP.as_bytes());
        return Ok(());
    }
    let args =
        std::iter::once("tcs-xtce".to_string()).chain(argv.iter().cloned());
    let m = command()
        .try_get_matches_from(args)
        .map_err(|e| Stop::Usage(clap_message(&e, argv)))?;
    if let Some(msg) = check_choices(&m) {
        return Err(Stop::Usage(msg));
    }
    let usage = |s: String| Err(Stop::Usage(s));
    let files: Vec<String> = m
        .get_many::<String>("files")
        .map(|v| v.cloned().collect())
        .unwrap_or_default();
    if files.is_empty() {
        return usage(
            "the following arguments are required: INPUT... OUTPUT".into(),
        );
    }
    let flag = |n: &str| m.get_flag(n);
    let text = |n: &str| m.get_one::<String>(n).map(String::as_str);
    let chosen: Vec<String> = NO_CODE
        .iter()
        .filter(|o| flag(o))
        .map(|o| format!("--{o}"))
        .collect();
    if chosen.len() > 1 {
        return usage(format!("give one of {}, not more", chosen.join(", ")));
    }
    let no_code = !chosen.is_empty();
    let (inputs, mut output) = if no_code && files.len() == 1 {
        (&files[..], None)
    } else if files.len() < 2 {
        return usage(
            "OUTPUT is required unless --size-report or a --dump-* option is \
             given"
                .into(),
        );
    } else {
        (&files[..files.len() - 1], files.last().map(String::as_str))
    };
    if output == Some("-") {
        output = None;
    }
    // Forgetting OUTPUT would otherwise overwrite the last document.
    if let Some(o) = output {
        if matches!(suffix(o).to_lowercase().as_str(), ".xtce" | ".xml") {
            return usage(format!(
                "OUTPUT {o} looks like an XTCE document; give the file to \
                 write after the INPUT documents"
            ));
        }
    }
    let lang = text("lang");
    let prefix = text("prefix");
    if no_code {
        if lang.is_some() || prefix.is_some() {
            return usage(format!(
                "{} writes no code; leave out --lang and --prefix",
                chosen[0]
            ));
        }
    } else if lang.is_none() {
        return usage(
            "--lang is required unless --size-report or a --dump-* option is \
             given"
                .into(),
        );
    }
    if prefix.is_some() && !matches!(lang, Some("c" | "c++")) {
        return usage(
            "--prefix only applies to --lang c and --lang c++".into(),
        );
    }
    let alloc = text("dynamic-allocations") != Some("false");
    if !alloc && lang == Some("python") {
        return usage(
            "--dynamic-allocations false is not available for --lang python, \
             which allocates every object on the heap"
                .into(),
        );
    }
    let resolve_open: Vec<&str> = m
        .get_many::<String>("resolve-open")
        .map(|v| v.map(String::as_str).collect())
        .unwrap_or_default();
    let mut resolve = match Resolutions::parse(resolve_open) {
        Ok(r) => r,
        Err(e) => return usage(e.render(Spelling::CommandLine)),
    };
    let matched: Vec<&str> = m
        .get_many::<String>("match-implementation")
        .map(|v| v.map(String::as_str).collect())
        .unwrap_or_default();
    if let Err(e) = resolve.match_implementations(matched) {
        return usage(e.render(Spelling::CommandLine));
    }
    resolve.set_schema_dir(text("schema-dir").map(std::path::PathBuf::from));
    let allowed = m
        .get_many::<String>("allow-behaviour")
        .map(|v| v.map(String::as_str).collect::<Vec<_>>())
        .unwrap_or_default();
    let allow_behaviour = match Allowed::parse(allowed) {
        Ok(a) => a,
        Err(e) => return usage(e.render(Spelling::CommandLine)),
    };
    let leap = match text("leap-seconds") {
        None => LeapTable::default(),
        Some(name) => {
            let read = std::fs::read_to_string(name)
                .map_err(|e| os_error(&e, name))
                .and_then(|t| {
                    LeapTable::from_list(&t).map_err(|e| {
                        format!("{name}: not a usable leap-seconds.list: {e}")
                    })
                });
            match read {
                Ok(l) => l,
                Err(e) => return Err(fail(err, &e)),
            }
        }
    };
    let download = flag("download-schemas");
    let list_dropped = flag("list-dropped");
    let mut docs = Vec::with_capacity(inputs.len());
    let mut sources = Vec::with_capacity(inputs.len());
    for name in inputs {
        let read = std::fs::read(name)
            .map_err(|e| os_error(&e, name))
            .and_then(|b| {
                let file = std::path::Path::new(name.as_str());
                match crate::older::read(&b, file, &resolve, download)? {
                    Some(o) => {
                        dropped(err, name, &o, list_dropped);
                        Ok(o.doc)
                    }
                    None => Document::read_at(&b, Some(file), &resolve)
                        .map_err(|e| xtce_error(&e)),
                }
            });
        match read {
            Ok(d) => {
                sources.push(SourceDocument::of(
                    DocumentName::file(std::path::Path::new(name)),
                    &d,
                ));
                docs.push(d)
            }
            Err(e) => return Err(fail(err, &format!("{name}: {e}"))),
        }
    }
    let roots = docs.iter().map(|d| &d.root).collect();
    let skip = flag("skip-unsupported");
    let where_ = if inputs.len() == 1 {
        format!("{}: ", inputs[0])
    } else {
        String::new()
    };
    // What is written may hold the mission's warnings, whose settings
    // are named as options.
    let put = |out: &mut dyn Write, err: &mut dyn Write, text: &str| {
        write(output, &render(text, Spelling::CommandLine), out)
            .map_err(|e| fail(err, &format!("{}: {e}", output.unwrap_or("-"))))
    };
    if flag("dump-types") || flag("dump-containers") || flag("dump-commands") {
        let mut c = match Compiler::with_sources(roots, skip, sources) {
            Ok(c) => c,
            Err(e) => {
                let e = e.render(Spelling::CommandLine);
                return Err(fail(err, &format!("{where_}{e}")));
            }
        };
        c.resolve = resolve;
        c.leap = leap;
        c.allow_behaviour = allow_behaviour;
        let text = if flag("dump-types") {
            stages::dump_types(&mut c)
        } else if flag("dump-containers") {
            stages::dump_containers(&mut c)
        } else {
            stages::dump_commands(&mut c)
        };
        return put(out, err, &text);
    }
    // A size report refuses what generating code refuses, so that it
    // never describes packets the code would not have; --skip-unsupported
    // leaves them out and lists them, as for code.
    let size_report = flag("size-report");
    let compiled =
        Compiler::with_sources(roots, skip, sources).and_then(|mut c| {
            c.resolve = resolve;
            c.leap = leap;
            c.allow_behaviour = allow_behaviour;
            c.compile()
        });
    let mission: Mission = match compiled {
        Ok(m) => m,
        Err(e) => {
            let e = e.render(Spelling::CommandLine);
            return Err(fail(err, &format!("{where_}{e}")));
        }
    };
    let mut warnings = mission.warnings.clone();
    if !size_report {
        // The report lists them itself.
        warnings.extend(mission.skipped.iter().map(|s| format!("skipped {s}")));
    }
    for msg in &warnings {
        let msg = render(msg, Spelling::CommandLine);
        let _ = writeln!(err, "tcs-xtce: warning: {msg}");
    }
    if !warnings.is_empty() && flag("fatal-warnings") {
        let n = warnings.len();
        let s = if n == 1 { "" } else { "s" };
        return Err(fail(
            err,
            &format!(
                "{n} warning{s}, and --fatal-warnings was given: nothing \
                 written"
            ),
        ));
    }
    if size_report {
        return put(out, err, &report(&mission));
    }
    if flag("dump-model") {
        return put(out, err, &dump::dump(&mission, &mission.recs));
    }
    let source = match text("source-name") {
        Some(s) if !s.is_empty() => s.to_string(),
        _ => inputs
            .iter()
            .map(|n| path_name(n))
            .collect::<Vec<_>>()
            .join(", "),
    };
    let lang = lang.expect("checked above");
    match generate(&mission, &source, lang, alloc, prefix) {
        Ok(code) => put(out, err, &code),
        Err(e) => Err(fail(err, &e.render(Spelling::CommandLine))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_named_as_pathlib_names_them() {
        assert_eq!(path_name("a/b.xtce"), "b.xtce");
        assert_eq!(path_name("a/b/"), "b");
        assert_eq!(path_name("."), "");
        assert_eq!(path_name("a/."), "a");
        assert_eq!(suffix("dir/m.XML"), ".XML");
        assert_eq!(suffix(".xtce"), "");
        assert_eq!(suffix("x."), "");
        assert_eq!(suffix("a.b/c"), "");
    }

    #[test]
    fn abbreviations_list_what_they_could_mean() {
        assert_eq!(
            matching("--dump"),
            [
                "--dump-model",
                "--dump-types",
                "--dump-containers",
                "--dump-commands"
            ]
        );
        assert_eq!(matching("--lang"), ["--lang"]);
    }
}
