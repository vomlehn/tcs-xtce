//! Tests of `--resolve-open remainder-reflect` (ambiguous 109), what a
//! CRC's `reflectRemainder="true"` does to its remainder, on
//! `tests/mission/remainder-reflect.xtce`: `bit-reflect`, which reverses
//! its bits, `byte-swap`, which swaps its bytes, and `reject`, which
//! refuses it on a CRC of 2 bits or more. Each is tried in the run-time
//! codec and in the generated Rust and Python;
//! cpp/tests/remainder_reflect_test.c runs the generated C. The Makefile
//! generates the Rust; the Python is generated here. Each CRC was worked
//! out apart from tcs-xtce, by polynomial division.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with `remainder-reflect:bit-reflect`.
#[path = "mission/remainder_reflect_bits.rs"]
mod bits;

/// The mission's Rust, generated with `remainder-reflect:byte-swap`.
#[path = "mission/remainder_reflect_bytes.rs"]
mod bytes;

use support::{top, unhex};
use tcs_xtce::emit::python;
use tcsxtce::packet::Packet;
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{self, Datum, Resolutions};
use xtce::{compile_with, Options};

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/remainder-reflect.xtce"))
        .unwrap()
}

/// Each container's packet under `bit-reflect`: "1234" and its CRC, the
/// remainder's bits reversed before the final XOR.
///
/// # Returns
///
/// Each container's name and packet, in hex.
fn reflected() -> Vec<(&'static str, &'static str)> {
    vec![
        // CRC-32 of "1234".
        ("Crc32", "313233349be3e0a3"),
        ("Crc16", "313233349235"),
        ("Crc24", "31323334c2cb45"),
        ("Crc8", "3132333443"),
    ]
}

/// Each container's packet under `byte-swap`: "1234" and its CRC, the
/// remainder's bytes swapped before the final XOR.
///
/// # Returns
///
/// Each container's name and packet, in hex.
fn swapped() -> Vec<(&'static str, &'static str)> {
    vec![
        ("Crc32", "31323334d9c707c5"),
        // Swapped, 4953, then XORed with 00FF; swapped after the XOR, it
        // would be ac49.
        ("Crc16", "3132333449ac"),
        ("Crc24", "3132333443d3a2"),
        // One byte, left as it is.
        ("Crc8", "31323334c2"),
    ]
}

/// The crc-init reading the mission is read with, as most of its CRCs
/// start from a value other than zero (ambiguous 21).
const CRC_INIT: &str = "crc-init:direct-register";

#[test]
fn reject_refuses_every_crc_of_2_bits_or_more() {
    let got = match xtce::try_compile_with(&[&doc()], &Options::current("")) {
        Err(e) => e.to_string(),
        Ok(_) => panic!("compiled with the defaults"),
    };
    for c in ["Crc32", "Crc16", "Crc24", "Crc8"] {
        assert!(got.contains(&format!("/Rem/{c}")), "{c}: {got}");
    }
    assert!(got.contains("ambiguous 109"), "{got}");
    assert!(
        got.contains("other resolutions, bit-reflect, byte-swap"),
        "{got}"
    );
    // The run-time codec refuses it too.
    assert!(dynxtce::Mission::read_from_with(
        [("remainder-reflect.xtce", doc().as_bytes())],
        &Resolutions::default()
    )
    .is_err());
}

