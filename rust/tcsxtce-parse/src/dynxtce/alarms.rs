//! Alarms, validity and algorithms: the alarm level of each field of a
//! packet with an alarm, on the packet alone or counting earlier samples
//! as an alarm monitor keeps them; whether the ValidityCondition of each
//! field with one holds; and the outputs of the MathAlgorithms and
//! CustomAlgorithms a packet triggers, as the generated code's
//! `alarms()`, `monitor()`, `validity()` and `algorithms()` give them.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock, PoisonError};

use crate::model::{
    Alarm, AlarmContext, AlarmCriteria, AlarmDef, Band, CustomAlarm, Encoding,
    Input, Local, Node, Num, OutForm, SiteStep, Term, Unset, VType, Validity,
    Watched, MAX_ALARM_RANK,
};
use crate::packet::{self as pk, AlarmLevel, Delta};
use num_bigint::Sign;
use num_traits::ToPrimitive;

use crate::dynxtce::interp::{self, Algorithm, Look, Val};

/// What an alarm monitor keeps for one parameter: the runtime's alarm
/// state, its samples kept in vectors sized when the monitor is made.
type State = pk::AlarmStateIn<Vec<f64>>;

/// The alarm state of each parameter of a mission whose alarms depend on
/// earlier samples, which [`crate::dynxtce::Mission::monitor_alarms`] reads and
/// updates, as the generated code's `AlarmMonitor` is.
#[derive(Debug, Clone)]
pub struct Monitor {
    /// The number of the mission it belongs to.
    pub(crate) mission: u64,
    /// Each monitored parameter's state.
    states: Vec<State>,
}

/// Which values a mission's alarm monitor keeps, and how many samples of
/// each: a value in an array has a state for each of its elements.
#[derive(Debug, Clone, Default)]
pub(crate) struct Monitored {
    /// The place of each value's first state, by its key
    /// ([`Watched::key`]).
    index: HashMap<String, usize>,
    /// The samples each state's change ranges look back at.
    history: Vec<usize>,
}

impl Monitored {
    /// Makes the list of a mission's monitored values.
    ///
    /// # Arguments
    ///
    /// * `list` - The model's.
    ///
    /// # Returns
    ///
    /// The list.
    pub(crate) fn new(list: &[Watched]) -> Self {
        let mut m = Monitored::default();
        for w in list {
            m.index.insert(w.key.clone(), m.history.len());
            let states = w.elements.max(1) as usize;
            let h = w.history.max(0) as usize;
            m.history.extend(std::iter::repeat_n(h, states));
        }
        m
    }

    /// Makes a monitor with no samples.
    ///
    /// # Arguments
    ///
    /// * `mission` - The number of the mission.
    ///
    /// # Returns
    ///
    /// The monitor.
    pub(crate) fn monitor(&self, mission: u64) -> Monitor {
        Monitor {
            mission,
            states: self
                .history
                .iter()
                .map(|&h| State::with_storage(vec![0.0; h], vec![0.0; h]))
                .collect(),
        }
    }
}

/// Says whether an alarm definition's level depends on earlier samples.
///
/// # Arguments
///
/// * `d` - The definition.
///
/// # Returns
///
/// Whether it does.
fn def_stateful(d: &AlarmDef) -> bool {
    d.change.is_some() || d.min_violations > 1 || d.min_conformance > 1
}

/// Says whether any of an alarm's definitions satisfies a test.
///
/// # Arguments
///
/// * `a` - The alarm.
/// * `f` - The test.
///
/// # Returns
///
/// Whether one does.
fn any_def(a: &Alarm, f: impl Fn(&AlarmDef) -> bool) -> bool {
    a.contexts.iter().any(|(_, d)| f(d)) || a.default.as_ref().is_some_and(&f)
}

/// Says whether criteria all hold; one that can't be evaluated doesn't.
///
/// # Arguments
///
/// * `terms` - The criteria.
/// * `vals`  - The values of the packet.
///
/// # Returns
///
/// Whether they do.
///
/// # Errors
///
/// `CriterionFailed`, when a custom algorithm in them reports that it
/// can't say whether its criterion holds: never read as not holding. Any
/// other error reads the criterion as not holding, as before custom
/// algorithms could fail.
fn holds_all(terms: &[Term], vals: &dyn Look) -> pk::Result<bool> {
    for t in terms {
        match interp::term(t, vals) {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(e @ pk::PacketError::CriterionFailed { .. }) => return Err(e),
            Err(_) => return Ok(false),
        }
    }
    Ok(true)
}

/// Values that note, for themselves, the first custom algorithm whose
/// function reported that it can't answer while they are read, so that
/// what evaluates alarms or validity after decoding can name it; all else
/// they take from the values they view.
pub(crate) struct Noted<'a> {
    /// The values.
    base: &'a dyn Look,
    /// The index of the first such algorithm's hook among the model's
    /// hooks, once one has failed; a OnceLock, as it is set from a shared
    /// reference and can be shared between threads.
    failed: OnceLock<usize>,
}

impl<'a> Noted<'a> {
    /// Makes the view, with nothing noted.
    ///
    /// # Arguments
    ///
    /// * `base` - The values.
    ///
    /// # Returns
    ///
    /// The view.
    pub(crate) fn new(base: &'a dyn Look) -> Self {
        Noted {
            base,
            failed: OnceLock::new(),
        }
    }

    /// Gives the first custom algorithm that failed while the view was
    /// read.
    ///
    /// # Returns
    ///
    /// The index of its hook among the model's hooks, or `None`.
    pub(crate) fn failed(&self) -> Option<usize> {
        self.failed.get().copied()
    }
}

