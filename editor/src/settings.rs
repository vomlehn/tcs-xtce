//! The editor's settings, kept between runs: whether autosave is on, the
//! files opened or saved most recently, which File > Open Recent offers,
//! and the readings the tcs-xtce parser is given, which Tools > Readings
//! shows.
//!
//! They are kept in one file, `~/.tcs/tcs-xtcee/settings` -- in `~/.tcs`,
//! which holds every TCS program's settings, each in a directory of its
//! own, as tcspecial's `tcsos::home` says -- a line each: `autosave=on` or
//! `autosave=off`, and `recent=` and a path for each recent file, the most
//! recent first, and `resolve-open=`, `match-implementation=` and
//! `allow-behaviour=` and an item of the parser's flag of that name, such as
//! `resolve-open=calibrated-rounding:half-up`, for each reading.  Every
//! change reads the file again, changes it and writes
//! it whole, as [`crate::save`] writes, so that two editors running at
//! once each add to what the other kept rather than putting back what they
//! read when they started.

use std::path::{Path, PathBuf};

use tcsxtce_parse::behaviour::Allowed;
use tcsxtce_parse::resolve::Resolutions;
use tcsxtce_parse::setting::Spelling;

/// How many files File > Open Recent offers.
pub const RECENT_MAX: usize = 10;

/// What the settings file says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// Whether autosave is on.  It is on unless the file says off.
    pub autosave: bool,
    /// The files opened or saved most recently, absolute, the most recent
    /// first, none twice and no more than [`RECENT_MAX`].
    pub recent: Vec<PathBuf>,
    /// The readings the parser is given, as kept; none before any are.
    pub readings: Readings,
}

impl Default for Settings {
    /// The settings before any are kept: autosave on, no recent files and
    /// no readings.
    fn default() -> Settings {
        Settings {
            autosave: true,
            recent: Vec::new(),
            readings: Readings::default(),
        }
    }
}

/// How the tcs-xtce parser is told to read what XTCE leaves open, and
/// which other implementations to match where they depart from XTCE, and
/// which kinds of behaviour to read without evaluating: the items of its
/// `--resolve-open`, `--match-implementation` and `--allow-behaviour`
/// flags, which it is given whenever the editor runs it, and by which the
/// editor resolves references.  With none, every issue is read as `reject`, as
/// the parser reads it with no flags.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Readings {
    /// The `--resolve-open` items, each `issue:reading`, in the order
    /// given, a later one for an issue winning.
    pub resolve_open: Vec<String>,
    /// The `--allow-behaviour` items, each a kind of behaviour or `all`,
    /// in the order given.
    pub allow_behaviour: Vec<String>,
    /// The `--match-implementation` items, each
    /// `departure:implementation`, in the order given.
    pub match_implementation: Vec<String>,
}

