//! Tests of the space left after a string within the size another value
//! gives it (undefined 6), on `tests/mission/string-leftover.xtce`:
//! `--resolve-open unused-bits:reject` refuses the mission; under
//! `unused-bits:unchecked` decoding ignores the space, and under
//! `unused-bits:must-be-zero` it fails with `Unused` unless the space is
//! zero, in the generated Rust and Python and the run-time codec; and
//! encoding writes zeros there. cpp/tests/string_leftover_test.c runs the
//! generated C. The Makefile generates the Rust; the Python is generated
//! here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with `unused-bits:unchecked`.
#[path = "mission/string_leftover_unchecked.rs"]
mod unchecked;

/// The mission's Rust, generated with `unused-bits:must-be-zero`.
#[path = "mission/string_leftover_zero.rs"]
mod zero;

use support::top;
use tcs_xtce::emit::python;
use tcsxtce::packet::Packet;
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{self, Resolutions};
use tcsxtce_parse::model::Error;
use xtce::{compile_with, try_compile_with, Options};

/// The readings the mission needs besides `unused-bits`.
const SIZES: &str = "string-sizes:tag-or-terminator,\
                     string-size-includes:counted-in,size-tag-unit:bytes";

/// The readings with `unused-bits:unchecked`.
const UNCHECKED: &str = "string-sizes:tag-or-terminator,\
                         string-size-includes:counted-in,\
                         size-tag-unit:bytes,unused-bits:unchecked";

/// The readings with `unused-bits:must-be-zero`.
const ZERO: &str = "string-sizes:tag-or-terminator,\
                    string-size-includes:counted-in,size-tag-unit:bytes,\
                    unused-bits:must-be-zero";

/// P with N and M 4, S "ab" and T "cd", and Z 127: one zero byte left
/// after S's terminator, and one after T's characters.
const GOOD: [u8; 11] = [4, b'a', b'b', 0, 0, 4, 2, b'c', b'd', 0, 127];

/// Gives GOOD with a byte left after S's terminator, then one after T's
/// characters, not zero.
///
/// # Returns
///
/// The two packets.
fn bad() -> [[u8; 11]; 2] {
    let mut s = GOOD;
    s[4] = 1;
    let mut t = GOOD;
    t[9] = 1;
    [s, t]
}

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/string-leftover.xtce"))
        .unwrap()
}

