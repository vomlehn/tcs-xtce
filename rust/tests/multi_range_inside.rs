//! Tests the readings of whether the values between the bounds of an
//! `AlarmMultiRanges` range of the outside form are normal or in no range
//! (ambiguous 26, `--resolve-open multi-range-inside`), on
//! `tests/mission/multi-range-inside.xtce`: in the generated Rust and
//! Python and the run-time codec and monitor;
//! cpp/tests/multi_range_inside_test.c runs the generated C. The Makefile
//! generates the Rust, with `multi-range-inside:normal-inside`; the Python
//! is generated here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with `multi-range-inside:normal-inside`.
#[path = "mission/multi_range_inside.rs"]
mod mri;

use support::top;
use tcs_xtce::emit::python;
use tcsxtce::packet::{AlarmLevel, Alarms, Packet};
use tcsxtce_parse::dynxtce::{self, Resolutions};
use tcsxtce_parse::model::Error;
use tcsxtce_parse::setting::Spelling;
use xtce::{compile_with, try_compile_with, Options};

/// X's values tried: beyond the outside range's bounds and at them, in
/// alarm; between them, in neither range; and in the inside range.
const XS: [u8; 9] = [10, 20, 80, 200, 21, 30, 79, 40, 45];

/// The levels of [`XS`] when the outside range's middle is normal.
const NORMAL: [&str; 9] = [
    "Warning", "Warning", "Warning", "Warning", "Normal", "Normal", "Normal",
    "Critical", "Critical",
];

/// The levels of [`XS`] when the outside range's middle is in no range,
/// at watch.
const WATCH: [&str; 9] = [
    "Warning", "Warning", "Warning", "Warning", "Watch", "Watch", "Watch",
    "Critical", "Critical",
];

/// Each reading tried, with the levels it gives [`XS`]: its outside
/// range's inclusive bounds are in alarm.
const READINGS: [(&str, [&str; 9]); 4] = [
    ("multi-range-inside:normal-inside", NORMAL),
    // In no range, but a value in none is normal (undefined 43).
    (
        "multi-range-inside:unspecified-inside,\
         multi-range-outside:normal",
        NORMAL,
    ),
    (
        "multi-range-inside:unspecified-inside,\
         multi-range-outside:watch",
        WATCH,
    ),
    (
        "multi-range-inside:tcsxtce-0,\
         multi-range-outside:tcsxtce-0",
        WATCH,
    ),
];

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/multi-range-inside.xtce"))
        .unwrap()
}

#[test]
fn the_default_refuses_the_mission_naming_multi_range_inside() {
    let opts = Options::current("");
    let got = match try_compile_with(&[&doc()], &opts) {
        Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("compiled, but the default should refuse it"),
    };
    assert!(
        got.contains("multi-range-inside:reject rejects it"),
        "{got}"
    );
    assert!(got.contains("(ambiguous 26)"), "{got}");
    assert!(!got.contains("undefined 43"), "{got}");
    assert!(!got.contains("multi-range-outside"), "{got}");
}

#[test]
fn the_generated_rust_takes_the_middle_as_normal() {
    let got: Vec<String> = XS
        .iter()
        .map(|x| {
            let p = mri::P::decode(&[*x]).unwrap();
            let mut out = Alarms::<{ mri::P::ALARMS }>::new();
            p.alarms(&mut out).unwrap();
            let level: Option<AlarmLevel> = out.as_slice()[0].level;
            format!("{:?}", level.unwrap())
        })
        .collect();
    assert_eq!(got, NORMAL);
}

#[test]
fn the_generated_python_reads_the_middle_as_each_reading_says() {
    let script = format!(
        r#"import sat
for x in {XS:?}:
    ((_, level),) = sat.P.decode(bytes([x])).alarms()
    print(level.name)
"#
    );
    for (flags, want) in READINGS {
        let m = compile_with(&[&doc()], &Options::current(flags));
        let code = python::emit(&m, "multi-range-inside.xtce").unwrap();
        let Some(out) = support::run_python(&code, &script) else {
            return;
        };
        let want: Vec<String> = want.iter().map(|w| w.to_uppercase()).collect();
        assert_eq!(out.lines().collect::<Vec<_>>(), want, "{flags}");
    }
}

#[test]
fn the_run_time_codec_reads_the_middle_as_each_reading_says() {
    for (flags, want) in READINGS {
        let r = Resolutions::parse([flags]).unwrap();
        let m = dynxtce::Mission::read_from_with(
            [("multi-range-inside.xtce", doc().as_bytes())],
            &r,
        )
        .unwrap();
        let p = m.container(m.top(), "/Mri/P").unwrap();
        let mut monitor = m.monitor();
        for (t, (x, level)) in XS.iter().zip(want).enumerate() {
            let mut scratch = m.scratch();
            m.unpack(p, &[*x], &mut scratch).unwrap();
            let mut got = Vec::new();
            m.alarms(&scratch, |_, _, l| got.push(format!("{l:?}")))
                .unwrap();
            m.monitor_alarms(&scratch, &mut monitor, t as f64, |_, _, l| {
                got.push(format!("{l:?}"))
            })
            .unwrap();
            let want = format!("Some({level})");
            assert_eq!(got, [want.clone(), want], "{x} {flags}");
        }
    }
}
