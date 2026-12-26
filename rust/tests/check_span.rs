//! Tests of `--resolve-open check-span` (undefined 25), where an error
//! check stops, on `tests/mission/check-span.xtce`: `exclude-field`,
//! which runs to the container's end and leaves the check's field out,
//! `to-field`, which stops at the field, and `reject`, which refuses a
//! check the two give different bits. Each is tried with
//! `reference="start"` and `reference="end"`, in the run-time codec and
//! in the generated Rust and Python; cpp/tests/check_span_test.c runs the
//! generated C. The Makefile generates the Rust; the Python is generated
//! here. Each CRC is worked out here, bit by bit, apart from the runtime.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with `check-span:exclude-field`.
#[path = "mission/check_span_exclude.rs"]
mod exclude;

/// The mission's Rust, generated with `check-span:to-field`.
#[path = "mission/check_span_to_field.rs"]
mod to_field;

use support::{top, unhex};
use tcs_xtce::emit::python;
use tcsxtce::packet::Packet;
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{self, Datum, Resolutions};
use tcsxtce_parse::setting::Spelling;
use xtce::{compile_with, Options};

/// The readings under `exclude-field`, with the CRC's InitRemainder read
/// as the direct register's (ambiguous 21), as the Makefile gives them.
const EXCLUDE: &str = "check-span:exclude-field,crc-init:direct-register";

/// The readings under `to-field`, as [`EXCLUDE`]'s.
const TO_FIELD: &str = "check-span:to-field,crc-init:direct-register";

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/check-span.xtce"))
        .unwrap()
}

/// Reads the mission without EndMid, which `to-field` refuses, as the
/// Makefile writes it for that reading's tests.
///
/// # Returns
///
/// The document's text.
fn doc_to_field() -> String {
    std::fs::read_to_string(
        top().join("rust/tests/mission/check-span-to-field.xtce"),
    )
    .unwrap()
}

/// Reads the mission the tests of a reading are made from.
///
/// # Arguments
///
/// * `flags` - The `--resolve-open` readings.
///
/// # Returns
///
/// The document's text: without EndMid under `to-field`.
fn doc_for(flags: &str) -> String {
    if flags.contains("check-span:to-field") {
        doc_to_field()
    } else {
        doc()
    }
}

/// The CRC-16/CCITT-FALSE of bytes, the mission's CRC (polynomial 1021,
/// initial remainder FFFF), worked out bit by bit.
///
/// # Arguments
///
/// * `bytes` - The bytes.
///
/// # Returns
///
/// The CRC.
fn crc(bytes: &[u8]) -> u16 {
    let mut reg = 0xffffu16;
    for &b in bytes {
        reg ^= u16::from(b) << 8;
        for _ in 0..8 {
            reg = if reg & 0x8000 != 0 {
                (reg << 1) ^ 0x1021
            } else {
                reg << 1
            };
        }
    }
    reg
}

/// A packet of the mission: A, B, C and D are '1' to '4', with the CRC
/// between B and C or last.
///
/// # Arguments
///
/// * `sum`  - The CRC.
/// * `last` - Whether the CRC is last.
///
/// # Returns
///
/// The bytes.
fn packet(sum: u16, last: bool) -> Vec<u8> {
    let [hi, lo] = sum.to_be_bytes();
    if last {
        vec![b'1', b'2', b'3', b'4', hi, lo]
    } else {
        vec![b'1', b'2', hi, lo, b'3', b'4']
    }
}

/// What each container's packet is under `exclude-field`, its CRC over
/// what the reading says it covers.
///
/// # Returns
///
/// Each container's name and packet.
fn excluded() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        // From the start to the end, less the CRC.
        ("StartMid", packet(crc(b"1234"), false)),
        // From 8 bits after the start to the end, less the CRC.
        ("SkipMid", packet(crc(b"234"), false)),
        // reference="end": from the start to the end, less the CRC.
        ("EndMid", packet(crc(b"1234"), false)),
        ("StartLast", packet(crc(b"1234"), true)),
        ("EndLast", packet(crc(b"1234"), true)),
    ]
}

/// What each container's packet is under `to-field`, but EndMid, whose
/// bits under it would hold the CRC itself, and which it refuses.
///
/// # Returns
///
/// Each container's name and packet.
fn to_the_field() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        // From the start to the CRC.
        ("StartMid", packet(crc(b"12"), false)),
        // From 8 bits after the start to the CRC.
        ("SkipMid", packet(crc(b"2"), false)),
        ("StartLast", packet(crc(b"1234"), true)),
        ("EndLast", packet(crc(b"1234"), true)),
    ]
}

