//! The plan of a packet's alarms that every generator renders in its own
//! language: which branches an alarm's contexts make, what raises the
//! level in each, and the steps from a field to each member or element
//! with an alarm. Deciding these once keeps the languages' alarms the
//! same; each generator only writes them in its syntax.

use std::sync::Arc;

use tcsxtce_parse::dump::Shared;
use tcsxtce_parse::model::{
    Alarm, AlarmContext, AlarmCriteria, AlarmDef, AlarmSite, ArrayEnc, Band,
    Change, CustomAlarm, Dfa, Encoding, Hook, Input, Member, Mission, SiteStep,
    Term, VType,
};

use super::common::resolved;

/// One step of the code that gives the level an alarm gives a value,
/// which each language writes in its syntax. The code has `lv`, the
/// level so far, and when monitoring `mv` and `mc`, the minViolations and
/// minConformance of the definition whose level is given.
#[derive(Debug, Clone, Copy)]
pub enum Step<'m> {
    /// Opens a block run when the criteria hold.
    If(&'m [Term]),
    /// Closes the block before and opens one run when the criteria hold
    /// and those of the blocks before didn't.
    ElseIf(&'m [Term]),
    /// Closes the block before and opens one run when none of those
    /// before ran.
    Else,
    /// Closes a block.
    End,
    /// Raises `lv` (and sets `mv` and `mc`) as a definition says.
    Def(&'m AlarmDef),
    /// Gives no alarm, for a disabled definition: sets `mv` and `mc` to
    /// 1. `lv` is 0 wherever the plan puts this, so it is left alone.
    Off,
    /// Gives the value no level, as none of the contexts of an alarm with
    /// no default hold, under `--resolve-open context-none-active:no-level`
    /// (incomplete 42): sets `wait`, so that the sample is recorded but
    /// not counted.
    Unmatched,
}

/// Says whether an alarm gives a value no level where none of its
/// contexts' criteria hold, as `--resolve-open context-none-active:no-level`
/// reads an alarm with contexts and no DefaultAlarm (incomplete 42): the
/// code that gives its level then has `wait`, which [`Step::Unmatched`]
/// sets.
///
/// # Arguments
///
/// * `m`  - The compiled mission.
/// * `al` - The alarm.
///
/// # Returns
///
/// Whether it does.
pub fn unmatched_no_level(m: &Mission, al: &Alarm) -> bool {
    !al.contexts.is_empty()
        && al.default.is_none()
        && resolved(m, "context-none-active:no-level")
}

/// Gives the step a definition makes where it applies.
///
/// # Arguments
///
/// * `ad` - The definition.
///
/// # Returns
///
/// [`Step::Off`] if it is disabled, or else [`Step::Def`].
fn def(ad: &AlarmDef) -> Step<'_> {
    if ad.disabled {
        Step::Off
    } else {
        Step::Def(ad)
    }
}

/// Plans the code that gives the level an alarm bound to a packet gives
/// a value: the definition of the first context whose criteria hold, or
/// the default when none does, as XTCE says (contradictory 82, settled by
/// the schema's ContextAlarmList annotations). A disabled definition the
/// search reaches gives no alarm, as the XTCE 1.3 schema's annotation of
/// `disabled` says. Under `unmatched`, an alarm with no default whose
/// contexts' criteria all fail ends with [`Step::Unmatched`].
///
/// # Arguments
///
/// * `al`        - The alarm.
/// * `unmatched` - Whether no context holding gives no level, as
///                 [`unmatched_no_level`] says.
///
/// # Returns
///
/// The steps, in order.
///
/// # Panics
///
/// If a context isn't bound to the packet, which a site's always is.
pub fn context_steps(al: &Alarm, unmatched: bool) -> Vec<Step<'_>> {
    if al.contexts.is_empty() {
        return al.default.iter().map(def).collect();
    }
    let mut out = Vec::new();
    for (k, (ctx, ad)) in al.contexts.iter().enumerate() {
        let AlarmContext::Bound(terms) = ctx else {
            panic!("an alarm bound to the packet")
        };
        out.push(if k == 0 {
            Step::If(terms)
        } else {
            Step::ElseIf(terms)
        });
        out.push(def(ad));
    }
    if let Some(d) = &al.default {
        out.push(Step::Else);
        out.push(def(d));
    } else if unmatched {
        out.push(Step::Else);
        out.push(Step::Unmatched);
    }
    out.push(Step::End);
    out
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
    if kind == "enum" && ad.labelled() {
        out.push(Raise::Labels(&ad.labels, ad.default));
    }
    if kind == "string" && ad.patterned() {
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

/// A step from a field's value towards a value with an alarm, numbered
/// as the generated code's variables are: `v{d}` is the value the step
/// starts from, `v{d + 1}` the one it reaches.
#[derive(Debug, Clone, Copy)]
pub enum Walk<'m> {
    /// Into a member of an aggregate.
    Member {
        /// The number of the value it starts from.
        d: usize,
        /// The member.
        member: &'m Member,
    },
    /// Over each element of an array, in a loop with index `i{d}`.
    Elements {
        /// The number of the value it starts from, and of its loop.
        d: usize,
        /// The array's encoding.
        array: &'m ArrayEnc,
        /// Each dimension's size, 0 for the one whose size varies.
        sizes: [u32; 8],
        /// Each dimension's StartingIndex.
        starts: [u32; 8],
        /// How many dimensions it has, and so indices it adds.
        dims: usize,
        /// The indices before its own.
        rank: usize,
        /// Its largest count, at least 1: how many monitor states each
        /// of the outer value's states holds for its elements.
        most: i64,
    },
}

/// The steps from a field's value to one with an alarm.
#[derive(Debug, Clone)]
pub struct SitePlan<'m> {
    /// The steps, in order.
    pub steps: Vec<Walk<'m>>,
    /// The type of the value reached.
    pub leaf: &'m VType,
    /// The number of the value reached, `v{last}`.
    pub last: usize,
    /// How many indices it has.
    pub rank: usize,
}

/// Plans the steps from a field's value to one of its alarm sites.
///
/// # Arguments
///
/// * `vt`   - The field's type.
/// * `site` - The site.
///
/// # Returns
///
/// The plan.
///
/// # Panics
///
/// If a step doesn't fit the type, which a site's steps always do.
pub fn site_plan<'m>(vt: &'m VType, site: &AlarmSite) -> SitePlan<'m> {
    let (mut vt, mut rank) = (vt, 0usize);
    let mut steps = Vec::new();
    for (d, step) in site.steps.iter().enumerate() {
        match (step, &vt.enc) {
            (SiteStep::Member(i), Encoding::Aggregate(e)) => {
                let member = &e.members[*i as usize];
                steps.push(Walk::Member { d, member });
                vt = &member.vtype;
            }
            (SiteStep::Elements, Encoding::Array(e)) => {
                let (sizes, starts, dims) = e.index_dims();
                steps.push(Walk::Elements {
                    d,
                    array: e,
                    sizes,
                    starts,
                    dims,
                    rank,
                    most: e.count.max_total().max(1),
                });
                rank += dims;
                vt = &e.elem;
            }
            _ => panic!("a site's step that doesn't fit its type"),
        }
    }
    SitePlan {
        last: steps.len(),
        steps,
        leaf: vt,
        rank,
    }
}
