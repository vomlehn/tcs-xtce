//! A meta-command's verifiers, significances, transmission constraints,
//! Interlock, parameters to set and alarm suspensions, as data, for C: the
//! `xtce_dyn_verifier`, `xtce_dyn_significance`, `xtce_dyn_constraint`,
//! `xtce_dyn_interlock`, `xtce_dyn_parameter_to_set` and
//! `xtce_dyn_alarm_suspension` functions, over [`Mission::verifiers`],
//! [`Mission::significance`], [`Mission::default_significance`],
//! [`Mission::default_significances`], [`Mission::constraints`],
//! [`Mission::interlock`], [`Mission::parameters_to_set`] and
//! [`Mission::alarm_suspensions`].
//!
//! Each one's numbers, and each node's of a condition or item's of a
//! derivation, go into a struct the caller gives; each of its texts is
//! written into the caller's buffer, as `snprintf` does, by the matching
//! `_text` function, which an `XTCE_DYN_TEXT_` code tells which to write.
//! A condition, a tree, is given flattened in pre-order: node 0 is the
//! root, and each node says how many children it has, which are the nodes
//! after it, each followed by its own, so that C can rebuild the tree.
//! Each call walks the condition from its root, and nothing allocates. A
//! derivation is given as its items, in postfix order.
//!
//! [`Mission::verifiers`]: tcsxtce_parse::dynxtce::Mission::verifiers
//! [`Mission::significance`]: tcsxtce_parse::dynxtce::Mission::significance
//! [`Mission::default_significance`]:
//!     tcsxtce_parse::dynxtce::Mission::default_significance
//! [`Mission::default_significances`]:
//!     tcsxtce_parse::dynxtce::Mission::default_significances
//! [`Mission::constraints`]: tcsxtce_parse::dynxtce::Mission::constraints
//! [`Mission::interlock`]: tcsxtce_parse::dynxtce::Mission::interlock
//! [`Mission::parameters_to_set`]:
//!     tcsxtce_parse::dynxtce::Mission::parameters_to_set
//! [`Mission::alarm_suspensions`]:
//!     tcsxtce_parse::dynxtce::Mission::alarm_suspensions

use safer_ffi::prelude::*;
use tcsxtce_parse::dynxtce::{
    AlarmSuspension, AlgorithmInput, Condition, Constraint, Duration,
    FailedWhen, Interlock, Mission, NodeId, Operand, ParamRef, ParameterToSet,
    Percent, Postfix, SetValue, Significance, Verifier, Window,
};