#[test]
fn reject_refuses_space_left_after_a_string() {
    let flags = format!("{SIZES},unused-bits:reject").leak();
    match try_compile_with(&[&doc()], &Options::current(flags)) {
        Err(Error::Unsupported(m)) => {
            let m: String = m.into();
            assert!(m.contains("unused-bits"), "{m}");
            assert!(m.contains("space left after a string"), "{m}");
        }
        Err(e) => panic!("{}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("compiled, but should be refused"),
    }
}

#[test]
fn reject_leaves_a_size_that_leaves_no_space_alone() {
    // A size of at most one byte holds the terminator, or one character
    // that fills it, with nothing left over.
    let one = doc()
        .replace(
            r#"<Variable maxSizeInBits="64">
            <DynamicValue>
              <ParameterInstanceRef parameterRef="N"/>"#,
            r#"<Variable maxSizeInBits="8">
            <DynamicValue>
              <ParameterInstanceRef parameterRef="N"/>"#,
        )
        .replace(
            r#"<ParameterRefEntry parameterRef="M"/>
          <ParameterRefEntry parameterRef="T"/>"#,
            "",
        );
    assert!(one.contains(r#"maxSizeInBits="8""#));
    let flags = format!("{SIZES},unused-bits:reject").leak();
    try_compile_with(&[&one], &Options::current(flags))
        .unwrap_or_else(|e| panic!("{}: {e}", e.class()));
}

/// Checks the Rust generated under one reading: GOOD decodes and encodes
/// back, and each of [`bad`] decodes, or fails with `Unused` when the
/// reading checks the space.
///
/// # Arguments
///
/// * `$m`      - The module of the generated Rust.
/// * `$checks` - Whether the reading checks the space.
macro_rules! check_rust {
    ($m:ident, $checks:expr) => {
        let p = $m::P::decode(&GOOD).unwrap();
        assert_eq!((p.s.as_str(), p.t.as_str(), p.z), ("ab", "cd", 127));
        assert_eq!(p.to_bytes().unwrap(), GOOD);
        for b in bad() {
            match $m::P::decode(&b) {
                Ok(_) => assert!(!$checks, "{b:?}"),
                Err(e) => {
                    assert!($checks, "{b:?}: {e}");
                    assert_eq!(e.kind(), "Unused", "{b:?}");
                }
            }
        }
    };
}

#[test]
fn the_generated_rust_checks_the_space_as_asked() {
    check_rust!(unchecked, false);
    check_rust!(zero, true);
}

#[test]
fn the_generated_python_checks_the_space_as_asked() {
    let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect();
    let packets: Vec<String> = std::iter::once(GOOD)
        .chain(bad())
        .map(|b| hex(&b))
        .collect();
    let mut script = String::from("import sat\npk = sat.pk\n");
    for h in &packets {
        script.push_str(&format!(
            r#"try:
    p = sat.P.decode(bytes.fromhex("{h}"))
    print(p.s, p.t, p.z, p.to_bytes().hex())
except pk.PacketError as e:
    print(e.kind)
"#
        ));
    }
    for (flags, checks) in [(UNCHECKED, false), (ZERO, true)] {
        let m = compile_with(&[&doc()], &Options::current(flags));
        let code = python::emit(&m, "string-leftover.xtce").unwrap();
        let Some(out) = support::run_python(&code, &script) else {
            return;
        };
        let ok = format!("ab cd 127 {}", packets[0]);
        let bad = if checks { "Unused" } else { ok.as_str() };
        assert_eq!(out.lines().collect::<Vec<_>>(), [&ok, bad, bad], "{flags}");
    }
}

#[test]
fn the_run_time_codec_checks_the_space_as_asked() {
    for (flags, checks) in [(UNCHECKED, false), (ZERO, true)] {
        let r = Resolutions::parse(flags.split(',')).unwrap();
        let m = dynxtce::Mission::read_from_with(
            [("string-leftover.xtce", doc().as_bytes())],
            &r,
        )
        .unwrap();
        let p = m.container(m.top(), "/Left/P").unwrap();
        let mut scratch = m.scratch();
        m.unpack(p, &GOOD, &mut scratch).unwrap();
        let mut store = m.store();
        store.commit(&scratch).unwrap();
        let got: Vec<String> = ["/Left/S", "/Left/T"]
            .iter()
            .map(|n| {
                let slot = m.parameter(m.top(), n).unwrap();
                format!("{:?}", store.get(slot).unwrap())
            })
            .collect();
        assert_eq!(got, [r#"Str("ab")"#, r#"Str("cd")"#], "{flags}");
        let mut out = Buffer::with_capacity(16);
        assert_eq!(m.pack(p, &store, &mut out).unwrap(), GOOD, "{flags}");
        for b in bad() {
            let mut scratch = m.scratch();
            match m.unpack(p, &b, &mut scratch) {
                Ok(_) => assert!(!checks, "{flags}: {b:?}"),
                Err(dynxtce::RunError::Packet(e)) => {
                    assert!(checks, "{flags}: {b:?}: {e:?}");
                    assert_eq!(e.error.kind(), "Unused", "{b:?}");
                }
                Err(e) => panic!("{flags}: {b:?}: {e:?}"),
            }
        }
    }
}

/// The mission with S's size given in bits by N itself, with no
/// LinearAdjustment, and ended by a line feed, 0A, and without M and T:
/// P is then N, S and Z.
///
/// # Returns
///
/// The document.
fn in_bits() -> String {
    let text = doc()
        .replace(
            r#"<ParameterInstanceRef parameterRef="N"/>
              <LinearAdjustment slope="8"/>"#,
            r#"<ParameterInstanceRef parameterRef="N"/>"#,
        )
        .replace(
            "<TerminationChar>00</TerminationChar>",
            "<TerminationChar>0A</TerminationChar>",
        )
        .replace(
            r#"<ParameterRefEntry parameterRef="M"/>
          <ParameterRefEntry parameterRef="T"/>"#,
            "",
        );
    assert!(text.contains("0A</TerminationChar>"));
    assert!(!text.contains(
        r#"parameterRef="T"/>
          <ParameterRefEntry"#
    ));
    text
}

/// P of [`in_bits`] with N 32, a 4-byte allocation, holding S "ab", its
/// line feed and one zero byte, then Z 7.
const IN_BITS: [u8; 6] = [0x20, b'a', b'b', 0x0a, 0x00, 0x07];

#[test]
fn a_dynamic_value_gives_the_whole_allocation() {
    // The size N gives, 32 bits, is S's whole allocation: its
    // characters, its terminator and a zero byte left over, under
    // string-size-includes:counted-in.
    let doc = in_bits();
    let r = Resolutions::parse(UNCHECKED.split(',')).unwrap();
    let m = dynxtce::Mission::read_from_with(
        [("string-leftover.xtce", doc.as_bytes())],
        &r,
    )
    .unwrap();
    let p = m.container(m.top(), "/Left/P").unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, &IN_BITS, &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let slot = m.parameter(m.top(), "/Left/S").unwrap();
    assert_eq!(format!("{:?}", store.get(slot).unwrap()), r#"Str("ab")"#);
    let mut out = Buffer::with_capacity(16);
    assert_eq!(m.pack(p, &store, &mut out).unwrap(), IN_BITS);
    let script = r#"import sat
p = sat.P(n=32, s="ab", z=7)
print(p.to_bytes().hex())
print(sat.P.decode(p.to_bytes()).s)
"#;
    let g = compile_with(&[&doc], &Options::current(UNCHECKED));
    let code = python::emit(&g, "string-leftover.xtce").unwrap();
    if let Some(out) = support::run_python(&code, script) {
        assert_eq!(out.lines().collect::<Vec<_>>(), ["2061620a0007", "ab"]);
    }
}

#[test]
fn counted_apart_is_refused_with_an_allocation() {
    // The size N gives is S's and T's whole allocation, and counted-apart
    // would put the terminator or the size tag outside it: the parser,
    // which the generators read through, and the run-time codec refuse
    // it, whatever unused-bits says.
    for unused in ["unchecked", "must-be-zero", "reject"] {
        let flags = format!(
            "string-sizes:tag-or-terminator,\
             string-size-includes:counted-apart,size-tag-unit:bytes,\
             unused-bits:{unused}"
        )
        .leak();
        let parsed = match try_compile_with(&[&doc()], &Options::current(flags))
        {
            Err(Error::Unsupported(m)) => m.into(),
            Err(e) => panic!("{}, not Unsupported: {e}", e.class()),
            Ok(_) => panic!("{flags}: compiled, but should be refused"),
        };
        let r = Resolutions::parse(flags.split(',')).unwrap();
        let codec = match dynxtce::Mission::read_from_with(
            [("string-leftover.xtce", doc().as_bytes())],
            &r,
        ) {
            Ok(_) => panic!("{flags}: the run-time codec took it"),
            Err(e) => e.to_string(),
        };
        for got in [parsed, codec] {
            let got: String = got;
            assert!(got.contains("whole allocation"), "{got}");
            assert!(got.contains("counted-apart puts the"), "{got}");
            assert!(got.contains("string-size-includes:counted-in"), "{got}");
        }
    }
}

/// [`in_bits`]'s mission with S's size given by a DiscreteLookupList
/// rather than a DynamicValue: 32 bits where N is 1, else none.
///
/// # Returns
///
/// The document.
fn by_lookup() -> String {
    let text = in_bits().replace(
        r#"<DynamicValue>
              <ParameterInstanceRef parameterRef="N"/>
            </DynamicValue>"#,
        r#"<DiscreteLookupList defaultValue="0">
              <DiscreteLookup value="32">
                <Comparison parameterRef="N" value="1"/>
              </DiscreteLookup>
            </DiscreteLookupList>"#,
    );
    assert!(text.contains("<DiscreteLookup value"), "{text}");
    text
}

#[test]
fn a_lookup_gives_the_whole_allocation_and_refuses_counted_apart() {
    // As a DynamicValue's: where N is 1 the lookup gives S a 32-bit
    // allocation, holding "a", its line feed and two zero bytes, under
    // counted-in; counted-apart, which would put the terminator beyond
    // it, is refused by the parser and the run-time codec.
    let doc = by_lookup();
    let want = [0x01, b'a', 0x0a, 0x00, 0x00, 0x07];
    let r = Resolutions::parse(UNCHECKED.split(',')).unwrap();
    let m = dynxtce::Mission::read_from_with(
        [("string-leftover.xtce", doc.as_bytes())],
        &r,
    )
    .unwrap();
    let p = m.container(m.top(), "/Left/P").unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, &want, &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let slot = m.parameter(m.top(), "/Left/S").unwrap();
    assert_eq!(format!("{:?}", store.get(slot).unwrap()), r#"Str("a")"#);
    let mut out = Buffer::with_capacity(16);
    assert_eq!(m.pack(p, &store, &mut out).unwrap(), want);
    let flags = "string-sizes:tag-or-terminator,\
                 string-size-includes:counted-apart,size-tag-unit:bytes,\
                 unused-bits:unchecked";
    let parsed = match try_compile_with(&[&doc], &Options::current(flags)) {
        Err(Error::Unsupported(m)) => m.into(),
        Err(e) => panic!("{}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("compiled, but should be refused"),
    };
    let r = Resolutions::parse(flags.split(',')).unwrap();
    let codec = match dynxtce::Mission::read_from_with(
        [("string-leftover.xtce", doc.as_bytes())],
        &r,
    ) {
        Ok(_) => panic!("the run-time codec took it"),
        Err(e) => e.to_string(),
    };
    for got in [parsed, codec] {
        let got: String = got;
        assert!(got.contains("whole allocation"), "{got}");
        assert!(got.contains("DiscreteLookupList"), "{got}");
        assert!(got.contains("string-size-includes:counted-in"), "{got}");
    }
}