/// A mission of one CRC with `reflectRemainder="true"`, after the bits
/// that make it end on a byte.
///
/// # Arguments
///
/// * `width` - The CRC's width in bits, which its field has too.
///
/// # Returns
///
/// The document's text.
fn one_crc(width: u32) -> String {
    let pad = (8 - width % 8) % 8;
    let (z_type, z_param, z_entry) = if pad == 0 {
        (String::new(), "", "")
    } else {
        (
            format!(
                r#"<IntegerParameterType name="Z" signed="false">
  <IntegerDataEncoding sizeInBits="{pad}"/></IntegerParameterType>"#
            ),
            r#"<Parameter name="Pad" parameterTypeRef="Z"/>"#,
            r#"<ParameterRefEntry parameterRef="Pad"/>"#,
        )
    };
    format!(
        r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
  name="One"><TelemetryMetaData><ParameterTypeSet>
  <IntegerParameterType name="U" signed="false">
  <IntegerDataEncoding sizeInBits="{width}"/></IntegerParameterType>
  <IntegerParameterType name="U8" signed="false">
  <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
  {z_type}</ParameterTypeSet><ParameterSet>
  <Parameter name="A" parameterTypeRef="U8"/>
  <Parameter name="K" parameterTypeRef="U"/>{z_param}</ParameterSet>
  <ContainerSet><SequenceContainer name="P"><BinaryEncoding>
  <ErrorDetectCorrect><CRC width="{width}" parameterRef="K"
  reflectRemainder="true"><Polynomial>01</Polynomial></CRC>
  </ErrorDetectCorrect></BinaryEncoding><EntryList>
  <ParameterRefEntry parameterRef="A"/>{z_entry}
  <ParameterRefEntry parameterRef="K"/></EntryList>
  </SequenceContainer></ContainerSet></TelemetryMetaData></SpaceSystem>"#
    )
}

/// The options of `one_crc`'s mission under a reading: the reading
/// given, and `check-field:raw-bits`, since a CRC field not in whole
/// bytes needs a reading of undefined 75 before its CRC is read.
///
/// # Arguments
///
/// * `flags` - The `--resolve-open` reading, or "" for none.
///
/// # Returns
///
/// The options.
fn crc_options(flags: &'static str) -> Options {
    let mut opts = Options::current("check-field:raw-bits");
    if !flags.is_empty() {
        opts.resolve.push(flags);
    }
    opts
}

#[test]
fn byte_swap_refuses_a_crc_that_isnt_whole_bytes() {
    let opts = crc_options("remainder-reflect:byte-swap");
    for width in [2, 7, 12, 15] {
        let got = match xtce::try_compile_with(&[&one_crc(width)], &opts) {
            Err(e) => e.to_string(),
            Ok(_) => panic!("compiled a {width}-bit CRC under byte-swap"),
        };
        assert!(
            got.contains(&format!("a {width}-bit CRC")),
            "{width}: {got}"
        );
        assert!(got.contains("no bytes to swap"), "{width}: {got}");
        assert!(
            got.contains("remainder-reflect:bit-reflect"),
            "{width}: {got}"
        );
        // bit-reflect reads it.
        let bit = crc_options("remainder-reflect:bit-reflect");
        compile_with(&[&one_crc(width)], &bit);
    }
    // Whole bytes are swapped.
    compile_with(&[&one_crc(16)], &opts);
}

#[test]
fn a_1_bit_crc_is_read_under_every_reading() {
    // Reversed or swapped, one bit is as it was.
    for flags in [
        "",
        "remainder-reflect:bit-reflect",
        "remainder-reflect:byte-swap",
    ] {
        compile_with(&[&one_crc(1)], &crc_options(flags));
    }
}

