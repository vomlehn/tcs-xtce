//! Tests of `--resolve-open data-reflect:little-endian` (incomplete 23),
//! under which a CRC's `reflectData="true"` takes its data as
//! little-endian words, and of its settings: `data-reflect-word`, the
//! words (`crc-width` or `whole-data`); `data-reflect-tail`, what is done
//! with bits that don't fill a word (`reject`, `pad-front`, `pad-back` or
//! `leave`); and `data-reflect-direction`, how a `direction` goes with
//! the byte order (`reject` or `independent`). Each reading is tried in
//! the run-time codec and in the generated Rust and Python, on
//! `tests/mission/little-endian-crc.xtce` and
//! `tests/mission/little-endian-tail.xtce`;
//! cpp/tests/little_endian_crc_test.c runs the generated C. The Makefile
//! generates the Rust; the Python is generated here. Each CRC was worked
//! out apart from tcs-xtce, by polynomial division of the bytes as the
//! reading orders them.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with `crc-width` and `pad-front`.
#[path = "mission/little_endian_pad_front.rs"]
mod front;

/// The mission's Rust, generated with `crc-width` and `pad-back`.
#[path = "mission/little_endian_pad_back.rs"]
mod back;

/// The mission's Rust, generated with `whole-data` and `leave`.
#[path = "mission/little_endian_whole_leave.rs"]
mod whole;

/// The tail mission's Rust, generated with `crc-width` and the default
/// `data-reflect-tail:reject`.
#[path = "mission/little_endian_tail.rs"]
mod tail;

use support::{top, unhex};
use tcs_xtce::emit::python;
use tcsxtce::packet::Packet;
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{self, Datum, Resolutions};
use xtce::{try_compile_with, Options};

/// The reading of the InitRemainder FFFF of the documents' CRCs (ambiguous
/// 21), which every read here is given.
const CRC_INIT: &str = "crc-init:direct-register";

/// The readings every mission of the main document is read with:
/// little-endian data, a direction taken as written, and Bits' CRC
/// stopping at its field (undefined 25).
const COMMON: &str = "data-reflect:little-endian,\
                      data-reflect-direction:independent,\
                      check-span:to-field";

/// The readings of the first set: words of the CRC's width, padded at
/// the front.
const FRONT: &str = "data-reflect-word:crc-width,data-reflect-tail:pad-front";

/// The readings of the second set: words of the CRC's width, padded at
/// the back.
const BACK: &str = "data-reflect-word:crc-width,data-reflect-tail:pad-back";

/// The readings of the third set: the whole data one word, bits left
/// over taken as they come.
const WHOLE: &str = "data-reflect-word:whole-data,data-reflect-tail:leave";

/// Reads a mission file.
///
/// # Arguments
///
/// * `name` - Its name in tests/mission.
///
/// # Returns
///
/// The document's text.
fn doc(name: &str) -> String {
    std::fs::read_to_string(top().join("tests/mission").join(name)).unwrap()
}

/// Each container's packet under [`FRONT`], in hex: "1234", "123", "1"
/// with N 5 and P 0, and "12", each with its CRC.
///
/// # Returns
///
/// Each container's name and packet.
fn front_packets() -> Vec<(&'static str, &'static str)> {
    vec![
        // 21 43.
        ("Even", "3132333478b5"),
        // 21, then 3 padded at its front to 00 33, as 33 00.
        ("Odd", "313233e712"),
        // 31, then 0101 padded at its front to 05; CRC F7, then P.
        ("Bits", "315f70"),
        // 21, each byte then reflected: 4C 8C.
        ("Dir", "313205aa"),
    ]
}

/// Each container's packet under [`BACK`], in hex.
///
/// # Returns
///
/// Each container's name and packet.
fn back_packets() -> Vec<(&'static str, &'static str)> {
    vec![
        ("Even", "3132333478b5"),
        // 21, then 3 padded at its back to 33 00, as 00 33.
        ("Odd", "313233b1e4"),
        // 31, then 0101 padded at its back to 50; CRC 5B.
        ("Bits", "3155b0"),
        ("Dir", "313205aa"),
    ]
}

/// Each container's packet under [`WHOLE`], in hex.
///
/// # Returns
///
/// Each container's name and packet.
fn whole_packets() -> Vec<(&'static str, &'static str)> {
    vec![
        // 4321.
        ("Even", "31323334bba8"),
        // 321: whole bytes, nothing left over.
        ("Odd", "31323315ec"),
        // 12 bits, less than the 16-bit word: taken as they come, 31 0101;
        // CRC 54.
        ("Bits", "315540"),
        ("Dir", "313205aa"),
    ]
}

