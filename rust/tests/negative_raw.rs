//! Tests that encoding refuses an engineering value whose raw value, after
//! the inverse calibrator, rounds below 0 for an unsigned integer encoding,
//! under `--resolve-open calibrated-rounding:half-up` as under every other
//! rounding, rather than writing it as 0, on
//! `tests/mission/negative-raw.xtce`: in the generated Rust and Python and
//! the run-time codec; cpp/tests/negative_raw_test.c runs the generated C.
//! A raw value that rounds to 0, such as -0.3, is written as 0. Decoding,
//! likewise, refuses a calibrated value of an unsigned integer type that
//! rounds below 0, rather than making it 0, and makes one that rounds to 0
//! 0. The Makefile generates the Rust; the Python is generated here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with `calibrated-rounding:half-up`,
/// `calibrator-inverse:invert` and `float-type-size:encoding-size`.
#[path = "mission/negative_raw.rs"]
mod neg;

use support::top;
use tcs_xtce::emit::python;
use tcsxtce::packet::Packet;
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{self, Datum, Resolutions};
use xtce::{compile_with, Options};

/// Every reading of `calibrated-rounding` but `reject`; the mission is
/// generated with the first.
const READINGS: [&str; 4] = [
    "calibrated-rounding:half-up",
    "calibrated-rounding:half-away",
    "calibrated-rounding:half-even",
    "calibrated-rounding:toward-zero",
];

/// The reading every use of the mission needs: its float types, which
/// leave sizeInBits to its default of 32, given the values their
/// calibrators make (ambiguous 25). Without it the whole document is
/// refused, decoding and encoding alike. The mission's Rust and C are
/// generated with it too.
const SIZE: &str = "float-type-size:encoding-size";

/// The reading packing these values from their engineering values needs,
/// with [`SIZE`]: their calibrators inverted (undefined 158). The
/// mission's Rust and C are generated with it too.
const INVERT: &str = "calibrator-inverse:invert";

/// Volts whose raw value, in counts of 0.01 V, rounds below 0 under every
/// rounding: -0.3 V is raw -30 and -0.01 V raw -1. (-0.006 V, raw -0.6,
/// rounds to -1 half up, but to 0 towards zero, so only the generated
/// Rust, made half up, tries it.)
const REFUSED: [f64; 2] = [-0.3, -0.01];

/// Volts whose raw value, -0.3, rounds to 0 under every rounding, and the
/// bytes of the 16-bit field it is written as.
const ZERO: (f64, [u8; 2]) = (-0.003, [0, 0]);

/// Raw values of C8, in tenths, whose calibrated values round below 0
/// under every rounding: -3.5 and -1.0.
const DECODE_REFUSED: [u8; 2] = [0xdd, 0xf6];

/// A raw value of C8, in tenths, whose calibrated value, -0.3, rounds to
/// 0 under every rounding.
const DECODE_ZERO: u8 = 0xfd;

/// Raw values of C8 whose calibrated values, -0.6 and -0.5, round half up
/// to -1 and 0, so only the generated Rust and C, made half up, try them.
const DECODE_HALF_UP: [(u8, Option<u8>); 2] = [(0xfa, None), (0xfb, Some(0))];

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/negative-raw.xtce"))
        .unwrap()
}

#[test]
fn the_generated_rust_refuses_a_raw_value_below_zero() {
    for v in REFUSED.into_iter().chain([-0.006]) {
        let e = neg::P { v16: v }.to_bytes().unwrap_err();
        assert_eq!(e.kind(), "OutOfRange", "{v}");
        let e = neg::Q { v128: v }.to_bytes().unwrap_err();
        assert_eq!(e.kind(), "OutOfRange", "{v}");
    }
    let (v, bytes) = ZERO;
    assert_eq!(neg::P { v16: v }.to_bytes().unwrap(), bytes);
    assert_eq!(neg::Q { v128: v }.to_bytes().unwrap(), [0; 16]);
}

#[test]
fn the_generated_python_refuses_a_raw_value_below_zero() {
    let mut script = String::from("import sat\npk = sat.pk\n");
    let mut values: Vec<f64> = REFUSED.to_vec();
    values.push(ZERO.0);
    script.push_str(&format!(
        r#"for v in {values:?}:
    for make in (lambda: sat.P(v16=v), lambda: sat.Q(v128=v)):
        try:
            print(make().to_bytes().hex())
        except pk.PacketError as e:
            print(e.kind)
"#
    ));
    for flags in READINGS {
        let opts = Options {
            resolve: vec![flags, INVERT, SIZE],
            current: true,
            ..Options::default()
        };
        let m = compile_with(&[&doc()], &opts);
        let code = python::emit(&m, "negative-raw.xtce").unwrap();
        let Some(out) = support::run_python(&code, &script) else {
            return;
        };
        let mut want = vec!["OutOfRange"; 2 * REFUSED.len()];
        let zero16 = "0000";
        let zero128 = "0".repeat(32);
        want.extend([zero16, &zero128]);
        assert_eq!(out.lines().collect::<Vec<_>>(), want, "{flags}");
    }
}

