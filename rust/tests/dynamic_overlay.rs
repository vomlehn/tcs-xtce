//! Tests of the inclusion of an abstract container others derive from
//! (contradictory 22), which includes every container derived from it
//! whose criteria hold, laid over one another, on
//! `tests/mission/dynamic-overlay.xtce`, the Green Book's pattern with
//! dynamic secondary header matching (660.1-G-2, 6.2.5): in the run-time
//! codec and in the generated Rust, C and Python. The Makefile generates
//! its Rust; its C and Python are generated here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with `derived-match:first`.
#[path = "mission/dynamic_overlay.rs"]
mod over;

use over::{HeaderKind, Housekeeping, Middle, Science};
use support::{assert_compiles, have_cc, top, unhex};
use tcs_xtce::emit::{c, python};
use tcsxtce::packet::Packet;
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::numbered;
use tcsxtce_parse::dynxtce::{self, Datum, Resolutions};
use tcsxtce_parse::model::Mission;
use tcsxtce_parse::setting::Spelling;
use xtce::{compile_with, try_compile_with, Options};

/// The readings the mission is read with, as the Makefile's OVER_RES
/// gives them.
const FLAGS: &str = "derived-match:first";

/// A Middle packet, Id 60: Time1 (Seconds 16, Millis 2) and Coarse
/// (CoarseSeconds 16) both hold, laid over one another, then Level 7.
const MIDDLE: &str = "00013c00000010000207";

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/dynamic-overlay.xtce"))
        .unwrap()
}

/// Compiles the mission with this version's defaults and some readings.
///
/// # Arguments
///
/// * `flags` - The readings, as `issue:resolution` separated by commas.
///
/// # Returns
///
/// The mission.
fn generated(flags: &'static str) -> Mission {
    compile_with(&[&doc()], &Options::current(flags))
}

/// Gives [`MIDDLE`]'s bytes.
///
/// # Returns
///
/// The bytes.
fn middle() -> Vec<u8> {
    unhex(MIDDLE)
}

#[test]
fn the_defaults_take_the_mission_with_no_option() {
    // The Element Description settles contradictory 22, so this version's
    // defaults read the mission, and dynamic-match is no issue.
    if let Err(e) = try_compile_with(&[&doc()], &Options::current("")) {
        panic!("{}", e.render(Spelling::CommandLine));
    }
    let e = Resolutions::parse(["dynamic-match:first"]).unwrap_err();
    assert!(e.to_string().contains("no issue 'dynamic-match'"), "{e}");
}

#[test]
fn the_generated_rust_lays_the_matches_over_one_another() {
    // Id 60: Time1 and Coarse, Seconds and CoarseSeconds in one place.
    let data = middle();
    let (p, used) = Middle::decode_prefix(&data).unwrap();
    assert_eq!(used, 10);
    assert_eq!(
        (p.seconds, p.millis, p.coarse_seconds, p.level),
        (Some(16), Some(2), Some(16), 7)
    );
    assert_eq!((p.seconds2, p.micros), (None, None));
    assert_eq!(p.to_bytes().unwrap(), data);
    // Coarse disagreeing with Time1 where they overlap.
    let bad = Middle {
        coarse_seconds: Some(17),
        ..p.clone()
    };
    assert_eq!(bad.to_bytes().unwrap_err().kind(), "BadOverlay");
    // Id 150: Time2, the larger, and Coarse; the packet goes on after
    // Time2's Micros.
    let data = unhex("000196000000100002000300ff");
    let (s, used) = Science::decode_prefix(&data).unwrap();
    assert_eq!(used, 13);
    assert_eq!(
        (s.seconds2, s.millis2, s.micros, s.coarse_seconds, s.counts),
        (Some(16), Some(2), Some(3), Some(16), 255)
    );
    assert_eq!(s.seconds, None);
    assert_eq!(s.to_bytes().unwrap(), data);
    // Id 5: Time1 alone; and no secondary header.
    let data = unhex("00010500000010000209");
    let (h, _) = Housekeeping::decode_prefix(&data).unwrap();
    assert_eq!((h.seconds, h.coarse_seconds, h.temp), (Some(16), None, 9));
    assert_eq!(h.to_bytes().unwrap(), data);
    let data = unhex("00000509");
    let (h, used) = Housekeeping::decode_prefix(&data).unwrap();
    assert_eq!((h.seconds, used), (None, 4));
    assert_eq!(h.to_bytes().unwrap(), data);
    // Picking the packet from the header.
    let (k, _) = HeaderKind::decode_prefix(&middle()).unwrap();
    assert!(matches!(k, HeaderKind::Middle(_)), "{k:?}");
}

#[test]
fn the_generated_rust_refuses_a_value_left_out() {
    // Id 5: Time1 alone is chosen, and its Seconds and Millis written. A
    // value given for Time2's Seconds, a field of its own, or for Coarse,
    // neither of them chosen, would be lost, which --resolve-open
    // excluded-value:runtime-error, the default, refuses (undefined 97).
    let data = unhex("00010500000010000209");
    let (h, _) = Housekeeping::decode_prefix(&data).unwrap();
    assert_eq!(h.to_bytes().unwrap(), data);
    let bad = Housekeeping {
        seconds2: Some(16),
        ..h.clone()
    };
    let got = bad.to_bytes().unwrap_err();
    assert_eq!(got.kind(), "Excluded");
    assert_eq!(
        got.names(),
        (
            "Seconds",
            "container /Overlay/Time1, derived from abstract container \
             /Overlay/SecondaryHeader, was chosen instead of the one \
             holding it, as its restriction criteria /Overlay/Id < 100 \
             hold"
        )
    );
    let bad = Housekeeping {
        coarse_seconds: Some(16),
        ..h.clone()
    };
    assert_eq!(bad.to_bytes().unwrap_err().names().0, "CoarseSeconds");
    // With no secondary header, none is chosen: the include condition
    // around them refuses it first.
    let bad = Housekeeping {
        sec_hdr_flag: 0,
        ..h
    };
    assert_eq!(bad.to_bytes().unwrap_err().kind(), "Excluded");
}

