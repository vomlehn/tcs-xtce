//! The settings an error's text names, marked so that the text can be
//! made in the terms of whichever front end the caller uses: the
//! `tcs-xtce` program's options, the Rust library's API, or the C and
//! Python bridges' arguments.
//!
//! A text names a setting where it says how to read a document anyway,
//! such as "give --resolve-open xinclude:xml". The setting is marked by a
//! control character that XML 1.0 doesn't allow in a document, so no name
//! or text taken from a document can make one: [`RELAXES`] or
//! [`IN_FORCE`], put just before the command-line option's name. The value
//! after the name, if one follows, is the next word: for `--resolve-open`
//! and `--match-implementation`, a word with one colon in it, such as
//! `xinclude:xml`; for `--allow-behaviour`, a word with none, other than
//! `all`. [`render`] makes the text in a front end's terms, and [`marks`]
//! gives the settings it names. `tcsxtce_parse::setting` gives them as
//! typed values.

use core::fmt;

#[cfg(feature = "alloc")]
use alloc::string::String;

/// The mark before a setting that would relax a refusal: the text offers
/// it as the way to read the document anyway.
pub const RELAXES: char = '\u{1}';

/// The mark before a setting whose reading, in force, led to what the
/// text says: another reading of the same setting may relax it.
pub const IN_FORCE: char = '\u{2}';

/// The terms a setting is named in: those of the front end whose caller
/// reads the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Spelling {
    /// The Rust library's API, such as `Resolutions::parse(["a:b"])` and
    /// `Options::allow_behaviour`: for a Rust program that uses it.
    Library,
    /// The `tcs-xtce` program's options, such as `--resolve-open a:b`.
    CommandLine,
    /// The C bridge's arguments, such as the `resolve` argument of
    /// `xtce_dyn_mission_read_match`.
    C,
    /// The Python bridge's arguments, such as `Mission`'s
    /// `resolve_open=["a:b"]`.
    Python,
}

/// A setting that a mark may name, by its command-line option.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Name {
    /// The kinds of behaviour a build without the `behaviour` feature
    /// reads without evaluating them: `--allow-behaviour`.
    AllowBehaviour,
    /// Whether the run-time codec's mission is read with dynamic
    /// allocations, its values with no largest size growing as they need:
    /// a setting of the run-time codec alone, which the `tcs-xtce`
    /// program has no option for, marked as `--dynamic-allocations`.
    DynamicAllocations,
    /// The most values before the latest that the run-time codec's
    /// current value table keeps for a negative instance: a setting of
    /// the run-time codec alone, marked as `--history-depth`.
    HistoryDepth,
    /// The table of leap seconds: `--leap-seconds`.
    LeapSeconds,
    /// A departure from XTCE another implementation makes, copied on
    /// request: `--match-implementation`.
    MatchImplementation,
    /// How to read something XTCE leaves open: `--resolve-open`.
    ResolveOpen,
    /// The directory OMG's XTCE schemas are looked for in first:
    /// `--schema-dir`.
    SchemaDir,
    /// The room in bytes stated for a session variable's string or binary
    /// value, by its parameter's path: a setting of the run-time codec
    /// alone, marked as `--session-room`.
    SessionRoom,
}

/// Each setting a mark may name, with its command-line option, or the
/// word that marks it where the `tcs-xtce` program has no option for it,
/// in alphabetical order.
const OPTIONS: [(&str, Name); 8] = [
    ("--allow-behaviour", Name::AllowBehaviour),
    ("--dynamic-allocations", Name::DynamicAllocations),
    ("--history-depth", Name::HistoryDepth),
    ("--leap-seconds", Name::LeapSeconds),
    ("--match-implementation", Name::MatchImplementation),
    ("--resolve-open", Name::ResolveOpen),
    ("--schema-dir", Name::SchemaDir),
    ("--session-room", Name::SessionRoom),
];

