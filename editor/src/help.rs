//! The Help menu: where the editor's manual is, and what About says.
//!
//! The manual is the HTML page `docs/tcs-xtcee.html`, which is committed
//! in the repository and installed beside the editor's other documents.
//! The copy on this machine is shown where there is one, since it is the
//! manual of the editor being run and needs no network; otherwise the copy
//! GitHub Pages serves, which is the manual of the newest editor.

use std::path::{Path, PathBuf};

/// The manual's address on the web, shown where no copy is found here.
pub const MANUAL_URL: &str =
    "https://vomlehn.github.io/tcs-xtce/docs/tcs-xtcee.html";

/// The manual's file, from the top of a checkout of the repository.
const MANUAL_IN_CHECKOUT: &str = "docs/tcs-xtcee.html";

/// The manual's file, from the directory installing puts the editor's
/// command in, `$(PREFIX)/bin`: `$(PREFIX)/share/doc/tcs-xtce`.
const MANUAL_INSTALLED: &str = "../share/doc/tcs-xtce/tcs-xtcee.html";

/// Where the places a manual may be are looked for from: the working
/// directory and the editor's own command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Whence {
    /// The working directory, if it is known.
    pub cwd: Option<PathBuf>,
    /// The editor's command, if it is known.
    pub exe: Option<PathBuf>,
}

impl Whence {
    /// Where this editor is running from.
    ///
    /// # Returns
    ///
    /// The working directory and the editor's command, as far as they are
    /// known.
    pub fn here() -> Whence {
        Whence {
            cwd: std::env::current_dir().ok(),
            exe: std::env::current_exe().ok(),
        }
    }

    /// The places a copy of the manual may be, in the order they are
    /// tried: a checkout the editor is run in, at its top or in
    /// `editor/`, as `cargo run` runs it; the checkout the command was
    /// built in, `editor/target/release` or `editor/target/debug`; and
    /// where installing puts the manual beside the command.
    ///
    /// # Returns
    ///
    /// The places.
    pub fn candidates(&self) -> Vec<PathBuf> {
        let mut out = Vec::new();
        if let Some(cwd) = &self.cwd {
            out.push(cwd.join(MANUAL_IN_CHECKOUT));
            out.push(cwd.join("..").join(MANUAL_IN_CHECKOUT));
        }
        if let Some(bin) = self.exe.as_deref().and_then(Path::parent) {
            out.push(bin.join("../../..").join(MANUAL_IN_CHECKOUT));
            out.push(bin.join(MANUAL_INSTALLED));
        }
        out
    }
}

/// Chooses what Help > tcs-xtcee manual opens: the first copy of the
/// manual found on this machine, or else its address on the web.
///
/// # Arguments
///
/// * `whence` - Where to look from.
/// * `exists` - Whether a file is there: [`Path::is_file`], or a stand-in
///              in the tests.
///
/// # Returns
///
/// The file or the address, to give the desktop's opener.
pub fn manual(whence: &Whence, exists: impl Fn(&Path) -> bool) -> String {
    whence
        .candidates()
        .into_iter()
        .find(|p| exists(p))
        .map_or_else(
            || MANUAL_URL.to_string(),
            |p| {
                // Tidied, since the path is shown in the status line.
                std::fs::canonicalize(&p).unwrap_or(p).display().to_string()
            },
        )
}

/// What Help > About tcs-xtcee says: the editor's name, version and
/// licence.
///
/// # Returns
///
/// The text.
pub fn about() -> String {
    format!(
        "tcs-xtcee {}\n\n{}.\n\nPart of tcs-xtce, {}.\n\nLicensed under \
         either of the Apache License, Version 2.0, or the MIT license, \
         at your option (SPDX: {}).",
        env!("CARGO_PKG_VERSION"),
        env!("CARGO_PKG_DESCRIPTION"),
        env!("CARGO_PKG_REPOSITORY"),
        env!("CARGO_PKG_LICENSE"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Says where an editor run in a checkout's top directory, its
    /// command built in it, is running from.
    ///
    /// # Returns
    ///
    /// The working directory and the command.
    fn checkout() -> Whence {
        Whence {
            cwd: Some(PathBuf::from("/src/tcs-xtce")),
            exe: Some(PathBuf::from(
                "/src/tcs-xtce/editor/target/release/tcs-xtcee",
            )),
        }
    }

    #[test]
    fn the_checkout_the_editor_runs_in_has_the_manual() {
        let got = manual(&checkout(), |p| {
            p == Path::new("/src/tcs-xtce/docs/tcs-xtcee.html")
        });
        assert_eq!(got, "/src/tcs-xtce/docs/tcs-xtcee.html");
    }

    #[test]
    fn the_checkout_the_command_was_built_in_has_it_too() {
        let w = Whence {
            cwd: Some(PathBuf::from("/home/me")),
            ..checkout()
        };
        let got = manual(&w, |p| {
            p.ends_with(
                "tcs-xtce/editor/target/release/../../../docs/\
                         tcs-xtcee.html",
            )
        });
        assert!(got.ends_with("docs/tcs-xtcee.html"), "{got}");
        assert_ne!(got, MANUAL_URL);
    }

    #[test]
    fn an_installed_editor_has_it_beside_the_command() {
        let w = Whence {
            cwd: Some(PathBuf::from("/home/me")),
            exe: Some(PathBuf::from("/opt/tcs/bin/tcs-xtcee")),
        };
        let got = manual(&w, |p| {
            p == Path::new("/opt/tcs/bin/../share/doc/tcs-xtce/tcs-xtcee.html")
        });
        assert!(got.ends_with("tcs-xtcee.html"), "{got}");
        assert_ne!(got, MANUAL_URL);
    }

    #[test]
    fn without_a_copy_here_the_web_has_it() {
        assert_eq!(manual(&checkout(), |_| false), MANUAL_URL);
        let nowhere = Whence {
            cwd: None,
            exe: None,
        };
        assert_eq!(manual(&nowhere, |_| true), MANUAL_URL);
    }

    #[test]
    fn about_gives_the_name_version_and_licence() {
        let text = about();
        let head = format!("tcs-xtcee {}\n", env!("CARGO_PKG_VERSION"));
        assert!(text.starts_with(&head), "{text}");
        assert!(text.contains("MIT OR Apache-2.0"), "{text}");
    }
}