#[test]
fn the_time_stamps_are_not_packets() {
    // Time1, Time2 and Coarse are reached only as candidates of
    // SecondaryHeader, so the generators and the run-time codec read the
    // mission without leaving anything out.
    let m = generated(FLAGS);
    let keys: Vec<&str> = m
        .nodes
        .iter()
        .map(|n| n.get(&m.recs).key.as_str())
        .collect();
    assert!(!keys.contains(&"/Overlay/Time1"), "{keys:?}");
    assert!(keys.contains(&"/Overlay/Middle"), "{keys:?}");
    let r = runtime();
    assert!(r.container(r.top(), "/Overlay/Time1").is_err());
}

#[test]
fn the_run_time_codec_lays_the_matches_over_one_another() {
    let m = runtime();
    let header = m.container(m.top(), "/Overlay/Header").unwrap();
    let slot = |p: &str| m.parameter(m.top(), &format!("/Overlay/{p}"));
    let slot = |p: &str| slot(p).unwrap();
    for (data, name, params, want) in [
        // Time1 and Coarse, Coarse laid last: Level after Time1.
        (
            MIDDLE,
            "Middle",
            ["Seconds", "Millis", "CoarseSeconds", "Level"],
            ["16", "2", "16", "7"],
        ),
        // Time2, the larger, and Coarse.
        (
            "000196000000100002000300ff",
            "Science",
            ["Seconds", "Micros", "CoarseSeconds", "Counts"],
            ["16", "3", "16", "255"],
        ),
        // Time1 alone.
        (
            "00010500000010000209",
            "Housekeeping",
            ["Seconds", "Millis", "Micros", "Temp"],
            ["16", "2", "-", "9"],
        ),
    ] {
        let bytes = unhex(data);
        let mut scratch = m.scratch();
        let n = m.unpack(header, &bytes, &mut scratch).unwrap();
        assert_eq!(m.path_of_node(n).to_string(), format!("/Overlay/{name}"));
        let mut store = m.store();
        store.commit(&scratch).unwrap();
        let got: Vec<String> = params
            .iter()
            .map(|p| match store.get(slot(p)) {
                Some(Datum::Int(v)) => v.to_string(),
                _ => "-".into(),
            })
            .collect();
        assert_eq!(got, want, "{data}");
        let mut out = Buffer::with_capacity(16);
        assert_eq!(m.pack(n, &store, &mut out).unwrap(), &bytes[..]);
    }
    // Coarse disagreeing with Time1 where they overlap.
    let mut scratch = m.scratch();
    let n = m.unpack(header, &middle(), &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    store.set(slot("CoarseSeconds"), Datum::Int(17)).unwrap();
    let mut out = Buffer::with_capacity(16);
    let e = m.pack(n, &store, &mut out).unwrap_err();
    assert!(m.describe(&e).contains("laid over one another"));
}

/// Reads the mission into the run-time codec with this version's defaults
/// and [`FLAGS`].
///
/// # Returns
///
/// The mission.
fn runtime() -> dynxtce::Mission {
    let r = Resolutions::parse(FLAGS.split(',')).unwrap();
    dynxtce::Mission::read_from_with(numbered([doc().as_bytes()]), &r)
        .unwrap_or_else(|e| panic!("{FLAGS}: {e}"))
}

#[test]
fn the_generated_python_lays_the_matches_over_one_another() {
    let script = format!(
        r#"import sat
pk = sat.pk
p, used = sat.HeaderKind.decode_prefix(bytes.fromhex("{MIDDLE}"))
print(type(p).__name__, used, p.seconds, p.millis, p.coarse_seconds,
      p.level, p.seconds2)
print(p.to_bytes().hex())
p.coarse_seconds = 17
try:
    p.to_bytes()
except pk.PacketError as e:
    print("error", e.kind)
# Id 60: Time2 isn't chosen, and a value given for its Seconds would be
# lost (undefined 97).
p.coarse_seconds = 16
p.seconds2 = 16
try:
    p.to_bytes()
except pk.PacketError as e:
    print("error", e.kind, e.what[0], "Time1, derived" in str(e))
"#
    );
    let code = python::emit(&generated(FLAGS), "dynamic-overlay.xtce");
    let Some(out) = support::run_python(&code.unwrap(), &script) else {
        return;
    };
    let got: Vec<&str> = out.lines().collect();
    assert_eq!(
        got,
        [
            "Middle 10 16 2 16 7 None",
            MIDDLE,
            "error BadOverlay",
            "error Excluded Seconds True"
        ]
    );
}

#[test]
fn the_generated_c_compiles() {
    let code = c::emit(&generated(FLAGS), "dynamic-overlay.xtce", None);
    let code = code.unwrap();
    assert!(code.contains("xtce_pk_write_overlay_open"));
    // A value given for a container not chosen is refused (undefined 97).
    assert!(code.contains("XTCE_PK_EXCLUDED, \"Seconds\""), "{code}");
    if have_cc() {
        assert_compiles(&code, &["c", "c++"]);
    }
}
