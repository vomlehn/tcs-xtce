//! A meta-command's verifiers and significances, as data, for C: the
//! `xtce_dyn_verifier` and `xtce_dyn_significance` functions, over
//! [`Mission::verifiers`], [`Mission::significance`] and
//! [`Mission::default_significance`].
//!
//! A verifier's, significance's or condition node's numbers go into a
//! struct the caller gives; each of its texts is written into the
//! caller's buffer, as `snprintf` does, by the matching `_text` function,
//! which an `XTCE_DYN_TEXT_` code tells which to write. A condition, a
//! tree, is given flattened in pre-order: node 0 is the root, and each
//! node says how many children it has, which are the nodes after it, each
//! followed by its own, so that C can rebuild the tree. Each call walks
//! the condition from its root, and nothing allocates.
//!
//! [`Mission::verifiers`]: tcsxtce_parse::dynxtce::Mission::verifiers
//! [`Mission::significance`]: tcsxtce_parse::dynxtce::Mission::significance
//! [`Mission::default_significance`]:
//!     tcsxtce_parse::dynxtce::Mission::default_significance

use safer_ffi::prelude::*;
use tcsxtce_parse::dynxtce::{
    Condition, Operand, ParamRef, Percent, Significance, Verifier, Window,
};

use super::{
    fail, node, place, tell_bytes, xtce_dyn_mission, xtce_dyn_node,
    xtce_dyn_result, Told, FOREIGN, OK, XTCE_DYN_ERROR_NO_CONDITION,
    XTCE_DYN_ERROR_NO_RESTRICTION, XTCE_DYN_ERROR_NO_SIGNIFICANCE,
    XTCE_DYN_ERROR_NO_TEXT, XTCE_DYN_ERROR_NO_VERIFIER, XTCE_DYN_ERROR_UNKNOWN,
    XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_STATUS_INTERNAL,
};

/// A verifier's stage: one of the `XTCE_DYN_STAGE_` constants, in the
/// schema's order of a VerifierSet's elements.
pub type xtce_dyn_stage = i32;

/// TransferredToRangeVerifier.
pub const XTCE_DYN_STAGE_TRANSFERRED_TO_RANGE: xtce_dyn_stage = 0;
/// SentFromRangeVerifier.
pub const XTCE_DYN_STAGE_SENT_FROM_RANGE: xtce_dyn_stage = 1;
/// ReceivedVerifier.
pub const XTCE_DYN_STAGE_RECEIVED: xtce_dyn_stage = 2;
/// AcceptedVerifier.
pub const XTCE_DYN_STAGE_ACCEPTED: xtce_dyn_stage = 3;
/// QueuedVerifier.
pub const XTCE_DYN_STAGE_QUEUED: xtce_dyn_stage = 4;
/// ExecutionVerifier.
pub const XTCE_DYN_STAGE_EXECUTION: xtce_dyn_stage = 5;
/// CompleteVerifier.
pub const XTCE_DYN_STAGE_COMPLETE: xtce_dyn_stage = 6;
/// FailedVerifier.
pub const XTCE_DYN_STAGE_FAILED: xtce_dyn_stage = 7;

/// The stages as the Rust codec names them, each at its constant's place.
const STAGES: [&str; 8] = [
    "TransferredToRange",
    "SentFromRange",
    "Received",
    "Accepted",
    "Queued",
    "Execution",
    "Complete",
    "Failed",
];

/// How a verifier's window of checking is given: one of the
/// `XTCE_DYN_WINDOW_` constants.
pub type xtce_dyn_window = i32;

/// A CheckWindow: durations, from what `relative_to` says.
pub const XTCE_DYN_WINDOW_TIMES: xtce_dyn_window = 0;
/// CheckWindowAlgorithms: the names of the algorithms that give when
/// checking starts and stops.
pub const XTCE_DYN_WINDOW_ALGORITHMS: xtce_dyn_window = 1;

/// What a CheckWindow's times count from: one of the `XTCE_DYN_RELATIVE_`
/// constants, in the schema's order of `timeWindowIsRelativeTo`'s values.
pub type xtce_dyn_relative = i32;

/// Nothing: the window is given by algorithms.
pub const XTCE_DYN_RELATIVE_NONE: xtce_dyn_relative = 0;
/// `commandRelease`.
pub const XTCE_DYN_RELATIVE_COMMAND_RELEASE: xtce_dyn_relative = 1;
/// `timeLastVerifierPassed`.
pub const XTCE_DYN_RELATIVE_TIME_LAST_VERIFIER_PASSED: xtce_dyn_relative = 2;

/// The values of `timeWindowIsRelativeTo`, each at its constant's place
/// less one.
const RELATIVE: [&str; 2] = ["commandRelease", "timeLastVerifierPassed"];

/// How an execution verifier gives how far a command has got: one of the
/// `XTCE_DYN_PERCENT_` constants.
pub type xtce_dyn_percent = i32;

