//! A parameter type's alarms: its DefaultAlarm and ContextAlarmList, as
//! the Python parser's `alarm` and `alarm_def` make them.

use crate::generated as x;

use super::types::{check_calendar_unit, int_band, time_unit};
use super::xtype::{AlarmView, RangesRef, XType};
use super::{qname, AlgorithmDef, Compiler};
use crate::dump::Elem;
use crate::model::{
    invalid, unsupported, Alarm, AlarmContext, AlarmCriteria, AlarmDef, Band,
    Change, CustomAlarm, Error, Key, Num, Result, VType, LEVELS,
};
use crate::packet::in_band;
use crate::pyfmt::repr;
use crate::regex::{compile_match, same_strings};
use crate::resolve::{rejected, Resolutions};

/// Gives the index of a concern level.
///
/// # Arguments
///
/// * `level` - The level.
///
/// # Returns
///
/// Its index in [`LEVELS`].
fn level_of(level: x::ConcernLevelsType) -> i64 {
    LEVELS
        .iter()
        .position(|l| *l == level.as_str())
        .expect("an XTCE concern level") as i64
}

/// The bounds of an alarm range, as the Python reads them.
struct Bounds {
    /// minInclusive.
    min_inclusive: Option<f64>,
    /// minExclusive.
    min_exclusive: Option<f64>,
    /// maxInclusive.
    max_inclusive: Option<f64>,
    /// maxExclusive.
    max_exclusive: Option<f64>,
}

/// Converts one alarm range to a band. Outside, an inclusive bound is on
/// the side in alarm, as the Element Description's example
/// (4.3.2.3.7.2.1, p. 4-58) has it, where the specification and the
/// schema leave it open (ambiguous 13), unless `--match-implementation
/// alarm-bounds:yamcs` puts it on the normal side, as Yamcs does.
///
/// # Arguments
///
/// * `r`      - The range's bounds.
/// * `level`  - The alarm level, an index into [`LEVELS`].
/// * `inside` - Whether a value inside the range is in alarm.
/// * `unit`   - The seconds in its units, for a time; 1 otherwise.
/// * `res`    - The resolutions of what XTCE leaves open.
///
/// # Returns
///
/// The band.
fn band(
    r: &Bounds,
    level: i64,
    inside: bool,
    unit: f64,
    res: &Resolutions,
) -> Band {
    let lo = r.min_inclusive.or(r.min_exclusive);
    let hi = r.max_inclusive.or(r.max_exclusive);
    // The band's bounds are the normal values'.
    let alarm_side = !inside && res.departs("alarm-bounds").is_none();
    Band {
        level,
        lo: lo.map(|v| Num::Float(v * unit)),
        lo_incl: if alarm_side {
            r.min_inclusive.is_none()
        } else {
            r.min_exclusive.is_none()
        },
        hi: hi.map(|v| Num::Float(v * unit)),
        hi_incl: if alarm_side {
            r.max_inclusive.is_none()
        } else {
            r.max_exclusive.is_none()
        },
        inside,
    }
}

/// Refuses a range with two minimums or two maximums, which XTCE says
/// "would not make sense".
///
/// # Arguments
///
/// * `r`      - The range's bounds.
/// * `what`   - What it is, for the message.
/// * `where_` - What has it, for the message.
///
/// # Errors
///
/// Invalid, if it has them.
fn both_bounds(r: &Bounds, what: &str, where_: &str) -> Result<()> {
    for (end, inc, exc) in [
        ("min", r.min_inclusive, r.min_exclusive),
        ("max", r.max_inclusive, r.max_exclusive),
    ] {
        if inc.is_some() && exc.is_some() {
            return invalid(format!(
                "{where_}: {what} has both {end}Inclusive and {end}Exclusive, \
                 which XTCE says would not make sense"
            ));
        }
    }
    Ok(())
}

/// Refuses an enumeration type whose alarms name a label it doesn't
/// have. XTCE asks for the check: "An additional check needs to be
/// performed to ensure that the enumeration values in the alarms are
/// valid enumeration values for the Parameter" (XTCE 1.3 schema, line 6080).
///
/// # Arguments
///
/// * `t`      - The XTCE type, with what it inherits.
/// * `vt`     - Its compiled type, with its labels.
/// * `where_` - What it is, for the message.
///
/// # Errors
///
/// Invalid, if one names a label it doesn't have.
pub(crate) fn check_alarm_labels(
    t: &XType,
    vt: &VType,
    where_: &str,
) -> Result<()> {
    let (da, cl) = t.alarms();
    let owners = da
        .into_iter()
        .map(|a| ("its DefaultAlarm".to_string(), a))
        .chain(
            cl.into_iter()
                .flatten()
                .enumerate()
                .map(|(i, a)| (format!("its ContextAlarm {}", i + 1), a)),
        );
    for (owner, a) in owners {
        for ea in a.enum_list.iter().flat_map(|l| l.enumeration_alarm.iter()) {
            if !vt
                .labels
                .iter()
                .any(|lab| lab.label == ea.enumeration_label)
            {
                return invalid(format!(
                    "{where_}: {owner} has an alarm on {}, which is not one \
                     of its labels",
                    repr(&ea.enumeration_label)
                ));
            }
        }
    }
    Ok(())
}

