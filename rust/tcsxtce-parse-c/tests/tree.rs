//! The C tree against tcsxtce-parse's own: every sample document, read
//! into the C tree, gives back the tree tcsxtce-parse reads, and the
//! callbacks see each element.

use core::ffi::{c_int, c_void};
use std::path::PathBuf;
use std::ptr::null_mut;

use safer_ffi::prelude::*;
use tcsxtce_parse::Document;
use tcsxtce_parse_c::generated::{
    rs_root, xtce_observer, xtce_parameter_type, Root,
};
use tcsxtce_parse_c::tree::{xtce_observe, xtce_read, xtce_tree_free};

/// Lists the sample documents, panicking if there are none.
///
/// # Returns
///
/// The paths of the `.xtce` files in `tests/samples`, sorted.
fn samples() -> Vec<PathBuf> {
    let dir =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/samples");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| {
            panic!("{}: {e} (run `make samples`)", dir.display())
        })
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "xtce"))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no samples in {}", dir.display());
    files
}

#[test]
fn samples_read_into_the_c_tree_as_into_rusts() {
    for path in samples() {
        let xml = std::fs::read(&path).unwrap();
        let c = xtce_read(xml.as_slice().into(), None, null_mut(), None)
            .unwrap_or_else(|| panic!("{}", path.display()));
        let back = rs_root(&c).unwrap();
        let rust = Document::from_bytes(&xml).unwrap().root;
        assert_eq!(back, rust, "{}", path.display());
        xtce_tree_free(Some(c));
    }
}

/// Every sample document, in UTF-16 after a byte order mark of either
/// byte order, reads into the C tree as it does in UTF-8.
#[test]
fn samples_in_utf16_read_into_the_c_tree_as_in_utf8() {
    for path in samples() {
        let utf8 = std::fs::read_to_string(&path).unwrap();
        let want = Document::from_bytes(utf8.as_bytes()).unwrap().root;
        // The declaration, if any, must name the encoding.
        let (from, to) = ("encoding=\"UTF-8\"", "encoding=\"UTF-16\"");
        let text = utf8.replacen(from, to, 1);
        for big in [false, true] {
            let mut xml = Vec::new();
            for u in std::iter::once(0xFEFF).chain(text.encode_utf16()) {
                xml.extend_from_slice(&if big {
                    u.to_be_bytes()
                } else {
                    u.to_le_bytes()
                });
            }
            let c = xtce_read(xml.as_slice().into(), None, null_mut(), None)
                .unwrap_or_else(|| panic!("{}", path.display()));
            let back = rs_root(&c).unwrap();
            assert_eq!(back, want, "{}", path.display());
            xtce_tree_free(Some(c));
        }
    }
}

/// Counts a Parameter, stopping at the second.
///
/// # Arguments
///
/// * `ctx` - The count, a `usize`.
/// * `_v`  - The Parameter.
///
/// # Returns
///
/// 0 for the first, 9 for the second.
extern "C" fn count(ctx: *mut c_void, _v: *const xtce_parameter_type) -> c_int {
    // The test's own context, an address it gave: no dereference.
    let n = ctx as usize;
    if n == 0 {
        0
    } else {
        9
    }
}

#[test]
fn callbacks_stop_reading() {
    let xml = b"<SpaceSystem name='a'><TelemetryMetaData><ParameterSet>\
                <Parameter name='p' parameterTypeRef='t'/>\
                </ParameterSet></TelemetryMetaData></SpaceSystem>";
    let obs = xtce_observer {
        parameter_type: Some(count),
        ..Default::default()
    };
    assert_eq!(xtce_observe(xml[..].into(), &obs, null_mut(), None), 0);
    let stop = std::ptr::dangling_mut::<c_void>();
    assert_eq!(xtce_observe(xml[..].into(), &obs, stop, None), 9);
}

/// Says, at compile time, that a type may be sent and shared between
/// threads.
fn send_sync<T: Send + Sync>() {}

#[test]
fn trees_and_observers_cross_threads() {
    send_sync::<Root>();
    send_sync::<repr_c::Box<Root>>();
    send_sync::<xtce_observer>();
}