impl Look for Noted<'_> {
    fn val(&self, id: i64) -> Option<&Val> {
        self.base.val(id)
    }

    fn raw(&self, id: i64) -> Option<&Val> {
        self.base.raw(id)
    }

    fn hooks(&self) -> &interp::HookTable {
        self.base.hooks()
    }

    fn rules(&self) -> interp::Rules {
        self.base.rules()
    }

    fn refuse(&self, f: interp::RawFault) {
        self.base.refuse(f)
    }

    fn note_unset(&self, id: i64) {
        self.base.note_unset(id)
    }

    fn note_hook(&self, hook: usize) {
        // Only the first is kept: it is the one reported.
        let _ = self.failed.set(hook);
    }

    fn waived(&self, criterion: usize) -> bool {
        self.base.waived(criterion)
    }
}

/// Why a value's alarm level or validity, or an algorithm's output, can't
/// be given: the runtime's error, naming the value or output, and the
/// custom algorithm that failed, if one did.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Fault<'n> {
    /// The value's name, as its alarm or validity is reported under, or
    /// the output parameter's.
    pub name: &'n str,
    /// The error: `PercentOfZero`, `CriterionFailed`, `AlarmFailed` or
    /// `AlarmLevel`.
    pub error: pk::PacketError,
    /// The index of the failed custom algorithm's hook among the model's
    /// hooks, or `None` for an error no algorithm gave.
    pub hook: Option<usize>,
}

/// Says whether a value that criteria read is absent: one the packet
/// doesn't hold, or one read from the current value table, which has none
/// of it yet, whose comparison the condition's no-value-yet point leaves
/// unevaluated (its `not-evaluated`); one whose comparison that point
/// decides, as holding or not, isn't.
///
/// # Arguments
///
/// * `t`    - The criteria.
/// * `vals` - The values of the packet.
///
/// # Returns
///
/// Whether one is.
fn reads_absent(t: &Term, vals: &dyn Look) -> bool {
    reads_one(t, vals, &|l| {
        vals.val(l.id).is_none()
            && l.table.as_ref().is_none_or(|t| t.unset == Unset::Absent)
    })
}

/// Says whether criteria read a value from the current value table that
/// the table has none of yet, and whose comparison the condition's
/// no-value-yet point leaves unevaluated (its `not-evaluated`).
///
/// # Arguments
///
/// * `t`    - The criteria.
/// * `vals` - The values of the packet.
///
/// # Returns
///
/// Whether they do.
fn reads_unset(t: &Term, vals: &dyn Look) -> bool {
    reads_one(t, vals, &|l| {
        vals.val(l.id).is_none()
            && l.table.as_ref().is_some_and(|t| t.unset == Unset::Absent)
    })
}

/// Says whether criteria read a value that meets a test: a side of a
/// comparison all of whose values do, or a custom criterion's input.
///
/// # Arguments
///
/// * `t`    - The criteria.
/// * `vals` - The values of the packet.
/// * `test` - The test.
///
/// # Returns
///
/// Whether they do.
fn reads_one(t: &Term, vals: &dyn Look, test: &dyn Fn(&Local) -> bool) -> bool {
    let recs = vals.recs();
    let meets = |l: &crate::dump::Shared<Local>| test(l.get(recs));
    match t {
        Term::AllOf(a) => {
            a.get(recs).terms.iter().any(|x| reads_one(x, vals, test))
        }
        Term::AnyOf(a) => {
            a.get(recs).terms.iter().any(|x| reads_one(x, vals, test))
        }
        Term::Custom(c) => c.get(recs).inputs.iter().any(|i| match i {
            Input::Value(l, ..) => meets(l),
            Input::Const(_) => false,
        }),
        // A side meets it where every value it may read does.
        Term::Criterion(c) => {
            let c = c.get(recs);
            c.tried(false).all(|l| meets(&l))
                || (c.other.is_some() && c.tried(true).all(|l| meets(&l)))
        }
    }
}

/// The values of a packet as what is evaluated after decoding sees them
/// under `--resolve-open validity-effect:withhold` and
/// `withhold-calibration` (undefined 119): a field marked
/// [`Local::withheld`] whose ValidityCondition doesn't hold is absent,
/// each condition seeing the other fields so and its own as it is. A
/// context calibrator's matches see them so too under
/// `withhold-calibration`, from the conditions it keeps
/// ([`crate::model::ContextCal::held`]).
pub(crate) struct Held<'a> {
    /// The values.
    base: &'a dyn Look,
    /// The ValidityConditions of the fields that may be withheld.
    list: &'a [Validity],
    /// The field whose own condition is being evaluated, which sees it as
    /// it is: its number.
    except: Option<i64>,
}

impl<'a> Held<'a> {
    /// Makes the view.
    ///
    /// # Arguments
    ///
    /// * `base`   - The values.
    /// * `list`   - The ValidityConditions of the fields that may be
    ///              withheld; those not marked [`Local::withheld`] never
    ///              are.
    /// * `except` - The number of a field always seen as it is.
    ///
    /// # Returns
    ///
    /// The view.
    pub(crate) fn new(
        base: &'a dyn Look,
        list: &'a [Validity],
        except: Option<i64>,
    ) -> Self {
        Held { base, list, except }
    }

    /// Says whether a value is withheld: a field marked
    /// [`Local::withheld`], not `except`, whose condition is evaluated and
    /// doesn't hold.
    ///
    /// # Arguments
    ///
    /// * `id` - The number of its Local.
    ///
    /// # Returns
    ///
    /// Whether it is.
    pub(crate) fn withheld(&self, id: i64) -> bool {
        if self.except == Some(id) {
            return false;
        }
        let recs = self.base.recs();
        let Some((_, lc, terms)) = self.list.iter().find(|v| {
            let l = v.1.get(recs);
            l.id == id && l.withheld
        }) else {
            return false;
        };
        // Its own condition sees it as it is; the compiler refuses
        // conditions that read one another in a loop. A custom algorithm
        // in it that fails leaves the value seen, and its failure noted
        // for what reads the view to report.
        let own = Held::new(self.base, self.list, Some(id));
        field_validity(lc.get(recs), terms, &own) == Ok(Some(false))
    }
}