/// It gives none.
pub const XTCE_DYN_PERCENT_NONE: xtce_dyn_percent = 0;
/// A fixed percentage, in `percent_fixed`.
pub const XTCE_DYN_PERCENT_FIXED: xtce_dyn_percent = 1;
/// A parameter's value, `percent_parameter`, times `slope`, plus
/// `intercept`.
pub const XTCE_DYN_PERCENT_PARAMETER: xtce_dyn_percent = 2;

/// What a node of a condition is: one of the `XTCE_DYN_CONDITION_`
/// constants, in the order the Rust codec's `Condition` gives them.
pub type xtce_dyn_condition_kind = i32;

/// A parameter, `left`, compared by `op` with a value or another
/// parameter, as `operand` says.
pub const XTCE_DYN_CONDITION_COMPARE: xtce_dyn_condition_kind = 0;
/// Holds when all of its children do.
pub const XTCE_DYN_CONDITION_ALL: xtce_dyn_condition_kind = 1;
/// Holds when any of its children does.
pub const XTCE_DYN_CONDITION_ANY: xtce_dyn_condition_kind = 2;
/// A verifier's ContainerRef: the container's name is its text
/// `XTCE_DYN_TEXT_NAME`.
pub const XTCE_DYN_CONDITION_CONTAINER: xtce_dyn_condition_kind = 3;
/// A verifier's ParameterValueChange: the parameter, `left`, and the
/// change in its value that passes the verifier, `delta`.
pub const XTCE_DYN_CONDITION_CHANGE: xtce_dyn_condition_kind = 4;
/// A CustomAlgorithm, which the application evaluates: its name is its
/// text `XTCE_DYN_TEXT_NAME`.
pub const XTCE_DYN_CONDITION_ALGORITHM: xtce_dyn_condition_kind = 5;

/// A comparison's operator: one of the `XTCE_DYN_OP_` constants, in the
/// schema's order of ComparisonOperatorsType's values.
pub type xtce_dyn_op = i32;

/// None: the node isn't a comparison.
pub const XTCE_DYN_OP_NONE: xtce_dyn_op = 0;
/// `==`.
pub const XTCE_DYN_OP_EQ: xtce_dyn_op = 1;
/// `!=`.
pub const XTCE_DYN_OP_NE: xtce_dyn_op = 2;
/// `<`.
pub const XTCE_DYN_OP_LT: xtce_dyn_op = 3;
/// `<=`.
pub const XTCE_DYN_OP_LE: xtce_dyn_op = 4;
/// `>`.
pub const XTCE_DYN_OP_GT: xtce_dyn_op = 5;
/// `>=`.
pub const XTCE_DYN_OP_GE: xtce_dyn_op = 6;

/// The operators, each at its constant's place less one.
const OPS: [&str; 6] = ["==", "!=", "<", "<=", ">", ">="];

/// What a comparison compares its parameter with: one of the
/// `XTCE_DYN_OPERAND_` constants.
pub type xtce_dyn_operand = i32;

/// Nothing: the node isn't a comparison.
pub const XTCE_DYN_OPERAND_NONE: xtce_dyn_operand = 0;
/// A value, as written: the text `XTCE_DYN_TEXT_VALUE`.
pub const XTCE_DYN_OPERAND_VALUE: xtce_dyn_operand = 1;
/// Another parameter's value, `right`.
pub const XTCE_DYN_OPERAND_PARAMETER: xtce_dyn_operand = 2;

/// A significance's consequenceLevel: one of the `XTCE_DYN_LEVEL_`
/// constants, in the schema's order of its values. No meaning is attached
/// to it (contradictory 63).
pub type xtce_dyn_level = i32;

/// `normal`, which is also the level when none is given.
pub const XTCE_DYN_LEVEL_NORMAL: xtce_dyn_level = 0;
/// `vital`.
pub const XTCE_DYN_LEVEL_VITAL: xtce_dyn_level = 1;
/// `critical`.
pub const XTCE_DYN_LEVEL_CRITICAL: xtce_dyn_level = 2;
/// `forbidden`.
pub const XTCE_DYN_LEVEL_FORBIDDEN: xtce_dyn_level = 3;
/// `user1`.
pub const XTCE_DYN_LEVEL_USER1: xtce_dyn_level = 4;
/// `user2`.
pub const XTCE_DYN_LEVEL_USER2: xtce_dyn_level = 5;

/// The levels, each at its constant's place.
const LEVELS: [&str; 6] =
    ["normal", "vital", "critical", "forbidden", "user1", "user2"];

/// Which text of a verifier, a significance or a condition's node to
/// write: one of the `XTCE_DYN_TEXT_` constants, a verifier's first, then
/// a significance's, then a node's, each in the order of its fields. A
/// text the object may lack, such as a verifier's name, is empty when it
/// lacks it.
pub type xtce_dyn_text = i32;

