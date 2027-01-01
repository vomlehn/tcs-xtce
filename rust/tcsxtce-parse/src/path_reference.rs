//! Checks a reference of XTCE 1.3's `ExpandedNameReferenceWithPathType`,
//! the type of every `parameterRef` and `outputParameterRef` attribute:
//! a parameter, perhaps with a path of SpaceSystems before it, and
//! perhaps with indexes into an array and members of an aggregate after
//! it, such as `Bus/Power/Cells[2].volts`.
//!
//! The type's pattern and its annotation contradict each other
//! (contradictory 89): read as XML Schema reads a pattern, against the
//! whole value, the pattern allows an index or a member only after a
//! name of at least two characters, so that `ab[1]` is a reference and
//! `a[1]` isn't, though the annotation says the name is a `NameType`,
//! which may be one character. The pattern is the schema's validity
//! rule, and the annotation is documentation, which makes no reference
//! valid, so such a reference is refused as invalid; the annotation's
//! reading is kept only to say why, in the message.
//!
//! Both are written as automata made from the schema's own patterns, so
//! that what each allows is exactly what the schema says: the pattern's
//! is the type's pattern, and the annotation's is the type's path
//! followed by the pattern of `ExpandedNameReferenceNoPathType`, the
//! schema's reference to an array element or aggregate member without a
//! path, whose name may be one character.
//!
//! The automata are made the first time a reference is checked, and kept
//! for every later check, in every thread; nothing is allocated after
//! that.

use std::sync::OnceLock;

use crate::model::Dfa;

/// The pattern the XTCE 1.3 schema gives `ExpandedNameReferenceWithPathType`
/// (xtce-1.3.xsd, line 5371), as written there.
pub const WITH_PATH: &str = concat!(
    r"(/?(|\.{1,2}/|[^.\[\]:/ \t]+))*[^.\[\]:/ \t]+",
    r"([^\.\[\]:/ \t]+(\[[0-9]+\])*(\.[^\.\[\]:/ \t]+(\[[0-9]+\])*)*)*",
);

/// The path that begins [`WITH_PATH`], as the schema writes it: SpaceSystem
/// names, `.` and `..`, each followed by `/`.
const PATH: &str = r"(/?(|\.{1,2}/|[^.\[\]:/ \t]+))*";

/// The pattern the XTCE 1.3 schema gives `ExpandedNameReferenceNoPathType`
/// (xtce-1.3.xsd, line 5355), as written there: a name, then indexes
/// and members.
const NO_PATH: &str =
    r"([^\.\[\]:/ \t]+(\[[0-9]+\])*(\.[^\.\[\]:/ \t]+(\[[0-9]+\])*)*)";

/// What the readings of XTCE 1.3 make of a reference of
/// `ExpandedNameReferenceWithPathType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form<'a> {
    /// Every reading allows it.
    Valid,
    /// Only the annotation's reading allows it, and the pattern refuses it
    /// as invalid: an index or a member follows a name of one character
    /// (contradictory 89).
    ShortName {
        /// The one-character name.
        name: &'a str,
    },
    /// The schema's pattern allows it but nothing in XTCE gives it a
    /// meaning: a name follows an index directly, with no `.` before it,
    /// as in `ab[1]c`. Every reading refuses it, and no setting takes it
    /// (undefined 143).
    NameAfterIndex {
        /// Where in the reference the name begins, a byte offset.
        at: usize,
    },
    /// No reading allows it.
    Invalid,
}

/// The two readings' automata.
struct Automata {
    /// What the type's pattern allows: [`WITH_PATH`].
    strict: Dfa,
    /// What the type's annotation allows: [`PATH`] then [`NO_PATH`].
    any_name: Dfa,
}

/// Makes the two readings' automata, once.
///
/// # Returns
///
/// The automata.
///
/// # Panics
///
/// If a pattern can't be compiled, which the tests of this module rule
/// out.
fn automata() -> &'static Automata {
    static AUTOMATA: OnceLock<Automata> = OnceLock::new();
    AUTOMATA.get_or_init(|| {
        let make = |p: &str| {
            crate::regex::compile_pattern(p)
                .unwrap_or_else(|e| panic!("{p}: {e:?}"))
        };
        Automata {
            strict: make(WITH_PATH),
            any_name: make(&format!("{PATH}{NO_PATH}")),
        }
    })
}

/// Says whether an automaton accepts the whole of a string.
///
/// # Arguments
///
/// * `dfa` - The automaton.
/// * `s`   - The string.
///
/// # Returns
///
/// Whether it does.
fn accepts(dfa: &Dfa, s: &str) -> bool {
    crate::packet::dfa_accepts(
        &dfa.starts,
        &dfa.trans,
        &dfa.accept,
        s.as_bytes(),
    )
}

/// Finds where a name follows an index directly, as in the `c` of
/// `ab[1]c`.
///
/// # Arguments
///
/// * `value` - The reference.
///
/// # Returns
///
/// The byte offset of the first such name, if there is one.
fn name_after_index(value: &str) -> Option<usize> {
    let b = value.as_bytes();
    (0..b.len().saturating_sub(1)).find_map(|i| {
        let next = b[i + 1];
        (b[i] == b']' && next != b'[' && next != b'.').then_some(i + 1)
    })
}

