//! Tests of `--resolve-open forward-argument-condition:given-value`
//! (contradictory 79), on `tests/mission/forward-given.xtce`: a command
//! argument's IncludeCondition that compares an argument whose entry comes
//! after it tests, when the command is built, the value the program gives, and
//! decoding such a command fails with Undecodable, in the run-time codec and in
//! the generated Rust and Python; cpp/tests/forward_given_test.c runs the
//! generated C. The Makefile generates the Rust; the Python is generated here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with
/// `forward-argument-condition:given-value`.
#[path = "mission/forward_given.rs"]
mod fwd;

use support::{top, unhex};
use tcs_xtce::emit::python;
use tcsxtce::packet::Packet;
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{self, Datum, Resolutions};
use tcsxtce_parse::setting::Spelling;
use xtce::{compile_with, try_compile_with, Options};

/// The readings the mission is read with: given-value, and an argument
/// the program gives no value sent as zero (undefined 37).
const GIVEN: &str =
    "forward-argument-condition:given-value,argument-no-value:zero";

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/forward-given.xtce"))
        .unwrap()
}

/// Reads the mission into the run-time codec with a reading.
///
/// # Arguments
///
/// * `flags` - The readings, as `issue:resolution` separated by commas.
///
/// # Returns
///
/// The mission.
fn runtime(flags: &str) -> dynxtce::Mission {
    let r = Resolutions::parse(flags.split(',')).unwrap();
    dynxtce::Mission::read_from_with(
        [("forward-given.xtce", doc().as_bytes())],
        &r,
    )
    .unwrap_or_else(|e| panic!("{flags}: {e}"))
}

/// Packs a command in the run-time codec.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `name` - The meta-command's path.
/// * `args` - Each argument given and its value.
///
/// # Returns
///
/// The bytes, as hex, or `error` and the kind of the error.
fn pack(m: &dynxtce::Mission, name: &str, args: &[(&str, i128)]) -> String {
    let cmd = m.meta_command(m.top(), name).unwrap();
    let mut store = m.store();
    for (a, v) in args {
        store
            .set(m.argument(cmd, a).unwrap(), Datum::Int(*v))
            .unwrap();
    }
    let mut out = Buffer::with_capacity(4);
    match m.pack(cmd, &store, &mut out) {
        Ok(b) => b.iter().map(|x| format!("{x:02x}")).collect(),
        Err(dynxtce::RunError::Packet(e)) => format!("error {}", e.kind()),
        Err(e) => panic!("{name}: {e}"),
    }
}

/// Unpacks a command in the run-time codec.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `name`  - The meta-command's path.
/// * `bytes` - The packet, as hex.
///
/// # Returns
///
/// `ok`, or `error`, the kind of the error and its message.
fn unpack(m: &dynxtce::Mission, name: &str, bytes: &str) -> String {
    let cmd = m.meta_command(m.top(), name).unwrap();
    let mut scratch = m.scratch();
    match m.unpack(cmd, &unhex(bytes), &mut scratch) {
        Ok(_) => "ok".into(),
        Err(e @ dynxtce::RunError::Packet(_)) => {
            let dynxtce::RunError::Packet(p) = &e else {
                unreachable!("a Packet error")
            };
            format!("error {}: {}", p.kind(), m.describe(&e))
        }
        Err(e) => panic!("{name}: {e}"),
    }
}

#[test]
fn the_default_refuses_it_naming_given_value() {
    let flags = "argument-no-value:zero";
    let got = match try_compile_with(&[&doc()], &Options::current(flags)) {
        Err(e) => e.render(Spelling::CommandLine),
        Ok(_) => panic!("{flags}: compiled"),
    };
    assert!(got.contains("meta-command /Fwd/Set"), "{got}");
    assert!(
        got.contains(
            "compares argument 'Mode', whose entry comes after it in \
             the command"
        ),
        "{got}"
    );
    assert!(
        got.contains(
            "--resolve-open forward-argument-condition:reject rejects it"
        ),
        "{got}"
    );
    assert!(
        got.contains(
            "forward-argument-condition its other resolution, given-value"
        ),
        "{got}"
    );
    assert!(!got.contains("not decoded before it"), "{got}");
    assert!(!got.contains("decode-then-test"), "{got}");
}