/// A verifier's name; a container's or algorithm's node's name.
pub const XTCE_DYN_TEXT_NAME: xtce_dyn_text = 0;
/// The qualified name of the meta-command that gives a verifier or a
/// significance.
pub const XTCE_DYN_TEXT_BY: xtce_dyn_text = 1;
/// When a verifier's checking starts: a CheckWindow's
/// `timeToStartChecking`, as written (an xs:duration), or the name of
/// its start's algorithm.
pub const XTCE_DYN_TEXT_START: xtce_dyn_text = 2;
/// When a verifier's checking stops: a CheckWindow's
/// `timeToStopChecking`, or the name of its stop's algorithm.
pub const XTCE_DYN_TEXT_STOP: xtce_dyn_text = 3;
/// The qualified name of the parameter of a complete verifier's
/// ReturnParmRef.
pub const XTCE_DYN_TEXT_RETURNS_PARAMETER: xtce_dyn_text = 4;
/// The members and indexes after that parameter's name, as `.Member[2]`.
pub const XTCE_DYN_TEXT_RETURNS_PATH: xtce_dyn_text = 5;
/// The qualified name of the parameter an execution verifier's
/// PercentComplete reads.
pub const XTCE_DYN_TEXT_PERCENT_PARAMETER: xtce_dyn_text = 6;
/// The members and indexes after that parameter's name.
pub const XTCE_DYN_TEXT_PERCENT_PATH: xtce_dyn_text = 7;
/// A significance's reasonForWarning.
pub const XTCE_DYN_TEXT_REASON: xtce_dyn_text = 8;
/// The qualified name of the SpaceSystem a significance puts at risk.
pub const XTCE_DYN_TEXT_AT_RISK: xtce_dyn_text = 9;
/// The qualified name of the parameter a comparison compares, or whose
/// change a change's node checks.
pub const XTCE_DYN_TEXT_LEFT_PARAMETER: xtce_dyn_text = 10;
/// The members and indexes after that parameter's name.
pub const XTCE_DYN_TEXT_LEFT_PATH: xtce_dyn_text = 11;
/// The value a comparison compares it with, as written.
pub const XTCE_DYN_TEXT_VALUE: xtce_dyn_text = 12;
/// The qualified name of the parameter a comparison compares it with.
pub const XTCE_DYN_TEXT_RIGHT_PARAMETER: xtce_dyn_text = 13;
/// The members and indexes after that parameter's name.
pub const XTCE_DYN_TEXT_RIGHT_PATH: xtce_dyn_text = 14;

/// The numbers of a reference to a parameter that a condition, a
/// ReturnParmRef or a PercentComplete reads; its name and path are texts.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct xtce_dyn_param_ref {
    /// Which instance: 0 the latest, -1 the one before, and so on.
    pub instance: i64,
    /// Whether its calibrated value is read, rather than its raw value.
    pub calibrated: bool,
}

/// One verifier of a meta-command: its numbers. Its texts are written by
/// `xtce_dyn_verifier_text`, its argument restrictions by
/// `xtce_dyn_verifier_argument`, and the nodes of its condition by
/// `xtce_dyn_verifier_condition`.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct xtce_dyn_verifier_info {
    /// Its stage: an `XTCE_DYN_STAGE_` code.
    pub stage: xtce_dyn_stage,
    /// The number of nodes of its condition, 1 or more.
    pub conditions: usize,
    /// How its window of checking is given: an `XTCE_DYN_WINDOW_` code.
    pub window: xtce_dyn_window,
    /// Whether a CheckWindow gives when checking starts.
    pub has_start: bool,
    /// What a CheckWindow's times count from: an `XTCE_DYN_RELATIVE_`
    /// code, `XTCE_DYN_RELATIVE_NONE` for algorithms.
    pub relative_to: xtce_dyn_relative,
    /// The number of its argument restrictions: 0 when it applies for
    /// every value.
    pub arguments: usize,
    /// Whether a complete verifier gives a ReturnParmRef.
    pub has_returns: bool,
    /// That ReturnParmRef's numbers; zero when there is none.
    pub returns: xtce_dyn_param_ref,
    /// How an execution verifier gives how far the command has got: an
    /// `XTCE_DYN_PERCENT_` code.
    pub percent: xtce_dyn_percent,
    /// A fixed percentage; 0 for the others.
    pub percent_fixed: f64,
    /// The numbers of the parameter whose value gives the percentage;
    /// zero for the others.
    pub percent_parameter: xtce_dyn_param_ref,
    /// The parameter's slope, 1 when not given; 0 for the others.
    pub slope: f64,
    /// The parameter's intercept, 0 when not given or for the others.
    pub intercept: f64,
}

/// One significance of a meta-command: its numbers. Its texts are written
/// by `xtce_dyn_significance_text`, and the nodes of its context's
/// condition by `xtce_dyn_significance_condition`.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct xtce_dyn_significance_info {
    /// Its consequenceLevel: an `XTCE_DYN_LEVEL_` code.
    pub level: xtce_dyn_level,
    /// Whether it holds in a context, rather than being a default.
    pub has_context: bool,
    /// The number of nodes of its context's condition; 0 for a default.
    pub conditions: usize,
}