/// Refuses a type whose ValidRange, a range of its ValidRangeSet or a
/// range of one of its alarms has two minimums or two maximums: an error
/// in the documents, which the caller marks so.
///
/// # Arguments
///
/// * `t`      - The XTCE type, with what it inherits.
/// * `where_` - What it is, for the message.
///
/// # Errors
///
/// Invalid, if one has them.
pub(crate) fn check_bounds(t: &XType, where_: &str) -> Result<()> {
    use super::xtype::ValidRanges;
    let bounds = |lo, lox, hi, hix| Bounds {
        min_inclusive: lo,
        min_exclusive: lox,
        max_inclusive: hi,
        max_exclusive: hix,
    };
    match t.valid_ranges() {
        Some(ValidRanges::Float(r)) => both_bounds(
            &bounds(
                r.min_inclusive,
                r.min_exclusive,
                r.max_inclusive,
                r.max_exclusive,
            ),
            "its ValidRange",
            where_,
        )?,
        Some(ValidRanges::FloatSet(s)) => {
            for (i, r) in s.valid_range.iter().enumerate() {
                both_bounds(
                    &bounds(
                        r.min_inclusive,
                        r.min_exclusive,
                        r.max_inclusive,
                        r.max_exclusive,
                    ),
                    &format!("range {} of its ValidRangeSet", i + 1),
                    where_,
                )?;
            }
        }
        // An integer range has only inclusive bounds.
        _ => {}
    }
    let (da, cl) = t.alarms();
    let mut owners: Vec<(String, AlarmView<'_>)> = Vec::new();
    if let Some(a) = da {
        owners.push(("its DefaultAlarm".into(), a));
    }
    for (i, a) in cl.unwrap_or_default().into_iter().enumerate() {
        owners.push((format!("its ContextAlarm {}", i + 1), a));
    }
    for (owner, a) in &owners {
        let all = [
            (a.static_ranges, "StaticAlarmRanges"),
            (a.change.map(RangesRef::Change), "ChangeAlarmRanges"),
            (
                a.change_per_second.map(RangesRef::Time),
                "ChangePerSecondAlarmRanges",
            ),
        ];
        for (ranges, tag) in all {
            let Some(ranges) = ranges else {
                continue;
            };
            for (i, r) in ranges.levels().iter().enumerate() {
                let Some(r) = r else {
                    continue;
                };
                let name = LEVELS[i + 1];
                let level =
                    format!("{}{}", name[..1].to_uppercase(), &name[1..]);
                both_bounds(
                    &bounds(
                        r.min_inclusive,
                        r.min_exclusive,
                        r.max_inclusive,
                        r.max_exclusive,
                    ),
                    &format!("the {level}Range of {owner}'s {tag}"),
                    where_,
                )?;
            }
        }
        for (i, r) in a.multi.iter().flat_map(|m| m.range.iter()).enumerate() {
            both_bounds(
                &bounds(
                    r.min_inclusive,
                    r.min_exclusive,
                    r.max_inclusive,
                    r.max_exclusive,
                ),
                &format!("range {} of {owner}'s AlarmMultiRanges", i + 1),
                where_,
            )?;
        }
    }
    Ok(())
}

/// Tells whether a range is of the inside form: as its `rangeForm` says,
/// or, without one, as `range-form` chooses (outside, the schema's
/// default, or inside, the Element Description's).
///
/// # Arguments
///
/// * `form` - The range's rangeForm, if it has one.
/// * `res`  - The resolutions of what XTCE leaves open.
///
/// # Returns
///
/// Whether a value inside the range is in alarm.
fn inside_form(form: Option<x::RangeFormType>, res: &Resolutions) -> bool {
    match form {
        Some(f) => f == x::RangeFormType::Inside,
        None => res.is("range-form", "inside"),
    }
}

/// Rejects, as `range-form:reject` asks, an alarm range without a
/// `rangeForm`, which the schema makes outside and the Element
/// Description inside (contradictory 33).
///
/// # Arguments
///
/// * `form`   - The range's rangeForm, if it has one.
/// * `res`    - The resolutions of what XTCE leaves open.
/// * `what`   - The ranges, for the message.
/// * `where_` - What has them, for the message.
///
/// # Errors
///
/// Invalid, if `range-form:reject` rejects it.
fn reject_open_range(
    form: Option<x::RangeFormType>,
    res: &Resolutions,
    what: &str,
    where_: &str,
) -> Result<()> {
    if form.is_none() && res.is("range-form", "reject") {
        return rejected(
            "range-form",
            where_,
            &format!(
                "{what} has no rangeForm, which the schema makes outside \
             and the Element Description inside (contradictory 33)"
            ),
        );
    }
    Ok(())
}

/// Rejects, as `range-form:reject` asks, the ranges of an AlarmRanges
/// without a `rangeForm` (contradictory 33).
///
/// # Arguments
///
/// * `ranges` - The ranges.
/// * `res`    - The resolutions of what XTCE leaves open.
/// * `what`   - The ranges, for the message.
/// * `where_` - What has them, for the message.
///
/// # Errors
///
/// Invalid, if `range-form:reject` rejects them.
fn reject_open_ranges(
    ranges: RangesRef<'_>,
    res: &Resolutions,
    what: &str,
    where_: &str,
) -> Result<()> {
    reject_open_range(ranges.range_form(), res, what, where_)
}

/// Converts an AlarmRanges to bands.
///
/// # Arguments
///
/// * `ranges` - The XTCE ranges.
/// * `unit`   - The seconds in its units, for a time; 1 otherwise.
/// * `res`    - The resolutions of what XTCE leaves open.
///
/// # Returns
///
/// A band for each level it gives a range for.
fn range_bands(
    ranges: RangesRef<'_>,
    unit: f64,
    res: &Resolutions,
) -> Vec<Band> {
    let inside = inside_form(ranges.range_form(), res);
    ranges
        .levels()
        .iter()
        .enumerate()
        .filter_map(|(i, r)| {
            r.map(|r| {
                band(
                    &Bounds {
                        min_inclusive: r.min_inclusive,
                        min_exclusive: r.min_exclusive,
                        max_inclusive: r.max_inclusive,
                        max_exclusive: r.max_exclusive,
                    },
                    i as i64 + 1,
                    inside,
                    unit,
                    res,
                )
            })
        })
        .collect()
}

/// Says whether one range is within another: whether every value the
/// first holds, the second holds too. A bound not given is unbounded.
///
/// # Arguments
///
/// * `a` - The range that may be within.
/// * `b` - The range that may hold it.
///
/// # Returns
///
/// Whether it is.
fn within(a: &x::FloatRangeType, b: &x::FloatRangeType) -> bool {
    // Each lower bound as (value, exclusive), and each upper bound.
    let lo = |r: &x::FloatRangeType| match (r.min_inclusive, r.min_exclusive) {
        (Some(v), _) => Some((v, false)),
        (_, Some(v)) => Some((v, true)),
        _ => None,
    };
    let hi = |r: &x::FloatRangeType| match (r.max_inclusive, r.max_exclusive) {
        (Some(v), _) => Some((v, false)),
        (_, Some(v)) => Some((v, true)),
        _ => None,
    };
    let low = match (lo(a), lo(b)) {
        (_, None) => true,
        (None, Some(_)) => false,
        (Some((av, ax)), Some((bv, bx))) => {
            bv < av || (bv == av && (ax || !bx))
        }
    };
    let high = match (hi(a), hi(b)) {
        (_, None) => true,
        (None, Some(_)) => false,
        (Some((av, ax)), Some((bv, bx))) => {
            av < bv || (av == bv && (ax || !bx))
        }
    };
    low && high
}

/// Refuses static alarm ranges that don't nest, as the XTCE 1.2 and 1.3
/// schemas say they do: with rangeForm outside each less severe range
/// within each more severe one, with inside the reverse (undefined 45).
///
/// # Arguments
///
/// * `ranges` - The ranges.
/// * `res`    - The resolutions, which say whether the form is inside.
/// * `where_` - What they are in, for the message.
///
/// # Errors
///
/// Invalid, if two levels' ranges don't nest.
fn check_nesting(
    ranges: RangesRef<'_>,
    res: &Resolutions,
    where_: &str,
) -> Result<()> {
    let inside = inside_form(ranges.range_form(), res);
    let given: Vec<(usize, &x::FloatRangeType)> = ranges
        .levels()
        .iter()
        .enumerate()
        .filter_map(|(i, r)| r.map(|r| (i + 1, r)))
        .collect();
    for (k, &(i, a)) in given.iter().enumerate() {
        for &(j, b) in &given[k + 1..] {
            let fine = if inside { within(b, a) } else { within(a, b) };
            if !fine {
                let (less, more) = (LEVELS[i], LEVELS[j]);
                return crate::resolve::rejected(
                    "alarm-nesting",
                    where_,
                    &format!(
                        "the {less} range and the {more} range don't nest: \
                         with rangeForm {} the {} range must lie within the \
                         {}, as the XTCE schema says, and XTCE doesn't say \
                         what ranges that don't mean; correct the ranges",
                        if inside { "inside" } else { "outside" },
                        if inside { more } else { less },
                        if inside { less } else { more },
                    ),
                );
            }
        }
    }
    Ok(())
}

/// Refuses, under `--resolve-open context-alarms:fall-through` and
/// `context-held-alarm:reject` (incomplete 34), an alarm with a
/// ContextAlarm whose minConformance is above 1 and that another
/// definition, a later ContextAlarm or the DefaultAlarm, follows: once
/// the context has raised the alarm, an in-limits sample while its
/// criteria hold either falls through to the definitions after it, as
/// each sample does, or is judged by the context, whose alarm is still
/// raised, until its minConformance is met.
///
/// # Arguments
///
/// * `contexts`    - The alarm's contexts, in order.
/// * `has_default` - Whether it has a DefaultAlarm.
/// * `where_`      - Names the alarm, for messages.
///
/// # Errors
///
/// Unsupported, naming the flag, for such an alarm.
fn held_context(
    contexts: &[(AlarmContext, AlarmDef)],
    has_default: bool,
    where_: &str,
) -> Result<()> {
    let followed = |i: usize| i + 1 < contexts.len() || has_default;
    let held = contexts.iter().enumerate().find(|(i, (_, d))| {
        !d.disabled && d.min_conformance > 1 && followed(*i)
    });
    if let Some((i, (_, d))) = held {
        return rejected(
            "context-held-alarm",
            where_,
            &format!(
                "its context alarm {} has minConformance=\"{}\" and another \
                 definition follows it, and XTCE doesn't say whether, once \
                 that context has raised the alarm, a sample in limits while \
                 its criteria hold goes on to the definitions after it \
                 under context-alarms:fall-through, or is judged by the \
                 context, whose alarm is still raised, until its \
                 minConformance is met (incomplete 34)",
                i + 1,
                d.min_conformance
            ),
        );
    }
    Ok(())
}

impl Compiler<'_> {
    /// Compiles the DefaultAlarm and ContextAlarmList of a parameter type.
    /// One that can't be evaluated is kept with a note saying why, so that
    /// each packet that holds a value of the type refuses it, or drops it
    /// under `skip_unsupported`.
    ///
    /// # Arguments
    ///
    /// * `key`    - The type's key, which names the type whose own XML
    ///              holds a `CustomAlarm` it inherits.
    /// * `t`      - The XTCE parameter type, with what it inherits.
    /// * `vt`     - Its compiled type.
    /// * `path`   - The key of the SpaceSystem it is defined in.
    /// * `where_` - What it is, for messages.
    ///
    /// # Returns
    ///
    /// The alarm, or `None` if the type has none.
    pub(crate) fn alarm(
        &mut self,
        key: &Key,
        t: &XType,
        vt: &VType,
        path: &Key,
        where_: &str,
    ) -> Option<Alarm> {
        let (da, cl) = t.alarms();
        if da.is_none() && cl.is_none() {
            return None;
        }
        // A CommandMetaData's type, whose alarm on a value set rather than
        // decoded is undefined 153.
        let command = self.command_ptypes.contains(key);
        let mut build = || -> Result<Alarm> {
            let mut default = match &da {
                Some(a) => Some(self.alarm_def(key, a, vt, where_)?),
                None => None,
            };
            // A disabled context alarm whose match holds ends the search
            // with no alarm active, as the XTCE 1.3 schema's annotation
            // of `disabled` says: the evaluators see to that. Whether one
            // whose match doesn't hold disables the alarm too, when the
            // search reaches it, is read both ways (ambiguous 14); under
            // `reached`, no context after it, nor the default, applies,
            // as if the default were it. Under most-severe the search
            // reaches every context, so one disabled context disables
            // the whole alarm.
            let reached = self.resolve.is("alarm-disabled", "reached");
            let most_severe = self.resolve.is("context-alarms", "most-severe");
            let all: Vec<_> = cl.iter().flatten().collect();
            let off = |ca: &&AlarmView<'_>| ca.disabled == Some(true);
            let followed = |i: usize| i + 1 < all.len() || da.is_some();
            // Under most-severe, the readings differ wherever another
            // definition gives a level the disabled one may take away;
            // otherwise, only where one follows it.
            let disables = if most_severe {
                all.iter().any(off) && all.len() + usize::from(da.is_some()) > 1
            } else {
                all.iter().enumerate().any(|(i, ca)| off(ca) && followed(i))
            };
            if disables && self.resolve.is("alarm-disabled", "reject") {
                let why = if most_severe {
                    "a disabled ContextAlarm is in a list whose levels are \
                     compared (context-alarms:most-severe) with another \
                     context alarm or a DefaultAlarm, and whether it \
                     disables them when its own match doesn't hold is read \
                     both ways (ambiguous 14)"
                } else {
                    "a disabled ContextAlarm is followed by another context \
                     alarm or a DefaultAlarm, and whether it disables them \
                     when its own match doesn't hold is read both ways \
                     (ambiguous 14)"
                };
                return rejected("alarm-disabled", where_, why);
            }
            // A run of samples counted towards minViolations or
            // minConformance may carry across a change of context or not
            // (contradictory 83); the readings differ only where there
            // are two definitions and one counts more than one sample.
            let counts = |a: &AlarmView<'_>| {
                a.min_violations.is_some_and(|n| n > 1)
                    || a.min_conformance.is_some_and(|n| n > 1)
            };
            let defs = all.len() + usize::from(da.is_some());
            if defs > 1
                && (da.as_ref().is_some_and(counts)
                    || all.iter().any(|a| counts(a)))
                && self.resolve.is("alarm-context-count", "reject")
            {
                return rejected(
                    "alarm-context-count",
                    where_,
                    "an alarm with more than one definition (ContextAlarm \
                     or DefaultAlarm), one of them with minViolations or \
                     minConformance above 1, and whether a run of samples \
                     carries across a change of context is read both ways \
                     (contradictory 83)",
                );
            }
            let mut contexts = Vec::new();
            for ca in cl.iter().flatten() {
                if reached && ca.disabled == Some(true) {
                    default = Some(self.alarm_def(key, ca, vt, where_)?);
                    if most_severe {
                        // Reached whatever the contexts before it give.
                        contexts.clear();
                    }
                    break;
                }
                let m = ca.context_match.expect("a context alarm's match");
                contexts.push((
                    AlarmContext::Unbound(Box::new(Elem {
                        value: m.clone(),
                        class: "ContextMatchType",
                    })),
                    self.alarm_def(key, ca, vt, where_)?,
                ));
            }
            if self.resolve.is("context-alarms", "fall-through")
                && self.resolve.is("context-held-alarm", "reject")
            {
                held_context(&contexts, default.is_some(), where_)?;
            }
            Ok(Alarm {
                path: path.clone(),
                default,
                contexts,
                note: String::new(),
                key: String::new(),
                command,
            })
        };
        let note = match build() {
            Ok(a) => return Some(a),
            // A loop is an error in the documents, not a gap.
            Err(Error::Cycle(m)) => {
                self.invalid.extend(m.issues().iter().cloned());
                m.marked()
            }
            Err(Error::Invalid(m)) => {
                let place = self.place(path, t.at());
                let text = m.marked();
                self.invalid.extend(
                    m.into_issues()
                        .into_iter()
                        .map(|i| i.located(place.clone())),
                );
                text
            }
            Err(Error::Unsupported(m)) => m.marked(),
        };
        Some(Alarm {
            path: path.clone(),
            default: None,
            contexts: Vec::new(),
            note,
            key: String::new(),
            command,
        })
    }

    /// Finds which type's own XML declares a CustomAlarm that a parameter
    /// type has, itself or by inheritance: types are copied as they
    /// inherit, so the element itself can't tell one definition from
    /// another.
    ///
    /// # Arguments
    ///
    /// * `key` - The key of the parameter type.
    /// * `c`   - The CustomAlarm, as the type has it.
    ///
    /// # Returns
    ///
    /// The declaring type, the first in the baseType chain from `key`
    /// whose own DefaultAlarm or ContextAlarm holds an equal CustomAlarm,
    /// and which of its alarms that is: `default` or `context <n>`. A
    /// chain that ends without one, which inheriting never gives, or
    /// that loops, which compiling the type refuses first, gives `key`.
    fn custom_alarm_origin(
        &self,
        key: &Key,
        c: &x::CustomAlarmType,
    ) -> (String, Key) {
        let table = super::TypeTable::Param;
        let mut k = key.clone();
        let mut seen: Vec<Key> = Vec::new();
        while !seen.contains(&k) {
            let Some((path, t)) = self.types(table).get(&k) else {
                break;
            };
            let (d, cl) = t.alarms();
            if d.and_then(|a| a.custom) == Some(c) {
                return (format!("type {} default", qname(&k)), path.clone());
            }
            let own = cl.iter().flatten().position(|a| a.custom == Some(c));
            if let Some(n) = own {
                let def = format!("type {} context {n}", qname(&k));
                return (def, path.clone());
            }
            let Some(bt) = t.base_type().filter(|b| !b.is_empty()) else {
                break;
            };
            let Ok(b) = self.resolve_type(bt, path, table, "base type") else {
                break;
            };
            seen.push(k);
            k = b;
        }
        let path = self.types(table).get(key).map(|(p, _)| p.clone());
        (format!("type {}", qname(key)), path.unwrap_or_default())
    }

    /// Compiles one DefaultAlarm or ContextAlarm.
    ///
    /// # Arguments
    ///
    /// * `key`    - The key of the parameter type it is an alarm of.
    /// * `a`      - The XTCE alarm.
    /// * `vt`     - The compiled type of the value it watches.
    /// * `where_` - What the type is, for error messages.
    ///
    /// # Returns
    ///
    /// The alarm's conditions, ranges, change limits, label and pattern
    /// levels; empty if it is disabled.
    ///
    /// # Errors
    ///
    /// Unsupported, if it uses something not supported, or doesn't fit
    /// the value's kind.
    fn alarm_def(
        &mut self,
        key: &Key,
        a: &AlarmView<'_>,
        vt: &VType,
        where_: &str,
    ) -> Result<AlarmDef> {
        let min_violations = a.min_violations.filter(|n| *n != 0).unwrap_or(1);
        // Without minConformance, the XTCE 1.3 schema's default is 1 and
        // its annotation says minViolations (contradictory 26).
        let conform = match self.resolve.get("min-conformance") {
            "min-violations" => min_violations,
            _ => 1,
        };
        let no_conformance = a.min_conformance.is_none_or(|n| n == 0);
        if no_conformance
            && min_violations > 1
            && a.disabled != Some(true)
            && self.resolve.is("min-conformance", "reject")
        {
            return rejected(
                "min-conformance",
                where_,
                &format!(
                    "an alarm with minViolations {min_violations} has no \
                 minConformance, which the XTCE 1.3 schema makes 1 and \
                 its annotation minViolations (contradictory 26)"
                ),
            );
        }
        let mut d = AlarmDef {
            bands: Vec::new(),
            labels: Vec::new(),
            patterns: Vec::new(),
            default: 0,
            conditions: Vec::new(),
            min_violations,
            min_conformance: a
                .min_conformance
                .filter(|n| *n != 0)
                .unwrap_or(conform),
            change: None,
            custom: None,
            disabled: false,
        };
        if a.disabled == Some(true) {
            // No alarm is active where it applies, so no run of samples
            // keeps one raised either.
            return Ok(AlarmDef {
                min_violations: 1,
                min_conformance: 1,
                disabled: true,
                ..d
            });
        }
        if let Some(c) = a.custom {
            // The schema's algorithm returns a boolean and gives no level
            // (undefined 42); hook-level takes the level the hook returns.
            if self.resolve.is("custom-alarm-level", "reject") {
                return rejected(
                    "custom-alarm-level",
                    where_,
                    &format!(
                        "a CustomAlarm, whose algorithm {} the schema says \
                         returns a boolean, true or false, without saying \
                         which alarm level true raises (undefined 42)",
                        crate::pyfmt::repr(&c.input_algorithm.name)
                    ),
                );
            }
            let alg = &c.input_algorithm;
            let (def, origin) = self.custom_alarm_origin(key, c);
            let q = self.algorithm(AlgorithmDef {
                kind: "alarm",
                name: &alg.name,
                path: &origin,
                def,
                external: alg.external_algorithm_set.as_ref(),
                where_,
            })?;
            let h = self.hook("alarm", &q, 0);
            d.custom = Some(CustomAlarm::Unbound(
                h,
                Box::new(Elem {
                    value: alg.clone(),
                    class: "InputAlgorithmType",
                }),
            ));
        } else if let Some(ac) = a.conditions {
            let levels = [
                &ac.watch_alarm,
                &ac.warning_alarm,
                &ac.distress_alarm,
                &ac.critical_alarm,
                &ac.severe_alarm,
            ];
            for (i, mc) in levels.iter().enumerate() {
                if let Some(mc) = mc {
                    d.conditions.push((
                        i as i64 + 1,
                        AlarmCriteria::Unbound(Box::new(Elem {
                            value: mc.clone(),
                            class: "MatchCriteriaType",
                        })),
                    ));
                }
            }
        }
        if let Some(cr) = a.change {
            reject_open_ranges(
                RangesRef::Change(cr),
                &self.resolve,
                "a ChangeAlarmRanges",
                where_,
            )?;
            if vt.kind != "int" && vt.kind != "float" {
                return invalid(format!(
                    "{where_}: ChangeAlarmRanges on a {} value",
                    vt.kind
                ));
            }
            let given = RangesRef::Change(cr)
                .levels()
                .iter()
                .filter(|r| r.is_some())
                .count();
            if given > 1
                && inside_form(
                    RangesRef::Change(cr).range_form(),
                    &self.resolve,
                )
                && self.resolve.is("change-inside-order", "reject")
            {
                return crate::resolve::rejected(
                    "change-inside-order",
                    where_,
                    &format!(
                        "its ChangeAlarmRanges has {given} ranges of the \
                         inside form, and the schema orders a change \
                         alarm's ranges, each more severe one's \
                         maxInclusive at least the last's, only as the \
                         outside form nests them (incomplete 29)"
                    ),
                );
            }
            let per_second = cr
                .change_type
                .is_none_or(|c| c == x::ChangeSpanType::ChangePerSecond);
            if cr.span_of_interest_in_seconds.is_some_and(|s| s != 0.0) {
                if !per_second {
                    return unsupported(format!(
                        "{where_}: ChangeAlarmRanges of a change per sample \
                         with a spanOfInterestInSeconds"
                    ));
                }
                return crate::resolve::rejected_only(
                    "change-seconds-span",
                    where_,
                    "its ChangeAlarmRanges of a change per second has a \
                     spanOfInterestInSeconds other than 0, which the \
                     schema says is used to calculate the change without \
                     saying which earlier sample it is taken from, or \
                     whether the change over the span is divided by it \
                     (incomplete 30). The reading that accepts it, \
                     change-seconds-span:per-second, isn't built, as it \
                     needs every sample of the span kept, a number nothing \
                     in the document bounds; leave spanOfInterestInSeconds \
                     out, or 0",
                );
            }
            // A change per second waits for spanOfInterestInSamples under
            // the schema, and ignores it under the Element Description
            // (contradictory 71), whatever it is.
            if per_second && self.resolve.is("change-rate-span", "reject") {
                return crate::resolve::rejected(
                    "change-rate-span",
                    where_,
                    "ChangeAlarmRanges of a change per second (its \
                     changeType, changePerSecond, given or by default): the \
                     schema waits for spanOfInterestInSamples samples before \
                     judging the change, and the Element Description ignores \
                     spanOfInterestInSamples for a change per second \
                     (contradictory 71)",
                );
            }
            let absolute =
                change_sign(RangesRef::Change(cr), &self.resolve, where_)?;
            let percent =
                cr.change_basis == Some(x::ChangeBasisType::PercentageChange);
            let (zero_no_alarm, zero_infinite, negative_signed) = if percent {
                percent_change_baseline(&self.resolve, where_)?
            } else {
                (false, false, false)
            };
            let no_level =
                change_too_few(&self.resolve, where_, "ChangeAlarmRanges")?;
            let samples = cr
                .span_of_interest_in_samples
                .filter(|n| *n != 0)
                .unwrap_or(1);
            // A change per second's span is contradictory 71's.
            let (per_sample, decimate) = if !per_second && samples > 1 {
                change_sample_span(&self.resolve, where_, samples)?
            } else {
                (false, false)
            };
            let (unjudged_none, unjudged_carry) = if decimate {
                change_unjudged(&self.resolve, where_, samples)?
            } else {
                (false, false)
            };
            d.change = Some(Change {
                bands: range_bands(RangesRef::Change(cr), 1.0, &self.resolve),
                per_second,
                percent,
                samples,
                absolute,
                no_level,
                per_sample,
                decimate,
                unjudged_none,
                unjudged_carry,
                zero_no_alarm,
                zero_infinite,
                negative_signed,
            });
        }
        if let Some(cr) = a.change_per_second {
            // A time held as bytes with transform algorithms is seconds,
            // a float, as is one held as a number.
            if vt.kind == "string" {
                return crate::resolve::rejected(
                    "change-rate-text",
                    where_,
                    "ChangePerSecondAlarmRanges on a time held as \
                     text, which tcs-xtce keeps as its text, as XTCE doesn't \
                     say how text reads as a time (undefined 19), so it has \
                     no seconds to take the change of; hold the time as a \
                     number",
                );
            }
            if vt.kind != "float" {
                return unsupported(format!(
                    "{where_}: ChangePerSecondAlarmRanges on a time held as \
                     bytes without transform algorithms, which tcs-xtce \
                     keeps as its bytes, so it has no seconds to take the \
                     change of; give its BinaryDataEncoding transform \
                     algorithms that give the time in seconds"
                ));
            }
            reject_open_ranges(
                RangesRef::Time(cr),
                &self.resolve,
                "a ChangePerSecondAlarmRanges",
                where_,
            )?;
            let tu = cr.time_units.map(|u| u.as_str()).unwrap_or("seconds");
            check_calendar_unit(
                &self.resolve,
                tu,
                where_,
                "a ChangePerSecondAlarmRanges's change per time",
            )?;
            let absolute =
                change_sign(RangesRef::Time(cr), &self.resolve, where_)?;
            let no_level = change_too_few(
                &self.resolve,
                where_,
                "ChangePerSecondAlarmRanges",
            )?;
            d.change = Some(Change {
                bands: range_bands(
                    RangesRef::Time(cr),
                    time_unit(tu),
                    &self.resolve,
                ),
                per_second: true,
                percent: false,
                samples: 1,
                absolute,
                no_level,
                per_sample: false,
                decimate: false,
                unjudged_none: false,
                unjudged_carry: false,
                zero_no_alarm: false,
                zero_infinite: false,
                negative_signed: false,
            });
        }
        if let Some(ranges) = a.static_ranges {
            reject_open_ranges(
                ranges,
                &self.resolve,
                "an alarm's StaticAlarmRanges",
                where_,
            )?;
            if self.resolve.is("alarm-nesting", "reject") {
                check_nesting(ranges, &self.resolve, where_)?;
            }
            let tu =
                ranges.time_units().map(|u| u.as_str()).unwrap_or("seconds");
            check_calendar_unit(
                &self.resolve,
                tu,
                where_,
                "a StaticAlarmRanges's ranges",
            )?;
            d.bands
                .extend(range_bands(ranges, time_unit(tu), &self.resolve));
        }
        let mut multi = Vec::new();
        for r in a.multi.iter().flat_map(|m| m.range.iter()) {
            let level = r.level.map(level_of).unwrap_or(0);
            reject_open_range(
                r.range_form,
                &self.resolve,
                "a range of an AlarmMultiRanges",
                where_,
            )?;
            let inside = inside_form(r.range_form, &self.resolve);
            multi.push(band(
                &Bounds {
                    min_inclusive: r.min_inclusive,
                    min_exclusive: r.min_exclusive,
                    max_inclusive: r.max_inclusive,
                    max_exclusive: r.max_exclusive,
                },
                level,
                inside,
                1.0,
                &self.resolve,
            ));
        }
        if a.multi.is_some() {
            // Values in no range are non-normal, as the schema says; the
            // level is the one multi-range-outside chooses (undefined 43).
            let reject = self.resolve.is("multi-range-outside", "reject");
            // Under reject no value reaches the gaps' level.
            let lv = if reject {
                1
            } else {
                level_index(self.resolve.get("multi-range-outside"))
            };
            // An outside range's middle, between its bounds, is normal
            // under multi-range-inside:normal-inside, and otherwise in no
            // range unless another range covers it (ambiguous 26).
            let middles =
                self.resolve.is("multi-range-inside", "normal-inside");
            let gaps = uncovered(&multi, lv, middles);
            let reachable = |g: &Band| {
                vt.kind != "int" || {
                    let b = int_band(g, vt);
                    match (&b.lo, &b.hi) {
                        (Some(l), Some(h)) => l.as_f64() <= h.as_f64(),
                        _ => true,
                    }
                }
            };
            let in_middle = |g: &Band| {
                let x = inner_value(g);
                multi.iter().any(|b| !b.inside && in_bounds(b, x))
            };
            if self.resolve.is("multi-range-inside", "reject")
                && gaps.iter().any(|g| reachable(g) && in_middle(g))
            {
                return rejected(
                    "multi-range-inside",
                    where_,
                    "a range of an AlarmMultiRanges of the outside form, \
                     which is in alarm only beyond its minimum and maximum, \
                     leaves values between them that no other range \
                     covers, and the schema both draws the outside form \
                     with normal values in the middle and calls values in \
                     no range non-normal (ambiguous 26); a range at normal \
                     over them says which is meant",
                );
            }
            if reject && gaps.iter().any(reachable) {
                return rejected(
                    "multi-range-outside",
                    where_,
                    "a value may lie in no range of an AlarmMultiRanges, \
                     which the schema calls non-normal without saying at \
                     which level (undefined 43)",
                );
            }
            d.bands.extend(multi);
            d.bands.extend(gaps);
        }
        if let Some(l) = a.default_level {
            d.default = level_of(l);
        }
        for ea in a.enum_list.iter().flat_map(|l| l.enumeration_alarm.iter()) {
            // A label may stand for several raw values: the alarm is on
            // each.
            let labs: Vec<_> = vt
                .labels
                .iter()
                .filter(|lab| lab.label == ea.enumeration_label)
                .collect();
            if labs.is_empty() {
                return invalid(format!(
                    "{where_}: an alarm on unknown label {}",
                    repr(&ea.enumeration_label)
                ));
            }
            for lab in labs {
                d.labels.push((
                    lab.value,
                    lab.max_value,
                    level_of(ea.alarm_level),
                ));
            }
        }
        if vt.kind == "enum" {
            unlisted_alarm(&mut d, vt, &self.resolve, where_)?;
        }
        for sa in a.string_list.iter().flat_map(|l| l.string_alarm.iter()) {
            let p = &sa.match_pattern;
            let search = self.resolve.is("alarm-match", "search");
            let dfa = compile_match(p, search)?;
            // Matching the whole string or a part of it (undefined 40)
            // differ unless the two automata take the same strings; one
            // too large to build may differ.
            if self.resolve.is("alarm-match", "reject")
                && !compile_match(p, true).is_ok_and(|s| same_strings(&dfa, &s))
            {
                return crate::resolve::rejected(
                    "alarm-match",
                    where_,
                    &format!(
                        "a string alarm's matchPattern, {}, that matches \
                         some string in part and not as a whole, and XTCE \
                         doesn't say which a pattern must match (undefined \
                         40). A pattern matched in part may start anywhere \
                         unless it begins with ^, and end anywhere unless it \
                         ends with $, which also matches before a newline \
                         that ends the string, as Python's $ does",
                        repr(p)
                    ),
                );
            }
            d.patterns
                .push((std::sync::Arc::new(dfa), level_of(sa.alarm_level)));
        }
        if !d.bands.is_empty() && !matches!(vt.kind.as_str(), "int" | "float") {
            return invalid(format!(
                "{where_}: alarm ranges on a {} value",
                vt.kind
            ));
        }
        if vt.kind == "int" {
            d.bands = d.bands.iter().map(|b| int_band(b, vt)).collect();
        }
        if self.resolve.is("alarm-kinds", "reject") {
            // The kinds of range the alarm has, as written.
            let kinds: Vec<&str> = [
                (a.static_ranges.is_some(), "StaticAlarmRanges"),
                (a.change.is_some(), "ChangeAlarmRanges"),
                (a.change_per_second.is_some(), "ChangePerSecondAlarmRanges"),
                (a.multi.is_some(), "AlarmMultiRanges"),
            ]
            .iter()
            .filter(|(has, _)| *has)
            .map(|(_, name)| *name)
            .collect();
            reject_alarm_kinds(&d, &kinds, where_)?;
        }
        if self.resolve.is("alarm-level-change", "reject") {
            reject_level_change(&d, where_)?;
        }
        Ok(d)
    }
}