use super::{
    fail, node, place, tell_bytes, xtce_dyn_mission, xtce_dyn_node,
    xtce_dyn_result, Told, FOREIGN, OK, XTCE_DYN_ERROR_NO_ALGORITHM_INPUT,
    XTCE_DYN_ERROR_NO_CONDITION, XTCE_DYN_ERROR_NO_CONSTRAINT,
    XTCE_DYN_ERROR_NO_DURATION, XTCE_DYN_ERROR_NO_INTERLOCK,
    XTCE_DYN_ERROR_NO_PARAMETER_TO_SET, XTCE_DYN_ERROR_NO_POSTFIX,
    XTCE_DYN_ERROR_NO_RESTRICTION, XTCE_DYN_ERROR_NO_SIGNIFICANCE,
    XTCE_DYN_ERROR_NO_SUSPENSION, XTCE_DYN_ERROR_NO_TEXT,
    XTCE_DYN_ERROR_NO_VERIFIER, XTCE_DYN_ERROR_UNKNOWN,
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
/// CheckWindowAlgorithms: the algorithms that give when checking starts
/// and stops, their names and their inputs.
pub const XTCE_DYN_WINDOW_ALGORITHMS: xtce_dyn_window = 1;

/// Which end of a verifier's window: one of the `XTCE_DYN_CHECK_`
/// constants, in the schema's order of CheckWindowAlgorithms' elements,
/// which CheckWindow's attributes follow too.
pub type xtce_dyn_check = i32;

/// StartCheck, which gives when checking starts, or a CheckWindow's
/// timeToStartChecking.
pub const XTCE_DYN_CHECK_START: xtce_dyn_check = 0;
/// StopTime, which gives when it stops, or a CheckWindow's
/// timeToStopChecking.
pub const XTCE_DYN_CHECK_STOP: xtce_dyn_check = 1;

/// What an input of a custom algorithm is, as its InputSet gives it: one
/// of the `XTCE_DYN_ALGORITHM_INPUT_` constants, in the order the Rust
/// codec's `AlgorithmInput` gives them.
pub type xtce_dyn_algorithm_input_kind = i32;

/// An InputParameterInstanceRef: `parameter`, with the texts
/// `XTCE_DYN_TEXT_PARAMETER` and `_PATH`.
pub const XTCE_DYN_ALGORITHM_INPUT_PARAMETER: xtce_dyn_algorithm_input_kind = 0;
/// A Constant: its value, as written, is the text `XTCE_DYN_TEXT_VALUE`.
pub const XTCE_DYN_ALGORITHM_INPUT_CONSTANT: xtce_dyn_algorithm_input_kind = 1;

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
/// text `XTCE_DYN_TEXT_NAME`, and its `inputs` are given by the matching
/// `_condition_input` function.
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

/// A stage of a command's verification, as an Interlock's
/// `verificationToWaitFor`, a parameter to set's `setOnVerification` and
/// an alarm suspension's `verifierToTriggerOn` name it: one of the
/// `XTCE_DYN_VERIFICATION_` constants, in the schema's order of
/// VerifierEnumerationType's values. The `XTCE_DYN_STAGE_` codes, which
/// name a VerifierSet's elements, have no code for `release`.
pub type xtce_dyn_verification = i32;

/// `release`.
pub const XTCE_DYN_VERIFICATION_RELEASE: xtce_dyn_verification = 0;
/// `transferredToRange`.
pub const XTCE_DYN_VERIFICATION_TRANSFERRED_TO_RANGE: xtce_dyn_verification = 1;
/// `sentFromRange`.
pub const XTCE_DYN_VERIFICATION_SENT_FROM_RANGE: xtce_dyn_verification = 2;
/// `received`.
pub const XTCE_DYN_VERIFICATION_RECEIVED: xtce_dyn_verification = 3;
/// `accepted`.
pub const XTCE_DYN_VERIFICATION_ACCEPTED: xtce_dyn_verification = 4;
/// `queued`.
pub const XTCE_DYN_VERIFICATION_QUEUED: xtce_dyn_verification = 5;
/// `executing`.
pub const XTCE_DYN_VERIFICATION_EXECUTING: xtce_dyn_verification = 6;
/// `complete`.
pub const XTCE_DYN_VERIFICATION_COMPLETE: xtce_dyn_verification = 7;
/// `failed`.
pub const XTCE_DYN_VERIFICATION_FAILED: xtce_dyn_verification = 8;

/// The values of VerifierEnumerationType, each at its constant's place.
const VERIFICATIONS: [&str; 9] = [
    "release",
    "transferredToRange",
    "sentFromRange",
    "received",
    "accepted",
    "queued",
    "executing",
    "complete",
    "failed",
];

/// What gives a parameter to set its value: one of the `XTCE_DYN_SET_`
/// constants, in the order the Rust codec's `SetValue` gives them.
pub type xtce_dyn_set_kind = i32;

/// A NewValue, as written: the text `XTCE_DYN_TEXT_VALUE`.
pub const XTCE_DYN_SET_VALUE: xtce_dyn_set_kind = 0;
/// A Derivation: a postfix expression, whose items
/// `xtce_dyn_parameter_to_set_postfix` gives.
pub const XTCE_DYN_SET_DERIVATION: xtce_dyn_set_kind = 1;

/// When a parameter to set whose setOnVerification is `failed` is made,
/// as `--resolve-open set-on-failed` (undefined 154) and
/// `set-on-failed-unverified` (undefined 155) read it: one of the
/// `XTCE_DYN_FAILED_WHEN_` constants, in the order the Rust codec's
/// `FailedWhen` gives them; codes are only ever added after the last.
pub type xtce_dyn_failed_when = i32;

/// When the command's FailedVerifier passes
/// (`set-on-failed:failed-verifier`).
pub const XTCE_DYN_FAILED_WHEN_FAILED_VERIFIER: xtce_dyn_failed_when = 0;
/// Whenever the command's verification ends failed
/// (`set-on-failed:any-failure`). Reserved: that reading isn't built yet,
/// and no parameter to set has this code.
pub const XTCE_DYN_FAILED_WHEN_ANY_FAILURE: xtce_dyn_failed_when = 1;
/// Never, the command having no FailedVerifier
/// (`set-on-failed-unverified:never`).
pub const XTCE_DYN_FAILED_WHEN_NEVER: xtce_dyn_failed_when = 2;
/// At the command's release, and not again if it then fails, the command
/// having no FailedVerifier (`set-on-failed-unverified:assumed`).
pub const XTCE_DYN_FAILED_WHEN_AT_RELEASE: xtce_dyn_failed_when = 3;

/// The names of the Rust codec's `FailedWhen` values, each at its
/// constant's place.
const FAILED_WHENS: [&str; 4] =
    ["failed-verifier", "any-failure", "never", "at-release"];

/// What an item of a derivation is: one of the `XTCE_DYN_POSTFIX_`
/// constants, in the schema's order of ArgumentMathOperationType's
/// elements.
pub type xtce_dyn_postfix_kind = i32;

/// A ValueOperand, as written: the text `XTCE_DYN_TEXT_VALUE`.
pub const XTCE_DYN_POSTFIX_VALUE: xtce_dyn_postfix_kind = 0;
/// A ThisParameterOperand: the value of the parameter being set.
pub const XTCE_DYN_POSTFIX_THIS: xtce_dyn_postfix_kind = 1;
/// An Operator, as the schema names it: the text
/// `XTCE_DYN_TEXT_OPERATOR`.
pub const XTCE_DYN_POSTFIX_OPERATOR: xtce_dyn_postfix_kind = 2;
/// A ParameterInstanceRefOperand: `parameter`, with the texts
/// `XTCE_DYN_TEXT_PARAMETER` and `_PATH`.
pub const XTCE_DYN_POSTFIX_PARAMETER: xtce_dyn_postfix_kind = 3;
/// An ArgumentInstanceRefOperand: the text `XTCE_DYN_TEXT_ARGUMENT`.
pub const XTCE_DYN_POSTFIX_ARGUMENT: xtce_dyn_postfix_kind = 4;

/// Which text of a verifier, a significance, a condition's node, a
/// transmission constraint, an Interlock, a parameter to set, an item of
/// its derivation, an alarm suspension, a Unit, a SpaceSystem, an
/// AncillaryData or an algorithm to write: one of the
/// `XTCE_DYN_TEXT_` constants, a verifier's first, then a significance's,
/// then a node's, each in the order of its fields, then those the others
/// add, in the same way; codes are only ever added after the last. A
/// text the object may lack, such as a verifier's name, is empty when it
/// lacks it.
pub type xtce_dyn_text = i32;

/// A verifier's name; a container's or algorithm's node's name; an
/// algorithm's input's name; a container's Checksum's name.
pub const XTCE_DYN_TEXT_NAME: xtce_dyn_text = 0;
/// The qualified name of the meta-command that gives a verifier, a
/// significance, a transmission constraint, an Interlock, a parameter to
/// set, an alarm suspension or an included container's argument
/// assignment.
pub const XTCE_DYN_TEXT_BY: xtce_dyn_text = 1;
/// When a verifier's checking starts: a CheckWindow's
/// `timeToStartChecking`, as written (an xs:duration), or the name of
/// its start's algorithm.
pub const XTCE_DYN_TEXT_START: xtce_dyn_text = 2;
/// When a verifier's checking stops: a CheckWindow's
/// `timeToStopChecking`, or the name of its stop's algorithm.
pub const XTCE_DYN_TEXT_STOP: xtce_dyn_text = 3;
/// The qualified name of the parameter of a complete or failed
/// verifier's ReturnParmRef.
pub const XTCE_DYN_TEXT_RETURNS_PARAMETER: xtce_dyn_text = 4;
/// The members and indexes after that parameter's name, as `.Member[2]`.
pub const XTCE_DYN_TEXT_RETURNS_PATH: xtce_dyn_text = 5;
/// The qualified name of the parameter an execution verifier's
/// PercentComplete reads.
pub const XTCE_DYN_TEXT_PERCENT_PARAMETER: xtce_dyn_text = 6;
/// The members and indexes after that parameter's name.
pub const XTCE_DYN_TEXT_PERCENT_PATH: xtce_dyn_text = 7;
/// A significance's reasonForWarning; empty when not given, which its
/// `xtce_dyn_significance_info`'s `has_reason` tells from one given empty.
pub const XTCE_DYN_TEXT_REASON: xtce_dyn_text = 8;
/// The qualified name of the SpaceSystem a significance puts at risk.
pub const XTCE_DYN_TEXT_AT_RISK: xtce_dyn_text = 9;
/// The qualified name of the parameter a comparison compares, or whose
/// change a change's node checks.
pub const XTCE_DYN_TEXT_LEFT_PARAMETER: xtce_dyn_text = 10;
/// The members and indexes after that parameter's name.
pub const XTCE_DYN_TEXT_LEFT_PATH: xtce_dyn_text = 11;
/// The value a comparison compares it with, as written; a parameter to
/// set's NewValue, a derivation's ValueOperand, an algorithm's Constant
/// input's value, or an included container's argument assignment's
/// argumentValue.
pub const XTCE_DYN_TEXT_VALUE: xtce_dyn_text = 12;
/// The qualified name of the parameter a comparison compares it with.
pub const XTCE_DYN_TEXT_RIGHT_PARAMETER: xtce_dyn_text = 13;
/// The members and indexes after that parameter's name.
pub const XTCE_DYN_TEXT_RIGHT_PATH: xtce_dyn_text = 14;
/// A transmission constraint's timeOut, as written (an xs:duration).
pub const XTCE_DYN_TEXT_TIME_OUT: xtce_dyn_text = 15;
/// The qualified name of the SpaceSystem whose next command an Interlock
/// holds back.
pub const XTCE_DYN_TEXT_SCOPE: xtce_dyn_text = 16;
/// The qualified name of the parameter a parameter to set sets, an item
/// of its derivation reads, an alarm suspension suspends the alarms of,
/// or an algorithm's input reads.
pub const XTCE_DYN_TEXT_PARAMETER: xtce_dyn_text = 17;
/// The members and indexes after that parameter's name.
pub const XTCE_DYN_TEXT_PATH: xtce_dyn_text = 18;
/// An operator of a derivation, as the schema names it, such as `+`.
pub const XTCE_DYN_TEXT_OPERATOR: xtce_dyn_text = 19;
/// The name of the argument an item of a derivation reads, or that an
/// included container's argument assignment assigns, through the
/// includes.
pub const XTCE_DYN_TEXT_ARGUMENT: xtce_dyn_text = 20;
/// An alarm suspension's suspenseTime, as written (an xs:duration).
pub const XTCE_DYN_TEXT_TIME: xtce_dyn_text = 21;
/// A Unit's text content, as written, such as `m`
/// (`xtce_dyn_unit_text`).
pub const XTCE_DYN_TEXT_UNIT: xtce_dyn_text = 22;
/// A Unit's `factor`, as written, or `1`, the schema's default, when not
/// given.
pub const XTCE_DYN_TEXT_FACTOR: xtce_dyn_text = 23;
/// A Unit's `description`; empty when not given, which its
/// `xtce_dyn_unit_info`'s `has_description` tells from one given empty.
pub const XTCE_DYN_TEXT_DESCRIPTION: xtce_dyn_text = 24;
/// A SpaceSystem's Header's classification, `NotClassified`, the
/// schema's default, where the Header leaves it out; empty where the
/// SpaceSystem has no Header, which its `xtce_dyn_space_system_info`'s
/// `has_classification` tells (`xtce_dyn_space_system_text`).
pub const XTCE_DYN_TEXT_CLASSIFICATION: xtce_dyn_text = 25;
/// A SpaceSystem's assetType, as written, or `unknown`, the schema's
/// default.
pub const XTCE_DYN_TEXT_ASSET_TYPE: xtce_dyn_text = 26;
/// An AncillaryData's name (`xtce_dyn_ancillary_text`).
pub const XTCE_DYN_TEXT_ANCILLARY_NAME: xtce_dyn_text = 27;
/// An AncillaryData's text content, as written.
pub const XTCE_DYN_TEXT_ANCILLARY_VALUE: xtce_dyn_text = 28;
/// An AncillaryData's mimeType, as written, or `text/plain`, the
/// schemas' default.
pub const XTCE_DYN_TEXT_MIME_TYPE: xtce_dyn_text = 29;
/// An AncillaryData's href; empty when not given, which its
/// `xtce_dyn_ancillary_info`'s `has_href` tells from one given empty.
pub const XTCE_DYN_TEXT_HREF: xtce_dyn_text = 30;
/// An algorithm's AlgorithmText's language, as written, or `pseudo`, the
/// schemas' default; empty where it has no AlgorithmText
/// (`xtce_dyn_algorithm_text`).
pub const XTCE_DYN_TEXT_LANGUAGE: xtce_dyn_text = 31;
/// An algorithm's AlgorithmText's text content, as written; empty where
/// it has no AlgorithmText.
pub const XTCE_DYN_TEXT_ALGORITHM_TEXT: xtce_dyn_text = 32;

/// The numbers of a reference to a parameter that a condition, a
/// ReturnParmRef, a PercentComplete or a derivation reads, or that a
/// parameter to set or an alarm suspension names; its name and path are
/// texts.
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
    /// Whether a CheckWindow gives when checking starts: its
    /// timeToStartChecking, or `PT0S` where it has none under
    /// `--resolve-open check-window-start:window-origin`.
    pub has_start: bool,
    /// What a CheckWindow's times count from: an `XTCE_DYN_RELATIVE_`
    /// code, `XTCE_DYN_RELATIVE_NONE` for algorithms.
    pub relative_to: xtce_dyn_relative,
    /// The number of its argument restrictions: 0 when it applies for
    /// every value.
    pub arguments: usize,
    /// Whether a complete or failed verifier gives a ReturnParmRef.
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
    /// The number of inputs of CheckWindowAlgorithms' StartCheck, given
    /// by `xtce_dyn_verifier_window_input`; 0 for a CheckWindow.
    pub start_inputs: usize,
    /// The number of inputs of its StopTime; 0 for a CheckWindow.
    pub stop_inputs: usize,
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
    /// Whether its reasonForWarning is given: the text
    /// `XTCE_DYN_TEXT_REASON` gives is empty both when it is given empty
    /// and when it isn't given, and this tells the two apart.
    pub has_reason: bool,
    /// The number of nodes of its context's condition; 0 for a default.
    pub conditions: usize,
    /// Whether the commanding system must have it confirmed before it
    /// sends the command, as `--resolve-open significance-confirm`
    /// reads it: true under `confirm-required`, false under
    /// `confirm-optional`.
    pub confirm_required: bool,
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
    /// The number of inputs an algorithm's node gives its algorithm,
    /// given by the matching `_condition_input` function; 0 for the
    /// others.
    pub inputs: usize,
}

