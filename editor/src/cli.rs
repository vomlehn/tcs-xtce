//! The editor's commands for use without its windows, as from a Makefile
//! or a CI job.  They do what the editor's menus do, through the same code.

use std::process::ExitCode;

use crate::convert::{convert, Answers};
use crate::fetch::Missing;
use crate::schema::Version;
use crate::settings::Readings;
use crate::tree::Document;
use crate::validate::{check, Severity};

/// What `tcs-xtcee --help` prints.
const USAGE: &str = "\
usage: tcs-xtcee [--resolve-open ISSUE:READING[,...]]...
                 [--match-implementation DEPARTURE:IMPLEMENTATION[,...]]...
                 [--allow-behaviour KIND[,...]]...
                 [FILE...]             open the files in the editor,
                                       giving the tcs-xtce parser these
                                       readings for this run in place of
                                       those Tools > Readings keeps
       tcs-xtcee check FILE...         check each file against its XTCE
                                       version's schema
       tcs-xtcee --check FILE...       read each file as the editor opens
                                       it and check it against its
                                       schema if that is on this machine,
                                       never downloading it: the
                                       installation check's test
       tcs-xtcee convert FILE --to VERSION [--allow-loss]
                 [--set KEY=VALUE]... [-o OUT]
                                       convert FILE to another XTCE
                                       version, writing OUT (FILE itself
                                       if no -o); --allow-loss lets a
                                       downgrade take out what the older
                                       version cannot say, and --set
                                       answers what it asks
       tcs-xtcee sample VERSION SEED   print a random valid document of
                                       an XTCE version, for testing

A command that needs an XTCE schema not yet on this machine asks, at a
terminal, before downloading it from OMG; elsewhere it stops, unless
given --download, which downloads it without asking.
";

/// Whether a command line names one of the commands, rather than files to
/// open in the editor.
///
/// # Arguments
///
/// * `args` - The arguments, without the program's name.
///
/// # Returns
///
/// True for a command.
pub fn is_command(args: &[String]) -> bool {
    matches!(
        args.iter().map(String::as_str).find(|a| *a != "--download"),
        Some("check" | "--check" | "convert" | "sample" | "-h" | "--help")
    )
}

/// What a command line that opens the editor gives: its files, and the
/// readings given in place of the kept ones, each flag's in place of the
/// kept items of that flag.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Opening {
    /// The files to open, the documents of one mission.
    pub files: Vec<String>,
    /// The `--resolve-open` values, if any were given.
    pub resolve_open: Option<Vec<String>>,
    /// The `--match-implementation` values, if any were given.
    pub match_implementation: Option<Vec<String>>,
    /// The `--allow-behaviour` values, if any were given.
    pub allow_behaviour: Option<Vec<String>>,
}

impl Opening {
    /// Reads a command line that opens the editor.  A flag's value is the
    /// next argument, or follows `=` in the same one, as tcs-xtce takes
    /// it; after `--`, every argument is a file.
    ///
    /// # Arguments
    ///
    /// * `args` - The arguments, without the program's name.
    ///
    /// # Returns
    ///
    /// What they give.
    ///
    /// # Errors
    ///
    /// Says what is wrong: a flag with no value, or one the editor does
    /// not know.
    pub fn parse(args: &[String]) -> Result<Opening, String> {
        let mut o = Opening::default();
        let mut it = args.iter();
        while let Some(a) = it.next() {
            if a == "--" {
                o.files.extend(it.by_ref().cloned());
                break;
            }
            let (flag, inline) = match a.split_once('=') {
                Some((f, v)) if f.starts_with("--") => (f, Some(v)),
                _ => (a.as_str(), None),
            };
            let list = match flag {
                "--resolve-open" => &mut o.resolve_open,
                "--match-implementation" => &mut o.match_implementation,
                "--allow-behaviour" => &mut o.allow_behaviour,
                f if f.starts_with('-') && f.len() > 1 => {
                    return Err(format!(
                        "{a} is not an option tcs-xtcee knows; \
                         tcs-xtcee --help lists them (give -- before a \
                         file whose name starts with -)"
                    ));
                }
                _ => {
                    o.files.push(a.clone());
                    continue;
                }
            };
            let Some(v) =
                inline.map(String::from).or_else(|| it.next().cloned())
            else {
                return Err(format!(
                    "{flag} needs a value, such as {flag} {}",
                    match flag {
                        "--resolve-open" => "calibrated-rounding:half-up",
                        "--allow-behaviour" => "alarms",
                        _ => "DEPARTURE:IMPLEMENTATION",
                    }
                ));
            };
            list.get_or_insert_with(Vec::new).push(v);
        }
        Ok(o)
    }

