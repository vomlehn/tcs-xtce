//! Tests what a NUL is when `string-fixed-padding:strip-nul` ends a
//! fixed-size UTF-16 or UTF-32 string at its first one (ambiguous 108),
//! on `tests/mission/nul-width.xtce`: by default the document is refused
//! (`nul-width:reject`), and under `nul-width:whole-character` the NUL
//! is a whole zero code unit, aligned to the code units, when decoding
//! and encoding alike, in the generated Rust and Python and the run-time
//! codec; cpp/tests/nul_width_test.c runs the generated C. The Makefile
//! generates the Rust; the Python is generated here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with `string-fixed-padding:strip-nul`
/// and `nul-width:whole-character`.
#[path = "mission/nul_width.rs"]
mod nul;

use support::top;
use tcs_xtce::emit::python;
use tcsxtce::packet::Packet;
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{self, Datum, Resolutions};
use tcsxtce_parse::model::Error;
use xtce::{compile_with, try_compile_with, Options};

/// The readings the mission is generated and read with.
const FLAGS: &str = "string-fixed-padding:strip-nul,nul-width:whole-character";

/// Packets of container P that decode, each as hexadecimal, with the
/// values of S16, a 3-code-unit UTF-16BE string, and S32, a 2-code-unit
/// UTF-32LE string, that it decodes to; each encodes back to the same
/// bytes. In the second, S16 is U+4100 and B, `41 00 00 42`, whose middle
/// two zero bytes straddle two code units and so end nothing; in the
/// third, each string fills its field.
const GOOD: [(&str, &str, &str); 3] = [
    ("004120ac0000a903000000000000", "A\u{20ac}", "\u{3a9}"),
    ("410000420000a903000000000000", "\u{4100}B", "\u{3a9}"),
    (
        "004120ac0042a9030000a9030000",
        "A\u{20ac}B",
        "\u{3a9}\u{3a9}",
    ),
];

/// A packet whose strings each end at a zero code unit with other bytes
/// after it, which decoding leaves out: it decodes to S16 `A` and S32
/// empty.
const AFTER_NUL: &str = "00410000222200000000a9030000";

/// The packet S16 `A` and S32 empty encode to: each string followed by
/// zeros to its field's end.
const SHORT: &str = "0041000000000000000000000000";

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/nul-width.xtce")).unwrap()
}

/// Turns hexadecimal text into bytes.
///
/// # Arguments
///
/// * `h` - The text, two digits a byte.
///
/// # Returns
///
/// The bytes.
fn bytes(h: &str) -> Vec<u8> {
    support::unhex(h)
}

#[test]
fn strip_nul_in_utf16_and_utf32_is_refused_by_default() {
    // The run-time codec and the generators read the document alike, so
    // this one refusal covers them all.
    let text = doc();
    for opts in [
        Options::current("string-fixed-padding:strip-nul"),
        Options::resolving("string-fixed-padding:strip-nul,nul-width:reject"),
    ] {
        match try_compile_with(&[&text], &opts) {
            Err(Error::Unsupported(m)) => {
                assert!(
                    m.contains(r#"["nul-width:reject"]) rejects it"#),
                    "{m}"
                );
                assert!(m.contains("whole-character"), "{m}");
                assert!(m.contains("ambiguous 108"), "{m}");
            }
            Err(e) => panic!("{}, not Unsupported: {e}", e.class()),
            Ok(_) => panic!("compiled, but nul-width:reject should refuse"),
        }
    }
    let r = Resolutions::parse([
        "string-fixed-padding:strip-nul",
        "nul-width:reject",
    ])
    .unwrap();
    let m = dynxtce::Mission::read_from_with(
        [("nul-width.xtce", text.as_bytes())],
        &r,
    );
    let Err(e) = m else {
        panic!(
            "the run-time codec read it, but nul-width:reject should refuse"
        );
    };
    let got = e.to_string();
    assert!(got.contains(r#"["nul-width:reject"]) rejects it"#), "{got}");
    // tcs-xtce 0's fixed-string:zero took the whole character.
    let o =
        Options::current("string-fixed-padding:strip-nul,nul-width:tcsxtce-0");
    assert!(try_compile_with(&[&text], &o).is_ok());
}

#[test]
fn whole_characters_end_strings_in_the_generated_rust() {
    for (hex, w, d) in GOOD {
        let p = nul::P::decode(&bytes(hex)).unwrap();
        assert_eq!((p.s16.as_str(), p.s32.as_str()), (w, d), "{hex}");
        assert_eq!(p.to_bytes().unwrap(), bytes(hex), "{hex}");
    }
    let p = nul::P::decode(&bytes(AFTER_NUL)).unwrap();
    assert_eq!((p.s16.as_str(), p.s32.as_str()), ("A", ""));
    assert_eq!(p.to_bytes().unwrap(), bytes(SHORT));
}

#[test]
fn whole_characters_end_strings_in_the_generated_python() {
    let mut script = String::from("import sat\n");
    for hex in GOOD.iter().map(|g| g.0).chain([AFTER_NUL]) {
        script.push_str(&format!(
            r#"p = sat.P.decode(bytes.fromhex("{hex}"))
print(ascii(p.s16), ascii(p.s32), p.to_bytes().hex())
"#
        ));
    }
    let m = compile_with(&[&doc()], &Options::current(FLAGS));
    let code = python::emit(&m, "nul-width.xtce").unwrap();
    let Some(out) = support::run_python(&code, &script) else {
        return;
    };
    let want = [
        "'A\\u20ac' '\\u03a9' 004120ac0000a903000000000000",
        "'\\u4100B' '\\u03a9' 410000420000a903000000000000",
        "'A\\u20acB' '\\u03a9\\u03a9' 004120ac0042a9030000a9030000",
        "'A' '' 0041000000000000000000000000",
    ];
    assert_eq!(out.lines().collect::<Vec<_>>(), want);
}

#[test]
fn whole_characters_end_strings_in_the_run_time_codec() {
    let r = Resolutions::parse(FLAGS.split(',')).unwrap();
    let text = doc();
    let m = dynxtce::Mission::read_from_with(
        [("nul-width.xtce", text.as_bytes())],
        &r,
    )
    .unwrap();
    let p = m.container(m.top(), "/Nul/P").unwrap();
    let w = m.parameter(m.top(), "/Nul/S16").unwrap();
    let d = m.parameter(m.top(), "/Nul/S32").unwrap();
    let decoded = |hex: &str| {
        let mut scratch = m.scratch();
        m.unpack(p, &bytes(hex), &mut scratch).unwrap();
        let mut store = m.store();
        store.commit(&scratch).unwrap();
        (
            format!("{:?}", store.get(w).unwrap()),
            format!("{:?}", store.get(d).unwrap()),
        )
    };
    let encoded = |ws: &str, ds: &str| {
        let mut store = m.store();
        store.set(w, Datum::Str(ws)).unwrap();
        store.set(d, Datum::Str(ds)).unwrap();
        let mut out = Buffer::with_capacity(64);
        m.pack(p, &store, &mut out).unwrap().to_vec()
    };
    let text = |s: &str| format!("{:?}", Datum::Str(s));
    for (hex, ws, ds) in GOOD {
        assert_eq!(decoded(hex), (text(ws), text(ds)), "{hex}");
        assert_eq!(encoded(ws, ds), bytes(hex), "{hex}");
    }
    assert_eq!(decoded(AFTER_NUL), (text("A"), text("")));
    assert_eq!(encoded("A", ""), bytes(SHORT));
}