/// One input of a custom algorithm, as its InputSet gives it: its
/// numbers. Its texts are written by the matching `_input_text` function:
/// `XTCE_DYN_TEXT_NAME`, its name (its inputName, else the parameter's
/// name, or a Constant's constantName); `XTCE_DYN_TEXT_PARAMETER` and
/// `_PATH`, the parameter it reads; `XTCE_DYN_TEXT_VALUE`, a Constant's
/// value.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct xtce_dyn_algorithm_input_info {
    /// What it is: an `XTCE_DYN_ALGORITHM_INPUT_` code.
    pub kind: xtce_dyn_algorithm_input_kind,
    /// The numbers of the parameter it reads; zero for a Constant.
    pub parameter: xtce_dyn_param_ref,
}

/// One transmission constraint of a meta-command: its numbers. Its texts
/// are written by `xtce_dyn_constraint_text`, its argument restrictions
/// by `xtce_dyn_constraint_argument`, and the nodes of its condition by
/// `xtce_dyn_constraint_condition`.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct xtce_dyn_constraint_info {
    /// The number of nodes of its condition, 1 or more.
    pub conditions: usize,
    /// The number of its argument restrictions: 0 when it applies
    /// whatever the arguments.
    pub arguments: usize,
    /// Whether it gives a timeOut, the text `XTCE_DYN_TEXT_TIME_OUT`.
    pub has_time_out: bool,
    /// Whether it may be suspended.
    pub suspendable: bool,
    /// Whether the command is held until the condition is true
    /// (`--resolve-open constraint-sense:send-when-true`), rather than
    /// while it is true (`constraint-sense:block-when-true`).
    pub send_when_true: bool,
}

/// A meta-command's Interlock: its numbers. Its texts are written by
/// `xtce_dyn_interlock_text`.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct xtce_dyn_interlock_info {
    /// Its verificationToWaitFor: an `XTCE_DYN_VERIFICATION_` code,
    /// `XTCE_DYN_VERIFICATION_COMPLETE` when not given.
    pub wait_for: xtce_dyn_verification,
    /// Whether it gives a verificationProgressPercentage.
    pub has_percent: bool,
    /// That percentage; 0 when not given.
    pub percent: f64,
    /// Whether it may be suspended.
    pub suspendable: bool,
}

/// One parameter to set of a meta-command: its numbers. Its texts are
/// written by `xtce_dyn_parameter_to_set_text`, and the items of its
/// derivation by `xtce_dyn_parameter_to_set_postfix`.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct xtce_dyn_parameter_to_set_info {
    /// The numbers of the parameter it sets.
    pub parameter: xtce_dyn_param_ref,
    /// What gives the value: an `XTCE_DYN_SET_` code.
    pub value: xtce_dyn_set_kind,
    /// The number of items of its derivation, in postfix order; 0 for a
    /// NewValue.
    pub postfix: usize,
    /// Its setOnVerification: an `XTCE_DYN_VERIFICATION_` code,
    /// `XTCE_DYN_VERIFICATION_COMPLETE` when not given.
    pub set_on: xtce_dyn_verification,
    /// Whether `failed_when` applies: true only for a setOnVerification
    /// of `XTCE_DYN_VERIFICATION_FAILED`.
    pub has_failed_when: bool,
    /// When it is made, for a setOnVerification of `failed`: an
    /// `XTCE_DYN_FAILED_WHEN_` code; 0 when `has_failed_when` is false.
    pub failed_when: xtce_dyn_failed_when,
    /// Whether the program is to check the parameter's alarm when it
    /// sets the value, as `--resolve-open command-alarm-check:on-set`
    /// reads XTCE (undefined 153).
    pub check_alarm: bool,
}

/// One item of a parameter to set's derivation: its numbers. Its texts
/// are written by `xtce_dyn_parameter_to_set_postfix_text`.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct xtce_dyn_postfix_info {
    /// What it is: an `XTCE_DYN_POSTFIX_` code.
    pub kind: xtce_dyn_postfix_kind,
    /// The numbers of the parameter a ParameterInstanceRefOperand reads;
    /// zero for the others.
    pub parameter: xtce_dyn_param_ref,
}

/// One alarm suspension of a meta-command: its numbers. Its texts are
/// written by `xtce_dyn_alarm_suspension_text`.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct xtce_dyn_suspension_info {
    /// The numbers of the parameter whose alarms it suspends.
    pub parameter: xtce_dyn_param_ref,
    /// Its verifierToTriggerOn: an `XTCE_DYN_VERIFICATION_` code,
    /// `XTCE_DYN_VERIFICATION_RELEASE` when not given.
    pub trigger_on: xtce_dyn_verification,
}

/// A length of time an XTCE document gives as an xs:duration: a
/// CheckWindow's times, a transmission constraint's timeOut or an alarm
/// suspension's suspenseTime, read into its parts exactly. Its text, as
/// written, is the owner's text: `XTCE_DYN_TEXT_START`, `_STOP`,
/// `_TIME_OUT` or `_TIME`.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct xtce_dyn_duration {
    /// Whether it is negative: written with a leading `-`.
    pub negative: bool,
    /// Its years, 0 when not given.
    pub years: u64,
    /// Its months, 0 when not given.
    pub months: u64,
    /// Its days, 0 when not given.
    pub days: u64,
    /// Its hours, 0 when not given.
    pub hours: u64,
    /// Its minutes, 0 when not given.
    pub minutes: u64,
    /// Its whole seconds, 0 when not given.
    pub seconds: u64,
    /// The fraction of its seconds, in nanoseconds, below 1,000,000,000.
    pub nanoseconds: u32,
    /// Whether its length is fixed: it has no years, months or days,
    /// whose length XTCE leaves to the system (incomplete 4).
    pub fixed: bool,
    /// Its length's whole seconds, where `fixed`; 0 otherwise. Negative
    /// for a negative duration.
    pub fixed_seconds: i64,
    /// Its length's nanoseconds past those, where `fixed`, with the sign
    /// of `fixed_seconds`, as protobuf's Duration has them; 0 otherwise.
    pub fixed_nanoseconds: i32,
}

/// Gives a duration's numbers.
///
/// # Arguments
///
/// * `d` - The duration.
///
/// # Returns
///
/// Its numbers.
fn c_duration(d: &Duration) -> xtce_dyn_duration {
    let fixed = d.fixed_nanoseconds();
    let ns = fixed.unwrap_or(0);
    xtce_dyn_duration {
        negative: d.negative,
        years: d.years,
        months: d.months,
        days: d.days,
        hours: d.hours,
        minutes: d.minutes,
        seconds: d.seconds,
        nanoseconds: d.nanoseconds,
        fixed: fixed.is_some(),
        // Reading the duration kept it below 2^63 seconds.
        fixed_seconds: i64::try_from(ns / 1_000_000_000)
            .expect("below 2^63 seconds"),
        fixed_nanoseconds: i32::try_from(ns % 1_000_000_000)
            .expect("below a second"),
    }
}

/// A duration that what was asked about doesn't have.
const NO_DURATION: xtce_dyn_result =
    fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NO_DURATION);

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
pub(super) fn answer(r: Result<(), xtce_dyn_result>) -> xtce_dyn_result {
    r.err().unwrap_or(OK)
}

/// Gives a value where a caller asked for it.
///
/// # Arguments
///
/// * `out` - Where it goes, or `None` for C's NULL.
/// * `v`   - The value.
pub(super) fn give<T>(out: Option<&mut T>, v: T) {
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

/// Finds one of the items a meta-command gives as data, such as its
/// verifiers.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `h`       - The meta-command.
/// * `i`       - The item's place.
/// * `list`    - The Rust codec's accessor of the items.
/// * `missing` - The error code past the last item.
///
/// # Returns
///
/// The item.
///
/// # Errors
///
/// `FOREIGN` for a handle that isn't the mission's; `missing`, with
/// `XTCE_DYN_STATUS_ARGUMENT`, past the last item.
fn item_at<'a, T>(
    m: &'a xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    list: fn(&'a Mission, NodeId) -> &'a [T],
    missing: i32,
) -> Result<&'a T, xtce_dyn_result> {
    let n = node(&m.m, h).ok_or(FOREIGN)?;
    list(&m.m, n)
        .get(i)
        .ok_or(fail(XTCE_DYN_STATUS_ARGUMENT, missing))
}

