//! What XTCE says a mission's data does, beside how it is laid out:
//! calibrators, alarms, algorithms and verifiers, which this crate calls
//! its behaviour, as against its structure. A build without the
//! `behaviour` feature evaluates none of it, and refuses a document that
//! has any, naming where, unless `--allow-behaviour` allows its kind.
//!
//! "Structure" and "behaviour" are UML's names for the two halves of a
//! model: what a thing is made of, and what it does.

use crate::model::{Error, Location};
use crate::resolve::split_items;
use crate::setting::{Setting, Spelling};
use crate::xml::{decode, Event, Reader};

/// Whether this build evaluates behaviour: whether it was built with the
/// `behaviour` feature.
pub const BUILT: bool = cfg!(feature = "behaviour");

/// A kind of behaviour, as `--allow-behaviour` names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Kind {
    /// Alarms: DefaultAlarm, ContextAlarmList and
    /// ParametersToSuspendAlarmsOnSet.
    Alarms,
    /// Algorithms: an AlgorithmSet, and an algorithm written anywhere
    /// else, such as a CustomAlgorithm in a MatchCriteria or a
    /// FromBinaryTransformAlgorithm in an encoding.
    Algorithms,
    /// Calibrators: DefaultCalibrator and ContextCalibratorList.
    Calibrators,
    /// Verifiers: VerifierSet.
    Verifiers,
}

/// Each kind, with the name `--allow-behaviour` gives it, in alphabetical
/// order.
pub const KINDS: [(&str, Kind); 4] = [
    ("alarms", Kind::Alarms),
    ("algorithms", Kind::Algorithms),
    ("calibrators", Kind::Calibrators),
    ("verifiers", Kind::Verifiers),
];

/// Each XTCE 1.3 element that holds behaviour, with its kind, in
/// alphabetical order. Elements only ever inside one of these, such as a
/// ContextCalibrator's Calibrator or a verifier's CheckWindowAlgorithms,
/// are left out: the element around them is found.
pub const ELEMENTS: [(&str, Kind); 15] = [
    ("AlgorithmSet", Kind::Algorithms),
    ("ContextAlarmList", Kind::Alarms),
    ("ContextCalibratorList", Kind::Calibrators),
    ("CustomAlgorithm", Kind::Algorithms),
    ("DecodingAlgorithm", Kind::Algorithms),
    ("DefaultAlarm", Kind::Alarms),
    ("DefaultCalibrator", Kind::Calibrators),
    ("EncodingAlgorithm", Kind::Algorithms),
    ("FromBinaryTransformAlgorithm", Kind::Algorithms),
    ("InputAlgorithm", Kind::Algorithms),
    ("InvertAlgorithm", Kind::Algorithms),
    ("MathAlgorithm", Kind::Algorithms),
    ("ParametersToSuspendAlarmsOnSet", Kind::Alarms),
    ("ToBinaryTransformAlgorithm", Kind::Algorithms),
    ("VerifierSet", Kind::Verifiers),
];

impl Kind {
    /// Gives the kind's name, as `--allow-behaviour` takes it.
    ///
    /// # Returns
    ///
    /// The name, such as `alarms`.
    pub fn name(self) -> &'static str {
        KINDS
            .iter()
            .find(|(_, k)| *k == self)
            .map(|(n, _)| *n)
            .expect("every kind is in KINDS")
    }

    /// Gives the kind's bit in an [`Allowed`].
    ///
    /// # Returns
    ///
    /// The bit.
    fn bit(self) -> u8 {
        let i = KINDS
            .iter()
            .position(|(_, k)| *k == self)
            .expect("every kind is in KINDS");
        1 << i
    }
}

/// The kinds of behaviour `--allow-behaviour` allows in a document read
/// by a build without the `behaviour` feature. None, by default.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Allowed(
    /// A bit for each kind allowed, in the order of [`KINDS`].
    u8,
);