/// Parses `--resolve-open` readings, each list separated by commas.
///
/// # Arguments
///
/// * `flags` - The lists.
///
/// # Returns
///
/// The readings.
fn resolutions(flags: &[&str]) -> Resolutions {
    let all: Vec<&str> = flags
        .iter()
        .flat_map(|f| f.split(','))
        .filter(|f| !f.is_empty())
        .chain([CRC_INIT])
        .collect();
    Resolutions::parse(all).unwrap()
}

/// Reads a document into the run-time codec.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - The `--resolve-open` readings, each list separated by
///             commas.
///
/// # Returns
///
/// The mission.
///
/// # Errors
///
/// Why the run-time codec refused the document, as its error says it.
fn runtime(text: &str, flags: &[&str]) -> Result<dynxtce::Mission, String> {
    dynxtce::Mission::read_from_with(
        [("little-endian.xtce", text.as_bytes())],
        &resolutions(flags),
    )
    .map_err(|e| e.to_string())
}

/// Decodes each packet with the run-time codec, checks its first value,
/// that it encodes as it was, and that one with its CRC wrong fails.
///
/// # Arguments
///
/// * `set`     - The readings of the set.
/// * `packets` - Each container's name and packet, in hex.
fn round_trip_at_run_time(set: &str, packets: &[(&str, &str)]) {
    let m = runtime(&doc("little-endian-crc.xtce"), &[COMMON, set])
        .unwrap_or_else(|e| panic!("{set}: {e}"));
    let a = m.parameter(m.top(), "/Le/A").unwrap();
    for (name, hex) in packets {
        let bytes = unhex(hex);
        let c = m.container(m.top(), &format!("/Le/{name}")).unwrap();
        let mut scratch = m.scratch();
        let n = m
            .unpack(c, &bytes, &mut scratch)
            .unwrap_or_else(|e| panic!("{set} {name}: {}", m.describe(&e)));
        let mut store = m.store();
        store.commit(&scratch).unwrap();
        assert_eq!(store.get(a), Some(Datum::Int(0x31)), "{set} {name}");
        // Encoding computes the CRC again, from the values alone.
        let mut out = Buffer::with_capacity(16);
        assert_eq!(
            m.pack(n, &store, &mut out).unwrap(),
            &bytes[..],
            "{set} {name}"
        );
        // A first byte one off changes the CRC.
        let mut bad = bytes.clone();
        bad[0] ^= 1;
        let mut scratch = m.scratch();
        let e = m.unpack(c, &bad, &mut scratch).unwrap_err();
        assert!(
            m.describe(&e).contains("Sum"),
            "{set} {name}: {}",
            m.describe(&e)
        );
    }
}

#[test]
fn the_run_time_codec_pads_the_front_under_crc_width_and_pad_front() {
    round_trip_at_run_time(FRONT, &front_packets());
}

#[test]
fn the_run_time_codec_pads_the_back_under_crc_width_and_pad_back() {
    round_trip_at_run_time(BACK, &back_packets());
}

#[test]
fn the_run_time_codec_takes_one_word_under_whole_data_and_leave() {
    round_trip_at_run_time(WHOLE, &whole_packets());
}

/// Checks a generated packet type: that the packet decodes to A, which
/// is "1", encodes as it was, and fails with its first byte one off.
///
/// # Arguments
///
/// * `$t`   - The packet type.
/// * `$hex` - The packet, in hex.
macro_rules! generated_round_trip {
    ($t:ty, $hex:expr) => {{
        let bytes = unhex($hex);
        let p = <$t>::decode(&bytes).unwrap();
        assert_eq!(p.a, b'1', stringify!($t));
        assert_eq!(p.to_bytes().unwrap(), bytes, stringify!($t));
        let mut bad = bytes.clone();
        bad[0] ^= 1;
        let e = <$t>::decode(&bad).unwrap_err();
        assert_eq!(e.kind(), "BadChecksum", stringify!($t));
    }};
}

#[test]
fn the_generated_rust_pads_the_front_under_crc_width_and_pad_front() {
    use front::{Bits, Dir, Even, Odd};
    let p = front_packets();
    generated_round_trip!(Even, p[0].1);
    generated_round_trip!(Odd, p[1].1);
    generated_round_trip!(Bits, p[2].1);
    generated_round_trip!(Dir, p[3].1);
}