impl Look for Held<'_> {
    fn val(&self, id: i64) -> Option<&Val> {
        if self.withheld(id) {
            None
        } else {
            self.base.val(id)
        }
    }

    fn raw(&self, id: i64) -> Option<&Val> {
        if self.withheld(id) {
            None
        } else {
            self.base.raw(id)
        }
    }

    fn hooks(&self) -> &interp::HookTable {
        self.base.hooks()
    }

    fn rules(&self) -> interp::Rules {
        self.base.rules()
    }

    fn refuse(&self, f: interp::RawFault) {
        self.base.refuse(f)
    }

    fn note_unset(&self, id: i64) {
        self.base.note_unset(id)
    }

    fn note_hook(&self, hook: usize) {
        self.base.note_hook(hook)
    }

    fn waived(&self, criterion: usize) -> bool {
        self.base.waived(criterion)
    }
}

/// Gives whether a field's ValidityCondition holds.
///
/// # Arguments
///
/// * `l`     - The field's Local.
/// * `terms` - The condition's criteria, bound to the packet.
/// * `vals`  - The values of the packet.
///
/// # Returns
///
/// Whether it holds, or `None` when the field or a value the condition
/// reads is absent.
///
/// # Errors
///
/// What [`holds_all`] gives.
fn field_validity(
    l: &Local,
    terms: &[Term],
    vals: &dyn Look,
) -> pk::Result<Option<bool>> {
    if vals.val(l.id).is_none() || terms.iter().any(|t| reads_absent(t, vals)) {
        return Ok(None);
    }
    holds_all(terms, vals).map(Some)
}

/// Gives whether the ValidityCondition of each field of a packet with one
/// holds.
///
/// # Arguments
///
/// * `n`    - The packet's node.
/// * `vals` - Its values.
/// * `f`    - Called with each field's XTCE name and validity: `None` when
///            the field or a value the condition reads is absent, or when
///            the condition can't be evaluated.
///
/// # Errors
///
/// What [`validity_each`] gives.
pub(crate) fn validity<'v>(
    n: &Node,
    vals: &'v dyn Look,
    f: &mut dyn FnMut(&str, Option<bool>),
) -> Result<(), Fault<'v>> {
    // Each is reported by its field's XTCE name, not the identifier
    // generated code gives the field.
    validity_each(n, vals, &mut |l, holds| f(&l.name, holds))
}

/// Evaluates the ValidityCondition of each field of a packet whose
/// parameter has one, giving each field's Local.
///
/// # Arguments
///
/// * `n`    - The packet's node.
/// * `vals` - The values of the packet.
/// * `f`    - Called with each such field's Local, in order, and whether
///            its condition holds: `None` when the field or a value the
///            condition reads is absent, or when the condition can't be
///            evaluated.
///
/// # Errors
///
/// A [`Fault`] naming the first field whose condition can't be
/// evaluated, as a custom algorithm in it, or in another field's
/// condition that withholds a value it reads, reports that it can't say
/// whether its criterion holds (`CriterionFailed`): that field is given
/// `None`, and the other fields are still evaluated and given.
pub(crate) fn validity_each<'v>(
    n: &Node,
    vals: &'v dyn Look,
    f: &mut dyn FnMut(&Local, Option<bool>),
) -> Result<(), Fault<'v>> {
    let mut failed = None;
    // Under a withhold reading each condition sees the other fields
    // withheld by theirs as absent.
    for (_, l, terms) in &n.validity {
        let l = l.get(vals.recs());
        let noted = Noted::new(vals);
        let own = Held::new(&noted, &n.validity, Some(l.id));
        let got = field_validity(l, terms, &own);
        // A failure noted where it couldn't be returned, as in the
        // condition of a field it withholds, fails it too.
        let got = match (got, noted.failed()) {
            (Ok(_), Some(_)) => {
                Err(pk::PacketError::CriterionFailed { algorithm: "" })
            }
            (got, _) => got,
        };
        match got {
            Ok(v) => f(l, v),
            Err(error) => {
                f(l, None);
                failed.get_or_insert(Fault {
                    name: &l.name,
                    error,
                    hook: noted.failed(),
                });
            }
        }
    }
    failed.map_or(Ok(()), Err)
}

/// Says whether a field's ValidityCondition doesn't hold, when its
/// parameter has one.
///
/// # Arguments
///
/// * `n`    - The packet's node.
/// * `l`    - The field's Local.
/// * `vals` - The values of the packet.
///
/// # Returns
///
/// True only when the condition is evaluated and is false.
fn invalid(n: &Node, l: &crate::dump::Shared<Local>, vals: &dyn Look) -> bool {
    n.validity.iter().any(|(_, v, terms)| {
        let v = v.get(vals.recs());
        let own = Held::new(vals, &n.validity, Some(v.id));
        v.id == l.get(vals.recs()).id
            && field_validity(v, terms, &own) == Ok(Some(false))
    })
}

/// Compares a value with an integer band's bound.
///
/// # Arguments
///
/// * `x` - The value.
/// * `n` - The bound.
///
/// # Returns
///
/// How the value compares with it, or `None` if they don't compare.
fn cmp_bound(x: &Val, n: &Num) -> Option<Ordering> {
    match (x, n) {
        (Val::Int(i), Num::Int(b)) => Some(match b.to_i128() {
            Some(v) => i.cmp(&v),
            // Past every value of the field.
            None if b.sign() == Sign::Minus => Ordering::Greater,
            None => Ordering::Less,
        }),
        (Val::Big(i), Num::Int(b)) => Some(crate::dynxtce::wide::cmp_big(i, b)),
        (x, n) => interp::math_value(x).ok()?.partial_cmp(&n.as_f64()),
    }
}

