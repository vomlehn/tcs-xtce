//! Custom algorithms' alarms, as the C interface gives them.
//! String alarms' patterns are [`crate::packet::dfa_match`]'s.
//!
//! An alarm level here is C's `int`: `XTCE_PK_NORMAL` (0) to
//! `XTCE_PK_SEVERE` (5), or `XTCE_PK_ABSENT` (-1) for a field that is
//! absent; any other number is taken as C takes it.

use core::ffi::CStr;

use crate::packet::AlarmLevel;

/// A field that is absent: `XTCE_PK_ABSENT`.
pub const ABSENT: i32 = -1;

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

/// How a change range of a change per sample uses a
/// `spanOfInterestInSamples` above 1, as `--resolve-open
/// change-sample-span` reads it (contradictory 88).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SpanUse {
    /// Each sample is judged by its change since the sample `span`
    /// before it (`change-sample-span:total`).
    #[default]
    Total,
    /// Each sample is judged by its change since the sample `span`
    /// before it, divided by `span`: the change per sample over the span
    /// (`change-sample-span:per-sample`).
    PerSample,
    /// Only every `span`th sample is judged, by its change since the
    /// sample `span` before it (`change-sample-span:decimate`).
    Decimate,
}

/// How a change range works out the change of a sample, from its
/// ChangeAlarmRanges and the `--resolve-open` readings of what XTCE
/// leaves open about it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ChangeRule {
    /// How many samples back the earlier sample is, from 1: the
    /// `spanOfInterestInSamples`.
    pub span: usize,
    /// Whether the change is per second rather than per sample.
    pub per_second: bool,
    /// Whether the change is a percentage of the earlier sample.
    pub percent: bool,
    /// How a span above 1 is used, for a change per sample; a change per
    /// second ignores it.
    pub span_use: SpanUse,
}

/// A change range's flag, as C and Python give a [`ChangeRule`]: the
/// change is per second, not per sample.
pub const CHANGE_PER_SECOND: u32 = 1;
/// A change range's flag: the change is a percentage of the earlier
/// sample.
pub const CHANGE_PERCENT: u32 = 2;
/// A change range's flag: the change over the span is divided by the
/// span (`change-sample-span:per-sample`).
pub const CHANGE_PER_SAMPLE: u32 = 4;
/// A change range's flag: only every `span`th sample is judged
/// (`change-sample-span:decimate`); it outweighs [`CHANGE_PER_SAMPLE`].
pub const CHANGE_DECIMATE: u32 = 8;

impl ChangeRule {
    /// Makes a rule from the flags C and Python give it.
    ///
    /// # Arguments
    ///
    /// * `span`  - How many samples back the earlier sample is.
    /// * `flags` - `CHANGE_*` flags, or'ed.
    ///
    /// # Returns
    ///
    /// The rule.
    pub fn from_flags(span: usize, flags: u32) -> Self {
        let span_use = if flags & CHANGE_DECIMATE != 0 {
            SpanUse::Decimate
        } else if flags & CHANGE_PER_SAMPLE != 0 {
            SpanUse::PerSample
        } else {
            SpanUse::Total
        };
        ChangeRule {
            span,
            per_second: flags & CHANGE_PER_SECOND != 0,
            percent: flags & CHANGE_PERCENT != 0,
            span_use,
        }
    }
}

/// What C and Python are given for a [`Delta::Change`].
pub const DELTA_CHANGE: i32 = 0;
/// What C and Python are given for a [`Delta::Unknown`].
pub const DELTA_UNKNOWN: i32 = 1;
/// What C and Python are given for a [`Delta::Wait`].
pub const DELTA_WAIT: i32 = 2;
/// What C and Python are given for a [`Delta::PercentOfZero`].
pub const DELTA_PERCENT_OF_ZERO: i32 = 3;
/// What C and Python are given for a [`Delta::Skip`].
pub const DELTA_SKIP: i32 = 4;