/// Gives how many items a meta-command gives as data, such as its
/// verifiers.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `h`    - The meta-command.
/// * `list` - The Rust codec's accessor of the items.
///
/// # Returns
///
/// The count; 0 for a handle that isn't the mission's.
fn count<'a, T>(
    m: &'a xtce_dyn_mission,
    h: xtce_dyn_node,
    list: fn(&'a Mission, NodeId) -> &'a [T],
) -> usize {
    node(&m.m, h).map_or(0, |n| list(&m.m, n).len())
}

/// Writes a text found where a caller asked for it.
///
/// # Arguments
///
/// * `r`   - The text, or why it wasn't found.
/// * `buf` - Where the text goes.
/// * `len` - Where the bytes the text takes go, without its NUL, or
///           `None` for C's NULL.
///
/// # Returns
///
/// Success, or why the text wasn't found.
pub(super) fn write_text(
    r: Result<&str, xtce_dyn_result>,
    buf: c_slice::Mut<'_, u8>,
    len: Option<&mut usize>,
) -> xtce_dyn_result {
    answer(r.map(|t| tell_bytes(Told::new(buf, len), t.as_bytes())))
}

/// Writes one of a list of (argument, value) pairs where a caller asked
/// for it: a verifier's or a transmission constraint's argument
/// restrictions, or the argument values a block's step gives.
///
/// # Arguments
///
/// * `args`      - The pairs, or why they weren't found.
/// * `j`         - The pair's place.
/// * `missing`   - The error code past the last pair.
/// * `name`      - Where the argument's name goes.
/// * `name_len`  - Where the bytes the name takes go, or `None`.
/// * `value`     - Where the value goes.
/// * `value_len` - Where the bytes the value takes go, or `None`.
///
/// # Returns
///
/// Success; why they weren't found; or `missing`, with
/// `XTCE_DYN_STATUS_ARGUMENT`, past the last pair.
pub(super) fn write_assignment(
    args: Result<&[(String, String)], xtce_dyn_result>,
    j: usize,
    missing: i32,
    name: c_slice::Mut<'_, u8>,
    name_len: Option<&mut usize>,
    value: c_slice::Mut<'_, u8>,
    value_len: Option<&mut usize>,
) -> xtce_dyn_result {
    let found = args
        .and_then(|a| a.get(j).ok_or(fail(XTCE_DYN_STATUS_ARGUMENT, missing)));
    answer(found.map(|(n, v)| {
        tell_bytes(Told::new(name, name_len), n.as_bytes());
        tell_bytes(Told::new(value, value_len), v.as_bytes());
    }))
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
    item_at(m, h, i, Mission::verifiers, XTCE_DYN_ERROR_NO_VERIFIER)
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
    item_at(
        m,
        h,
        i,
        Mission::significance,
        XTCE_DYN_ERROR_NO_SIGNIFICANCE,
    )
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
    let (start_inputs, stop_inputs) = match &v.window {
        Window::Algorithms {
            start_inputs,
            stop_inputs,
            ..
        } => (start_inputs.len(), stop_inputs.len()),
        Window::Times { .. } => (0, 0),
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
        start_inputs,
        stop_inputs,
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
        Window::Times { start, stop, .. } => (
            start.as_ref().map_or("", |d| d.text.as_str()),
            stop.text.as_str(),
        ),
        Window::Algorithms { start, stop, .. } => {
            (start.as_str(), stop.as_str())
        }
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
        XTCE_DYN_TEXT_REASON => s.reason.as_deref().unwrap_or(""),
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
        inputs: condition_inputs(c).len(),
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
        Condition::Algorithm { .. } => out.kind = XTCE_DYN_CONDITION_ALGORITHM,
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
        Condition::Container(n) | Condition::Algorithm { name: n, .. } => {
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

/// Gives the inputs a node of a condition gives its algorithm.
///
/// # Arguments
///
/// * `c` - The node.
///
/// # Returns
///
/// The inputs, in order; none for a node that isn't an algorithm.
fn condition_inputs(c: &Condition) -> &[AlgorithmInput] {
    match c {
        Condition::Algorithm { inputs, .. } => inputs,
        _ => &[],
    }
}

/// Gives the inputs of one of a verifier's CheckWindowAlgorithms.
///
/// # Arguments
///
/// * `v`     - The verifier.
/// * `check` - Which algorithm: an `XTCE_DYN_CHECK_` code.
///
/// # Returns
///
/// The inputs, in order.
///
/// # Errors
///
/// `XTCE_DYN_ERROR_NO_ALGORITHM_INPUT` for a window of times or a
/// `check` that isn't known.
fn window_inputs(
    v: &Verifier,
    check: xtce_dyn_check,
) -> Result<&[AlgorithmInput], xtce_dyn_result> {
    match (&v.window, check) {
        (Window::Algorithms { start_inputs, .. }, XTCE_DYN_CHECK_START) => {
            Ok(start_inputs)
        }
        (Window::Algorithms { stop_inputs, .. }, XTCE_DYN_CHECK_STOP) => {
            Ok(stop_inputs)
        }
        _ => Err(NO_INPUT),
    }
}

/// An input of a custom algorithm that isn't there.
const NO_INPUT: xtce_dyn_result =
    fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NO_ALGORITHM_INPUT);

/// Gives the numbers of one of an algorithm's inputs where a caller asked
/// for them.
///
/// # Arguments
///
/// * `inputs` - The inputs, or why they weren't found.
/// * `j`      - The input's place.
/// * `out`    - Where its numbers go, or `None` for C's NULL.
///
/// # Returns
///
/// Success; why they weren't found; or `NO_INPUT` past the last input.
fn give_input(
    inputs: Result<&[AlgorithmInput], xtce_dyn_result>,
    j: usize,
    out: Option<&mut xtce_dyn_algorithm_input_info>,
) -> xtce_dyn_result {
    let found = inputs.and_then(|a| a.get(j).ok_or(NO_INPUT));
    answer(found.map(|a| {
        give(
            out,
            match a {
                AlgorithmInput::Parameter { parameter, .. } => {
                    xtce_dyn_algorithm_input_info {
                        kind: XTCE_DYN_ALGORITHM_INPUT_PARAMETER,
                        parameter: c_param(parameter),
                    }
                }
                AlgorithmInput::Constant { .. } => {
                    xtce_dyn_algorithm_input_info {
                        kind: XTCE_DYN_ALGORITHM_INPUT_CONSTANT,
                        parameter: NO_PARAM,
                    }
                }
            },
        )
    }))
}

/// Writes one of the texts of one of an algorithm's inputs where a
/// caller asked for it.
///
/// # Arguments
///
/// * `inputs` - The inputs, or why they weren't found.
/// * `j`      - The input's place.
/// * `which`  - Which text: `XTCE_DYN_TEXT_NAME`, `_PARAMETER`, `_PATH` or
///              `_VALUE`.
/// * `buf`    - Where the text goes, empty if the input lacks it.
/// * `len`    - Where the bytes the text takes go, or `None`.
///
/// # Returns
///
/// Success; why they weren't found; `NO_INPUT` past the last input; or
/// `NO_TEXT` for a `which` that isn't an input's.
fn write_input_text(
    inputs: Result<&[AlgorithmInput], xtce_dyn_result>,
    j: usize,
    which: xtce_dyn_text,
    buf: c_slice::Mut<'_, u8>,
    len: Option<&mut usize>,
) -> xtce_dyn_result {
    let text = inputs.and_then(|a| a.get(j).ok_or(NO_INPUT)).and_then(|a| {
        let (name, p, value) = match a {
            AlgorithmInput::Parameter { name, parameter } => {
                (name, Some(parameter), "")
            }
            AlgorithmInput::Constant { name, value } => {
                (name, None, value.as_str())
            }
        };
        Ok(match which {
            XTCE_DYN_TEXT_NAME => name.as_str(),
            XTCE_DYN_TEXT_PARAMETER => param_text(p, false),
            XTCE_DYN_TEXT_PATH => param_text(p, true),
            XTCE_DYN_TEXT_VALUE => value,
            _ => return Err(NO_TEXT),
        })
    });
    write_text(text, buf, len)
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
    count(m, h, Mission::verifiers)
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
    write_text(
        verifier_at(m, h, i).and_then(|v| verifier_text(v, which)),
        buf,
        len,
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
    let args = verifier_at(m, h, i).map(|v| v.arguments.as_slice());
    write_assignment(
        args,
        j,
        XTCE_DYN_ERROR_NO_RESTRICTION,
        name,
        name_len,
        value,
        value_len,
    )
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
    write_text(
        verifier_at(m, h, i)
            .and_then(|v| condition_at(Some(&v.condition), k))
            .and_then(|c| condition_text(c, which)),
        buf,
        len,
    )
}

/// Gives the numbers of one of the inputs of an algorithm's node of a
/// verifier's condition.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The meta-command.
/// * `i`   - The verifier's place.
/// * `k`   - The node's place in pre-order.
/// * `j`   - The input's place, below the node's `inputs`.
/// * `out` - Where its numbers go, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_VERIFIER`, `XTCE_DYN_ERROR_NO_CONDITION`, or
/// `XTCE_DYN_ERROR_NO_ALGORITHM_INPUT` past the node's last input.
#[ffi_export]
pub fn xtce_dyn_verifier_condition_input(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    k: usize,
    j: usize,
    out: Option<&mut xtce_dyn_algorithm_input_info>,
) -> xtce_dyn_result {
    give_input(
        verifier_at(m, h, i)
            .and_then(|v| condition_at(Some(&v.condition), k))
            .map(condition_inputs),
        j,
        out,
    )
}

/// Writes one of the texts of one of the inputs of an algorithm's node
/// of a verifier's condition.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `h`     - The meta-command.
/// * `i`     - The verifier's place.
/// * `k`     - The node's place in pre-order.
/// * `j`     - The input's place.
/// * `which` - Which text: `XTCE_DYN_TEXT_NAME`, `_PARAMETER`, `_PATH` or
///             `_VALUE`.
/// * `buf`   - Where the text goes, empty if the input lacks it.
/// * `len`   - Where the bytes the text takes go, without its NUL, or
///             NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_VERIFIER`, `XTCE_DYN_ERROR_NO_CONDITION`,
/// `XTCE_DYN_ERROR_NO_ALGORITHM_INPUT`, or `XTCE_DYN_ERROR_NO_TEXT` for a
/// `which` that isn't an input's.
#[ffi_export]
pub fn xtce_dyn_verifier_condition_input_text(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    k: usize,
    j: usize,
    which: xtce_dyn_text,
    buf: c_slice::Mut<'_, u8>,
    len: Option<&mut usize>,
) -> xtce_dyn_result {
    write_input_text(
        verifier_at(m, h, i)
            .and_then(|v| condition_at(Some(&v.condition), k))
            .map(condition_inputs),
        j,
        which,
        buf,
        len,
    )
}

/// Gives the numbers of one of the inputs of one of a verifier's
/// CheckWindowAlgorithms.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `h`     - The meta-command.
/// * `i`     - The verifier's place.
/// * `check` - Which algorithm: an `XTCE_DYN_CHECK_` code.
/// * `j`     - The input's place, below the verifier's `start_inputs` or
///             `stop_inputs`.
/// * `out`   - Where its numbers go, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_VERIFIER`, or `XTCE_DYN_ERROR_NO_ALGORITHM_INPUT`
/// past the last input, for a CheckWindow, or for a `check` that isn't
/// known.
#[ffi_export]
pub fn xtce_dyn_verifier_window_input(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    check: xtce_dyn_check,
    j: usize,
    out: Option<&mut xtce_dyn_algorithm_input_info>,
) -> xtce_dyn_result {
    give_input(
        verifier_at(m, h, i).and_then(|v| window_inputs(v, check)),
        j,
        out,
    )
}

/// Writes one of the texts of one of the inputs of one of a verifier's
/// CheckWindowAlgorithms.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `h`     - The meta-command.
/// * `i`     - The verifier's place.
/// * `check` - Which algorithm: an `XTCE_DYN_CHECK_` code.
/// * `j`     - The input's place.
/// * `which` - Which text: `XTCE_DYN_TEXT_NAME`, `_PARAMETER`, `_PATH` or
///             `_VALUE`.
/// * `buf`   - Where the text goes, empty if the input lacks it.
/// * `len`   - Where the bytes the text takes go, without its NUL, or
///             NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_VERIFIER`, `XTCE_DYN_ERROR_NO_ALGORITHM_INPUT`, or
/// `XTCE_DYN_ERROR_NO_TEXT` for a `which` that isn't an input's.
#[ffi_export]
pub fn xtce_dyn_verifier_window_input_text(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    check: xtce_dyn_check,
    j: usize,
    which: xtce_dyn_text,
    buf: c_slice::Mut<'_, u8>,
    len: Option<&mut usize>,
) -> xtce_dyn_result {
    write_input_text(
        verifier_at(m, h, i).and_then(|v| window_inputs(v, check)),
        j,
        which,
        buf,
        len,
    )
}

/// Gives how many significances a meta-command has in force, as the
/// Element Description's Table 4-20 gives them: its DefaultSignificance,
/// else its nearest base's, then each ContextSignificance, its own and
/// then each base's in turn.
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
    count(m, h, Mission::significance)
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
                    has_reason: s.reason.is_some(),
                    conditions: s.context.as_ref().map_or(0, nodes),
                    confirm_required: s.confirm_required,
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
    write_text(
        significance_at(m, h, i).and_then(|s| significance_text(s, which)),
        buf,
        len,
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
    write_text(
        significance_at(m, h, i)
            .and_then(|s| condition_at(s.context.as_ref(), k))
            .and_then(|c| condition_text(c, which)),
        buf,
        len,
    )
}

/// Gives the numbers of one of the inputs of an algorithm's node of a
/// significance's condition's context.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The meta-command.
/// * `i`   - The significance's place.
/// * `k`   - The node's place in pre-order.
/// * `j`   - The input's place, below the node's `inputs`.
/// * `out` - Where its numbers go, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_SIGNIFICANCE`, `XTCE_DYN_ERROR_NO_CONDITION`, or
/// `XTCE_DYN_ERROR_NO_ALGORITHM_INPUT` past the node's last input.
#[ffi_export]
pub fn xtce_dyn_significance_condition_input(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    k: usize,
    j: usize,
    out: Option<&mut xtce_dyn_algorithm_input_info>,
) -> xtce_dyn_result {
    give_input(
        significance_at(m, h, i)
            .and_then(|v| condition_at(v.context.as_ref(), k))
            .map(condition_inputs),
        j,
        out,
    )
}

/// Writes one of the texts of one of the inputs of an algorithm's node
/// of a significance's condition's context.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `h`     - The meta-command.
/// * `i`     - The significance's place.
/// * `k`     - The node's place in pre-order.
/// * `j`     - The input's place.
/// * `which` - Which text: `XTCE_DYN_TEXT_NAME`, `_PARAMETER`, `_PATH` or
///             `_VALUE`.
/// * `buf`   - Where the text goes, empty if the input lacks it.
/// * `len`   - Where the bytes the text takes go, without its NUL, or
///             NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_SIGNIFICANCE`, `XTCE_DYN_ERROR_NO_CONDITION`,
/// `XTCE_DYN_ERROR_NO_ALGORITHM_INPUT`, or `XTCE_DYN_ERROR_NO_TEXT` for a
/// `which` that isn't an input's.
#[ffi_export]
pub fn xtce_dyn_significance_condition_input_text(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    k: usize,
    j: usize,
    which: xtce_dyn_text,
    buf: c_slice::Mut<'_, u8>,
    len: Option<&mut usize>,
) -> xtce_dyn_result {
    write_input_text(
        significance_at(m, h, i)
            .and_then(|v| condition_at(v.context.as_ref(), k))
            .map(condition_inputs),
        j,
        which,
        buf,
        len,
    )
}

/// Gives which of a meta-command's significances holds when no context's
/// does, as the Green Book reads inheritance: its own
/// DefaultSignificance, else its nearest base's (incomplete 27).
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

/// Gives how many significances a meta-command has when no context's
/// holds: 0 or 1, the one `xtce_dyn_default_significance` gives, its own
/// DefaultSignificance, else its nearest base's, as the Element
/// Description's Table 4-20 settles inheritance (incomplete 27). It
/// stays for programs written when `--resolve-open
/// significance-inheritance:additive` could give more than one.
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
pub fn xtce_dyn_default_significance_count(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
) -> usize {
    node(&m.m, h).map_or(0, |n| m.m.default_significances(n).count())
}

/// Gives one of the significances a meta-command has when no context's
/// holds, as `xtce_dyn_default_significance_count` counts them, by its
/// place among `xtce_dyn_significance`'s.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The meta-command.
/// * `k` - Which of them, from 0.
/// * `i` - Where its place among `xtce_dyn_significance`'s goes, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN` for a
/// handle that isn't the mission's, or with
/// `XTCE_DYN_ERROR_NO_SIGNIFICANCE` past the last of them.
#[ffi_export]
pub fn xtce_dyn_default_significance_at(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    k: usize,
    i: Option<&mut usize>,
) -> xtce_dyn_result {
    let Some(n) = node(&m.m, h) else {
        return FOREIGN;
    };
    // Found by the Rust codec, then placed among all of them.
    let all = m.m.significance(n);
    let at =
        m.m.default_significances(n)
            .nth(k)
            .and_then(|d| all.iter().position(|s| core::ptr::eq(s, d)));
    let Some(p) = at else {
        return fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NO_SIGNIFICANCE);
    };
    give(i, p);
    OK
}

/// Gives the code of a stage of verification.
///
/// # Arguments
///
/// * `name` - The stage, as VerifierEnumerationType names it.
///
/// # Returns
///
/// Its `XTCE_DYN_VERIFICATION_` code.
///
/// # Errors
///
/// `UNKNOWN` for a stage this interface doesn't know.
fn verification(name: &str) -> Result<xtce_dyn_verification, xtce_dyn_result> {
    code(&VERIFICATIONS, name, XTCE_DYN_VERIFICATION_RELEASE)
}

/// Gives the code of when a parameter to set at `failed` is made.
///
/// # Arguments
///
/// * `w` - When, as the Rust codec gives it.
///
/// # Returns
///
/// Its `XTCE_DYN_FAILED_WHEN_` code.
///
/// # Errors
///
/// `UNKNOWN` for a value this interface doesn't know.
fn failed_when(w: FailedWhen) -> Result<xtce_dyn_failed_when, xtce_dyn_result> {
    code(
        &FAILED_WHENS,
        w.as_str(),
        XTCE_DYN_FAILED_WHEN_FAILED_VERIFIER,
    )
}

/// Finds one of a meta-command's transmission constraints.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The meta-command.
/// * `i` - The constraint's place.
///
/// # Returns
///
/// The constraint.
///
/// # Errors
///
/// `FOREIGN` for a handle that isn't the mission's;
/// `XTCE_DYN_ERROR_NO_CONSTRAINT` past the last constraint.
fn constraint_at(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
) -> Result<&Constraint, xtce_dyn_result> {
    item_at(m, h, i, Mission::constraints, XTCE_DYN_ERROR_NO_CONSTRAINT)
}

/// Finds a meta-command's Interlock.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The meta-command.
///
/// # Returns
///
/// The Interlock, or `None` if it has none.
///
/// # Errors
///
/// `FOREIGN` for a handle that isn't the mission's.
fn interlock_of(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
) -> Result<Option<&Interlock>, xtce_dyn_result> {
    let n = node(&m.m, h).ok_or(FOREIGN)?;
    Ok(m.m.interlock(n))
}

/// Finds one of a meta-command's parameters to set.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The meta-command.
/// * `i` - The parameter to set's place.
///
/// # Returns
///
/// The parameter to set.
///
/// # Errors
///
/// `FOREIGN` for a handle that isn't the mission's;
/// `XTCE_DYN_ERROR_NO_PARAMETER_TO_SET` past the last one.
fn to_set_at(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
) -> Result<&ParameterToSet, xtce_dyn_result> {
    item_at(
        m,
        h,
        i,
        Mission::parameters_to_set,
        XTCE_DYN_ERROR_NO_PARAMETER_TO_SET,
    )
}

/// Finds an item of a parameter to set's derivation.
///
/// # Arguments
///
/// * `s` - The parameter to set.
/// * `k` - The item's place, in postfix order.
///
/// # Returns
///
/// The item.
///
/// # Errors
///
/// `XTCE_DYN_ERROR_NO_POSTFIX` past the last item, or for a NewValue.
fn postfix_at(
    s: &ParameterToSet,
    k: usize,
) -> Result<&Postfix, xtce_dyn_result> {
    let items: &[Postfix] = match &s.value {
        SetValue::Derivation(v) => v,
        SetValue::Value(_) => &[],
    };
    items
        .get(k)
        .ok_or(fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NO_POSTFIX))
}

/// Finds one of a meta-command's alarm suspensions.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The meta-command.
/// * `i` - The suspension's place.
///
/// # Returns
///
/// The suspension.
///
/// # Errors
///
/// `FOREIGN` for a handle that isn't the mission's;
/// `XTCE_DYN_ERROR_NO_SUSPENSION` past the last suspension.
fn suspension_at(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
) -> Result<&AlarmSuspension, xtce_dyn_result> {
    item_at(
        m,
        h,
        i,
        Mission::alarm_suspensions,
        XTCE_DYN_ERROR_NO_SUSPENSION,
    )
}

/// Gives one of a transmission constraint's texts.
///
/// # Arguments
///
/// * `c`     - The constraint.
/// * `which` - Which text: an `XTCE_DYN_TEXT_` code.
///
/// # Returns
///
/// The text, empty when the constraint lacks it.
///
/// # Errors
///
/// `NO_TEXT` for a code that isn't a constraint's.
fn constraint_text(
    c: &Constraint,
    which: xtce_dyn_text,
) -> Result<&str, xtce_dyn_result> {
    Ok(match which {
        XTCE_DYN_TEXT_BY => &c.by,
        XTCE_DYN_TEXT_TIME_OUT => {
            c.time_out.as_ref().map_or("", |d| d.text.as_str())
        }
        _ => return Err(NO_TEXT),
    })
}

/// Gives one of an Interlock's texts.
///
/// # Arguments
///
/// * `il`    - The Interlock.
/// * `which` - Which text: an `XTCE_DYN_TEXT_` code.
///
/// # Returns
///
/// The text.
///
/// # Errors
///
/// `NO_TEXT` for a code that isn't an Interlock's.
fn interlock_text(
    il: &Interlock,
    which: xtce_dyn_text,
) -> Result<&str, xtce_dyn_result> {
    Ok(match which {
        XTCE_DYN_TEXT_BY => &il.by,
        XTCE_DYN_TEXT_SCOPE => &il.scope,
        _ => return Err(NO_TEXT),
    })
}

/// Gives one of a parameter to set's texts.
///
/// # Arguments
///
/// * `s`     - The parameter to set.
/// * `which` - Which text: an `XTCE_DYN_TEXT_` code.
///
/// # Returns
///
/// The text, empty when the parameter to set lacks it.
///
/// # Errors
///
/// `NO_TEXT` for a code that isn't a parameter to set's.
fn to_set_text(
    s: &ParameterToSet,
    which: xtce_dyn_text,
) -> Result<&str, xtce_dyn_result> {
    Ok(match which {
        XTCE_DYN_TEXT_BY => &s.by,
        XTCE_DYN_TEXT_PARAMETER => &s.parameter.parameter,
        XTCE_DYN_TEXT_PATH => &s.parameter.path,
        XTCE_DYN_TEXT_VALUE => match &s.value {
            SetValue::Value(v) => v,
            SetValue::Derivation(_) => "",
        },
        _ => return Err(NO_TEXT),
    })
}

/// Gives an item of a derivation's numbers.
///
/// # Arguments
///
/// * `p` - The item.
///
/// # Returns
///
/// Its numbers.
fn postfix_info(p: &Postfix) -> xtce_dyn_postfix_info {
    let (kind, parameter) = match p {
        Postfix::Value(_) => (XTCE_DYN_POSTFIX_VALUE, NO_PARAM),
        Postfix::This => (XTCE_DYN_POSTFIX_THIS, NO_PARAM),
        Postfix::Operator(_) => (XTCE_DYN_POSTFIX_OPERATOR, NO_PARAM),
        Postfix::Parameter(r) => (XTCE_DYN_POSTFIX_PARAMETER, c_param(r)),
        Postfix::Argument(_) => (XTCE_DYN_POSTFIX_ARGUMENT, NO_PARAM),
    };
    xtce_dyn_postfix_info { kind, parameter }
}

/// Gives one of an item of a derivation's texts.
///
/// # Arguments
///
/// * `p`     - The item.
/// * `which` - Which text: an `XTCE_DYN_TEXT_` code.
///
/// # Returns
///
/// The text, empty when the item lacks it.
///
/// # Errors
///
/// `NO_TEXT` for a code that isn't an item's.
fn postfix_text(
    p: &Postfix,
    which: xtce_dyn_text,
) -> Result<&str, xtce_dyn_result> {
    let (value, operator, parameter, argument) = match p {
        Postfix::Value(v) => (v.as_str(), "", None, ""),
        Postfix::This => ("", "", None, ""),
        Postfix::Operator(o) => ("", o.as_str(), None, ""),
        Postfix::Parameter(r) => ("", "", Some(r), ""),
        Postfix::Argument(a) => ("", "", None, a.as_str()),
    };
    Ok(match which {
        XTCE_DYN_TEXT_VALUE => value,
        XTCE_DYN_TEXT_OPERATOR => operator,
        XTCE_DYN_TEXT_PARAMETER => param_text(parameter, false),
        XTCE_DYN_TEXT_PATH => param_text(parameter, true),
        XTCE_DYN_TEXT_ARGUMENT => argument,
        _ => return Err(NO_TEXT),
    })
}

/// Gives one of an alarm suspension's texts.
///
/// # Arguments
///
/// * `a`     - The suspension.
/// * `which` - Which text: an `XTCE_DYN_TEXT_` code.
///
/// # Returns
///
/// The text, empty when the suspension lacks it.
///
/// # Errors
///
/// `NO_TEXT` for a code that isn't a suspension's.
fn suspension_text(
    a: &AlarmSuspension,
    which: xtce_dyn_text,
) -> Result<&str, xtce_dyn_result> {
    Ok(match which {
        XTCE_DYN_TEXT_BY => &a.by,
        XTCE_DYN_TEXT_PARAMETER => &a.parameter.parameter,
        XTCE_DYN_TEXT_PATH => &a.parameter.path,
        XTCE_DYN_TEXT_TIME => &a.time.text,
        _ => return Err(NO_TEXT),
    })
}

/// Gives how many transmission constraints a meta-command has, its own
/// and its bases', in the order `--resolve-open sending-inheritance`
/// reads (contradictory 90).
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
pub fn xtce_dyn_constraint_count(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
) -> usize {
    count(m, h, Mission::constraints)
}

/// Gives the numbers of one of a meta-command's transmission
/// constraints.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The meta-command.
/// * `i`   - The constraint's place.
/// * `out` - Where its numbers go, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN` for a
/// handle that isn't the mission's, or with `XTCE_DYN_ERROR_NO_CONSTRAINT`
/// past the last constraint.
#[ffi_export]
pub fn xtce_dyn_constraint(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    out: Option<&mut xtce_dyn_constraint_info>,
) -> xtce_dyn_result {
    answer(constraint_at(m, h, i).map(|c| {
        give(
            out,
            xtce_dyn_constraint_info {
                conditions: nodes(&c.condition),
                arguments: c.arguments.len(),
                has_time_out: c.time_out.is_some(),
                suspendable: c.suspendable,
                send_when_true: c.send_when_true,
            },
        )
    }))
}

/// Writes one of the texts of one of a meta-command's transmission
/// constraints.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `h`     - The meta-command.
/// * `i`     - The constraint's place.
/// * `which` - Which text: `XTCE_DYN_TEXT_BY` or `_TIME_OUT`.
/// * `buf`   - Where the text goes, empty if the constraint lacks it.
/// * `len`   - Where the bytes the text takes go, without its NUL, or
///             NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_CONSTRAINT`, or `XTCE_DYN_ERROR_NO_TEXT` for a
/// `which` that isn't a constraint's.
#[ffi_export]
pub fn xtce_dyn_constraint_text(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    which: xtce_dyn_text,
    buf: c_slice::Mut<'_, u8>,
    len: Option<&mut usize>,
) -> xtce_dyn_result {
    write_text(
        constraint_at(m, h, i).and_then(|c| constraint_text(c, which)),
        buf,
        len,
    )
}

/// Writes one of a transmission constraint's argument restrictions: an
/// argument, and the value, as written, for which the constraint
/// applies.
///
/// # Arguments
///
/// * `m`         - The mission.
/// * `h`         - The meta-command.
/// * `i`         - The constraint's place.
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
/// `XTCE_DYN_ERROR_NO_CONSTRAINT`, or `XTCE_DYN_ERROR_NO_RESTRICTION`
/// past the last restriction.
#[ffi_export]
pub fn xtce_dyn_constraint_argument(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    j: usize,
    name: c_slice::Mut<'_, u8>,
    name_len: Option<&mut usize>,
    value: c_slice::Mut<'_, u8>,
    value_len: Option<&mut usize>,
) -> xtce_dyn_result {
    let args = constraint_at(m, h, i).map(|c| c.arguments.as_slice());
    write_assignment(
        args,
        j,
        XTCE_DYN_ERROR_NO_RESTRICTION,
        name,
        name_len,
        value,
        value_len,
    )
}

/// Gives the numbers of a node of a transmission constraint's condition.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The meta-command.
/// * `i`   - The constraint's place.
/// * `k`   - The node's place in pre-order: 0 for the root, below the
///           constraint's `conditions`.
/// * `out` - Where its numbers go, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_CONSTRAINT`, or `XTCE_DYN_ERROR_NO_CONDITION` past
/// the last node; `XTCE_DYN_STATUS_INTERNAL` with
/// `XTCE_DYN_ERROR_UNKNOWN` for an operator this interface doesn't know.
#[ffi_export]
pub fn xtce_dyn_constraint_condition(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    k: usize,
    out: Option<&mut xtce_dyn_condition_info>,
) -> xtce_dyn_result {
    answer(
        constraint_at(m, h, i)
            .and_then(|c| condition_at(Some(&c.condition), k))
            .and_then(condition_info)
            .map(|c| give(out, c)),
    )
}

/// Writes one of the texts of a node of a transmission constraint's
/// condition.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `h`     - The meta-command.
/// * `i`     - The constraint's place.
/// * `k`     - The node's place in pre-order.
/// * `which` - Which text, as `xtce_dyn_verifier_condition_text` takes.
/// * `buf`   - Where the text goes, empty if the node lacks it.
/// * `len`   - Where the bytes the text takes go, without its NUL, or
///             NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_CONSTRAINT`, `XTCE_DYN_ERROR_NO_CONDITION`, or
/// `XTCE_DYN_ERROR_NO_TEXT` for a `which` that isn't a node's.
#[ffi_export]
pub fn xtce_dyn_constraint_condition_text(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    k: usize,
    which: xtce_dyn_text,
    buf: c_slice::Mut<'_, u8>,
    len: Option<&mut usize>,
) -> xtce_dyn_result {
    write_text(
        constraint_at(m, h, i)
            .and_then(|c| condition_at(Some(&c.condition), k))
            .and_then(|c| condition_text(c, which)),
        buf,
        len,
    )
}

/// Gives the numbers of one of the inputs of an algorithm's node of a
/// transmission constraint's condition.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The meta-command.
/// * `i`   - The constraint's place.
/// * `k`   - The node's place in pre-order.
/// * `j`   - The input's place, below the node's `inputs`.
/// * `out` - Where its numbers go, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_CONSTRAINT`, `XTCE_DYN_ERROR_NO_CONDITION`, or
/// `XTCE_DYN_ERROR_NO_ALGORITHM_INPUT` past the node's last input.
#[ffi_export]
pub fn xtce_dyn_constraint_condition_input(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    k: usize,
    j: usize,
    out: Option<&mut xtce_dyn_algorithm_input_info>,
) -> xtce_dyn_result {
    give_input(
        constraint_at(m, h, i)
            .and_then(|v| condition_at(Some(&v.condition), k))
            .map(condition_inputs),
        j,
        out,
    )
}

/// Writes one of the texts of one of the inputs of an algorithm's node
/// of a transmission constraint's condition.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `h`     - The meta-command.
/// * `i`     - The constraint's place.
/// * `k`     - The node's place in pre-order.
/// * `j`     - The input's place.
/// * `which` - Which text: `XTCE_DYN_TEXT_NAME`, `_PARAMETER`, `_PATH` or
///             `_VALUE`.
/// * `buf`   - Where the text goes, empty if the input lacks it.
/// * `len`   - Where the bytes the text takes go, without its NUL, or
///             NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_CONSTRAINT`, `XTCE_DYN_ERROR_NO_CONDITION`,
/// `XTCE_DYN_ERROR_NO_ALGORITHM_INPUT`, or `XTCE_DYN_ERROR_NO_TEXT` for a
/// `which` that isn't an input's.
#[ffi_export]
pub fn xtce_dyn_constraint_condition_input_text(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    k: usize,
    j: usize,
    which: xtce_dyn_text,
    buf: c_slice::Mut<'_, u8>,
    len: Option<&mut usize>,
) -> xtce_dyn_result {
    write_input_text(
        constraint_at(m, h, i)
            .and_then(|v| condition_at(Some(&v.condition), k))
            .map(condition_inputs),
        j,
        which,
        buf,
        len,
    )
}

/// Gives the numbers of a meta-command's Interlock: its own, or its
/// nearest base's (undefined 57).
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The meta-command.
/// * `out` - Where its numbers go, or NULL; untouched when there is
///           none.
/// * `has` - Where whether there is one goes, or NULL.
///
/// # Returns
///
/// Success, whether or not there is one; `XTCE_DYN_STATUS_ARGUMENT` with
/// `XTCE_DYN_ERROR_FOREIGN` for a handle that isn't the mission's;
/// `XTCE_DYN_STATUS_INTERNAL` with `XTCE_DYN_ERROR_UNKNOWN` for a stage
/// this interface doesn't know.
#[ffi_export]
pub fn xtce_dyn_interlock(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    out: Option<&mut xtce_dyn_interlock_info>,
    has: Option<&mut bool>,
) -> xtce_dyn_result {
    let found = interlock_of(m, h).and_then(|il| {
        il.map(|il| {
            Ok(xtce_dyn_interlock_info {
                wait_for: verification(&il.wait_for)?,
                has_percent: il.percent.is_some(),
                percent: il.percent.unwrap_or(0.0),
                suspendable: il.suspendable,
            })
        })
        .transpose()
    });
    answer(found.map(|il| {
        give(has, il.is_some());
        if let Some(il) = il {
            give(out, il);
        }
    }))
}

/// Writes one of the texts of a meta-command's Interlock.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `h`     - The meta-command.
/// * `which` - Which text: `XTCE_DYN_TEXT_BY` or `_SCOPE`.
/// * `buf`   - Where the text goes.
/// * `len`   - Where the bytes the text takes go, without its NUL, or
///             NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_INTERLOCK` for a meta-command with none, or
/// `XTCE_DYN_ERROR_NO_TEXT` for a `which` that isn't an Interlock's.
#[ffi_export]
pub fn xtce_dyn_interlock_text(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    which: xtce_dyn_text,
    buf: c_slice::Mut<'_, u8>,
    len: Option<&mut usize>,
) -> xtce_dyn_result {
    let none = fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NO_INTERLOCK);
    write_text(
        interlock_of(m, h)
            .and_then(|il| il.ok_or(none))
            .and_then(|il| interlock_text(il, which)),
        buf,
        len,
    )
}