/// Raises a level to a band's if a float violates the band.
///
/// # Arguments
///
/// * `b`  - The band.
/// * `x`  - The value.
/// * `lv` - The level.
fn band_f64(b: &Band, x: f64, lv: &mut u8) {
    let lo = b.lo.as_ref().map(Num::as_f64);
    let hi = b.hi.as_ref().map(Num::as_f64);
    if pk::in_band(x, lo, b.lo_incl, hi, b.hi_incl) == b.inside {
        *lv = (*lv).max(b.level as u8);
    }
}

/// Raises a level to a band's if a value violates the band.
///
/// # Arguments
///
/// * `b`  - The band.
/// * `x`  - The value.
/// * `vt` - Its type.
/// * `lv` - The level.
fn band(b: &Band, x: &Val, vt: &VType, lv: &mut u8) {
    if vt.kind != "int" {
        if let Ok(v) = interp::math_value(x) {
            band_f64(b, v, lv);
        }
        return;
    }
    // Integers are compared exactly, both bounds in the band.
    let above = |n: &Num| cmp_bound(x, n).is_some_and(|o| o != Ordering::Less);
    let below =
        |n: &Num| cmp_bound(x, n).is_some_and(|o| o != Ordering::Greater);
    let inside =
        b.lo.as_ref().is_none_or(above) && b.hi.as_ref().is_none_or(below);
    if inside == b.inside {
        *lv = (*lv).max(b.level as u8);
    }
}

/// The state of a parameter an alarm monitor keeps, while one of its
/// samples is evaluated.
struct Live<'s> {
    /// The state.
    s: &'s mut State,
    /// The sample's time, in seconds.
    t: f64,
    /// The samples in alarm in a row that raise it.
    mv: u32,
    /// The samples out of alarm in a row that clear it.
    mc: u32,
    /// Whether a change range's change was a percentage of a sample of
    /// 0, which can't be judged.
    fault: bool,
    /// Whether a change range had too few samples before this one to
    /// judge it, under `--resolve-open change-too-few:no-level`, so that
    /// it has no level; or, under `change-unjudged:no-level`, one falls
    /// between those it judges.
    wait: bool,
    /// Whether this sample falls between those a change range judges,
    /// under `--resolve-open change-unjudged:carry-previous`, so that it
    /// keeps the level last reported.
    carry: bool,
    /// Which of the alarm's definitions gave the sample its level: a
    /// context's place among the alarm's, from 0, or their count for the
    /// default; the monitor remembers it, under `--resolve-open
    /// context-held-alarm:alarm-state`.
    arm: u32,
}

/// Raises a level to the one an alarm definition gives a value.
///
/// # Arguments
///
/// * `ad`   - The definition.
/// * `x`    - The value.
/// * `vt`   - Its type, an array's element's for an array.
/// * `vals` - The values of the packet, which criteria and custom alarms
///            read.
/// * `live` - The monitored state, to check change ranges and take the
///            definition's minViolations and minConformance.
/// * `lv`   - The level.
///
/// # Errors
///
/// `AlarmFailed` when its custom alarm algorithm's function gives no
/// level, `AlarmLevel` when it gives one above 5, and `CriterionFailed`
/// when a custom algorithm in a condition can't say whether it holds;
/// the algorithm is noted in `vals` (see [`Look::note_hook`]).
fn alarm_def(
    ad: &AlarmDef,
    x: &Val,
    vt: &VType,
    vals: &dyn Look,
    live: Option<&mut Live<'_>>,
    lv: &mut u8,
) -> pk::Result<()> {
    if let Some(l) = live {
        if let (Some(c), Ok(v)) = (&ad.change, interp::math_value(x)) {
            match l.s.change(v, l.t, c.rule()) {
                Delta::Change(d) => {
                    // change-sign:absolute compares the change's size.
                    let d = if c.absolute { d.abs() } else { d };
                    for b in &c.bands {
                        band_f64(b, d, lv);
                    }
                }
                Delta::PercentOfZero => l.fault = true,
                // Too few samples before it: no level, under
                // change-too-few:no-level.
                Delta::Wait if c.no_level => l.wait = true,
                // Between the samples judged under
                // change-sample-span:decimate: no level, or the last
                // one, as change-unjudged says.
                Delta::Skip if c.unjudged_none => l.wait = true,
                Delta::Skip if c.unjudged_carry => l.carry = true,
                // No time between the samples, too few of them under
                // change-too-few:normal, or one between those judged
                // under change-unjudged:normal: the range raises nothing.
                _ => {}
            }
        }
        if (ad.min_violations, ad.min_conformance) != (1, 1) {
            l.mv = ad.min_violations as u32;
            l.mc = ad.min_conformance as u32;
        }
    }
    for b in &ad.bands {
        band(b, x, vt, lv);
    }
    if vt.kind == "enum" && (!ad.labels.is_empty() || ad.default != 0) {
        let v = match x {
            Val::Enum(i) => Some(*i),
            Val::Big(b) => crate::dynxtce::wide::to_i64(b),
            _ => None,
        };
        let level = v
            .and_then(|v| ad.labels.iter().find(|l| l.0 <= v && v <= l.1))
            .map_or(ad.default, |l| l.2);
        *lv = (*lv).max(level as u8);
    }
    if vt.kind == "string" && (!ad.patterns.is_empty() || ad.default != 0) {
        if let Val::Str(s) = x {
            let level = ad
                .patterns
                .iter()
                .find(|(d, _)| {
                    pk::dfa_accepts(
                        &d.starts,
                        &d.trans,
                        &d.accept,
                        s.as_bytes(),
                    )
                })
                .map_or(ad.default, |p| p.1);
            *lv = (*lv).max(level as u8);
        }
    }
    if let Some(CustomAlarm::Bound(h, inputs)) = &ad.custom {
        // 0, normal, while its function isn't set, or while an input it
        // reads is absent; an error when the function gives no level, or
        // one above 5, severe.
        let level = match vals.hooks().get(h.get(vals.recs())) {
            Ok(Algorithm::Alarm(f)) => {
                match interp::with_inputs(h, inputs, vals, |x| f(x)) {
                    Ok(Some(l)) => pk::alarm_level("field", "field", l),
                    Ok(None) => Err(pk::PacketError::AlarmFailed {
                        field: "field",
                        algorithm: "field",
                    }),
                    Err(_) => Ok(0),
                }
                .inspect_err(|_| vals.note_hook(h.index()))?
            }
            _ => 0,
        };
        *lv = (*lv).max(level);
    }
    for (level, c) in &ad.conditions {
        if let AlarmCriteria::Bound(terms) = c {
            if holds_all(terms, vals)? {
                *lv = (*lv).max(*level as u8);
            }
        }
    }
    Ok(())
}

