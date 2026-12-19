//! Tests of `--resolve-open change-unjudged` (incomplete 19) in the
//! generated Rust of `tests/mission/change-unjudged.xtce`: what level a
//! sample between those a change alarm judges has, under
//! `change-span:alternate-samples`. The Makefile generates the Rust with
//! each reading, and the C too, for cpp/tests/change_unjudged_test.c;
//! tcsxtce-parse/tests/alarm_readings.rs checks the run-time codec, and
//! resolve_open.rs the Python.

/// The mission's Rust, generated with `change-unjudged:normal`.
#[path = "mission/change_unjudged_normal.rs"]
mod normal;

/// The mission's Rust, generated with `change-unjudged:no-level`.
#[path = "mission/change_unjudged_no_level.rs"]
mod no_level;

/// The mission's Rust, generated with `change-unjudged:carry-previous`.
#[path = "mission/change_unjudged_carry.rs"]
mod carry;

use tcsxtce::packet::AlarmLevel::{self, Normal, Warning};

/// The value of both X and Y in each packet: the third is judged against
/// the first, the fifth against the third, and the fourth falls between.
const VALUES: [u8; 5] = [10, 20, 10, 30, 40];

/// The level of X and of Y in each packet.
type Levels = Vec<(Option<AlarmLevel>, Option<AlarmLevel>)>;

/// Monitors a packet of each of [`VALUES`] with one of the generated
/// missions.
macro_rules! levels {
    ($m:ident) => {{
        use tcsxtce::packet::{Alarms, Packet};
        let mut monitor = $m::AlarmMonitor::default();
        let mut got: Levels = Vec::new();
        for (t, x) in VALUES.iter().enumerate() {
            let p = $m::P::decode(&[*x, *x]).unwrap();
            let mut out = Alarms::<{ $m::P::ALARMS }>::new();
            p.monitor(&mut monitor, t as f64, &mut out).unwrap();
            let level = |name: &str| {
                out.as_slice()
                    .iter()
                    .find(|a| a.pattern == name)
                    .and_then(|a| a.level)
            };
            got.push((level("x"), level("y")));
        }
        got
    }};
}

/// Pairs each level of X with the same level of Y.
///
/// # Arguments
///
/// * `x` - The levels of X.
/// * `y` - The levels of Y.
///
/// # Returns
///
/// The pairs.
fn pairs(x: [Option<AlarmLevel>; 5], y: [Option<AlarmLevel>; 5]) -> Levels {
    x.into_iter().zip(y).collect()
}

#[test]
fn a_sample_between_those_judged_is_normal_under_normal() {
    // Y returns to normal after two normal samples: the fourth and fifth.
    let (n, w) = (Some(Normal), Some(Warning));
    assert_eq!(levels!(normal), pairs([n, n, w, n, n], [n, n, w, w, n]));
}

#[test]
fn a_sample_between_those_judged_has_no_level_under_no_level() {
    // The fourth isn't counted, so Y's fifth is its first normal sample.
    let (n, w) = (Some(Normal), Some(Warning));
    let want = pairs([n, n, w, None, n], [n, n, w, None, w]);
    assert_eq!(levels!(no_level), want);
}

#[test]
fn a_sample_between_those_judged_keeps_the_last_level_under_carry() {
    // The fourth keeps the third's warning, and isn't counted.
    let (n, w) = (Some(Normal), Some(Warning));
    assert_eq!(levels!(carry), pairs([n, n, w, w, n], [n, n, w, w, w]));
}