/// Rejects, as `alarm-kinds:reject` asks, an alarm whose kinds the
/// readings of undefined 41 combine differently: one with ranges of more
/// than one kind -- static, change or multi-ranges -- which may give the
/// most severe level of any or one kind's alone; or one with ranges --
/// those, an enumeration's labels or default level, a string's patterns
/// -- and also AlarmConditions or a CustomAlarm, which may give the most
/// severe level of either or replace the ranges.
///
/// # Arguments
///
/// * `d`      - The compiled alarm.
/// * `kinds`  - The kinds of range it has, named as XTCE names them.
/// * `where_` - What it is of, for the message.
///
/// # Errors
///
/// Unsupported, if it is rejected.
fn reject_alarm_kinds(
    d: &AlarmDef,
    kinds: &[&str],
    where_: &str,
) -> Result<()> {
    if let [first, rest @ ..] = kinds {
        if !rest.is_empty() {
            return rejected(
                "alarm-kinds",
                where_,
                &format!(
                    "an alarm has ranges of more than one kind, {first} \
                     and {}, and XTCE doesn't say how kinds of alarm \
                     combine: the most severe level any of them gives, or \
                     one kind's alone (undefined 41)",
                    rest.join(" and ")
                ),
            );
        }
    }
    let ranges = !d.bands.is_empty()
        || d.change.is_some()
        || !d.labels.is_empty()
        || d.default != 0
        || !d.patterns.is_empty();
    let custom = d.custom.is_some();
    if !ranges || (d.conditions.is_empty() && !custom) {
        return Ok(());
    }
    let other = if custom {
        "a CustomAlarm"
    } else {
        "AlarmConditions"
    };
    rejected(
        "alarm-kinds",
        where_,
        &format!(
            "an alarm has ranges, labels or patterns and also {other}, and \
             XTCE doesn't say how kinds of alarm combine: the most severe \
             level of either, or {other} alone (undefined 41)"
        ),
    )
}

