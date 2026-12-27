//! Custom alarms: `xtce_pk_alarm_state` and its functions, on
//! [`tcsxtce::flat::algorithm`].
//!
//! String alarms' automata, `xtce_pk_dfa`, which generated C lays out as
//! constant tables, each with its size.

use core::ffi::c_int;

use safer_ffi::prelude::*;
use tcsxtce::flat::algorithm::{self, AlarmState, ChangeRule};
use tcsxtce::packet;

use crate::error::Name;

/// The most indices an alarm's entry has: `XTCE_PK_MAX_RANK`.
pub const XTCE_PK_MAX_RANK: usize = packet::MAX_RANK;

/// The alarm of a value with one: a field, or a member or element inside
/// one, named by `pattern` with each `[]` holding the next of its
/// indices, as `xtce_pk_alarm_text` writes it; its level, or
/// `XTCE_PK_ABSENT` when the value is absent or not valid.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_pk_alarm {
    /// The value's name, `[]` where each index goes.
    pub pattern: Name,
    /// Its indices, as XTCE numbers them, the first `rank` used.
    pub index: [u32; XTCE_PK_MAX_RANK],
    /// How many indices it has.
    pub rank: u8,
    /// Its level.
    pub level: c_int,
}

impl xtce_pk_alarm {
    /// Gives the indices the alarm's value has.
    ///
    /// # Returns
    ///
    /// The first `rank` of `index`.
    pub fn indices(&self) -> &[u32] {
        &self.index[..(self.rank as usize).min(XTCE_PK_MAX_RANK)]
    }
}

/// Gives the indices of an element of an array, as XTCE numbers them,
/// as [`packet::alarm_index`] does.
///
/// # Arguments
///
/// * `i`      - The element's place among the array's elements.
/// * `len`    - How many elements the array holds.
/// * `sizes`  - Each dimension's size, 0 for the one whose size varies.
/// * `starts` - Each dimension's StartingIndex, as many as `sizes`.
/// * `out`    - Gets the indices, as many as `sizes`.
#[ffi_export]
pub fn xtce_pk_alarm_index(
    i: usize,
    len: usize,
    sizes: c_slice::Ref<'_, u32>,
    starts: c_slice::Ref<'_, u32>,
    out: c_slice::Mut<'_, u32>,
) {
    packet::alarm_index(
        i,
        len,
        sizes.as_slice(),
        starts.as_slice(),
        out.as_slice(),
    );
}

/// Names a concern level as XTCE does.
///
/// # Arguments
///
/// * `level` - The level, `XTCE_PK_NORMAL` to `XTCE_PK_SEVERE`, or
///             `XTCE_PK_ABSENT`.
///
/// # Returns
///
/// Its name, such as "warning", a string constant; "none" for
/// `XTCE_PK_ABSENT` or any other value.
#[ffi_export]
pub fn xtce_pk_alarm_name(level: c_int) -> char_p::Ref<'static> {
    // The names are ASCII constants with their NUL, which converts.
    let name = algorithm::alarm_name(level).to_bytes_with_nul();
    core::str::from_utf8(name)
        .ok()
        .and_then(|s| char_p::Ref::try_from(s).ok())
        .unwrap_or(c!("none"))
}

/// What an alarm monitor keeps for one parameter: whether it is in alarm,
/// its runs of samples in and out of alarm, and how many of its last
/// values (kept in arrays beside it) it holds.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_pk_alarm_state {
    /// How many samples in a row have been in alarm.
    pub violations: u32,
    /// How many samples in a row have not been in alarm.
    pub conformances: u32,
    /// The level last reported.
    pub level: c_int,
    /// How many samples the arrays hold.
    pub len: usize,
    /// The slot the next sample goes in.
    pub next: usize,
    /// How many samples have been recorded, for `--resolve-open
    /// change-sample-span:decimate`, which judges every `span`th.
    pub seen: u64,
    /// Which of the alarm's definitions the last sample that set the level
    /// reported came from, as `xtce_pk_alarm_update_from` was told: a
    /// ContextAlarm's place among the alarm's, from 0, or their count for
    /// the DefaultAlarm.
    pub arm: u32,
}

