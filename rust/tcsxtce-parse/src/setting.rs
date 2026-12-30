//! The settings an error names: the one that would relax a refusal, or the
//! one whose reading in force led to it, as structured values, and the
//! words each front end spells them in.
//!
//! An error's text names a setting where it says how to read a document
//! anyway, such as "give --resolve-open xinclude:xml". A program that uses
//! this crate as a library has no command line, though, and C and Python
//! programs set the same things by their own arguments. So what an
//! [`Issue`](crate::model::Issue) says carries each setting it names as a
//! mark (see [`tcsxtce::setting`]), and its text is made from the marks
//! on demand, in the terms of the caller's front end, a [`Spelling`]:
//!
//! - [`Spelling::Library`], this crate's own terms, such as
//!   `Resolutions::parse(["xinclude:xml"])` or
//!   `Options::allow_behaviour = Allowed::parse(["alarms"])`: what an
//!   error's `Display`, `to_string()` and `message()` give;
//! - [`Spelling::CommandLine`], the `tcs-xtce` program's options, such as
//!   `--resolve-open xinclude:xml`;
//! - [`Spelling::C`] and [`Spelling::Python`], the arguments of the C and
//!   Python bridges' functions, such as `resolve_open=["xinclude:xml"]`.
//!
//! [`Issue::render`](crate::model::Issue::render),
//! [`Reason::render`](crate::model::Reason::render) and the errors'
//! `render` methods make the text; [`Issue::settings`] gives the settings
//! it names as [`Mention`]s, so that a caller can act on them, or word
//! them itself, without reading the text:
//!
//! ```
//! use tcsxtce_parse::behaviour::{find, Kind};
//! use tcsxtce_parse::model::Issue;
//! use tcsxtce_parse::setting::{Role, Setting, Spelling};
//!
//! let text = b"<SpaceSystem name='S'><DefaultAlarm/></SpaceSystem>";
//! let issue = Issue::new(find(text)[0].marked_refusal());
//! let m = issue.settings().next().unwrap();
//! assert_eq!(m.role, Role::Relaxes);
//! assert_eq!(m.setting, Setting::AllowBehaviour { kind: Some(Kind::Alarms) });
//! assert!(issue
//!     .render(Spelling::CommandLine)
//!     .contains("Give --allow-behaviour alarms (or all)"));
//! assert!(issue
//!     .to_string()
//!     .contains(r#"Options::allow_behaviour = Allowed::parse(["alarms"])"#));
//! ```
//!
//! [`Issue::settings`]: crate::model::Issue::settings

use crate::behaviour::{Kind, KINDS};
pub use tcsxtce::setting::{
    marks, render, write, Mark, Name, Role, Spelling, IN_FORCE, RELAXES,
};

/// A setting an error names, with its value where the error gives one.
/// Every name and value is borrowed from the error's text, so nothing is
/// allocated to give one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Setting<'a> {
    /// The kinds of behaviour a build without the `behaviour` feature
    /// reads without evaluating them: `Options::allow_behaviour`,
    /// `--allow-behaviour`.
    AllowBehaviour {
        /// The kind named, or `None` where the text names none.
        kind: Option<Kind>,
    },
    /// Whether the run-time codec's mission is read with dynamic
    /// allocations: `Options::dynamic_allocations`.
    DynamicAllocations,
    /// The most values before the latest that the run-time codec's
    /// current value table keeps for a negative instance:
    /// `Options::history_depth`.
    HistoryDepth,
    /// The table of leap seconds: `Options::leap_seconds`,
    /// `--leap-seconds`.
    LeapSeconds,
    /// A departure from XTCE that another implementation makes, copied
    /// on request: `Resolutions::match_implementations`,
    /// `--match-implementation`.
    MatchImplementation {
        /// The departure's tag, one of
        /// [`DEPARTURES`](crate::resolve::DEPARTURES), or `None` where
        /// the text names none.
        departure: Option<&'a str>,
        /// The implementation named, such as `yamcs`, or `None` where the
        /// text names none.
        implementation: Option<&'a str>,
    },
    /// How to read something XTCE leaves open: `Resolutions::parse`,
    /// `--resolve-open`.
    ResolveOpen {
        /// The issue's tag, one of [`ISSUES`](crate::resolve::ISSUES), or
        /// `all`; `None` where the text names none.
        issue: Option<&'a str>,
        /// The reading named, such as `reject` or `tcsxtce-0`, or `None`
        /// where the text names none.
        reading: Option<&'a str>,
    },
    /// The directory OMG's XTCE schemas are looked for in first, before
    /// the user's data directory and a checkout's `references/`:
    /// `Resolutions::set_schema_dir`, `--schema-dir`.
    SchemaDir,
    /// The room in bytes stated for a session variable's string or binary
    /// value, by its parameter's path: `Options::session_room`.
    SessionRoom,
}

