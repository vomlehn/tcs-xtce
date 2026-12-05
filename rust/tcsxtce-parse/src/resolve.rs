//! The resolutions of what XTCE leaves open, which `--resolve-open`
//! chooses: for each issue, a tag, and the ways tcs-xtce can take it, the
//! first the default. See "Where XTCE is undefined, ambiguous or
//! contradictory" in docs/tcs-xtce.rst.

use crate::model::Error;

/// Each issue: its tag, then its resolutions, the default first.
pub const ISSUES: [(&str, &[&str]); 21] = [
    ("bit-order", &["xtce", "ignore"]),
    ("little-endian", &["xtce", "yamcs", "spp"]),
    ("byte-order-mark", &["xtce", "yamcs", "none"]),
    ("charset-byte-order", &["charset", "byte-order", "refuse"]),
    ("fixed-value-short", &["pad", "refuse"]),
    ("container-size", &["pad", "none"]),
    ("unused-bits", &["ignore", "check"]),
    ("overlap", &["overwrite", "refuse"]),
    ("fixed-string", &["field", "zero"]),
    ("base-type", &["green-book", "yamcs"]),
    ("alarm-bounds", &["green-book", "yamcs"]),
    ("command-base", &["xtce", "yamcs"]),
    ("name-path", &["xtce", "yamcs"]),
    ("name-scope", &["upward", "local"]),
    ("repeat-count", &["xtce", "green-book"]),
    ("range-form", &["outside", "inside"]),
    ("instance-zero", &["last", "first"]),
    ("rounding", &["yamcs", "half-away"]),
    ("valid-range", &["refuse", "accept"]),
    ("unlisted-enum", &["refuse", "accept"]),
    ("included-assignment", &["checked", "fixed"]),
];

/// How each issue XTCE leaves open is resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolutions {
    /// Each issue's resolution, in the order of [`ISSUES`].
    chosen: [&'static str; ISSUES.len()],
}

impl Default for Resolutions {
    /// The defaults: each issue's first resolution.
    fn default() -> Self {
        let mut chosen = [""; ISSUES.len()];
        for (c, (_, r)) in chosen.iter_mut().zip(ISSUES.iter()) {
            *c = r[0];
        }
        Resolutions { chosen }
    }
}

impl Resolutions {
    /// Parses `--resolve-open` values: each a comma-separated list of
    /// `issue:resolution`; a later one for the same issue wins.
    ///
    /// # Arguments
    ///
    /// * `texts` - The values, in the order given.
    ///
    /// # Returns
    ///
    /// The resolutions.
    ///
    /// # Errors
    ///
    /// Unsupported, if an item isn't `issue:resolution` or names an
    /// unknown issue or resolution.
    pub fn parse<'s, I>(texts: I) -> Result<Self, Error>
    where
        I: IntoIterator<Item = &'s str>,
    {
        let mut out = Resolutions::default();
        for text in texts {
            for item in text.split(',').map(str::trim) {
                if item.is_empty() {
                    continue;
                }
                let Some((issue, resolution)) = item.split_once(':') else {
                    return Err(Error::Unsupported(
                        format!(
                            "--resolve-open: '{item}' is not issue:resolution"
                        )
                        .into(),
                    ));
                };
                out.set(issue.trim(), resolution.trim())?;
            }
        }
        Ok(out)
    }

    /// Resolves one issue.
    ///
    /// # Arguments
    ///
    /// * `issue`      - The issue's tag.
    /// * `resolution` - The resolution.
    ///
    /// # Errors
    ///
    /// Unsupported, if either is unknown, naming the ones that are.
    pub fn set(&mut self, issue: &str, resolution: &str) -> Result<(), Error> {
        let Some(i) = ISSUES.iter().position(|(t, _)| *t == issue) else {
            let all: Vec<&str> = ISSUES.iter().map(|(t, _)| *t).collect();
            return Err(Error::Unsupported(
                format!(
                    "--resolve-open: no issue '{issue}'; the issues are {}",
                    all.join(", ")
                )
                .into(),
            ));
        };
        let rs = ISSUES[i].1;
        let Some(r) = rs.iter().find(|r| **r == resolution) else {
            return Err(Error::Unsupported(
                format!(
                "--resolve-open: {issue} has no resolution '{resolution}'; \
                 its resolutions are {}",
                rs.join(", ")
            )
                .into(),
            ));
        };
        self.chosen[i] = r;
        Ok(())
    }

    /// Gives an issue's resolution.
    ///
    /// # Arguments
    ///
    /// * `issue` - The issue's tag, one of [`ISSUES`].
    ///
    /// # Returns
    ///
    /// Its resolution.
    ///
    /// # Panics
    ///
    /// If the issue is unknown.
    pub fn get(&self, issue: &str) -> &'static str {
        let i = ISSUES
            .iter()
            .position(|(t, _)| *t == issue)
            .expect("a known issue");
        self.chosen[i]
    }

    /// Lists the resolutions that aren't the defaults.
    ///
    /// # Returns
    ///
    /// `issue:resolution` for each, in the order of [`ISSUES`].
    pub fn changed(&self) -> Vec<String> {
        ISSUES
            .iter()
            .zip(self.chosen.iter())
            .filter(|((_, rs), c)| rs[0] != **c)
            .map(|((t, _), c)| format!("{t}:{c}"))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_refuses() {
        let r = Resolutions::parse([
            "bit-order:ignore, little-endian:yamcs",
            "little-endian:spp",
        ])
        .unwrap();
        assert_eq!(r.changed(), ["bit-order:ignore", "little-endian:spp"]);
        assert_eq!(r.get("overlap"), "overwrite");
        for bad in ["bit-order=ignore", "nope:x", "bit-order:maybe"] {
            assert!(Resolutions::parse([bad]).is_err(), "{bad}");
        }
    }
}