impl xtce_pk_alarm_state {
    /// Runs a function of the Rust runtime's monitor state on this one,
    /// keeping what it leaves.
    ///
    /// # Arguments
    ///
    /// * `op` - What to do with the Rust state.
    ///
    /// # Returns
    ///
    /// What `op` gives.
    fn with<T>(&mut self, op: impl FnOnce(&mut AlarmState) -> T) -> T {
        let mut s = self.rust();
        let got = op(&mut s);
        *self = xtce_pk_alarm_state {
            violations: s.violations,
            conformances: s.conformances,
            level: s.level,
            len: s.len,
            next: s.next,
            seen: s.seen,
            arm: s.arm,
        };
        got
    }

    /// Gives the Rust runtime's form of the state.
    ///
    /// # Returns
    ///
    /// The state.
    fn rust(&self) -> AlarmState {
        AlarmState {
            violations: self.violations,
            conformances: self.conformances,
            level: self.level,
            len: self.len,
            next: self.next,
            seen: self.seen,
            arm: self.arm,
        }
    }
}

/// Finds the level to report for a sample: an alarm is raised after
/// `min_violations` samples in a row are in alarm, and cleared after
/// `min_conformance` in a row are not; in between, the last level raised
/// stands.
///
/// # Arguments
///
/// * `s`               - The parameter's monitor state, updated.
/// * `level`           - The sample's own level.
/// * `min_violations`  - How many samples in a row must be in alarm to
///                       raise it.
/// * `min_conformance` - How many in a row must not be to clear it.
///
/// # Returns
///
/// The level to report.
#[ffi_export]
pub fn xtce_pk_alarm_update(
    s: &mut xtce_pk_alarm_state,
    level: c_int,
    min_violations: u32,
    min_conformance: u32,
) -> c_int {
    s.with(|x| x.update(level, min_violations, min_conformance))
}

/// Finds the level to report for a sample, as `xtce_pk_alarm_update`
/// does, and remembers which of the alarm's definitions gave the sample
/// its level when it is in alarm and the level reported is raised, for
/// `--resolve-open context-held-alarm:alarm-state`.
///
/// # Arguments
///
/// * `s`               - The parameter's monitor state, updated.
/// * `level`           - The sample's own level.
/// * `min_violations`  - How many samples in a row must be in alarm to
///                       raise it.
/// * `min_conformance` - How many in a row must not be to clear it.
/// * `arm`             - The definition that gave the sample its level: a
///                       ContextAlarm's place among the alarm's, from 0,
///                       or their count for the DefaultAlarm.
///
/// # Returns
///
/// The level to report.
#[ffi_export]
pub fn xtce_pk_alarm_update_from(
    s: &mut xtce_pk_alarm_state,
    level: c_int,
    min_violations: u32,
    min_conformance: u32,
    arm: u32,
) -> c_int {
    s.with(|x| x.update_from(level, min_violations, min_conformance, arm))
}

/// Says whether a definition of an alarm holds the alarm raised and still
/// waits for in-limits samples: the level reported is raised, the last
/// sample that set it came from that definition, and a sample in limits
/// now would leave the run of samples out of alarm short of the
/// definition's minConformance. Under `--resolve-open
/// context-held-alarm:alarm-state` such a context judges the sample
/// itself.
///
/// # Arguments
///
/// * `s`               - The parameter's monitor state.
/// * `arm`             - The definition: a ContextAlarm's place among the
///                       alarm's, from 0, or their count for the
///                       DefaultAlarm.
/// * `min_conformance` - Its minConformance.
///
/// # Returns
///
/// Whether it holds the alarm.
#[ffi_export]
pub fn xtce_pk_alarm_holds(
    s: &xtce_pk_alarm_state,
    arm: u32,
    min_conformance: u32,
) -> bool {
    s.rust().holds(arm, min_conformance)
}