/// Gives the level an alarm gives one value, from the definitions of its
/// contexts whose criteria hold, as `--resolve-open context-alarms`
/// reads them: the first's (`first-active`); the most severe level of
/// any (`most-severe`); or the first's that raises a level, going on
/// to the next and then to the default while each raises none
/// (`fall-through`). The default applies when no context's criteria
/// hold. A disabled definition reached ends the search with no alarm,
/// as the XTCE 1.3 schema's annotation of `disabled` says: under
/// `most-severe`, any disabled context whose criteria hold gives none,
/// whatever the others give. A monitored value's minViolations and
/// minConformance are those of the definition whose level is given:
/// under `most-severe` the first of those giving the most severe level,
/// and under `fall-through` the last one evaluated; a disabled one's are
/// both 1. Under `fall-through` with `--resolve-open
/// context-held-alarm:alarm-state`, a monitored context whose criteria
/// hold and that holds the alarm raised, waiting for its own
/// minConformance samples in limits, ends the search with its own level,
/// as [`pk::AlarmStateIn::holds`] says, and the monitor is told which
/// definition gave the level. An alarm with contexts and no default
/// gives a value no level where none of its contexts' criteria hold,
/// under `--resolve-open context-none-active:no-level` (incomplete 42),
/// and the level normal otherwise; the monitored state's minViolations,
/// minConformance and definition are then left as they were.
///
/// # Arguments
///
/// * `a`    - The alarm.
/// * `x`    - The value.
/// * `vt`   - Its type, an array's element's for an array.
/// * `vals` - The values of the packet.
/// * `live` - The monitored state, if the alarm is monitored.
///
/// # Returns
///
/// The level, 0 for normal, or `None` for no level.
///
/// # Errors
///
/// What [`alarm_def`] gives, and `CriterionFailed` when a custom
/// algorithm in a context's criteria can't say whether they hold.
fn level_of(
    a: &Alarm,
    x: &Val,
    vt: &VType,
    vals: &dyn Look,
    mut live: Option<&mut Live<'_>>,
) -> pk::Result<Option<u8>> {
    let rules = vals.rules();
    // The first error of a context's criteria, which are evaluated only
    // as far as the search goes, as they were before they could fail: one
    // that fails doesn't hold, and the error is given once the search
    // ends.
    let mut failed = None;
    // Each context whose criteria hold, with its place.
    let mut active = a
        .contexts
        .iter()
        .enumerate()
        .filter(|(_, (c, _))| match c {
            AlarmContext::Bound(t) => holds_all(t, vals).unwrap_or_else(|e| {
                failed.get_or_insert(e);
                false
            }),
            AlarmContext::Unbound(_) => false,
        })
        .map(|(k, (_, d))| (k as u32, d))
        .peekable();
    let none_active = active.peek().is_none();
    if none_active
        && rules.unmatched_no_level
        && a.default.is_none()
        && !a.contexts.is_empty()
    {
        // Every context's criteria were evaluated to find none held.
        return match failed {
            Some(e) => Err(e),
            None => Ok(None),
        };
    }
    // The level one definition gives, and the minViolations and
    // minConformance it sets.
    let one = |d: &AlarmDef,
               live: &mut Option<&mut Live<'_>>|
     -> pk::Result<(u8, (u32, u32))> {
        let mut lv = 0;
        match live.as_deref_mut() {
            Some(l) => {
                (l.mv, l.mc) = (1, 1);
                alarm_def(d, x, vt, vals, Some(&mut *l), &mut lv)?;
                Ok((lv, (l.mv, l.mc)))
            }
            None => {
                alarm_def(d, x, vt, vals, None, &mut lv)?;
                Ok((lv, (1, 1)))
            }
        }
    };
    let mut got: Option<(u8, (u32, u32))> = None;
    // The definition that gives the level.
    let mut arm = 0;
    let default = a.default.as_ref().map(|d| (a.contexts.len() as u32, d));
    if rules.most_severe_contexts && !none_active {
        let active: Vec<(u32, &AlarmDef)> = active.collect();
        if !active.iter().any(|(_, d)| d.disabled) {
            for (_, d) in active {
                let g = one(d, &mut live)?;
                if got.is_none_or(|(lv, _)| g.0 > lv) {
                    got = Some(g);
                }
            }
        }
    } else if rules.fall_through_contexts {
        for (k, d) in active.chain(default) {
            if d.disabled {
                got = None;
                break;
            }
            let g = one(d, &mut live)?;
            got = Some(g);
            arm = k;
            if g.0 > 0 {
                break;
            }
            // A context that holds the alarm judges the sample itself;
            // the state is changed only once the level is reported, so it
            // is read here as the sample found it.
            let mc = d.min_conformance.max(1) as u32;
            if rules.held_contexts
                && live.as_deref().is_some_and(|l| l.s.holds(k, mc))
            {
                break;
            }
        }
    } else if let Some((_, d)) = active.next().or(default) {
        if !d.disabled {
            got = Some(one(d, &mut live)?);
        }
    }
    if let Some(e) = failed {
        return Err(e);
    }
    let (lv, persist) = got.unwrap_or((0, (1, 1)));
    if let Some(l) = live {
        (l.mv, l.mc) = persist;
        l.arm = arm;
    }
    Ok(Some(lv))
}