#[test]
fn the_run_time_codec_refuses_a_raw_value_below_zero() {
    for flags in READINGS {
        let r = Resolutions::parse([flags, INVERT, SIZE]).unwrap();
        let m = dynxtce::Mission::read_from_with(
            [("negative-raw.xtce", doc().as_bytes())],
            &r,
        )
        .unwrap();
        for (container, name, bytes) in
            [("/Neg/P", "/Neg/V16", 2), ("/Neg/Q", "/Neg/V128", 16)]
        {
            let p = m.container(m.top(), container).unwrap();
            let slot = m.parameter(m.top(), name).unwrap();
            for v in REFUSED {
                let mut store = m.store();
                store.set(slot, Datum::Float(v)).unwrap();
                let mut out = Buffer::with_capacity(16);
                match m.pack(p, &store, &mut out) {
                    Err(dynxtce::RunError::Packet(e)) => {
                        assert_eq!(e.error.kind(), "OutOfRange", "{v} {flags}")
                    }
                    got => panic!("{v} {flags}: {got:?}"),
                }
            }
            let mut store = m.store();
            store.set(slot, Datum::Float(ZERO.0)).unwrap();
            let mut out = Buffer::with_capacity(16);
            let got = m.pack(p, &store, &mut out).unwrap();
            assert_eq!(got, &[0u8; 16][..bytes], "{flags}");
        }
    }
}

#[test]
fn the_generated_rust_refuses_a_decoded_value_below_zero() {
    for raw in DECODE_REFUSED {
        let e = neg::R::decode(&[raw]).unwrap_err();
        assert_eq!(e.kind(), "OutOfRange", "{raw:#x}");
    }
    assert_eq!(neg::R::decode(&[DECODE_ZERO]).unwrap(), neg::R { c8: 0 });
    for (raw, want) in DECODE_HALF_UP {
        match want {
            Some(c8) => {
                assert_eq!(neg::R::decode(&[raw]).unwrap(), neg::R { c8 })
            }
            None => assert_eq!(
                neg::R::decode(&[raw]).unwrap_err().kind(),
                "OutOfRange",
                "{raw:#x}"
            ),
        }
    }
}

#[test]
fn the_generated_python_refuses_a_decoded_value_below_zero() {
    let mut raws = DECODE_REFUSED.to_vec();
    raws.push(DECODE_ZERO);
    let script = format!(
        r#"import sat
pk = sat.pk
for raw in {raws:?}:
    try:
        print(sat.R.decode(bytes([raw])).c8)
    except pk.PacketError as e:
        print(e.kind)
"#
    );
    for flags in READINGS {
        let opts = Options {
            resolve: vec![flags, SIZE],
            current: true,
            ..Options::default()
        };
        let m = compile_with(&[&doc()], &opts);
        let code = python::emit(&m, "negative-raw.xtce").unwrap();
        let Some(out) = support::run_python(&code, &script) else {
            return;
        };
        let mut want = vec!["OutOfRange"; DECODE_REFUSED.len()];
        want.push("0");
        assert_eq!(out.lines().collect::<Vec<_>>(), want, "{flags}");
    }
}

#[test]
fn the_run_time_codec_refuses_a_decoded_value_below_zero() {
    for flags in READINGS {
        let r = Resolutions::parse([flags, SIZE]).unwrap();
        let m = dynxtce::Mission::read_from_with(
            [("negative-raw.xtce", doc().as_bytes())],
            &r,
        )
        .unwrap();
        let p = m.container(m.top(), "/Neg/R").unwrap();
        let slot = m.parameter(m.top(), "/Neg/C8").unwrap();
        let mut scratch = m.scratch();
        for raw in DECODE_REFUSED {
            match m.unpack(p, &[raw], &mut scratch) {
                Err(dynxtce::RunError::Packet(e)) => {
                    assert_eq!(e.error.kind(), "OutOfRange", "{raw} {flags}")
                }
                got => panic!("{raw:#x} {flags}: {got:?}"),
            }
        }
        m.unpack(p, &[DECODE_ZERO], &mut scratch).unwrap();
        let mut store = m.store();
        store.commit(&scratch).unwrap();
        assert_eq!(store.get(slot), Some(Datum::Int(0)), "{flags}");
    }
}
