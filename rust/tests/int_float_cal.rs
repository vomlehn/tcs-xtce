//! Tests of integer types held in a FloatDataEncoding with a calibrator
//! (undefined 65; the user, 2026-12-29), on
//! `tests/mission/int-float-cal.xtce`: decoding calibrates the float and
//! rounds the result as `--resolve-open calibrated-rounding` says
//! (undefined 14), refusing one the type can't hold; encoding takes the
//! integer back through the calibrator, as `calibrator-inverse:invert`
//! says (undefined 158), into an IEEE 754 or a MILSTD_1750A float, by a
//! DefaultCalibrator or a ContextCalibratorList; in the generated Rust and
//! Python and the run-time codec. cpp/tests/int_float_cal_test.c runs the
//! generated C. The Makefile generates the Rust; the Python is generated
//! here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with [`FLAGS`].
#[path = "mission/int_float_cal.rs"]
mod ifc;

use support::{top, unhex};
use tcs_xtce::emit::python;
use tcsxtce::packet::Packet;
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{self, Datum, Resolutions};
use xtce::{compile_with, Options};

/// The readings the mission is generated and read with: each calibrated
/// value rounded half away from zero, and taken back through its
/// calibrator to be encoded.
const FLAGS: &str = "calibrated-rounding:half-away,calibrator-inverse:invert";

/// The values of P's M, A, B and C.
type Values = (u8, i16, i16, i16);

/// Packets of P that decode: each one's bytes, as hexadecimal, and the
/// values M, A, B and C decode to. In the first, A's IEEE 754 0.75 and
/// B's MILSTD_1750A 0.75 are 2.5 through 1 + 2x, and C's 0.25 is 2.5
/// through 10x, as M is 1: each 3, half away from zero. In the second,
/// A's 1.25 is 3.5, 4; B's 1.0 is 3; and C's 0.25 is 1.5 through 1 + 2x,
/// as M is 0: 2.
const DECODED: [(&str, Values); 2] = [
    ("01 3f400000 60000000 3e800000", (1, 3, 3, 3)),
    ("00 3fa00000 40000001 3e800000", (0, 4, 3, 2)),
];

/// Packets of P that encoding writes: the values M, A, B and C, and the
/// bytes, as hexadecimal. A's and B's 3 are 1.0 raw; C's 5 is 0.5 raw
/// where M is 1, through 10x, and 2.0 otherwise, through 1 + 2x.
const ENCODED: [(Values, &str); 2] = [
    ((1, 3, 3, 5), "01 3f800000 40000001 3f000000"),
    ((0, 3, 3, 5), "00 3f800000 40000001 40000000"),
];

/// A packet of Q whose D, 200.0 raw, is 401, more than D's unsigned 8-bit
/// type holds.
const PAST: &str = "43480000";

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/int-float-cal.xtce"))
        .unwrap()
}

/// Turns spaced hexadecimal text into bytes.
///
/// # Arguments
///
/// * `hex` - The text, with spaces between groups.
///
/// # Returns
///
/// The bytes.
fn bytes(hex: &str) -> Vec<u8> {
    unhex(&hex.replace(' ', ""))
}

#[test]
fn the_generated_rust_decodes_and_encodes_an_integer_held_as_a_float() {
    for (hex, want) in DECODED {
        let p = ifc::P::decode(&bytes(hex)).unwrap();
        assert_eq!((p.m, p.a, p.b, p.c), want, "{hex}");
    }
    for ((m, a, b, c), hex) in ENCODED {
        let p = ifc::P { m, a, b, c };
        assert_eq!(p.to_bytes().unwrap(), bytes(hex), "{m} {a} {b} {c}");
    }
    let e = ifc::Q::decode(&bytes(PAST)).unwrap_err();
    assert_eq!(e.kind(), "OutOfRange");
}

#[test]
fn the_generated_python_decodes_and_encodes_an_integer_held_as_a_float() {
    let mut script = String::from("import sat\npk = sat.pk\n");
    for (hex, _) in DECODED {
        let hex = hex.replace(' ', "");
        script.push_str(&format!(
            "p = sat.P.decode(bytes.fromhex(\"{hex}\"))\n\
             print(p.m, p.a, p.b, p.c)\n"
        ));
    }
    for ((m, a, b, c), _) in ENCODED {
        script.push_str(&format!(
            "print(sat.P(m={m}, a={a}, b={b}, c={c}).to_bytes().hex())\n"
        ));
    }
    script.push_str(&format!(
        r#"try:
    sat.Q.decode(bytes.fromhex("{PAST}"))
    print("decoded")
except pk.PacketError as e:
    print(e.kind)
"#
    ));
    let m = compile_with(&[&doc()], &Options::current(FLAGS));
    let code = python::emit(&m, "int-float-cal.xtce").unwrap();
    let Some(out) = support::run_python(&code, &script) else {
        return;
    };
    let mut want: Vec<String> = DECODED
        .iter()
        .map(|(_, (m, a, b, c))| format!("{m} {a} {b} {c}"))
        .collect();
    want.extend(ENCODED.iter().map(|(_, hex)| hex.replace(' ', "")));
    want.push("OutOfRange".into());
    assert_eq!(out.lines().collect::<Vec<_>>(), want);
}

#[test]
fn the_run_time_codec_decodes_and_encodes_an_integer_held_as_a_float() {
    let r = Resolutions::parse(FLAGS.split(',')).unwrap();
    let m = dynxtce::Mission::read_from_with(
        [("int-float-cal.xtce", doc().as_bytes())],
        &r,
    )
    .unwrap();
    let p = m.container(m.top(), "/IntFloat/P").unwrap();
    let slot =
        |n: &str| m.parameter(m.top(), &format!("/IntFloat/{n}")).unwrap();
    let names = ["M", "A", "B", "C"];
    for (hex, (pm, a, b, c)) in DECODED {
        let mut scratch = m.scratch();
        m.unpack(p, &bytes(hex), &mut scratch)
            .unwrap_or_else(|e| panic!("{hex}: {}", m.describe(&e)));
        let mut store = m.store();
        store.commit(&scratch).unwrap();
        let got: Vec<_> = names.iter().map(|n| store.get(slot(n))).collect();
        let want = [i128::from(pm), a.into(), b.into(), c.into()]
            .map(|v| Some(Datum::Int(v)));
        assert_eq!(got, want, "{hex}");
    }
    for ((pm, a, b, c), hex) in ENCODED {
        let mut store = m.store();
        let values = [i128::from(pm), a.into(), b.into(), c.into()];
        for (n, v) in names.iter().zip(values) {
            store.set(slot(n), Datum::Int(v)).unwrap();
        }
        let mut out = Buffer::with_capacity(16);
        let got = m
            .pack(p, &store, &mut out)
            .unwrap_or_else(|e| panic!("{hex}: {}", m.describe(&e)));
        assert_eq!(got, &bytes(hex)[..], "{pm} {a} {b} {c}");
    }
    let q = m.container(m.top(), "/IntFloat/Q").unwrap();
    let mut scratch = m.scratch();
    match m.unpack(q, &bytes(PAST), &mut scratch) {
        Err(dynxtce::RunError::Packet(e)) => {
            assert_eq!(e.error.kind(), "OutOfRange")
        }
        got => panic!("{got:?}"),
    }
}
