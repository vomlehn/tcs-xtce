//! Tests of the model's canonical text: how it writes values, records
//! shared and not, loops, and every mission the tests and examples
//! compile, whole and by stages. Ported from the Python parser's
//! `python/tests/compiler/test_dump.py`.

mod demo;

use std::path::PathBuf;
use std::sync::{Arc, Weak};

use tcsxtce_parse::compile::{compile_documents, Compiler};
use tcsxtce_parse::dump::{dump, Cx, Elem, ToTree, Tree};
use tcsxtce_parse::model::Records;
use tcsxtce_parse::resolve::Resolutions;
use tcsxtce_parse::{
    dump_commands, dump_containers, dump_mission, dump_types, Document,
};

/// Any value the tests write, as the Python test's objects are.
enum V {
    /// A scalar, as the text has it.
    Scalar(Tree),
    /// A list.
    List(Vec<V>),
    /// A record shared between others.
    Leaf(Arc<Leaf>),
    /// A value record.
    Branch(Arc<Branch>),
    /// A value record from inside itself.
    BranchBack(Weak<Branch>),
    /// A record that compares by identity.
    Knot(Arc<Knot>),
    /// A record that compares by identity, from inside itself.
    KnotBack(Weak<Knot>),
    /// An element of a document.
    Elem(Elem<()>),
}

/// A record for the tests to share between others.
struct Leaf {
    /// A number, to tell leaves apart.
    n: i64,
}

/// A record holding the values the tests write.
struct Branch {
    /// Any value.
    left: V,
    /// Any value.
    right: V,
    /// A dictionary, empty unless a test fills it.
    more: Vec<(V, V)>,
}

/// A record that compares by identity, which may hold itself.
struct Knot {
    /// Any value.
    next: V,
}

/// Turns a value record into a tree.
///
/// # Arguments
///
/// * `b`  - The record.
/// * `cx` - What the turning keeps track of.
///
/// # Returns
///
/// Its tree.
fn branch_tree(b: &Branch, cx: &mut Cx<'_>) -> Tree {
    let addr = b as *const Branch as usize;
    cx.record(addr, "Branch", |cx| {
        vec![
            ("left", b.left.tree(cx)),
            ("right", b.right.tree(cx)),
            ("more", dict_tree(&b.more, cx)),
        ]
    })
}

/// Turns a record that compares by identity into a tree.
///
/// # Arguments
///
/// * `k`  - The record.
/// * `cx` - What the turning keeps track of.
///
/// # Returns
///
/// Its tree.
fn knot_tree(k: &Knot, cx: &mut Cx<'_>) -> Tree {
    let addr = k as *const Knot as usize;
    cx.shared(addr, "Knot", |cx| vec![("next", k.next.tree(cx))])
}

/// Turns a dictionary into a tree.
///
/// # Arguments
///
/// * `d`  - Its entries.
/// * `cx` - What the turning keeps track of.
///
/// # Returns
///
/// Its tree.
fn dict_tree(d: &[(V, V)], cx: &mut Cx<'_>) -> Tree {
    Tree::Dict(d.iter().map(|(k, v)| (k.tree(cx), v.tree(cx))).collect())
}

impl ToTree for V {
    fn tree(&self, cx: &mut Cx<'_>) -> Tree {
        match self {
            V::Scalar(t) => t.clone(),
            V::List(items) => {
                Tree::List(items.iter().map(|v| v.tree(cx)).collect())
            }
            V::Leaf(l) => {
                let addr = Arc::as_ptr(l) as usize;
                cx.shared(addr, "Leaf", |cx| vec![("n", l.n.tree(cx))])
            }
            V::Branch(b) => branch_tree(b, cx),
            V::BranchBack(b) => {
                branch_tree(&b.upgrade().expect("a live branch"), cx)
            }
            V::Knot(k) => knot_tree(k, cx),
            V::KnotBack(k) => knot_tree(&k.upgrade().expect("a live knot"), cx),
            V::Elem(e) => e.tree(cx),
        }
    }
}

/// Makes a branch.
///
/// # Arguments
///
/// * `left`  - Its left.
/// * `right` - Its right.
/// * `more`  - Its dictionary.
///
/// # Returns
///
/// It, as a value.
fn branch(left: V, right: V, more: Vec<(V, V)>) -> V {
    V::Branch(Arc::new(Branch { left, right, more }))
}

/// Makes a scalar.
///
/// # Arguments
///
/// * `t` - The scalar.
///
/// # Returns
///
/// It, as a value.
fn s(t: Tree) -> V {
    V::Scalar(t)
}

