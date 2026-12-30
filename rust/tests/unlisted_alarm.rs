//! Tests of `--resolve-open unlisted-enum-alarm` (undefined 46): the
//! alarm level of an enumeration's raw value that no label lists, which
//! `unlisted-enum:accept` keeps. By default an alarm on a type whose
//! encoding can hold one is refused; under `default-level` such a value
//! takes the alarm's `defaultAlarmLevel`, as tcs-xtce 0 gave it; under a
//! level's name, such as `warning`, it takes that level. The Makefile
//! generates the Rust of `tests/mission/unlisted-alarm.xtce` under
//! `default-level` and `warning`; its Python is generated here.

mod support;

#[path = "mission/unlisted_alarm_default_level.rs"]
mod default_level;

#[path = "mission/unlisted_alarm_warning.rs"]
mod warning;

use std::process::Command;
use tcsxtce::packet::Packet;
use tcsxtce_parse::dynxtce::numbered;
use tcsxtce_parse::dynxtce::{self, Resolutions};

/// The raw values of M each test decodes: OFF, ON and FAIL, then 3 and
/// 255, which no label lists.
const MS: [u8; 5] = [0, 1, 2, 3, 255];

/// The readings `default-level`.
const DEFAULT_LEVEL: &str =
    "unlisted-enum:accept,unlisted-enum-alarm:default-level";

/// The readings `warning`.
const WARNING: &str = "unlisted-enum:accept,unlisted-enum-alarm:warning";

/// M's level for each of [`MS`] under `default-level`: OFF and ON take
/// the defaultAlarmLevel, watch, FAIL its alarm's critical, and the
/// unlisted values watch too.
const WANT_DEFAULT_LEVEL: [&str; 5] =
    ["Watch", "Watch", "Critical", "Watch", "Watch"];

/// M's level for each of [`MS`] under `warning`: the unlisted values
/// take warning, the rest as under `default-level`.
const WANT_WARNING: [&str; 5] =
    ["Watch", "Watch", "Critical", "Warning", "Warning"];

/// The mission's text.
///
/// # Returns
///
/// The document.
fn document() -> String {
    let path = support::top().join("tests/mission/unlisted-alarm.xtce");
    std::fs::read_to_string(path).unwrap()
}

/// Gives the levels a list of expected levels names, as `Vec<String>`.
///
/// # Arguments
///
/// * `want` - The levels.
///
/// # Returns
///
/// The same, owned.
fn owned(want: &[&str]) -> Vec<String> {
    want.iter().map(|s| s.to_string()).collect()
}

/// Reads the mission into the run-time codec and gives M's level for
/// each of [`MS`].
///
/// # Arguments
///
/// * `readings` - The `--resolve-open` value.
///
/// # Returns
///
/// Each level, such as `Watch`.
///
/// # Panics
///
/// If the mission can't be read, a packet unpacked, or M has no level.
fn runtime(readings: &str) -> Vec<String> {
    let r = Resolutions::parse([readings]).unwrap();
    let doc = document();
    let m = dynxtce::Mission::read_from_with(numbered([doc.as_bytes()]), &r)
        .unwrap_or_else(|e| panic!("{readings}: {e}"));
    let p = m.container(m.top(), "/Unlisted/P").unwrap();
    let mut scratch = m.scratch();
    MS.iter()
        .map(|x| {
            m.unpack(p, &[*x], &mut scratch).unwrap();
            let mut got = Vec::new();
            m.alarms(&scratch, |_, _, l| got.push(format!("{:?}", l.unwrap())))
                .unwrap();
            assert_eq!(got.len(), 1, "{readings}: {x}");
            got.remove(0)
        })
        .collect()
}

/// Gives M's level, in the generated Python, for each of [`MS`].
///
/// # Arguments
///
/// * `readings` - The `--resolve-open` value.
///
/// # Returns
///
/// Each level, such as `Watch`, or `None` if there is no `python3`.
///
/// # Panics
///
/// If tcs-xtce fails, or the script does.
fn in_python(readings: &str) -> Option<Vec<String>> {
    let d = tempfile::tempdir().unwrap();
    let mission = d.path().join("unlisted-alarm.xtce");
    std::fs::write(&mission, document()).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_tcs-xtce"))
        .arg(&mission)
        .args(["-", "--lang", "python", "--resolve-open", readings])
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{readings}: {err}");
    let code = String::from_utf8(out.stdout).unwrap();
    let script = format!(
        r#"import sat
for x in {MS:?}:
    ((_, level),) = sat.P.decode(bytes([x])).alarms()
    print(level.name.capitalize())
"#
    );
    let got = support::run_python(&code, &script)?;
    Some(got.lines().map(String::from).collect())
}

