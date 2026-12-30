//! Tests the alarm of a binary parameter, on
//! `tests/mission/binary-alarm.xtce`, in the generated Rust, C and Python.
//! The generated Rust once failed to compile (E0507): it moved the binary
//! value, a `Vec<u8>`, out of the decoded packet to find its alarm's
//! level, rather than lending it. The Makefile generates the Rust, with
//! dynamic allocations and without; the C and Python are generated here.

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

use support::{assert_compiles, run_c, top};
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
            p.alarms(&mut out).unwrap();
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
            p.alarms(&mut out).unwrap();
            level_of(&out)
        })
        .collect();
    assert_eq!(got, LEVELS);
}

/// Prints B's alarm level in each of [`PACKETS`], as a number.
const C_MAIN: &str = r#"int main(void) {
	static const uint8_t packets[3][3] = {
		{0, 0xab, 0xcd}, {1, 0xab, 0xcd}, {2, 0, 0}};
	for (int i = 0; i < 3; ++i) {
		sat_P p;
		xtce_pk_alarm a[sat_P_ALARMS];
		size_t n = 0;
		if (sat_P_decode(&p, packets[i], sizeof packets[i], NULL) != 0
		    || sat_P_alarms(&p, a, &n, NULL) != 0 || n != 1)
			return 1;
		printf("%d\n", a[0].level);
	}
	return 0;
}
"#;

#[test]
fn the_generated_c_gives_the_binary_values_alarm() {
    let m = compile_with(&[&doc()], &Options::current(""));
    let code = c::emit(&m, "binary-alarm.xtce", Some("sat_")).unwrap();
    if let Some(got) = run_c(&code, C_MAIN) {
        // XTCE_PK_NORMAL, XTCE_PK_WARNING and XTCE_PK_CRITICAL.
        assert_eq!(got, "0\n2\n4\n");
        assert_compiles(&code, &["c", "c++"]);
    }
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
    let m = compile_with(&[&doc()], &Options::current(""));
    let code = python::emit(&m, "binary-alarm.xtce").unwrap();
    if let Some(out) = support::run_python(&code, &script) {
        let want: Vec<String> =
            LEVELS.iter().map(|l| l.to_uppercase()).collect();
        assert_eq!(out.lines().collect::<Vec<_>>(), want);
    }
}
