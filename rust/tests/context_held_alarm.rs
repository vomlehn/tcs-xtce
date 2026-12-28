//! Tests of `--resolve-open context-held-alarm` (incomplete 34) in the
//! generated Rust of `tests/mission/context-held-alarm.xtce`: whether, under
//! `context-alarms:fall-through`, a context that has raised the alarm and
//! waits for its own minConformance samples in limits judges a sample in
//! its limits, or lets it fall through to the default. The Makefile
//! (mk/context-held-alarm.mk) generates the Rust with each reading;
//! resolve_open.rs checks the run-time codec and the generated C and
//! Python.

/// The mission's Rust, generated with `sample`.
#[path = "mission/context_held_sample.rs"]
mod sample;

/// The mission's Rust, generated with `alarm-state`.
#[path = "mission/context_held_alarm_state.rs"]
mod alarm_state;

use tcsxtce::packet::AlarmLevel::{self, Normal, Warning, Watch};

/// Monitors each packet, its M and X, with one of the generated missions,
/// and gives X's level in each.
macro_rules! levels {
    ($m:ident, $packets:expr) => {{
        use tcsxtce::packet::{Alarms, Packet};
        let mut monitor = $m::AlarmMonitor::default();
        let mut got: Vec<Option<AlarmLevel>> = Vec::new();
        for (t, data) in $packets.iter().enumerate() {
            let p = $m::P::decode(data).unwrap();
            let mut out = Alarms::<{ $m::P::ALARMS }>::new();
            p.monitor(&mut monitor, t as f64, &mut out).unwrap();
            got.push(out.as_slice()[0].level);
        }
        got
    }};
}

#[test]
fn sample_lets_each_sample_fall_through() {
    // A warning in the context, then samples the default watches: each
    // takes the default's level at once.
    let packets = [[1, 12], [1, 3], [1, 3], [1, 3]];
    let want = [Some(Warning), Some(Watch), Some(Watch), Some(Watch)];
    assert_eq!(levels!(sample, packets), want);
    // A sample out of every range clears the warning at once.
    let packets = [[1, 12], [1, 8]];
    assert_eq!(levels!(sample, packets), [Some(Warning), Some(Normal)]);
}

#[test]
fn alarm_state_lets_the_context_judge_until_it_clears() {
    // The context's warning stands for the two samples its minConformance
    // of 3 still waits for; the third clears it and falls through to the
    // default's watch.
    let packets = [[1, 12], [1, 3], [1, 3], [1, 3]];
    let want = [Some(Warning), Some(Warning), Some(Warning), Some(Watch)];
    assert_eq!(levels!(alarm_state, packets), want);
    let packets = [[1, 12], [1, 8], [1, 8], [1, 8]];
    let want = [Some(Warning), Some(Warning), Some(Warning), Some(Normal)];
    assert_eq!(levels!(alarm_state, packets), want);
    // Only while the context's criteria hold: with M other than 1 the
    // default judges the sample.
    let packets = [[1, 12], [0, 3]];
    assert_eq!(levels!(alarm_state, packets), [Some(Warning), Some(Watch)]);
}