/// What part a setting has in what a text says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Role {
    /// The text offers it: giving it relaxes the refusal.
    Relaxes,
    /// Its reading, in force, led to what the text says; another reading
    /// of the same setting may relax it.
    InForce,
}

/// A setting a text names, as its mark and the words after it give it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Mark<'a> {
    /// What part it has.
    pub role: Role,
    /// The setting.
    pub name: Name,
    /// Its value, borrowed from the text, such as `xinclude:xml` or
    /// `alarms`; `None` where the text gives none.
    pub value: Option<&'a str>,
}

/// One piece of a text: words as they are, or a setting it names.
enum Piece<'a> {
    /// Words with no mark in them.
    Words(&'a str),
    /// A setting named, which a mark began.
    Named(Mark<'a>),
}

/// Splits a text into its words and the settings it names.
struct Pieces<'a> {
    /// What is left of the text.
    rest: &'a str,
}

impl<'a> Iterator for Pieces<'a> {
    type Item = Piece<'a>;

    /// Gives the next piece: the words before the next mark, or the
    /// setting the mark names, with its value, if one follows.
    fn next(&mut self) -> Option<Piece<'a>> {
        loop {
            if self.rest.is_empty() {
                return None;
            }
            let at = self.rest.find([RELAXES, IN_FORCE]);
            if at != Some(0) {
                let end = at.unwrap_or(self.rest.len());
                let (words, rest) = self.rest.split_at(end);
                self.rest = rest;
                return Some(Piece::Words(words));
            }
            let role = if self.rest.starts_with(RELAXES) {
                Role::Relaxes
            } else {
                Role::InForce
            };
            // Both marks are one byte long.
            let after = &self.rest[1..];
            let Some((option, name)) =
                OPTIONS.iter().find(|(o, _)| after.starts_with(o))
            else {
                // A mark that names no setting is left out of the text,
                // which goes on after it.
                self.rest = after;
                continue;
            };
            let tail = &after[option.len()..];
            let value = value(*name, tail);
            let used = value.map_or(0, |v| v.len() + 1);
            self.rest = &tail[used..];
            return Some(Piece::Named(Mark {
                role,
                name: *name,
                value,
            }));
        }
    }
}

/// Reads a setting's value from the text after its option's name, where
/// one follows it: a space, then a word of the form the setting takes.
///
/// # Arguments
///
/// * `name` - The setting.
/// * `tail` - The text after the option's name.
///
/// # Returns
///
/// The value, or `None` where none follows.
fn value(name: Name, tail: &str) -> Option<&str> {
    let word = tail.strip_prefix(' ')?;
    let end = word
        .find(|c: char| !(c.is_ascii_alphanumeric() || "-_:".contains(c)))
        .unwrap_or(word.len());
    let word = word[..end].trim_end_matches(':');
    let colons = word.matches(':').count();
    let ok = match name {
        Name::DynamicAllocations
        | Name::HistoryDepth
        | Name::LeapSeconds
        | Name::SchemaDir
        | Name::SessionRoom => false,
        Name::AllowBehaviour => colons == 0 && word != "all",
        Name::MatchImplementation | Name::ResolveOpen => {
            colons == 1 && !word.starts_with(':')
        }
    };
    (ok && !word.is_empty()).then_some(word)
}

/// Gives the settings a text names, in the order it names them.
///
/// # Arguments
///
/// * `text` - The text, with its marks.
///
/// # Returns
///
/// Each setting named.
pub fn marks(text: &str) -> impl Iterator<Item = Mark<'_>> {
    Pieces { rest: text }.filter_map(|p| match p {
        Piece::Named(m) => Some(m),
        Piece::Words(_) => None,
    })
}

/// Writes a text with each setting it names in a front end's terms: the
/// one function that words settings, for every front end.
///
/// # Arguments
///
/// * `text`     - The text, with its marks.
/// * `spelling` - The front end's terms.
///
/// # Returns
///
/// The text, with no marks left in it.
#[cfg(feature = "alloc")]
pub fn render(text: &str, spelling: Spelling) -> String {
    let mut out = String::with_capacity(text.len() + 32);
    // Writing to a String can't fail.
    let _ = write(text, spelling, &mut out);
    out
}