/// One node of a condition, as `xtce_dyn_verifier_condition` and
/// `xtce_dyn_significance_condition` give it: its numbers. Its texts are
/// written by the matching `_condition_text` function.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct xtce_dyn_condition_info {
    /// What it is: an `XTCE_DYN_CONDITION_` code.
    pub kind: xtce_dyn_condition_kind,
    /// How many children it has, the nodes that follow it in pre-order:
    /// 0 for any but `XTCE_DYN_CONDITION_ALL` and `_ANY`.
    pub children: usize,
    /// The numbers of the parameter a comparison compares, or whose
    /// change a change's node checks; zero for the others.
    pub left: xtce_dyn_param_ref,
    /// A comparison's operator: an `XTCE_DYN_OP_` code,
    /// `XTCE_DYN_OP_NONE` for the others.
    pub op: xtce_dyn_op,
    /// What a comparison compares with: an `XTCE_DYN_OPERAND_` code,
    /// `XTCE_DYN_OPERAND_NONE` for the others.
    pub operand: xtce_dyn_operand,
    /// The numbers of the parameter compared with, for
    /// `XTCE_DYN_OPERAND_PARAMETER`; zero for the others.
    pub right: xtce_dyn_param_ref,
    /// The change a change's node looks for; 0 for the others.
    pub delta: f64,
}

/// The numbers of no parameter, for a field that names none.
const NO_PARAM: xtce_dyn_param_ref = xtce_dyn_param_ref {
    instance: 0,
    calibrated: false,
};

/// A value of a kind this interface doesn't know, from a newer codec
/// library than it was built for.
const UNKNOWN: xtce_dyn_result =
    fail(XTCE_DYN_STATUS_INTERNAL, XTCE_DYN_ERROR_UNKNOWN);

/// Gives a C call's result from what its body gave.
///
/// # Arguments
///
/// * `r` - What the body gave.
///
/// # Returns
///
/// Success, or the failure.
fn answer(r: Result<(), xtce_dyn_result>) -> xtce_dyn_result {
    r.err().unwrap_or(OK)
}

/// Gives a value where a caller asked for it.
///
/// # Arguments
///
/// * `out` - Where it goes, or `None` for C's NULL.
/// * `v`   - The value.
fn give<T>(out: Option<&mut T>, v: T) {
    if let Some(out) = out {
        *out = v;
    }
}

/// Gives the code of a name the Rust codec gives, by its place in a list.
///
/// # Arguments
///
/// * `list`  - The names, in the order of their codes.
/// * `name`  - The name.
/// * `first` - The code of the list's first name.
///
/// # Returns
///
/// The code.
///
/// # Errors
///
/// `UNKNOWN` for a name the list lacks.
fn code(list: &[&str], name: &str, first: i32) -> Result<i32, xtce_dyn_result> {
    let p = place(list, name);
    if p == list.len() {
        return Err(UNKNOWN);
    }
    i32::try_from(p).map(|p| first + p).map_err(|_| UNKNOWN)
}

/// Gives the numbers of a reference to a parameter.
///
/// # Arguments
///
/// * `p` - The reference.
///
/// # Returns
///
/// Its numbers.
fn c_param(p: &ParamRef) -> xtce_dyn_param_ref {
    xtce_dyn_param_ref {
        instance: p.instance,
        calibrated: p.calibrated,
    }
}

/// Gives a text of a reference to a parameter that may be absent.
///
/// # Arguments
///
/// * `p`    - The reference, if there is one.
/// * `path` - Whether to give its path, rather than its parameter.
///
/// # Returns
///
/// The text; empty with no reference.
fn param_text(p: Option<&ParamRef>, path: bool) -> &str {
    match p {
        Some(p) if path => &p.path,
        Some(p) => &p.parameter,
        None => "",
    }
}

/// Gives the children of a node of a condition.
///
/// # Arguments
///
/// * `c` - The node.
///
/// # Returns
///
/// Its children; none for a leaf.
fn children(c: &Condition) -> &[Condition] {
    match c {
        Condition::All(v) | Condition::Any(v) => v,
        _ => &[],
    }
}

/// Counts the nodes of a condition.
///
/// # Arguments
///
/// * `c` - Its root.
///
/// # Returns
///
/// The nodes, its root among them.
fn nodes(c: &Condition) -> usize {
    1 + children(c).iter().map(nodes).sum::<usize>()
}

/// Finds a node of a condition by its place in pre-order.
///
/// # Arguments
///
/// * `c` - The condition's root.
/// * `k` - The place: 0 for the root.
///
/// # Returns
///
/// The node, or `None` past the last.
fn nth(c: &Condition, k: usize) -> Option<&Condition> {
    let Some(mut k) = k.checked_sub(1) else {
        return Some(c);
    };
    for child in children(c) {
        let n = nodes(child);
        if k < n {
            return nth(child, k);
        }
        k -= n;
    }
    None
}

/// Finds one of a meta-command's verifiers.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The meta-command.
/// * `i` - The verifier's place.
///
/// # Returns
///
/// The verifier.
///
/// # Errors
///
/// `FOREIGN` for a handle that isn't the mission's;
/// `XTCE_DYN_ERROR_NO_VERIFIER` past the last verifier.
fn verifier_at(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
) -> Result<&Verifier, xtce_dyn_result> {
    let n = node(&m.m, h).ok_or(FOREIGN)?;
    m.m.verifiers(n)
        .get(i)
        .ok_or(fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NO_VERIFIER))
}