/// Rejects, as `alarm-level-change:reject` asks, an alarm whose level
/// the readings of undefined 44 change differently: one with
/// minViolations or minConformance above 1 that can raise more than one
/// level, as the count may apply again at each change of level, up or
/// down, or not.
///
/// # Arguments
///
/// * `d`      - The compiled alarm.
/// * `where_` - What it is of, for the message.
///
/// # Errors
///
/// Unsupported, if it is rejected.
fn reject_level_change(d: &AlarmDef, where_: &str) -> Result<()> {
    if d.min_violations <= 1 && d.min_conformance <= 1 {
        return Ok(());
    }
    let mut levels: Vec<i64> = d
        .bands
        .iter()
        .chain(d.change.iter().flat_map(|c| c.bands.iter()))
        .map(|b| b.level)
        .chain(d.labels.iter().map(|l| l.2))
        .chain(d.patterns.iter().map(|p| p.1))
        .chain(d.conditions.iter().map(|c| c.0))
        .chain([d.default])
        .filter(|l| *l != 0)
        .collect();
    levels.sort_unstable();
    levels.dedup();
    // A CustomAlarm's hook may give any level.
    if levels.len() < 2 && d.custom.is_none() {
        return Ok(());
    }
    // The count that applies again, as the first above 1: minViolations
    // to go up a level, minConformance to come down one.
    let (name, n, way) = if d.min_violations > 1 {
        ("minViolations", d.min_violations, "raise")
    } else {
        ("minConformance", d.min_conformance, "lower")
    };
    rejected(
        "alarm-level-change",
        where_,
        &format!(
            "an alarm with {name} {n} can raise more than one level, and \
             XTCE doesn't say whether that many samples in a row are needed \
             again to {way} it from one level to another (undefined 44)"
        ),
    )
}