/// Writes a text as [`render`] makes it, without allocating: for code
/// that runs with no allocator, such as generated code's messages.
///
/// # Arguments
///
/// * `text`     - The text, with its marks.
/// * `spelling` - The front end's terms.
/// * `out`      - Where the text goes.
///
/// # Errors
///
/// Whatever `out` gives.
pub fn write<W: fmt::Write + ?Sized>(
    text: &str,
    spelling: Spelling,
    out: &mut W,
) -> fmt::Result {
    for p in (Pieces { rest: text }) {
        match p {
            Piece::Words(w) => out.write_str(w)?,
            Piece::Named(m) => m.write(spelling, out)?,
        }
    }
    Ok(())
}

/// A writer that passes text on as [`write()`] makes it: each piece written
/// to it must hold a mark and the words that follow it whole, as a
/// literal in `write!` does.
pub struct Rendering<'w, W: fmt::Write + ?Sized> {
    /// Where the text goes.
    pub out: &'w mut W,
    /// The front end's terms.
    pub spelling: Spelling,
}

impl<W: fmt::Write + ?Sized> fmt::Write for Rendering<'_, W> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        write(s, self.spelling, self.out)
    }
}

impl Mark<'_> {
    /// Names the setting, with its value, in a front end's terms.
    ///
    /// # Arguments
    ///
    /// * `spelling` - The front end's terms.
    ///
    /// # Returns
    ///
    /// The name, such as `--resolve-open xinclude:xml` or
    /// `Resolutions::parse(["xinclude:xml"])`.
    #[cfg(feature = "alloc")]
    pub fn spell(&self, spelling: Spelling) -> String {
        let mut out = String::new();
        // Writing to a String can't fail.
        let _ = self.write(spelling, &mut out);
        out
    }

    /// Writes the setting's name, with its value, in a front end's terms,
    /// as [`Mark::spell`] gives it.
    ///
    /// # Arguments
    ///
    /// * `spelling` - The front end's terms.
    /// * `out`      - Where the name goes.
    ///
    /// # Errors
    ///
    /// Whatever `out` gives.
    fn write<W: fmt::Write + ?Sized>(
        &self,
        spelling: Spelling,
        out: &mut W,
    ) -> fmt::Result {
        use Spelling as S;
        let (lead, open, close) = match (self.name, spelling) {
            (Name::AllowBehaviour, S::CommandLine) => {
                ("--allow-behaviour", " ", "")
            }
            (Name::AllowBehaviour, S::C) => {
                ("the allowed argument", " \"", "\"")
            }
            (Name::AllowBehaviour, S::Python) => {
                ("allow_behaviour", "=[\"", "\"]")
            }
            (Name::AllowBehaviour, _) => match self.value {
                None => ("Options::allow_behaviour", "", ""),
                Some(_) => (
                    "Options::allow_behaviour = Allowed::parse",
                    "([\"",
                    "\"])",
                ),
            },
            // The run-time codec's own settings, which the tcs-xtce
            // program has no options for, are named as the library names
            // them on its command line too.
            (Name::DynamicAllocations, S::C) => {
                ("the XTCE_DYN_DYNAMIC_ALLOCATIONS flag", "", "")
            }
            (Name::DynamicAllocations, S::Python) => {
                ("dynamic_allocations=True", "", "")
            }
            (Name::DynamicAllocations, _) => {
                ("Options::dynamic_allocations = true", "", "")
            }
            (Name::HistoryDepth, S::C) => {
                ("the history_depth argument", "", "")
            }
            (Name::HistoryDepth, S::Python) => ("history_depth", "", ""),
            (Name::HistoryDepth, _) => ("Options::history_depth", "", ""),
            (Name::LeapSeconds, S::CommandLine) => ("--leap-seconds", "", ""),
            (Name::LeapSeconds, S::C) => ("the leap argument", "", ""),
            (Name::LeapSeconds, S::Python) => ("leap_seconds", "", ""),
            (Name::LeapSeconds, _) => ("Options::leap_seconds", "", ""),
            (Name::MatchImplementation, S::CommandLine) => {
                ("--match-implementation", " ", "")
            }
            (Name::MatchImplementation, S::C) => {
                ("the matched argument", " \"", "\"")
            }
            (Name::MatchImplementation, S::Python) => {
                ("match_implementation", "=[\"", "\"]")
            }
            (Name::MatchImplementation, _) => {
                ("Resolutions::match_implementations", "([\"", "\"])")
            }
            (Name::ResolveOpen, S::CommandLine) => ("--resolve-open", " ", ""),
            (Name::ResolveOpen, S::C) => ("the resolve argument", " \"", "\""),
            (Name::ResolveOpen, S::Python) => ("resolve_open", "=[\"", "\"]"),
            (Name::ResolveOpen, _) => ("Resolutions::parse", "([\"", "\"])"),
            (Name::SchemaDir, S::CommandLine) => ("--schema-dir", "", ""),
            (Name::SchemaDir, S::C) => ("the schema_dir argument", "", ""),
            (Name::SchemaDir, S::Python) => ("schema_dir", "", ""),
            (Name::SchemaDir, _) => ("Resolutions::set_schema_dir", "", ""),
            (Name::SessionRoom, S::C) => ("the rooms argument", "", ""),
            (Name::SessionRoom, S::Python) => ("session_room", "", ""),
            (Name::SessionRoom, _) => ("Options::session_room", "", ""),
        };
        out.write_str(lead)?;
        if let Some(v) = self.value {
            out.write_str(open)?;
            out.write_str(v)?;
            out.write_str(close)?;
        }
        Ok(())
    }
}