#[test]
fn the_generated_rust_gives_unlisted_values_their_reading_s_level() {
    for (i, x) in MS.iter().enumerate() {
        let p = default_level::P::decode(&[*x]).unwrap();
        let mut out =
            tcsxtce::packet::Alarms::<{ default_level::P::ALARMS }>::new();
        p.alarms(&mut out).unwrap();
        let got = format!("{:?}", out.as_slice()[0].level.unwrap());
        assert_eq!(got, WANT_DEFAULT_LEVEL[i], "{x}, default-level");
        let p = warning::P::decode(&[*x]).unwrap();
        let mut out = tcsxtce::packet::Alarms::<{ warning::P::ALARMS }>::new();
        p.alarms(&mut out).unwrap();
        let got = format!("{:?}", out.as_slice()[0].level.unwrap());
        assert_eq!(got, WANT_WARNING[i], "{x}, warning");
    }
}

#[test]
fn the_runtime_codec_gives_unlisted_values_their_reading_s_level() {
    assert_eq!(runtime(DEFAULT_LEVEL), owned(&WANT_DEFAULT_LEVEL));
    assert_eq!(runtime(WARNING), owned(&WANT_WARNING));
}

#[test]
fn the_generated_python_gives_unlisted_values_their_reading_s_level() {
    for (readings, want) in
        [(DEFAULT_LEVEL, WANT_DEFAULT_LEVEL), (WARNING, WANT_WARNING)]
    {
        if let Some(got) = in_python(readings) {
            assert_eq!(got, owned(&want), "{readings}");
        }
    }
}

#[test]
fn every_level_reading_raises_unlisted_values_to_it() {
    for (level, name) in [
        ("watch", "Watch"),
        ("warning", "Warning"),
        ("distress", "Distress"),
        ("critical", "Critical"),
        ("severe", "Severe"),
    ] {
        let readings =
            format!("unlisted-enum:accept,unlisted-enum-alarm:{level}");
        let want = ["Watch", "Watch", "Critical", name, name];
        assert_eq!(runtime(&readings), owned(&want), "{level}");
    }
}

#[test]
fn an_alarm_on_unlisted_values_is_refused_by_default() {
    let doc = document();
    let r = Resolutions::parse(["unlisted-enum:accept"]).unwrap();
    let why = match dynxtce::Mission::read_from_with(
        numbered([doc.as_bytes()]),
        &r,
    ) {
        Ok(_) => panic!("read, but should be refused"),
        Err(e) => e.to_string(),
    };
    assert!(
        why.contains("[\"unlisted-enum-alarm:reject\"]) rejects it"),
        "{why}"
    );
    assert!(why.contains("(undefined 46)"), "{why}");
    assert!(why.contains("/Unlisted/Mode"), "{why}");
    let pins = "unlisted-enum-alarm:tcsxtce-0 or all:tcsxtce-0";
    assert!(why.contains(pins), "{why}");
    // tcs-xtce 0's reading is default-level.
    let pinned = "unlisted-enum:accept,unlisted-enum-alarm:tcsxtce-0";
    assert_eq!(runtime(pinned), owned(&WANT_DEFAULT_LEVEL));
}

#[test]
fn labels_that_list_every_raw_value_are_not_refused() {
    // Two bits, every value labelled: no raw value is unlisted, and the
    // readings agree.
    let doc = document()
        .replace(r#"sizeInBits="8""#, r#"sizeInBits="2""#)
        .replace(
            r#"<Enumeration value="2" label="FAIL"/>"#,
            r#"<Enumeration value="2" label="FAIL"/>
          <Enumeration value="3" label="SPARE"/>"#,
        );
    // The 2 bits leave 6 a byte holds unused, which unused-bits reads.
    let r = Resolutions::parse([
        "all:tcsxtce-0,unlisted-enum:accept,unlisted-enum-alarm:reject",
    ])
    .unwrap();
    dynxtce::Mission::read_from_with(numbered([doc.as_bytes()]), &r)
        .unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn unlisted_values_matter_only_where_unlisted_enum_accept_keeps_them() {
    // Under runtime-error a value no label lists is refused, never
    // reaching an alarm.
    let doc = document();
    let r = Resolutions::parse(["unlisted-enum:runtime-error"]).unwrap();
    dynxtce::Mission::read_from_with(numbered([doc.as_bytes()]), &r)
        .unwrap_or_else(|e| panic!("{e}"));
}