/// What working out a sample's change gives.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Delta {
    /// The change.
    Change(f64),
    /// No change can be worked out: there is no time between the samples
    /// for a change per second. The change range raises nothing.
    Unknown,
    /// The sample isn't judged: there aren't enough earlier samples yet.
    Wait,
    /// The change is a percentage of a sample of 0, which has none: an
    /// error, naming the value.
    PercentOfZero,
    /// The sample isn't judged, as it falls between the samples judged
    /// under `change-sample-span:decimate`; what level it has is
    /// `change-unjudged`'s.
    Skip,
}

impl Delta {
    /// Gives the result as C and Python are given it.
    ///
    /// # Returns
    ///
    /// Its `DELTA_*` code, and the change, 0 when there is none.
    pub fn code(self) -> (i32, f64) {
        match self {
            Delta::Change(d) => (DELTA_CHANGE, d),
            Delta::Unknown => (DELTA_UNKNOWN, 0.0),
            Delta::Wait => (DELTA_WAIT, 0.0),
            Delta::PercentOfZero => (DELTA_PERCENT_OF_ZERO, 0.0),
            Delta::Skip => (DELTA_SKIP, 0.0),
        }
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
    /// How many samples have been recorded, for
    /// `change-sample-span:decimate`, which judges every `span`th.
    pub seen: u64,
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

    /// Works out how much a value changed since an earlier sample, as a
    /// change range's rule says: as a percentage of the earlier sample
    /// when it asks, then per sample or per second when it asks.
    ///
    /// # Arguments
    ///
    /// * `values` - The samples kept; its size is the slots there are.
    /// * `times`  - Their times, in seconds.
    /// * `x`      - The new value.
    /// * `t`      - Its time, in seconds.
    /// * `rule`   - How the change is worked out.
    ///
    /// # Returns
    ///
    /// The change; or why there is none: [`Delta::Wait`] when there is no
    /// such sample yet; [`Delta::Skip`] under [`SpanUse::Decimate`] when
    /// the sample isn't one of those judged (the `span`th recorded,
    /// counted from 0, and each `span`th after it); [`Delta::Unknown`]
    /// when there is no
    /// time between them; [`Delta::PercentOfZero`] when a percentage
    /// would be of 0.
    pub fn change(
        &self,
        values: &[f64],
        times: &[f64],
        x: f64,
        t: f64,
        rule: ChangeRule,
    ) -> Delta {
        let (cap, k) = (values.len(), rule.span);
        if k == 0 || self.len < k || cap == 0 {
            return Delta::Wait;
        }
        let per_sample = !rule.per_second;
        if per_sample
            && rule.span_use == SpanUse::Decimate
            && !self.seen.is_multiple_of(k as u64)
        {
            return Delta::Skip;
        }
        let i = self.next.wrapping_add(cap).wrapping_sub(k) % cap;
        let (Some(&then), Some(&t_then)) = (values.get(i), times.get(i)) else {
            return Delta::Wait;
        };
        let mut d = x - then;
        if rule.percent {
            // The percentage is of the earlier sample, (R - Q) / Q with Q
            // the earlier; one of 0 has no percentage of it, and is
            // refused, as the user decided.
            if then == 0.0 {
                return Delta::PercentOfZero;
            }
            d = d / then.abs() * 100.0;
        }
        if per_sample && rule.span_use == SpanUse::PerSample {
            d /= k as f64;
        }
        if rule.per_second {
            let dt = t - t_then;
            if dt.is_nan() || dt <= 0.0 {
                return Delta::Unknown;
            }
            d /= dt;
        }
        Delta::Change(d)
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
        self.seen = self.seen.wrapping_add(1);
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
        let rule = |span, per_second, percent| ChangeRule {
            span,
            per_second,
            percent,
            span_use: SpanUse::Total,
        };
        let plain = rule(1, false, false);
        let rate = rule(1, true, false);
        assert_eq!(s.change(&v, &t, 1.0, 1.0, plain), Delta::Wait);
        s.push(&mut v, &mut t, 10.0, 1.0);
        assert_eq!(s.change(&v, &t, 15.0, 3.0, rate), Delta::Change(2.5));
        // A percentage of the earlier sample: (R - Q) / Q.
        let percent = rule(1, false, true);
        assert_eq!(s.change(&v, &t, 15.0, 3.0, percent), Delta::Change(50.0));
        assert_eq!(s.change(&v, &t, 0.0, 3.0, percent), Delta::Change(-100.0));
        assert_eq!(s.change(&v, &t, 15.0, 1.0, rate), Delta::Unknown);
        s.push(&mut v, &mut t, 20.0, 2.0);
        s.push(&mut v, &mut t, 30.0, 3.0);
        assert_eq!((s.len, s.next), (2, 1));
        let two = rule(2, false, false);
        assert_eq!(s.change(&v, &t, 40.0, 4.0, two), Delta::Change(20.0));
        let three = rule(3, false, false);
        assert_eq!(s.change(&v, &t, 40.0, 4.0, three), Delta::Wait);
    }

    #[test]
    fn a_percentage_of_an_earlier_sample_of_0_is_refused() {
        let mut s = AlarmState::default();
        let (mut v, mut t) = ([0.0; 1], [0.0; 1]);
        s.push(&mut v, &mut t, 0.0, 1.0);
        let rule = ChangeRule {
            span: 1,
            per_second: false,
            percent: true,
            span_use: SpanUse::Total,
        };
        assert_eq!(s.change(&v, &t, 5.0, 2.0, rule), Delta::PercentOfZero);
    }

    #[test]
    fn each_reading_of_a_span_above_1_works_out_its_change() {
        // Contradictory 88, with a span of 2: total judges each sample
        // from 2 on by its change over the span; per-sample by that
        // change divided by 2; decimate judges samples 2, 4, ..., each
        // against the one 2 before it.
        let (mut v, mut t) = ([0.0; 2], [0.0; 2]);
        let rule = |span_use| ChangeRule {
            span: 2,
            per_second: false,
            percent: false,
            span_use,
        };
        let mut s = AlarmState::default();
        let (mut total, mut per_sample, mut decimate) =
            (Vec::new(), Vec::new(), Vec::new());
        for (i, x) in [1.0, 2.0, 4.0, 8.0, 16.0].into_iter().enumerate() {
            let at = i as f64;
            total.push(s.change(&v, &t, x, at, rule(SpanUse::Total)));
            per_sample.push(s.change(&v, &t, x, at, rule(SpanUse::PerSample)));
            decimate.push(s.change(&v, &t, x, at, rule(SpanUse::Decimate)));
            s.push(&mut v, &mut t, x, at);
        }
        let (c, w) = (Delta::Change, Delta::Wait);
        assert_eq!(total, [w, w, c(3.0), c(6.0), c(12.0)]);
        assert_eq!(per_sample, [w, w, c(1.5), c(3.0), c(6.0)]);
        // The fourth falls between those judged: change-unjudged's.
        assert_eq!(decimate, [w, w, c(3.0), Delta::Skip, c(12.0)]);
        assert_eq!(s.seen, 5);
    }

    #[test]
    fn the_span_flags_give_their_readings() {
        let span_use = |f| ChangeRule::from_flags(2, f).span_use;
        assert_eq!(span_use(0), SpanUse::Total);
        assert_eq!(span_use(CHANGE_PER_SAMPLE), SpanUse::PerSample);
        assert_eq!(span_use(CHANGE_DECIMATE), SpanUse::Decimate);
        let both =
            ChangeRule::from_flags(2, CHANGE_PERCENT | CHANGE_PER_SECOND);
        assert!(both.percent && both.per_second);
    }

    #[test]
    fn levels() {
        let labels = [(1, 1, 1), (3, 5, 4)];
        assert_eq!(enum_alarm(4, labels, 0), 4);
        assert_eq!(enum_alarm(2, labels, 7), 7);
    }
}
