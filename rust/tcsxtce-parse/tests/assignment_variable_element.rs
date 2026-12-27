//! Tests `--resolve-open assignment-variable-element` (undefined 175): an
//! ArgumentAssignment to an element of an array argument whose size is
//! known only when the command is sent. No XTCE document says what
//! sending the command does when the array has no such element. `reject`,
//! the default, refuses the assignment; `refuse-if-short` accepts it and,
//! when the command is sent, refuses an array too short to hold the
//! element, naming the argument, the element's place and the array's
//! size; an array long enough has its element checked against the value
//! assigned. rust/tests/assignment_points.rs tests the generated Rust, C
//! and Python.

mod assign;
mod xtce;

use assign::{assign, derived, TYPES};
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{Datum, Mission};
use xtce::{assert_rejected, assert_unsupported, runtime};

/// The reading that accepts the assignments.
const SHORT: &str = "assignment-variable-element:refuse-if-short";

/// The entries of D's container that place `count`, then `x`, an array V
/// whose size `count` gives.
const ENTRIES: &str = r#"<ArgumentRefEntry argumentRef="count"/>
    <ArgumentRefEntry argumentRef="x"/>"#;

/// Makes a document of D assigning `x[1]` 7, where `x` is a V, its count
/// left to the program.
///
/// # Returns
///
/// The XTCE document.
fn element_one() -> String {
    derived("V", &assign("x[1]", "7"), ENTRIES).replace(
        r#"<ArgumentAssignment argumentName="count" argumentValue="2"/>"#,
        "",
    )
}

/// Packs D with the elements of `x` the program gives.
///
/// # Arguments
///
/// * `m`  - The mission, read under refuse-if-short.
/// * `xs` - The elements of `x`.
///
/// # Returns
///
/// The packet.
///
/// # Errors
///
/// What packing says, where D can't be packed.
fn pack_with(m: &Mission, xs: &[i128]) -> Result<Vec<u8>, String> {
    let c = m.meta_command(m.top(), "/Sat/D").unwrap();
    let mut store = m.store();
    for (i, &v) in xs.iter().enumerate() {
        let slot = m.argument(c, &format!("x[{i}]")).unwrap();
        store.set(slot, Datum::Int(v)).unwrap();
    }
    let mut out = Buffer::with_capacity(32);
    m.pack(c, &store, &mut out)
        .map(|b| b.to_vec())
        .map_err(|e| m.describe(&e))
}

#[test]
fn an_element_of_an_array_sized_when_sent_is_rejected() {
    assert_rejected(&element_one(), "assignment-variable-element:reject");
}

#[test]
fn the_refusal_names_the_point_and_the_other_reading() {
    assert_unsupported(&element_one(), "undefined 175");
    assert_unsupported(&element_one(), "refuse-if-short");
}

#[test]
fn refuse_if_short_sends_an_array_holding_the_element() {
    let m = runtime(&element_one(), SHORT);
    assert_eq!(pack_with(&m, &[9, 7]), Ok(vec![10, 0x5a, 2, 9, 7]));
    assert_eq!(pack_with(&m, &[9, 7, 3]), Ok(vec![10, 0x5a, 3, 9, 7, 3]));
}

#[test]
fn refuse_if_short_refuses_an_array_too_short() {
    let m = runtime(&element_one(), SHORT);
    for xs in [&[][..], &[9][..]] {
        let got = pack_with(&m, xs).unwrap_err();
        for want in [
            &format!("x has {} element(s)", xs.len()),
            "its element at place 1",
            "undefined 175",
        ] {
            assert!(got.contains(want), "{got:?} does not say {want:?}");
        }
    }
}

#[test]
fn refuse_if_short_checks_the_element_assigned() {
    let m = runtime(&element_one(), SHORT);
    let got = pack_with(&m, &[9, 8]).unwrap_err();
    assert!(got.contains("x[1] = 7"), "{got}");
    // Decoding checks it too.
    let c = m.meta_command(m.top(), "/Sat/D").unwrap();
    let mut scratch = m.scratch();
    assert!(m.unpack(c, &[10, 0x5a, 2, 9, 7], &mut scratch).is_ok());
    assert!(m.unpack(c, &[10, 0x5a, 2, 9, 8], &mut scratch).is_err());
}

#[test]
fn an_element_of_such_an_array_in_an_aggregate_is_not_yet_supported() {
    // x's member a is a V: its element 1, x.a[1], is reached through a
    // member, which isn't yet supported under either reading.
    let types = TYPES.replace(
        "</ArgumentTypeSet>",
        r#"<AggregateArgumentType name="AV"><MemberList>
          <Member name="a" typeRef="V"/></MemberList>
          </AggregateArgumentType></ArgumentTypeSet>"#,
    );
    let doc = derived("AV", &assign("x.a[1]", "7"), ENTRIES)
        .replace(TYPES, &types)
        .replace(
            r#"<ArgumentAssignment argumentName="count" argumentValue="2"/>"#,
            "",
        );
    for reading in ["reject", "refuse-if-short"] {
        let flags: &'static str = Box::leak(
            format!(
                "aggregate-array:allow,assignment-variable-element:{reading}"
            )
            .into(),
        );
        let got = match xtce::try_compile_with(
            &[&doc],
            &xtce::Options::resolving(flags),
        ) {
            Err(e) => e.to_string(),
            Ok(_) => panic!("{reading}: compiled"),
        };
        assert!(got.contains("isn't yet supported"), "{reading}: {got}");
        assert!(!got.contains("undefined 175"), "{reading}: {got}");
    }
}