/// The reading of what Crc32's reflectData="true" does (ambiguous 11),
/// which the Makefile gives the generated Rust and C too.
const DATA_REFLECT: &str = "data-reflect:reflect-bits";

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
    // Crc32 has reflectData="true" (ambiguous 11).
    let r =
        Resolutions::parse(flags.split(',').chain([DATA_REFLECT, CRC_INIT]))
            .unwrap();
    dynxtce::Mission::read_from_with(
        [("remainder-reflect.xtce", doc().as_bytes())],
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
/// * `packets` - Each container's name and packet, in hex.
fn round_trip_at_run_time(flags: &str, packets: &[(&str, &str)]) {
    let m = runtime(flags);
    let slot = |p: &str| m.parameter(m.top(), &format!("/Rem/{p}")).unwrap();
    for (name, hex) in packets {
        let bytes = unhex(hex);
        let c = m.container(m.top(), &format!("/Rem/{name}")).unwrap();
        let mut scratch = m.scratch();
        let n = m
            .unpack(c, &bytes, &mut scratch)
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
        *bad.last_mut().unwrap() ^= 1;
        let mut scratch = m.scratch();
        let e = m.unpack(c, &bad, &mut scratch).unwrap_err();
        assert!(
            m.describe(&e).contains("Sum"),
            "{flags} {name}: {}",
            m.describe(&e)
        );
    }
}

#[test]
fn the_run_time_codec_reverses_the_bits_under_bit_reflect() {
    round_trip_at_run_time("remainder-reflect:bit-reflect", &reflected());
}

#[test]
fn the_run_time_codec_swaps_the_bytes_under_byte_swap() {
    round_trip_at_run_time("remainder-reflect:byte-swap", &swapped());
}

#[test]
fn every_crc_direction_reading_goes_with_byte_swap() {
    // crc-direction says only how the data is taken in; with no
    // direction given, each of its readings takes Crc32's reflectData
    // alone, and byte-swap still swaps the remainder.
    for d in ["cancel", "reflect-once", "direction-wins", "reflect-both"] {
        let flags = format!("remainder-reflect:byte-swap,crc-direction:{d}");
        round_trip_at_run_time(&flags, &swapped());
    }
}

/// Checks a generated packet type: that the packet decodes to A to D,
/// encodes as it was, and fails with its CRC one off.
///
/// # Arguments
///
/// * `$t`   - The packet type.
/// * `$hex` - The packet, in hex.
macro_rules! generated_round_trip {
    ($t:ty, $hex:expr) => {{
        let bytes = unhex($hex);
        let p = <$t>::decode(&bytes).unwrap();
        assert_eq!((p.a, p.b, p.c, p.d), (b'1', b'2', b'3', b'4'));
        assert_eq!(p.to_bytes().unwrap(), bytes, stringify!($t));
        let mut bad = bytes.clone();
        *bad.last_mut().unwrap() ^= 1;
        let e = <$t>::decode(&bad).unwrap_err();
        assert_eq!(e.kind(), "BadChecksum", stringify!($t));
    }};
}

#[test]
fn the_generated_rust_reverses_the_bits_under_bit_reflect() {
    use bits::{Crc16, Crc24, Crc32, Crc8};
    let p = reflected();
    generated_round_trip!(Crc32, p[0].1);
    generated_round_trip!(Crc16, p[1].1);
    generated_round_trip!(Crc24, p[2].1);
    generated_round_trip!(Crc8, p[3].1);
}

#[test]
fn the_generated_rust_swaps_the_bytes_under_byte_swap() {
    use bytes::{Crc16, Crc24, Crc32, Crc8};
    let p = swapped();
    generated_round_trip!(Crc32, p[0].1);
    generated_round_trip!(Crc16, p[1].1);
    generated_round_trip!(Crc24, p[2].1);
    generated_round_trip!(Crc8, p[3].1);
}

/// Runs the mission's Python, generated with a reading, on each packet:
/// it decodes it, encodes what it gave, and decodes it with its CRC one
/// off.
///
/// # Arguments
///
/// * `flags`   - The `--resolve-open` readings.
/// * `packets` - Each container's name and packet, in hex.
fn python_round_trip(flags: &'static str, packets: &[(&str, &str)]) {
    let mut script = String::from("import sat\npk = sat.pk\n");
    for (name, hex) in packets {
        script.push_str(&format!(
            r#"data = bytes.fromhex("{hex}")
p = sat.{name}.decode(data)
print("{name}", p.a, p.b, p.c, p.d, p.to_bytes().hex())
bad = bytearray(data)
bad[-1] ^= 1
try:
    sat.{name}.decode(bytes(bad))
except pk.PacketError as e:
    print("{name}", e.kind)
"#
        ));
    }
    let opts = Options {
        resolve: vec![flags, DATA_REFLECT, CRC_INIT],
        ..Options::current("")
    };
    let m = compile_with(&[&doc()], &opts);
    let code = python::emit(&m, "remainder-reflect.xtce").unwrap();
    let Some(out) = support::run_python(&code, &script) else {
        return;
    };
    let mut want = Vec::new();
    for (name, hex) in packets {
        want.push(format!("{name} 49 50 51 52 {hex}"));
        want.push(format!("{name} BadChecksum"));
    }
    assert_eq!(out.lines().collect::<Vec<_>>(), want, "{flags}");
}

#[test]
fn the_generated_python_reverses_the_bits_under_bit_reflect() {
    python_round_trip("remainder-reflect:bit-reflect", &reflected());
}

#[test]
fn the_generated_python_swaps_the_bytes_under_byte_swap() {
    python_round_trip("remainder-reflect:byte-swap", &swapped());
}