impl Readings {
    /// Reads readings as the parser's flags are written: each line of each
    /// text a comma-separated list of items, as one flag's value, each
    /// comma followed by at most one space.  A line that is empty, that
    /// has an empty item (two commas in a row, or a comma first or last)
    /// or that has other white space, is refused, as the parser refuses
    /// it; Tools > Readings, whose blank lines are passed
    /// over, gives its lines through [`Readings::parse_lines`].
    ///
    /// # Arguments
    ///
    /// * `resolve_open`         - The `--resolve-open` texts.
    /// * `match_implementation` - The `--match-implementation` texts.
    /// * `allow_behaviour`      - The `--allow-behaviour` texts.
    ///
    /// # Returns
    ///
    /// The readings, one item each.
    ///
    /// # Errors
    ///
    /// The parser's own message, if it would refuse them: an empty text
    /// or item, white space other than one space after a comma, an item
    /// not of the form, an unknown issue, reading, departure,
    /// implementation or kind of behaviour, or a departure given to both
    /// `--resolve-open` and `--match-implementation`.
    pub fn parse<'s>(
        resolve_open: impl IntoIterator<Item = &'s str>,
        match_implementation: impl IntoIterator<Item = &'s str>,
        allow_behaviour: impl IntoIterator<Item = &'s str>,
    ) -> Result<Readings, String> {
        /// Splits texts into their items, trimmed, as the parser does.
        ///
        /// # Arguments
        ///
        /// * `texts` - The texts.
        ///
        /// # Returns
        ///
        /// The items, none blank.
        fn items<'s>(texts: impl IntoIterator<Item = &'s str>) -> Vec<String> {
            texts
                .into_iter()
                .flat_map(|t| t.split([',', '\n']))
                .map(str::trim)
                .filter(|i| !i.is_empty())
                .map(String::from)
                .collect()
        }
        let resolve_open: Vec<&str> = resolve_open.into_iter().collect();
        let match_implementation: Vec<&str> =
            match_implementation.into_iter().collect();
        let allow_behaviour: Vec<&str> = allow_behaviour.into_iter().collect();
        // The parser's own reading of each line of the texts as given,
        // before they are split into items, so that an empty one is
        // refused as it is.
        Resolutions::parse(resolve_open.iter().flat_map(|t| t.split('\n')))
            .map_err(|e| e.render(Spelling::CommandLine))?;
        // The same for --match-implementation.
        Resolutions::default()
            .match_implementations(
                match_implementation.iter().flat_map(|t| t.split('\n')),
            )
            .map_err(|e| e.render(Spelling::CommandLine))?;
        // And for --allow-behaviour.
        Allowed::parse(allow_behaviour.iter().flat_map(|t| t.split('\n')))
            .map_err(|e| e.render(Spelling::CommandLine))?;
        let r = Readings {
            resolve_open: items(resolve_open),
            match_implementation: items(match_implementation),
            allow_behaviour: items(allow_behaviour),
        };
        r.resolutions()?;
        Ok(r)
    }

    /// Reads readings as Tools > Readings shows them: one item a line, or
    /// several separated by commas, as one flag's value.  Blank lines are
    /// passed over, so that an empty box gives no readings; an empty item
    /// within a line is refused, as [`Readings::parse`] refuses it.
    ///
    /// # Arguments
    ///
    /// * `resolve_open`         - The `--resolve-open` box's text.
    /// * `match_implementation` - The `--match-implementation` box's text.
    /// * `allow_behaviour`      - The `--allow-behaviour` box's text.
    ///
    /// # Returns
    ///
    /// The readings, one item each.
    ///
    /// # Errors
    ///
    /// As [`Readings::parse`].
    pub fn parse_lines(
        resolve_open: &str,
        match_implementation: &str,
        allow_behaviour: &str,
    ) -> Result<Readings, String> {
        let lines = |t: &'_ str| -> Vec<String> {
            t.lines()
                .filter(|l| !l.trim().is_empty())
                .map(String::from)
                .collect()
        };
        let (r, m, a) = (
            lines(resolve_open),
            lines(match_implementation),
            lines(allow_behaviour),
        );
        Readings::parse(
            r.iter().map(String::as_str),
            m.iter().map(String::as_str),
            a.iter().map(String::as_str),
        )
    }

    /// Gives the resolutions the parser reads these with, through the
    /// parser's own reading of its flags.
    ///
    /// # Returns
    ///
    /// The resolutions.
    ///
    /// # Errors
    ///
    /// The parser's message, if it would refuse them, naming the
    /// editor's options, `--resolve-open` and `--match-implementation`.
    pub fn resolutions(&self) -> Result<Resolutions, String> {
        let mut r =
            Resolutions::parse(self.resolve_open.iter().map(String::as_str))
                .map_err(|e| e.render(Spelling::CommandLine))?;
        r.match_implementations(
            self.match_implementation.iter().map(String::as_str),
        )
        .map_err(|e| e.render(Spelling::CommandLine))?;
        Ok(r)
    }

    /// Gives the kinds of behaviour the parser reads without evaluating,
    /// through the parser's own reading of its `--allow-behaviour` flag.
    ///
    /// # Returns
    ///
    /// The kinds allowed.
    ///
    /// # Errors
    ///
    /// The parser's message, if it would refuse them, naming
    /// `--allow-behaviour`.
    pub fn allowed(&self) -> Result<Allowed, String> {
        Allowed::parse(self.allow_behaviour.iter().map(String::as_str))
            .map_err(|e| e.render(Spelling::CommandLine))
    }

    /// Gives the parser's flags that give it these readings.
    ///
    /// # Returns
    ///
    /// The arguments, a flag and its item for each item.
    pub fn args(&self) -> Vec<String> {
        let flag = |f: &str, items: &[String]| -> Vec<String> {
            items
                .iter()
                .flat_map(|i| [f.to_string(), i.clone()])
                .collect()
        };
        let mut args = flag("--resolve-open", &self.resolve_open);
        args.extend(flag("--match-implementation", &self.match_implementation));
        args.extend(flag("--allow-behaviour", &self.allow_behaviour));
        args
    }
}

