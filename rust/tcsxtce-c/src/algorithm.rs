//! Custom algorithms' inputs and alarms: `xtce_pk_inputs`,
//! `xtce_pk_alarm_state` and their functions, on
//! [`tcsxtce::flat::algorithm`].
//!
//! String alarms' automata, `xtce_pk_dfa`, which generated C lays out as
//! constant tables, each with its size.

use core::ffi::c_int;

use safer_ffi::prelude::*;
use tcsxtce::flat::algorithm::{self, AlarmState, MAX_INPUTS};
use tcsxtce::packet;

use crate::error::Name;

/// The inputs of a custom algorithm, for the functions the application
/// supplies.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_pk_inputs {
    /// How many inputs there are; only the first `XTCE_PK_MAX_INPUTS` are
    /// kept.
    pub n: usize,
    /// The inputs.
    pub v: [f64; MAX_INPUTS],
}

/// Makes the inputs of a custom algorithm; the header's macro of the
/// same name takes the number of inputs and the inputs.
///
/// # Arguments
///
/// * `args` - How many inputs there are, then the inputs.
///
/// # Returns
///
/// The inputs, zeros after them.
#[ffi_export]
pub fn xtce_pk_inputs_of(args: c_slice::Ref<'_, f64>) -> xtce_pk_inputs {
    let mut x = xtce_pk_inputs {
        n: 0,
        v: [0.0; MAX_INPUTS],
    };
    x.n = algorithm::inputs_of(args.as_slice(), &mut x.v);
    x
}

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

/// Works out how much a value changed since an earlier sample: as a
/// percentage of that sample when `percent`, then per second when
/// `per_second`.
///
/// # Arguments
///
/// * `s`          - The parameter's monitor state.
/// * `values`     - The samples it keeps, one a slot.
/// * `times`      - Their times, in seconds.
/// * `x`          - The new value.
/// * `t`          - Its time, in seconds.
/// * `k`          - How many samples before `x` the earlier one is.
/// * `per_second` - Whether to give the change per second.
/// * `percent`    - Whether to give the change as a percentage.
/// * `out`        - Filled in with the change.
///
/// # Returns
///
/// True, or false when there is no such sample, or no change can be
/// worked out (no time between them, or a percentage of 0).
#[ffi_export]
#[allow(clippy::too_many_arguments)]
pub fn xtce_pk_alarm_change(
    s: &xtce_pk_alarm_state,
    values: c_slice::Ref<'_, f64>,
    times: c_slice::Ref<'_, f64>,
    x: f64,
    t: f64,
    k: usize,
    per_second: bool,
    percent: bool,
    out: &mut f64,
) -> bool {
    let (values, times) = (values.as_slice(), times.as_slice());
    match s.rust().change(values, times, x, t, k, per_second, percent) {
        Some(d) => {
            *out = d;
            true
        }
        None => false,
    }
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
