//! The editor's settings, kept between runs: whether autosave is on, and
//! the files opened or saved most recently, which File > Open Recent
//! offers.
//!
//! They are kept in one file, `~/.tcs/tcs-xtcee/settings` -- in `~/.tcs`,
//! which holds every TCS program's settings, each in a directory of its
//! own, as tcspecial's `tcsos::home` says -- a line each: `autosave=on` or
//! `autosave=off`, and `recent=` and a path for each recent file, the most
//! recent first.  Every change reads the file again, changes it and writes
//! it whole, as [`crate::save`] writes, so that two editors running at
//! once each add to what the other kept rather than putting back what they
//! read when they started.

use std::path::{Path, PathBuf};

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
}

impl Default for Settings {
    /// The settings before any are kept: autosave on, and no recent files.
    fn default() -> Settings {
        Settings {
            autosave: true,
            recent: Vec::new(),
        }
    }
}

impl Settings {
    /// Reads settings from the text of a settings file.  A line it does
    /// not know is passed over, so that a file written by a newer editor
    /// still gives what this one knows.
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
/// Says why the settings could not be kept, with them as changed.
pub fn update(
    file: Option<&Path>,
    change: impl FnOnce(&mut Settings),
) -> Result<Settings, (Settings, String)> {
    let mut s = load(file);
    change(&mut s);
    let Some(file) = file else {
        return Err((s, "there is no home directory".to_string()));
    };
    if let Some(d) = file.parent() {
        if let Err(e) = std::fs::create_dir_all(d) {
            return Err((s, e.to_string()));
        }
    }
    match crate::save::save(file, &s.format()) {
        Ok(()) => Ok(s),
        Err(e) => Err((s, e)),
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
}