#[cfg(all(test, feature = "alloc"))]
mod tests {
    use super::*;
    use alloc::format;
    use alloc::vec::Vec;

    #[test]
    fn values_are_read_from_the_text_after_the_mark() {
        let text = "a (\u{2}--resolve-open xinclude:reject rejects it): \
                    give \u{1}--match-implementation bit-order:spp, or \
                    \u{1}--allow-behaviour alarms; \u{2}--resolve-open \
                    resolves; \u{1}--allow-behaviour all";
        let got: Vec<Mark> = marks(text).collect();
        let m = |role, name, value| Mark { role, name, value };
        assert_eq!(
            got,
            [
                m(Role::InForce, Name::ResolveOpen, Some("xinclude:reject")),
                m(
                    Role::Relaxes,
                    Name::MatchImplementation,
                    Some("bit-order:spp")
                ),
                m(Role::Relaxes, Name::AllowBehaviour, Some("alarms")),
                m(Role::InForce, Name::ResolveOpen, None),
                m(Role::Relaxes, Name::AllowBehaviour, None),
            ]
        );
    }

    #[test]
    fn each_front_end_has_its_own_words() {
        let text = "x: give \u{1}--resolve-open xinclude:xml to read it";
        let cases = [
            (Spelling::CommandLine, "--resolve-open xinclude:xml"),
            (Spelling::Library, "Resolutions::parse([\"xinclude:xml\"])"),
            (Spelling::C, "the resolve argument \"xinclude:xml\""),
            (Spelling::Python, "resolve_open=[\"xinclude:xml\"]"),
        ];
        for (s, want) in cases {
            assert_eq!(
                render(text, s),
                format!("x: give {want} to read it"),
                "{s:?}"
            );
        }
        // A bare option, with a colon after it, keeps the colon.
        assert_eq!(
            render("\u{2}--resolve-open: 'x' is no issue", Spelling::Library),
            "Resolutions::parse: 'x' is no issue"
        );
    }

    #[test]
    fn a_mark_that_names_nothing_is_left_out() {
        assert_eq!(render("a\u{1}b\u{2}", Spelling::Library), "ab");
        assert_eq!(marks("a\u{1}b").count(), 0);
    }
}