    /// Gives the readings in effect: each flag's items as the command line
    /// gives them, or, where it gives none, as kept.
    ///
    /// # Arguments
    ///
    /// * `kept` - The readings kept in the settings.
    ///
    /// # Returns
    ///
    /// The readings.
    ///
    /// # Errors
    ///
    /// The parser's message, if the command line gives readings and those
    /// in effect are not ones it takes.
    pub fn readings(&self, kept: &Readings) -> Result<Readings, String> {
        if self.resolve_open.is_none()
            && self.match_implementation.is_none()
            && self.allow_behaviour.is_none()
        {
            return Ok(kept.clone());
        }
        let pick = |given: &Option<Vec<String>>, kept: &[String]| {
            given.clone().unwrap_or_else(|| kept.to_vec())
        };
        let r = pick(&self.resolve_open, &kept.resolve_open);
        let m = pick(&self.match_implementation, &kept.match_implementation);
        let a = pick(&self.allow_behaviour, &kept.allow_behaviour);
        Readings::parse(
            r.iter().map(String::as_str),
            m.iter().map(String::as_str),
            a.iter().map(String::as_str),
        )
    }
}

/// Runs the command a command line gives.
///
/// # Arguments
///
/// * `args` - The arguments, without the program's name.
///
/// # Returns
///
/// Success, or failure if the command found a problem or could not run.
pub fn run(args: &[String]) -> ExitCode {
    let download = args.iter().any(|a| a == "--download");
    let args: Vec<String> = args
        .iter()
        .filter(|a| *a != "--download")
        .cloned()
        .collect();
    match args.first().map(String::as_str) {
        Some("check") => check_files(&args[1..], download, true),
        Some("--check") => check_files(&args[1..], false, false),
        Some("convert") => convert_file(&args[1..], download),
        Some("sample") => sample(&args[1..], download),
        Some("-h" | "--help") => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        _ => {
            eprint!("{USAGE}");
            ExitCode::FAILURE
        }
    }
}

/// Reads the schemas of some versions, downloading any that is not on
/// this machine if the person agrees.
///
/// # Arguments
///
/// * `versions` - The versions.
/// * `download` - Whether `--download` was given, which agrees to every
///                download without asking.
///
/// # Errors
///
/// Says why a schema could not be had: not agreed to, with how to put it
/// in place, or its download failed.
fn ensure(versions: &[Version], download: bool) -> Result<(), String> {
    for &v in versions {
        let Some(m) = v.missing()? else {
            v.load()?;
            continue;
        };
        if !download && !agreed(&m) {
            return Err(format!(
                "{}, or give --download to have it downloaded",
                m.refused()
            ));
        }
        v.download(&m)?;
    }
    Ok(())
}

/// Asks on the terminal whether to download a file.
///
/// # Arguments
///
/// * `m` - The file.
///
/// # Returns
///
/// True if the answer was yes.  Without a terminal to ask at, as in a
/// Makefile or a CI job, nothing is asked and the answer is no, so that
/// nothing is downloaded that nobody agreed to.
fn agreed(m: &Missing) -> bool {
    use std::io::{BufRead, IsTerminal, Write};
    if !std::io::stdin().is_terminal() {
        return false;
    }
    eprint!("tcs-xtcee: {} [y/N] ", m.question());
    let _ = std::io::stderr().flush();
    let mut answer = String::new();
    if std::io::stdin().lock().read_line(&mut answer).is_err() {
        return false;
    }
    matches!(answer.trim().to_lowercase().as_str(), "y" | "yes")
}