/// Gives how many parameters to set a meta-command has: its bases'
/// combined with its own as `--resolve-open
/// parameter-to-set-inheritance` reads them.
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
pub fn xtce_dyn_parameter_to_set_count(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
) -> usize {
    count(m, h, Mission::parameters_to_set)
}

/// Gives the numbers of one of a meta-command's parameters to set.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The meta-command.
/// * `i`   - The parameter to set's place.
/// * `out` - Where its numbers go, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN` for a
/// handle that isn't the mission's, or with
/// `XTCE_DYN_ERROR_NO_PARAMETER_TO_SET` past the last one;
/// `XTCE_DYN_STATUS_INTERNAL` with `XTCE_DYN_ERROR_UNKNOWN` for a stage,
/// or a time a parameter to set at `failed` is made, this interface
/// doesn't know.
#[ffi_export]
pub fn xtce_dyn_parameter_to_set(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    out: Option<&mut xtce_dyn_parameter_to_set_info>,
) -> xtce_dyn_result {
    answer(
        to_set_at(m, h, i)
            .and_then(|s| {
                let (value, postfix) = match &s.value {
                    SetValue::Value(_) => (XTCE_DYN_SET_VALUE, 0),
                    SetValue::Derivation(v) => {
                        (XTCE_DYN_SET_DERIVATION, v.len())
                    }
                };
                Ok(xtce_dyn_parameter_to_set_info {
                    parameter: c_param(&s.parameter),
                    value,
                    postfix,
                    set_on: verification(&s.set_on)?,
                    has_failed_when: s.failed_when.is_some(),
                    failed_when: match s.failed_when {
                        Some(w) => failed_when(w)?,
                        None => 0,
                    },
                    check_alarm: s.check_alarm,
                })
            })
            .map(|s| give(out, s)),
    )
}