/// A change range's flag: the change is per second, not per sample.
pub const XTCE_PK_CHANGE_PER_SECOND: u32 = algorithm::CHANGE_PER_SECOND;
/// A change range's flag: the change is a percentage of the earlier
/// sample.
pub const XTCE_PK_CHANGE_PERCENT: u32 = algorithm::CHANGE_PERCENT;
/// A change range's flag: the change over the `k` samples is divided by
/// `k` (`--resolve-open change-sample-span:per-sample`).
pub const XTCE_PK_CHANGE_PER_SAMPLE: u32 = algorithm::CHANGE_PER_SAMPLE;
/// A change range's flag: only every `k`th sample is judged
/// (`--resolve-open change-sample-span:decimate`); it outweighs
/// `XTCE_PK_CHANGE_PER_SAMPLE`.
pub const XTCE_PK_CHANGE_DECIMATE: u32 = algorithm::CHANGE_DECIMATE;
/// A change range's flag: a percentage of an earlier sample of 0 raises
/// nothing (`--resolve-open percent-change-baseline-zero:no-alarm`).
pub const XTCE_PK_CHANGE_ZERO_NO_ALARM: u32 = algorithm::CHANGE_ZERO_NO_ALARM;
/// A change range's flag: a percentage of an earlier sample of 0 is
/// infinite, 0 for no change (`--resolve-open
/// percent-change-baseline-zero:infinite`); it outweighs
/// `XTCE_PK_CHANGE_ZERO_NO_ALARM`.
pub const XTCE_PK_CHANGE_ZERO_INFINITE: u32 = algorithm::CHANGE_ZERO_INFINITE;
/// A change range's flag: a percentage of a negative earlier sample is
/// divided by the signed sample (`--resolve-open
/// percent-change-baseline-negative:signed`), not its absolute value.
pub const XTCE_PK_CHANGE_NEGATIVE_SIGNED: u32 =
    algorithm::CHANGE_NEGATIVE_SIGNED;

/// Works out how much a value changed since an earlier sample, as a
/// change range's flags say: as a percentage of the earlier sample, then
/// per sample or per second.
///
/// # Arguments
///
/// * `s`      - The parameter's monitor state.
/// * `values` - The samples it keeps, one a slot.
/// * `times`  - Their times, in seconds.
/// * `x`      - The new value.
/// * `t`      - Its time, in seconds.
/// * `k`      - How many samples before `x` the earlier one is.
/// * `flags`  - `XTCE_PK_CHANGE_*` flags, or'ed.
/// * `out`    - Filled in with the change.
///
/// # Returns
///
/// `XTCE_PK_DELTA_CHANGE` (0), with the change in `out`, or why there
/// is none: `XTCE_PK_DELTA_UNKNOWN` (1), no time between the samples;
/// `XTCE_PK_DELTA_WAIT` (2), not enough earlier samples yet;
/// `XTCE_PK_DELTA_PERCENT_OF_ZERO` (3), a percentage of a sample of 0;
/// or `XTCE_PK_DELTA_SKIP` (4), a sample between those judged under
/// `XTCE_PK_CHANGE_DECIMATE`.
/// The codes are the header's.
#[ffi_export]
#[allow(clippy::too_many_arguments)] // a C function's arguments, flat
pub fn xtce_pk_alarm_change(
    s: &xtce_pk_alarm_state,
    values: c_slice::Ref<'_, f64>,
    times: c_slice::Ref<'_, f64>,
    x: f64,
    t: f64,
    k: usize,
    flags: u32,
    out: &mut f64,
) -> c_int {
    let (values, times) = (values.as_slice(), times.as_slice());
    let rule = ChangeRule::from_flags(k, flags);
    let (code, d) = s.rust().change(values, times, x, t, rule).code();
    if code == algorithm::DELTA_CHANGE {
        *out = d;
    }
    code
}

/// Remembers a sample, replacing the oldest when all slots are full.
///
/// # Arguments
///
/// * `s`      - The parameter's monitor state, updated.
/// * `values` - The samples it keeps, one a slot.
/// * `times`  - Their times, in seconds.
/// * `x`      - The sample's value.
/// * `t`      - Its time, in seconds.
#[ffi_export]
pub fn xtce_pk_alarm_push(
    s: &mut xtce_pk_alarm_state,
    values: c_slice::Mut<'_, f64>,
    times: c_slice::Mut<'_, f64>,
    x: f64,
    t: f64,
) {
    let (values, times) = (values.as_slice(), times.as_slice());
    s.with(|st| st.push(values, times, x, t));
}