impl Allowed {
    /// Allows no kind: the default.
    pub const NONE: Allowed = Allowed(0);

    /// Allows every kind.
    pub const ALL: Allowed = Allowed((1 << KINDS.len()) - 1);

    /// Parses `--allow-behaviour` values: each a comma-separated list of
    /// kinds, such as `alarms,verifiers`, or `all` for every kind. The
    /// kinds of every value given are allowed.
    ///
    /// # Arguments
    ///
    /// * `texts` - The values, in the order given.
    ///
    /// # Returns
    ///
    /// The kinds allowed.
    ///
    /// # Errors
    ///
    /// Invalid, if the value or an item is empty, has white space other than
    /// one space after a comma, or is not a kind or `all`.
    pub fn parse<'s, I>(texts: I) -> Result<Allowed, Error>
    where
        I: IntoIterator<Item = &'s str>,
    {
        let mut out = Allowed::NONE;
        for text in texts {
            for item in split_items("--allow-behaviour", "kind", text)? {
                out = out.with(item)?;
            }
        }
        Ok(out)
    }

    /// Adds one item of an `--allow-behaviour` value.
    ///
    /// # Arguments
    ///
    /// * `item` - The item: a kind, or `all`.
    ///
    /// # Returns
    ///
    /// The kinds allowed, with the item's.
    ///
    /// # Errors
    ///
    /// As [`Allowed::parse`]'s.
    fn with(self, item: &str) -> Result<Allowed, Error> {
        if item == "all" {
            return Ok(Allowed::ALL);
        }
        match KINDS.iter().find(|(n, _)| *n == item) {
            Some((_, k)) => Ok(Allowed(self.0 | k.bit())),
            None => {
                let names: Vec<&str> = KINDS.iter().map(|(n, _)| *n).collect();
                let found = format!("'{item}'");
                Err(Error::Invalid(
                    format!(
                        "\x02--allow-behaviour: {found} is not a kind of \
                         behaviour; give a comma-separated list of {}, or \
                         all",
                        names.join(", ")
                    )
                    .into(),
                ))
            }
        }
    }

    /// Says whether a kind is allowed.
    ///
    /// # Arguments
    ///
    /// * `kind` - The kind.
    ///
    /// # Returns
    ///
    /// Whether it is.
    pub fn allows(self, kind: Kind) -> bool {
        self.0 & kind.bit() != 0
    }
}

/// An element of a document that holds behaviour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Found {
    /// Where its start tag is, in bytes from the start of the document's
    /// text, with any includes in place.
    pub offset: usize,
    /// Its place in [`ELEMENTS`].
    pub element: usize,
}

impl Found {
    /// Gives the element's name.
    ///
    /// # Returns
    ///
    /// Its local name, such as `DefaultAlarm`.
    pub fn name(self) -> &'static str {
        ELEMENTS[self.element].0
    }

    /// Gives the element's kind.
    ///
    /// # Returns
    ///
    /// The kind.
    pub fn kind(self) -> Kind {
        ELEMENTS[self.element].1
    }

    /// Gives the setting that relaxes the refusal of the element by a
    /// build without the `behaviour` feature: its kind, allowed.
    ///
    /// # Returns
    ///
    /// The setting, `Options::allow_behaviour` with the element's kind.
    pub fn relaxed_by(self) -> Setting<'static> {
        Setting::AllowBehaviour {
            kind: Some(self.kind()),
        }
    }

    /// Says why a build without the `behaviour` feature refuses the
    /// element, and how to read the document anyway, naming the setting
    /// that relaxes it in this crate's terms
    /// ([`Options::allow_behaviour`](crate::dynxtce::Options)).
    ///
    /// # Returns
    ///
    /// What the refusal says, without where.
    pub fn refusal(self) -> String {
        self.refusal_as(Spelling::Library)
    }

    /// Says why a build without the `behaviour` feature refuses the
    /// element, as [`Found::refusal`] does, naming the setting that
    /// relaxes it in a front end's terms.
    ///
    /// # Arguments
    ///
    /// * `spelling` - The front end's terms, such as
    ///                [`Spelling::CommandLine`] for `--allow-behaviour`.
    ///
    /// # Returns
    ///
    /// What the refusal says, without where.
    pub fn refusal_as(self, spelling: Spelling) -> String {
        crate::setting::render(&self.marked_refusal(), spelling)
    }

    /// Says why a build without the `behaviour` feature refuses the
    /// element, as [`Found::refusal`] does, with the setting that relaxes
    /// it marked, as an [`Issue`](crate::model::Issue)'s message holds it
    /// (see [`crate::setting`]).
    ///
    /// # Returns
    ///
    /// What the refusal says, without where.
    pub fn marked_refusal(self) -> String {
        format!(
            "<{}> holds {}, which this build of tcs-xtce doesn't evaluate: \
             it was built without its behaviour feature, to read only how \
             data is laid out. Give \x01--allow-behaviour {} (or all) to \
             read the document with them left unevaluated, or use a build \
             with the behaviour feature",
            self.name(),
            self.kind().name(),
            self.kind().name()
        )
    }
}

