//! Tests of `--resolve-open context-none-active` (incomplete 42) in the
//! generated Rust of `tests/mission/context-none-active.xtce`: whether a
//! value whose alarm has a context alarm and no DefaultAlarm has the
//! level normal or no level where the context doesn't hold. The Makefile
//! (mk/context-none-active.mk) generates the Rust with each reading;
//! resolve_open.rs checks the refusal, the run-time codec and the
//! generated C and Python.

/// The mission's Rust, generated with `normal`.
#[path = "mission/context_none_normal.rs"]
mod normal;

/// The mission's Rust, generated with `no-level`.
#[path = "mission/context_none_no_level.rs"]
mod no_level;

use tcsxtce::packet::AlarmLevel::{self, Normal, Warning};

/// Gives X's level in each packet, its M and X, with one of the generated
/// missions: monitored, counting the earlier samples, or each packet's
/// alarms alone.
macro_rules! levels {
    ($m:ident, $packets:expr, $live:expr) => {{
        use tcsxtce::packet::{Alarms, Packet};
        let mut monitor = $m::AlarmMonitor::default();
        let mut got: Vec<Option<AlarmLevel>> = Vec::new();
        for (t, data) in $packets.iter().enumerate() {
            let p = $m::P::decode(data).unwrap();
            let mut out = Alarms::<{ $m::P::ALARMS }>::new();
            if $live {
                p.monitor(&mut monitor, t as f64, &mut out).unwrap();
            } else {
                p.alarms(&mut out).unwrap();
            }
            got.push(out.as_slice()[0].level);
        }
        got
    }};
}

/// The packets each test sends, each M and X: a warning in the context,
/// a sample the context doesn't judge, as M is 0, and two in the
/// context's limits.
const PACKETS: [[u8; 2]; 4] = [[1, 12], [0, 3], [1, 3], [1, 3]];

#[test]
fn normal_gives_the_level_normal_and_counts_it() {
    // The sample no context judges is normal, and clears the warning at
    // once, as a sample in limits with a minConformance of 1.
    let want = [Some(Warning), Some(Normal), Some(Normal), Some(Normal)];
    assert_eq!(levels!(normal, PACKETS, true), want);
    let want = [Some(Warning), Some(Normal), Some(Normal), Some(Normal)];
    assert_eq!(levels!(normal, PACKETS, false), want);
}

#[test]
fn no_level_gives_no_level_and_counts_nothing() {
    // The sample no context judges has no level and leaves the warning
    // raised; the context's minConformance of 2 then clears it on the
    // second sample in its limits.
    let want = [Some(Warning), None, Some(Warning), Some(Normal)];
    assert_eq!(levels!(no_level, PACKETS, true), want);
    let want = [Some(Warning), None, Some(Normal), Some(Normal)];
    assert_eq!(levels!(no_level, PACKETS, false), want);
}