/// Says whether a range is symmetric about zero: its minimum the negative
/// of its maximum, both inclusive or both exclusive, or no bound at all.
/// Such a range holds a change exactly when it holds the change's absolute
/// value.
///
/// # Arguments
///
/// * `r` - The range.
///
/// # Returns
///
/// Whether it is.
fn symmetric(r: &x::FloatRangeType) -> bool {
    let neg = |v: Option<f64>| v.map(|v| -v);
    let none = r.min_inclusive.is_none()
        && r.min_exclusive.is_none()
        && r.max_inclusive.is_none()
        && r.max_exclusive.is_none();
    let inclusive = r.min_inclusive.is_some()
        && r.min_inclusive == neg(r.max_inclusive)
        && r.min_exclusive.is_none()
        && r.max_exclusive.is_none();
    let exclusive = r.min_exclusive.is_some()
        && r.min_exclusive == neg(r.max_exclusive)
        && r.min_inclusive.is_none()
        && r.max_inclusive.is_none();
    none || inclusive || exclusive
}

/// Reads what a change alarm gives a sample with fewer samples before it
/// than it compares with, as `--resolve-open change-too-few` says
/// (incomplete 18): the schema says only that the alarm waits for them
/// before it triggers.
///
/// # Arguments
///
/// * `res`    - The resolutions of what XTCE leaves open.
/// * `where_` - What has the ranges, for the message.
/// * `ranges` - The ranges' element, for the message.
///
/// # Returns
///
/// Whether such a sample has no level at all, rather than the ranges
/// raising nothing.
///
/// # Errors
///
/// Unsupported, under `change-too-few:reject`.
fn change_too_few(
    res: &Resolutions,
    where_: &str,
    ranges: &str,
) -> Result<bool> {
    match res.get("change-too-few") {
        "reject" => rejected(
            "change-too-few",
            where_,
            &format!(
                "its {ranges} can't judge a monitor's first samples, which \
                 have too few samples before them to take a change from, \
                 and XTCE doesn't say whether such a sample's level is \
                 normal or it has none (incomplete 18)"
            ),
        ),
        r => Ok(r == "no-level"),
    }
}