/// Makes an integer.
///
/// # Arguments
///
/// * `i` - The integer, in decimal.
///
/// # Returns
///
/// It, as a value.
fn int(i: &str) -> V {
    s(Tree::Int(i.into()))
}

/// Writes any value as the dump does.
///
/// # Arguments
///
/// * `v` - The value.
///
/// # Returns
///
/// Its canonical text, a line to an element, without the last newline.
fn text(v: &V) -> String {
    let out = dump(v, &Records::EMPTY);
    out.strip_suffix('\n').expect("a last newline").to_owned()
}

#[test]
fn numbers_and_constants() {
    let v = V::List(vec![
        s(Tree::None),
        s(Tree::Bool(true)),
        s(Tree::Bool(false)),
        int("0"),
        int("-12"),
        int("1180591620717411303424"),
    ]);
    assert_eq!(
        text(&v),
        "[\n  none\n  true\n  false\n  0\n  -12\n  1180591620717411303424\n]"
    );
    let v = V::List(
        [1.0, 1e16, 1e-5, f64::INFINITY, f64::NAN]
            .into_iter()
            .map(|x| s(Tree::Float(x)))
            .collect(),
    );
    assert_eq!(text(&v), "[\n  1.0\n  1e+16\n  1e-05\n  inf\n  nan\n]");
}

#[test]
fn empty_containers() {
    assert_eq!(
        text(&branch(V::List(vec![]), V::List(vec![]), vec![])),
        "Branch {\n  left: []\n  right: []\n  more: {}\n}"
    );
}

#[test]
fn fields_in_declared_order() {
    assert_eq!(
        text(&branch(int("1"), s(Tree::Str("x".into())), vec![])),
        "Branch {\n  left: 1\n  right: \"x\"\n  more: {}\n}"
    );
}

#[test]
fn shared_records_are_numbered() {
    let a = Arc::new(Leaf { n: 1 });
    let b = Arc::new(Leaf { n: 2 });
    let v = branch(
        V::List(vec![V::Leaf(a.clone()), V::Leaf(b.clone())]),
        V::Leaf(a.clone()),
        vec![(V::Leaf(a), V::Leaf(b))],
    );
    assert_eq!(
        text(&v),
        [
            "Branch {",
            "  left: [",
            "    Leaf #1 {",
            "      n: 1",
            "    }",
            "    Leaf #2 {",
            "      n: 2",
            "    }",
            "  ]",
            "  right: Leaf #1",
            "  more: {",
            "    Leaf #1 => Leaf #2",
            "  }",
            "}",
        ]
        .join("\n")
    );
}

#[test]
fn shared_values_are_written_in_full() {
    let v = Arc::new(Branch {
        left: int("1"),
        right: int("2"),
        more: vec![],
    });
    let one = [
        "  Branch {",
        "    left: 1",
        "    right: 2",
        "    more: {}",
        "  }",
    ];
    let want = ["["]
        .iter()
        .chain(one.iter())
        .chain(one.iter())
        .chain(["]"].iter())
        .copied()
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(
        text(&V::List(vec![V::Branch(v.clone()), V::Branch(v)])),
        want
    );
}

#[test]
fn loops_end_at_a_number() {
    let k = Arc::new_cyclic(|w: &Weak<Knot>| Knot {
        next: branch(V::KnotBack(w.clone()), s(Tree::None), vec![]),
    });
    assert_eq!(
        text(&V::Knot(k)),
        [
            "Knot #1 {",
            "  next: Branch {",
            "    left: Knot #1",
            "    right: none",
            "    more: {}",
            "  }",
            "}",
        ]
        .join("\n")
    );
}

#[test]
fn a_value_inside_itself_points_above() {
    let b = Arc::new_cyclic(|w: &Weak<Branch>| Branch {
        left: V::List(vec![V::BranchBack(w.clone())]),
        right: s(Tree::None),
        more: vec![],
    });
    assert_eq!(
        text(&V::Branch(b)),
        "Branch {\n  left: [\n    Branch ^\n  ]\n  right: none\n  more: {}\n}"
    );
}

#[test]
fn document_elements_are_named() {
    let e = V::Elem(Elem {
        value: (),
        class: "ParameterInstanceRefType",
    });
    assert_eq!(
        text(&branch(e, s(Tree::None), vec![])),
        "Branch {\n  left: xtce ParameterInstanceRefType\n  right: none\n  \
         more: {}\n}"
    );
}