/// Finds one of a meta-command's significances.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The meta-command.
/// * `i` - The significance's place.
///
/// # Returns
///
/// The significance.
///
/// # Errors
///
/// `FOREIGN` for a handle that isn't the mission's;
/// `XTCE_DYN_ERROR_NO_SIGNIFICANCE` past the last significance.
fn significance_at(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
) -> Result<&Significance, xtce_dyn_result> {
    let n = node(&m.m, h).ok_or(FOREIGN)?;
    m.m.significance(n).get(i).ok_or(fail(
        XTCE_DYN_STATUS_ARGUMENT,
        XTCE_DYN_ERROR_NO_SIGNIFICANCE,
    ))
}

/// Finds a node of a condition by its place in pre-order.
///
/// # Arguments
///
/// * `c` - The condition, if there is one.
/// * `k` - The node's place.
///
/// # Returns
///
/// The node.
///
/// # Errors
///
/// `XTCE_DYN_ERROR_NO_CONDITION` past the last node, or with no
/// condition.
fn condition_at(
    c: Option<&Condition>,
    k: usize,
) -> Result<&Condition, xtce_dyn_result> {
    c.and_then(|c| nth(c, k))
        .ok_or(fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NO_CONDITION))
}

/// A text that the object asked about doesn't have.
const NO_TEXT: xtce_dyn_result =
    fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NO_TEXT);

/// Gives a verifier's numbers.
///
/// # Arguments
///
/// * `v` - The verifier.
///
/// # Returns
///
/// Its numbers.
///
/// # Errors
///
/// `UNKNOWN` for a stage or window's origin this interface doesn't know.
fn verifier_info(
    v: &Verifier,
) -> Result<xtce_dyn_verifier_info, xtce_dyn_result> {
    let (window, has_start, relative_to) = match &v.window {
        Window::Times {
            start, relative_to, ..
        } => (
            XTCE_DYN_WINDOW_TIMES,
            start.is_some(),
            code(&RELATIVE, relative_to, XTCE_DYN_RELATIVE_COMMAND_RELEASE)?,
        ),
        Window::Algorithms { .. } => {
            (XTCE_DYN_WINDOW_ALGORITHMS, false, XTCE_DYN_RELATIVE_NONE)
        }
    };
    let mut out = xtce_dyn_verifier_info {
        stage: code(&STAGES, &v.stage, XTCE_DYN_STAGE_TRANSFERRED_TO_RANGE)?,
        conditions: nodes(&v.condition),
        window,
        has_start,
        relative_to,
        arguments: v.arguments.len(),
        has_returns: v.returns.is_some(),
        returns: v.returns.as_ref().map_or(NO_PARAM, c_param),
        percent: XTCE_DYN_PERCENT_NONE,
        percent_fixed: 0.0,
        percent_parameter: NO_PARAM,
        slope: 0.0,
        intercept: 0.0,
    };
    match &v.percent {
        None => {}
        Some(Percent::Fixed(f)) => {
            out.percent = XTCE_DYN_PERCENT_FIXED;
            out.percent_fixed = *f;
        }
        Some(Percent::Parameter {
            parameter,
            slope,
            intercept,
        }) => {
            out.percent = XTCE_DYN_PERCENT_PARAMETER;
            out.percent_parameter = c_param(parameter);
            out.slope = *slope;
            out.intercept = *intercept;
        }
    }
    Ok(out)
}

/// Gives one of a verifier's texts.
///
/// # Arguments
///
/// * `v`     - The verifier.
/// * `which` - Which text: an `XTCE_DYN_TEXT_` code.
///
/// # Returns
///
/// The text, empty when the verifier lacks it.
///
/// # Errors
///
/// `NO_TEXT` for a code that isn't a verifier's.
fn verifier_text(
    v: &Verifier,
    which: xtce_dyn_text,
) -> Result<&str, xtce_dyn_result> {
    let (start, stop) = match &v.window {
        Window::Times { start, stop, .. } => {
            (start.as_deref().unwrap_or(""), stop.as_str())
        }
        Window::Algorithms { start, stop } => (start.as_str(), stop.as_str()),
    };
    let percent = match &v.percent {
        Some(Percent::Parameter { parameter, .. }) => Some(parameter),
        _ => None,
    };
    Ok(match which {
        XTCE_DYN_TEXT_NAME => &v.name,
        XTCE_DYN_TEXT_BY => &v.by,
        XTCE_DYN_TEXT_START => start,
        XTCE_DYN_TEXT_STOP => stop,
        XTCE_DYN_TEXT_RETURNS_PARAMETER => {
            param_text(v.returns.as_ref(), false)
        }
        XTCE_DYN_TEXT_RETURNS_PATH => param_text(v.returns.as_ref(), true),
        XTCE_DYN_TEXT_PERCENT_PARAMETER => param_text(percent, false),
        XTCE_DYN_TEXT_PERCENT_PATH => param_text(percent, true),
        _ => return Err(NO_TEXT),
    })
}