#[test]
fn the_generated_rust_pads_the_back_under_crc_width_and_pad_back() {
    use back::{Bits, Dir, Even, Odd};
    let p = back_packets();
    generated_round_trip!(Even, p[0].1);
    generated_round_trip!(Odd, p[1].1);
    generated_round_trip!(Bits, p[2].1);
    generated_round_trip!(Dir, p[3].1);
}

#[test]
fn the_generated_rust_takes_one_word_under_whole_data_and_leave() {
    use whole::{Bits, Dir, Even, Odd};
    let p = whole_packets();
    generated_round_trip!(Even, p[0].1);
    generated_round_trip!(Odd, p[1].1);
    generated_round_trip!(Bits, p[2].1);
    generated_round_trip!(Dir, p[3].1);
}

/// Turns comma-separated readings into the options of a compilation,
/// from this version's defaults.
///
/// # Arguments
///
/// * `flags` - The lists of readings.
///
/// # Returns
///
/// The options.
fn options(flags: &[&str]) -> Options {
    let resolve = flags
        .iter()
        .flat_map(|f| f.split(','))
        .filter(|f| !f.is_empty())
        .chain([CRC_INIT])
        .map(|f| &*Box::leak(f.to_string().into_boxed_str()))
        .collect();
    Options {
        resolve,
        ..Options::current("")
    }
}

/// Runs the mission's Python, generated under a set of readings, on each
/// packet: it decodes it, encodes what it gave, and decodes it with its
/// first byte one off.
///
/// # Arguments
///
/// * `set`     - The readings of the set.
/// * `packets` - Each container's name and packet, in hex.
fn python_round_trip(set: &str, packets: &[(&str, &str)]) {
    let mut script = String::from("import sat\npk = sat.pk\n");
    for (name, hex) in packets {
        script.push_str(&format!(
            r#"data = bytes.fromhex("{hex}")
p = sat.{name}.decode(data)
print("{name}", p.a, p.to_bytes().hex())
bad = bytearray(data)
bad[0] ^= 1
try:
    sat.{name}.decode(bytes(bad))
except pk.PacketError as e:
    print("{name}", e.kind)
"#
        ));
    }
    let m = try_compile_with(
        &[&doc("little-endian-crc.xtce")],
        &options(&[COMMON, set]),
    )
    .unwrap_or_else(|e| panic!("{set}: {e}"));
    let code = python::emit(&m, "little-endian-crc.xtce").unwrap();
    let Some(out) = support::run_python(&code, &script) else {
        return;
    };
    let mut want = Vec::new();
    for (name, hex) in packets {
        want.push(format!("{name} 49 {hex}"));
        want.push(format!("{name} BadChecksum"));
    }
    assert_eq!(out.lines().collect::<Vec<_>>(), want, "{set}");
}

#[test]
fn the_generated_python_pads_the_front_under_crc_width_and_pad_front() {
    python_round_trip(FRONT, &front_packets());
}

#[test]
fn the_generated_python_pads_the_back_under_crc_width_and_pad_back() {
    python_round_trip(BACK, &back_packets());
}

#[test]
fn the_generated_python_takes_one_word_under_whole_data_and_leave() {
    python_round_trip(WHOLE, &whole_packets());
}

/// The readings the tail mission is read with: little-endian data in
/// words of the CRC's width, and `data-reflect-tail`'s default.
const TAIL: &str = "data-reflect:little-endian,data-reflect-word:crc-width";

/// Var with one byte, 41: N and S, 01 41, as one 16-bit word, 41 01.
const VAR_1: &str = "014133d3";

/// Var with three bytes, 41 42 43: 03 41 and 42 43, as 41 03 43 42.
const VAR_3: &str = "03414243f5a1";

/// Var with two bytes, 41 42, and a CRC that can't be right: N and S are
/// 24 bits, a 16-bit word and a byte left over.
const VAR_2: &str = "0241420000";

#[test]
fn the_run_time_codec_refuses_a_packet_with_bits_left_over() {
    let m = runtime(&doc("little-endian-tail.xtce"), &[TAIL]).unwrap();
    let c = m.container(m.top(), "/Tail/Var").unwrap();
    let s = m.parameter(m.top(), "/Tail/S").unwrap();
    for hex in [VAR_1, VAR_3] {
        let bytes = unhex(hex);
        let mut scratch = m.scratch();
        let n = m
            .unpack(c, &bytes, &mut scratch)
            .unwrap_or_else(|e| panic!("{hex}: {}", m.describe(&e)));
        let mut store = m.store();
        store.commit(&scratch).unwrap();
        let mut out = Buffer::with_capacity(16);
        assert_eq!(m.pack(n, &store, &mut out).unwrap(), &bytes[..], "{hex}");
    }
    // Decoding: refused before the CRC is compared.
    let mut scratch = m.scratch();
    let e = m.unpack(c, &unhex(VAR_2), &mut scratch).unwrap_err();
    let why = m.describe(&e);
    assert_eq!(
        why,
        part_word("Sum16", |s| format!("Resolutions::parse([\"{s}\"])"))
    );
    // Encoding.
    let mut store = m.store();
    store.set(s, Datum::Binary(b"AB")).unwrap();
    let mut out = Buffer::with_capacity(16);
    let e = m.pack(c, &store, &mut out).unwrap_err();
    assert_eq!(m.describe(&e), why);
}

