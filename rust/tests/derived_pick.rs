//! Tests of `--resolve-open forward-condition:decode-then-test`
//! (contradictory 17), which tests a derived container's criteria on its
//! own entries once they are decoded, and of `derived-match:most-derived`
//! (undefined 24 and 36), which takes the derived container or
//! meta-command reached through the most derivations: in the run-time
//! codec and in the generated Rust, C and Python, on
//! `tests/mission/derived-pick.xtce`. The Makefile generates its Rust; its
//! C and Python are generated here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with `forward-condition:decode-then-test`
/// and `derived-match:first`.
#[path = "mission/derived_first.rs"]
mod first;

/// The mission's Rust, generated with `forward-condition:decode-then-test`
/// and `derived-match:most-derived`.
#[path = "mission/derived_deepest.rs"]
mod deepest;

use support::{assert_compiles, have_cc, top, unhex};
use tcs_xtce::emit::{c, python};
use tcsxtce::packet::Packet;
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::numbered;
use tcsxtce_parse::dynxtce::{self, Datum, Resolutions};
use tcsxtce_parse::model::Mission;
use tcsxtce_parse::setting::Spelling;
use xtce::{compile_with, try_compile_with, Options};

/// The readings the mission is read with in every test but those of the
/// defaults: decode-then-test, a packet that a container derived from one
/// that isn't abstract matches taken as the derived one, one of
/// derived-match's, the bytes after a packet left, as a packet shorter
/// than the bytes given is (undefined 92), and a value criteria fix filled
/// in when the program leaves it unset (incomplete 7).
const FIRST: &str = "forward-condition:decode-then-test,\
                     non-abstract-base:derived,derived-match:first,\
                     trailing-data:ignore-trailing,\
                     restriction-encode:fill-missing";

/// The same, with derived-match:most-derived.
const DEEPEST: &str = "forward-condition:decode-then-test,\
                       non-abstract-base:derived,derived-match:most-derived,\
                       trailing-data:ignore-trailing,\
                       restriction-encode:fill-missing";

/// The same, with derived-match:runtime-error.
const RUNTIME: &str = "forward-condition:decode-then-test,\
                       non-abstract-base:derived,derived-match:runtime-error,\
                       trailing-data:ignore-trailing,\
                       restriction-encode:fill-missing";

/// Each packet the tests decode, and what each reading gives for it: the
/// canonical text of the packet, with the bytes it takes, or `error` and
/// the kind of the error. Under first, Wide, first in document order,
/// wins wherever Kind is 1 or more; under most-derived, Narrower, two
/// derivations down, beats Wide, and Wide and Narrow tie. Tagged's
/// criteria compare its own Tag; a packet too short for an entry of a
/// container being tried fails with Truncated under both, the
/// restrictive choice, as nothing has decided otherwise yet.
const CASES: [(&str, &str, &str, &str); 9] = [
    // Kind 1, Sub 5, Extra 9: Wide, Narrow and Narrower all hold.
    (
        "010509",
        "Wide{kind=1, w_=5} 2",
        "Narrower{extra=9} 3",
        "error Ambiguous",
    ),
    // Sub 4: Narrower doesn't, and Wide and Narrow are as deep.
    (
        "010409",
        "Wide{kind=1, w_=4} 2",
        "error Ambiguous",
        "error Ambiguous",
    ),
    // Kind 2: Wide alone, but most-derived tries Tagged too, whose T is
    // missing.
    (
        "0209",
        "Wide{kind=2, w_=9} 2",
        "error Truncated",
        "error Truncated",
    ),
    // Tag 7, Tagged's own entry: Tagged, after Wide and Narrow fail.
    (
        "000703",
        "Tagged{kind=0, t=3} 3",
        "Tagged{kind=0, t=3} 3",
        "Tagged{kind=0, t=3} 3",
    ),
    // Tag 6: Tagged is tried and dropped, and Hello, a Message, is
    // tried after.
    ("000603", "Hello{} 1", "Hello{} 1", "Hello{} 1"),
    // Kind 3, W or Tag 7, T missing: first takes Wide without trying
    // Tagged.
    (
        "0307",
        "Wide{kind=3, w_=7} 2",
        "error Truncated",
        "error Truncated",
    ),
    // Too short for Tagged's T, while Tagged is tried.
    (
        "0007",
        "error Truncated",
        "error Truncated",
        "error Truncated",
    ),
    // Too short for Narrower's Extra, and for Tagged's T, while they
    // are tried: first takes Wide and never tries them.
    (
        "0105",
        "Wide{kind=1, w_=5} 2",
        "error Truncated",
        "error Truncated",
    ),
    // Kind 0 and nothing more: Tagged's Tag is missing.
    (
        "00",
        "error Truncated",
        "error Truncated",
        "error Truncated",
    ),
];

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/derived-pick.xtce"))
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