/// Every mission the tests and examples compile, each a list of its
/// documents, relative to the top of the repository, in the order they
/// are given to the parser, with the `--resolve-open` readings it is
/// read with; `None` for the demo mission's, from its file.
const MISSIONS: &[(&[&str], Option<&str>)] = &[
    (&["tests/mission/demo.xtce"], None),
    (
        &["examples/enum-labels/modes.xtce"],
        Some("unlisted-enum:runtime-error,non-abstract-base:derived"),
    ),
    (
        &["examples/housekeeping/housekeeping.xtce"],
        Some(
            "calibrated-rounding:half-up,boolean-value:boolean,\
             unlisted-enum:runtime-error,float-type-size:encoding-size",
        ),
    ),
    (
        &["examples/simple-string/simple_string.xtce"],
        Some("string-size-includes:counted-in"),
    ),
    (
        &[
            "examples/split-mission/pus.xtce",
            "examples/split-mission/dt.xtce",
            "examples/split-mission/rover.xtce",
        ],
        Some(
            "unlisted-enum:runtime-error,valid-range:runtime-error,\
             boolean-value:boolean,absolute-path:root-named",
        ),
    ),
    (
        &["examples/to-from/to_from.xtce"],
        Some("size-tag-unit:bytes,string-size-includes:counted-in"),
    ),
    (
        &["examples/variable-array/variable_array.xtce"],
        Some(
            "repeat-count:count-all,valid-range:runtime-error,\
             repeat-encode:each-copy,size-tag-unit:bytes,\
             string-size-includes:counted-in",
        ),
    ),
];

/// Reads a mission's documents.
///
/// # Arguments
///
/// * `names` - Its documents, relative to the top of the repository.
///
/// # Returns
///
/// The documents.
///
/// # Panics
///
/// If one can't be read.
fn documents(names: &[&str]) -> Vec<Document> {
    let top = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    names
        .iter()
        .map(|n| {
            let bytes = std::fs::read(top.join(n))
                .unwrap_or_else(|e| panic!("{n}: {e}"));
            Document::from_bytes(&bytes).unwrap_or_else(|e| panic!("{n}: {e}"))
        })
        .collect()
}

/// Compiles a mission and writes its model.
///
/// # Arguments
///
/// * `names`    - Its documents, relative to the top of the repository.
/// * `readings` - Its `--resolve-open` readings; `None` for the demo
///                mission's.
///
/// # Returns
///
/// The model's canonical text.
///
/// # Panics
///
/// If a document can't be read or the mission doesn't compile.
fn model_text(names: &[&str], readings: Option<&str>) -> String {
    let docs = documents(names);
    let roots = docs.iter().map(|d| &d.root).collect();
    let r = readings
        .map_or_else(demo::resolutions, |r| Resolutions::parse([r]).unwrap());
    let m = compile_documents(roots, false, r)
        .unwrap_or_else(|e| panic!("{names:?}: {}: {e}", e.class()));
    dump(&m, &m.recs)
}

#[test]
fn every_mission_dumps() {
    for &(names, readings) in MISSIONS {
        let out = model_text(names, readings);
        assert!(out.starts_with("Mission {\n"), "{names:?}: {:.40}", out);
        assert!(out.ends_with("}\n"), "{names:?}");
    }
}

#[test]
fn every_mission_dumps_its_stages() {
    type Stage = fn(&mut Compiler<'_>) -> String;
    let stages: [(&str, Stage, &[&str]); 5] = [
        ("types", dump_types, &["Types {\n"]),
        ("containers", dump_containers, &["Containers {\n"]),
        ("commands", dump_commands, &["Commands {\n"]),
        (
            "mission skipping",
            |c| dump_mission(c, true),
            &["Mission {\n"],
        ),
        (
            "mission",
            |c| dump_mission(c, false),
            &["Mission {\n", "Failed {\n"],
        ),
    ];
    for (names, _) in MISSIONS {
        let docs = documents(names);
        for (stage, f, starts) in stages {
            let roots = docs.iter().map(|d| &d.root).collect();
            let mut c = Compiler::new(roots, false)
                .unwrap_or_else(|e| panic!("{names:?}: {e}"));
            let out = f(&mut c);
            assert!(
                starts.iter().any(|s| out.starts_with(s)),
                "{names:?} {stage}: {:.40}",
                out
            );
        }
    }
}

#[test]
fn the_text_does_not_depend_on_hashing() {
    // Each hash map has its own random keys, so a map the parser walked
    // would show here as a different order from one compilation to the
    // next, as a Python set does from one process to the next.
    for &(names, r) in MISSIONS {
        assert_eq!(model_text(names, r), model_text(names, r), "{names:?}");
    }
}