#[test]
fn the_generated_rust_refuses_a_packet_with_bits_left_over() {
    use tail::Var;
    for hex in [VAR_1, VAR_3] {
        let bytes = unhex(hex);
        let p = Var::decode(&bytes).unwrap();
        assert_eq!(p.to_bytes().unwrap(), bytes, "{hex}");
    }
    let e = Var::decode(&unhex(VAR_2)).unwrap_err();
    assert_eq!(e.kind(), "PartWord");
    let want = part_word("Sum16", |s| format!("--resolve-open {s}"));
    assert_eq!(e.to_string(), want);
    let p = Var { s: b"AB".to_vec() };
    assert_eq!(p.to_bytes().unwrap_err().to_string(), want);
}

/// Gives the message that refuses the packet of `Var` that leaves bits
/// over: 24 bits, not a whole number of 16-bit words.
///
/// # Arguments
///
/// * `field` - The CRC's field, as the message names it.
/// * `spell` - Names a setting, given as `name:reading`, in the terms of
///             the interface the message is for.
///
/// # Returns
///
/// The message.
fn part_word(field: &str, spell: impl Fn(&str) -> String) -> String {
    format!(
        "the CRC in {field} takes its data in little-endian order, 16 bits \
         at a time ({}), but the data it covers is 24 bits long, not a \
         whole number of 16-bit words, and {} refuses the bits left over \
         (incomplete 23): see that the sizes in the packet are right, or \
         take the bits left over with {}, {} or {}",
        spell("data-reflect:little-endian"),
        spell("data-reflect-tail:reject"),
        spell("data-reflect-tail:pad-front"),
        spell("data-reflect-tail:pad-back"),
        spell("data-reflect-tail:leave"),
    )
}

#[test]
fn the_generated_python_refuses_a_packet_with_bits_left_over() {
    let script = format!(
        r#"import sat
pk = sat.pk
for h in ["{VAR_1}", "{VAR_3}"]:
    print(sat.Var.decode(bytes.fromhex(h)).to_bytes().hex())
try:
    sat.Var.decode(bytes.fromhex("{VAR_2}"))
except pk.PacketError as e:
    print(e.kind, e.what[2:])
    print(e)
try:
    sat.Var(s=b"AB").to_bytes()
except pk.PacketError as e:
    print(e)
"#
    );
    let m =
        try_compile_with(&[&doc("little-endian-tail.xtce")], &options(&[TAIL]))
            .unwrap();
    let code = python::emit(&m, "little-endian-tail.xtce").unwrap();
    let Some(out) = support::run_python(&code, &script) else {
        return;
    };
    let want = part_word("Sum16", |s| format!("--resolve-open {s}"));
    assert_eq!(
        out.lines().collect::<Vec<_>>(),
        [VAR_1, VAR_3, "PartWord (24, 16)", &want, &want]
    );
}

/// Reads the main mission, with the readings given and the common ones
/// that aren't replaced, into both the compiler, which every generator
/// uses, and the run-time codec, and checks that both refuse it alike.
///
/// # Arguments
///
/// * `flags` - The readings.
///
/// # Returns
///
/// Why the compiler refused it.
fn refused(flags: &[&str]) -> String {
    let text = doc("little-endian-crc.xtce");
    let why = match try_compile_with(&[&text], &options(flags)) {
        Err(e) => e.to_string(),
        Ok(_) => panic!("{flags:?}: read"),
    };
    let at_run_time = runtime(&text, flags).unwrap_err();
    for line in why.lines().skip(1) {
        assert!(at_run_time.contains(line.trim()), "{at_run_time}");
    }
    why
}