#[test]
fn the_run_time_codec_builds_but_does_not_decode() {
    let m = runtime(GIVEN);
    let set = "/Fwd/Set";
    assert_eq!(pack(&m, set, &[("Mode", 2), ("Payload", 7)]), "0702");
    assert_eq!(pack(&m, set, &[("Mode", 1)]), "01");
    assert_eq!(
        pack(&m, set, &[("Mode", 1), ("Payload", 7)]),
        "error Excluded"
    );
    for bytes in ["0702", "01"] {
        let got = unpack(&m, set, bytes);
        assert!(got.starts_with("error Undecodable: /Fwd/Set"), "{got}");
        assert!(got.contains("Mode == 2"), "{got}");
        assert!(
            got.contains("forward-argument-condition:given-value"),
            "{got}"
        );
    }
    let cmd = m.meta_command(m.top(), set).unwrap();
    let mut scratch = m.scratch();
    match m.measure(cmd, &unhex("0702"), &mut scratch) {
        Err(dynxtce::RunError::Packet(p)) => {
            assert_eq!(p.kind(), "Undecodable")
        }
        got => panic!("measured {got:?}"),
    }
    // Back's condition compares a Mode encoded before it.
    let back = "/Fwd/Back";
    assert_eq!(pack(&m, back, &[("Mode", 1)]), "01");
    assert_eq!(pack(&m, back, &[("Mode", 2), ("Payload", 7)]), "0207");
    assert_eq!(unpack(&m, back, "0207"), "ok");
    assert_eq!(unpack(&m, back, "01"), "ok");
}

#[test]
fn the_generated_rust_builds_but_does_not_decode() {
    let p = fwd::Set {
        payload: Some(7),
        mode: 2,
    };
    assert_eq!(p.to_bytes().unwrap(), unhex("0702"));
    let p = fwd::Set {
        payload: None,
        mode: 1,
    };
    assert_eq!(p.to_bytes().unwrap(), unhex("01"));
    let p = fwd::Set {
        payload: Some(7),
        mode: 1,
    };
    assert_eq!(p.to_bytes().unwrap_err().kind(), "Excluded");
    for bytes in ["0702", "01"] {
        let e = fwd::Set::decode(&unhex(bytes)).unwrap_err();
        assert_eq!(e.kind(), "Undecodable", "{bytes}");
        assert_eq!(e.names(), ("/Fwd/Set", "/Fwd/Set#Mode == 2"), "{bytes}");
    }
    let b = fwd::Back {
        mode: 2,
        payload: Some(7),
    };
    assert_eq!(b.to_bytes().unwrap(), unhex("0207"));
    assert_eq!(fwd::Back::decode(&unhex("0207")).unwrap(), b);
}

#[test]
fn the_generated_python_builds_but_does_not_decode() {
    let script = r#"import sat
pk = sat.pk
def attempt(f):
    try:
        return f()
    except pk.PacketError as e:
        return "error " + e.kind
print(attempt(lambda: sat.Set(payload=7, mode=2).to_bytes().hex()))
print(attempt(lambda: sat.Set(mode=1).to_bytes().hex()))
print(attempt(lambda: sat.Set(payload=7, mode=1).to_bytes().hex()))
print(attempt(lambda: sat.Set.decode(bytes.fromhex("0702"))))
print(attempt(lambda: sat.Set.decode(bytes.fromhex("01"))))
print(attempt(lambda: sat.Back(mode=2, payload=7).to_bytes().hex()))
print(attempt(lambda: sat.Back.decode(bytes.fromhex("0207")).payload))
"#;
    let m = compile_with(&[&doc()], &Options::current(GIVEN));
    let code = python::emit(&m, "forward-given.xtce").unwrap();
    let Some(out) = support::run_python(&code, script) else {
        return;
    };
    let want = [
        "0702",
        "01",
        "error Excluded",
        "error Undecodable",
        "error Undecodable",
        "0207",
        "7",
    ];
    assert_eq!(out.lines().collect::<Vec<_>>(), want);
}