/// Reads the mission into the run-time codec with this version's defaults
/// and some readings.
///
/// # Arguments
///
/// * `flags` - The readings, as `issue:resolution` separated by commas.
///
/// # Returns
///
/// The mission.
fn runtime(flags: &'static str) -> dynxtce::Mission {
    let r = Resolutions::parse(flags.split(',')).unwrap();
    dynxtce::Mission::read_from_with(numbered([doc().as_bytes()]), &r)
        .unwrap_or_else(|e| panic!("{flags}: {e}"))
}

/// Gives what a Rust decoding gives, as [`CASES`] words it.
///
/// # Arguments
///
/// * `got` - The decoding's result: the packet and the bytes it took.
///
/// # Returns
///
/// The text.
fn shown<P: std::fmt::Display>(
    got: tcsxtce::packet::Result<(P, usize)>,
) -> String {
    match got {
        Ok((p, used)) => format!("{p} {used}"),
        Err(e) => format!("error {}", e.kind()),
    }
}

#[test]
fn the_defaults_refuse_both_points() {
    let text = doc();
    let got = match try_compile_with(&[&text], &Options::current("")) {
        Err(e) => e.render(Spelling::CommandLine),
        Ok(_) => panic!("compiled with the defaults"),
    };
    // Tagged's criteria on its own entry, offering decode-then-test.
    assert!(
        got.contains("its RestrictionCriteria compare /Pick/Tag"),
        "{got}"
    );
    assert!(got.contains("forward-condition:reject rejects it"), "{got}");
    assert!(
        got.contains("give --resolve-open forward-condition:decode-then-test"),
        "{got}"
    );
    assert!(!got.contains("given-value"), "{got}");
    // Narrow, which isn't abstract and which Narrower derives from.
    assert!(got.contains("container /Pick/Narrow: it isn't"), "{got}");
    assert!(got.contains("other resolutions, derived, base"), "{got}");
    // With that read, Narrow, which may hold with Wide.
    let got = match try_compile_with(
        &[&text],
        &Options::current("non-abstract-base:derived"),
    ) {
        Err(e) => e.render(Spelling::CommandLine),
        Ok(_) => panic!("compiled with non-abstract-base:derived"),
    };
    assert!(got.contains("container /Pick/Narrow: it and"), "{got}");
    assert!(got.contains("most-derived"), "{got}");
}

#[test]
fn an_include_condition_on_a_later_value_stays_refused() {
    // decode-then-test reads a derived container's criteria alone: an
    // IncludeCondition on a value decoded after it has no reading.
    let text = xtce::mission(
        r#"<ParameterTypeSet><IntegerParameterType name="U8"
        signed="false"><IntegerDataEncoding sizeInBits="8"/>
        </IntegerParameterType></ParameterTypeSet><ParameterSet>
        <Parameter name="A" parameterTypeRef="U8"/>
        <Parameter name="B" parameterTypeRef="U8"/></ParameterSet>
        <ContainerSet><SequenceContainer name="P"><EntryList>
        <ParameterRefEntry parameterRef="A"><IncludeCondition>
        <Comparison parameterRef="B" value="1"/></IncludeCondition>
        </ParameterRefEntry><ParameterRefEntry parameterRef="B"/>
        </EntryList></SequenceContainer></ContainerSet>"#,
        "",
    );
    for flags in ["", "forward-condition:decode-then-test"] {
        let got = match try_compile_with(&[&text], &Options::current(flags)) {
            Err(e) => e.render(Spelling::CommandLine),
            Ok(_) => panic!("{flags}: compiled"),
        };
        assert!(got.contains("tcs-xtce has no reading of it"), "{got}");
        assert!(!got.contains("decode-then-test"), "{got}");
    }
}

