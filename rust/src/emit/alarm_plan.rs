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

/// How an alarm's contexts are evaluated, as `--resolve-open
/// context-alarms` reads them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextMode {
    /// The first context whose criteria hold gives the level.
    FirstActive,
    /// The most severe level of all contexts whose criteria hold.
    MostSevere,
    /// The first context whose criteria hold and that raises a level,
    /// going on to the next and then to the default while each raises
    /// none.
    FallThrough,
    /// As `FallThrough`, but a context whose criteria hold and that holds
    /// the alarm raised, waiting for its own minConformance samples in
    /// limits, judges the sample itself, as `--resolve-open
    /// context-held-alarm:alarm-state` reads it.
    FallThroughHeld,
}

impl ContextMode {
    /// Gives how a mission's alarms evaluate their contexts.
    ///
    /// # Arguments
    ///
    /// * `m` - The compiled mission.
    ///
    /// # Returns
    ///
    /// The mode.
    pub fn of(m: &Mission) -> Self {
        if resolved(m, "context-alarms:most-severe") {
            ContextMode::MostSevere
        } else if resolved(m, "context-alarms:fall-through") {
            if resolved(m, "context-held-alarm:alarm-state") {
                ContextMode::FallThroughHeld
            } else {
                ContextMode::FallThrough
            }
        } else {
            ContextMode::FirstActive
        }
    }
}