/// Checks files and prints each problem with its file and line.
///
/// # Arguments
///
/// * `files`    - The files.
/// * `download` - Whether to download a schema without asking.
/// * `schema`   - Whether a file whose schema is not on this machine is an
///                error, as for `check`, rather than read without being
///                held to the schema, with a note saying so, as for
///                `--check`, which an installation check runs where
///                nothing may be downloaded.
///
/// # Returns
///
/// Success if no file has an error.
fn check_files(files: &[String], download: bool, schema: bool) -> ExitCode {
    let mut failed = false;
    for f in files {
        let bytes = match std::fs::read(f) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("{f}: {e}");
                failed = true;
                continue;
            }
        };
        let doc = match Document::from_bytes(&bytes) {
            Ok(d) => d,
            Err(e) => {
                println!("{f}:{}: error: {}", e.place.line, e.message);
                failed = true;
                continue;
            }
        };
        if let Ok(v) = Version::of_document(&doc) {
            if !schema && matches!(v.missing(), Ok(Some(_))) {
                println!(
                    "{f}:1: note: read as XTCE {v}, but not checked \
                     against the XTCE {v} schema, which is not on this \
                     machine: `tcs-xtcee check {f}` downloads it and checks"
                );
                continue;
            }
            if let Err(e) = ensure(&[v], download) {
                println!("{f}:1: error: {e}");
                failed = true;
                continue;
            }
        }
        let report = check(&doc);
        for p in &report.problems {
            let line = doc.line_of(p.id).unwrap_or(1);
            let sev = match p.severity {
                Severity::Error => {
                    failed = true;
                    "error"
                }
                Severity::Warning => "warning",
            };
            println!("{f}:{line}: {sev}: {}", p.message);
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// Converts a file to another XTCE version, as the editor's Version menu
/// does, and prints what was changed, lost or is needed.
///
/// # Arguments
///
/// * `args`     - The file, `--to VERSION`, and the options in [`USAGE`].
/// * `download` - Whether to download a schema without asking.
///
/// # Returns
///
/// Success if the file was converted and written.
fn convert_file(args: &[String], download: bool) -> ExitCode {
    let mut file = None;
    let mut to = None;
    let mut out = None;
    let mut allow_loss = false;
    let mut answers = Answers::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--to" => to = it.next().and_then(|v| Version::parse(v)),
            "-o" => out = it.next().cloned(),
            "--allow-loss" => allow_loss = true,
            "--set" => {
                let Some((k, v)) = it.next().and_then(|kv| kv.split_once('='))
                else {
                    eprintln!("--set takes KEY=VALUE, the key as asked");
                    return ExitCode::FAILURE;
                };
                answers.insert(k.to_string(), v.to_string());
            }
            f if file.is_none() => file = Some(f.to_string()),
            other => {
                eprintln!("{other}: one file is converted at a time");
                return ExitCode::FAILURE;
            }
        }
    }
    let (Some(file), Some(to)) = (file, to) else {
        eprintln!(
            "convert needs a file and --to with one of {}",
            Version::ALL.map(|v| v.to_string()).join(", ")
        );
        return ExitCode::FAILURE;
    };
    let doc = match std::fs::read(&file)
        .map_err(|e| e.to_string())
        .and_then(|b| Document::from_bytes(&b).map_err(|e| e.to_string()))
    {
        Ok(d) => d,
        Err(e) => {
            eprintln!("{file}: {e}");
            return ExitCode::FAILURE;
        }
    };
    // The document's own version's schema checks it, and the target's
    // the conversion.
    let mut versions = vec![to];
    versions.extend(Version::of_document(&doc).ok());
    if let Err(e) = ensure(&versions, download) {
        eprintln!("{file}: {e}");
        return ExitCode::FAILURE;
    }
    let o = convert(&doc, to, &answers);
    for c in &o.changed {
        println!("{file}: changed: {c}");
    }
    for l in &o.lost {
        println!("{file}: lost: {l}");
    }
    for n in &o.needs {
        println!("{file}: needs: {}", n.question);
        println!("    answer with --set '{}=VALUE'", n.key);
    }
    for r in &o.refused {
        println!("{file}: refused: {r}");
    }
    let Some(new) = o.doc else {
        return ExitCode::FAILURE;
    };
    if !o.lost.is_empty() && !allow_loss {
        println!(
            "{file}: not written: XTCE {to} cannot say what is listed as \
             lost; give --allow-loss to convert without it"
        );
        return ExitCode::FAILURE;
    }
    let target = out.unwrap_or(file);
    match crate::save::save(std::path::Path::new(&target), &new.write()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{target}: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Prints a random valid document, as the converter's tests use.
///
/// # Arguments
///
/// * `args`     - The version and the seed.
/// * `download` - Whether to download the schema without asking.
///
/// # Returns
///
/// Success, or failure if the arguments are not a version and a number,
/// or the version's schema cannot be had.
fn sample(args: &[String], download: bool) -> ExitCode {
    let v = args.first().and_then(|v| Version::parse(v));
    let seed = args.get(1).and_then(|s| s.parse::<u64>().ok());
    match (v, seed) {
        (Some(v), Some(seed)) => {
            if let Err(e) = ensure(&[v], download) {
                eprintln!("tcs-xtcee: {e}");
                return ExitCode::FAILURE;
            }
            print!("{}", crate::make::sample(v, seed));
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("sample takes a version and a whole number seed");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writes a file into a directory and gives its path as a string.
    ///
    /// # Arguments
    ///
    /// * `dir`  - The directory.
    /// * `name` - The file's name.
    /// * `text` - What it holds.
    ///
    /// # Returns
    ///
    /// The file's path.
    fn file(dir: &std::path::Path, name: &str, text: &str) -> String {
        let path = dir.join(name);
        std::fs::write(&path, text).unwrap();
        path.to_string_lossy().into_owned()
    }

    /// `--check` is a command, not a file for the editor to open.
    #[test]
    fn check_option_is_a_command() {
        assert!(is_command(&["--check".to_string(), "x.xtce".to_string()]));
    }

    /// `--check` passes a good document whether its schema is on this
    /// machine or not, and fails broken XML, as `check` does.
    #[test]
    fn check_option_passes_good_and_fails_broken() {
        let dir = tempfile::tempdir().unwrap();
        let good = file(
            dir.path(),
            "good.xtce",
            "<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20250214\" \
             name=\"S\"/>",
        );
        let broken = file(dir.path(), "broken.xtce", "<SpaceSystem");
        assert_eq!(
            check_files(std::slice::from_ref(&good), false, false),
            ExitCode::SUCCESS
        );
        for schema in [false, true] {
            assert_eq!(
                check_files(std::slice::from_ref(&broken), false, schema),
                ExitCode::FAILURE
            );
        }
    }

    /// Makes arguments from words.
    ///
    /// # Arguments
    ///
    /// * `words` - The words.
    ///
    /// # Returns
    ///
    /// The arguments.
    fn args(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| w.to_string()).collect()
    }

    /// The readings flags are read in both of tcs-xtce's forms, among the
    /// files, and `--` ends them.
    #[test]
    fn reads_the_readings_flags() {
        let o = Opening::parse(&args(&[
            "a.xtce",
            "--resolve-open",
            "calibrated-rounding:half-up",
            "--resolve-open=name-scope:upward,path-scope:exact",
            "--match-implementation=x:y",
            "--allow-behaviour=alarms, verifiers",
            "--",
            "--b.xtce",
        ]))
        .unwrap();
        assert_eq!(o.files, args(&["a.xtce", "--b.xtce"]));
        assert_eq!(
            o.resolve_open,
            Some(args(&[
                "calibrated-rounding:half-up",
                "name-scope:upward,path-scope:exact"
            ]))
        );
        assert_eq!(o.match_implementation, Some(args(&["x:y"])));
        assert_eq!(o.allow_behaviour, Some(args(&["alarms, verifiers"])));
        let e = Opening::parse(&args(&["--resolve-open"])).unwrap_err();
        assert!(e.contains("needs a value"), "{e}");
        let e = Opening::parse(&args(&["--resolveopen=a:b"])).unwrap_err();
        assert!(e.contains("not an option"), "{e}");
    }

    /// Readings on the command line take the place of the kept ones, flag
    /// by flag, and are refused as the parser refuses them.
    #[test]
    fn command_line_readings_replace_the_kept_ones() {
        let kept = Readings::parse(
            ["name-scope:local"],
            ["element-namespace:yamcs"],
            ["alarms"],
        )
        .unwrap();
        let none = Opening::default();
        assert_eq!(none.readings(&kept).unwrap(), kept);
        let given = Opening {
            resolve_open: Some(args(&["calibrated-rounding:half-up"])),
            ..Opening::default()
        };
        let r = given.readings(&kept).unwrap();
        assert_eq!(r.resolve_open, args(&["calibrated-rounding:half-up"]));
        assert_eq!(r.match_implementation, kept.match_implementation);
        let wrong = Opening {
            resolve_open: Some(args(&["calibrated-rounding:sideways"])),
            ..Opening::default()
        };
        let e = wrong.readings(&kept).unwrap_err();
        assert!(e.contains("--resolve-open"), "{e}");
        assert!(e.contains("sideways"), "{e}");
    }

    /// Several --resolve-open flags accumulate, in the order given, and
    /// the last one for an issue wins.
    #[test]
    fn the_last_resolve_open_for_an_issue_wins() {
        let o = Opening::parse(&args(&[
            "--resolve-open",
            "path-scope:upward,overlap:overwrite",
            "--resolve-open=path-scope:exact",
            "a.xtce",
        ]))
        .unwrap();
        let r = o.readings(&Readings::default()).unwrap();
        let res = r.resolutions().unwrap();
        assert!(res.is("path-scope", "exact"));
        assert!(res.is("overlap", "overwrite"));
    }

    /// An empty --resolve-open value or item is refused, naming the flag.
    #[test]
    fn empty_resolve_open_values_and_items_are_refused() {
        for (bad, says) in [
            (
                "--resolve-open=path-scope:exact,,overlap:overwrite",
                "item 2",
            ),
            ("--resolve-open=,path-scope:exact", "item 1"),
            ("--resolve-open=path-scope:exact,", "item 2"),
            ("--resolve-open=", "a value is empty"),
        ] {
            let o = Opening::parse(&args(&[bad])).unwrap();
            let e = o.readings(&Readings::default()).unwrap_err();
            assert!(e.starts_with("--resolve-open"), "{bad}: {e}");
            assert!(e.contains(says), "{bad}: {e}");
        }
    }

    /// An empty --match-implementation value or item is refused, naming
    /// the flag.
    #[test]
    fn empty_match_implementation_values_and_items_are_refused() {
        for (bad, says) in [
            (
                "--match-implementation=aggregate-array:yamcs,,\
                 json-initial:yamcs",
                "item 2",
            ),
            ("--match-implementation=,aggregate-array:yamcs", "item 1"),
            ("--match-implementation=aggregate-array:yamcs,", "item 2"),
            ("--match-implementation=", "a value is empty"),
        ] {
            let o = Opening::parse(&args(&[bad])).unwrap();
            let e = o.readings(&Readings::default()).unwrap_err();
            assert!(e.starts_with("--match-implementation"), "{bad}: {e}");
            assert!(e.contains(says), "{bad}: {e}");
        }
    }

    /// An empty --allow-behaviour value or item, or a kind that is not
    /// one, is refused, naming the flag.
    #[test]
    fn bad_allow_behaviour_values_are_refused() {
        for (bad, says) in [
            ("--allow-behaviour=alarms,,verifiers", "item 2"),
            ("--allow-behaviour=", "a value is empty"),
            ("--allow-behaviour=alarm", "is not a kind of behaviour"),
            ("--allow-behaviour=alarms ,verifiers", "item 1, column 7"),
        ] {
            let o = Opening::parse(&args(&[bad])).unwrap();
            let e = o.readings(&Readings::default()).unwrap_err();
            assert!(e.starts_with("--allow-behaviour"), "{bad}: {e}");
            assert!(e.contains(says), "{bad}: {e}");
        }
    }
}