/// Gives a value's alarm level, counting earlier samples when the
/// monitor keeps its state.
///
/// # Arguments
///
/// * `a`     - Its alarm, bound to the packet.
/// * `x`     - The value.
/// * `vt`    - Its type.
/// * `vals`  - The values of the packet.
/// * `state` - Its monitored state and the sample's time, to count
///             earlier samples.
///
/// # Returns
///
/// The level, or `None` when an alarm context reads a value the current
/// value table has none of yet, under `--resolve-open
/// no-value-yet-context:not-evaluated`, or when a change range had too
/// few samples before this one to judge it, under `--resolve-open
/// change-too-few:no-level`, or this one falls between those it judges,
/// under `change-unjudged:no-level`, or when none of the contexts of an
/// alarm with no default hold, under `context-none-active:no-level`: the
/// sample is recorded, but not counted.
/// Under `change-unjudged:carry-previous`, such a sample is recorded,
/// not counted, and has the level last reported.
///
/// # Errors
///
/// `PercentOfZero` when a change range's change is a percentage of a
/// sample of 0, which can't be judged under `--resolve-open
/// percent-change-baseline-zero:error`: the sample has no level, and is
/// recorded but not counted. What [`level_of`] gives, when a custom
/// algorithm fails: the sample has no level, and is neither recorded nor
/// counted.
fn value_level(
    a: &Alarm,
    x: &Val,
    vt: &VType,
    vals: &dyn Look,
    state: Option<(&mut State, f64)>,
) -> pk::Result<Option<AlarmLevel>> {
    // A context that reads a value the current value table has none of
    // yet, under no-value-yet-context:not-evaluated: no context is
    // judged, and the sample has no level, recorded and counted by no
    // monitor.
    let unjudged = a.contexts.iter().any(|(c, _)| match c {
        AlarmContext::Bound(t) => t.iter().any(|t| reads_unset(t, vals)),
        AlarmContext::Unbound(_) => false,
    });
    if unjudged {
        return Ok(None);
    }
    let mut live = state.map(|(s, t)| Live {
        s,
        t,
        mv: 1,
        mc: 1,
        fault: false,
        wait: false,
        carry: false,
        arm: 0,
    });
    let lv = level_of(a, x, vt, vals, live.as_mut())?;
    let Some(l) = live else {
        return Ok(lv.map(AlarmLevel::from_index));
    };
    let history =
        any_def(a, |d| d.change.as_ref().is_some_and(|c| c.samples > 0));
    if history {
        if let Ok(v) = interp::math_value(x) {
            l.s.push(v, l.t);
        }
    }
    if l.fault {
        // Recorded, but not counted.
        return Err(pk::PacketError::PercentOfZero { field: "field" });
    }
    // No level, from a change range that can't judge the sample
    // (l.wait), or from no context holding under
    // context-none-active:no-level: recorded, but not counted.
    let (Some(lv), false) = (lv, l.wait) else {
        return Ok(None);
    };
    if l.carry {
        // Recorded, not counted, keeping the level last reported.
        return Ok(Some(AlarmLevel::from_index(l.s.level())));
    }
    Ok(Some(AlarmLevel::from_index(
        l.s.update_from(lv, l.mv, l.mc, l.arm),
    )))
}

/// Where [`visit`] is inside a field: the indices so far and the place of
/// the value's monitored state among those of its alarm.
struct At {
    /// The indices so far, the first `rank` of them used.
    index: [u32; MAX_ALARM_RANK],
    /// How many there are.
    rank: usize,
    /// The place of the value's state: each array's element's place,
    /// counted in the arrays' largest counts.
    state: usize,
}

/// What [`visit`] calls with each value it finds: the value, its type,
/// its indices and the place of its state.
type Leaf<'a> = dyn FnMut(&Val, &VType, &[u32], usize) + 'a;

/// What [`levels`] calls with each value: its name, its indices and its
/// level.
type LevelOf<'a> = dyn FnMut(&str, &[u32], Option<AlarmLevel>) + 'a;

