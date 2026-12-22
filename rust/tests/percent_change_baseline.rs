//! Tests of `--resolve-open percent-change-baseline-zero` and
//! `percent-change-baseline-negative` (incomplete 22) in the generated
//! Rust of `tests/mission/percent-change-baseline.xtce`: what a change
//! alarm's percentage change is when the earlier sample is 0 or negative.
//! The Makefile (mk/percent-change-baseline.mk) generates the Rust with
//! each reading, and the C too, for
//! cpp/tests/percent_change_baseline_test.c; tcsxtce-parse/tests/
//! alarm_readings.rs checks the run-time codec, resolve_open.rs the
//! generated Python, and the C and Python bridges' own tests theirs.

/// The mission's Rust, generated with both settings pinned to
/// `tcsxtce-0`: `error` and `absolute`.
#[path = "mission/percent_change_baseline_old.rs"]
mod old;

/// The mission's Rust, generated with `no-alarm` and `signed`.
#[path = "mission/percent_change_baseline_no_alarm.rs"]
mod no_alarm;

/// The mission's Rust, generated with `infinite` and `absolute`.
#[path = "mission/percent_change_baseline_infinite.rs"]
mod infinite;

use tcsxtce::packet::AlarmLevel::{self, Normal, Warning};

/// The value of both X and Y in each packet: a rise from 0, a fall to 0,
/// no change from 0, a fall from 0, and a rise from a negative value.
const VALUES: [i8; 6] = [0, 5, 0, 0, -10, -5];

/// The levels of X (a warning on a rise of 40% or more) and of Y (on a
/// fall of 40% or more) in each packet, or the error's kind.
type Levels = Vec<Result<(Option<AlarmLevel>, Option<AlarmLevel>), String>>;

/// Monitors a packet of each of the values with one of the generated
/// missions, stopping at the first error.
macro_rules! levels {
    ($m:ident, $values:expr) => {{
        use tcsxtce::packet::{Alarms, Packet};
        let mut monitor = $m::AlarmMonitor::default();
        let mut got: Levels = Vec::new();
        for (t, x) in $values.iter().enumerate() {
            let b = *x as u8;
            let p = $m::P::decode(&[b, b]).unwrap();
            let mut out = Alarms::<{ $m::P::ALARMS }>::new();
            if let Err(e) = p.monitor(&mut monitor, t as f64, &mut out) {
                got.push(Err(e.kind().to_string()));
                break;
            }
            let level = |name: &str| {
                out.as_slice()
                    .iter()
                    .find(|a| a.pattern == name)
                    .and_then(|a| a.level)
            };
            got.push(Ok((level("x"), level("y"))));
        }
        got
    }};
}

/// Gives each pair of levels as the monitor reports them.
///
/// # Arguments
///
/// * `pairs` - Each packet's levels of X and Y.
///
/// # Returns
///
/// The levels.
fn ok(pairs: &[(AlarmLevel, AlarmLevel)]) -> Levels {
    pairs.iter().map(|&(x, y)| Ok((Some(x), Some(y)))).collect()
}

#[test]
fn tcsxtce_0_fails_on_a_change_from_0_and_divides_by_the_absolute_value() {
    // error: the rise from 0 fails the monitor, naming the value.
    let (n, w) = (Normal, Warning);
    let mut want = ok(&[(n, n)]);
    want.push(Err("PercentOfZero".into()));
    assert_eq!(levels!(old, VALUES), want);
    // absolute: -10 to -5 is a rise of 50%.
    assert_eq!(levels!(old, [-10i8, -5]), ok(&[(n, n), (w, n)]));
}

#[test]
fn no_alarm_raises_nothing_from_0_and_signed_divides_by_the_sample() {
    // The rise from 0, no change from 0 and the fall from 0 raise
    // nothing; -10 to -5 is -50%, a fall, under signed.
    let (n, w) = (Normal, Warning);
    let want = ok(&[(n, n), (n, n), (n, w), (n, n), (n, n), (n, w)]);
    assert_eq!(levels!(no_alarm, VALUES), want);
}

#[test]
fn infinite_rises_and_falls_without_bound_from_0_and_not_from_0_to_0() {
    // 0 to 5 is an infinite rise, 0 to 0 no change, 0 to -10 an infinite
    // fall; -10 to -5 is a rise of 50% under absolute.
    let (n, w) = (Normal, Warning);
    let want = ok(&[(n, n), (w, n), (n, w), (n, n), (n, w), (w, n)]);
    assert_eq!(levels!(infinite, VALUES), want);
}
