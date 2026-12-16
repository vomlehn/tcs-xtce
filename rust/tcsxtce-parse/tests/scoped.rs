//! The lookup of a reference under `--resolve-open name-scope`
//! (contradictory 29) and `path-scope` (undefined 91), which the parser,
//! its run-time lookups and the editor share: `compile::scoped`.

use tcsxtce_parse::compile::{scope_refusal, scoped, Scoped};
use tcsxtce_parse::model::Key;

/// Makes a key from its names.
///
/// # Arguments
///
/// * `names` - The names, from the root.
///
/// # Returns
///
/// The key.
fn key(names: &[&str]) -> Key {
    names.iter().map(|n| n.to_string()).collect()
}

/// Looks a reference up from `/S/In` in a mission that has `/S/d` and
/// `/S/X/t`, `/S/In/own` and `/S/In/X/u`.
///
/// # Arguments
///
/// * `r`          - The reference.
/// * `name_scope` - The reading of `name-scope`.
/// * `path_scope` - The reading of `path-scope`.
///
/// # Returns
///
/// What the lookup finds.
fn look(r: &str, name_scope: &str, path_scope: &str) -> Scoped<Key> {
    let defs = [
        key(&["S", "d"]),
        key(&["S", "X", "t"]),
        key(&["S", "In", "own"]),
        key(&["S", "In", "X", "u"]),
    ];
    scoped(r, &key(&["S", "In"]), name_scope, path_scope, |k| {
        defs.iter().find(|d| *d == k).cloned()
    })
}

/// A name or path found from the reference's own SpaceSystem is found
/// under every reading, and an absolute path names one thing.
#[test]
fn what_is_found_where_it_is_written_is_found_under_every_reading() {
    for names in ["reject", "upward", "local"] {
        for paths in ["reject", "exact", "upward"] {
            let found = |r: &str, k: &[&str]| {
                assert_eq!(look(r, names, paths), Scoped::Found(key(k)));
            };
            found("own", &["S", "In", "own"]);
            found("X/u", &["S", "In", "X", "u"]);
            found("/S/d", &["S", "d"]);
            found("../d", &["S", "d"]);
        }
    }
}

/// An unqualified name found only in an enclosing SpaceSystem: refused
/// under reject, found under upward, and naming nothing under local.
#[test]
fn name_scope_readings() {
    let Scoped::Refused { tag, tried, value } = look("d", "reject", "reject")
    else {
        panic!("not refused");
    };
    assert_eq!(tag, "name-scope");
    assert_eq!(tried, [key(&["S", "In", "d"]), key(&["S", "d"])]);
    let why = scope_refusal(
        tag,
        "parameter type",
        "d",
        &key(&["S", "In"]),
        &tried,
        &value,
    );
    assert!(why.contains("--resolve-open name-scope:reject"), "{why}");
    assert!(why.contains("/S/d"), "{why}");
    assert_eq!(
        look("d", "upward", "reject"),
        Scoped::Found(key(&["S", "d"]))
    );
    assert_eq!(
        look("d", "local", "reject"),
        Scoped::Missing(vec![key(&["S", "In", "d"])])
    );
}

/// A relative path found only from an enclosing SpaceSystem: refused
/// under reject, naming the SpaceSystem it is found from, found under
/// upward, and naming nothing under exact.
#[test]
fn path_scope_readings() {
    let Scoped::Refused { tag, tried, value } = look("X/t", "reject", "reject")
    else {
        panic!("not refused");
    };
    assert_eq!(tag, "path-scope");
    let why = scope_refusal(
        tag,
        "parameter type",
        "X/t",
        &key(&["S", "In"]),
        &tried,
        &value,
    );
    assert!(why.contains("--resolve-open path-scope:reject"), "{why}");
    assert!(why.contains("from SpaceSystem /S, which"), "{why}");
    assert_eq!(
        look("X/t", "reject", "upward"),
        Scoped::Found(key(&["S", "X", "t"]))
    );
    assert_eq!(
        look("X/t", "reject", "exact"),
        Scoped::Missing(vec![key(&["S", "In", "X", "t"])])
    );
}