/// Finds the values a site's steps lead to inside a field's value: one,
/// or each element decoded of the arrays on the way.
///
/// # Arguments
///
/// * `v`     - The value so far.
/// * `vt`    - Its type.
/// * `steps` - The steps still to take.
/// * `at`    - The indices and state place so far.
/// * `leaf`  - Called with each value found, its type, its indices and
///             the place of its state.
fn visit(
    v: &Val,
    vt: &VType,
    steps: &[SiteStep],
    at: &mut At,
    leaf: &mut Leaf<'_>,
) {
    match steps.split_first() {
        None => leaf(v, vt, &at.index[..at.rank], at.state),
        Some((SiteStep::Member(i), rest)) => {
            let (Encoding::Aggregate(e), Val::Agg(ms)) = (&vt.enc, v) else {
                return;
            };
            let i = *i as usize;
            let x = ms.get(i).and_then(Val::held);
            if let (Some(m), Some(x)) = (e.members.get(i), x) {
                visit(x, &m.vtype, rest, at, leaf);
            }
        }
        Some((SiteStep::Elements, rest)) => {
            let (Encoding::Array(e), Val::Arr(es, used)) = (&vt.enc, v) else {
                return;
            };
            let (sizes, starts, dims) = e.index_dims();
            let most = e.count.max_total().max(1) as usize;
            let (rank, state) = (at.rank, at.state);
            if rank + dims > MAX_ALARM_RANK {
                return;
            }
            for (i, x) in es[..*used].iter().enumerate() {
                pk::alarm_index(
                    i,
                    *used,
                    &sizes[..dims],
                    &starts[..dims],
                    &mut at.index[rank..rank + dims],
                );
                if e.column_major {
                    // The dimensions are listed last first.
                    at.index[rank..rank + dims].reverse();
                }
                at.rank = rank + dims;
                at.state = state * most + i;
                visit(x, &e.elem, rest, at, leaf);
            }
            at.rank = rank;
            at.state = state;
        }
    }
}

/// Gives the alarm level of each value of a packet with an alarm: one for
/// each such value in no array, and one for each element decoded of an
/// array. A value whose parameter's ValidityCondition doesn't hold has
/// none, and the monitor neither counts nor records it, unless its site
/// says otherwise (`--resolve-open validity-effect:mark-only`).
///
/// # Arguments
///
/// * `n`       - The packet's node.
/// * `vals`    - Its values.
/// * `monitor` - The alarm monitor, its plan and the sample's time, to
///               count earlier samples for alarms that depend on them and
///               record this one; `None` to count only this one.
/// * `command` - Whether to give only the values whose alarm is of a
///               parameter type a CommandMetaData defines, as
///               `--resolve-open command-alarm-check:on-set` checks on a
///               value set (undefined 153).
/// * `f`       - Called with each value's name (XTCE names, `[]` where
///               each index goes), its indices and its level, `None` when
///               the value is absent or not valid, when an alarm context
///               reads a value the current value table has none of yet
///               under `--resolve-open
///               no-value-yet-context:not-evaluated`, or when a change
///               range has too few samples before it to judge it under
///               `--resolve-open change-too-few:no-level`, or its change
///               is a percentage of a sample of 0.
///
/// # Errors
///
/// A [`Fault`] naming the first value, as `f` is given it, that can't be
/// judged: `PercentOfZero`, when its change range's change is a
/// percentage of a sample of 0, which can't be judged under
/// `--resolve-open percent-change-baseline-zero:error` (its sample is
/// recorded but not counted toward minViolations); `AlarmFailed` or
/// `AlarmLevel`, when its custom alarm algorithm's function gives no
/// level, or one above 5; `CriterionFailed`, when a custom algorithm in
/// a context's or a condition's criteria, or in a ValidityCondition, can't
/// say whether they hold. That value has no level, and the packet's other
/// values are still judged and given to `f`.
pub(crate) fn levels<'n>(
    n: &'n Node,
    vals: &dyn Look,
    mut monitor: Option<(&mut Monitor, &Monitored, f64)>,
    command: bool,
    f: &mut LevelOf<'_>,
) -> Result<(), Fault<'n>> {
    // The first value that can't be judged.
    let mut failed = None;
    for site in n.alarms.iter().filter(|s| !command || s.alarm.command) {
        let l = site.local.get(vals.recs());
        let a = &site.alarm;
        let Some(v) = vals.val(l.id) else {
            // An absent array has no elements to report.
            if !site.in_array() {
                f(&site.xtce, &[], None);
            }
            continue;
        };
        // A custom algorithm that fails, in the alarm or in a
        // ValidityCondition, is noted here.
        let noted = Noted::new(vals);
        // A ValidityCondition that can't be evaluated leaves the value with
        // no level, as one that doesn't hold does.
        let invalid = (site.mute_invalid && invalid(n, &site.local, &noted))
            || noted.failed().is_some();
        // Its alarm sees the other fields a withhold reading withholds as
        // absent.
        let seen = Held::new(&noted, &n.validity, Some(l.id));
        let first = match &monitor {
            Some((_, plan, _)) if any_def(a, def_stateful) => {
                plan.index.get(a.key.as_str()).copied()
            }
            _ => None,
        };
        let mut at = At {
            index: [0; MAX_ALARM_RANK],
            rank: 0,
            state: 0,
        };
        let mut fault = None;
        visit(v, l.vt(), &site.steps, &mut at, &mut |x, vt, index, k| {
            if invalid {
                f(&site.xtce, index, None);
                return;
            }
            let state = match (&mut monitor, first) {
                (Some((m, _, t)), Some(i)) => {
                    m.states.get_mut(i + k).map(|s| (s, *t))
                }
                _ => None,
            };
            match value_level(a, x, vt, &seen, state) {
                // One whose alarm reads a value whose ValidityCondition, which
                // could withhold it, can't be evaluated has no level either.
                Ok(lv) if noted.failed().is_none() => f(&site.xtce, index, lv),
                Ok(_) => f(&site.xtce, index, None),
                Err(e) => {
                    f(&site.xtce, index, None);
                    fault.get_or_insert(e);
                }
            }
        });
        // A failure noted where it couldn't be returned, as in the
        // ValidityCondition that marks the value, fails it too.
        let fault = fault.or_else(|| {
            noted
                .failed()
                .map(|_| pk::PacketError::CriterionFailed { algorithm: "" })
        });
        if let (Some(error), None) = (fault, &failed) {
            failed = Some(Fault {
                name: site.xtce.as_str(),
                error,
                hook: noted.failed(),
            });
        }
    }
    failed.map_or(Ok(()), Err)
}

