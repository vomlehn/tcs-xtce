//! Checks that the missions whose generated code the tests compare across
//! languages (tests/mission's demo, and demo-assigned with
//! included-assignment:fixed, overlap:runtime-error, negative-size:yamcs,
//! size-range:characters, restriction-pattern:whole,
//! signed-one-bit:arithmetic, bcd-size:nibbles, wide-calibration:double,
//! float-size:green-book, number-text:xsd, lsb-partial:groups,
//! little-endian:spp, time-scale-order:after-transform, size-value:whole,
//! size-absent:runtime-error, check-field:raw, indirect-boolean:string,
//! absent-compare:false, compare-whole:json-equal, order-kinds:natural,
//! check-criteria:computed, inherited-size:shared,
//! repeated-check:each-copy, foreign-command-container:own-arguments,
//! command-base-other:named and segmented-check:first-segment, and the
//! departures aggregate-array:yamcs and member-reference:yamcs, as the
//! Makefile generates it) hold every kind of codec item the generators
//! write, and each way the generators handle one: so that a change to how
//! the generators walk the items can't go unseen because no generated test
//! mission has the item it breaks.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

use std::collections::BTreeSet;
use std::fs;

use tcsxtce_parse::model::{Item, Mission, Node, Records};
use xtce::{compile_with, Options};

/// Notes what an item list holds, and what the items in it hold.
///
/// # Arguments
///
/// * `items`  - The items.
/// * `n`      - The packet they are of.
/// * `nested` - Whether they are inside a condition.
/// * `recs`   - The records of the model.
/// * `seen`   - Gets the name of each kind and way seen.
fn note(
    items: &[Item],
    n: &Node,
    nested: bool,
    recs: &Records,
    seen: &mut BTreeSet<&'static str>,
) {
    for it in items {
        let kind = match it {
            Item::Seek(s) => {
                seen.insert(match (s.from_start, s.ahead) {
                    (None, false) => "seek: skip",
                    (None, true) => "seek: ahead of here",
                    (Some(_), false) => "seek: to a mark",
                    (Some(_), true) => "seek: ahead of a mark",
                });
                "Seek"
            }
            Item::Mark(_) => "Mark",
            Item::Value(v) => {
                let lc = v.local.get(recs);
                if v.assembled != 0 {
                    seen.insert(if nested {
                        "value: assembled in a condition"
                    } else {
                        "value: assembled from segments"
                    });
                }
                if lc.checksum {
                    seen.insert("value: a checksum");
                }
                if n.fixed.contains_key(&v.local) {
                    seen.insert("value: fixed by its packet");
                }
                if lc.optional && !n.fixed.contains_key(&v.local) {
                    seen.insert("value: optional");
                }
                seen.insert(if nested {
                    "value: in a condition"
                } else {
                    "value: unconditional"
                });
                "Value"
            }
            Item::Segment(s) => {
                let s = s.get(recs);
                seen.insert(if s.first {
                    "segment: first"
                } else {
                    "segment: later"
                });
                if n.derived.contains_key(&s.local) {
                    seen.insert("segment: of a derived value");
                }
                "Segment"
            }
            Item::Fixed(_) => "Fixed",
            Item::Pad(_) => "Pad",
            Item::Cond(c) => {
                if nested {
                    seen.insert("condition: nested");
                }
                note(&c.items, n, true, recs, seen);
                "Cond"
            }
            Item::Require(_) => "Require",
            Item::Fill(_) => "Fill",
            Item::Verify(_) => "Verify",
            Item::Transform(t) => {
                let t = t.get(recs);
                if !t.patches.is_empty() {
                    seen.insert("transform: with checks");
                }
                if t.keeps {
                    seen.insert("transform: kept for later checks");
                }
                note(&t.items, n, nested, recs, seen);
                "Transform"
            }
            Item::TailSeek(_) => "TailSeek",
            Item::TailPad(_) => "TailPad",
            Item::EndSeek(_) | Item::NextSeek(_) => {
                panic!("an item that only compiling has")
            }
        };
        seen.insert(kind);
    }
}

/// Notes what every packet of a mission holds, and what its checks are
/// of.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `seen` - Gets the name of each kind and way seen.
fn note_mission(m: &Mission, seen: &mut BTreeSet<&'static str>) {
    for n in &m.nodes {
        let n = n.get(&m.recs);
        note(&n.items, n, false, &m.recs, seen);
        for c in &n.checks {
            if c.get(&m.recs).local.get(&m.recs).optional {
                seen.insert("check: of a field that may be absent");
            }
        }
    }
}

/// Every kind of item the generators write, and each way they handle one.
const WANTED: &[&str] = &[
    "Cond",
    "Fill",
    "Fixed",
    "Mark",
    "Pad",
    "Require",
    "Seek",
    "Segment",
    "TailPad",
    "TailSeek",
    "Transform",
    "Value",
    "Verify",
    "check: of a field that may be absent",
    "condition: nested",
    "seek: ahead of a mark",
    "seek: ahead of here",
    "seek: skip",
    "seek: to a mark",
    "segment: first",
    "segment: later",
    "segment: of a derived value",
    "transform: kept for later checks",
    "transform: with checks",
    "value: a checksum",
    "value: assembled from segments",
    "value: assembled in a condition",
    "value: fixed by its packet",
    "value: in a condition",
    "value: optional",
    "value: unconditional",
];

#[test]
fn the_generated_test_missions_hold_every_kind_of_item() {
    let top = support::top();
    let read = |f: &str| fs::read_to_string(top.join(f)).unwrap();
    let mut seen = BTreeSet::new();
    let demo = read("tests/mission/demo.xtce");
    note_mission(&compile_with(&[&demo], &Options::default()), &mut seen);
    let assigned = read("tests/mission/demo-assigned.xtce");
    let fixed = Options {
        resolve: vec![
            "included-assignment:fixed",
            "overlap:runtime-error",
            "negative-size:yamcs",
            "size-range:characters",
            "restriction-pattern:whole",
            "signed-one-bit:arithmetic",
            "bcd-size:nibbles",
            "wide-calibration:double",
            "float-size:green-book",
            "number-text:xsd",
            "lsb-partial:groups",
            "little-endian:spp",
            "time-scale-order:after-transform",
            "size-value:whole",
            "size-absent:runtime-error",
            "check-field:raw",
            "indirect-boolean:string",
            "absent-compare:false",
            "compare-whole:json-equal",
            "order-kinds:natural",
            "check-criteria:computed",
            "inherited-size:shared",
            "repeated-check:each-copy",
            "foreign-command-container:own-arguments",
            "command-base-other:named",
            "segmented-check:first-segment",
        ],
        matching: vec!["aggregate-array:yamcs", "member-reference:yamcs"],
        ..Options::default()
    };
    note_mission(&compile_with(&[&assigned], &fixed), &mut seen);
    let missing: Vec<&&str> =
        WANTED.iter().filter(|w| !seen.contains(**w)).collect();
    assert!(
        missing.is_empty(),
        "no generated test mission has {missing:?}"
    );
}
