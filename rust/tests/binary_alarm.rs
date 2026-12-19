//! Tests the alarm of a binary parameter, on
//! `tests/mission/binary-alarm.xtce`, in the generated Rust, C and Python.
//! The generated Rust once failed to compile (E0507): it moved the binary
//! value, a `Vec<u8>`, out of the decoded packet to find its alarm's
//! level, rather than lending it. The Makefile generates the Rust, with
//! dynamic allocations and without; the C, which is checked to compile,
//! and the Python are generated here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with dynamic allocations: B is a
/// `Vec<u8>`.
#[path = "mission/binary_alarm.rs"]
mod ba;

/// The mission's Rust, generated without dynamic allocations: B is
/// fixed-capacity bytes.
#[path = "mission/binary_alarm_fixed.rs"]
mod ba_fixed;

use support::{assert_compiles, have_cc, top};
use tcs_xtce::emit::{c, python};
use tcsxtce::packet::{AlarmLevel, Alarms, Packet};
use xtce::{compile_with, Options};

/// The packets tried: S, then B's two bytes.
const PACKETS: [[u8; 3]; 3] = [[0, 0xab, 0xcd], [1, 0xab, 0xcd], [2, 0, 0]];

/// B's alarm level in each of [`PACKETS`]: normal where S is 0, warning
/// where it is 1, critical where it is 2.
const LEVELS: [&str; 3] = ["Normal", "Warning", "Critical"];

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/binary-alarm.xtce"))
        .unwrap()
}

/// Gives the level of the one alarm a decoded packet gives.
///
/// # Arguments
///
/// * `alarms` - The alarms the packet gave.
///
/// # Returns
///
/// The level, as its name.
fn level_of<const N: usize>(alarms: &Alarms<N>) -> String {
    let got = alarms.as_slice();
    assert_eq!(got.len(), 1);
    let level: Option<AlarmLevel> = got[0].level;
    format!("{:?}", level.unwrap())
}

#[test]
fn the_generated_rust_gives_the_binary_values_alarm() {
    let got: Vec<String> = PACKETS
        .iter()
        .map(|data| {
            let p = ba::P::decode(data).unwrap();
            assert_eq!(p.b, data[1..]);
            let mut out = Alarms::<{ ba::P::ALARMS }>::new();
            p.alarms(&mut out);
            level_of(&out)
        })
        .collect();
    assert_eq!(got, LEVELS);
}

#[test]
fn the_generated_fixed_rust_gives_the_binary_values_alarm() {
    let got: Vec<String> = PACKETS
        .iter()
        .map(|data| {
            let p = ba_fixed::P::decode(data).unwrap();
            assert_eq!(&*p.b, &data[1..]);
            let mut out = Alarms::<{ ba_fixed::P::ALARMS }>::new();
            p.alarms(&mut out);
            level_of(&out)
        })
        .collect();
    assert_eq!(got, LEVELS);
}

#[test]
fn the_generated_c_for_the_binary_values_alarm_compiles() {
    if !have_cc() {
        return;
    }
    let m = compile_with(&[&doc()], &Options::default());
    let code = c::emit(&m, "binary-alarm.xtce", Some("sat_")).unwrap();
    assert_compiles(&code, &["c", "c++"]);
}

#[test]
fn the_generated_python_gives_the_binary_values_alarm() {
    let script = format!(
        r#"import sat
for data in {PACKETS:?}:
    ((_, level),) = sat.P.decode(bytes(data)).alarms()
    print(level.name)
"#
    );
    let m = compile_with(&[&doc()], &Options::default());
    let code = python::emit(&m, "binary-alarm.xtce").unwrap();
    if let Some(out) = support::run_python(&code, &script) {
        let want: Vec<String> =
            LEVELS.iter().map(|l| l.to_uppercase()).collect();
        assert_eq!(out.lines().collect::<Vec<_>>(), want);
    }
}