/// Tells whether a value lies in an alarm range; a missing bound is
/// infinite.
///
/// # Arguments
///
/// * `x`       - The value.
/// * `has_lo`  - Whether there is a low bound.
/// * `lo`      - The low bound.
/// * `lo_incl` - Whether the low bound is in the range.
/// * `has_hi`  - Whether there is a high bound.
/// * `hi`      - The high bound.
/// * `hi_incl` - Whether the high bound is in the range.
///
/// # Returns
///
/// Whether `x` lies in the range.
#[ffi_export]
pub fn xtce_pk_in_band(
    x: f64,
    has_lo: bool,
    lo: f64,
    lo_incl: bool,
    has_hi: bool,
    hi: f64,
    hi_incl: bool,
) -> bool {
    packet::in_band(
        x,
        has_lo.then_some(lo),
        lo_incl,
        has_hi.then_some(hi),
        hi_incl,
    )
}

/// An enumeration alarm: the values `lo` to `hi` raise `level`.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_pk_label_alarm {
    /// The first value.
    pub lo: i64,
    /// The last value.
    pub hi: i64,
    /// The level they raise.
    pub level: c_int,
}

/// Finds the alarm level of an enumeration value.
///
/// # Arguments
///
/// * `x`      - The value.
/// * `labels` - The enumeration alarms.
/// * `def`    - The level when none holds `x`.
///
/// # Returns
///
/// The level of the first of `labels` holding `x`, else `def`.
#[ffi_export]
pub fn xtce_pk_enum_alarm(
    x: i64,
    labels: c_slice::Ref<'_, xtce_pk_label_alarm>,
    def: c_int,
) -> c_int {
    let labels = labels.as_slice().iter().map(|l| (l.lo, l.hi, l.level));
    algorithm::enum_alarm(x, labels, def)
}

/// A transition of a string alarm's automaton: it takes the bytes `lo` to
/// `hi` to state `next`.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_pk_dfa_trans {
    /// The first byte.
    pub lo: u8,
    /// The last byte.
    pub hi: u8,
    /// The state they lead to.
    pub next: u16,
}

impl From<xtce_pk_dfa_trans> for (u8, u8, u16) {
    /// Gives a transition as the Rust runtime holds one.
    ///
    /// # Arguments
    ///
    /// * `t` - The transition.
    ///
    /// # Returns
    ///
    /// (first byte, last byte, next state).
    fn from(t: xtce_pk_dfa_trans) -> Self {
        (t.lo, t.hi, t.next)
    }
}

/// An automaton over UTF-8 bytes that a string alarm's pattern compiles
/// to: state `q`'s transitions are `trans[starts[q]..starts[q + 1]]`.  It
/// starts in state 0.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_pk_dfa<'a> {
    /// Where each state's transitions start, and where the last ends.
    pub starts: c_slice::Ref<'a, u16>,
    /// The transitions.
    pub trans: c_slice::Ref<'a, xtce_pk_dfa_trans>,
    /// Whether each state accepts.
    pub accept: c_slice::Ref<'a, bool>,
}

/// A string alarm: strings that `dfa` accepts raise `level`.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_pk_pattern<'a> {
    /// The automaton.
    pub dfa: &'a xtce_pk_dfa<'a>,
    /// The level the strings it accepts raise.
    pub level: c_int,
}

/// Runs a string alarm's automaton over a string.
///
/// # Arguments
///
/// * `dfa` - The automaton.
/// * `s`   - The string, UTF-8.
///
/// # Returns
///
/// Whether `dfa` accepts all of `s`; false if `dfa` is malformed.
#[ffi_export]
pub fn xtce_pk_dfa_match<'a>(
    dfa: &'a xtce_pk_dfa<'a>,
    s: c_slice::Ref<'a, u8>,
) -> bool {
    packet::dfa_accepts(
        dfa.starts.as_slice(),
        dfa.trans.as_slice(),
        dfa.accept.as_slice(),
        s.as_slice(),
    )
}

/// Finds the alarm level of a string.
///
/// # Arguments
///
/// * `s`        - The string, UTF-8.
/// * `patterns` - The string alarms.
/// * `def`      - The level when none matches.
///
/// # Returns
///
/// The level of the first of `patterns` the string matches, else `def`.
#[ffi_export]
pub fn xtce_pk_pattern_alarm<'a>(
    s: c_slice::Ref<'a, u8>,
    patterns: c_slice::Ref<'a, xtce_pk_pattern<'a>>,
    def: c_int,
) -> c_int {
    patterns
        .as_slice()
        .iter()
        .find(|p| xtce_pk_dfa_match(p.dfa, s))
        .map_or(def, |p| p.level)
}