/// Writes one of the texts of one of a meta-command's parameters to set.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `h`     - The meta-command.
/// * `i`     - The parameter to set's place.
/// * `which` - Which text: `XTCE_DYN_TEXT_BY`, `_PARAMETER`, `_PATH` or
///             `_VALUE`, the NewValue.
/// * `buf`   - Where the text goes, empty if the parameter to set lacks
///             it.
/// * `len`   - Where the bytes the text takes go, without its NUL, or
///             NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_PARAMETER_TO_SET`, or `XTCE_DYN_ERROR_NO_TEXT` for
/// a `which` that isn't a parameter to set's.
#[ffi_export]
pub fn xtce_dyn_parameter_to_set_text(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    which: xtce_dyn_text,
    buf: c_slice::Mut<'_, u8>,
    len: Option<&mut usize>,
) -> xtce_dyn_result {
    write_text(
        to_set_at(m, h, i).and_then(|s| to_set_text(s, which)),
        buf,
        len,
    )
}

/// Gives the numbers of an item of a parameter to set's derivation.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The meta-command.
/// * `i`   - The parameter to set's place.
/// * `k`   - The item's place, in postfix order: below the parameter to
///           set's `postfix`.
/// * `out` - Where its numbers go, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_PARAMETER_TO_SET`, or `XTCE_DYN_ERROR_NO_POSTFIX`
/// past the last item or for a NewValue.
#[ffi_export]
pub fn xtce_dyn_parameter_to_set_postfix(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    k: usize,
    out: Option<&mut xtce_dyn_postfix_info>,
) -> xtce_dyn_result {
    answer(
        to_set_at(m, h, i)
            .and_then(|s| postfix_at(s, k))
            .map(|p| give(out, postfix_info(p))),
    )
}