/// Gives one of a significance's texts.
///
/// # Arguments
///
/// * `s`     - The significance.
/// * `which` - Which text: an `XTCE_DYN_TEXT_` code.
///
/// # Returns
///
/// The text, empty when the significance lacks it.
///
/// # Errors
///
/// `NO_TEXT` for a code that isn't a significance's.
fn significance_text(
    s: &Significance,
    which: xtce_dyn_text,
) -> Result<&str, xtce_dyn_result> {
    Ok(match which {
        XTCE_DYN_TEXT_BY => &s.by,
        XTCE_DYN_TEXT_REASON => &s.reason,
        XTCE_DYN_TEXT_AT_RISK => &s.at_risk,
        _ => return Err(NO_TEXT),
    })
}

/// Gives a node of a condition's numbers.
///
/// # Arguments
///
/// * `c` - The node.
///
/// # Returns
///
/// Its numbers.
///
/// # Errors
///
/// `UNKNOWN` for an operator this interface doesn't know.
fn condition_info(
    c: &Condition,
) -> Result<xtce_dyn_condition_info, xtce_dyn_result> {
    let mut out = xtce_dyn_condition_info {
        kind: XTCE_DYN_CONDITION_COMPARE,
        children: children(c).len(),
        left: NO_PARAM,
        op: XTCE_DYN_OP_NONE,
        operand: XTCE_DYN_OPERAND_NONE,
        right: NO_PARAM,
        delta: 0.0,
    };
    match c {
        Condition::Compare { left, op, right } => {
            out.left = c_param(left);
            out.op = code(&OPS, op, XTCE_DYN_OP_EQ)?;
            match right {
                Operand::Value(_) => out.operand = XTCE_DYN_OPERAND_VALUE,
                Operand::Parameter(p) => {
                    out.operand = XTCE_DYN_OPERAND_PARAMETER;
                    out.right = c_param(p);
                }
            }
        }
        Condition::All(_) => out.kind = XTCE_DYN_CONDITION_ALL,
        Condition::Any(_) => out.kind = XTCE_DYN_CONDITION_ANY,
        Condition::Container(_) => out.kind = XTCE_DYN_CONDITION_CONTAINER,
        Condition::Change { parameter, delta } => {
            out.kind = XTCE_DYN_CONDITION_CHANGE;
            out.left = c_param(parameter);
            out.delta = *delta;
        }
        Condition::Algorithm(_) => out.kind = XTCE_DYN_CONDITION_ALGORITHM,
    }
    Ok(out)
}

/// Gives one of a node of a condition's texts.
///
/// # Arguments
///
/// * `c`     - The node.
/// * `which` - Which text: an `XTCE_DYN_TEXT_` code.
///
/// # Returns
///
/// The text, empty when the node lacks it.
///
/// # Errors
///
/// `NO_TEXT` for a code that isn't a node's.
fn condition_text(
    c: &Condition,
    which: xtce_dyn_text,
) -> Result<&str, xtce_dyn_result> {
    let (left, value, right, name) = match c {
        Condition::Compare { left, right, .. } => match right {
            Operand::Value(v) => (Some(left), v.as_str(), None, ""),
            Operand::Parameter(p) => (Some(left), "", Some(p), ""),
        },
        Condition::Change { parameter, .. } => (Some(parameter), "", None, ""),
        Condition::Container(n) | Condition::Algorithm(n) => {
            (None, "", None, n.as_str())
        }
        Condition::All(_) | Condition::Any(_) => (None, "", None, ""),
    };
    Ok(match which {
        XTCE_DYN_TEXT_NAME => name,
        XTCE_DYN_TEXT_LEFT_PARAMETER => param_text(left, false),
        XTCE_DYN_TEXT_LEFT_PATH => param_text(left, true),
        XTCE_DYN_TEXT_VALUE => value,
        XTCE_DYN_TEXT_RIGHT_PARAMETER => param_text(right, false),
        XTCE_DYN_TEXT_RIGHT_PATH => param_text(right, true),
        _ => return Err(NO_TEXT),
    })
}

/// Gives how many verifiers a meta-command has: its bases' combined with
/// its own as `--resolve-open verifier-inheritance` reads them.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The meta-command.
///
/// # Returns
///
/// The count; 0 for a container or a handle that isn't the mission's.
#[ffi_export]
pub fn xtce_dyn_verifier_count(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
) -> usize {
    node(&m.m, h).map_or(0, |n| m.m.verifiers(n).len())
}

/// Gives the numbers of one of a meta-command's verifiers, which are in
/// the schema's order of stages.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The meta-command.
/// * `i`   - The verifier's place.
/// * `out` - Where its numbers go, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN` for a
/// handle that isn't the mission's, or with `XTCE_DYN_ERROR_NO_VERIFIER`
/// past the last verifier; `XTCE_DYN_STATUS_INTERNAL` with
/// `XTCE_DYN_ERROR_UNKNOWN` for a stage this interface doesn't know.
#[ffi_export]
pub fn xtce_dyn_verifier(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    out: Option<&mut xtce_dyn_verifier_info>,
) -> xtce_dyn_result {
    answer(
        verifier_at(m, h, i)
            .and_then(verifier_info)
            .map(|v| give(out, v)),
    )
}

