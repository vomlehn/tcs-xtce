//! Tests of the readings of the named checksums on
//! `tests/mission/checksum-readings.xtce`: `checksum-sum` (incomplete
//! 24), `checksum-unix-sum` (ambiguous 115) and `checksum-fletcher`
//! (incomplete 25), each reading in one of three sets, A, B and C, in the
//! run-time codec and in the generated Rust and Python;
//! cpp/tests/checksum_readings_test.c runs the generated C. The Makefile
//! generates the Rust; the Python is generated here. Each value is worked
//! out apart from the runtime, from each algorithm's published
//! definition, over the ASCII digits 123456789, and the published check
//! values among them are noted.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with the readings of set A.
#[path = "mission/checksum_readings_a.rs"]
mod set_a;

/// The mission's Rust, generated with the readings of set B.
#[path = "mission/checksum_readings_b.rs"]
mod set_b;

/// The mission's Rust, generated with the readings of set C.
#[path = "mission/checksum_readings_c.rs"]
mod set_c;

use support::top;
use tcs_xtce::emit::python;
use tcsxtce::packet::Packet;
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{self, Resolutions};
use xtce::{compile_with, Options};

/// The readings of set A: octets, BSD and Fletcher's sums B first, as
/// tcs-xtce 0 read them all.
const SET_A: &str = "check-size:low-bits,checksum-sum:octets,\
                     checksum-unix-sum:bsd,checksum-fletcher:b-first";

/// The readings of set B: ones' complement, System V and RFC 1146's
/// Fletcher, A first.
const SET_B: &str = "checksum-sum:ones-complement,checksum-unix-sum:sysv,\
                     checksum-fletcher:a-first";

/// The readings of set C: octets, BSD and Fletcher's sums B first of
/// little-endian words.
const SET_C: &str = "checksum-sum:octets,checksum-unix-sum:bsd,\
                     checksum-fletcher:b-first-little-endian";

/// The data every container holds before its checksum.
const DIGITS: &[u8] = b"123456789";

/// Each container's checksum under set A, with its field's octets.
const A: [(&str, u64, usize); 5] = [
    // The octets add up to 477, as Jacksum's Sum16 adds them.
    ("Sum16", 0x01dd, 2),
    // GNU sum -r prints 53615.
    ("Unix", 0xd16f, 2),
    // Fletcher-16's published check value.
    ("Fl16", 0x1ede, 2),
    // 16-bit words most significant octet first, the last padded.
    ("Fl32", 0x09df_09d5, 4),
    // Adler-32's published check value (RFC 1950).
    ("Adler", 0x091e_01de, 4),
];

/// Each container's checksum under set B, with its field's octets.
const B: [(&str, u64, usize); 5] = [
    // RFC 1071: the complement of the ones' complement sum of the words,
    // the last octet padded.
    ("Sum16", 0xf62a, 2),
    // GNU sum -s prints 477.
    ("Unix", 0x01dd, 2),
    // RFC 1146: A, then B.
    ("Fl16", 0xde1e, 2),
    ("Fl32", 0x09d5_09df, 4),
    ("Adler", 0x091e_01de, 4),
];

/// Each container's checksum under set C, with its field's octets.
const C: [(&str, u64, usize); 5] = [
    ("Sum16", 0x01dd, 2),
    ("Unix", 0xd16f, 2),
    // Octets are the same in either byte order.
    ("Fl16", 0x1ede, 2),
    // 16-bit words least significant octet first, the last padded.
    ("Fl32", 0xdf09_d509, 4),
    ("Adler", 0x091e_01de, 4),
];

/// A container's packet: the digits and the checksum, big-endian.
///
/// # Arguments
///
/// * `value` - The checksum.
/// * `bytes` - Its field's octets.
///
/// # Returns
///
/// The packet.
fn packet(value: u64, bytes: usize) -> Vec<u8> {
    let mut p = DIGITS.to_vec();
    p.extend_from_slice(&value.to_be_bytes()[8 - bytes..]);
    p
}

