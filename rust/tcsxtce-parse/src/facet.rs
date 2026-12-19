//! Checks a value against the facets of its type in the XTCE schema: the
//! patterns and bounds that the schema's simple types give, other than
//! their enumerations, which the binding's enums check. The binding's
//! reader, generated from the schema, checks each attribute and each
//! element's text whose type has such facets against the static that
//! [`crate::generated::facets`] holds for the type, so that every value the
//! schema would refuse is refused as the document is read, naming the
//! attribute, the value and what the type allows, in this file's own words.
//!
//! The patterns are compiled by [`crate::regex`] the first time they are
//! needed, once for the process; that is while documents are read, never
//! while packets are.

use std::sync::OnceLock;

use crate::model::Dfa;
use crate::pyfmt::repr;
use crate::value::Value;

/// What XML Schema does to the white space in a value before checking it
/// against a facet: its `whiteSpace` facet, which its builtin base gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Space {
    /// Kept as written, as a `string`'s is.
    Preserve,
    /// Each tab, line feed and carriage return made a space, as a
    /// `normalizedString`'s is.
    Replace,
    /// Replaced, then runs of spaces made one and those at either end
    /// removed, as every other builtin's is.
    Collapse,
}

/// How the bounds of an [`Alt`] compare a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Number {
    /// As a whole number, for a base of `long` or `integer`.
    Whole,
    /// As a double, for a base of `double`.
    Double,
}

/// One kind of value a simple type allows: a restriction's, or one member
/// of a union's.
#[derive(Debug)]
pub struct Alt {
    /// What is done to the value's white space first.
    pub space: Space,
    /// The pattern the whole value must match, as the schema writes it,
    /// if there is one.
    pub pattern: Option<&'static str>,
    /// The least value allowed, as the schema writes it, if there is one.
    pub min: Option<&'static str>,
    /// The greatest value allowed, as the schema writes it, if there is
    /// one.
    pub max: Option<&'static str>,
    /// How the bounds compare the value.
    pub number: Number,
}

/// The facets of one simple type: a value is allowed if it is one of the
/// kinds of value its [`Alt`]s allow.
///
/// A `Facet` is a static, shared by every thread that reads documents;
/// its patterns are compiled once, by whichever thread needs them first.
#[derive(Debug)]
pub struct Facet {
    /// The simple type's name in the schema, or the name the binding made
    /// up for one defined where it is used.
    pub name: &'static str,
    /// The kinds of value it allows.
    pub alts: &'static [Alt],
    /// Its patterns, once compiled; or why one couldn't be.
    compiled: OnceLock<Result<Compiled, String>>,
}

/// The patterns of one simple type, compiled.
#[derive(Debug)]
struct Compiled {
    /// Each kind's pattern, in the order of [`Facet::alts`], `None` where
    /// a kind has none.
    alts: Vec<Option<Dfa>>,
    /// The pattern of [`UNDECIDED`] for the type, if it has one.
    undecided: Option<Dfa>,
}

/// Patterns whose values are allowed beside those the schema's pattern
/// allows, by the name of the type, while what the type allows is an
/// open point awaiting a decision: the values on which its readings
/// differ are allowed, as they were before the type's facets were
/// checked, so that nothing is decided by the check.
///
/// `ExpandedNameReferenceWithPathType`'s pattern, read as written, wants
/// two names in a row before an array index or a member, so that it
/// refuses `T[2]` and `S/T.m`, which have a name of one character there,
/// though it allows `TT[2]`; xmllint (libxml2) allows them. The pattern
/// here is the form the type's name and its counterpart without a path
/// suggest: a path, a name, then indices and members.
const UNDECIDED: [(&str, &str); 1] = [(
    "ExpandedNameReferenceWithPathType",
    concat!(
        "(/?(|\\.{1,2}/|[^.\\[\\]:/ \\t]+))*[^.\\[\\]:/ \\t]+",
        "(\\[[0-9]+\\])*(\\.[^.\\[\\]:/ \\t]+(\\[[0-9]+\\])*)*"
    ),
)];

/// The types whose values are references by name. XTCE 1.1's references
/// are plain strings, so these aren't checked in an element of XTCE 1.1's
/// namespace, which tcs-xtce reads only under `--match-implementation
/// element-namespace:yamcs`.
const REFERENCES: [&str; 4] = [
    "ExpandedNameReferenceNoPathType",
    "ExpandedNameReferenceWithPathType",
    "NameReferenceNoPathType",
    "NameReferenceWithPathType",
];

/// What a name may hold, for the rules of the types below.
const NAME: &str = "one character or more, none of them '.', '[', ']', ':', \
                    '/', a space or a tab";