/// Says whether an algorithm is given a value that is withheld.
///
/// # Arguments
///
/// * `alg`  - The algorithm, bound to the packet.
/// * `seen` - The packet's values, as the algorithms see them.
///
/// # Returns
///
/// Whether it is.
fn reads_withheld(alg: &crate::model::Algorithm, seen: &Held<'_>) -> bool {
    let recs = seen.base.recs();
    let input = alg.inputs.iter().any(|i| match i {
        Input::Value(l, ..) => seen.withheld(l.get(recs).id),
        Input::Const(_) => false,
    });
    let mut refs = Vec::new();
    if let Some(e) = &alg.expr {
        crate::compile::bind::expr_refs(e, &mut refs);
    }
    input
        || refs.iter().any(|r| {
            r.get(recs)
                .local
                .is_some_and(|l| seen.withheld(l.get(recs).id))
        })
}

/// Makes the double an algorithm gave what its output becomes, as
/// `--resolve-open algorithm-output` says (undefined 48).
///
/// # Arguments
///
/// * `form` - What the output becomes.
/// * `x`    - The double, or `None` when the output has none.
///
/// # Returns
///
/// The output's value, an enumeration's label borrowed from `form`.
pub(crate) fn derive(form: &OutForm, x: Option<f64>) -> pk::Derived<'_> {
    match form {
        OutForm::Double => pk::Derived::float(x),
        OutForm::Int { lo, hi, rounding } => {
            pk::derive_int(x, *lo, *hi, *rounding)
        }
        OutForm::Enum { labels, rounding } => pk::derive_enum(
            x,
            *rounding,
            labels
                .iter()
                .map(|l| (l.value, l.max_value, l.label.as_str())),
        ),
        OutForm::Bool => pk::derive_bool(x),
    }
}

/// Gives the output of each MathAlgorithm and CustomAlgorithm a packet
/// triggers.
///
/// # Arguments
///
/// * `n`    - The packet's node.
/// * `vals` - Its values.
/// * `room` - Where a CustomAlgorithm's function writes its outputs, room
///            for as many as the mission's largest gives, made at setup.
/// * `f`    - Called with each output parameter's XTCE name and value:
///            `Absent` when an input is absent or a custom algorithm's
///            function isn't set or gives none, or when whether a value it
///            reads is withheld can't be said (see Errors).
///
/// # Errors
///
/// `CriterionFailed`, naming the first such output and the algorithm,
/// when a custom algorithm in the ValidityCondition of a value that an
/// algorithm reads, under `--resolve-open validity-effect:withhold`,
/// reports that it can't say whether its criterion holds: that output is
/// given as `Absent`, and the others are still given.
pub(crate) fn outputs<'n>(
    n: &'n Node,
    vals: &dyn Look,
    room: &Mutex<Vec<f64>>,
    f: &mut dyn FnMut(&str, pk::Derived<'_>),
) -> Result<(), Fault<'n>> {
    // A function that panicked while the room was locked leaves the lock
    // poisoned, but nothing a later call reads: each is given its outputs
    // zeroed.
    let mut room = room.lock().unwrap_or_else(PoisonError::into_inner);
    let mut failed = None;
    for alg in &n.algorithms {
        // The algorithms see the fields a withhold reading withholds as
        // absent; under withheld-input:skip one given one doesn't run.
        // Each notes, for itself, a custom algorithm in a ValidityCondition
        // that can't say whether it holds.
        let noted = Noted::new(vals);
        let seen = Held::new(&noted, &n.validity, None);
        let skip = n.skip_withheld && reads_withheld(alg, &seen);
        let v = match (&alg.hook, &alg.expr) {
            _ if skip => None,
            (Some(sh), _) => {
                let h = sh.get(vals.recs());
                let k = h.outputs.max(0) as usize;
                let i = alg.index.max(0) as usize;
                match (vals.hooks().get(h), room.get_mut(..k)) {
                    (Ok(Algorithm::Outputs(g)), Some(out)) => {
                        out.fill(0.0);
                        interp::with_inputs(sh, &alg.inputs, &seen, |x| {
                            g(x, out)
                        })
                        .ok()
                        .filter(|ok| *ok)
                        .and_then(|_| out.get(i).copied())
                    }
                    _ => None,
                }
            }
            // An operation XTCE leaves undefined fails the output
            // (undefined 47); a value it reads that isn't there leaves it
            // absent.
            (None, Some(e)) => match interp::math(e, 0.0, &seen) {
                Ok(x) => Some(x),
                Err(pk::PacketError::Undefined { .. }) => {
                    f(
                        alg.output_name(),
                        pk::Derived::Failed(pk::OutputError::Undefined),
                    );
                    continue;
                }
                Err(_) => None,
            },
            (None, None) => None,
        };
        let d = match &alg.cal {
            // Under algorithm-output-value:raw (undefined 100), the double
            // is the raw value, which the calibrator makes the output's.
            Some(cal) => pk::derive_calibrated(
                v,
                |x| interp::apply(Some(cal), x, vals),
                |y| derive(&alg.form, y),
            ),
            None => derive(&alg.form, v),
        };
        // One whose inputs can't be told withheld or not has no output.
        let d = match noted.failed() {
            Some(hook) => {
                if failed.is_none() {
                    failed = Some(Fault {
                        name: alg.output_name(),
                        error: pk::PacketError::CriterionFailed {
                            algorithm: "",
                        },
                        hook: Some(hook),
                    });
                }
                pk::Derived::float(None)
            }
            None => d,
        };
        // The output parameter's XTCE name, not the identifier generated
        // code gives it, which differs where the name is reserved there
        // or isn't in snake case.
        f(alg.output_name(), d);
    }
    failed.map_or(Ok(()), Err)
}
