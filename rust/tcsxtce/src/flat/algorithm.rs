//! Custom algorithms' inputs and alarms, as the C interface gives them.
//! String alarms' patterns are [`crate::packet::dfa_match`]'s.
//!
//! An alarm level here is C's `int`: `XTCE_PK_NORMAL` (0) to
//! `XTCE_PK_SEVERE` (5), or `XTCE_PK_ABSENT` (-1) for a field that is
//! absent; any other number is taken as C takes it.

use core::ffi::CStr;

use crate::packet::AlarmLevel;

/// The most inputs of a custom algorithm: `XTCE_PK_MAX_INPUTS`.
pub const MAX_INPUTS: usize = 32;

/// A field that is absent: `XTCE_PK_ABSENT`.
pub const ABSENT: i32 = -1;

/// Fills in the inputs of a custom algorithm.
///
/// # Arguments
///
/// * `args` - How many inputs there are, then the inputs.
/// * `v`    - Filled in with the inputs, at most [`MAX_INPUTS`] of them,
///            and zeros after them.
///
/// # Returns
///
/// How many inputs there are, as `args` gives it, even if more than are
/// kept.
pub fn inputs_of(args: &[f64], v: &mut [f64; MAX_INPUTS]) -> usize {
    let n = args.first().map_or(0, |&n| n as usize);
    let given = args.get(1..).unwrap_or(&[]);
    *v = [0.0; MAX_INPUTS];
    for (o, &x) in v.iter_mut().zip(given).take(n) {
        *o = x;
    }
    n
}

/// Names a concern level as XTCE does.
///
/// # Arguments
///
/// * `level` - The level, 0 (normal) to 5 (severe), or [`ABSENT`].
///
/// # Returns
///
/// Its name, such as "warning"; "none" for [`ABSENT`] or any other value.
pub fn alarm_name(level: i32) -> &'static CStr {
    match u8::try_from(level).ok().filter(|&l| l <= 5) {
        None => c"none",
        Some(l) => match AlarmLevel::from_index(l) {
            AlarmLevel::Normal => c"normal",
            AlarmLevel::Watch => c"watch",
            AlarmLevel::Warning => c"warning",
            AlarmLevel::Distress => c"distress",
            AlarmLevel::Critical => c"critical",
            AlarmLevel::Severe => c"severe",
        },
    }
}

/// What an alarm monitor keeps for one parameter, as C's
/// `xtce_pk_alarm_state` holds it: whether it is in alarm, its runs of
/// samples in and out of alarm, and how many of its last values (kept in
/// arrays beside it) it holds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AlarmState {
    /// How many samples in a row have been in alarm.
    pub violations: u32,
    /// How many samples in a row have not been in alarm.
    pub conformances: u32,
    /// The level last reported.
    pub level: i32,
    /// How many samples the arrays hold.
    pub len: usize,
    /// The slot the next sample goes in.
    pub next: usize,
}

impl AlarmState {
    /// Finds the level to report for a sample: an alarm is raised after
    /// `min_violations` samples in a row are in alarm, and cleared after
    /// `min_conformance` in a row are not; in between, the last level
    /// raised stands.
    ///
    /// # Arguments
    ///
    /// * `level`           - The sample's own level.
    /// * `min_violations`  - How many samples in a row must be in alarm
    ///                       to raise it.
    /// * `min_conformance` - How many in a row must not be to clear it.
    ///
    /// # Returns
    ///
    /// The level to report.
    pub fn update(
        &mut self,
        level: i32,
        min_violations: u32,
        min_conformance: u32,
    ) -> i32 {
        if level > 0 {
            self.violations = self.violations.wrapping_add(1);
            self.conformances = 0;
            if self.level > 0 || self.violations >= min_violations {
                self.level = level;
            }
        } else {
            self.conformances = self.conformances.wrapping_add(1);
            self.violations = 0;
            if self.level > 0 && self.conformances >= min_conformance {
                self.level = 0;
            }
        }
        self.level
    }