/// What a path before a name may hold, for the rules of the types below.
const PATH: &str = "optionally after a path of SpaceSystems, each step the \
                    name of a SpaceSystem, '..' for the one above or '.' for \
                    this one, followed by '/', the whole path starting with \
                    '/' to start from the root";

/// What may follow a name that names part of a value.
const PART: &str = "optionally followed by indices of an array, each a \
                    whole number in brackets, such as [2], and by '.' and \
                    the name of a member of an aggregate, with indices of its \
                    own";

impl Facet {
    /// Makes the facets of a simple type, its patterns not yet compiled.
    ///
    /// # Arguments
    ///
    /// * `name` - The simple type's name.
    /// * `alts` - The kinds of value it allows.
    ///
    /// # Returns
    ///
    /// The facets.
    pub const fn new(name: &'static str, alts: &'static [Alt]) -> Self {
        Self {
            name,
            alts,
            compiled: OnceLock::new(),
        }
    }

    /// Says whether the facets are those of a reference by name, which
    /// XTCE 1.1's schema doesn't restrict.
    ///
    /// # Returns
    ///
    /// Whether they are.
    pub fn is_reference(&self) -> bool {
        REFERENCES.contains(&self.name)
    }

    /// Says in plain words what a value of the type is: what the schema's
    /// facets allow, in this crate's own words.
    ///
    /// # Returns
    ///
    /// The words, or `None` for a type this crate has none for, which a
    /// test refuses.
    pub fn rule(&self) -> Option<String> {
        Some(match self.name {
            "NameType" | "NameReferenceNoPathType" => {
                format!("a name: {NAME}")
            }
            "ExpandedNameReferenceNoPathType" => {
                format!("a name, {PART}; a name is {NAME}")
            }
            "NameReferenceWithPathType" => {
                format!("a name, {PATH}; a name is {NAME}")
            }
            "ExpandedNameReferenceWithPathType" => {
                format!("a name, {PATH}, and {PART}; a name is {NAME}")
            }
            "NonNegativeLongType" => "a whole number, 0 or more".to_string(),
            "PositiveLongType" => "a whole number, 1 or more".to_string(),
            "PercentCompleteFixedValueType" => {
                "a percentage: a number from 0 to 100".to_string()
            }
            "FixedIntegerValueType" => "a whole number: decimal digits \
                 with an optional sign, or hexadecimal digits after 0x, \
                 octal digits after 0o or binary digits after 0b"
                .to_string(),
            "BinaryType" => "binary digits after 0b".to_string(),
            "HexadecimalType" => "hexadecimal digits after 0x".to_string(),
            "OctalType" => "octal digits after 0o".to_string(),
            "ByteOrderArbitraryType" => "the place of each byte, counting \
                 from 0 and at most 15, as a decimal number with no leading \
                 zero, separated by commas alone, such as 0,1,2,3"
                .to_string(),
            "ByteOrderType" => "mostSignificantByteFirst, \
                 leastSignificantByteFirst, or the place of each byte, \
                 counting from 0 and at most 15, as a decimal number with no \
                 leading zero, separated by commas alone, such as 0,1,2,3"
                .to_string(),
            _ => return None,
        })
    }

    /// Gives each kind's pattern compiled, compiling them the first time.
    ///
    /// # Returns
    ///
    /// The automata, `None` where a kind has no pattern.
    ///
    /// # Errors
    ///
    /// Says which pattern couldn't be compiled, which would be a fault of
    /// this crate's, since the schema's patterns are fixed.
    fn automata(&self) -> Result<&Compiled, String> {
        let compile = |p: &str| {
            crate::regex::compile_pattern(p).map_err(|e| {
                format!(
                    "the pattern for {}, {}, can't be compiled: {e}",
                    self.name,
                    repr(p)
                )
            })
        };
        let compiled = self.compiled.get_or_init(|| {
            let alts = self
                .alts
                .iter()
                .map(|a| a.pattern.map(compile).transpose())
                .collect::<Result<Vec<_>, String>>()?;
            let undecided = UNDECIDED
                .iter()
                .find(|(n, _)| *n == self.name)
                .map(|(_, p)| compile(p))
                .transpose()?;
            Ok(Compiled { alts, undecided })
        });
        compiled.as_ref().map_err(String::clone)
    }