impl Settings {
    /// Reads settings from the text of a settings file.  A line it does
    /// not know is passed over, so that a file written by a newer editor
    /// still gives what this one knows.  A reading is kept as written,
    /// whether or not the parser would take it: [`Readings::resolutions`]
    /// says, where it is used, what is wrong with it.
    ///
    /// # Arguments
    ///
    /// * `text` - The file's text.
    ///
    /// # Returns
    ///
    /// The settings.
    pub fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        for line in text.lines() {
            let line = line.trim();
            if line == "autosave=off" {
                s.autosave = false;
            } else if let Some(p) = line.strip_prefix("recent=") {
                // Through remember, from the least recent, so that a list
                // edited by hand is held to the same rules.
                s.recent.push(PathBuf::from(p));
            } else if let Some(r) = line.strip_prefix("resolve-open=") {
                s.readings.resolve_open.push(r.to_string());
            } else if let Some(a) = line.strip_prefix("allow-behaviour=") {
                s.readings.allow_behaviour.push(a.to_string());
            } else if let Some(m) = line.strip_prefix("match-implementation=") {
                s.readings.match_implementation.push(m.to_string());
            }
        }
        let listed = std::mem::take(&mut s.recent);
        for p in listed.iter().rev() {
            s.remember(p);
        }
        s
    }

    /// Writes the settings as the text of a settings file.
    ///
    /// # Returns
    ///
    /// The text.
    pub fn format(&self) -> String {
        let mut text =
            format!("autosave={}\n", if self.autosave { "on" } else { "off" });
        for p in &self.recent {
            // remember keeps out what a line could not hold.
            text.push_str("recent=");
            text.push_str(&p.to_string_lossy());
            text.push('\n');
        }
        for a in &self.readings.allow_behaviour {
            text.push_str(&format!("allow-behaviour={a}\n"));
        }
        for r in &self.readings.resolve_open {
            text.push_str(&format!("resolve-open={r}\n"));
        }
        for m in &self.readings.match_implementation {
            text.push_str(&format!("match-implementation={m}\n"));
        }
        text
    }

    /// Puts a file at the head of the recent files: absolute, taken out
    /// of where it was if it was there already, and the least recent let
    /// go if there are then more than [`RECENT_MAX`].  A path that is not
    /// UTF-8, or holds a line break, cannot be written as a line of the
    /// file and is not kept.
    ///
    /// # Arguments
    ///
    /// * `path` - The file, made absolute against the working directory
    ///            if it is not already.
    pub fn remember(&mut self, path: &Path) {
        let Ok(path) = std::path::absolute(path) else {
            return;
        };
        match path.to_str() {
            Some(t) if !t.contains(['\n', '\r']) && !t.trim().is_empty() => {}
            _ => return,
        }
        self.recent.retain(|p| *p != path);
        self.recent.insert(0, path);
        self.recent.truncate(RECENT_MAX);
    }

    /// Takes a file off the recent files, as when it is no longer there.
    ///
    /// # Arguments
    ///
    /// * `path` - The file, as the list gives it.
    ///
    /// # Returns
    ///
    /// Whether it was on the list.
    pub fn forget(&mut self, path: &Path) -> bool {
        let before = self.recent.len();
        self.recent.retain(|p| p != path);
        self.recent.len() != before
    }
}

/// Where the settings are kept: `~/.tcs/tcs-xtcee/settings`.
///
/// # Returns
///
/// The settings file's path, or `None` without a home directory.
pub fn path() -> Option<PathBuf> {
    path_of(std::env::var_os("HOME"))
}

/// Where the settings are kept, from the value of `HOME`: apart from
/// [`path`] so that it can be checked without setting the environment,
/// which is the process's.
///
/// # Arguments
///
/// * `home` - The value of `HOME`, if it is set.
///
/// # Returns
///
/// `<home>/.tcs/tcs-xtcee/settings`, or `None` where `home` is unset or
/// empty.
pub fn path_of(home: Option<std::ffi::OsString>) -> Option<PathBuf> {
    let home = home.filter(|home| !home.is_empty())?;
    Some(
        PathBuf::from(home)
            .join(".tcs")
            .join("tcs-xtcee")
            .join("settings"),
    )
}

