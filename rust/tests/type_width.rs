//! Tests that decoding refuses a calibrated integer outside the values its
//! type holds by its own `sizeInBits` and `signed`, rather than only those
//! its wider generated field holds, on `tests/mission/type-width.xtce`:
//! in the generated Rust and Python and the run-time codec, whose
//! encoders refuse such a value too;
//! cpp/tests/type_width_test.c runs the generated C. An uncalibrated type
//! holds what its encoding holds, whatever its `sizeInBits`. The Makefile
//! generates the Rust; the Python is generated here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with [`FLAGS`].
#[path = "mission/type_width.rs"]
mod width;

use support::top;
use tcs_xtce::emit::python;
use tcsxtce::packet::Packet;
use tcsxtce_parse::dynxtce::{self, Resolutions};
use xtce::{compile_with, Options};

/// The readings the mission is generated and read with: X is a
/// calibrated type of more than 64 bits, and the encoders' tests pack
/// values from their engineering values, through their calibrators
/// inverted (undefined 158).
const FLAGS: &str = "calibrated-rounding:half-away,wide-calibration:double,\
                     calibrator-inverse:invert";

/// Packets that decode: each one's bytes (S, U and V raw), and the
/// values S, U and V decode to.
const GOOD: [([u8; 3], (i8, u8, u8)); 2] =
    [([2, 25, 200], (-8, 15, 200)), ([17, 10, 255], (7, 0, 255))];

/// Packets whose S or U is outside its type, though within its field:
/// S's raw 18 is 8, 1 is -9 and 28 is 18, past a signed 4-bit type's -8
/// to 7; U's raw 26 is 16 and 9 is -1, past an unsigned 4-bit type's 0 to
/// 15.
const BAD: [[u8; 3]; 5] = [
    [18, 10, 0],
    [1, 10, 0],
    [28, 10, 0],
    [10, 26, 0],
    [10, 9, 0],
];

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/type-width.xtce"))
        .unwrap()
}

#[test]
fn the_generated_rust_refuses_a_value_past_the_type() {
    for (bytes, want) in GOOD {
        let p = width::P::decode(&bytes).unwrap();
        assert_eq!((p.s, p.u, p.v), want, "{bytes:?}");
    }
    for bytes in BAD {
        let e = width::P::decode(&bytes).unwrap_err();
        assert_eq!(e.kind(), "OutOfRange", "{bytes:?}");
    }
}

#[test]
fn the_generated_rust_encoder_refuses_a_value_past_the_type() {
    // Each would be written as a raw value that fails to decode.
    for (s, u) in [(8, 0), (-9, 0), (0, 16)] {
        let p = width::P { s, u, v: 0 };
        let e = p.to_bytes().unwrap_err();
        assert_eq!(e.kind(), "OutOfRange", "{s} {u}");
    }
    // X, a signed 100-bit type in an i128 field, likewise.
    for x in [1i128 << 99, -(1i128 << 99) - 1] {
        let e = width::Q { x }.to_bytes().unwrap_err();
        assert_eq!(e.kind(), "OutOfRange", "{x}");
    }
    for x in [-(1i128 << 99), (1i128 << 99) - (1 << 50)] {
        assert!(width::Q { x }.to_bytes().is_ok(), "{x}");
    }
    // The ends of each type's values are written.
    for (bytes, (s, u, v)) in GOOD {
        let p = width::P { s, u, v };
        assert_eq!(p.to_bytes().unwrap(), bytes, "{s} {u} {v}");
    }
}

#[test]
fn the_generated_python_refuses_a_value_past_the_type() {
    let mut script = String::from("import sat\npk = sat.pk\n");
    for bytes in GOOD.iter().map(|g| g.0).chain(BAD) {
        let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        script.push_str(&format!(
            r#"try:
    p = sat.P.decode(bytes.fromhex("{hex}"))
    print(p.s, p.u, p.v)
except pk.PacketError as e:
    print(e.kind)
"#
        ));
    }
    // The encoder refuses such a value too, before the inverse calibrator
    // makes it a raw value that decodes to another.
    script.push_str(
        r#"for s, u in ((8, 0), (-9, 0), (0, 16), (0, -1)):
    try:
        sat.P(s=s, u=u, v=0).to_bytes()
        print("encoded", s, u)
    except pk.PacketError as e:
        print(e.kind)
"#,
    );
    let m = compile_with(&[&doc()], &Options::current(FLAGS));
    let code = python::emit(&m, "type-width.xtce").unwrap();
    let Some(out) = support::run_python(&code, &script) else {
        return;
    };
    let mut want: Vec<String> = GOOD
        .iter()
        .map(|(_, (s, u, v))| format!("{s} {u} {v}"))
        .collect();
    want.extend(std::iter::repeat_n("OutOfRange".into(), BAD.len() + 4));
    assert_eq!(out.lines().collect::<Vec<_>>(), want);
}

#[test]
fn the_run_time_codec_refuses_a_value_past_the_type() {
    let r = Resolutions::parse(FLAGS.split(',')).unwrap();
    let m = dynxtce::Mission::read_from_with(
        [("type-width.xtce", doc().as_bytes())],
        &r,
    )
    .unwrap();
    let p = m.container(m.top(), "/Width/P").unwrap();
    let names = ["/Width/S", "/Width/U", "/Width/V"];
    for (bytes, (s, u, v)) in GOOD {
        let mut scratch = m.scratch();
        m.unpack(p, &bytes, &mut scratch).unwrap();
        let mut store = m.store();
        store.commit(&scratch).unwrap();
        let got: Vec<String> = names
            .iter()
            .map(|n| {
                let slot = m.parameter(m.top(), n).unwrap();
                format!("{:?}", store.get(slot).unwrap())
            })
            .collect();
        let want = [s.into(), i128::from(u), i128::from(v)]
            .map(|v: i128| format!("Int({v})"));
        assert_eq!(got, want, "{bytes:?}");
    }
    for bytes in BAD {
        let mut scratch = m.scratch();
        match m.unpack(p, &bytes, &mut scratch) {
            Err(dynxtce::RunError::Packet(e)) => {
                assert_eq!(e.error.kind(), "OutOfRange", "{bytes:?}")
            }
            got => panic!("{bytes:?}: {got:?}"),
        }
    }
}
