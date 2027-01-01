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
/// no change from 0, a fall from 0, and a rise from a negative value. The
/// ranges compare the change's absolute value (contradictory 27), so a
/// fall of 40% or more is a warning as a rise is, and dividing by a
/// negative sample or by its absolute value gives the same levels.
const VALUES: [i8; 6] = [0, 5, 0, 0, -10, -5];

/// The levels of X and Y (a warning on a change of 40% or more) in each
/// packet, and the error's kind and the
/// value it names, if the monitor fails.
type Levels = Vec<(
    Option<AlarmLevel>,
    Option<AlarmLevel>,
    Option<(&'static str, &'static str)>,
)>;

/// Monitors each packet with one of the generated missions, going on
/// after an error.
macro_rules! levels {
    ($m:ident, $packets:expr) => {{
        use tcsxtce::packet::{Alarms, Packet};
        let mut monitor = $m::AlarmMonitor::default();
        let mut got: Levels = Vec::new();
        for (t, [x, y]) in $packets.into_iter().enumerate() {
            let p = $m::P::decode(&[x as u8, y as u8]).unwrap();
            let mut out = Alarms::<{ $m::P::ALARMS }>::new();
            let failed = p
                .monitor(&mut monitor, t as f64, &mut out)
                .err()
                .map(|e| (e.kind(), e.names().0));
            let level = |name: &str| {
                out.as_slice()
                    .iter()
                    .find(|a| a.pattern == name)
                    .and_then(|a| a.level)
            };
            got.push((level("x"), level("y"), failed));
        }
        got
    }};
}

/// Gives packets holding each value in both X and Y.
///
/// # Arguments
///
/// * `values` - The values.
///
/// # Returns
///
/// The packets' values.
fn both(values: &[i8]) -> Vec<[i8; 2]> {
    values.iter().map(|&v| [v, v]).collect()
}

/// Gives each pair of levels as the monitor reports them, with no error.
///
/// # Arguments
///
/// * `pairs` - Each packet's levels of X and Y.
///
/// # Returns
///
/// The levels.
fn ok(pairs: &[(AlarmLevel, AlarmLevel)]) -> Levels {
    pairs
        .iter()
        .map(|&(x, y)| (Some(x), Some(y), None))
        .collect()
}

#[test]
fn tcsxtce_0_fails_on_a_change_from_0_and_divides_by_the_absolute_value() {
    // error: the rise from 0 fails the monitor, naming the value, and
    // neither X nor Y, both from 0, has a level.
    let (n, w) = (Normal, Warning);
    let mut want = ok(&[(n, n)]);
    want.push((None, None, Some(("PercentOfZero", "x"))));
    assert_eq!(levels!(old, both(&[0, 5])), want);
    // absolute: -10 to -5 is a rise of 50%.
    assert_eq!(levels!(old, both(&[-10, -5])), ok(&[(n, n), (w, w)]));
}

#[test]
fn a_value_that_cant_be_judged_leaves_the_others_judged() {
    // Q394: X's rise from 0 can't be judged, but Y's fall from 10 to 5,
    // 50%, after it in the packet is still judged: a warning.
    let n = Normal;
    let mut want = ok(&[(n, n)]);
    want.push((None, Some(Warning), Some(("PercentOfZero", "x"))));
    assert_eq!(levels!(old, [[0, 10], [5, 5]]), want);
}

#[test]
fn a_sample_that_cant_be_judged_is_recorded() {
    // Q404: 5's change from 0 can't be judged, but 5 is recorded: 7's
    // change is taken from it, a rise of 40%, a warning.
    let (n, w) = (Normal, Warning);
    let mut want = ok(&[(n, n)]);
    want.push((None, None, Some(("PercentOfZero", "x"))));
    want.extend(ok(&[(w, w)]));
    assert_eq!(levels!(old, both(&[0, 5, 7])), want);
}

#[test]
fn no_alarm_raises_nothing_from_0_and_signed_divides_by_the_sample() {
    // The rise from 0, no change from 0 and the fall from 0 raise
    // nothing; 5 to 0 is a fall of 100%, and -10 to -5 is -50% under
    // signed, each a warning as an absolute value.
    let (n, w) = (Normal, Warning);
    let want = ok(&[(n, n), (n, n), (w, w), (n, n), (n, n), (w, w)]);
    assert_eq!(levels!(no_alarm, both(&VALUES)), want);
}

#[test]
fn infinite_rises_and_falls_without_bound_from_0_and_not_from_0_to_0() {
    // 0 to 5 is an infinite rise, 5 to 0 a fall of 100%, 0 to 0 no
    // change, 0 to -10 an infinite fall; -10 to -5 is a rise of 50% under
    // absolute: every change but none a warning.
    let (n, w) = (Normal, Warning);
    let want = ok(&[(n, n), (w, w), (w, w), (n, n), (w, w), (w, w)]);
    assert_eq!(levels!(infinite, both(&VALUES)), want);
}