#[test]
fn the_run_time_codec_tries_each_candidate() {
    for (flags, col) in [(FIRST, 1), (DEEPEST, 2), (RUNTIME, 3)] {
        let m = runtime(flags);
        let base = m.container(m.top(), "/Pick/Base").unwrap();
        for case in CASES {
            let want = [case.1, case.2, case.3][col - 1];
            let mut scratch = m.scratch();
            let got = match m.unpack(base, &unhex(case.0), &mut scratch) {
                Ok(n) => m.path_of_node(n).to_string(),
                Err(dynxtce::RunError::Packet(p)) => {
                    format!("error {}", p.kind())
                }
                Err(e) => panic!("{flags} {}: {e}", case.0),
            };
            // The packet's name, as the run-time codec gives its path.
            let want = match want.split_once('{') {
                Some((name, _)) => format!("/Pick/{name}"),
                None => want.to_string(),
            };
            assert_eq!(got, want, "{flags} {}", case.0);
        }
    }
}

#[test]
fn the_run_time_codec_tests_own_criteria_after_the_entries() {
    // Decoding Tagged itself tests Tag once it is read, and encoding it
    // writes the 7 its criteria fix.
    let m = runtime(FIRST);
    let tagged = m.container(m.top(), "/Pick/Tagged").unwrap();
    let mut scratch = m.scratch();
    m.unpack(tagged, &unhex("000703"), &mut scratch).unwrap();
    let e = m
        .unpack(tagged, &unhex("000603"), &mut scratch)
        .unwrap_err();
    let got = m.describe(&e);
    assert!(
        got.contains("/Pick/Tagged requires /Pick/Tag == 7"),
        "{got}"
    );
    let mut store = m.store();
    for (p, v) in [("/Pick/Kind", 0), ("/Pick/T", 3)] {
        let slot = m.parameter(m.top(), p).unwrap();
        store.set(slot, Datum::Int(v)).unwrap();
    }
    let mut out = Buffer::with_capacity(8);
    assert_eq!(m.pack(tagged, &store, &mut out).unwrap(), unhex("000703"));
}

#[test]
fn the_generated_rust_tries_each_candidate() {
    for case in CASES {
        let data = unhex(case.0);
        assert_eq!(
            shown(first::BaseKind::decode_prefix(&data)),
            case.1,
            "first {}",
            case.0
        );
        assert_eq!(
            shown(deepest::BaseKind::decode_prefix(&data)),
            case.2,
            "most-derived {}",
            case.0
        );
    }
    // Tagged itself, and its encoding.
    let t = first::Tagged { kind: 0, t: 3 };
    assert_eq!(t.to_bytes().unwrap(), unhex("000703"));
    assert_eq!(first::Tagged::decode(&unhex("000703")).unwrap(), t);
    let e = first::Tagged::decode(&unhex("000603")).unwrap_err();
    assert_eq!(e.kind(), "Mismatch");
    let n = deepest::Narrower { extra: 9 };
    assert_eq!(n.to_bytes().unwrap(), unhex("010509"));
}

#[test]
fn the_generated_python_tries_each_candidate() {
    let script = format!(
        r#"import sat
pk = sat.pk
for h in {:?}:
    try:
        p, used = sat.BaseKind.decode_prefix(bytes.fromhex(h))
        print(p, used)
    except pk.PacketError as e:
        print("error", e.kind)
print(sat.Tagged(kind=0, t=3).to_bytes().hex())
try:
    sat.Tagged.decode(bytes.fromhex("000603"))
except pk.PacketError as e:
    print("error", e.kind)
"#,
        CASES.iter().map(|c| c.0).collect::<Vec<_>>()
    );
    for (flags, col) in [(FIRST, 1), (DEEPEST, 2)] {
        let code =
            python::emit(&generated(flags), "derived-pick.xtce").unwrap();
        let Some(out) = support::run_python(&code, &script) else {
            return;
        };
        let got: Vec<&str> = out.lines().collect();
        let mut want: Vec<&str> = CASES
            .iter()
            .map(|c| if col == 1 { c.1 } else { c.2 })
            .collect();
        want.extend(["000703", "error Mismatch"]);
        assert_eq!(got, want, "{flags}");
    }
}

#[test]
fn the_generated_c_compiles() {
    for flags in [FIRST, DEEPEST, RUNTIME] {
        let code = c::emit(&generated(flags), "derived-pick.xtce", None);
        let code = code.unwrap();
        assert!(code.contains("xtce_pk_reader s"), "{flags}");
        if have_cc() {
            assert_compiles(&code, &["c", "c++"]);
        }
    }
}