    /// Checks a value, as written in the document with its references
    /// replaced, against the facets.
    ///
    /// # Arguments
    ///
    /// * `value` - The value.
    ///
    /// # Errors
    ///
    /// Says what is wrong with the value and what the type allows, if
    /// the facets don't allow it.
    pub fn check(&self, value: &str) -> Result<(), String> {
        let compiled = self.automata()?;
        let mut first_failure = None;
        for (alt, dfa) in self.alts.iter().zip(&compiled.alts) {
            let v = whitespace(alt.space, value);
            let fit = match dfa {
                Some(d) => walk(d, v.as_bytes()),
                None => Fit::Whole,
            };
            if fit == Fit::Whole && in_bounds(alt, &v) {
                return Ok(());
            }
            first_failure.get_or_insert(fit);
        }
        if let (Some(d), Some(alt)) = (&compiled.undecided, self.alts.first()) {
            if walk(d, whitespace(alt.space, value).as_bytes()) == Fit::Whole {
                return Ok(());
            }
        }
        let rule = self.rule().unwrap_or_else(|| self.name.to_string());
        let mut m = format!(
            "{} is not {rule}, as XTCE 1.3's schema requires of a value of \
             its type {}",
            repr(value),
            self.name
        );
        // Where it goes wrong helps only where there is one pattern.
        if self.alts.len() == 1 {
            match first_failure {
                Some(Fit::StopsAt(i)) => {
                    let c = value_char_at(value, self.alts[0].space, i);
                    m.push_str(&format!(
                        ": its character {} is not allowed where it is",
                        repr(&c.to_string())
                    ));
                }
                Some(Fit::Short) => m.push_str(": it ends too soon"),
                _ => {}
            }
        }
        if self.is_reference() && value.contains(':') {
            m.push_str(
                ". A reference in XTCE 1.3 names an item by its name, never \
                 through an alias, whose namespace ':' would separate",
            );
        }
        m.push_str("; correct the value");
        Err(m)
    }
}

/// How far a value's bytes take an automaton.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fit {
    /// It accepts the whole value.
    Whole,
    /// It takes every byte, but the value would need more.
    Short,
    /// It has no way on at this byte.
    StopsAt(usize),
}

/// Runs an automaton over a value's bytes, as the runtime's
/// [`crate::packet::dfa_accepts`] does, saying where it stops.
///
/// # Arguments
///
/// * `d`    - The automaton.
/// * `data` - The bytes.
///
/// # Returns
///
/// How far it got.
fn walk(d: &Dfa, data: &[u8]) -> Fit {
    let mut q = 0usize;
    for (i, &b) in data.iter().enumerate() {
        let (Some(&a), Some(&z)) = (d.starts.get(q), d.starts.get(q + 1))
        else {
            return Fit::StopsAt(i);
        };
        let next = d
            .trans
            .get(a as usize..z as usize)
            .unwrap_or_default()
            .iter()
            .find(|&&(lo, hi, _)| lo <= b && b <= hi);
        match next {
            Some(&(_, _, n)) => q = n as usize,
            None => return Fit::StopsAt(i),
        }
    }
    if d.accept.get(q).copied().unwrap_or(false) {
        Fit::Whole
    } else {
        Fit::Short
    }
}

/// Gives the character of a value at a byte of its white space handled.
///
/// # Arguments
///
/// * `value` - The value, as written.
/// * `space` - What was done to its white space.
/// * `at`    - The byte, in the value so handled.
///
/// # Returns
///
/// The character.
fn value_char_at(value: &str, space: Space, at: usize) -> char {
    let v = whitespace(space, value);
    let start = (0..=at).rev().find(|&i| v.is_char_boundary(i)).unwrap_or(0);
    v[start..].chars().next().unwrap_or(' ')
}

/// Handles a value's white space as XML Schema does before a facet is
/// checked.
///
/// # Arguments
///
/// * `space` - What to do.
/// * `value` - The value.
///
/// # Returns
///
/// The value so handled.
fn whitespace(space: Space, value: &str) -> String {
    let replaced: String = value
        .chars()
        .map(|c| {
            if matches!(c, '\t' | '\n' | '\r') {
                ' '
            } else {
                c
            }
        })
        .collect();
    match space {
        Space::Preserve => value.to_string(),
        Space::Replace => replaced,
        Space::Collapse => replaced
            .split(' ')
            .filter(|w| !w.is_empty())
            .collect::<Vec<_>>()
            .join(" "),
    }
}