/// Writes one of the texts of an item of a parameter to set's
/// derivation.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `h`     - The meta-command.
/// * `i`     - The parameter to set's place.
/// * `k`     - The item's place, in postfix order.
/// * `which` - Which text: `XTCE_DYN_TEXT_VALUE`, `_OPERATOR`,
///             `_PARAMETER`, `_PATH` or `_ARGUMENT`.
/// * `buf`   - Where the text goes, empty if the item lacks it.
/// * `len`   - Where the bytes the text takes go, without its NUL, or
///             NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_PARAMETER_TO_SET`, `XTCE_DYN_ERROR_NO_POSTFIX`, or
/// `XTCE_DYN_ERROR_NO_TEXT` for a `which` that isn't an item's.
#[ffi_export]
pub fn xtce_dyn_parameter_to_set_postfix_text(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    k: usize,
    which: xtce_dyn_text,
    buf: c_slice::Mut<'_, u8>,
    len: Option<&mut usize>,
) -> xtce_dyn_result {
    write_text(
        to_set_at(m, h, i)
            .and_then(|s| postfix_at(s, k))
            .and_then(|p| postfix_text(p, which)),
        buf,
        len,
    )
}

/// Gives how many alarm suspensions a meta-command has: its own first,
/// each replacing a base's for the same parameter.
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
pub fn xtce_dyn_alarm_suspension_count(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
) -> usize {
    count(m, h, Mission::alarm_suspensions)
}