#[test]
fn the_crcs_are_known_ones() {
    // CRC-16/CCITT-FALSE's check value, of "123456789".
    assert_eq!(crc(b"123456789"), 0x29b1);
    assert_eq!(crc(b"1234"), 0x5349);
}

#[test]
fn reject_refuses_where_the_readings_differ() {
    let got = match xtce::try_compile_with(
        &[&doc()],
        &Options::current("crc-init:direct-register"),
    ) {
        Err(e) => e.render(Spelling::CommandLine),
        Ok(_) => panic!("compiled with the defaults"),
    };
    for c in ["StartMid", "SkipMid", "EndMid"] {
        assert!(got.contains(&format!("/Span/{c}:")), "{c}: {got}");
    }
    for c in ["StartLast", "EndLast"] {
        assert!(!got.contains(&format!("/Span/{c}:")), "{c}: {got}");
    }
    assert!(got.contains("(undefined 25)"), "{got}");
    assert!(
        got.contains("other resolutions, exclude-field, to-field"),
        "{got}"
    );
    // exclude-field reads the whole mission, and to-field all of it but
    // EndMid.
    compile_with(&[&doc()], &Options::current(EXCLUDE));
    compile_with(&[&doc_to_field()], &Options::current(TO_FIELD));
}

#[test]
fn to_field_refuses_a_check_that_would_cover_its_own_field() {
    let opts = Options::current(TO_FIELD);
    let got = match xtce::try_compile_with(&[&doc()], &opts) {
        Err(e) => e.render(Spelling::CommandLine),
        Ok(_) => panic!("compiled EndMid under to-field"),
    };
    assert!(got.contains("/Span/EndMid:"), "{got}");
    assert!(got.contains("check in field Crc3"), "{got}");
    assert!(
        got.contains("--resolve-open check-span:exclude-field"),
        "{got}"
    );
    for c in ["StartMid", "SkipMid", "StartLast", "EndLast"] {
        assert!(!got.contains(&format!("/Span/{c}:")), "{c}: {got}");
    }
    // The run-time codec refuses it too.
    let r = Resolutions::parse(["check-span:to-field"]).unwrap();
    assert!(dynxtce::Mission::read_from_with(
        [("check-span.xtce", doc().as_bytes())],
        &r
    )
    .is_err());
}

/// Reads the mission into the run-time codec with a reading.
///
/// # Arguments
///
/// * `flags` - The `--resolve-open` readings.
///
/// # Returns
///
/// The mission.
fn runtime(flags: &str) -> dynxtce::Mission {
    let r = Resolutions::parse(flags.split(',')).unwrap();
    dynxtce::Mission::read_from_with(
        [("check-span.xtce", doc_for(flags).as_bytes())],
        &r,
    )
    .unwrap_or_else(|e| panic!("{flags}: {e}"))
}

/// Decodes each packet with the run-time codec, checks its values and
/// that it encodes as it was, and that one with its CRC wrong fails.
///
/// # Arguments
///
/// * `flags`   - The `--resolve-open` readings.
/// * `packets` - Each container's name and packet.
fn round_trip_at_run_time(flags: &str, packets: &[(&str, Vec<u8>)]) {
    let m = runtime(flags);
    let slot = |p: &str| m.parameter(m.top(), &format!("/Span/{p}")).unwrap();
    for (name, bytes) in packets {
        let c = m.container(m.top(), &format!("/Span/{name}")).unwrap();
        let mut scratch = m.scratch();
        let n = m
            .unpack(c, bytes, &mut scratch)
            .unwrap_or_else(|e| panic!("{flags} {name}: {}", m.describe(&e)));
        let mut store = m.store();
        store.commit(&scratch).unwrap();
        for (p, want) in [("A", b'1'), ("D", b'4')] {
            assert_eq!(
                store.get(slot(p)),
                Some(Datum::Int(want.into())),
                "{flags} {name} {p}"
            );
        }
        // Encoding computes the CRC again, from the values alone.
        let mut out = Buffer::with_capacity(16);
        assert_eq!(
            m.pack(n, &store, &mut out).unwrap(),
            &bytes[..],
            "{flags} {name}"
        );
        // A CRC that is one off.
        let mut bad = bytes.clone();
        let at = if name.ends_with("Last") { 5 } else { 3 };
        bad[at] ^= 1;
        let mut scratch = m.scratch();
        let e = m.unpack(c, &bad, &mut scratch).unwrap_err();
        assert!(
            m.describe(&e).contains("Crc"),
            "{flags} {name}: {}",
            m.describe(&e)
        );
    }
}