/// Says whether a value is within a kind's bounds. A value that isn't a
/// number is left for the reader of its type to refuse, saying so.
///
/// # Arguments
///
/// * `alt` - The kind.
/// * `v`   - The value, its white space handled.
///
/// # Returns
///
/// Whether it is within them, or isn't a number.
fn in_bounds(alt: &Alt, v: &str) -> bool {
    if alt.min.is_none() && alt.max.is_none() {
        return true;
    }
    match alt.number {
        Number::Whole => {
            let whole =
                |s: &str| s.strip_prefix('+').unwrap_or(s).parse::<i128>();
            let Ok(x) = whole(v) else {
                return true;
            };
            let above = alt.min.is_none_or(|m| whole(m).is_ok_and(|m| x >= m));
            let below = alt.max.is_none_or(|m| whole(m).is_ok_and(|m| x <= m));
            above && below
        }
        Number::Double => {
            let double = |s: &str| <f64 as Value>::parse_xml(s).ok();
            let Some(x) = double(v) else {
                return true;
            };
            // NaN is neither above nor below a bound, so it is outside.
            let above =
                alt.min.is_none_or(|m| double(m).is_some_and(|m| x >= m));
            let below =
                alt.max.is_none_or(|m| double(m).is_some_and(|m| x <= m));
            above && below
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::generated::facets;

    #[test]
    fn every_pattern_compiles_and_every_type_has_a_rule() {
        for f in facets::ALL {
            assert!(f.automata().is_ok(), "{}: {:?}", f.name, f.automata());
            assert!(f.rule().is_some(), "{} has no rule", f.name);
        }
    }

    #[test]
    fn every_reference_type_is_known_as_one() {
        for f in facets::ALL {
            assert_eq!(
                f.name.contains("NameReference"),
                f.is_reference(),
                "{}",
                f.name
            );
        }
    }

    #[test]
    fn references_refuse_what_the_schema_refuses() {
        let with_path = &facets::NAME_REFERENCE_WITH_PATH_TYPE;
        for ok in ["T", "/Sat/T", "../T", "./T", "Sub/T", "a-b_c\\d"] {
            assert_eq!(with_path.check(ok), Ok(()), "{ok}");
        }
        for bad in ["ops:T", " T", "T ", "T.x", "T[1]", "", "a/", "a\tb"] {
            assert!(with_path.check(bad).is_err(), "{bad:?}");
        }
        let expanded = &facets::EXPANDED_NAME_REFERENCE_WITH_PATH_TYPE;
        // As the pattern is written, and as UNDECIDED allows while the
        // reading of the pattern is open.
        for ok in ["T", "TT[2]", "/Sat/T[2]", "T.m", "T[1][2].m[3]"] {
            assert_eq!(expanded.check(ok), Ok(()), "{ok}");
        }
        for bad in ["ops:T", "T[x]", "T.", "T[1]:m"] {
            assert!(expanded.check(bad).is_err(), "{bad:?}");
        }
        let no_path = &facets::EXPANDED_NAME_REFERENCE_NO_PATH_TYPE;
        assert_eq!(no_path.check("A[1].b"), Ok(()));
        assert!(no_path.check("S/A").is_err());
        assert!(no_path.check("ns:A").is_err());
    }

    #[test]
    fn a_refusal_says_where_and_why() {
        let got = facets::NAME_REFERENCE_WITH_PATH_TYPE.check("ops:T");
        let got = got.unwrap_err();
        assert!(
            got.starts_with("'ops:T' is not a name, optionally"),
            "{got}"
        );
        assert!(got.contains("its type NameReferenceWithPathType"), "{got}");
        assert!(got.contains("its character ':' is not allowed"), "{got}");
        assert!(got.contains("never through an alias"), "{got}");
        assert!(got.ends_with("; correct the value"), "{got}");
    }

    #[test]
    fn bounds_and_unions_are_checked() {
        let pos = &facets::POSITIVE_LONG_TYPE;
        assert_eq!(pos.check("1"), Ok(()));
        assert_eq!(pos.check("9223372036854775807"), Ok(()));
        assert!(pos.check("0").is_err());
        assert!(pos.check("-3").is_err());
        let nonneg = &facets::NON_NEGATIVE_LONG_TYPE;
        assert_eq!(nonneg.check("0"), Ok(()));
        assert!(nonneg.check("-1").is_err());
        let pct = &facets::PERCENT_COMPLETE_FIXED_VALUE_TYPE;
        assert_eq!(pct.check("0"), Ok(()));
        assert_eq!(pct.check("100.0"), Ok(()));
        assert!(pct.check("100.5").is_err());
        assert!(pct.check("NaN").is_err());
        let order = &facets::BYTE_ORDER_TYPE;
        for ok in ["mostSignificantByteFirst", "0,1,2,3", "15,0"] {
            assert_eq!(order.check(ok), Ok(()), "{ok}");
        }
        for bad in ["16", "01,0", "0, 1", "big"] {
            assert!(order.check(bad).is_err(), "{bad}");
        }
        let fixed = &facets::FIXED_INTEGER_VALUE_TYPE;
        for ok in ["0", "-12", " 7 ", "0x1F", "0o17", "0b101"] {
            assert_eq!(fixed.check(ok), Ok(()), "{ok:?}");
        }
        for bad in ["0x", "0xG", "1.5", " 0x1F"] {
            assert!(fixed.check(bad).is_err(), "{bad:?}");
        }
    }
}
