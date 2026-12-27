//! Code generated from `tests/mission/next-entry.xtce`, whose entries are
//! located from the next entry: tcs-xtce warns of each container that
//! uses such a location, as XTCE 1.2 and 1.3 propose it for deprecation.
//! The Makefile generates its Rust, comparing the warnings with
//! `tests/mission/next-entry.stderr` so that the build doesn't show them;
//! its C and Python are generated here. The run-time codec's tests of the
//! same locations are in tcsxtce-parse's `tests/end_locations.rs`.

mod support;

#[path = "mission/next_entry.rs"]
mod next;

use next::{NextBack, NextIndirect, NextPair, NiNames};
use std::process::Command;
use tcsxtce::packet::Packet;

/// The warning tcs-xtce gives for each container, after its name.
const DEPRECATED: &str = ": entries located from the next entry \
    (referenceLocation=\"nextEntry\"), which XTCE 1.2 and 1.3 propose for \
    deprecation and say should be avoided: locate each from the \
    container's start or the previous entry instead";

/// Runs tcs-xtce on the mission, writing the code to standard output.
///
/// # Arguments
///
/// * `lang` - The language: `c`, `rust` or `python`.
///
/// # Returns
///
/// The code, and what tcs-xtce wrote to standard error.
///
/// # Panics
///
/// If tcs-xtce fails.
fn generate(lang: &str) -> (String, String) {
    let mission = support::top().join("tests/mission/next-entry.xtce");
    // The readings tcs-xtce 0 took by default for the issues the mission
    // reaches, as the Makefile's NEXT_RES gives them.
    let out = Command::new(env!("CARGO_BIN_EXE_tcs-xtce"))
        .arg(&mission)
        .args(["-", "--lang", lang])
        .args(["--resolve-open", "overlap:overwrite,unused-bits:unchecked"])
        .output()
        .unwrap();
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(out.status.success(), "{lang}: {err}");
    (String::from_utf8(out.stdout).unwrap(), err)
}

#[test]
fn each_container_using_next_entry_is_warned_of() {
    for lang in ["c", "rust", "python"] {
        let (_, err) = generate(lang);
        let want: Vec<String> = ["NextBack", "NextPair", "NextIndirect"]
            .iter()
            .map(|c| {
                format!("tcs-xtce: warning: container /Next/{c}{DEPRECATED}")
            })
            .collect();
        let got: Vec<&str> = err.lines().collect();
        assert_eq!(got, want, "{lang}");
    }
}

#[test]
fn the_generated_c_compiles_as_c_and_cxx() {
    let (code, _) = generate("c");
    if support::have_cc() {
        support::assert_compiles(&code, &["c", "c++"]);
    }
}

/// Encodes and decodes each packet in the generated Python, printing the
/// bytes and whether decoding gives the packet back.
const SCRIPT: &str = r#"
for n in (8, 16):
    p = sat.NextBack(nb_n=n, nb_a=0x11, nb_b=0x22)
    b = p.to_bytes()
    print(b.hex(), sat.NextBack.decode(b) == p)
p = sat.NextPair(np_a=0x11, np_blob=bytes([0xBB, 0xCC]), np_b=0x22)
b = p.to_bytes()
print(b.hex(), sat.NextPair.decode(b) == p)
for h in ("00110022", "80220022"):
    b = bytes.fromhex(h)
    p = sat.NextIndirect.decode(b)
    print(p.ni_a, p.ni_b, p.to_bytes() == b)
"#;

#[test]
fn the_generated_python_places_entries_back_from_the_next() {
    // Before, every packet was refused: NbA's distance is NbN's, NpBox
    // goes back from NpB, located from the packet's end, and NextIndirect's
    // indirect entry holds one of two parameters.
    let (code, _) = generate("python");
    let Some(out) =
        support::run_python(&code, &format!("import sat\n{SCRIPT}"))
    else {
        return;
    };
    // NbB is at bit 40, and NbA ends NbN bits before it; NpBox, NpA then
    // NpBlob of NpN (16) bits, ends 8 bits before NpB, the last byte; NiA
    // or NiB ends 8 bits before NiZ, at bit 24.
    let got: Vec<&str> = out.lines().collect();
    assert_eq!(
        got,
        [
            "080000110022 True",
            "100011000022 True",
            "1011bbcc0022 True",
            "17 None True",
            "None 34 True",
        ]
    );
}

#[test]
fn the_generated_rust_goes_back_by_the_distance_a_value_gives() {
    // NbB is at bit 40; NbA ends NbN bits before it.
    for (n, bytes) in [
        (8, [8, 0, 0, 0x11, 0, 0x22]),
        (16, [16, 0, 0x11, 0, 0, 0x22]),
    ] {
        let p = NextBack {
            nb_n: n,
            nb_a: 0x11,
            nb_b: 0x22,
        };
        assert_eq!(p.to_bytes().unwrap(), bytes);
        assert_eq!(NextBack::decode(&bytes).unwrap(), p);
    }
}

#[test]
fn the_generated_rust_goes_back_from_the_packets_last_byte() {
    // NpB is the last byte; NpBox, NpA then NpBlob of NpN bits, ends 8
    // bits before it.
    let p = NextPair {
        np_a: 0x11,
        np_blob: vec![0xbb, 0xcc],
        np_b: 0x22,
    };
    let bytes = [16, 0x11, 0xbb, 0xcc, 0, 0x22];
    assert_eq!(p.to_bytes().unwrap(), bytes);
    assert_eq!(NextPair::decode(&bytes).unwrap(), p);
}

#[test]
fn the_generated_rust_goes_back_over_an_indirect_entry() {
    // NiA and NiB are both 8 bits, so that whichever NiSel names ends 8
    // bits before NiZ, at bit 24. tcs-xtce once refused the entry, as
    // though its size couldn't be told before reading it.
    for (sel, a, b, bytes) in [
        (NiNames::NI_A, Some(0x11), None, [0x00, 0x11, 0, 0x22]),
        (NiNames::NI_B, None, Some(0x11), [0x80, 0x11, 0, 0x22]),
    ] {
        let p = NextIndirect {
            ni_sel: sel,
            ni_a: a,
            ni_b: b,
            ni_z: 0x22,
        };
        assert_eq!(p.to_bytes().unwrap(), bytes);
        assert_eq!(NextIndirect::decode(&bytes).unwrap(), p);
    }
}