/// One step of the code that gives the level an alarm gives a value,
/// which each language writes in its syntax. The code has `lv`, the
/// level so far, and when monitoring `mv` and `mc`, the minViolations and
/// minConformance of the definition whose level is given; `hit` says
/// whether a context's criteria held, and `o` keeps the level (and `mv`
/// and `mc`) before a context's definition is evaluated.
#[derive(Debug, Clone, Copy)]
pub enum Step<'m> {
    /// Declares `hit`, false.
    DeclareHit,
    /// Opens a block run when the criteria hold.
    If(&'m [Term]),
    /// Closes the block before and opens one run when the criteria hold
    /// and those of the blocks before didn't.
    ElseIf(&'m [Term]),
    /// Closes the block before and opens one run when none of those
    /// before ran.
    Else,
    /// Opens a block run when `lv` is 0 and the criteria, if any, hold.
    IfNoLevel(Option<&'m [Term]>),
    /// Declares `arm`, 0, the definition that gives the level, under
    /// `FallThroughHeld`.
    DeclareArm {
        /// Whether to declare `stop` too, false: whether a context that
        /// holds the alarm has judged the sample.
        stop: bool,
    },
    /// Opens a block run when `lv` is 0, `stop` is false and the
    /// criteria, if any, hold, under `FallThroughHeld`.
    IfOpen(Option<&'m [Term]>),
    /// Sets `arm` to a definition's place, a ContextAlarm's among the
    /// alarm's, from 0, or their count for the DefaultAlarm, under
    /// `FallThroughHeld`; and, with a minConformance, sets `stop` when the
    /// state says the definition holds the alarm and still waits for that
    /// many samples in limits.
    Arm {
        /// The definition's place.
        index: u32,
        /// Its minConformance, where a definition follows it that `stop`
        /// keeps from judging the sample, and it is above 1, so that it
        /// can hold the alarm.
        hold: Option<i64>,
    },
    /// Opens a block run when `hit` is false.
    IfNoHit,
    /// Closes a block.
    End,
    /// Keeps `lv` (and `mv` and `mc`) in `o`, and sets `lv` to 0 (and
    /// `mv` and `mc` to 1, unless the definition that follows sets
    /// them).
    Save {
        /// Whether `mv` and `mc` are reset.
        reset: bool,
    },
    /// Puts back what `o` keeps when `lv` is no more severe than it and,
    /// when monitoring, `hit` is set: the first context whose criteria
    /// hold gives its own level (and `mv` and `mc`), and a later one only
    /// a more severe level.
    KeepMoreSevere,
    /// Sets `hit`.
    Hit,
    /// Sets `mv` and `mc` to 1.
    ResetPersist,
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

/// Says whether a definition sets `mv` and `mc` when monitoring.
///
/// # Arguments
///
/// * `ad` - The definition.
///
/// # Returns
///
/// Whether it does.
fn persists(ad: &AlarmDef) -> bool {
    (ad.min_violations, ad.min_conformance) != (1, 1)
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

/// Says whether the code that gives the level an alarm gives a value
/// tells the monitor which definition gave it, as [`Step::DeclareArm`]
/// and [`Step::Arm`] work it out: under `FallThroughHeld`, for a
/// monitored alarm with contexts.
///
/// # Arguments
///
/// * `al`   - The alarm.
/// * `mode` - How its contexts are evaluated.
/// * `live` - Whether it is monitored.
///
/// # Returns
///
/// Whether the code ends by giving the monitor `arm`.
pub fn tracks_arm(al: &Alarm, mode: ContextMode, live: bool) -> bool {
    live && mode == ContextMode::FallThroughHeld && !al.contexts.is_empty()
}

/// Plans the code that gives the level an alarm bound to a packet gives
/// a value, evaluating its contexts as `mode` says. The default applies
/// when no context's criteria hold; under `MostSevere`, the first of
/// the definitions giving the most severe level gives `mv` and `mc`, and
/// under `FallThrough`, the last evaluated. A disabled definition the
/// search reaches ends it with no alarm, as the XTCE 1.3 schema's
/// annotation of `disabled` says: under `MostSevere`, a disabled
/// context whose criteria hold gives none whatever the others give, and
/// under `FallThrough` the contexts after one whose criteria hold, and
/// the default, are not evaluated. Under `FallThroughHeld`, when
/// monitored, a context whose criteria hold and that holds the alarm,
/// waiting for its minConformance samples in limits, ends the search with
/// its own level and persistence, and `arm` says which definition gave
/// the level. Under `unmatched`, an alarm with no default whose contexts'
/// criteria all fail ends with [`Step::Unmatched`]: under `MostSevere` and
/// the fall-through modes, `hit` says whether any held, a disabled
/// context's included.
///
/// # Arguments
///
/// * `al`        - The alarm.
/// * `mode`      - How its contexts are evaluated.
/// * `live`      - Whether it is monitored, so that `mv` and `mc` matter.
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
pub fn context_steps(
    al: &Alarm,
    mode: ContextMode,
    live: bool,
    unmatched: bool,
) -> Vec<Step<'_>> {
    let ctxs: Vec<(&[Term], &AlarmDef)> = al
        .contexts
        .iter()
        .map(|(ctx, ad)| {
            let AlarmContext::Bound(terms) = ctx else {
                panic!("an alarm bound to the packet")
            };
            (terms.as_slice(), ad)
        })
        .collect();
    let mut out = Vec::new();
    let reset = |ad: &AlarmDef| live && !persists(ad);
    match mode {
        _ if ctxs.is_empty() => out.extend(al.default.iter().map(def)),
        ContextMode::FirstActive => {
            for (k, (terms, ad)) in ctxs.iter().enumerate() {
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
        }
        ContextMode::MostSevere => {
            // Any disabled context whose criteria hold gives no alarm;
            // only when none holds are the others evaluated.
            let (off, on): (Vec<_>, Vec<_>) =
                ctxs.iter().partition(|(_, ad)| ad.disabled);
            for (k, (terms, _)) in off.iter().enumerate() {
                out.push(if k == 0 {
                    Step::If(terms)
                } else {
                    Step::ElseIf(terms)
                });
                out.push(Step::Off);
            }
            if !off.is_empty() {
                if on.is_empty() && al.default.is_none() {
                    if unmatched {
                        out.push(Step::Else);
                        out.push(Step::Unmatched);
                    }
                    out.push(Step::End);
                    return out;
                }
                out.push(Step::Else);
            }
            // hit is read by a monitored alarm's KeepMoreSevere, by the
            // default, and by Unmatched, the disabled contexts having
            // failed to reach here; an alarm with none of them has none,
            // for C not to warn of a variable set and never read.
            let hit = live || al.default.is_some() || unmatched;
            if hit {
                out.push(Step::DeclareHit);
            }
            for (terms, ad) in on {
                out.push(Step::If(terms));
                out.push(Step::Save { reset: reset(ad) });
                out.push(Step::Def(ad));
                out.push(Step::KeepMoreSevere);
                if hit {
                    out.push(Step::Hit);
                }
                out.push(Step::End);
            }
            if let Some(d) = &al.default {
                out.push(Step::IfNoHit);
                out.push(def(d));
                out.push(Step::End);
            } else if unmatched {
                out.push(Step::IfNoHit);
                out.push(Step::Unmatched);
                out.push(Step::End);
            }
            if !off.is_empty() {
                out.push(Step::End);
            }
        }
        ContextMode::FallThrough | ContextMode::FallThroughHeld => {
            let held = live && mode == ContextMode::FallThroughHeld;
            let arms: Vec<(Option<&[Term]>, &AlarmDef)> = ctxs
                .iter()
                .map(|(t, ad)| (Some(*t), *ad))
                .chain(al.default.iter().map(|d| (None, d)))
                .collect();
            // A definition may hold the alarm where it can be raised by it
            // and wait for more than one sample in limits, and something
            // follows it for it to keep from judging the sample.
            let hold = |k: usize| {
                let ad = arms[k].1;
                (held
                    && !ad.disabled
                    && ad.min_conformance > 1
                    && k + 1 < arms.len())
                .then_some(ad.min_conformance)
            };
            let stops = (0..arms.len()).any(|k| hold(k).is_some());
            if held {
                out.push(Step::DeclareArm { stop: stops });
            }
            // An alarm with no default reaches only contexts here, each
            // setting hit where its criteria hold.
            let unmatched = unmatched && al.default.is_none();
            if unmatched {
                out.push(Step::DeclareHit);
            }
            let mut arms = arms.iter().copied().enumerate().peekable();
            // The blocks a disabled definition opens, each closed at the
            // end: what follows it runs, in its else, only when it didn't
            // apply.
            let mut open = 0;
            while let Some((k, (terms, ad))) = arms.next() {
                out.push(if stops && k > 0 {
                    Step::IfOpen(terms)
                } else {
                    Step::IfNoLevel(terms)
                });
                if unmatched {
                    out.push(Step::Hit);
                }
                if ad.disabled {
                    out.push(Step::Off);
                    if arms.peek().is_some() {
                        out.push(Step::Else);
                    }
                    open += 1;
                    continue;
                }
                if reset(ad) {
                    out.push(Step::ResetPersist);
                }
                out.push(Step::Def(ad));
                if held {
                    out.push(Step::Arm {
                        index: k as u32,
                        hold: hold(k),
                    });
                }
                out.push(Step::End);
            }
            out.extend(std::iter::repeat_n(Step::End, open));
            if unmatched {
                out.push(Step::IfNoHit);
                out.push(Step::Unmatched);
                out.push(Step::End);
            }
        }
    }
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