/// Gives the mission as a set renames it.
///
/// # Arguments
///
/// * `space` - The SpaceSystem's name: `Sums`, `SumsB` or `SumsC`.
///
/// # Returns
///
/// The document's text.
fn doc(space: &str) -> String {
    std::fs::read_to_string(top().join("tests/mission/checksum-readings.xtce"))
        .unwrap()
        .replace(r#"name="Sums""#, &format!(r#"name="{space}""#))
}

#[test]
fn the_values_are_known_answers() {
    // A few of the values above, worked out apart from the tables: the
    // octets of the digits, their BSD sum, and RFC 1071's sum.
    let total: u64 = DIGITS.iter().map(|&b| u64::from(b)).sum();
    assert_eq!(total, 477);
    let mut bsd = 0u64;
    for &b in DIGITS {
        bsd = ((bsd >> 1) + ((bsd & 1) << 15) + u64::from(b)) & 0xffff;
    }
    assert_eq!(bsd, 53615);
    let mut ones = 0u64;
    for w in DIGITS.chunks(2) {
        let w = u64::from(w[0]) << 8 | w.get(1).map_or(0, |&b| u64::from(b));
        ones += w;
        ones = (ones & 0xffff) + (ones >> 16);
    }
    assert_eq!(!ones & 0xffff, 0xf62a);
}

/// Checks each container of a set in the run-time codec: its packet
/// decodes and encodes as it was, and one with its checksum one off fails.
///
/// # Arguments
///
/// * `space` - The SpaceSystem's name.
/// * `flags` - The set's readings.
/// * `want`  - Each container's checksum.
fn round_trip_at_run_time(
    space: &str,
    flags: &str,
    want: &[(&str, u64, usize)],
) {
    let r = Resolutions::parse(flags.split(',')).unwrap();
    let m = dynxtce::Mission::read_from_with(
        [("checksum-readings.xtce", doc(space).as_bytes())],
        &r,
    )
    .unwrap_or_else(|e| panic!("{flags}: {e}"));
    for &(name, value, bytes) in want {
        let c = m.container(m.top(), &format!("/{space}/{name}")).unwrap();
        let p = packet(value, bytes);
        let mut scratch = m.scratch();
        let n = m
            .unpack(c, &p, &mut scratch)
            .unwrap_or_else(|e| panic!("{space} {name}: {}", m.describe(&e)));
        let mut store = m.store();
        store.commit(&scratch).unwrap();
        let mut out = Buffer::with_capacity(16);
        assert_eq!(m.pack(n, &store, &mut out).unwrap(), &p[..], "{name}");
        let mut bad = p.clone();
        *bad.last_mut().unwrap() ^= 1;
        let mut scratch = m.scratch();
        assert!(m.unpack(c, &bad, &mut scratch).is_err(), "{space} {name}");
    }
}

#[test]
fn the_run_time_codec_computes_each_reading() {
    round_trip_at_run_time("Sums", SET_A, &A);
    round_trip_at_run_time("SumsB", SET_B, &B);
    round_trip_at_run_time("SumsC", SET_C, &C);
}

/// Checks the generated packet types of a set: each packet decodes and
/// encodes as it was, and one with its checksum one off fails with
/// BadChecksum.
///
/// # Arguments
///
/// * `$m`    - The generated module.
/// * `$want` - Each container's checksum.
macro_rules! generated_round_trip {
    ($m:ident, $want:expr, $($t:ident),*) => {{
        let want: &[(&str, u64, usize)] = &$want;
        $(
            let (_, value, bytes) = *want
                .iter()
                .find(|w| w.0 == stringify!($t))
                .unwrap();
            let p = packet(value, bytes);
            let got = $m::$t::decode(&p).unwrap();
            assert_eq!(got.to_bytes().unwrap(), p, stringify!($m $t));
            let mut bad = p.clone();
            *bad.last_mut().unwrap() ^= 1;
            let e = $m::$t::decode(&bad).unwrap_err();
            assert_eq!(e.kind(), "BadChecksum", stringify!($m $t));
        )*
    }};
}

#[test]
fn the_generated_rust_computes_each_reading() {
    generated_round_trip!(set_a, A, Sum16, Unix, Fl16, Fl32, Adler);
    generated_round_trip!(set_b, B, Sum16, Unix, Fl16, Fl32, Adler);
    generated_round_trip!(set_c, C, Sum16, Unix, Fl16, Fl32, Adler);
}

/// Runs the mission's Python, generated with a set's readings, on each
/// packet: it decodes it, encodes what it gave, and decodes it with its
/// checksum one off.
///
/// # Arguments
///
/// * `space` - The SpaceSystem's name.
/// * `flags` - The set's readings.
/// * `want`  - Each container's checksum.
fn python_round_trip(
    space: &str,
    flags: &'static str,
    want: &[(&str, u64, usize)],
) {
    let mut script = String::from("import sat\npk = sat.pk\n");
    let mut expect = Vec::new();
    for &(name, value, bytes) in want {
        let hex: String = packet(value, bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        script.push_str(&format!(
            r#"data = bytes.fromhex("{hex}")
print("{name}", sat.{name}.decode(data).to_bytes().hex())
bad = bytearray(data)
bad[-1] ^= 1
try:
    sat.{name}.decode(bytes(bad))
except pk.PacketError as e:
    print("{name}", e.kind)
"#
        ));
        expect.push(format!("{name} {hex}"));
        expect.push(format!("{name} BadChecksum"));
    }
    let m = compile_with(&[&doc(space)], &Options::current(flags));
    let code = python::emit(&m, "checksum-readings.xtce").unwrap();
    let Some(out) = support::run_python(&code, &script) else {
        return;
    };
    assert_eq!(out.lines().collect::<Vec<_>>(), expect, "{flags}");
}

#[test]
fn the_generated_python_computes_each_reading() {
    python_round_trip("Sums", SET_A, &A);
    python_round_trip("SumsB", SET_B, &B);
    python_round_trip("SumsC", SET_C, &C);
}