/// Judges a reference of `ExpandedNameReferenceWithPathType` by each
/// reading.
///
/// # Arguments
///
/// * `value` - The reference, as the attribute holds it once read.
///
/// # Returns
///
/// What the readings make of it.
pub fn form(value: &str) -> Form<'_> {
    let a = automata();
    match (accepts(&a.strict, value), accepts(&a.any_name, value)) {
        (true, true) => Form::Valid,
        (false, true) => {
            let last = value.rsplit('/').next().unwrap_or(value);
            let end = last.find(['[', '.']).unwrap_or(last.len());
            Form::ShortName { name: &last[..end] }
        }
        // Only a name straight after an index separates the pattern from
        // the annotation here; should something else ever do so, it is
        // refused as no reading allows it, the safer side.
        (true, false) => match name_after_index(value) {
            Some(at) => Form::NameAfterIndex { at },
            None => Form::Invalid,
        },
        (false, false) => Form::Invalid,
    }
}

/// Words the refusal of a reference that no reading allows.
///
/// # Arguments
///
/// * `value` - The reference.
///
/// # Returns
///
/// The message, without what holds the reference or where it is.
pub fn invalid_message(value: &str) -> String {
    format!(
        "reference {} is not one XTCE 1.3 allows. A reference is a name, \
         perhaps with a path before it and indexes or members after it: \
         the path is SpaceSystem names, '.' or '..', each followed by '/', \
         with '/' first for an absolute path; an index is a whole number \
         in brackets, such as [2], and a member is '.' and the member's \
         name; a name is one or more characters, none of them '.', '[', \
         ']', ':', '/' or white space; write it in that form",
        crate::pyfmt::repr(value)
    )
}

/// Words the refusal of a name directly after an index, which every
/// reading refuses and no setting relaxes (undefined 143).
///
/// # Arguments
///
/// * `value` - The reference.
/// * `at`    - The byte offset where the name begins.
///
/// # Returns
///
/// The message, without what holds the reference or where it is.
pub fn name_after_index_message(value: &str, at: usize) -> String {
    let name: String = value[at..]
        .chars()
        .take_while(|c| !matches!(c, '[' | '.'))
        .collect();
    let fixed = format!("{}.{}", &value[..at], &value[at..]);
    format!(
        "reference {} has the name {} directly after an index. The \
         pattern of XTCE 1.3's ExpandedNameReferenceWithPathType lets a \
         name follow an index, but nothing in XTCE says what that \
         means, so it is refused, and no setting allows it (undefined \
         143); to name a member of the indexed element, put a '.' before \
         its name, as in {}",
        crate::pyfmt::repr(value),
        crate::pyfmt::repr(&name),
        crate::pyfmt::repr(&fixed)
    )
}

/// Words why a reference with an index or a member after a name of one
/// character is invalid, for the message that refuses it.
///
/// # Arguments
///
/// * `value` - The reference.
/// * `name`  - Its one-character name.
///
/// # Returns
///
/// What the reference is and why the readings differ on it.
pub fn short_name_message(value: &str, name: &str) -> String {
    format!(
        "reference {} has an index or a member after the one-character \
         name {}, which the pattern of XTCE 1.3's \
         ExpandedNameReferenceWithPathType refuses, as it allows one only \
         after a name of two or more characters; the type's annotation, \
         which allows any name there, makes no reference valid \
         (contradictory 89); give the item a name of two or more \
         characters",
        crate::pyfmt::repr(value),
        crate::pyfmt::repr(name)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_patterns_are_the_schemas() {
        let xsd = concat!(env!("CARGO_MANIFEST_DIR"), "/../../references/");
        let Ok(text) = std::fs::read_to_string(format!("{xsd}xtce-1.3.xsd"))
        else {
            // OMG's schema isn't in every checkout; the copy here is
            // then checked where it is.
            return;
        };
        let pattern_of = |name: &str| {
            let at = text
                .find(&format!("<simpleType name=\"{name}\">"))
                .unwrap_or_else(|| panic!("{name} is in the schema"));
            let rest = &text[at..];
            let open = "<pattern value=\"";
            let p = &rest[rest.find(open).unwrap() + open.len()..];
            p[..p.find('"').unwrap()].to_string()
        };
        assert_eq!(pattern_of("ExpandedNameReferenceWithPathType"), WITH_PATH);
        assert_eq!(pattern_of("ExpandedNameReferenceNoPathType"), NO_PATH);
        assert!(WITH_PATH.starts_with(PATH));
    }

    #[test]
    fn each_form_is_told_apart() {
        for v in [
            "a",
            "ab",
            "ab[1]",
            "ab.c",
            "ab[1].c[2]",
            "ab.c.d",
            "S/ab[1]",
            "/S/ab.c",
            "../ab[0]",
            "./x",
            "S//ab",
            "Bus/Power/Cells[2].v",
        ] {
            assert_eq!(form(v), Form::Valid, "{v}");
        }
        for (v, name) in [
            ("a[1]", "a"),
            ("a.b", "a"),
            ("S/a[1]", "a"),
            ("/S/a.b[2]", "a"),
            ("x/y.z", "y"),
            ("../a[0][1]", "a"),
        ] {
            assert_eq!(form(v), Form::ShortName { name }, "{v}");
        }
        for (v, at) in [
            ("ab[1]c", 5),
            ("ab[1]cd[2]", 5),
            ("ab.c[1]d", 7),
            ("S/ab[1]c", 7),
            ("ab[1][2]c", 8),
        ] {
            assert_eq!(form(v), Form::NameAfterIndex { at }, "{v}");
        }
        for v in [
            "ns:a",
            "S/ns:a[1]",
            "",
            "a[1]x",
            "a[]",
            "a[x]",
            "a.",
            "a..b",
            "ab..c",
            "ab.",
            "ab[]",
            "ab[-1]",
            "ab[1",
            "ab]",
            "[1]",
            ".b",
            "a/",
            "/",
            "a/..",
            "a b",
            "a\tb",
            "a/b[1]/c",
            "a.b/c",
            "a.../b",
            "ab[1]/c",
        ] {
            assert_eq!(form(v), Form::Invalid, "{v:?}");
        }
    }
}