/// Writes one of the texts of one of a meta-command's verifiers.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `h`     - The meta-command.
/// * `i`     - The verifier's place.
/// * `which` - Which text: `XTCE_DYN_TEXT_NAME`, `_BY`, `_START`,
///             `_STOP`, `_RETURNS_PARAMETER`, `_RETURNS_PATH`,
///             `_PERCENT_PARAMETER` or `_PERCENT_PATH`.
/// * `buf`   - Where the text goes, empty if the verifier lacks it.
/// * `len`   - Where the bytes the text takes go, without its NUL, or
///             NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_VERIFIER`, or `XTCE_DYN_ERROR_NO_TEXT` for a
/// `which` that isn't a verifier's.
#[ffi_export]
pub fn xtce_dyn_verifier_text(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    which: xtce_dyn_text,
    buf: c_slice::Mut<'_, u8>,
    len: Option<&mut usize>,
) -> xtce_dyn_result {
    answer(
        verifier_at(m, h, i)
            .and_then(|v| verifier_text(v, which))
            .map(|t| tell_bytes(Told::new(buf, len), t.as_bytes())),
    )
}

/// Writes one of a verifier's argument restrictions: an argument, and
/// the value, as written, for which the verifier applies.
///
/// # Arguments
///
/// * `m`         - The mission.
/// * `h`         - The meta-command.
/// * `i`         - The verifier's place.
/// * `j`         - The restriction's place.
/// * `name`      - Where the argument's name goes.
/// * `name_len`  - Where the bytes the name takes go, without its NUL, or
///                 NULL.
/// * `value`     - Where the value goes.
/// * `value_len` - Where the bytes the value takes go, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_VERIFIER`, or `XTCE_DYN_ERROR_NO_RESTRICTION` past
/// the last restriction.
#[ffi_export]
pub fn xtce_dyn_verifier_argument(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    j: usize,
    name: c_slice::Mut<'_, u8>,
    name_len: Option<&mut usize>,
    value: c_slice::Mut<'_, u8>,
    value_len: Option<&mut usize>,
) -> xtce_dyn_result {
    let found = verifier_at(m, h, i).and_then(|v| {
        v.arguments.get(j).ok_or(fail(
            XTCE_DYN_STATUS_ARGUMENT,
            XTCE_DYN_ERROR_NO_RESTRICTION,
        ))
    });
    answer(found.map(|(n, v)| {
        tell_bytes(Told::new(name, name_len), n.as_bytes());
        tell_bytes(Told::new(value, value_len), v.as_bytes());
    }))
}

/// Gives the numbers of a node of a verifier's condition.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The meta-command.
/// * `i`   - The verifier's place.
/// * `k`   - The node's place in pre-order: 0 for the root, below the
///           verifier's `conditions`.
/// * `out` - Where its numbers go, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_VERIFIER`, or `XTCE_DYN_ERROR_NO_CONDITION` past
/// the last node; `XTCE_DYN_STATUS_INTERNAL` with
/// `XTCE_DYN_ERROR_UNKNOWN` for an operator this interface doesn't know.
#[ffi_export]
pub fn xtce_dyn_verifier_condition(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    k: usize,
    out: Option<&mut xtce_dyn_condition_info>,
) -> xtce_dyn_result {
    answer(
        verifier_at(m, h, i)
            .and_then(|v| condition_at(Some(&v.condition), k))
            .and_then(condition_info)
            .map(|c| give(out, c)),
    )
}

/// Writes one of the texts of a node of a verifier's condition.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `h`     - The meta-command.
/// * `i`     - The verifier's place.
/// * `k`     - The node's place in pre-order.
/// * `which` - Which text: `XTCE_DYN_TEXT_NAME`, `_LEFT_PARAMETER`,
///             `_LEFT_PATH`, `_VALUE`, `_RIGHT_PARAMETER` or
///             `_RIGHT_PATH`.
/// * `buf`   - Where the text goes, empty if the node lacks it.
/// * `len`   - Where the bytes the text takes go, without its NUL, or
///             NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_VERIFIER`, `XTCE_DYN_ERROR_NO_CONDITION`, or
/// `XTCE_DYN_ERROR_NO_TEXT` for a `which` that isn't a node's.
#[ffi_export]
pub fn xtce_dyn_verifier_condition_text(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    k: usize,
    which: xtce_dyn_text,
    buf: c_slice::Mut<'_, u8>,
    len: Option<&mut usize>,
) -> xtce_dyn_result {
    answer(
        verifier_at(m, h, i)
            .and_then(|v| condition_at(Some(&v.condition), k))
            .and_then(|c| condition_text(c, which))
            .map(|t| tell_bytes(Told::new(buf, len), t.as_bytes())),
    )
}

/// Gives how many significances a meta-command has: its own
/// DefaultSignificance and ContextSignificances, then each base's in
/// turn.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The meta-command.
///
/// # Returns
///
/// The count; 0 for a container or a handle that isn't the mission's.
#[ffi_export]
pub fn xtce_dyn_significance_count(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
) -> usize {
    node(&m.m, h).map_or(0, |n| m.m.significance(n).len())
}