/// Reads how a ChangeAlarmRanges of a change per sample uses a
/// spanOfInterestInSamples above 1, as `--resolve-open
/// change-sample-span` says (contradictory 88): the schema takes the
/// change over that many samples, the Element Description uses only one
/// sample in every that many.
///
/// # Arguments
///
/// * `res`     - The resolutions of what XTCE leaves open.
/// * `where_`  - What has the ranges, for the message.
/// * `samples` - The spanOfInterestInSamples.
///
/// # Returns
///
/// Whether the change over the span is divided by `samples`
/// (`per-sample`), and whether only one sample in every `samples` is
/// judged (`decimate`); neither under `total`, which judges each sample
/// by its whole change over the span.
///
/// # Errors
///
/// Unsupported, under `change-sample-span:reject`.
fn change_sample_span(
    res: &Resolutions,
    where_: &str,
    samples: i64,
) -> Result<(bool, bool)> {
    match res.get("change-sample-span") {
        "reject" => rejected(
            "change-sample-span",
            where_,
            &format!(
                "its ChangeAlarmRanges has a spanOfInterestInSamples of \
                 {samples}, which the schema reads as taking each sample's \
                 change over the {samples} samples before it and the \
                 Element Description as judging only one sample in every \
                 {samples} (contradictory 88)"
            ),
        ),
        "per-sample" => Ok((true, false)),
        "decimate" => Ok((false, true)),
        _ => Ok((false, false)),
    }
}