#[test]
fn reject_refuses_each_construct_that_relies_on_the_point() {
    // data-reflect's default, and its pin's reading.
    let why = refused(&[]);
    assert!(why.contains("data-reflect:reject"), "{why}");
    // Little-endian, with no word given: every CRC.
    let why = refused(&["data-reflect:little-endian"]);
    for c in ["Even", "Odd", "Bits", "Dir"] {
        assert!(why.contains(&format!("/Le/{c}")), "{c}: {why}");
    }
    assert!(why.contains("(incomplete 23)"), "{why}");
    assert!(why.contains("data-reflect-word:reject"), "{why}");
    assert!(why.contains("crc-width, whole-data"), "{why}");
    // tcs-xtce 0 had no little-endian reading: its pin rejects too.
    let why = refused(&[
        "data-reflect:little-endian,data-reflect-word:tcsxtce-0",
        "data-reflect-direction:independent,check-span:to-field",
    ]);
    assert!(why.contains("data-reflect-word"), "{why}");
    // A direction: Dir alone.
    let why =
        refused(&["data-reflect:little-endian,check-span:to-field", FRONT]);
    assert!(why.contains("/Le/Dir"), "{why}");
    assert!(!why.contains("/Le/Odd"), "{why}");
    assert!(why.contains("data-reflect-direction:reject"), "{why}");
    // crc-direction's readings are of reflected bits, and don't settle it.
    for d in ["cancel", "reflect-once", "direction-wins"] {
        let flags = format!(
            "data-reflect:little-endian,check-span:to-field,crc-direction:{d}"
        );
        let why = refused(&[&flags, FRONT]);
        assert!(why.contains("data-reflect-direction"), "{d}: {why}");
    }
}

#[test]
fn tail_reject_refuses_data_that_always_leaves_bits_over() {
    // Words of the CRC's width: Odd's 24 bits leave 8 of 16, Bits' 12
    // leave 4 of 8; Even's 32 and Dir's 16 leave none.
    let why = refused(&[COMMON, "data-reflect-word:crc-width"]);
    assert!(why.contains("/Le/Odd"), "{why}");
    assert!(why.contains("covers 24 bits"), "{why}");
    assert!(why.contains("whole number of its 16-bit words"), "{why}");
    assert!(why.contains("/Le/Bits"), "{why}");
    assert!(why.contains("covers 12 bits"), "{why}");
    assert!(why.contains("whole number of its 8-bit words"), "{why}");
    assert!(!why.contains("/Le/Even"), "{why}");
    assert!(!why.contains("/Le/Dir"), "{why}");
    assert!(why.contains("data-reflect-tail:reject"), "{why}");
    assert!(why.contains("pad-front, pad-back, leave"), "{why}");
    // One word of the whole data: only Bits' 12 bits aren't whole bytes.
    let why = refused(&[COMMON, "data-reflect-word:whole-data"]);
    assert!(why.contains("/Le/Bits"), "{why}");
    assert!(why.contains("aren't whole bytes"), "{why}");
    assert!(!why.contains("/Le/Odd"), "{why}");
    // The tail mission's bits vary: it is read, and its packets refused.
    runtime(&doc("little-endian-tail.xtce"), &[TAIL]).unwrap();
}

#[test]
fn crc_width_refuses_a_width_that_isnt_whole_bytes() {
    // A 12-bit CRC, with parameters that fit in its 12 bits (incomplete
    // 26): CRC-12's polynomial, 80F, and all ones to begin.
    let text = doc("little-endian-tail.xtce")
        .replace(r#"width="16""#, r#"width="12""#)
        .replace("<Polynomial>1021<", "<Polynomial>080F<")
        .replace("<InitRemainder>FFFF<", "<InitRemainder>0FFF<")
        .replace(
            r#"name="U16" signed="false">
        <IntegerDataEncoding sizeInBits="16""#,
            r#"name="U16" signed="false">
        <IntegerDataEncoding sizeInBits="12""#,
        );
    // The 12-bit field leaves 4 bits of its last byte unused (undefined
    // 6), and a check field not in whole bytes needs a reading of
    // undefined 75 before crc-width is reached.
    let flags = [TAIL, "unused-bits:unchecked,check-field:raw-bits"];
    let why = match try_compile_with(&[&text], &options(&flags)) {
        Err(e) => e.to_string(),
        Ok(_) => panic!("read a 12-bit CRC under crc-width"),
    };
    assert!(why.contains("a 12-bit CRC"), "{why}");
    assert!(why.contains("no byte order"), "{why}");
    assert!(why.contains("data-reflect-word:whole-data"), "{why}");
    assert!(runtime(&text, &flags).is_err());
    // As one word, it is read.
    let whole = [
        "data-reflect:little-endian,data-reflect-word:whole-data",
        "unused-bits:unchecked,check-span:to-field",
        "check-field:raw-bits",
    ];
    runtime(&text, &whole).unwrap();
}
