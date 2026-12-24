//! Tests the run-time codec on commands whose packets hold part of an
//! array argument, by an ArrayArgumentRefEntry with a DimensionList, on
//! `tests/mission/array-arg-subset.xtce`: the program gives the argument,
//! and the packet holds the elements the DimensionList gives, at the
//! indexes of the argument's type. The codec once kept the entry's
//! elements apart from the argument's, so that packing refused a command
//! whose every element was given ("G: field has no value"), and
//! unpacking left the argument unset.

use std::fs::File;
use std::path::PathBuf;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{numbered, Datum, Mission, Resolutions, Store};

/// The readings the mission is read with: an argument with no value is
/// sent as zero, and the last index of an array varies fastest.
const READINGS: &str = "argument-no-value:zero,array-order:row-major";

/// The commands, each with the indexes of the elements of G its packet
/// holds, in the packet's order: Head's at the start of each dimension,
/// Middle's inside each, Tail's at the end of each.
const COMMANDS: [(&str, &[(usize, usize)]); 3] = [
    ("/Aas/Head", &[(0, 0), (0, 1), (1, 0), (1, 1)]),
    ("/Aas/Middle", &[(1, 1), (1, 2)]),
    ("/Aas/Tail", &[(1, 2), (1, 3), (2, 2), (2, 3)]),
];

/// Reads the mission.
///
/// # Returns
///
/// The mission.
fn mission() -> Mission {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/mission/array-arg-subset.xtce");
    let r = Resolutions::parse([READINGS]).unwrap();
    Mission::read_from_with(numbered([File::open(path).unwrap()]), &r).unwrap()
}

/// Gives the value the tests give G's element at a row and column.
///
/// # Arguments
///
/// * `r` - The row.
/// * `c` - The column.
///
/// # Returns
///
/// Ten times the row, plus the column.
fn element(r: usize, c: usize) -> u8 {
    (10 * r + c) as u8
}

/// Gives the bytes a command's packet holds when G is given whole by
/// [`element`].
///
/// # Arguments
///
/// * `at` - The indexes of the elements the packet holds.
///
/// # Returns
///
/// The bytes.
fn packet(at: &[(usize, usize)]) -> Vec<u8> {
    at.iter().map(|&(r, c)| element(r, c)).collect()
}

/// Sets every element of a command's argument G as [`element`] gives
/// it, through the argument's slots.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `path`  - The command.
/// * `store` - The store set.
fn set_whole(m: &Mission, path: &str, store: &mut Store) {
    let cmd = m.meta_command(m.top(), path).unwrap();
    for r in 0..3 {
        for c in 0..4 {
            let name = format!("G[{r}][{c}]");
            let slot = m.argument(cmd, &name).unwrap();
            let v = i128::from(element(r, c));
            store.set(slot, Datum::Int(v)).unwrap();
        }
    }
}

#[test]
fn a_command_packs_the_part_of_the_argument_given_whole() {
    let m = mission();
    for (path, at) in COMMANDS {
        let cmd = m.meta_command(m.top(), path).unwrap();
        let mut store = m.store();
        set_whole(&m, path, &mut store);
        let mut out = Buffer::with_capacity(16);
        let got = m
            .pack(cmd, &store, &mut out)
            .unwrap_or_else(|e| panic!("{path}: {e}"));
        assert_eq!(got, &packet(at)[..], "{path}");
    }
}

#[test]
fn the_entry_names_the_elements_of_the_argument() {
    // An element of the entry, by the indexes of the argument's type, is
    // the argument's element.
    let m = mission();
    for (path, at) in COMMANDS {
        let cmd = m.meta_command(m.top(), path).unwrap();
        for &(r, c) in at {
            let name = format!("G[{r}][{c}]");
            assert_eq!(
                m.entry(cmd, &name).unwrap(),
                m.argument(cmd, &name).unwrap(),
                "{path} {name}"
            );
        }
    }
}

#[test]
fn unpacking_a_command_gives_the_part_of_the_argument() {
    let m = mission();
    for (path, at) in COMMANDS {
        let cmd = m.meta_command(m.top(), path).unwrap();
        let mut scratch = m.scratch();
        let got = m
            .unpack(cmd, &packet(at), &mut scratch)
            .unwrap_or_else(|e| panic!("{path}: {e}"));
        assert_eq!(got, cmd);
        let mut store = m.store();
        store.commit(&scratch).unwrap();
        for r in 0..3 {
            for c in 0..4 {
                let slot = m.argument(cmd, &format!("G[{r}][{c}]")).unwrap();
                // The elements the packet doesn't hold keep their
                // starting value: G has no initialValue, so under
                // argument-no-value:zero it starts full of zeros (Q49,
                // undefined 37).
                let want = if at.contains(&(r, c)) {
                    i128::from(element(r, c))
                } else {
                    0
                };
                assert_eq!(
                    store.get(slot),
                    Some(Datum::Int(want)),
                    "{path} G[{r}][{c}]"
                );
            }
        }
        // And the store packs the same packet again.
        let mut out = Buffer::with_capacity(16);
        let again = m.pack(cmd, &store, &mut out).unwrap();
        assert_eq!(again, &packet(at)[..], "{path}");
    }
}

#[test]
fn only_an_element_the_packet_holds_must_be_set() {
    // G[1][1] unset: Head and Middle hold it, Tail doesn't.
    let m = mission();
    for (path, at) in COMMANDS {
        let cmd = m.meta_command(m.top(), path).unwrap();
        let mut store = m.store();
        set_whole(&m, path, &mut store);
        let slot = m.argument(cmd, "G[1][1]").unwrap();
        store.clear(slot);
        let mut out = Buffer::with_capacity(16);
        match m.pack(cmd, &store, &mut out) {
            Ok(got) => {
                assert!(!at.contains(&(1, 1)), "{path}");
                assert_eq!(got, &packet(at)[..], "{path}");
            }
            Err(e) => {
                assert!(at.contains(&(1, 1)), "{path}: {e}");
                let e = e.to_string();
                assert!(e.contains("has no value"), "{path}: {e}");
            }
        }
    }
}