/// Reads what level a sample between those a ChangeAlarmRanges judges
/// under `--resolve-open change-sample-span:decimate` has, as
/// `--resolve-open change-unjudged` says (incomplete 19): the Element
/// Description judges one sample in every spanOfInterestInSamples, and
/// says nothing of the others.
///
/// # Arguments
///
/// * `res`     - The resolutions of what XTCE leaves open.
/// * `where_`  - What has the ranges, for the message.
/// * `samples` - The spanOfInterestInSamples.
///
/// # Returns
///
/// Whether such a sample has no level, and whether it keeps the level
/// last reported; neither when the change ranges raise nothing for it.
///
/// # Errors
///
/// Unsupported, under `change-unjudged:reject`.
fn change_unjudged(
    res: &Resolutions,
    where_: &str,
    samples: i64,
) -> Result<(bool, bool)> {
    match res.get("change-unjudged") {
        "reject" => rejected(
            "change-unjudged",
            where_,
            &format!(
                "its ChangeAlarmRanges judges only one sample in every \
                 {samples}, as --resolve-open change-sample-span:decimate \
                 reads its spanOfInterestInSamples, and XTCE doesn't say \
                 what level the samples between those judged have \
                 (incomplete 19)"
            ),
        ),
        "no-level" => Ok((true, false)),
        "carry-previous" => Ok((false, true)),
        _ => Ok((false, false)),
    }
}

/// Reads how a ChangeAlarmRanges with changeBasis="percentageChange"
/// takes the percentage of an earlier sample of 0 or below, as
/// `--resolve-open percent-change-baseline-zero` and
/// `percent-change-baseline-negative` say (incomplete 22): XTCE says the
/// change is a percentage, and not what it is of a sample of 0, nor
/// whether a negative sample's sign is kept.
///
/// # Arguments
///
/// * `res`    - The resolutions of what XTCE leaves open.
/// * `where_` - What has the ranges, for the message.
///
/// # Returns
///
/// Whether an earlier sample of 0 lets the ranges raise nothing
/// (`no-alarm`), whether it gives an infinite change (`infinite`),
/// neither under `error`; and whether a negative earlier sample divides
/// the change signed (`signed`) rather than as its absolute value.
///
/// # Errors
///
/// Unsupported, under `percent-change-baseline-zero:reject` or
/// `percent-change-baseline-negative:reject`.
fn percent_change_baseline(
    res: &Resolutions,
    where_: &str,
) -> Result<(bool, bool, bool)> {
    let zero = res.get("percent-change-baseline-zero");
    if zero == "reject" {
        return rejected(
            "percent-change-baseline-zero",
            where_,
            "its ChangeAlarmRanges takes the change as a percentage of the \
             earlier sample (changeBasis=\"percentageChange\"), and XTCE \
             doesn't say what the change is when that sample is 0 \
             (incomplete 22)",
        );
    }
    let negative = res.get("percent-change-baseline-negative");
    if negative == "reject" {
        return rejected(
            "percent-change-baseline-negative",
            where_,
            "its ChangeAlarmRanges takes the change as a percentage of the \
             earlier sample (changeBasis=\"percentageChange\"), and XTCE \
             doesn't say whether the change is divided by a negative \
             sample or by its absolute value (incomplete 22)",
        );
    }
    Ok((zero == "no-alarm", zero == "infinite", negative == "signed"))
}

/// Reads the sign of a change alarm's change as `--resolve-open
/// change-sign` says (contradictory 27): the schema takes "the absolute
/// value of each range and sampled value" (XTCE 1.3 schema, line 5920), the
/// Element Description's examples compare the signed change. It reads a
/// time's ChangePerSecondAlarmRanges, a change in seconds a second, as it
/// reads a ChangeAlarmRanges (the user, 2026-12-23, suite Q388).
///
/// # Arguments
///
/// * `ranges` - The ranges, a ChangeAlarmRanges or a time's
///              ChangePerSecondAlarmRanges.
/// * `res`    - The resolutions of what XTCE leaves open.
/// * `where_` - What has them, for the message.
///
/// # Returns
///
/// Whether the change's absolute value is compared with the ranges.
///
/// # Errors
///
/// Unsupported, under `change-sign:reject`, for a range that isn't
/// symmetric about zero, which the readings judge differently; and under
/// `change-sign:absolute`, for one with a negative bound that isn't, whose
/// absolute value can be read several ways.
fn change_sign(
    ranges: RangesRef<'_>,
    res: &Resolutions,
    where_: &str,
) -> Result<bool> {
    // What the ranges are, and, for a time's, that the schema's word on
    // absolute values is a ChangeAlarmRanges', which it is read as.
    let (name, whose) = match ranges {
        RangesRef::Time(_) => (
            "ChangePerSecondAlarmRanges",
            ", without saying which a time's change takes",
        ),
        _ => ("ChangeAlarmRanges", ""),
    };
    let levels = ranges.levels();
    let odd = levels.iter().flatten().find(|r| !symmetric(r));
    match res.get("change-sign") {
        "reject" => match odd {
            Some(_) => rejected(
                "change-sign",
                where_,
                &format!(
                    "a {name} range isn't symmetric about zero, and the \
                     schema compares a ChangeAlarmRanges' change by its \
                     absolute value, the Element Description's examples \
                     the signed change{whose} (contradictory 27)"
                ),
            ),
            None => Ok(false),
        },
        "absolute" => {
            let negative = |r: &x::FloatRangeType| {
                [
                    r.min_inclusive,
                    r.min_exclusive,
                    r.max_inclusive,
                    r.max_exclusive,
                ]
                .iter()
                .flatten()
                .any(|v| *v < 0.0)
            };
            if odd.is_some_and(|r| negative(r)) {
                return unsupported(format!(
                    "{where_}: a {name} range has a negative bound \
                     and isn't symmetric about zero, and under \
                     \x02--resolve-open change-sign:absolute nothing says what \
                     the absolute value of such a range is (contradictory \
                     27): give the range bounds of 0 or more, or make it \
                     symmetric about zero, or give change-sign:signed"
                ));
            }
            Ok(true)
        }
        _ => Ok(false),
    }
}

