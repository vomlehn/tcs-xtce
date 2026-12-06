//! The plan of a packet's alarms that every generator renders in its own
//! language: which branches an alarm's contexts make, what raises the
//! level in each. Deciding these once keeps the languages' alarms the
//! same; each generator only writes them in its syntax.

use std::sync::Arc;

use tcsxtce_parse::dump::Shared;
use tcsxtce_parse::model::{
    Alarm, AlarmContext, AlarmCriteria, AlarmDef, Band, Change, CustomAlarm,
    Dfa, Hook, Input, Term,
};

/// Where a branch of an alarm's contexts stands among the others.
#[derive(Debug, Clone, Copy)]
pub enum Branch<'m> {
    /// The first context, tested with its criteria.
    First(&'m [Term]),
    /// A later context, tested only when those before it don't match.
    Next(&'m [Term]),
    /// The default, when no context matches.
    Else,
    /// The default of an alarm with no contexts, tested with nothing.
    Only,
}

/// The branches of an alarm, in order: each context, then the default.
#[derive(Debug, Clone)]
pub struct Branches<'m> {
    /// Each branch and the definition that applies in it.
    pub arms: Vec<(Branch<'m>, &'m AlarmDef)>,
    /// Whether the branches make a conditional that must be closed: the
    /// alarm has contexts.
    pub closed: bool,
}

/// Plans the branches of an alarm bound to a packet.
///
/// # Arguments
///
/// * `al` - The alarm.
///
/// # Returns
///
/// Its branches.
///
/// # Panics
///
/// If a context isn't bound to the packet, which a site's always is.
pub fn branches(al: &Alarm) -> Branches<'_> {
    let mut arms = Vec::new();
    for (k, (ctx, ad)) in al.contexts.iter().enumerate() {
        let AlarmContext::Bound(terms) = ctx else {
            panic!("an alarm bound to the packet")
        };
        let b = if k == 0 {
            Branch::First(terms)
        } else {
            Branch::Next(terms)
        };
        arms.push((b, ad));
    }
    let closed = !al.contexts.is_empty();
    if let Some(def) = &al.default {
        arms.push((if closed { Branch::Else } else { Branch::Only }, def));
    }
    Branches { arms, closed }
}

/// One thing that may raise the level an alarm definition gives a value,
/// in the order every language checks them.
#[derive(Debug, Clone, Copy)]
pub enum Raise<'m> {
    /// The change ranges, on how the value changed: only when monitoring.
    Change(&'m Change),
    /// The minViolations and minConformance: only when monitoring and
    /// they aren't both 1.
    Persist(i64, i64),
    /// A range the value must lie in.
    Band(&'m Band),
    /// An enumeration's (first value, last value, level) for each label,
    /// and the level when none matches.
    Labels(&'m [(i64, i64, i64)], i64),
    /// A string's patterns and their levels, and the level when none
    /// matches.
    Patterns(&'m [(Arc<Dfa>, i64)], i64),
    /// A CustomAlarm: its hook and the inputs bound to the packet.
    Custom(&'m Shared<Hook>, &'m [Input]),
    /// An AlarmCondition: its level and its criteria.
    Condition(i64, &'m [Term]),
}

/// Plans what raises the level an alarm definition gives a value.
///
/// # Arguments
///
/// * `ad`   - The definition, bound to the packet.
/// * `kind` - The kind of the value.
/// * `live` - Whether the level counts earlier samples, as a monitor
///            does: only then do change ranges and persistence apply.
///
/// # Returns
///
/// Each thing to check, in order.
///
/// # Panics
///
/// If its custom alarm or conditions aren't bound to the packet.
pub fn raises<'m>(ad: &'m AlarmDef, kind: &str, live: bool) -> Vec<Raise<'m>> {
    let mut out = Vec::new();
    if let (true, Some(c)) = (live, &ad.change) {
        out.push(Raise::Change(c));
    }
    if live && (ad.min_violations, ad.min_conformance) != (1, 1) {
        out.push(Raise::Persist(ad.min_violations, ad.min_conformance));
    }
    out.extend(ad.bands.iter().map(Raise::Band));
    if kind == "enum" && (!ad.labels.is_empty() || ad.default != 0) {
        out.push(Raise::Labels(&ad.labels, ad.default));
    }
    if kind == "string" && (!ad.patterns.is_empty() || ad.default != 0) {
        out.push(Raise::Patterns(&ad.patterns, ad.default));
    }
    if let Some(custom) = &ad.custom {
        let CustomAlarm::Bound(h, ins) = custom else {
            panic!("a custom alarm bound to the packet")
        };
        out.push(Raise::Custom(h, ins));
    }
    for (level, terms) in &ad.conditions {
        let AlarmCriteria::Bound(terms) = terms else {
            panic!("alarm conditions bound to the packet")
        };
        out.push(Raise::Condition(*level, terms));
    }
    out
}