#[test]
fn the_run_time_codec_leaves_the_field_out_under_exclude_field() {
    round_trip_at_run_time(EXCLUDE, &excluded());
}

#[test]
fn the_run_time_codec_stops_at_the_field_under_to_field() {
    round_trip_at_run_time(TO_FIELD, &to_the_field());
}

/// Checks a generated packet type: that the packet decodes to A to D,
/// encodes as it was, and fails with its CRC one off.
///
/// # Arguments
///
/// * `$t`     - The packet type.
/// * `$bytes` - The packet.
/// * `$last`  - Whether its CRC is last.
macro_rules! generated_round_trip {
    ($t:ty, $bytes:expr, $last:expr) => {{
        let bytes: &[u8] = $bytes;
        let p = <$t>::decode(bytes).unwrap();
        assert_eq!((p.a, p.b, p.c, p.d), (b'1', b'2', b'3', b'4'));
        assert_eq!(p.to_bytes().unwrap(), bytes, stringify!($t));
        let mut bad = bytes.to_vec();
        bad[if $last { 5 } else { 3 }] ^= 1;
        let e = <$t>::decode(&bad).unwrap_err();
        assert_eq!(e.kind(), "BadChecksum", stringify!($t));
    }};
}

#[test]
fn the_generated_rust_leaves_the_field_out_under_exclude_field() {
    use exclude::{EndLast, EndMid, SkipMid, StartLast, StartMid};
    let p = excluded();
    generated_round_trip!(StartMid, &p[0].1, false);
    generated_round_trip!(SkipMid, &p[1].1, false);
    generated_round_trip!(EndMid, &p[2].1, false);
    generated_round_trip!(StartLast, &p[3].1, true);
    generated_round_trip!(EndLast, &p[4].1, true);
}

#[test]
fn the_generated_rust_stops_at_the_field_under_to_field() {
    use to_field::{EndLast, SkipMid, StartLast, StartMid};
    let p = to_the_field();
    generated_round_trip!(StartMid, &p[0].1, false);
    generated_round_trip!(SkipMid, &p[1].1, false);
    generated_round_trip!(StartLast, &p[2].1, true);
    generated_round_trip!(EndLast, &p[3].1, true);
}

/// Runs the mission's Python, generated with a reading, on each packet:
/// it decodes it, encodes what it gave, and decodes it with its CRC one
/// off.
///
/// # Arguments
///
/// * `flags`   - The `--resolve-open` readings.
/// * `packets` - Each container's name and packet.
fn python_round_trip(flags: &'static str, packets: &[(&str, Vec<u8>)]) {
    let mut script = String::from("import sat\npk = sat.pk\n");
    for (name, bytes) in packets {
        let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        let at = if name.ends_with("Last") { 5 } else { 3 };
        script.push_str(&format!(
            r#"data = bytes.fromhex("{hex}")
p = sat.{name}.decode(data)
print("{name}", p.a, p.b, p.c, p.d, p.to_bytes().hex())
bad = bytearray(data)
bad[{at}] ^= 1
try:
    sat.{name}.decode(bytes(bad))
except pk.PacketError as e:
    print("{name}", e.kind)
"#
        ));
    }
    let m = compile_with(&[&doc_for(flags)], &Options::current(flags));
    let code = python::emit(&m, "check-span.xtce").unwrap();
    let Some(out) = support::run_python(&code, &script) else {
        return;
    };
    let mut want = Vec::new();
    for (name, bytes) in packets {
        let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        want.push(format!("{name} 49 50 51 52 {hex}"));
        want.push(format!("{name} BadChecksum"));
    }
    assert_eq!(out.lines().collect::<Vec<_>>(), want, "{flags}");
}

#[test]
fn the_generated_python_leaves_the_field_out_under_exclude_field() {
    python_round_trip(EXCLUDE, &excluded());
}

#[test]
fn the_generated_python_stops_at_the_field_under_to_field() {
    python_round_trip(TO_FIELD, &to_the_field());
}

#[test]
fn the_generated_rust_encodes_the_known_packet() {
    // '1' '2', the CRC of "1234", 5349, then '3' '4'.
    let p = exclude::StartMid {
        a: b'1',
        b: b'2',
        c: b'3',
        d: b'4',
    };
    let want = unhex("313253493334");
    assert_eq!(p.to_bytes().unwrap(), want);
}