/// Finds the elements of a document that hold behaviour, by their local
/// names, whatever namespace they are in: an element in another
/// namespace is refused for that elsewhere, unless `--match-implementation
/// element-namespace:yamcs` reads it as XTCE's. One inside another found
/// is left out.
///
/// # Arguments
///
/// * `text` - The document's text, with any includes in place.
///
/// # Returns
///
/// The elements, in the order of the text; none if the text isn't XML
/// the reader takes, which reading the document reports.
pub fn find(text: &[u8]) -> Vec<Found> {
    let mut out = Vec::new();
    let Ok(text) = decode(text) else {
        return out;
    };
    let Ok(mut r) = Reader::new(&text) else {
        return out;
    };
    // An earlier version's document read by name has its behaviour found
    // too; reading it refuses one not read so.
    r.allow_earlier();
    if r.root().is_err() {
        return out;
    }
    // The depth of the open elements, the root's 1, and of the element
    // found that the reader is inside, if any. The reader ends even an
    // empty element with an End.
    let mut depth = 1;
    let mut inside: Option<usize> = None;
    while depth > 0 {
        match r.next_event() {
            Ok(Event::Start(t)) => {
                depth += 1;
                if inside.is_none() {
                    let name = t.local_name();
                    if let Some(i) =
                        ELEMENTS.iter().position(|(n, _)| *n == name)
                    {
                        out.push(Found {
                            offset: t.offset(),
                            element: i,
                        });
                        inside = Some(depth);
                    }
                }
            }
            Ok(Event::End) => {
                if inside == Some(depth) {
                    inside = None;
                }
                depth -= 1;
            }
            Ok(Event::Text(_)) => {}
            Err(_) => break,
        }
    }
    out
}

/// Makes the error that refuses a document's behaviour, if a build
/// without the `behaviour` feature reads it and `--allow-behaviour`
/// doesn't allow it.
///
/// # Arguments
///
/// * `found`   - Each element found that holds behaviour, with where it
///               is.
/// * `allowed` - The kinds `--allow-behaviour` allows.
///
/// # Returns
///
/// The error, listing each element refused, or `None` for none.
pub fn refusal<I>(found: I, allowed: Allowed) -> Option<Error>
where
    I: IntoIterator<Item = (Found, Option<Location>)>,
{
    if BUILT {
        return None;
    }
    let issues: Vec<crate::model::Issue> = found
        .into_iter()
        .filter(|(f, _)| !allowed.allows(f.kind()))
        .map(|(f, at)| crate::model::Issue::at(at, f.marked_refusal()))
        .collect();
    (!issues.is_empty()).then(|| {
        Error::Unsupported(crate::model::Reason::list(
            crate::compile::UNSUPPORTED_HEADING,
            issues,
        ))
    })
}
