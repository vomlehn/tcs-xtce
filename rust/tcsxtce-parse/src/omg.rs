//! OMG's files, found on this machine: each XTCE version's schema, which
//! every document is checked against before it is read (see
//! [`crate::validate`]), and the specifications the editor, tcs-xtcee,
//! opens.
//!
//! OMG does not allow its XTCE schemas and specifications to be
//! redistributed, so none is built into tcs-xtce or tcs-xtcee or packaged
//! with them: each person downloads them once. Nothing here downloads
//! anything; the editor does, through `tcs-xtce-schema`, once the person
//! has agreed. A file is looked for, in this order:
//!
//! 1. in the directory a program names, as `--schema-dir` does
//!    ([`crate::resolve::Resolutions::set_schema_dir`]);
//! 2. in the user's data directory, `$XDG_DATA_HOME/tcs-xtcee` or
//!    `~/.local/share/tcs-xtcee`, which tcs-xtce shares with the editor;
//! 3. in `references/` of the checkout this crate was built in, where
//!    `make -C references editor` downloads them, so that the tests need
//!    no network.

use std::path::{Path, PathBuf};

/// One of OMG's files that is not on this machine.
#[derive(Clone, Debug)]
pub struct Missing {
    /// What it is, as a sentence names it: "the XTCE 1.3 schema".
    pub what: String,
    /// Where OMG publishes it.
    pub url: String,
    /// Where it is kept once downloaded: in the user's data directory.
    pub path: PathBuf,
    /// Every place it was looked for, in the order looked.
    pub looked: Vec<PathBuf>,
}

impl Missing {
    /// Asks whether to download it, as the editor's dialog and its
    /// commands on the terminal put it.
    ///
    /// # Returns
    ///
    /// The question.
    pub fn question(&self) -> String {
        format!(
            "{} is not on this machine.  OMG does not allow it to be \
             shipped with tcs-xtce or tcs-xtcee, so it has to be downloaded \
             from {} and kept as {}.  Download it?",
            capitalised(&self.what),
            self.url,
            self.path.display()
        )
    }

    /// Says that it isn't on this machine and wasn't downloaded, and how
    /// to put it in place by hand.
    ///
    /// # Returns
    ///
    /// The message.
    pub fn refused(&self) -> String {
        format!(
            "{} is not on this machine and was not downloaded: download {} \
             yourself and save it as {}",
            self.what,
            self.url,
            self.path.display()
        )
    }
}

/// Gives a sentence's first word a capital.
///
/// # Arguments
///
/// * `s` - The sentence.
///
/// # Returns
///
/// It, capitalised.
fn capitalised(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

/// Where the user keeps OMG's files for tcs-xtce and tcs-xtcee:
/// `$XDG_DATA_HOME/tcs-xtcee` or `~/.local/share/tcs-xtcee`.
///
/// # Returns
///
/// The directory, which may not exist, or `None` without a home
/// directory.
pub fn user_data() -> Option<PathBuf> {
    let base = match std::env::var_os("XDG_DATA_HOME") {
        Some(d) if !d.is_empty() => PathBuf::from(d),
        _ => PathBuf::from(std::env::var_os("HOME")?).join(".local/share"),
    };
    Some(base.join("tcs-xtcee"))
}

/// Gives `references/` of the checkout this crate was built in.
///
/// # Returns
///
/// The directory, which exists only in a checkout.
pub fn checkout_references() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../references")
}

/// Finds one of OMG's files, without downloading anything.
///
/// # Arguments
///
/// * `name`  - Its file name, as `references/` and the data directory
///             keep it, such as `xtce-1.3.xsd`.
/// * `url`   - Where OMG publishes it.
/// * `what`  - What it is, as a sentence names it.
/// * `first` - A directory to look in before the others, as
///             `--schema-dir` names one, or `None`.
///
/// # Returns
///
/// Where it is, or, if it is nowhere, what to download and where to keep
/// it.
///
/// # Errors
///
/// Says so when it is nowhere, and there is no home directory to keep
/// it in.
pub fn find(
    name: &str,
    url: &str,
    what: &str,
    first: Option<&Path>,
) -> Result<Result<PathBuf, Missing>, String> {
    let data = user_data();
    let places: Vec<PathBuf> = first
        .map(|d| d.join(name))
        .into_iter()
        .chain(data.as_ref().map(|d| d.join(name)))
        .chain(std::iter::once(checkout_references().join(name)))
        .collect();
    if let Some(p) = places.iter().find(|p| p.is_file()) {
        return Ok(Ok(p.clone()));
    }
    let dir = data.ok_or_else(|| {
        format!(
            "{what} is needed, and it isn't on this machine, and there is \
             no home directory to keep it in: set HOME or XDG_DATA_HOME"
        )
    })?;
    Ok(Err(Missing {
        what: what.to_string(),
        url: url.to_string(),
        path: dir.join(name),
        looked: places,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_first_where_it_is_told() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("x.xsd"), "<schema/>").unwrap();
        let got =
            find("x.xsd", "https://example.org/x", "it", Some(dir.path()));
        assert_eq!(got.unwrap().unwrap(), dir.path().join("x.xsd"));
    }

    #[test]
    fn says_everywhere_it_looked() {
        let dir = tempfile::tempdir().unwrap();
        let m = find(
            "not-one-of-omgs.xsd",
            "https://example.org/n",
            "it",
            Some(dir.path()),
        )
        .unwrap()
        .unwrap_err();
        assert_eq!(m.looked[0], dir.path().join("not-one-of-omgs.xsd"));
        assert!(m
            .looked
            .last()
            .unwrap()
            .ends_with("references/not-one-of-omgs.xsd"));
        assert!(m.path.ends_with("tcs-xtcee/not-one-of-omgs.xsd"));
    }

    #[test]
    fn says_what_to_do_when_it_is_not_downloaded() {
        let m = Missing {
            what: "the XTCE 1.3 schema".to_string(),
            url: "https://example.org/x.xsd".to_string(),
            path: PathBuf::from("/home/u/.local/share/tcs-xtcee/x.xsd"),
            looked: Vec::new(),
        };
        assert!(m.question().starts_with("The XTCE 1.3 schema is not"));
        assert!(m.question().ends_with("Download it?"));
        assert!(m.refused().contains("save it as /home/u/"));
    }
}