/// A setting an error names, and what part it has in what it says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Mention<'a> {
    /// What part it has: [`Role::Relaxes`] for the setting the message
    /// offers to relax a refusal, [`Role::InForce`] for one whose reading
    /// led to it.
    pub role: Role,
    /// The setting, with its value where the text gives one.
    pub setting: Setting<'a>,
}

impl<'a> From<Mark<'a>> for Mention<'a> {
    /// Types a mark's setting and value.
    fn from(m: Mark<'a>) -> Mention<'a> {
        let pair = m.value.and_then(|v| v.split_once(':'));
        let setting = match m.name {
            Name::AllowBehaviour => Setting::AllowBehaviour {
                kind: m.value.and_then(|v| {
                    KINDS.iter().find(|(n, _)| *n == v).map(|(_, k)| *k)
                }),
            },
            Name::DynamicAllocations => Setting::DynamicAllocations,
            Name::HistoryDepth => Setting::HistoryDepth,
            Name::LeapSeconds => Setting::LeapSeconds,
            Name::SchemaDir => Setting::SchemaDir,
            Name::SessionRoom => Setting::SessionRoom,
            Name::MatchImplementation => Setting::MatchImplementation {
                departure: pair.map(|p| p.0),
                implementation: pair.map(|p| p.1),
            },
            // Name::ResolveOpen; a mark names no other setting in a text
            // of this crate's.
            _ => Setting::ResolveOpen {
                issue: pair.map(|p| p.0),
                reading: pair.map(|p| p.1),
            },
        };
        Mention {
            role: m.role,
            setting,
        }
    }
}

impl Setting<'_> {
    /// Names the setting, with its value, in a front end's terms, as
    /// [`render`] does in a text.
    ///
    /// # Arguments
    ///
    /// * `spelling` - The front end's terms.
    ///
    /// # Returns
    ///
    /// The name, such as `--resolve-open xinclude:xml` or
    /// `Resolutions::parse(["xinclude:xml"])`.
    pub fn spell(&self, spelling: Spelling) -> String {
        let joined;
        let (name, value) = match *self {
            Setting::AllowBehaviour { kind } => {
                (Name::AllowBehaviour, kind.map(Kind::name))
            }
            Setting::DynamicAllocations => (Name::DynamicAllocations, None),
            Setting::HistoryDepth => (Name::HistoryDepth, None),
            Setting::LeapSeconds => (Name::LeapSeconds, None),
            Setting::SchemaDir => (Name::SchemaDir, None),
            Setting::SessionRoom => (Name::SessionRoom, None),
            Setting::MatchImplementation {
                departure,
                implementation,
            } => {
                joined = departure
                    .zip(implementation)
                    .map(|(d, i)| format!("{d}:{i}"));
                (Name::MatchImplementation, joined.as_deref())
            }
            Setting::ResolveOpen { issue, reading } => {
                joined = issue.zip(reading).map(|(i, r)| format!("{i}:{r}"));
                (Name::ResolveOpen, joined.as_deref())
            }
        };
        Mark {
            role: Role::Relaxes,
            name,
            value,
        }
        .spell(spelling)
    }
}

/// Gives the settings a text names, typed, in the order it names them.
///
/// # Arguments
///
/// * `text` - The text, as an [`Issue`](crate::model::Issue)'s message
///            holds it, with its marks.
///
/// # Returns
///
/// Each setting named, with what part it has.
pub fn mentions(text: &str) -> impl Iterator<Item = Mention<'_>> {
    marks(text).map(Mention::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_are_typed() {
        let text = "a (\u{2}--resolve-open xinclude:reject rejects it): \
                    give \u{1}--match-implementation bit-order:spp, or \
                    \u{1}--allow-behaviour alarms";
        let got: Vec<Mention> = mentions(text).collect();
        assert_eq!(
            got,
            [
                Mention {
                    role: Role::InForce,
                    setting: Setting::ResolveOpen {
                        issue: Some("xinclude"),
                        reading: Some("reject"),
                    },
                },
                Mention {
                    role: Role::Relaxes,
                    setting: Setting::MatchImplementation {
                        departure: Some("bit-order"),
                        implementation: Some("spp"),
                    },
                },
                Mention {
                    role: Role::Relaxes,
                    setting: Setting::AllowBehaviour {
                        kind: Some(Kind::Alarms)
                    },
                },
            ]
        );
        for m in &got {
            assert!(text.contains(&m.setting.spell(Spelling::CommandLine)));
        }
    }
}