    /// Works out how much a value changed since an earlier sample: as a
    /// percentage of that sample when `percent`, then per second when
    /// `per_second`.
    ///
    /// # Arguments
    ///
    /// * `values`     - The samples kept; its size is the slots there are.
    /// * `times`      - Their times, in seconds.
    /// * `x`          - The new value.
    /// * `t`          - Its time, in seconds.
    /// * `k`          - How many samples before `x` the earlier one is.
    /// * `per_second` - Whether to give the change per second.
    /// * `percent`    - Whether to give the change as a percentage.
    ///
    /// # Returns
    ///
    /// The change, or `None` when there is no such sample, or no change
    /// can be worked out (no time between them, or a percentage of 0).
    #[allow(clippy::too_many_arguments)]
    pub fn change(
        &self,
        values: &[f64],
        times: &[f64],
        x: f64,
        t: f64,
        k: usize,
        per_second: bool,
        percent: bool,
    ) -> Option<f64> {
        let cap = values.len();
        if k == 0 || self.len < k || cap == 0 {
            return None;
        }
        let i = self.next.wrapping_add(cap).wrapping_sub(k) % cap;
        let then = *values.get(i)?;
        let mut d = x - then;
        if percent {
            if then == 0.0 {
                return None;
            }
            d = d / then.abs() * 100.0;
        }
        if per_second {
            let dt = t - *times.get(i)?;
            if dt.is_nan() || dt <= 0.0 {
                return None;
            }
            d /= dt;
        }
        Some(d)
    }

    /// Remembers a sample, replacing the oldest when all slots are full.
    ///
    /// # Arguments
    ///
    /// * `values` - The samples kept; its size is the slots there are.
    /// * `times`  - Their times, in seconds.
    /// * `x`      - The sample's value.
    /// * `t`      - Its time, in seconds.
    pub fn push(
        &mut self,
        values: &mut [f64],
        times: &mut [f64],
        x: f64,
        t: f64,
    ) {
        let cap = values.len();
        if cap == 0 {
            return;
        }
        if let Some(v) = values.get_mut(self.next) {
            *v = x;
        }
        if let Some(v) = times.get_mut(self.next) {
            *v = t;
        }
        self.next = self.next.wrapping_add(1) % cap;
        if self.len < cap {
            self.len += 1;
        }
    }
}

/// Finds the alarm level of an enumeration value.
///
/// # Arguments
///
/// * `x`      - The value.
/// * `labels` - (first value, last value, level) ranges, in order.
/// * `def`    - The level when no range holds `x`.
///
/// # Returns
///
/// The level of the first range holding `x`, else `def`.
pub fn enum_alarm(
    x: i64,
    labels: impl IntoIterator<Item = (i64, i64, i32)>,
    def: i32,
) -> i32 {
    labels
        .into_iter()
        .find(|&(lo, hi, _)| lo <= x && x <= hi)
        .map_or(def, |l| l.2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inputs() {
        let mut v = [1.0; MAX_INPUTS];
        assert_eq!(inputs_of(&[0.0], &mut v), 0);
        assert_eq!(v, [0.0; MAX_INPUTS]);
        assert_eq!(inputs_of(&[2.0, 1.5, -3.0], &mut v), 2);
        assert_eq!(&v[..3], &[1.5, -3.0, 0.0]);
        let mut many = [7.0; 40];
        many[0] = 39.0;
        assert_eq!(inputs_of(&many, &mut v), 39);
        assert_eq!(v, [7.0; MAX_INPUTS]);
    }

    #[test]
    fn names() {
        for l in 0..=5u8 {
            assert_eq!(
                alarm_name(l.into()).to_str(),
                Ok(AlarmLevel::from_index(l).name())
            );
        }
        assert_eq!(alarm_name(ABSENT), c"none");
        assert_eq!(alarm_name(6), c"none");
    }

    #[test]
    fn monitor() {
        let mut s = AlarmState::default();
        assert_eq!(s.update(2, 2, 2), 0);
        assert_eq!(s.update(3, 2, 2), 3);
        assert_eq!(s.update(0, 2, 2), 3);
        assert_eq!(s.update(0, 2, 2), 0);
        let (mut v, mut t) = ([0.0; 2], [0.0; 2]);
        assert_eq!(s.change(&v, &t, 1.0, 1.0, 1, false, false), None);
        s.push(&mut v, &mut t, 10.0, 1.0);
        assert_eq!(s.change(&v, &t, 15.0, 3.0, 1, true, false), Some(2.5));
        assert_eq!(s.change(&v, &t, 15.0, 3.0, 1, false, true), Some(50.0));
        assert_eq!(s.change(&v, &t, 15.0, 1.0, 1, true, false), None);
        s.push(&mut v, &mut t, 20.0, 2.0);
        s.push(&mut v, &mut t, 30.0, 3.0);
        assert_eq!((s.len, s.next), (2, 1));
        assert_eq!(s.change(&v, &t, 40.0, 4.0, 2, false, false), Some(20.0));
        assert_eq!(s.change(&v, &t, 40.0, 4.0, 3, false, false), None);
    }

    #[test]
    fn levels() {
        let labels = [(1, 1, 1), (3, 5, 4)];
        assert_eq!(enum_alarm(4, labels, 0), 4);
        assert_eq!(enum_alarm(2, labels, 7), 7);
    }
}