/// Reads the settings kept in a file.  A file that is not there, or
/// cannot be read, gives the settings before any are kept.
///
/// # Arguments
///
/// * `file` - The settings file, or `None` where there is none.
///
/// # Returns
///
/// The settings.
pub fn load(file: Option<&Path>) -> Settings {
    file.and_then(|f| std::fs::read_to_string(f).ok())
        .map(|t| Settings::parse(&t))
        .unwrap_or_default()
}

/// Changes the settings kept in a file: reads them again, changes them
/// and writes them back whole.
///
/// # Arguments
///
/// * `file`   - The settings file, or `None` where there is none.
/// * `change` - Makes the change.
///
/// # Returns
///
/// The settings as changed, which are in effect whether or not they
/// could be kept.
///
/// # Errors
///
/// Says why the settings could not be kept, with them as changed; boxed,
/// as the settings are large.
pub fn update(
    file: Option<&Path>,
    change: impl FnOnce(&mut Settings),
) -> Result<Settings, Box<(Settings, String)>> {
    let mut s = load(file);
    change(&mut s);
    let Some(file) = file else {
        return Err(Box::new((s, "there is no home directory".to_string())));
    };
    if let Some(d) = file.parent() {
        if let Err(e) = std::fs::create_dir_all(d) {
            return Err(Box::new((s, e.to_string())));
        }
    }
    match crate::save::save(file, &s.format()) {
        Ok(()) => Ok(s),
        Err(e) => Err(Box::new((s, e))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Makes the path of a document, absolute, which `remember` leaves as
    /// it is.
    ///
    /// # Arguments
    ///
    /// * `name` - The document's name, without `.xtce`.
    ///
    /// # Returns
    ///
    /// The path.
    fn p(name: &str) -> PathBuf {
        PathBuf::from(format!("/m/{name}.xtce"))
    }

    /// The settings are in tcs-xtcee's directory under `~/.tcs`, whatever
    /// `XDG_CONFIG_HOME` says; with no home directory there are none.
    #[test]
    fn the_settings_are_in_the_tcs_directory() {
        assert_eq!(
            path_of(Some("/h".into())),
            Some(PathBuf::from("/h/.tcs/tcs-xtcee/settings"))
        );
        assert_eq!(path_of(Some("".into())), None);
        assert_eq!(path_of(None), None);
    }

    #[test]
    fn the_most_recent_comes_first_and_none_twice() {
        let mut s = Settings::default();
        s.remember(&p("a"));
        s.remember(&p("b"));
        s.remember(&p("a"));
        assert_eq!(s.recent, vec![p("a"), p("b")]);
    }

    #[test]
    fn keeps_only_the_most_recent_ten() {
        let mut s = Settings::default();
        for i in 0..RECENT_MAX + 3 {
            s.remember(&p(&i.to_string()));
        }
        assert_eq!(s.recent.len(), RECENT_MAX);
        assert_eq!(s.recent[0], p(&(RECENT_MAX + 2).to_string()));
        assert_eq!(s.recent[RECENT_MAX - 1], p("3"));
    }

    #[test]
    fn a_relative_path_is_kept_absolute() {
        let mut s = Settings::default();
        s.remember(Path::new("rel.xtce"));
        assert!(s.recent[0].is_absolute());
        assert!(s.recent[0].ends_with("rel.xtce"));
    }

    #[test]
    fn a_path_a_line_cannot_hold_is_not_kept() {
        let mut s = Settings::default();
        s.remember(Path::new("/m/two\nlines.xtce"));
        assert!(s.recent.is_empty());
    }

    #[test]
    fn a_file_forgotten_is_taken_off() {
        let mut s = Settings::default();
        s.remember(&p("a"));
        s.remember(&p("b"));
        assert!(s.forget(&p("a")));
        assert!(!s.forget(&p("a")));
        assert_eq!(s.recent, vec![p("b")]);
    }

    #[test]
    fn reads_back_what_it_writes() {
        let mut s = Settings {
            autosave: false,
            ..Settings::default()
        };
        s.remember(&p("a"));
        s.remember(&p("b"));
        assert_eq!(Settings::parse(&s.format()), s);
        assert_eq!(Settings::parse(""), Settings::default());
    }

    #[test]
    fn a_list_edited_by_hand_is_held_to_the_rules() {
        let text = "recent=/m/a.xtce\nrecent=/m/b.xtce\nrecent=/m/a.xtce\n\
                    colour=blue\n";
        let s = Settings::parse(text);
        assert!(s.autosave);
        assert_eq!(s.recent, vec![p("a"), p("b")]);
    }

    #[test]
    fn a_change_is_kept_in_the_file_and_adds_to_what_is_there() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("tcs-xtcee").join("settings");
        let got = update(Some(&file), |s| s.remember(&p("a"))).unwrap();
        assert_eq!(got.recent, vec![p("a")]);
        // Another editor's change, made since, is kept too.
        update(Some(&file), |s| s.autosave = false).unwrap();
        let got = update(Some(&file), |s| s.remember(&p("b"))).unwrap();
        assert_eq!(load(Some(&file)), got);
        assert!(!got.autosave);
        assert_eq!(got.recent, vec![p("b"), p("a")]);
        update(Some(&file), |s| s.recent.clear()).unwrap();
        assert!(load(Some(&file)).recent.is_empty());
    }

    /// Readings are kept a line each and read back as they were.
    #[test]
    fn readings_are_kept_and_read_back() {
        let s = Settings {
            readings: Readings::parse(
                ["calibrated-rounding:half-up, name-scope:local"],
                ["element-namespace:yamcs"],
                ["alarms, verifiers"],
            )
            .unwrap(),
            ..Settings::default()
        };
        assert_eq!(
            s.readings.resolve_open,
            vec!["calibrated-rounding:half-up", "name-scope:local"]
        );
        let text = s.format();
        assert!(text.contains("resolve-open=name-scope:local\n"), "{text}");
        assert!(
            text.contains("match-implementation=element-namespace:yamcs\n"),
            "{text}"
        );
        assert!(text.contains("allow-behaviour=verifiers\n"), "{text}");
        assert_eq!(Settings::parse(&text), s);
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings");
        update(Some(&file), |k| k.readings = s.readings.clone()).unwrap();
        assert_eq!(load(Some(&file)).readings, s.readings);
    }

    /// With no readings, the parser's defaults: every issue `reject`.
    #[test]
    fn no_readings_reject_every_issue() {
        let r = Settings::default().readings.resolutions().unwrap();
        assert!(r.is("calibrated-rounding", "reject"));
        assert!(r.is("name-scope", "reject"));
        assert!(Settings::default().readings.args().is_empty());
    }

    /// Readings are given to the parser as its flags.
    #[test]
    fn readings_become_the_parser_flags() {
        let r = Readings::parse(
            ["calibrated-rounding:half-up\nname-scope:local"],
            ["element-namespace:yamcs"],
            ["alarms"],
        )
        .unwrap();
        assert_eq!(
            r.args(),
            vec![
                "--resolve-open",
                "calibrated-rounding:half-up",
                "--resolve-open",
                "name-scope:local",
                "--match-implementation",
                "element-namespace:yamcs",
                "--allow-behaviour",
                "alarms",
            ]
        );
    }

    /// What the parser refuses is refused with its own message, which
    /// names the flag and what it takes.
    #[test]
    fn readings_the_parser_refuses_are_refused() {
        let cases: [(&str, &str, &str); 5] = [
            ("no-such-issue:reject", "", "no issue 'no-such-issue'"),
            (
                "calibrated-rounding:sideways",
                "",
                "no resolution 'sideways'",
            ),
            ("calibrated-rounding", "", "is not issue:resolution"),
            ("", "no-such-departure:yamcs", "no departure"),
            ("", "element-namespace:nobody", "no implementation 'nobody'"),
        ];
        for (open, matched, says) in cases {
            // "" stands for no value of that flag at all.
            let given = |t: &'static str| (!t.is_empty()).then_some(t);
            let e =
                Readings::parse(given(open), given(matched), []).unwrap_err();
            assert!(e.contains(says), "{open} {matched}: {e}");
            let flag = if open.is_empty() {
                "--match-implementation"
            } else {
                "--resolve-open"
            };
            assert!(e.starts_with(flag), "{e}");
        }
        // A reading kept by hand that the parser refuses is kept as it
        // is, and refused where it is used.
        let s = Settings::parse("resolve-open=calibrated-rounding:sideways\n");
        assert!(s.readings.resolutions().is_err());
    }

    /// An empty --resolve-open value or item is refused, as tcs-xtce
    /// refuses it; the dialog's blank lines are passed over.
    #[test]
    fn empty_resolve_open_values_and_items_are_refused() {
        let none: [&str; 0] = [];
        for (bad, says) in [
            ("name-scope:local,,overlap:overwrite", "item 2 is empty"),
            (",name-scope:local", "item 1 is empty"),
            ("name-scope:local,", "item 2 is empty"),
            ("", "a value is empty"),
        ] {
            let e = Readings::parse([bad], none, none).unwrap_err();
            assert!(e.starts_with("--resolve-open"), "{bad}: {e}");
            assert!(e.contains(says), "{bad}: {e}");
            // In the dialog, an empty box is no readings at all.
            match Readings::parse_lines(bad, "", "") {
                Ok(r) => assert!(bad.is_empty() && r.resolve_open.is_empty()),
                Err(e) => assert!(e.contains(says), "{bad}: {e}"),
            }
        }
        let r =
            Readings::parse_lines("\nname-scope:local\n\n", "", "").unwrap();
        assert_eq!(r.resolve_open, ["name-scope:local"]);
        assert!(Readings::parse_lines("", "", "")
            .unwrap()
            .resolve_open
            .is_empty());
        let e =
            Readings::parse_lines("name-scope:local,\n", "", "").unwrap_err();
        assert!(e.contains("item 2 is empty"), "{e}");
    }

    /// An empty --match-implementation value or item is refused, as
    /// tcs-xtce refuses it; the dialog's blank lines are passed over.
    #[test]
    fn empty_match_implementation_values_and_items_are_refused() {
        let none: [&str; 0] = [];
        for (bad, says) in [
            (
                "aggregate-array:yamcs,,json-initial:yamcs",
                "item 2 is empty",
            ),
            (",aggregate-array:yamcs", "item 1 is empty"),
            ("aggregate-array:yamcs,", "item 2 is empty"),
            ("", "a value is empty"),
        ] {
            let e = Readings::parse(none, [bad], none).unwrap_err();
            assert!(e.starts_with("--match-implementation"), "{bad}: {e}");
            assert!(e.contains(says), "{bad}: {e}");
            // In the dialog, an empty box is no readings at all.
            match Readings::parse_lines("", bad, "") {
                Ok(r) => {
                    assert!(bad.is_empty() && r.match_implementation.is_empty())
                }
                Err(e) => assert!(e.contains(says), "{bad}: {e}"),
            }
        }
        let r = Readings::parse_lines("", "\naggregate-array:yamcs\n\n", "")
            .unwrap();
        assert_eq!(r.match_implementation, ["aggregate-array:yamcs"]);
        let e = Readings::parse_lines("", "aggregate-array:yamcs,\n", "")
            .unwrap_err();
        assert!(e.contains("item 2 is empty"), "{e}");
    }

    /// An unknown kind of behaviour is refused with the parser's own
    /// message, naming the flag.
    #[test]
    fn an_unknown_kind_of_behaviour_is_refused() {
        let none: [&str; 0] = [];
        let e = Readings::parse(none, none, ["alarm"]).unwrap_err();
        assert!(e.starts_with("--allow-behaviour"), "{e}");
        assert!(e.contains("is not a kind of behaviour"), "{e}");
    }

    /// Items are separated by a comma and at most one space, for each of
    /// the three flags; any other white space is refused, naming where.
    #[test]
    fn list_spacing_is_checked_for_every_flag() {
        let none: [&str; 0] = [];
        let one = |flag: usize, text: &'static str| {
            let t = [text];
            match flag {
                0 => Readings::parse(t, none, none),
                1 => Readings::parse(none, t, none),
                _ => Readings::parse(none, none, t),
            }
        };
        let good = [
            "name-scope:local, overlap:overwrite",
            "element-namespace:yamcs, bit-order:yamcs",
            "alarms, verifiers",
        ];
        for (f, g) in good.into_iter().enumerate() {
            assert!(one(f, g).is_ok(), "{g}");
        }
        let bad = [
            "name-scope:local ,overlap:overwrite",
            "element-namespace:yamcs,  bit-order:yamcs",
            "alarms,\tverifiers",
        ];
        let says = [
            "item 1, column 17: a space comes before the comma",
            "item 2, column 26: a space starts the item",
            "item 2, column 8: a tab starts the item",
        ];
        let flags = [
            "--resolve-open",
            "--match-implementation",
            "--allow-behaviour",
        ];
        for (f, b) in bad.into_iter().enumerate() {
            let e = one(f, b).unwrap_err();
            assert!(e.starts_with(flags[f]), "{b}: {e}");
            assert!(e.contains(says[f]), "{b}: {e}");
        }
    }
}