/// Gives the numbers of one of a meta-command's alarm suspensions.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The meta-command.
/// * `i`   - The suspension's place.
/// * `out` - Where its numbers go, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN` for a
/// handle that isn't the mission's, or with `XTCE_DYN_ERROR_NO_SUSPENSION`
/// past the last suspension; `XTCE_DYN_STATUS_INTERNAL` with
/// `XTCE_DYN_ERROR_UNKNOWN` for a stage this interface doesn't know.
#[ffi_export]
pub fn xtce_dyn_alarm_suspension(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    out: Option<&mut xtce_dyn_suspension_info>,
) -> xtce_dyn_result {
    answer(
        suspension_at(m, h, i)
            .and_then(|a| {
                Ok(xtce_dyn_suspension_info {
                    parameter: c_param(&a.parameter),
                    trigger_on: verification(&a.trigger_on)?,
                })
            })
            .map(|a| give(out, a)),
    )
}

/// Writes one of the texts of one of a meta-command's alarm suspensions.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `h`     - The meta-command.
/// * `i`     - The suspension's place.
/// * `which` - Which text: `XTCE_DYN_TEXT_BY`, `_PARAMETER`, `_PATH` or
///             `_TIME`.
/// * `buf`   - Where the text goes.
/// * `len`   - Where the bytes the text takes go, without its NUL, or
///             NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_SUSPENSION`, or `XTCE_DYN_ERROR_NO_TEXT` for a
/// `which` that isn't a suspension's.
#[ffi_export]
pub fn xtce_dyn_alarm_suspension_text(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    which: xtce_dyn_text,
    buf: c_slice::Mut<'_, u8>,
    len: Option<&mut usize>,
) -> xtce_dyn_result {
    write_text(
        suspension_at(m, h, i).and_then(|a| suspension_text(a, which)),
        buf,
        len,
    )
}

/// Gives the numbers of one end of the CheckWindow of one of a
/// meta-command's verifiers: when checking starts or stops.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `h`     - The meta-command.
/// * `i`     - The verifier's place.
/// * `check` - Which end: `XTCE_DYN_CHECK_START` or `_STOP`.
/// * `out`   - Where its numbers go, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_VERIFIER`, or `XTCE_DYN_ERROR_NO_DURATION` for a
/// window given by algorithms or a `check` that isn't known. A
/// CheckWindow with no timeToStartChecking starts at `PT0S`, under
/// `--resolve-open check-window-start:window-origin`.
#[ffi_export]
pub fn xtce_dyn_verifier_duration(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    check: xtce_dyn_check,
    out: Option<&mut xtce_dyn_duration>,
) -> xtce_dyn_result {
    answer(verifier_at(m, h, i).and_then(|v| {
        let d = match (&v.window, check) {
            (Window::Times { start, .. }, XTCE_DYN_CHECK_START) => {
                start.as_ref()
            }
            (Window::Times { stop, .. }, XTCE_DYN_CHECK_STOP) => Some(stop),
            _ => None,
        };
        d.map(|d| give(out, c_duration(d))).ok_or(NO_DURATION)
    }))
}

/// Gives the numbers of the timeOut of one of a meta-command's
/// transmission constraints.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The meta-command.
/// * `i`   - The constraint's place.
/// * `out` - Where its numbers go, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_CONSTRAINT`, or `XTCE_DYN_ERROR_NO_DURATION` for a
/// constraint with no timeOut.
#[ffi_export]
pub fn xtce_dyn_constraint_time_out(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    out: Option<&mut xtce_dyn_duration>,
) -> xtce_dyn_result {
    answer(constraint_at(m, h, i).and_then(|c| {
        c.time_out
            .as_ref()
            .map(|d| give(out, c_duration(d)))
            .ok_or(NO_DURATION)
    }))
}

/// Gives the numbers of the suspenseTime of one of a meta-command's
/// alarm suspensions.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The meta-command.
/// * `i`   - The suspension's place.
/// * `out` - Where its numbers go, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN` or
/// `XTCE_DYN_ERROR_NO_SUSPENSION`.
#[ffi_export]
pub fn xtce_dyn_alarm_suspension_time(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    out: Option<&mut xtce_dyn_duration>,
) -> xtce_dyn_result {
    answer(suspension_at(m, h, i).map(|a| give(out, c_duration(&a.time))))
}