/// Gives the numbers of one of a meta-command's significances.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The meta-command.
/// * `i`   - The significance's place.
/// * `out` - Where its numbers go, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN` for a
/// handle that isn't the mission's, or with
/// `XTCE_DYN_ERROR_NO_SIGNIFICANCE` past the last significance;
/// `XTCE_DYN_STATUS_INTERNAL` with `XTCE_DYN_ERROR_UNKNOWN` for a level
/// this interface doesn't know.
#[ffi_export]
pub fn xtce_dyn_significance(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    out: Option<&mut xtce_dyn_significance_info>,
) -> xtce_dyn_result {
    answer(
        significance_at(m, h, i)
            .and_then(|s| {
                Ok(xtce_dyn_significance_info {
                    level: code(&LEVELS, &s.level, XTCE_DYN_LEVEL_NORMAL)?,
                    has_context: s.context.is_some(),
                    conditions: s.context.as_ref().map_or(0, nodes),
                })
            })
            .map(|s| give(out, s)),
    )
}

/// Writes one of the texts of one of a meta-command's significances.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `h`     - The meta-command.
/// * `i`     - The significance's place.
/// * `which` - Which text: `XTCE_DYN_TEXT_BY`, `_REASON` or `_AT_RISK`.
/// * `buf`   - Where the text goes, empty if the significance lacks it.
/// * `len`   - Where the bytes the text takes go, without its NUL, or
///             NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_SIGNIFICANCE`, or `XTCE_DYN_ERROR_NO_TEXT` for a
/// `which` that isn't a significance's.
#[ffi_export]
pub fn xtce_dyn_significance_text(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    which: xtce_dyn_text,
    buf: c_slice::Mut<'_, u8>,
    len: Option<&mut usize>,
) -> xtce_dyn_result {
    answer(
        significance_at(m, h, i)
            .and_then(|s| significance_text(s, which))
            .map(|t| tell_bytes(Told::new(buf, len), t.as_bytes())),
    )
}

/// Gives the numbers of a node of the condition of a significance's
/// context.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The meta-command.
/// * `i`   - The significance's place.
/// * `k`   - The node's place in pre-order: 0 for the root, below the
///           significance's `conditions`.
/// * `out` - Where its numbers go, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_SIGNIFICANCE`, or `XTCE_DYN_ERROR_NO_CONDITION`
/// past the last node or for a significance with no context;
/// `XTCE_DYN_STATUS_INTERNAL` with `XTCE_DYN_ERROR_UNKNOWN` for an
/// operator this interface doesn't know.
#[ffi_export]
pub fn xtce_dyn_significance_condition(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    k: usize,
    out: Option<&mut xtce_dyn_condition_info>,
) -> xtce_dyn_result {
    answer(
        significance_at(m, h, i)
            .and_then(|s| condition_at(s.context.as_ref(), k))
            .and_then(condition_info)
            .map(|c| give(out, c)),
    )
}

/// Writes one of the texts of a node of the condition of a
/// significance's context.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `h`     - The meta-command.
/// * `i`     - The significance's place.
/// * `k`     - The node's place in pre-order.
/// * `which` - Which text, as `xtce_dyn_verifier_condition_text` takes.
/// * `buf`   - Where the text goes, empty if the node lacks it.
/// * `len`   - Where the bytes the text takes go, without its NUL, or
///             NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_SIGNIFICANCE`, `XTCE_DYN_ERROR_NO_CONDITION`, or
/// `XTCE_DYN_ERROR_NO_TEXT` for a `which` that isn't a node's.
#[ffi_export]
pub fn xtce_dyn_significance_condition_text(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    k: usize,
    which: xtce_dyn_text,
    buf: c_slice::Mut<'_, u8>,
    len: Option<&mut usize>,
) -> xtce_dyn_result {
    answer(
        significance_at(m, h, i)
            .and_then(|s| condition_at(s.context.as_ref(), k))
            .and_then(|c| condition_text(c, which))
            .map(|t| tell_bytes(Told::new(buf, len), t.as_bytes())),
    )
}

/// Gives which of a meta-command's significances holds when no context's
/// does, as the Green Book reads inheritance: its own
/// DefaultSignificance, else its nearest base's (contradictory 74).
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The meta-command.
/// * `i`   - Where its place among `xtce_dyn_significance`'s goes, or
///           NULL; untouched when there is none.
/// * `has` - Where whether there is one goes, or NULL.
///
/// # Returns
///
/// Success, whether or not there is one; `XTCE_DYN_STATUS_ARGUMENT` with
/// `XTCE_DYN_ERROR_FOREIGN` for a handle that isn't the mission's.
#[ffi_export]
pub fn xtce_dyn_default_significance(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: Option<&mut usize>,
    has: Option<&mut bool>,
) -> xtce_dyn_result {
    let Some(n) = node(&m.m, h) else {
        return FOREIGN;
    };
    // Found by the Rust codec, then placed among all of them.
    let at = m.m.default_significance(n).and_then(|d| {
        m.m.significance(n).iter().position(|s| core::ptr::eq(s, d))
    });
    if let Some(p) = at {
        give(i, p);
    }
    give(has, at.is_some());
    OK
}