/// Gives an enumeration's raw values that no label lists the level that
/// `--resolve-open unlisted-enum-alarm` chooses (undefined 46), where
/// `unlisted-enum:accept` lets a packet hold one: the schema makes such a
/// value an alarm case without saying at which level, and
/// `defaultAlarmLevel` is for values no EnumerationAlarm matches,
/// without saying whether such a value is one. Under `default-level`
/// they keep `defaultAlarmLevel`. Under a level's name they take that
/// level: the labels that no EnumerationAlarm names are given the
/// alarm's `defaultAlarmLevel` as alarms of their own, and the alarm's
/// default becomes the level, which every value in no label then takes.
///
/// # Arguments
///
/// * `d`      - The alarm, its label alarms and default level compiled.
/// * `vt`     - The enumerated type it watches.
/// * `res`    - The resolutions of what XTCE leaves open.
/// * `where_` - What the type is, for the message.
///
/// # Errors
///
/// Unsupported, under `unlisted-enum-alarm:reject`, the default, if the
/// type's encoding can hold a raw value no label lists.
fn unlisted_alarm(
    d: &mut AlarmDef,
    vt: &VType,
    res: &Resolutions,
    where_: &str,
) -> Result<()> {
    if !res.is("unlisted-enum", "accept")
        || super::types::labels_cover(vt) == Some(true)
    {
        return Ok(());
    }
    match res.get("unlisted-enum-alarm") {
        "reject" => rejected(
            "unlisted-enum-alarm",
            where_,
            "it has an alarm, and its encoding can hold a raw value that \
             no label lists, which --resolve-open unlisted-enum:accept \
             keeps; the XTCE schema makes such a value an alarm case \
             without saying at which level, and the alarm's \
             defaultAlarmLevel may or may not be meant for it (undefined \
             46)",
        ),
        "default-level" => Ok(()),
        level => {
            let alarmed = d.labels.clone();
            for lab in &vt.labels {
                let named = alarmed
                    .iter()
                    .any(|l| (l.0, l.1) == (lab.value, lab.max_value));
                if !named {
                    d.labels.push((lab.value, lab.max_value, d.default));
                }
            }
            d.default = level_index(level);
            Ok(())
        }
    }
}

/// Gives a level's index in [`LEVELS`].
///
/// # Arguments
///
/// * `name` - The level's name, one of [`LEVELS`].
///
/// # Returns
///
/// Its index.
///
/// # Panics
///
/// If it isn't a level, which `--resolve-open` refuses first.
fn level_index(name: &str) -> i64 {
    LEVELS
        .iter()
        .position(|l| *l == name)
        .expect("a level --resolve-open accepts") as i64
}

/// Tells whether a value lies between a band's bounds, whatever its form.
///
/// # Arguments
///
/// * `b` - The band.
/// * `x` - The value.
///
/// # Returns
///
/// Whether it lies between them, a missing bound being infinite.
fn in_bounds(b: &Band, x: f64) -> bool {
    let lo = b.lo.as_ref().map(Num::as_f64);
    let hi = b.hi.as_ref().map(Num::as_f64);
    in_band(x, lo, b.lo_incl, hi, b.hi_incl)
}

/// Gives a value inside a band of values no range covers, as
/// [`uncovered`] makes them: its bound, for a single value, and otherwise
/// a value between its bounds, or beyond the one it has.
///
/// # Arguments
///
/// * `g` - The band, whose `inside` is true.
///
/// # Returns
///
/// The value.
fn inner_value(g: &Band) -> f64 {
    let away = |p: f64| p.abs().max(1.0);
    match (
        g.lo.as_ref().map(Num::as_f64),
        g.hi.as_ref().map(Num::as_f64),
    ) {
        (Some(l), Some(h)) => l + (h - l) / 2.0,
        (Some(l), None) => l + away(l),
        (None, Some(h)) => h - away(h),
        (None, None) => 0.0,
    }
}

/// Makes the bands for the values that no range of an `AlarmMultiRanges`
/// covers: those that none of its ranges' bands raises, at any level,
/// normal included, and, unless `middles` says they are covered, that lie
/// between the bounds of an outside range (ambiguous 26).
///
/// # Arguments
///
/// * `bands`   - The ranges' bands.
/// * `level`   - The level of a value in no range.
/// * `middles` - Whether the values between an outside range's bounds,
///               which it doesn't raise, are covered by it, as normal.
///
/// # Returns
///
/// One band, raising values inside it to `level`, for each stretch of
/// values that no range covers, in order.
fn uncovered(bands: &[Band], level: i64, middles: bool) -> Vec<Band> {
    let covered = |x: f64| {
        bands
            .iter()
            .any(|b| (middles && !b.inside) || in_bounds(b, x) == b.inside)
    };
    let mut points: Vec<f64> = bands
        .iter()
        .flat_map(|b| [&b.lo, &b.hi])
        .flatten()
        .map(Num::as_f64)
        .collect();
    points.sort_by(f64::total_cmp);
    points.dedup();
    // The number line in pieces, in order: each stretch between two
    // bounds (or before the first or after the last), and each bound.
    // A piece is its lower bound, its upper bound, whether it is a single
    // bound, and a value in it.
    let mut pieces: Vec<(Option<f64>, Option<f64>, bool, f64)> = Vec::new();
    let away = |p: f64| p.abs().max(1.0);
    match (points.first(), points.last()) {
        (Some(&first), Some(&last)) => {
            pieces.push((None, Some(first), false, first - away(first)));
            for (i, &p) in points.iter().enumerate() {
                pieces.push((Some(p), Some(p), true, p));
                let next = points.get(i + 1).copied();
                let x = match next {
                    Some(n) => p + (n - p) / 2.0,
                    None => last + away(last),
                };
                pieces.push((Some(p), next, false, x));
            }
        }
        _ => pieces.push((None, None, false, 0.0)),
    }
    // Runs of pieces no range covers, each a band.
    let mut out = Vec::new();
    let mut run: Option<(Option<f64>, bool)> = None;
    for (i, &(lo, hi, point, x)) in pieces.iter().enumerate() {
        let free = !covered(x);
        if free && run.is_none() {
            run = Some((lo, point));
        }
        let ends = pieces.get(i + 1).is_none_or(|n| covered(n.3));
        if let (true, true, Some((start, start_incl))) = (free, ends, run) {
            out.push(Band {
                level,
                lo: start.map(Num::Float),
                lo_incl: start_incl,
                hi: hi.map(Num::Float),
                hi_incl: point,
                inside: true,
            });
            run = None;
        }
    }
    out
}
