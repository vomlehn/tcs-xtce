//! Criteria: the comparisons, boolean expressions and custom algorithms of
//! restriction criteria, include conditions and lookups, bound to the
//! values a packet decodes before them, as the Python parser's `match`,
//! `boolean`, `comparison` and `value_ref` make them.

use std::collections::HashSet;
use std::sync::Arc;

use crate::generated as x;
use num_bigint::BigInt;

use super::mission::last;
use super::types::{int_range, member_path, value_range};
use super::xtype::InitialValue;
use super::{qname, AlgorithmDef, Compiler};
use crate::dump::Shared;
use crate::leap::{civil_from_days, days_from_civil, LeapTable};
use crate::names::snake;
use crate::resolve::Resolutions;

/// What reading a value written in a document needs besides its type.
#[derive(Debug, Clone, Copy)]
pub struct ValueRules<'a> {
    /// The leap seconds, for a time counted from the TAI, GPS or J2000
    /// epochs.
    pub leap: &'a LeapTable,
    /// How each issue XTCE leaves open is resolved.
    pub resolve: &'a Resolutions,
    /// Which form a boolean value written where the value is takes
    /// (ambiguous 8).
    pub bools: BoolForm,
}

/// Which form a boolean value written in a document takes, which XTCE
/// gives by where the value is written (ambiguous 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoolForm {
    /// An `xs:boolean`: `true` or `1`, `false` or `0`, as the schema
    /// writes a comparison's, an assignment's, a `NewValue`'s and a
    /// Parameter's or Argument's `initialValue` (XTCE 1.3 schema, lines
    /// 1106, 1364, 1391, 1434, 1691, 2268, 4651 and 4697).
    XsBoolean,
    /// One of the type's `oneStringValue` and `zeroStringValue`, as a
    /// boolean type's own `initialValue` "must match" (XTCE 1.3 schema,
    /// `BooleanDataType`, line 3404).
    TypeStrings,
    /// Neither said: a Member's `initialValue` (XTCE 1.3 schema,
    /// `MemberType`, line 3680), which `--resolve-open boolean-values`
    /// reads.
    Open,
}
use crate::model::Records;
use crate::model::{
    invalid, ref_text, unsupported, AllOf, AnyOf, Band, Criterion, Custom,
    Encoding, Hook, HookInput, Index, Input, Key, Lit, Local, Num, PathStep,
    RawInput, Result, Step, TableRef, Term, Unset, VType, RAW_MEMBERS,
};
use crate::pyfmt::repr;

/// Gives the key of an argument from its name, in a command.
pub(crate) type ArgKey<'f> = Option<&'f dyn Fn(&str) -> Result<String>>;

/// What a criterion's or IncludeCondition's reference is, for
/// [`Compiler::value_ref_whole`]'s messages.
pub(crate) const CRITERION: &str = "a criterion or IncludeCondition on";

/// What a reference that [`Compiler::value_ref_pick`] finds is read for,
/// which says how a value the packet may leave out is read and what
/// messages call the reference.
#[derive(Clone, Copy)]
pub(crate) enum Reader<'a> {
    /// A condition's comparison: a criterion, an IncludeCondition or a
    /// context's match. A value the packet left out is read from the
    /// current value table, the value from the last packet that held it
    /// (undefined 37, settled), and one the packet doesn't carry too
    /// (undefined 168).
    Condition,
    /// A custom algorithm's input. A value the packet left out is given
    /// to the algorithm absent; one the packet doesn't carry is read from
    /// the current value table, as a condition's is.
    Input,
    /// Any other reference, named in messages by the text given, such as
    /// a MathOperation's operand.
    Other(&'a str),
}

impl<'a> Reader<'a> {
    /// Gives what messages put before the value's name.
    ///
    /// # Returns
    ///
    /// [`CRITERION`] for a condition or an algorithm's input; the text
    /// given for any other reference.
    fn text(self) -> &'a str {
        match self {
            Reader::Condition | Reader::Input => CRITERION,
            Reader::Other(what) => what,
        }
    }
}

/// A reference to a value of the packet, as any of XTCE's reference
/// elements gives it.
#[derive(Debug, Clone)]
pub struct XRef {
    /// Whether it names an argument rather than a parameter.
    pub(crate) arg: bool,
    /// The reference as written.
    pub(crate) name: String,
    /// Which instance: 0 the last decoded, -1 the one before.
    pub(crate) instance: i64,
    /// useCalibratedValue, if given.
    pub(crate) calibrated: Option<bool>,
}

impl XRef {
    /// Makes the reference of a ParameterInstanceRef.
    ///
    /// # Arguments
    ///
    /// * `r` - The XTCE reference.
    ///
    /// # Returns
    ///
    /// The reference.
    pub(crate) fn param(r: &x::ParameterInstanceRefType) -> Self {
        XRef {
            arg: false,
            name: r.parameter_ref.clone(),
            instance: r.instance.unwrap_or(0),
            calibrated: r.use_calibrated_value,
        }
    }

    /// Makes the reference of a Comparison.
    ///
    /// # Arguments
    ///
    /// * `c` - The XTCE comparison.
    ///
    /// # Returns
    ///
    /// The reference.
    pub(crate) fn comparison(c: &x::ComparisonType) -> Self {
        XRef {
            arg: false,
            name: c.parameter_ref.clone(),
            instance: c.instance.unwrap_or(0),
            calibrated: c.use_calibrated_value,
        }
    }

    /// Makes the reference of an ArgumentInstanceRef.
    ///
    /// # Arguments
    ///
    /// * `r` - The XTCE reference.
    ///
    /// # Returns
    ///
    /// The reference.
    pub(crate) fn argument(r: &x::ArgumentInstanceRefType) -> Self {
        XRef {
            arg: true,
            name: r.argument_ref.clone(),
            instance: 0,
            calibrated: r.use_calibrated_value,
        }
    }

    /// Makes the reference of an ArgumentComparison.
    ///
    /// # Arguments
    ///
    /// * `c` - The XTCE comparison.
    ///
    /// # Returns
    ///
    /// The reference: to a parameter or an argument.
    pub(crate) fn arg_comparison(c: &x::ArgumentComparisonType) -> Self {
        match &c.choice {
            x::ArgumentComparisonChoice::ParameterInstanceRef(p) => {
                XRef::param(p)
            }
            x::ArgumentComparisonChoice::ArgumentInstanceRef(a) => {
                XRef::argument(a)
            }
        }
    }
}

/// An input of a custom algorithm, of either kind of InputSet.
#[derive(Debug, Clone, Copy)]
pub(crate) enum InputRef<'b> {
    /// A Constant.
    Const(&'b x::ConstantType),
    /// An InputParameterInstanceRef.
    Param(&'b x::InputParameterInstanceRefType),
    /// An InputArgumentInstanceRef.
    Arg(&'b x::ArgumentInstanceRefType),
}

/// Gives the reference an input of a custom algorithm makes.
///
/// # Arguments
///
/// * `ch` - The input.
///
/// # Returns
///
/// The reference, or None for a constant.
fn input_xref(ch: &InputRef<'_>) -> Option<XRef> {
    match ch {
        InputRef::Const(_) => None,
        InputRef::Param(v) => Some(XRef {
            arg: false,
            name: v.parameter_ref.clone(),
            instance: v.instance.unwrap_or(0),
            calibrated: v.use_calibrated_value,
        }),
        InputRef::Arg(a) => Some(XRef::argument(a)),
    }
}

/// Lists the parameter references of telemetry match criteria: each
/// Comparison's, each Condition's on both sides, and a custom
/// criterion's inputs.
///
/// # Arguments
///
/// * `mc` - The criteria.
///
/// # Returns
///
/// The references, in document order.
pub(crate) fn match_refs(mc: &x::MatchCriteriaType) -> Vec<XRef> {
    /// Adds a Condition's references.
    ///
    /// # Arguments
    ///
    /// * `c`   - The Condition.
    /// * `out` - Where they go.
    fn check(c: &x::ComparisonCheckType, out: &mut Vec<XRef>) {
        out.push(XRef::param(&c.parameter_instance_ref));
        if let x::ComparisonCheckChoice::ParameterInstanceRef(r) = &c.choice {
            out.push(XRef::param(r));
        }
    }
    /// Adds an ANDedConditions' references.
    ///
    /// # Arguments
    ///
    /// * `a`   - The ANDedConditions.
    /// * `out` - Where they go.
    fn anded(a: &x::ANDedConditionsType, out: &mut Vec<XRef>) {
        for i in &a.items {
            match i {
                x::ANDedConditionsChoice::Condition(c) => check(c, out),
                x::ANDedConditionsChoice::ORedConditions(o) => ored(o, out),
            }
        }
    }
    /// Adds an ORedConditions' references.
    ///
    /// # Arguments
    ///
    /// * `o`   - The ORedConditions.
    /// * `out` - Where they go.
    fn ored(o: &x::ORedConditionsType, out: &mut Vec<XRef>) {
        for i in &o.items {
            match i {
                x::ORedConditionsChoice::Condition(c) => check(c, out),
                x::ORedConditionsChoice::ANDedConditions(a) => anded(a, out),
            }
        }
    }
    let mut out = Vec::new();
    match &mc.choice {
        x::MatchCriteriaChoice::Comparison(c) => {
            out.push(XRef::comparison(c));
        }
        x::MatchCriteriaChoice::ComparisonList(l) => {
            out.extend(l.comparison.iter().map(XRef::comparison));
        }
        x::MatchCriteriaChoice::BooleanExpression(b) => match &b.choice {
            x::BooleanExpressionChoice::Condition(c) => check(c, &mut out),
            x::BooleanExpressionChoice::ANDedConditions(a) => {
                anded(a, &mut out);
            }
            x::BooleanExpressionChoice::ORedConditions(o) => {
                ored(o, &mut out);
            }
        },
        x::MatchCriteriaChoice::CustomAlgorithm(alg) => {
            out.extend(inputs_of(alg).iter().filter_map(input_xref));
        }
    }
    out
}

/// Names the inputs of a custom algorithm for the generated code: each
/// its name in snake case, numbered where that is another's.
///
/// # Arguments
///
/// * `shape` - The inputs, in order; each one's `ident` is set.
pub(crate) fn name_inputs(shape: &mut [HookInput]) {
    // C's struct also has `has_<x>` and `<x>_len` fields, and its caller
    // `in` and `out`: no input's names may be another's.
    let mut used: HashSet<String> =
        ["in", "out"].iter().map(|s| s.to_string()).collect();
    for i in shape {
        let base = snake(&i.name);
        let mut n = 1;
        let ident = loop {
            let x = if n == 1 {
                base.clone()
            } else {
                format!("{base}{n}")
            };
            let all = [format!("has_{x}"), format!("{x}_len"), x];
            if all.iter().all(|y| !used.contains(y)) {
                let [h, l, x] = all;
                used.extend([h, l, x.clone()]);
                break x;
            }
            n += 1;
        };
        i.ident = ident;
    }
}

/// Refuses criteria or an input on a value not decoded before them, which
/// the packet doesn't hold.
///
/// # Arguments
///
/// * `where_` - What they are in, for the message.
/// * `pkey`   - The key of the parameter or argument.
///
/// # Returns
///
/// The error, always.
fn not_decoded<T>(where_: &str, pkey: &str) -> Result<T> {
    unsupported(format!(
        "{where_}: criterion on {pkey}, which is not decoded before it"
    ))
}

/// The key of `--match-implementation` that reads a telemetry entry's
/// IncludeCondition on a parameter its packet doesn't carry as Yamcs does
/// (undefined 168).
pub const INCLUDE_OUTSIDE: &str = "include-condition-outside-packet";

/// A condition on a parameter its packet doesn't carry before it, as the
/// refusal of one names it (undefined 168).
#[derive(Debug, Clone)]
pub enum CondOf {
    /// An entry's IncludeCondition in a telemetry container, which
    /// `--match-implementation include-condition-outside-packet:yamcs`
    /// reads as Yamcs does.
    Entry {
        /// The entry, such as `entry 2, a ParameterRefEntry of T`.
        entry: String,
    },
    /// A telemetry container's RestrictionCriteria.
    Restriction,
    /// Any other condition read as a packet is decoded: an alarm's
    /// condition or context, a ValidityCondition, a context calibrator's
    /// ContextMatch, a DiscreteLookup's criteria, or a command
    /// container entry's IncludeCondition.
    Named {
        /// What it is, as the message names it, such as `the condition`
        /// or `a context calibrator's ContextMatch`.
        what: String,
        /// The context it is read in, for a parameter it reads with no
        /// value yet.
        ctx: NoValueCtx,
    },
}

impl CondOf {
    /// Gives the context a condition is read in, for a parameter it reads
    /// with no value yet (undefined 129).
    ///
    /// # Returns
    ///
    /// The context.
    pub fn ctx(&self) -> NoValueCtx {
        match self {
            CondOf::Entry { .. } | CondOf::Restriction => NoValueCtx::Decode,
            CondOf::Named { ctx, .. } => *ctx,
        }
    }
}

/// The context a condition reads a parameter in, which says which of
/// undefined 129's points decides what a parameter with no value yet
/// gives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoValueCtx {
    /// As a packet is decoded or encoded: an IncludeCondition, a
    /// RestrictionCriteria, a context calibrator's ContextMatch or a
    /// DiscreteLookup's criteria, for which `docs/cvt-design.rst` plans
    /// `no-value-yet-decode` (O2).
    Decode,
    /// Another parameter's AlarmConditions: `no-value-yet-alarm`.
    Alarm,
    /// An alarm's ContextMatch, for which the design plans
    /// `no-value-yet-context`.
    Context,
    /// A ValidityCondition, for which the design plans
    /// `no-value-yet-validity`.
    Validity,
    /// A MathOperationCalibrator reading its parameter's previous
    /// calibrated value, under `--resolve-open
    /// calibrated-self:previous-value`: `no-value-yet-calibrator`.
    Calibrator,
}

/// Names the value a negative instance reads, for messages.
///
/// # Arguments
///
/// * `back` - How many values before the latest, at least 1.
///
/// # Returns
///
/// `value before the latest` for 1; `value 3 values before the latest`
/// for 3.
fn values_back(back: u32) -> String {
    match back {
        1 => "value before the latest".to_string(),
        n => format!("value {n} values before the latest"),
    }
}

/// Says whether the scalar a path reaches in a parameter's initialValue
/// has a value there, so that the current value table always has one of
/// it.
///
/// # Arguments
///
/// * `vt`      - The parameter's type.
/// * `initial` - Its initialValue, or its type's, if it has one.
/// * `path`    - The member and index steps to the scalar.
///
/// # Returns
///
/// Whether it has one; false where the path can't be followed in the
/// value, such as an index whose place another value gives.
fn initial_at(vt: &VType, initial: Option<&Lit>, path: &[PathStep]) -> bool {
    let Some(mut lit) = initial else {
        return false;
    };
    let mut vt = vt;
    for step in path {
        match (step, &vt.enc, lit) {
            (
                PathStep::Field(f),
                Encoding::Aggregate(e),
                Lit::Aggregate(ms),
            ) => {
                let Some(i) = e.members.iter().position(|m| &m.ident == f)
                else {
                    return false;
                };
                let Some(Some(m)) = ms.get(i) else {
                    return false;
                };
                lit = m;
                vt = &e.members[i].vtype;
            }
            (PathStep::Index(ix), Encoding::Array(e), Lit::Array(es))
                if ix.stride == 0 =>
            {
                let Some(x) =
                    usize::try_from(ix.i).ok().and_then(|i| es.get(i))
                else {
                    return false;
                };
                lit = x;
                vt = &e.elem;
            }
            _ => return false,
        }
    }
    true
}

/// Names a parameter as a reference writes it, with its qualified name
/// where that is another.
///
/// # Arguments
///
/// * `name` - The reference, as written.
/// * `pkey` - The parameter's qualified name.
///
/// # Returns
///
/// The name, such as `B (/Sat/B)`.
fn as_written(name: &str, pkey: &str) -> String {
    if name == pkey {
        name.to_string()
    } else {
        format!("{name} ({pkey})")
    }
}

/// What the Green Book says of a reference in a condition that no entry
/// decoded before it answers, and why tcs-xtce doesn't support it yet,
/// for the refusals.
const GREEN_BOOK_READING: &str =
    "the document is valid: the Green Book (CCSDS 660.1-G-2, 3.4.4, p. \
     3-18, and 5.8.3 and 5.8.4, p. 5-29) reads such a reference as the \
     parameter's last recorded value, from \"a conceptual value table\", \
     a value the container holds taking precedence; tcs-xtce doesn't \
     support that yet, as it keeps no values from one packet to the next \
     (undefined 168; listed under Not implemented in the manual, beside \
     the forward-condition:history reading)";

/// Refuses a condition that tests a parameter its packet doesn't carry
/// before it, as not supported yet: the Green Book reads the reference as
/// the parameter's last recorded value, which needs values kept across
/// packets (undefined 168).
///
/// # Arguments
///
/// * `of`     - What the condition is.
/// * `where_` - What it is in, for the message.
/// * `name`   - The parameter, as the reference writes it.
/// * `pkey`   - Its qualified name.
///
/// # Returns
///
/// Never.
///
/// # Errors
///
/// Always Unsupported, naming the Green Book's reading and, for a
/// telemetry entry's IncludeCondition, the setting that reads it as
/// Yamcs does.
pub fn outside_packet<T>(
    of: &CondOf,
    where_: &str,
    name: &str,
    pkey: &str,
) -> Result<T> {
    let name = as_written(name, pkey);
    let nowhere = "no entry of the packet, of a container it includes or \
                   of a base container holds it";
    match of {
        CondOf::Entry { entry } => unsupported(format!(
            "{where_}: {entry}: its IncludeCondition tests parameter {name}, \
             which this packet doesn't carry: {nowhere}. That is not yet \
             supported, though {GREEN_BOOK_READING}. Change the document, or \
             give \u{1}--match-implementation {INCLUDE_OUTSIDE}:yamcs to take \
             the comparison as false and leave the entry out, with a \
             warning, as Yamcs does"
        )),
        CondOf::Restriction => unsupported(format!(
            "{where_}: its RestrictionCriteria test parameter {name}, which \
             this packet doesn't carry: {nowhere}. That is not yet \
             supported, though {GREEN_BOOK_READING}. Change the document"
        )),
        CondOf::Named { what, .. } => unsupported(format!(
            "{where_}: {what} tests parameter {name}, which is not decoded \
             before it in this packet. Where no entry of the packet holds \
             it, that is not yet supported, though {GREEN_BOOK_READING}. \
             Change the document"
        )),
    }
}

/// What leaving out the comparisons of a condition on parameters its
/// packet doesn't carry leaves of it, as `--match-implementation
/// include-condition-outside-packet:yamcs` reads a telemetry entry's
/// IncludeCondition: each such comparison false, as Yamcs finds it
/// undefined and includes an entry only where its condition holds.
#[derive(Debug, Clone, PartialEq)]
pub enum Pruned<T> {
    /// Nothing: every comparison's parameters are carried.
    Kept,
    /// The condition is false whatever the packet holds.
    Never,
    /// What is left, a condition of its own.
    Rest(T),
}

/// Says whether a Condition of a BooleanExpression compares a parameter
/// its packet doesn't carry, on either side.
///
/// # Arguments
///
/// * `c`     - The Condition.
/// * `lacks` - Says whether the packet lacks a parameter, by its
///             reference as written, noting each it lacks.
///
/// # Returns
///
/// Whether it does.
fn check_lacks(
    c: &x::ComparisonCheckType,
    lacks: &mut dyn FnMut(&str) -> bool,
) -> bool {
    // Both sides are looked at, so that each not carried is named.
    let left = lacks(&c.parameter_instance_ref.parameter_ref);
    let right = match &c.choice {
        x::ComparisonCheckChoice::ParameterInstanceRef(r) => {
            lacks(&r.parameter_ref)
        }
        x::ComparisonCheckChoice::Value(_) => false,
    };
    left || right
}

/// Leaves out of ANDedConditions what [`Compiler::prune_outside`] leaves
/// out: any term false makes them false.
///
/// # Arguments
///
/// * `a`     - The conditions.
/// * `lacks` - As [`check_lacks`]'s.
///
/// # Returns
///
/// What is left of them.
fn prune_and(
    a: &x::ANDedConditionsType,
    lacks: &mut dyn FnMut(&str) -> bool,
) -> Pruned<x::ANDedConditionsType> {
    use x::ANDedConditionsChoice as A;
    let mut never = false;
    let mut changed = false;
    let mut items = Vec::new();
    // Every term is looked at, so that each parameter not carried is
    // named.
    for i in &a.items {
        match i {
            A::Condition(c) => {
                never |= check_lacks(c, lacks);
                items.push(i.clone());
            }
            A::ORedConditions(o) => match prune_or(o, lacks) {
                Pruned::Kept => items.push(i.clone()),
                Pruned::Never => never = true,
                Pruned::Rest(o) => {
                    changed = true;
                    items.push(A::ORedConditions(Box::new(o)));
                }
            },
        }
    }
    match (never, changed) {
        (true, _) => Pruned::Never,
        (false, false) => Pruned::Kept,
        (false, true) => {
            Pruned::Rest(x::ANDedConditionsType { at: a.at, items })
        }
    }
}

/// Leaves out of ORedConditions what [`Compiler::prune_outside`] leaves
/// out: each term false is dropped, and they are false if none is left.
///
/// # Arguments
///
/// * `o`     - The conditions.
/// * `lacks` - As [`check_lacks`]'s.
///
/// # Returns
///
/// What is left of them.
fn prune_or(
    o: &x::ORedConditionsType,
    lacks: &mut dyn FnMut(&str) -> bool,
) -> Pruned<x::ORedConditionsType> {
    use x::ORedConditionsChoice as O;
    let mut changed = false;
    let mut items = Vec::new();
    for i in &o.items {
        match i {
            O::Condition(c) => {
                if check_lacks(c, lacks) {
                    changed = true;
                } else {
                    items.push(i.clone());
                }
            }
            O::ANDedConditions(a) => match prune_and(a, lacks) {
                Pruned::Kept => items.push(i.clone()),
                Pruned::Never => changed = true,
                Pruned::Rest(a) => {
                    changed = true;
                    items.push(O::ANDedConditions(Box::new(a)));
                }
            },
        }
    }
    match (items.is_empty(), changed) {
        (true, _) => Pruned::Never,
        (false, false) => Pruned::Kept,
        (false, true) => {
            Pruned::Rest(x::ORedConditionsType { at: o.at, items })
        }
    }
}

/// Describes an entry of a container for a message.
///
/// # Arguments
///
/// * `n`    - Its place in its entry list, counted from 1.
/// * `kind` - Its element, such as `ParameterRefEntry`.
/// * `name` - What it refers to, as written, or `None` for an
///            IndirectParameterRefEntry, whose value says.
///
/// # Returns
///
/// The description, such as `entry 2, a ParameterRefEntry of T`.
pub fn entry_text(n: usize, kind: &str, name: Option<&str>) -> String {
    let a = if kind.starts_with(['A', 'E', 'I', 'O', 'U']) {
        "an"
    } else {
        "a"
    };
    match name {
        Some(name) => format!("entry {n}, {a} {kind} of {name}"),
        None => format!("entry {n}, {a} {kind}"),
    }
}

/// Refuses criteria or an input on a value the packet computes, which
/// they can't read.
///
/// # Arguments
///
/// * `where_` - What they are in, for the message.
/// * `what`   - What reads it, such as `criteria on X`.
///
/// # Returns
///
/// The error, always.
pub(crate) fn computed<T>(where_: &str, what: &str) -> Result<T> {
    unsupported(format!("{where_}: {what}, which the packet computes"))
}

/// Names an input of a custom algorithm: its `inputName`, else the name
/// of the parameter or argument it reads, else, for a Constant, its
/// `constantName`.
///
/// # Arguments
///
/// * `ch` - The input.
///
/// # Returns
///
/// The name.
pub(crate) fn input_name(ch: &InputRef<'_>) -> String {
    match ch {
        InputRef::Param(v) => v
            .input_name
            .clone()
            .unwrap_or_else(|| last(&v.parameter_ref).to_string()),
        InputRef::Arg(a) => last(&a.argument_ref).to_string(),
        InputRef::Const(c) => c.constant_name.clone(),
    }
}

/// Describes an input of a custom algorithm for a message: its element
/// and what it reads, with its inputName if it has one, or the value of
/// a Constant.
///
/// # Arguments
///
/// * `ch` - The input.
///
/// # Returns
///
/// The description, such as `InputParameterInstanceRef A/Temp`.
fn input_text(ch: &InputRef<'_>) -> String {
    match ch {
        InputRef::Param(v) => match &v.input_name {
            Some(n) => format!(
                "InputParameterInstanceRef {} (inputName {n})",
                v.parameter_ref
            ),
            None => format!("InputParameterInstanceRef {}", v.parameter_ref),
        },
        InputRef::Arg(a) => {
            format!("InputArgumentInstanceRef {}", a.argument_ref)
        }
        InputRef::Const(c) => {
            format!("Constant {} (value {})", c.constant_name, c.value)
        }
    }
}

/// Refuses an InputSet two of whose inputs have one name, as
/// [`input_name`] gives it: an application is given the inputs by name,
/// and could not tell them apart. No reading of XTCE is reasonable here,
/// so this is not an issue `--resolve-open` settles.
///
/// # Arguments
///
/// * `inputs` - The inputs, in the InputSet's order.
/// * `what`   - What has them, such as `custom algorithm Check`.
/// * `where_` - Where it is, for the message.
///
/// # Errors
///
/// Invalid, naming the first two inputs found with one name.
pub(crate) fn distinct_input_names(
    inputs: &[InputRef<'_>],
    what: &str,
    where_: &str,
) -> Result<()> {
    let names: Vec<String> = inputs.iter().map(input_name).collect();
    for (j, name) in names.iter().enumerate() {
        let Some(i) = names[..j].iter().position(|n| n == name) else {
            continue;
        };
        return invalid(format!(
            "{where_}: {what} has two inputs named {name}: input {} of its \
             InputSet, {}, and input {}, {}. An input without an inputName \
             is named by the last part of what it reads, and an \
             application is given the inputs by name, so it could not \
             tell these apart. Give one of them a name of its own: an \
             inputName on an InputParameterInstanceRef, or another \
             constantName on a Constant",
            i + 1,
            input_text(&inputs[i]),
            j + 1,
            input_text(&inputs[j]),
        ));
    }
    Ok(())
}

/// Lists the inputs of a custom algorithm of telemetry.
///
/// # Arguments
///
/// * `alg` - The algorithm.
///
/// # Returns
///
/// Its inputs, in order.
pub(crate) fn inputs_of(alg: &x::InputAlgorithmType) -> Vec<InputRef<'_>> {
    set_inputs(alg.input_set.as_ref())
}

/// Lists the inputs of a telemetry InputSet.
///
/// # Arguments
///
/// * `set` - The InputSet, if any.
///
/// # Returns
///
/// Its inputs, in order; none without one.
pub(crate) fn set_inputs(set: Option<&x::InputSetType>) -> Vec<InputRef<'_>> {
    set.into_iter()
        .flat_map(|s| s.items.iter())
        .map(|ch| match ch {
            x::InputSetChoice::Constant(c) => InputRef::Const(c),
            x::InputSetChoice::InputParameterInstanceRef(p) => {
                InputRef::Param(p)
            }
        })
        .collect()
}

/// Lists the inputs of a custom algorithm of a command.
///
/// # Arguments
///
/// * `alg` - The algorithm.
///
/// # Returns
///
/// Its inputs, in order.
pub(crate) fn arg_inputs_of(
    alg: &x::ArgumentInputAlgorithmType,
) -> Vec<InputRef<'_>> {
    use x::ArgumentInputSetChoice as I;
    alg.input_set
        .iter()
        .flat_map(|s| s.items.iter())
        .map(|ch| match ch {
            I::Constant(c) => InputRef::Const(c),
            I::InputParameterInstanceRef(p) => InputRef::Param(p),
            I::InputArgumentInstanceRef(a) => InputRef::Arg(a),
        })
        .collect()
}

/// Match criteria of any of the forms XTCE gives them.
#[derive(Debug, Clone, Copy)]
pub(crate) enum CritRef<'b> {
    /// A Comparison.
    Comparison(&'b x::ComparisonType),
    /// A ComparisonList.
    List(&'b x::ComparisonListType),
    /// A BooleanExpression.
    Boolean(&'b x::BooleanExpressionType),
    /// A CustomAlgorithm.
    Custom(&'b x::InputAlgorithmType),
    /// An ArgumentComparison.
    AComparison(&'b x::ArgumentComparisonType),
    /// An ArgumentComparisonList.
    AList(&'b x::ArgumentComparisonListType),
    /// An ArgumentBooleanExpression.
    ABoolean(&'b x::ArgumentBooleanExpressionType),
    /// A command's CustomAlgorithm.
    ACustom(&'b x::ArgumentInputAlgorithmType),
}

impl<'b> CritRef<'b> {
    /// Views a MatchCriteria.
    ///
    /// # Arguments
    ///
    /// * `m` - The criteria.
    ///
    /// # Returns
    ///
    /// The view.
    pub(crate) fn match_criteria(m: &'b x::MatchCriteriaType) -> Self {
        match &m.choice {
            x::MatchCriteriaChoice::Comparison(c) => CritRef::Comparison(c),
            x::MatchCriteriaChoice::ComparisonList(c) => CritRef::List(c),
            x::MatchCriteriaChoice::BooleanExpression(c) => CritRef::Boolean(c),
            x::MatchCriteriaChoice::CustomAlgorithm(c) => CritRef::Custom(c),
        }
    }

    /// Views a RestrictionCriteria.
    ///
    /// # Arguments
    ///
    /// * `m` - The criteria.
    ///
    /// # Returns
    ///
    /// The view.
    pub(crate) fn restriction(m: &'b x::RestrictionCriteriaType) -> Self {
        use x::RestrictionCriteriaChoice as R;
        match &m.choice {
            R::Comparison(c) => CritRef::Comparison(c),
            R::ComparisonList(c) => CritRef::List(c),
            R::BooleanExpression(c) => CritRef::Boolean(c),
            R::CustomAlgorithm(c) => CritRef::Custom(c),
        }
    }

    /// Writes the criteria as XML, so that two of them can be told the
    /// same or not: alike when they are written alike, wherever in the
    /// document they are.
    ///
    /// # Returns
    ///
    /// The XML, or `None` if it can't be written, as criteria read from
    /// a document always can.
    pub fn xml_text(&self) -> Option<String> {
        use crate::xml::{Writer, XmlElement};
        let mut buf = crate::Buffer::new();
        let mut w = Writer::new(&mut buf, false);
        let done = match self {
            CritRef::Comparison(c) => c.write_xml(&mut w, "Comparison"),
            CritRef::List(c) => c.write_xml(&mut w, "ComparisonList"),
            CritRef::Boolean(c) => c.write_xml(&mut w, "BooleanExpression"),
            CritRef::Custom(c) => c.write_xml(&mut w, "CustomAlgorithm"),
            CritRef::AComparison(c) => c.write_xml(&mut w, "Comparison"),
            CritRef::AList(c) => c.write_xml(&mut w, "ComparisonList"),
            CritRef::ABoolean(c) => c.write_xml(&mut w, "BooleanExpression"),
            CritRef::ACustom(c) => c.write_xml(&mut w, "CustomAlgorithm"),
        };
        done.ok()?;
        w.finish();
        Some(String::from_utf8_lossy(buf.as_bytes()).into_owned())
    }

    /// Views a TransmissionConstraint's criteria.
    ///
    /// # Arguments
    ///
    /// * `m` - The constraint.
    ///
    /// # Returns
    ///
    /// The view.
    pub(crate) fn transmission(m: &'b x::TransmissionConstraintType) -> Self {
        use x::TransmissionConstraintChoice as C;
        match &m.choice {
            C::Comparison(c) => CritRef::Comparison(c),
            C::ComparisonList(c) => CritRef::List(c),
            C::BooleanExpression(c) => CritRef::Boolean(c),
            C::CustomAlgorithm(c) => CritRef::Custom(c),
        }
    }

    /// Views a ContextMatch.
    ///
    /// # Arguments
    ///
    /// * `m` - The match.
    ///
    /// # Returns
    ///
    /// The view.
    pub(crate) fn context(m: &'b x::ContextMatchType) -> Self {
        use x::ContextMatchChoice as C;
        match &m.choice {
            C::Comparison(c) => CritRef::Comparison(c),
            C::ComparisonList(c) => CritRef::List(c),
            C::BooleanExpression(c) => CritRef::Boolean(c),
            C::CustomAlgorithm(c) => CritRef::Custom(c),
        }
    }

    /// Views a DiscreteLookup's criteria.
    ///
    /// # Arguments
    ///
    /// * `m` - The lookup.
    ///
    /// # Returns
    ///
    /// The view.
    pub(crate) fn lookup(m: &'b x::DiscreteLookupType) -> Self {
        use x::DiscreteLookupChoice as D;
        match &m.choice {
            D::Comparison(c) => CritRef::Comparison(c),
            D::ComparisonList(c) => CritRef::List(c),
            D::BooleanExpression(c) => CritRef::Boolean(c),
            D::CustomAlgorithm(c) => CritRef::Custom(c),
        }
    }

    /// Views a command's MatchCriteria.
    ///
    /// # Arguments
    ///
    /// * `m` - The criteria.
    ///
    /// # Returns
    ///
    /// The view.
    pub(crate) fn arg_match(m: &'b x::ArgumentMatchCriteriaType) -> Self {
        use x::ArgumentMatchCriteriaChoice as A;
        match &m.choice {
            A::Comparison(c) => CritRef::AComparison(c),
            A::ComparisonList(c) => CritRef::AList(c),
            A::BooleanExpression(c) => CritRef::ABoolean(c),
            A::CustomAlgorithm(c) => CritRef::ACustom(c),
        }
    }

    /// Views an argument's DiscreteLookup's criteria.
    ///
    /// # Arguments
    ///
    /// * `m` - The lookup.
    ///
    /// # Returns
    ///
    /// The view.
    pub(crate) fn arg_lookup(m: &'b x::ArgumentDiscreteLookupType) -> Self {
        use x::ArgumentDiscreteLookupChoice as A;
        match &m.choice {
            A::Comparison(c) => CritRef::AComparison(c),
            A::ComparisonList(c) => CritRef::AList(c),
            A::BooleanExpression(c) => CritRef::ABoolean(c),
            A::CustomAlgorithm(c) => CritRef::ACustom(c),
        }
    }
}

/// One alternative of a BooleanExpression, or of its ANDedConditions or
/// ORedConditions.
#[derive(Debug, Clone, Copy)]
pub(crate) enum BoolRef<'b> {
    /// A Condition.
    Condition(&'b x::ComparisonCheckType),
    /// ANDedConditions.
    And(&'b x::ANDedConditionsType),
    /// ORedConditions.
    Or(&'b x::ORedConditionsType),
    /// A command's Condition.
    ACondition(&'b x::ArgumentComparisonCheckType),
    /// A command's ANDedConditions.
    AAnd(&'b x::ArgumentANDedConditionsType),
    /// A command's ORedConditions.
    AOr(&'b x::ArgumentORedConditionsType),
}

/// Follows member and index steps through a type.
///
/// # Arguments
///
/// * `vt`      - The type the steps start in.
/// * `members` - The steps: member names, and indexes, one per array dimension.
/// * `what`    - What is being resolved, for error messages.
///
/// # Returns
///
/// The path (field identifiers, and indexes) of the steps inside `vt`,
/// and the type they reach.
///
/// # Errors
///
/// Unsupported, if a step names no member or element of the type it is
/// applied to, or an index is out of range.
pub(crate) fn walk_members(
    vt: &Arc<VType>,
    members: &[Step],
    what: &str,
) -> Result<(Vec<PathStep>, Arc<VType>)> {
    let mut path = Vec::new();
    let mut vt = vt.clone();
    let mut steps: std::collections::VecDeque<Step> =
        members.iter().cloned().collect();
    while let Some(step) = steps.pop_front() {
        match step {
            Step::Index(first) => {
                let Encoding::Array(e) = &vt.enc else {
                    return invalid(format!(
                        "{what}: {} type {} is not an array",
                        vt.kind, vt.key
                    ));
                };
                if e.irregular {
                    // Where an element is depends on several values.
                    return unsupported(format!(
                        "{what}: an index into an array of type {} whose \
                         StartingIndex, or more than one of whose \
                         dimensions' sizes, another value gives, so that \
                         where an element lies depends on more than one \
                         value; refer to a value outside the array",
                        vt.key
                    ));
                }
                // One index per dimension, flattened with the last fastest.
                let mut index = vec![first];
                while (index.len() as i64) < e.dims {
                    match steps.front() {
                        Some(Step::Index(i)) => {
                            index.push(*i);
                            steps.pop_front();
                        }
                        _ => break,
                    }
                }
                if (index.len() as i64) < e.dims {
                    return invalid(format!(
                        "{what}: {} indexes for a {}-dimensional array",
                        index.len(),
                        e.dims
                    ));
                }
                if e.column_major {
                    // Its dimensions are listed last first.
                    index.reverse();
                }
                let varies = matches!(e.count, crate::model::Count::Dyn(_));
                let (mut flat, mut stride, mut need, mut per) = (0, 0, 0, 1);
                for ((i, start), size) in
                    index.iter().zip(&e.starts).zip(&e.sizes)
                {
                    let (i, start) = (*i, *start);
                    match size {
                        None => {
                            if i < start {
                                return invalid(format!(
                                    "{what}: index {i} is before {start}"
                                ));
                            }
                            need = i - start + 1;
                            stride = flat;
                            flat = i - start;
                        }
                        Some(size) => {
                            if !(start <= i && i < start + size) {
                                return invalid(format!(
                                    "{what}: index {i} is outside {start}..{}",
                                    start + size - 1
                                ));
                            }
                            flat = flat * size + i - start;
                            stride *= size;
                            per *= size;
                        }
                    }
                }
                let elem = e.elem.clone();
                if varies && stride != 0 {
                    path.push(PathStep::Index(Index {
                        i: flat,
                        count: None,
                        stride,
                        per,
                        need,
                    }));
                } else {
                    path.push(PathStep::Index(Index {
                        i: flat,
                        count: match e.count {
                            crate::model::Count::Int(n) if !varies => Some(n),
                            _ => None,
                        },
                        stride: 0,
                        per: 1,
                        need: 0,
                    }));
                }
                vt = elem;
            }
            Step::Name(name) => {
                let Encoding::Aggregate(e) = &vt.enc else {
                    return invalid(format!(
                        "{what}: {} type {} has no member {}",
                        vt.kind,
                        vt.key,
                        repr(&name)
                    ));
                };
                let Some(m) = e.members.iter().find(|m| m.name == name) else {
                    return invalid(format!(
                        "{what}: aggregate type {} has no member {}",
                        vt.key,
                        repr(&name)
                    ));
                };
                path.push(PathStep::Field(m.ident.clone()));
                let next = m.vtype.clone();
                vt = next;
            }
        }
    }
    Ok((path, vt))
}

/// Checks a reference to a negative instance of a parameter outside any
/// packet, in a meta-command's verifiers, significances, constraints or
/// conditions, which tcs-xtce reports as written for the system that runs
/// them. A negative instance counts back from instance 0 (undefined 90),
/// which only `--resolve-open instance-zero:last` places outside a packet,
/// at the latest value (contradictory 28).
///
/// # Arguments
///
/// * `instance` - The instance.
/// * `name`     - The parameter, as the reference names it.
/// * `where_`   - What refers to it, for error messages.
/// * `res`      - The resolutions of what XTCE leaves open.
///
/// # Errors
///
/// Unsupported, if the instance is negative and `instance-zero` isn't
/// `last`.
pub(crate) fn check_past(
    instance: i64,
    name: &str,
    where_: &str,
    res: &crate::resolve::Resolutions,
) -> Result<()> {
    if instance >= 0 || res.is("instance-zero", "last") {
        return Ok(());
    }
    let what = format!(
        "instance {instance} of {name}, the value {n} before instance 0, \
         which is the latest value by one reading and the first in a \
         container by another (contradictory 28)",
        n = -instance
    );
    if res.is("instance-zero", "reject") {
        return crate::resolve::rejected("instance-zero", where_, &what);
    }
    unsupported(format!(
        "{where_}: {what}. Outside a packet there is no first value in a \
         container, so tcs-xtce can't say where instance 0 is under \
         --resolve-open instance-zero:{}; give instance-zero:last, which \
         puts it at the latest value",
        res.get("instance-zero")
    ))
}

/// Lists the criteria of a term, those inside its AllOf and AnyOf terms
/// too.
///
/// # Arguments
///
/// * `t`    - The term.
/// * `out`  - Where the criteria are added.
/// * `recs` - The records of the model.
fn each_criterion(t: &Term, out: &mut Vec<Shared<Criterion>>, recs: &Records) {
    match t {
        Term::Criterion(c) => out.push(*c),
        Term::AllOf(a) => {
            for x in &a.get(recs).terms {
                each_criterion(x, out, recs);
            }
        }
        Term::AnyOf(a) => {
            for x in &a.get(recs).terms {
                each_criterion(x, out, recs);
            }
        }
        Term::Custom(_) => {}
    }
}

/// A value a reference reads, and the earlier values of its parameter or
/// argument it reads in its place where the packet leaves it out, as
/// [`Criterion::fallback`] gives them.
pub(crate) type Pick = (Shared<Local>, Vec<Shared<Local>>);

/// Finds the value of a scope that a reference's instance names, as
/// [`instance_pick`] does, where which value it is doesn't depend on what
/// the packet holds.
///
/// # Arguments
///
/// * `scope`    - The values decoded so far.
/// * `key`      - The qualified name of the parameter or argument.
/// * `instance` - The instance, 0 or less.
/// * `where_`   - What refers to it, for error messages.
/// * `res`      - The resolutions of what XTCE leaves open.
/// * `recs`     - The records of the model.
///
/// # Returns
///
/// The Local, or `None` if the scope holds no value of `key`.
///
/// # Errors
///
/// As [`instance_pick`]; and Unsupported where the value is one the
/// packet may leave out and an earlier one is read in its place, which
/// only a comparison reads yet.
pub(crate) fn instance_of(
    scope: &[Shared<Local>],
    key: &str,
    instance: i64,
    where_: &str,
    res: &crate::resolve::Resolutions,
    recs: &Records,
) -> Result<Option<Shared<Local>>> {
    match instance_pick(scope, key, instance, where_, res, recs)? {
        Some((l, rest)) if !rest.is_empty() => {
            not_yet_picked(where_, key, l.get(recs))
        }
        found => Ok(found.map(|(l, _)| l)),
    }
}

/// Refuses a reference that reads a value the packet may leave out, or,
/// where it does, an earlier value of the same parameter or argument,
/// where only a comparison reads such a value yet.
///
/// # Arguments
///
/// * `where_` - What refers to it, for the message.
/// * `key`    - The qualified name of the parameter or argument.
/// * `l`      - The value the packet may leave out.
///
/// # Returns
///
/// Never.
///
/// # Errors
///
/// Always Unsupported.
pub(crate) fn not_yet_picked<T>(
    where_: &str,
    key: &str,
    l: &Local,
) -> Result<T> {
    unsupported(format!(
        "{where_}: it reads {key}, whose value here is {} if the packet \
         holds that, but an earlier value of {key} where it doesn't, as \
         {} is an entry the packet may leave out (one with an \
         IncludeCondition, or a parameter an IndirectParameterRefEntry can \
         choose). Choosing between such values as a packet is decoded is \
         not yet supported, except in a comparison, though the document is \
         valid: read a value the packet always holds, or one it holds \
         before that entry",
        l.name, l.name
    ))
}

/// Finds the value of a scope that a reference's instance names. Instance
/// 0 is where `--resolve-open instance-zero` puts it: the one decoded
/// last under `last`, the first in the packet under `first-in-packet`
/// (contradictory 28). A negative instance -n is the value n before
/// instance 0, as the schema counts forward and back from instance 0 on
/// one scale (undefined 90). A value the packet may leave out (an entry with an
/// IncludeCondition, or a parameter an IndirectParameterRefEntry can
/// choose) is no value of the packet where it is left out (XTCE 1.3
/// schema, ParameterInstanceRefType: instance 0 is the current value;
/// Element Description 5.3.4): instance 0 is then the next value toward
/// the earlier under `last`, toward the later under `first-in-packet`,
/// which the reading at run time takes in its place.
///
/// # Arguments
///
/// * `scope`    - The values decoded so far.
/// * `key`      - The qualified name of the parameter or argument.
/// * `instance` - The instance, 0 or less.
/// * `where_`   - What refers to it, for error messages.
/// * `res`      - The resolutions of what XTCE leaves open.
/// * `recs`     - The records of the model.
///
/// # Returns
///
/// The Local, with the values read in its place where the packet leaves
/// it out, in order (each where the one before it is left out too); or
/// `None` if the scope holds no value of `key`.
///
/// # Errors
///
/// Unsupported, if the instance is positive, or before the first; or
/// where `instance-zero` refuses it; or for a negative
/// instance where the packet may leave out a value it counts, which
/// tcs-xtce doesn't count as a packet is decoded yet.
pub fn instance_pick(
    scope: &[Shared<Local>],
    key: &str,
    instance: i64,
    where_: &str,
    res: &crate::resolve::Resolutions,
    recs: &Records,
) -> Result<Option<Pick>> {
    if instance > 0 {
        return unsupported(format!(
            "{where_}: instance {instance} of {key}, a value yet to come"
        ));
    }
    // The values of `key`, the one decoded last first.
    let found: Vec<&Shared<Local>> = scope
        .iter()
        .rev()
        .filter(|l| l.get(recs).key == key)
        .collect();
    if found.is_empty() {
        return Ok(None);
    }
    let len = found.len();
    // How far back the instance is, which i64::MIN's would overflow as
    // an i64, and past the end of `found` refused at once: no place of
    // instance 0 finds a value that far back.
    let back = usize::try_from(instance.unsigned_abs()).unwrap_or(usize::MAX);
    let times = |n: usize| format!("{n} time{}", if n > 1 { "s" } else { "" });
    if back >= len {
        return unsupported(format!(
            "{where_}: instance {instance} of {key}, which the packet holds \
             {} before it",
            times(len)
        ));
    }
    let optional = |l: &Shared<Local>| l.get(recs).optional;
    if instance != 0 && found[..=back].iter().any(|l| optional(l)) {
        let l = found[..=back].iter().find(|l| optional(l)).unwrap();
        return unsupported(format!(
            "{where_}: instance {instance} of {key}, counted back over {}, \
             an entry the packet may leave out (one with an IncludeCondition, \
             or a parameter an IndirectParameterRefEntry can choose), which \
             is no value of the packet where it is left out. Counting \
             values back over such an entry as a packet is decoded is not \
             yet supported, though the document is valid: read instance 0, \
             or a value the packet always holds",
            l.get(recs).name
        ));
    }
    // The values read in turn from instance 0, the one at `z` in
    // `found`: toward the earlier from the latest, toward the later from
    // the first, while the one before may be left out.
    let pick = |z: usize| -> Pick {
        let order: Vec<Shared<Local>> = if z == 0 {
            found.iter().map(|l| **l).collect()
        } else {
            found.iter().rev().map(|l| **l).collect()
        };
        let mut rest = Vec::new();
        let mut at = order[0];
        for next in &order[1..] {
            if !optional(&at) {
                break;
            }
            rest.push(*next);
            at = *next;
        }
        (order[0], rest)
    };
    // Where instance 0 is in `found`, or why instance-zero refuses it.
    let zero = if len > 1 && res.is("instance-zero", "reject") {
        let holds = if found.iter().any(|l| optional(l)) {
            format!("may hold up to {len} times")
        } else {
            format!("holds {len} times")
        };
        Err(format!(
            "instance 0 of {key}, which the packet {holds} before it, is \
             the last of them by one reading and the first by another \
             (contradictory 28)"
        ))
    } else if res.is("instance-zero", "first-in-packet") {
        Ok(len - 1)
    } else {
        Ok(0)
    };
    if instance == 0 {
        return match zero {
            Ok(z) => Ok(Some(pick(z))),
            Err(what) => {
                crate::resolve::rejected("instance-zero", where_, &what)
            }
        };
    }
    // The value -n is, n before instance 0, if the packet holds it.
    let z = match zero {
        Ok(z) => z,
        Err(what) => {
            return crate::resolve::rejected("instance-zero", where_, &what)
        }
    };
    match z.checked_add(back).filter(|i| *i < len) {
        Some(i) => Ok(Some((*found[i], Vec::new()))),
        None => unsupported(format!(
            "{where_}: instance {instance} of {key}, {back} before \
             instance 0. The packet holds {key} {} before the reference, \
             and --resolve-open instance-zero:{} puts instance 0 at the {} \
             of them, so none comes {back} before it",
            times(len),
            res.get("instance-zero"),
            if z == 0 { "latest" } else { "first" },
        )),
    }
}

/// Reads bytes from hexadecimal as Python's `bytes.fromhex` does: pairs of
/// digits, with space allowed between them.
///
/// # Arguments
///
/// * `s` - The text.
///
/// # Returns
///
/// The bytes, or `None` if the text isn't hexadecimal.
fn from_hex(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let cs: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        if cs[i].is_whitespace() {
            i += 1;
            continue;
        }
        let hi = cs.get(i)?.to_digit(16)?;
        let lo = cs.get(i + 1)?.to_digit(16)?;
        out.push((hi * 16 + lo) as u8);
        i += 2;
    }
    Some(out)
}

/// Converts a value written in the document to one of a type.
///
/// XTCE gives each kind's form: an integer is an xs:integer (base 10), an
/// enumeration one of its labels, a boolean an xs:boolean, a relative time
/// an xs:duration and an absolute time an xs:dateTime; and the value "must
/// be within the ValidRange specified for the type" (XTCE 1.3 schema, line
/// 1364). An enumeration may
/// also be one of its values, as the Green Book's examples have it, and a
/// boolean one of its strings, which XTCE's initial values use. A time may
/// also be a number of seconds.
///
/// # Arguments
///
/// * `vt`     - The type.
/// * `text`   - The value as written.
/// * `raw`    - Whether it is a raw value, which is an integer.
/// * `where_` - Where it is written, for error messages.
/// * `vx`     - The leap seconds and resolutions a value is read with.
///
/// # Returns
///
/// An int, float, bool, string or bytes: an enumeration's label as its
/// value, a boolean's strings as true and false, a time as seconds and
/// binary data from hexadecimal.
///
/// # Errors
///
/// Unsupported, if the value isn't in its type's form, is outside what its
/// encoding holds or its ValidRange, or the type is an array or aggregate,
/// or it is of an enumerated type and names none of its labels; and,
/// under `--resolve-open double-overflow:reject`, the default, if
/// it is a float too large for a double.
pub fn literal(
    vt: &VType,
    text: &str,
    raw: bool,
    where_: &str,
    vx: ValueRules<'_>,
) -> Result<Lit> {
    let s = tcsxtce::numtext::xml_trim(text);
    if vt.kind == "array" || vt.kind == "aggregate" {
        return invalid(format!(
            "{where_}: value {} for {} type {}",
            repr(text),
            vt.kind,
            vt.key
        ));
    }
    let bad = || -> Result<Lit> {
        invalid(format!(
            "{where_}: value {} does not fit {} type {}",
            repr(text),
            vt.kind,
            vt.key
        ))
    };
    if raw && !raw_is_value(vt, vx.resolve) {
        let form = raw_form(vt, &vt.key, where_)?;
        return raw_literal(vt, &form, text, where_, vx.resolve);
    }
    if vt.kind == "int" {
        let Some(v) = xs_integer(s, where_)? else {
            return bad();
        };
        let (lo, hi) = value_range(vt);
        if v < lo || v > hi {
            return outside(vt, text, where_);
        }
        check_valid(vt, &Num::Int(v.clone()), text, where_)?;
        return Ok(Lit::Int(v));
    }
    match vt.kind.as_str() {
        "float" => {
            // XTCE gives a time's value as an xs:duration or an
            // xs:dateTime, never as a number.
            let time = is_time(vt);
            let v = match time_literal(vt, s, text, where_, vx)? {
                Some(v) => v,
                None if time => return bad(),
                None => match super::xs_double(s, vx.resolve, where_)? {
                    Some(v) => v,
                    None => return not_double(text, &vt.key, where_),
                },
            };
            check_valid(vt, &Num::Float(v), text, where_)?;
            Ok(Lit::Float(v))
        }
        "enum" => {
            // A label, as the schema gives an enumeration's value in every
            // place one is written, though one of the Element
            // Description's examples writes a number (contradictory 10).
            // Here, where only the schema's documentation says so, a
            // value that is no label is refused as unsupported; an
            // initialValue, where an appinfo makes it a rule, is refused
            // as invalid before it reaches here (see [`scalar_initial`]).
            match vt.labels.iter().find(|l| l.label == s) {
                Some(l) => Ok(Lit::Int(l.value.into())),
                None => unsupported(not_a_label(vt, text, where_)),
            }
        }
        "bool" => {
            // xs:boolean, or the type's own strings, as where the value is
            // written says (ambiguous 8).
            let xs = match s {
                "true" | "1" => Some(true),
                "false" | "0" => Some(false),
                _ => None,
            };
            let own = (s == vt.one_string)
                .then_some(true)
                .or((s == vt.zero_string).then_some(false));
            match vx.bools {
                BoolForm::XsBoolean => xs.map_or_else(
                    || {
                        unsupported(format!(
                            "{where_}: value {} of boolean type {} is no \
                             xs:boolean, which is how the XTCE schema writes \
                             a boolean here (ambiguous 8): write true or 1, \
                             false or 0{}",
                            repr(text),
                            vt.key,
                            if own.is_some() {
                                ", rather than one of the type's strings"
                            } else {
                                ""
                            }
                        ))
                    },
                    |v| Ok(Lit::Bool(v)),
                ),
                BoolForm::TypeStrings => match own {
                    Some(v) => Ok(Lit::Bool(v)),
                    None => type_string_literal(vt, text, where_),
                },
                BoolForm::Open => open_bool_literal(vt, s, text, where_, vx),
            }
        }
        "string" => Ok(Lit::Str(text.to_string())),
        _ => from_hex(s).map_or_else(bad, |b| Ok(Lit::Bytes(b))),
    }
}

/// Refuses a boolean type's own initialValue that is neither of the
/// type's strings, as the schema's rule says the value "must match either
/// the oneStringValue or the zeroStringValue" (XTCE 1.3 schema, line
/// 3404). A type that gives no strings has the schema's defaults, `True`
/// and `False` (contradictory 39).
///
/// # Arguments
///
/// * `vt`     - The boolean type.
/// * `text`   - The value as written.
/// * `where_` - Where it is written, for error messages.
///
/// # Returns
///
/// Never a value: the value is neither string.
///
/// # Errors
///
/// Invalid, always.
fn type_string_literal(vt: &VType, text: &str, where_: &str) -> Result<Lit> {
    invalid(format!(
        "{where_}: value {} of boolean type {} is neither of its strings, \
         {} and {}, which the XTCE schema says a boolean type's \
         initialValue must match",
        repr(text),
        vt.key,
        repr(&vt.one_string),
        repr(&vt.zero_string)
    ))
}

/// Reads a boolean value written where XTCE gives no form, a Member's
/// initialValue, as `--resolve-open boolean-values` says (ambiguous 8):
/// refused where it is in one form, an xs:boolean or one of the type's
/// strings, and not the other, or the two give it different values; or
/// taken in either form, the type's strings first.
///
/// # Arguments
///
/// * `vt`     - The boolean type.
/// * `s`      - The value, stripped.
/// * `text`   - The value as written.
/// * `where_` - Where it is written, for error messages.
/// * `vx`     - The rules values are read with.
///
/// # Returns
///
/// The value.
///
/// # Errors
///
/// Unsupported, under `boolean-values:reject` as above; Invalid, for a
/// value in neither form.
fn open_bool_literal(
    vt: &VType,
    s: &str,
    text: &str,
    where_: &str,
    vx: ValueRules<'_>,
) -> Result<Lit> {
    let xs = match s {
        "true" | "1" => Some(true),
        "false" | "0" => Some(false),
        _ => None,
    };
    let own = (s == vt.one_string)
        .then_some(true)
        .or((s == vt.zero_string).then_some(false));
    if (xs.is_some() || own.is_some())
        && xs != own
        && vx.resolve.is("boolean-values", "reject")
    {
        let form = |v: Option<bool>| match v {
            Some(true) => "true",
            Some(false) => "false",
            None => "not a value",
        };
        return crate::resolve::rejected(
            "boolean-values",
            where_,
            &format!(
                "value {} of boolean type {}, whose strings are {} and {}, \
                 is {} as an xs:boolean and {} as one of the type's \
                 strings, and XTCE doesn't say which form a Member's \
                 initialValue takes (ambiguous 8)",
                repr(text),
                vt.key,
                repr(&vt.one_string),
                repr(&vt.zero_string),
                form(xs),
                form(own)
            ),
        );
    }
    if let Some(v) = own.or(xs) {
        return Ok(Lit::Bool(v));
    }
    invalid(format!(
        "{where_}: value {} of boolean type {} is neither an xs:boolean nor \
         one of its strings, {} and {}",
        repr(text),
        vt.key,
        repr(&vt.one_string),
        repr(&vt.zero_string)
    ))
}

/// Cuts an integer outside what its field holds to the field's least
/// significant bits, read as the field's encoding reads them, as the
/// schema's ComparisonType annotation says (contradictory 11).
///
/// # Arguments
///
/// * `vt`     - The field's type.
/// * `text`   - The value as written.
/// * `where_` - Where it is written, for the message.
///
/// # Returns
///
/// The cut value, written in base 10; None if the type isn't an integer
/// of binary encoding, the value isn't an integer, or it fits.
///
/// # Errors
///
/// As [`xs_integer`]'s.
fn truncated(vt: &VType, text: &str, where_: &str) -> Result<Option<String>> {
    let Encoding::Int(e) = &vt.enc else {
        return Ok(None);
    };
    if e.bcd() {
        return Ok(None);
    }
    let Some(v) = xs_integer(text.trim(), where_)? else {
        return Ok(None);
    };
    let (lo, hi) = int_range(e);
    if lo <= v && v <= hi {
        return Ok(None);
    }
    let one = BigInt::from(1);
    let size: BigInt = &one << (e.bits as u32);
    let half: BigInt = &one << (e.bits as u32 - 1);
    // The bits the field holds, as an unsigned number.
    let m = ((v % &size) + &size) % &size;
    let cut = if !e.signed() || m < half {
        m
    } else {
        match e.encoding.as_str() {
            "twosComplement" => m - size,
            "onesComplement" => m - (size - one),
            _ => -(m - half),
        }
    };
    Ok(Some(cut.to_string()))
}

/// Refuses a value that should be an `xs:double` and isn't one.
///
/// # Arguments
///
/// * `text`   - The value as written.
/// * `key`    - The type's name.
/// * `where_` - Where it is written.
///
/// # Returns
///
/// Never.
///
/// # Errors
///
/// Invalid, saying what was found, where, and the form expected.
fn not_double<T>(text: &str, key: &str, where_: &str) -> Result<T> {
    invalid(format!(
        "{where_}: value {} for type {key} is not a number in {}; \
         write it in that form",
        repr(text),
        tcsxtce::numtext::DOUBLE_FORM
    ))
}

/// Refuses a value outside what a type's encoding holds.
///
/// # Arguments
///
/// * `vt`     - The type.
/// * `text`   - The value as written.
/// * `where_` - Where it is written, for the message.
///
/// # Returns
///
/// Never a value: it is always the error.
///
/// # Errors
///
/// Invalid, always.
fn outside<T>(vt: &VType, text: &str, where_: &str) -> Result<T> {
    invalid(format!(
        "{where_}: value {} is outside what the encoding of type {} holds",
        repr(text),
        vt.key
    ))
}

/// How a comparison with `useCalibratedValue` false reads a value: its
/// raw value is what its encoding holds, before any calibrator.
#[derive(Debug, Clone)]
pub(crate) enum RawForm {
    /// The value held is the raw value itself: an uncalibrated integer
    /// or enumeration on an integer encoding, an uncalibrated float on a
    /// float encoding, a string held as text and binary data.
    Held,
    /// A boolean held as text, whose raw value is its `oneStringValue`
    /// when true and its `zeroStringValue` when false.
    Text,
    /// A string held as binary data, whose raw value is its UTF-8 bytes.
    Bytes,
    /// A raw value that differs from the value held, which decoding and
    /// encoding keep beside it: of a calibrated integer or float, a float
    /// on an integer encoding, or a boolean on one. The type is the raw
    /// value's (see [`VType::raw_type`]).
    Kept(Arc<VType>),
}

/// Says whether a type is a time's: seconds, written in the document as
/// an xs:duration or an xs:dateTime.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// Whether it is.
fn is_time(vt: &VType) -> bool {
    vt.doc.starts_with("relative time, seconds ")
        || vt.doc.starts_with("absolute time, seconds ")
}

/// Says whether a value's raw value is the value itself, read as its
/// calibrated value is: a number held as text under `raw-text:number`
/// (undefined 19), which no calibrator changes.
///
/// # Arguments
///
/// * `vt`      - The value's type.
/// * `resolve` - How each issue XTCE leaves open is resolved.
///
/// # Returns
///
/// Whether it is.
pub(crate) fn raw_is_value(vt: &VType, resolve: &Resolutions) -> bool {
    matches!(vt.enc, Encoding::String(_))
        && matches!(vt.kind.as_str(), "int" | "float")
        && resolve.is("raw-text", "number")
}

/// Says how a comparison with `useCalibratedValue` false reads a value.
///
/// # Arguments
///
/// * `vt`     - The value's type.
/// * `pkey`   - The value's name, for the message.
/// * `where_` - What compares it, for the message.
///
/// # Returns
///
/// The form of its raw value.
///
/// # Errors
///
/// Unsupported, for a raw value tcs-xtce doesn't keep: one of an
/// aggregate or array as a whole.
pub(crate) fn raw_form(
    vt: &VType,
    pkey: &str,
    where_: &str,
) -> Result<RawForm> {
    let kind = vt.kind.as_str();
    let plain = vt.calibrator.is_none();
    match &vt.enc {
        Encoding::Int(_) if plain && matches!(kind, "int" | "enum") => {
            Ok(RawForm::Held)
        }
        Encoding::Float(_) if plain && kind == "float" => Ok(RawForm::Held),
        Encoding::Int(_) | Encoding::Float(_) => Ok(RawForm::Kept(Arc::new(
            vt.raw_type().expect("an integer or float encoding"),
        ))),
        // XTCE doesn't say whether the raw value of a number held as text
        // (number-text:decimal-text) is its text or its number (undefined 19).
        Encoding::String(_) if matches!(kind, "int" | "float") => {
            crate::resolve::rejected(
                "raw-text",
                where_,
                &format!(
                    "the raw value of {pkey}, a number held as text, \
                 which XTCE doesn't say is the text or the number it reads \
                 as (undefined 19); use its calibrated value, which is the \
                 number"
                ),
            )
        }
        Encoding::String(_) if kind == "bool" => Ok(RawForm::Text),
        Encoding::Binary(_) if kind == "string" => Ok(RawForm::Bytes),
        Encoding::String(_) | Encoding::Binary(_) => Ok(RawForm::Held),
        Encoding::Xform(_) => Ok(RawForm::Kept(Arc::new(
            vt.raw_type().expect("data a transform decodes"),
        ))),
        _ => unsupported(format!(
            "{where_}: raw comparison on {kind} parameter {pkey}, whose raw \
             value tcs-xtce doesn't keep"
        )),
    }
}

/// Reads a value written in the document as a raw value, in the form the
/// raw value's encoding gives, as the Element Description (3.4.3.2.6)
/// says: "the value should be converted to the ParameterType's
/// DataEncoding data type": an integer encoding's value is an
/// xs:integer, in base 10; a float encoding's an xs:double; a string
/// encoding's the string itself (a boolean's `oneStringValue` or
/// `zeroStringValue`); and binary data's an xs:hexBinary.
///
/// # Arguments
///
/// * `vt`      - The value's type.
/// * `form`    - How its raw value is read.
/// * `text`    - The value as written.
/// * `where_`  - Where it is written, for error messages.
/// * `resolve` - The resolutions of the issues XTCE leaves open.
///
/// # Returns
///
/// The value: an int or float for a raw value of an integer or float
/// encoding, a boolean for a boolean held as text, a string for a string
/// and bytes for binary data.
///
/// # Errors
///
/// Invalid, if the value isn't in its encoding's form or is outside what
/// the encoding holds; a boolean's text must be one of its two strings,
/// and a string's bytes UTF-8, as no other decodes; an integer must be in
/// base 10, as [`xs_integer`] reads it. Unsupported, under
/// `--resolve-open double-overflow:reject`, for a float too large for a
/// double.
pub(crate) fn raw_literal(
    vt: &VType,
    form: &RawForm,
    text: &str,
    where_: &str,
    resolve: &crate::resolve::Resolutions,
) -> Result<Lit> {
    let s = tcsxtce::numtext::xml_trim(text);
    let bad = || -> Result<Lit> {
        invalid(format!(
            "{where_}: value {} does not fit the raw value of {} type {}",
            repr(text),
            vt.kind,
            vt.key
        ))
    };
    let rt = match form {
        RawForm::Kept(t) => t.as_ref(),
        RawForm::Held => vt,
        RawForm::Text => {
            return if text == vt.one_string {
                Ok(Lit::Bool(true))
            } else if text == vt.zero_string {
                Ok(Lit::Bool(false))
            } else {
                bad()
            };
        }
        RawForm::Bytes => {
            return match from_hex(s).map(String::from_utf8) {
                Some(Ok(t)) => Ok(Lit::Str(t)),
                _ => bad(),
            };
        }
    };
    match &rt.enc {
        Encoding::Int(e) => {
            let Some(v) = xs_integer(s, where_)? else {
                return bad();
            };
            let (lo, hi) = int_range(e);
            if v < lo || v > hi {
                return outside(vt, text, where_);
            }
            Ok(Lit::Int(v))
        }
        Encoding::Float(_) => super::xs_double(s, resolve, where_)?
            .map_or_else(
                || not_double(text, &vt.key, where_),
                |v| Ok(Lit::Float(v)),
            ),
        Encoding::String(_) => Ok(Lit::Str(text.to_string())),
        _ => from_hex(s).map_or_else(bad, |b| Ok(Lit::Bytes(b))),
    }
}

/// The escapes of C that a string's initialValue may have, and what each
/// stands for.
const C_ESCAPES: [(char, char); 12] = [
    ('n', '\n'),
    ('t', '\t'),
    ('r', '\r'),
    ('"', '"'),
    ('\\', '\\'),
    ('\'', '\''),
    ('a', '\u{7}'),
    ('b', '\u{8}'),
    ('f', '\u{c}'),
    ('v', '\u{b}'),
    ('?', '?'),
    ('0', '\0'),
];

/// The edition and clause of the C standard whose universal character
/// names `\u` and `\U` are read as, for messages.
const C_UCN: &str = "ISO/IEC 9899:2024, 6.4.3";

/// Reads a universal character name, `\u` and four hexadecimal digits or
/// `\U` and eight, as C reads one (ISO/IEC 9899:2024, 6.4.3), its
/// backslash and letter read already. In a string literal C refuses only
/// a value in the surrogate range D800 to DFFF, or above 10FFFF; its
/// refusal of control characters and the basic character set applies
/// outside character constants and string literals only.
///
/// # Arguments
///
/// * `it`     - The rest of the value, just after the `u` or `U`.
/// * `letter` - `u` or `U`.
/// * `text`   - The whole value as written, for the message.
/// * `where_` - What has it, for the message.
/// * `all`    - Whether `--resolve-open string-escapes:full-escapes` is
///              given, so the message may offer `\U`.
///
/// # Returns
///
/// The character it names.
///
/// # Errors
///
/// Invalid, if it hasn't exactly as many hexadecimal digits as C's form
/// has, or names a value C refuses.
fn universal_char(
    it: &mut std::iter::Peekable<std::str::Chars<'_>>,
    letter: char,
    text: &str,
    where_: &str,
    all: bool,
) -> Result<char> {
    let (n, words, example) = if letter == 'u' {
        (4, "four", r"\u00e9 for é")
    } else {
        (8, "eight", r"\U0001F600 for 😀")
    };
    let mut digits = String::new();
    while digits.len() < n && it.peek().is_some_and(char::is_ascii_hexdigit) {
        digits.push(it.next().expect("a digit"));
    }
    if digits.len() < n {
        let after = match it.peek() {
            Some(c) => format!("before {}", repr(&c.to_string())),
            None => "at the end of the value".to_string(),
        };
        return invalid(format!(
            "{where_}: value {} has an escape, \\{letter}{digits}, with {} \
             hexadecimal digit{} {after}, where \\{letter} takes exactly \
             {words}, as a universal character name in C does ({C_UCN}): \
             write {words} digits, with leading zeros, such as {example}",
            repr(text),
            digits.len(),
            if digits.len() == 1 { "" } else { "s" },
        ));
    }
    let v = u32::from_str_radix(&digits, 16).expect("hexadecimal digits");
    if (0xd800..=0xdfff).contains(&v) {
        let instead = if all {
            r"or its \U escape, such as \U0001F600"
        } else {
            "or, with \x02--resolve-open string-escapes:full-escapes, its \
             \\U escape, such as \\U0001F600"
        };
        return invalid(format!(
            "{where_}: value {} has an escape, \\{letter}{digits}, naming \
             {v:04X}, a surrogate code point (D800 to DFFF), which C \
             refuses in a universal character name ({C_UCN}) since it \
             isn't a character; for a character above FFFF, which UTF-16 \
             writes as two surrogates, write the character itself, \
             {instead}",
            repr(text),
        ));
    }
    match char::from_u32(v) {
        Some(c) => Ok(c),
        None => invalid(format!(
            "{where_}: value {} has an escape, \\{letter}{digits}, naming \
             {v:X}, above 10FFFF, the last code point of ISO/IEC 10646, \
             which C refuses in a universal character name ({C_UCN}): \
             check the digits",
            repr(text),
        )),
    }
}

/// Reads C's escapes in a string's initialValue, which the XTCE 1.3
/// schema (line 3757) says may hold escape sequences in C's style, with
/// `\n`, `\t`, `\"` and `\\` as examples (undefined 23), and in which
/// 660.1-G-2 says `\u` gives a Unicode character (contradictory 41). It
/// reads C's simple escapes, `\0` and `\u`, read as C reads a universal
/// character name; or with `--resolve-open string-escapes:full-escapes`
/// all of C's, octal and hexadecimal escapes giving code units of the
/// string's character set, as in C, and `\U` a character.
///
/// # Arguments
///
/// * `text`    - The value as written.
/// * `where_`  - What has it, for the message.
/// * `charset` - The string's character set.
/// * `all`     - Whether to read all of C's escapes.
///
/// # Returns
///
/// The string.
///
/// # Errors
///
/// Unsupported, for an escape not read; Invalid, for one malformed, or
/// code units that aren't text in the character set.
fn c_unescape(
    text: &str,
    where_: &str,
    charset: &str,
    all: bool,
) -> Result<String> {
    let mut out = String::new();
    // Code units read from octal and hexadecimal escapes in a row.
    let mut units: Vec<u32> = Vec::new();
    let bad = |what: &str| -> Result<String> {
        invalid(format!(
            "{where_}: value {} has {what}; write the escape as C does",
            repr(text)
        ))
    };
    let mut it = text.chars().peekable();
    loop {
        let c = it.next();
        // Escapes giving code units continue a run; anything else ends it.
        let unit_escape = c == Some('\\')
            && all
            && it.peek().is_some_and(|n| n.is_digit(8) || *n == 'x');
        if !unit_escape && !units.is_empty() {
            match crate::text::decode_units(&units, charset) {
                Some(t) => out.push_str(&t),
                None => {
                    return bad(&format!(
                        "code units {units:x?} from escapes that aren't \
                         {charset} text"
                    ))
                }
            }
            units.clear();
        }
        let Some(c) = c else { break };
        if c != '\\' {
            out.push(c);
            continue;
        }
        if unit_escape {
            let (radix, most) = if it.peek() == Some(&'x') {
                it.next();
                (16, usize::MAX)
            } else {
                (8, 3)
            };
            let mut digits = String::new();
            while digits.len() < most
                && it.peek().is_some_and(|d| d.is_digit(radix))
            {
                digits.push(it.next().expect("a digit"));
            }
            let cap = 8 * crate::text::code_unit(charset) as u32;
            match u64::from_str_radix(&digits, radix) {
                Ok(u) if u >> cap == 0 => units.push(u as u32),
                _ => {
                    return bad(&format!(
                        "an escape, \\{}{digits}, that isn't one {cap}-bit \
                         {charset} code unit",
                        if radix == 16 { "x" } else { "" }
                    ))
                }
            }
            continue;
        }
        let nxt = it.next();
        // The Green Book settles that \u is an escape; its form is C's
        // universal character name (undefined 23, contradictory 41).
        if nxt == Some('u') || (all && nxt == Some('U')) {
            let letter = nxt.expect("u or U");
            out.push(universal_char(&mut it, letter, text, where_, all)?);
            continue;
        }
        let got = nxt.and_then(|n| C_ESCAPES.iter().find(|e| e.0 == n));
        let octal =
            nxt == Some('0') && it.peek().is_some_and(|d| d.is_ascii_digit());
        match got {
            Some(e) if !octal => out.push(e.1),
            _ => {
                return unsupported(format!(
                    "{where_}: value {} has an escape, \\{}, that tcs-xtce \
                     doesn't read; \x02--resolve-open \
                     string-escapes:full-escapes reads C's octal, \
                     hexadecimal and \\U escapes",
                    repr(text),
                    nxt.map(String::from).unwrap_or_default()
                ))
            }
        }
    }
    Ok(out)
}

/// Says in words which code points a SizeRangeInCharacters allows.
///
/// # Arguments
///
/// * `lo` - The least.
/// * `hi` - The most; `i64::MAX` for no most.
///
/// # Returns
///
/// The words, such as "code points 32 to 126".
pub(crate) fn code_points_text(lo: i64, hi: i64) -> String {
    if hi == i64::MAX {
        format!("code points {lo} or more")
    } else {
        format!("code points {lo} to {hi}")
    }
}

/// Words the refusal of a value of an enumerated type that names none of
/// its labels, such as a number (contradictory 10): XTCE gives such a
/// value as one of the type's labels.
///
/// # Arguments
///
/// * `vt`     - The enumerated type.
/// * `text`   - The value, as written.
/// * `where_` - Where it is written.
///
/// # Returns
///
/// The message: what was found and where, that it names no label of the
/// type, and the label to write: the one whose value the text spells,
/// if there is one, or else the type's first.
pub(crate) fn not_a_label(vt: &VType, text: &str, where_: &str) -> String {
    let s = tcsxtce::numtext::xml_trim(text);
    let spelled = s.parse::<i64>().ok().and_then(|n| {
        vt.labels.iter().find(|l| l.value <= n && n <= l.max_value)
    });
    let fix = match (spelled, vt.labels.first()) {
        (Some(l), _) => format!(
            "; to give the value {s}, write its label {}",
            repr(&l.label)
        ),
        (None, Some(l)) => {
            format!("; write one of its labels, such as {}", repr(&l.label))
        }
        (None, None) => String::new(),
    };
    format!(
        "{where_}: value {} names no label of enumerated type {}, and XTCE \
         gives a value of an enumerated type as one of its labels, never \
         as a number (contradictory 10){fix}",
        repr(text),
        vt.key
    )
}

/// Reads an initialValue, the value a field starts with, in the forms
/// `literal` reads. A string may have C's escapes, as XTCE says, and must
/// fit its field; binary data is fitted to its fixed size, its extra bits
/// "truncated from the MSB (leftmost)", and a shorter value padded with
/// zeros at the front, which leave its number unchanged (incomplete 2).
/// Binary data whose size another value gives is kept whole, under
/// `--resolve-open initial-binary-size:current`, for [`super::fit`] to
/// fit where that value is known.
///
/// # Arguments
///
/// * `vt`     - The type of the value.
/// * `value`  - The initialValue.
/// * `where_` - What has it, for error messages.
/// * `vx`     - The leap seconds and resolutions a value is read with.
///
/// # Returns
///
/// The value, as `literal` gives it.
///
/// # Errors
///
/// Unsupported, if it isn't a valid value of the type, or it is of
/// transformed binary data; Invalid, if it is of an enumerated type and
/// names none of its labels, or of binary data whose size another value
/// gives, as `--resolve-open initial-binary-size:reject` says; and as
/// [`super::json::compound_initial`]'s for an array or an aggregate.
pub(crate) fn initial(
    vt: &VType,
    value: InitialValue<'_>,
    where_: &str,
    vx: ValueRules<'_>,
) -> Result<Lit> {
    let here = format!("{where_}'s initialValue");
    if vt.kind == "array" || vt.kind == "aggregate" {
        let InitialValue::Text(text) = value else {
            unreachable!("an array's or aggregate's initialValue is text")
        };
        // The type's own, read already for a parameter's, argument's or
        // member's, gives the members the JSON leaves out; for the
        // type's, which is being read, it is None.
        return super::json::compound_initial(
            vt,
            text,
            vt.initial.as_ref(),
            where_,
            vx,
        );
    }
    scalar_initial(vt, value, where_, &here, vx)
}

/// Reads a value of a type from text in the form a document's
/// initialValue gives it, as [`initial`] reads one, for a value a program
/// gives while it runs: XTCE's own text for a scalar, and JSON for an
/// array or an aggregate, whose members the JSON leaves out start with
/// the type's own initialValue.
///
/// # Arguments
///
/// * `vt`   - The type of the value.
/// * `text` - The text.
/// * `here` - Names the value, for error messages.
/// * `vx`   - The leap seconds and resolutions a value is read with.
///
/// # Returns
///
/// The value, as [`initial`] gives it.
///
/// # Errors
///
/// As [`initial`]'s.
pub(crate) fn value_text(
    vt: &VType,
    text: &str,
    here: &str,
    vx: ValueRules<'_>,
) -> Result<Lit> {
    if vt.kind == "array" || vt.kind == "aggregate" {
        return super::json::compound_value(
            vt,
            text,
            vt.initial.as_ref(),
            here,
            vx,
        );
    }
    scalar_initial(vt, InitialValue::Text(text), here, here, vx)
}

/// Reads the initialValue of a type that isn't an array or an aggregate,
/// as [`initial`] does.
///
/// # Arguments
///
/// * `vt`     - The type of the value.
/// * `value`  - The initialValue.
/// * `where_` - What has it, for error messages.
/// * `here`   - Names the value itself, for error messages.
/// * `vx`     - The leap seconds and resolutions a value is read with.
///
/// # Returns
///
/// The value, as `literal` gives it.
///
/// # Errors
///
/// As [`initial`]'s.
pub(crate) fn scalar_initial(
    vt: &VType,
    value: InitialValue<'_>,
    where_: &str,
    here: &str,
    vx: ValueRules<'_>,
) -> Result<Lit> {
    let text = match value {
        InitialValue::Float(v) => {
            check_valid(vt, &Num::Float(v), &crate::pyfmt::g(v), here)?;
            return Ok(Lit::Float(v));
        }
        InitialValue::Int(v) => v.to_string(),
        InitialValue::Text(t) => t.to_string(),
    };
    // An initialValue of an enumerated type is one of its labels, which
    // the schema's appinfo makes a rule of validity: on a Parameter's and
    // an Argument's initialValue, "The value type must match" its type
    // (XTCE 1.3 schema, lines 1107 and 1692), on an aggregate Member's
    // the same (line 3681), and on an EnumeratedDataType's, "Label must
    // be in the enumeration list to be valid" (lines 3490 and 3513).
    if vt.kind == "enum"
        && !vt
            .labels
            .iter()
            .any(|l| l.label == tcsxtce::numtext::xml_trim(&text))
    {
        return invalid(not_a_label(vt, &text, here));
    }
    if vt.kind == "string" {
        let charset = match &vt.enc {
            Encoding::String(e) => e.charset.as_str(),
            _ => "UTF-8",
        };
        let all = vx.resolve.is("string-escapes", "full-escapes");
        let s = c_unescape(&text, here, charset, all)?;
        return string_initial(vt, &s, here);
    }
    if vt.kind == "binary" {
        let n = match &vt.enc {
            Encoding::Binary(e) if e.dyn_.is_none() => e.bytes() as usize,
            Encoding::Binary(e) => {
                let d = e.dyn_.as_ref().expect("a size another value gives");
                if vx.resolve.is(super::fit::BINARY_ISSUE, "reject") {
                    return crate::resolve::rejected(
                        super::fit::BINARY_ISSUE,
                        here,
                        &format!(
                            "an initialValue of binary type {}, whose size \
                             {} gives, where XTCE says only that extra bits \
                             are truncated from the most significant end, \
                             not what size to fit it to when the size \
                             varies (incomplete 1)",
                            vt.key,
                            repr(&d.name)
                        ),
                    );
                }
                // Kept whole: it is fitted where the value that gives its
                // size is known (see super::fit).
                return literal(vt, &text, false, here, vx);
            }
            _ => {
                return unsupported(format!(
                    "{where_}: an initialValue of binary data whose size \
                     varies"
                ))
            }
        };
        let Lit::Bytes(v) = literal(vt, &text, false, here, vx)? else {
            unreachable!("binary data's literal is bytes")
        };
        // Extra bits are truncated from the most significant end, as the
        // schema says, down to the field's bits, and a shorter value is
        // padded with zeros there (incomplete 2).
        let mut out = if v.len() < n {
            let mut out = vec![0; n - v.len()];
            out.extend_from_slice(&v);
            out
        } else {
            v[v.len() - n..].to_vec()
        };
        if let (Encoding::Binary(e), Some(b)) = (&vt.enc, out.first_mut()) {
            if e.partial() {
                *b &= (1u8 << (e.bits % 8)) - 1;
            }
        }
        return Ok(Lit::Bytes(out));
    }
    literal(vt, &text, false, here, vx)
}

/// Checks a string initialValue, its escapes read, against its type: it
/// must fit its field, have only characters whose code points the type's
/// SizeRangeInCharacters allows, and match its restrictionPattern.
///
/// # Arguments
///
/// * `vt`   - The string type.
/// * `s`    - The string.
/// * `here` - Names the initialValue, for error messages.
///
/// # Returns
///
/// The string.
///
/// # Errors
///
/// Invalid, if it has a character its character set can't hold, doesn't
/// fit, has a character outside the code points the type allows, or
/// doesn't match the pattern.
pub(crate) fn string_initial(vt: &VType, s: &str, here: &str) -> Result<Lit> {
    let charset = match &vt.enc {
        Encoding::String(e) => e.charset.as_str(),
        _ => "UTF-8",
    };
    let bytes = crate::text::encode_text(s, charset);
    if bytes.is_none() {
        // C leaves a character its execution character set lacks to the
        // implementation (ISO/IEC 9899:2024, 6.4.5); the string's set
        // can't hold it, so it is refused, as it is when written itself.
        let c = s
            .chars()
            .find(|c| {
                crate::text::encode_text(&c.to_string(), charset).is_none()
            })
            .expect("a character the set can't hold");
        return invalid(format!(
            "{here}: value {} has a character, {} (U+{:04X}), that type \
             {}'s character set, {charset}, can't hold: give one whose \
             characters are all in {charset}, or encode the type in a set \
             that has it, such as UTF-8",
            repr(s),
            repr(&c.to_string()),
            c as u32,
            vt.key
        ));
    }
    let fits =
        bytes.is_some_and(|b| b.len() as i64 <= crate::text::wire_cap(vt));
    if !fits {
        return invalid(format!(
            "{here}: value {} does not fit the field of type {}",
            repr(s),
            vt.key
        ));
    }
    if let Some((lo, hi)) = vt.code_points {
        if let Some(c) = s.chars().find(|&c| !(lo..=hi).contains(&(c as i64))) {
            return invalid(format!(
                "{here}: value {} has the character {} (U+{:04X}, code \
                 point {}), outside the {} that type {}'s \
                 SizeRangeInCharacters allows: give one whose characters \
                 are all in that range",
                repr(s),
                repr(&c.to_string()),
                c as u32,
                c as u32,
                code_points_text(lo, hi),
                vt.key
            ));
        }
    }
    if let Some(d) = &vt.pattern {
        if !crate::packet::dfa_accepts(
            &d.starts,
            &d.trans,
            &d.accept,
            s.as_bytes(),
        ) {
            return invalid(format!(
                "{here}: value {} doesn't match type {}'s restrictionPattern \
                 {}: give one that matches it",
                repr(s),
                vt.key,
                repr(&d.pattern)
            ));
        }
    }
    Ok(Lit::Str(s.to_string()))
}

/// Reads an integer as a document writes one where XTCE 1.3 says it is
/// in "base 10 form": an xs:integer, base 10 digits with an optional
/// sign. That is a comparison's value (XTCE 1.3 schema, ComparisonType,
/// line 4686, whose `value` is "integer=xs:integer", line 4697) and a
/// parameter's, an argument's or a member's initialValue (line 3680).
/// XTCE 1.2 allowed a `0x`, `0o` or `0b` prefix in a comparison's value
/// (1.2 schema, line 4412; contradictory 46), which XTCE 1.3 took away:
/// such a value is invalid in an XTCE 1.3 document, and one in an XTCE
/// 1.2 document is read as `--resolve-open integer-prefix-12` says when
/// the document is converted to XTCE 1.3, before it gets here. An XTCE
/// `FixedIntegerValueType`, which still takes the prefixes, is read
/// elsewhere (see `idle_pattern` in containers.rs).
///
/// # Arguments
///
/// * `s`      - The text, stripped.
/// * `where_` - Where it is written, for the message.
///
/// # Returns
///
/// Its value, or `None` if it isn't one.
///
/// # Errors
///
/// Invalid, for an integer with a `0x`, `0o` or `0b` prefix.
fn xs_integer(s: &str, where_: &str) -> Result<Option<BigInt>> {
    if let Some((radix, v)) = prefixed_integer(s) {
        let base = match radix {
            16 => "hexadecimal",
            8 => "octal",
            _ => "binary",
        };
        return invalid(format!(
            "{where_}: integer {} has a {} prefix, which makes it {base}, \
             but XTCE 1.3 says an integer here \"is base 10 form\" (XTCE \
             1.3 schema, ComparisonType, line 4686; contradictory 46): \
             write it in base 10, as {v}",
            repr(s),
            &s[..2]
        ));
    }
    Ok(base10_integer(s))
}

/// Reads an integer in base 10 form: base 10 digits with an optional
/// sign, as an xs:integer is written.
///
/// # Arguments
///
/// * `s` - The text, stripped.
///
/// # Returns
///
/// Its value, or `None` if it isn't one.
fn base10_integer(s: &str) -> Option<BigInt> {
    let body = s.strip_prefix(['+', '-']).unwrap_or(s);
    let v = super::plain_digits(body, 10)?;
    Some(if s.starts_with('-') { -v } else { v })
}

/// Reads an integer written with a `0x`, `0o` or `0b` prefix, in either
/// case, and no sign: the forms XTCE 1.2 allowed in a comparison's value.
///
/// # Arguments
///
/// * `s` - The text, stripped.
///
/// # Returns
///
/// Its radix and value, or `None` if it isn't in one of those forms.
fn prefixed_integer(s: &str) -> Option<(u32, BigInt)> {
    let b = s.as_bytes();
    if b.len() <= 2 || b[0] != b'0' {
        return None;
    }
    let radix = match b[1] {
        b'x' | b'X' => 16,
        b'o' | b'O' => 8,
        b'b' | b'B' => 2,
        _ => return None,
    };
    Some((radix, super::plain_digits(&s[2..], radix)?))
}

/// The seconds of each of an xs:duration's parts but seconds: XTCE leaves
/// months and years to the system, and tcs-xtce takes the Gregorian
/// calendar's mean month and year, as for time units.
const DURATION_PARTS: [i128; 5] = [31556952, 2629746, 86400, 3600, 60];

/// Splits the ASCII digits off the start of a text.
///
/// # Arguments
///
/// * `s` - The text.
///
/// # Returns
///
/// The digits and the rest.
fn digits(s: &str) -> (&str, &str) {
    let n = s.bytes().take_while(|c| c.is_ascii_digit()).count();
    s.split_at(n)
}

/// An xs:duration's parts, as [`xs_duration`] reads them, each borrowed
/// from the text:
///
/// * `.0` - Whether it is negative.
/// * `.1` - The digits of its years, months, days, hours and minutes, in
///          that order, each `None` where it has none.
/// * `.2` - The digits of its seconds, with any fraction, or `None` where
///          it has none.
pub(crate) type XsDuration<'a> = (bool, [Option<&'a str>; 5], Option<&'a str>);

/// Reads an xs:duration.
///
/// # Arguments
///
/// * `s` - The text, stripped.
///
/// # Returns
///
/// Whether it is negative, the digits of its years, months, days, hours
/// and minutes, and those of its seconds, or `None` if it isn't one.
pub(crate) fn xs_duration(s: &str) -> Option<XsDuration<'_>> {
    if s.ends_with('P') || s.ends_with('T') {
        return None;
    }
    let (neg, rest) = match s.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, s),
    };
    let rest = rest.strip_prefix('P')?;
    let (date, time) = match rest.find('T') {
        Some(i) => (&rest[..i], Some(&rest[i + 1..])),
        None => (rest, None),
    };
    let mut parts = [None; 5];
    let mut next = 0;
    let mut d = date;
    while !d.is_empty() {
        let (n, r) = digits(d);
        let i = match r.as_bytes().first() {
            Some(b'Y') => 0,
            Some(b'M') => 1,
            Some(b'D') => 2,
            _ => return None,
        };
        if n.is_empty() || i < next {
            return None;
        }
        parts[i] = Some(n);
        next = i + 1;
        d = &r[1..];
    }
    let mut secs = None;
    let mut next = 3;
    let mut t = time.unwrap_or("");
    while !t.is_empty() {
        let (n, r) = digits(t);
        if let Some(f) = r.strip_prefix('.') {
            // Only the seconds may have a fraction, and they come last.
            let (fd, r) = digits(f);
            if (n.is_empty() && fd.is_empty()) || r != "S" {
                return None;
            }
            secs = Some(&t[..n.len() + 1 + fd.len()]);
            break;
        }
        let i = match r.as_bytes().first() {
            Some(b'H') => 3,
            Some(b'M') => 4,
            Some(b'S') => 5,
            _ => return None,
        };
        if n.is_empty() || i < next {
            return None;
        }
        if i == 5 {
            secs = Some(n);
        } else {
            parts[i] = Some(n);
        }
        next = i + 1;
        t = &r[1..];
    }
    Some((neg, parts, secs))
}

/// Reads an xs:dateTime, or an xs:date (midnight), as seconds from
/// 1970-01-01T00:00:00 in its time scale, without leap seconds; one
/// without a time zone is taken as UTC.
///
/// # Arguments
///
/// * `s`    - The text.
/// * `time` - Whether it must have a time, as an xs:dateTime does.
///
/// # Returns
///
/// The whole seconds, the fraction as written (such as `.25`, or empty),
/// and whether a time zone was given; `None` if it isn't one.
fn date_time_seconds(s: &str, time: bool) -> Option<(i128, &str, bool)> {
    /// Reads exactly two digits.
    fn two(s: &str) -> Option<i128> {
        let b = s.as_bytes();
        (b.len() == 2 && b.iter().all(|c| c.is_ascii_digit()))
            .then(|| i128::from((b[0] - b'0') * 10 + (b[1] - b'0')))
    }
    let (neg, rest) = match s.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, s),
    };
    let (yd, rest) = digits(rest);
    // A longer year is past what the seconds may be.
    if yd.len() < 4 || yd.len() > 30 {
        return None;
    }
    let y: i128 = yd.parse().ok()?;
    let y = if neg { -y } else { y };
    let rest = rest.strip_prefix('-')?;
    let mo = two(rest.get(..2)?)?;
    let rest = rest[2..].strip_prefix('-')?;
    let d = two(rest.get(..2)?)?;
    let mut rest = &rest[2..];
    let (mut hh, mut mi, mut ss, mut frac) = (0, 0, 0, "");
    if let Some(r) = rest.strip_prefix('T') {
        hh = two(r.get(..2)?)?;
        let r = r[2..].strip_prefix(':')?;
        mi = two(r.get(..2)?)?;
        let r = r[2..].strip_prefix(':')?;
        ss = two(r.get(..2)?)?;
        let r = &r[2..];
        rest = r;
        if let Some(f) = r.strip_prefix('.') {
            let (fd, r) = digits(f);
            if fd.is_empty() {
                return None;
            }
            frac = &rest[..1 + fd.len()];
            rest = r;
        }
    } else if time {
        return None;
    }
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let days = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    if !(1..=12).contains(&mo)
        || d < 1
        || d > days[(mo - 1) as usize]
        || hh > 23
        || mi > 59
        || ss > 59
    {
        return None;
    }
    let zone = match rest {
        "" | "Z" => 0,
        z => {
            let sign = match z.as_bytes().first() {
                Some(b'+') => 1,
                Some(b'-') => -1,
                _ => return None,
            };
            let zh = two(z.get(1..3)?)?;
            if z.get(3..4)? != ":" || z.len() != 6 {
                return None;
            }
            let zm = two(&z[4..6])?;
            if zh > 14 || zm > 59 || (zh == 14 && zm != 0) {
                return None;
            }
            (zh * 60 + zm) * 60 * sign
        }
    };
    let whole = days_from_civil(y, mo, d) * 86400 + hh * 3600 + mi * 60 + ss;
    Some((whole - zone, frac, !rest.is_empty()))
}

/// Reads a fraction of a second as written, such as `.25`. Being less
/// than one, it can't be too large for a double, however many digits it
/// has, as an xs:duration's seconds can (see [`super::xs_decimal`]).
///
/// # Arguments
///
/// * `f` - The fraction, or empty for none.
///
/// # Returns
///
/// Its value.
fn fraction(f: &str) -> f64 {
    if f.is_empty() {
        0.0
    } else {
        tcsxtce::numtext::xs_double(f).unwrap_or(0.0)
    }
}

/// Refuses a time's value too far from zero, or from its epoch, for the
/// seconds tcs-xtce counts it in: their whole part must be below 2^63,
/// a limitation of its own, not XTCE's.
///
/// # Arguments
///
/// * `text`    - The value as written.
/// * `where_`  - Where it is written.
/// * `found`   - What the value is, such as "a duration of 10 seconds".
/// * `instead` - What to write instead, such as "a shorter duration".
///
/// # Returns
///
/// Never a value: always the error.
///
/// # Errors
///
/// Unsupported, always.
fn too_large_time<T>(
    text: &str,
    where_: &str,
    found: &str,
    instead: &str,
) -> Result<T> {
    unsupported(format!(
        "{where_}: value {} is {found}, which is too large: tcs-xtce takes \
         a time's value only within {} seconds (2^63 - 1, about 292 billion \
         years) of zero or of its epoch, a limitation of its own; write \
         {instead}",
        repr(text),
        i64::MAX
    ))
}

/// Reads a time's value in XTCE's form: an xs:duration for a relative
/// time, and an xs:dateTime for an absolute one, counted from its Epoch.
///
/// # Arguments
///
/// * `vt`     - The time's type, a float whose `doc` says which it is.
/// * `s`      - The value, stripped.
/// * `text`   - The value as written, for the message.
/// * `where_` - Where it is written, for the message.
/// * `vx`     - The leap seconds, for the TAI, GPS and J2000 epochs, and
///              the resolutions, for a date and time without a zone.
///
/// # Returns
///
/// The seconds, or `None` if the type isn't a time or the value isn't in
/// its form.
///
/// # Errors
///
/// Unsupported, if the value is an xs:dateTime, but the time has no Epoch
/// it can be counted from, its ReferenceTime is an OffsetFrom (the issue
/// `offset-from-value`), or its epoch is TAI, GPS or J2000 and it has no
/// time zone (unless `time-zone:utc`) or is outside what the leap-second
/// table covers; and for a duration, or a date and time from its Epoch, of
/// 2^63 seconds or more.
fn time_literal(
    vt: &VType,
    s: &str,
    text: &str,
    where_: &str,
    vx: ValueRules<'_>,
) -> Result<Option<f64>> {
    if let Some(_ref) = vt.doc.strip_prefix("relative time, seconds ") {
        let Some((neg, parts, secs)) = xs_duration(s) else {
            return Ok(None);
        };
        for (p, units) in parts.iter().zip(["years", "months", "days"]) {
            if p.is_some() {
                super::types::check_calendar_unit(
                    vx.resolve,
                    units,
                    where_,
                    &format!("the duration {}, which counts", repr(s)),
                )?;
            }
        }
        // The whole seconds, counted exactly, so that a duration of any
        // length is measured against the limit, its seconds too.
        let mut whole = BigInt::from(0);
        for (p, n) in parts.iter().zip(DURATION_PARTS) {
            if let Some(p) = p {
                whole += BigInt::parse_bytes(p.as_bytes(), 10)
                    .expect("xs_duration gives digits")
                    * n;
            }
        }
        let below = whole.clone();
        if let Some(sd) = secs.map(|x| digits(x).0).filter(|d| !d.is_empty()) {
            whole += BigInt::parse_bytes(sd.as_bytes(), 10)
                .expect("xs_duration gives digits");
        }
        if whole >= BigInt::from(1) << 63 {
            let sign = if neg { "-" } else { "" };
            return too_large_time(
                text,
                where_,
                &format!("a duration of {sign}{whole} seconds"),
                "a shorter duration",
            );
        }
        let below = i128::try_from(below).expect("below 2^63");
        let secs = match secs {
            // An xs:duration's seconds are an xs:decimal; below 2^63, as
            // checked above, so never too large for a double.
            Some(n) => {
                let what = format!("the seconds of duration {}", repr(s));
                match super::xs_decimal(n, &what, where_)? {
                    Some(v) => v,
                    None => return Ok(None),
                }
            }
            None => 0.0,
        };
        let v = below as f64 + secs;
        return Ok(Some(if neg { -v } else { v }));
    }
    let Some(r) = vt.doc.strip_prefix("absolute time, seconds ") else {
        return Ok(None);
    };
    let Some((at, at_frac, zoned)) = date_time_seconds(s, true) else {
        // A year too long for date_time_seconds to count is too far from
        // any epoch, where the rest is in the form.
        let (yd, rest) = digits(s.strip_prefix('-').unwrap_or(s));
        if yd.len() > 30
            && date_time_seconds(&format!("2000{rest}"), true).is_some()
        {
            return too_large_time(
                text,
                where_,
                "a date and time whose year has more than 30 digits",
                "a date and time nearer the epoch",
            );
        }
        return Ok(None);
    };
    if let Some(other) = r.strip_prefix("after ") {
        // Its seconds count from another time's value, which only run
        // time gives, and XTCE doesn't say how a date and time combines
        // with it (undefined 15).
        return crate::resolve::rejected(
            "offset-from-value",
            where_,
            &format!(
                "value {} is a date and time, but type {}'s ReferenceTime is \
                 an OffsetFrom {other}, whose value only run time gives, and \
                 XTCE doesn't say how the two combine (undefined 15); give \
                 the type an Epoch instead, or leave the value out",
                repr(text),
                vt.key
            ),
        );
    }
    let epoch = r.strip_prefix("since epoch ").unwrap_or("");
    let start = match epoch {
        "UNIX" => (0, "", true),
        "TAI" | "J2000" | "GPS" => {
            // time-zone:epoch-scale takes one without a zone as a time of
            // the epoch's own scale, which has no leap seconds: TAI, GPS
            // time or TT (undefined 17).
            if !zoned && vx.resolve.is("time-zone", "epoch-scale") {
                let v = (at - epoch_own(epoch)) as f64 + fraction(at_frac);
                return Ok(Some(v));
            }
            // time-zone:utc takes one without a zone as UTC, as
            // date_time_seconds does.
            if !zoned && !vx.resolve.is("time-zone", "utc") {
                return crate::resolve::rejected(
                    "time-zone",
                    where_,
                    &format!(
                        "value {} is a date and time without a time \
                         zone, which a time counted from epoch {epoch} needs: \
                         its leap seconds depend on it; add Z for UTC, or an \
                         offset such as +01:00 (undefined 17)",
                        repr(text)
                    ),
                );
            }
            let tai = tai_seconds(at, text, where_, vx.leap)?;
            let (whole, frac) = epoch_tai(epoch);
            let v = (tai - whole) as f64 + fraction(at_frac) - frac;
            return Ok(Some(v));
        }
        "" => {
            return unsupported(format!(
                "{where_}: value {} is a date and time, but type {} has no \
                 Epoch to count it from",
                repr(text),
                vt.key
            ))
        }
        e => match date_time_seconds(e, false) {
            Some(st) => st,
            None => {
                return invalid(format!(
                    "{where_}: value {} is a date and time, but epoch {} is \
                     no date",
                    repr(text),
                    repr(e)
                ))
            }
        },
    };
    let whole = at - start.0;
    if whole.abs() >= 1 << 63 {
        return too_large_time(
            text,
            where_,
            &format!(
                "a date and time {whole} seconds from the epoch of type {}",
                vt.key
            ),
            "a date and time nearer the epoch",
        );
    }
    Ok(Some(whole as f64 + fraction(at_frac) - fraction(start.1)))
}

/// Writes a time's value in XTCE's form, as [`time_literal`] reads it:
/// an xs:duration of seconds for a relative time, and an xs:dateTime of
/// UTC, ending in `Z`, for an absolute one, counted from its Epoch. The
/// text is a candidate: the caller reads it back to check that it gives
/// the same value, as the arithmetic of a fraction of a second, or of a
/// leap-second table, may not.
///
/// # Arguments
///
/// * `vt` - The time's type, a float whose `doc` says which it is.
/// * `v`  - The seconds.
/// * `vx` - The leap seconds, for the TAI, GPS and J2000 epochs.
///
/// # Returns
///
/// The text, or `None` if the type isn't a time.
///
/// # Errors
///
/// Why the value has no such text: it isn't a finite number, its type
/// counts from another value or has no Epoch, or its date and time is
/// outside years 1 to 9999, outside the leap-second table, or in a leap
/// second, which a reader of xs:dateTime takes as the next day's first.
pub(crate) fn time_text(
    vt: &VType,
    v: f64,
    vx: ValueRules<'_>,
) -> std::result::Result<Option<String>, String> {
    let relative = vt.doc.starts_with("relative time, seconds ");
    let absolute = vt.doc.strip_prefix("absolute time, seconds ");
    if !relative && absolute.is_none() {
        return Ok(None);
    }
    if !v.is_finite() {
        return Err(format!(
            "{} isn't a finite number of seconds, and XTCE writes a time as \
             an xs:{}, which has no form for it",
            crate::pyfmt::g(v),
            if relative { "duration" } else { "dateTime" }
        ));
    }
    if relative {
        // Display writes the fewest digits that read back as the same
        // double, with no exponent, as xs:duration's seconds need.
        let sign = if v.is_sign_negative() { "-" } else { "" };
        return Ok(Some(format!("{sign}PT{}S", v.abs())));
    }
    let r = absolute.expect("an absolute time");
    if let Some(other) = r.strip_prefix("after ") {
        return Err(format!(
            "type {}'s ReferenceTime is an OffsetFrom {other}, whose value \
             only run time gives, so no xs:dateTime gives this time \
             (undefined 15)",
            vt.key
        ));
    }
    let epoch = r.strip_prefix("since epoch ").unwrap_or("");
    if epoch.is_empty() {
        return Err(format!(
            "type {} has no Epoch to count a date and time from",
            vt.key
        ));
    }
    let far = || {
        format!(
            "{} seconds from epoch {epoch} is outside years 1 to 9999, which \
             an xs:dateTime as tcs-xtce reads it gives",
            crate::pyfmt::g(v)
        )
    };
    // The whole seconds and the fraction of the instant, as UTC counts
    // them from 1970-01-01T00:00:00 without leap seconds.
    let (utc, frac) = match epoch {
        "TAI" | "J2000" | "GPS" => {
            let (whole, part) = epoch_tai(epoch);
            let t = v + part;
            let w = t.floor();
            if w.abs() >= 9.2e18 {
                return Err(far());
            }
            let tai = u64::try_from(whole + w as i128).map_err(|_| far())?;
            let table = vx.leap.table();
            let at = tcsccsds::utc::TaiTime {
                seconds: tai,
                picos: 0,
            };
            let Some(c) = tcsccsds::utc::tai_to_utc(&at, &table) else {
                return Err(format!(
                    "{} seconds from epoch {epoch} is before 1972-01-01, \
                     when UTC took its present form, or past the end of the \
                     leap-second table, so no date and time of UTC gives it",
                    crate::pyfmt::g(v)
                ));
            };
            if c.second == 60 {
                return Err(format!(
                    "{} seconds from epoch {epoch} falls in a leap second, \
                     {:04}-{:02}-{:02}T23:59:60Z, which xs:dateTime as \
                     tcs-xtce reads it doesn't give",
                    crate::pyfmt::g(v),
                    c.year,
                    c.month,
                    c.day
                ));
            }
            let days =
                days_from_civil(c.year.into(), c.month.into(), c.day.into());
            let secs = i128::from(c.hour) * 3600
                + i128::from(c.minute) * 60
                + i128::from(c.second);
            (days * 86_400 + secs, t - w)
        }
        e => {
            let (start, start_frac) = if e == "UNIX" {
                (0, 0.0)
            } else {
                match date_time_seconds(e, false) {
                    Some((s, f, _)) => (s, fraction(f)),
                    None => {
                        return Err(format!(
                            "type {}'s epoch {} is no date",
                            vt.key,
                            repr(e)
                        ))
                    }
                }
            };
            let t = v + start_frac;
            let w = t.floor();
            if w.abs() >= 9.2e18 {
                return Err(far());
            }
            (start + w as i128, t - w)
        }
    };
    let days = i64::try_from(utc.div_euclid(86_400)).map_err(|_| far())?;
    let of_day = utc.rem_euclid(86_400);
    let (y, mo, d) = civil_from_days(days).ok_or_else(far)?;
    // The fraction's fewest digits that read back as it, without its
    // leading 0.
    let frac = if frac == 0.0 {
        String::new()
    } else {
        format!("{frac}").trim_start_matches('0').to_string()
    };
    Ok(Some(format!(
        "{y:04}-{mo:02}-{d:02}T{:02}:{:02}:{:02}{frac}Z",
        of_day / 3600,
        of_day / 60 % 60,
        of_day % 60
    )))
}

/// Gives an epoch's date and time in its own time scale, as seconds
/// since 1970-01-01T00:00:00 of that scale's calendar, which has no leap
/// seconds: TAI's 1958-01-01T00:00:00 TAI, GPS's 1980-01-06T00:00:00 of
/// GPS time, and J2000's 2000-01-01T12:00:00 TT.
///
/// # Arguments
///
/// * `epoch` - `TAI`, `GPS` or `J2000`.
///
/// # Returns
///
/// The seconds.
fn epoch_own(epoch: &str) -> i128 {
    match epoch {
        "GPS" => days_from_civil(1980, 1, 6) * 86_400,
        "J2000" => days_from_civil(2000, 1, 1) * 86_400 + 43_200,
        _ => days_from_civil(1958, 1, 1) * 86_400,
    }
}

/// Gives an epoch's instant as seconds of TAI since 1958-01-01T00:00:00
/// TAI, as tcs-xtce reads undefined 15: TAI's start, GPS's
/// 1980-01-06T00:00:00 UTC (19 seconds of TAI later), and J2000's
/// 2000-01-01T12:00:00 TT (32.184 seconds of TAI earlier).
///
/// # Arguments
///
/// * `epoch` - `TAI`, `GPS` or `J2000`.
///
/// # Returns
///
/// The whole seconds and the fraction.
fn epoch_tai(epoch: &str) -> (i128, f64) {
    let days = |y, m, d| days_from_civil(y, m, d) - days_from_civil(1958, 1, 1);
    match epoch {
        "GPS" => (days(1980, 1, 6) * 86_400 + 19, 0.0),
        "J2000" => (days(2000, 1, 1) * 86_400 + 43_167, 0.816),
        _ => (0, 0.0),
    }
}

/// Converts a date and time of UTC to whole seconds of TAI since
/// 1958-01-01T00:00:00 TAI, with the leap seconds of the table.
///
/// # Arguments
///
/// * `utc`    - Its seconds since 1970-01-01T00:00:00 UTC, without leap
///              seconds.
/// * `text`   - The value as written, for the message.
/// * `where_` - Where it is written, for the message.
/// * `leap`   - The leap seconds.
///
/// # Returns
///
/// The seconds of TAI.
///
/// # Errors
///
/// Unsupported, if it is before 1972-01-01, when UTC took its present
/// form, or on or after the day the table expires.
fn tai_seconds(
    utc: i128,
    text: &str,
    where_: &str,
    leap: &LeapTable,
) -> Result<i128> {
    let table = leap.table();
    let days = utc.div_euclid(86_400);
    let of_day = utc.rem_euclid(86_400) as u32;
    let date = i64::try_from(days).ok().and_then(civil_from_days);
    let tai = date.and_then(|(year, month, day)| {
        let t = tcsccsds::calendar::CalendarTime {
            year,
            month,
            day,
            hour: (of_day / 3600) as u8,
            minute: (of_day / 60 % 60) as u8,
            second: (of_day % 60) as u8,
            picos: 0,
        };
        tcsccsds::utc::utc_to_tai(&t, &table)
    });
    if let Some(t) = tai {
        return Ok(i128::from(t.seconds));
    }
    if utc < days_from_civil(1972, 1, 1) * 86_400 {
        return unsupported(format!(
            "{where_}: value {} is a date and time before 1972-01-01, when \
             UTC took its present form, so no count of leap seconds turns \
             it into TAI",
            repr(text)
        ));
    }
    let (y, m, d) = leap.expires();
    unsupported(format!(
        "{where_}: value {} is a date and time on or after \
         {y:04}-{m:02}-{d:02}, when the leap-second table expires, so \
         nobody yet knows how many leap seconds it is from TAI; give a \
         newer leap-seconds.list, from the IERS, NIST or IANA, with \
         \x01--leap-seconds",
        repr(text)
    ))
}

/// Compares two numbers exactly, an int with a float too, without
/// rounding the int to a float.
///
/// # Arguments
///
/// * `a` - The first.
/// * `b` - The second.
///
/// # Returns
///
/// How the first compares with the second, or `None` if either is NaN.
fn num_cmp(a: &Num, b: &Num) -> Option<std::cmp::Ordering> {
    use crate::model::cmp_float_int;
    match (a, b) {
        (Num::Int(x), Num::Int(y)) => Some(x.cmp(y)),
        (Num::Float(x), Num::Float(y)) => x.partial_cmp(y),
        (Num::Float(x), Num::Int(y)) => cmp_float_int(*x, y),
        (Num::Int(x), Num::Float(y)) => {
            cmp_float_int(*y, x).map(std::cmp::Ordering::reverse)
        }
    }
}

/// Refuses a value outside its type's ValidRange (or every range of an
/// argument type's ValidRangeSet), as XTCE says a value given in the
/// document "must be within the ValidRange specified for the type" (XTCE 1.3
/// schema, line 1364).
///
/// # Arguments
///
/// * `vt`     - The type.
/// * `v`      - The value.
/// * `text`   - The value as written, for the message.
/// * `where_` - Where it is written, for the message.
///
/// # Errors
///
/// Unsupported, if it is outside them.
fn check_valid(vt: &VType, v: &Num, text: &str, where_: &str) -> Result<()> {
    use std::cmp::Ordering::{Equal, Greater, Less};
    let inside = |b: &Band| {
        let lo = b.lo.as_ref().is_none_or(|lo| match num_cmp(v, lo) {
            Some(Greater) => true,
            Some(Equal) => b.lo_incl,
            _ => false,
        });
        let hi = b.hi.as_ref().is_none_or(|hi| match num_cmp(v, hi) {
            Some(Less) => true,
            Some(Equal) => b.hi_incl,
            _ => false,
        });
        lo && hi
    };
    if !vt.valid.is_empty() && !vt.valid.iter().any(inside) {
        return invalid(format!(
            "{where_}: value {} is outside the ValidRange of type {}",
            repr(text),
            vt.key
        ));
    }
    Ok(())
}

/// The value a reference names: the Local that holds it, the path to it
/// there, its type and its name for messages.
pub(crate) type Found = (Shared<Local>, Vec<PathStep>, Arc<VType>, String);

/// The values a reference reads in its place at a path of their own,
/// each with it (see [`Criterion::copy_paths`]).
type Copies = Vec<(Shared<Local>, Vec<PathStep>)>;

/// What a reference names, before its path into the value is walked: the
/// value's Local, the values read in its place, in order, its qualified
/// name, and the member and element steps the reference takes into it.
type Named = (Shared<Local>, Vec<Shared<Local>>, String, Vec<Step>);

/// Where a reference's value is found, as [`Compiler::value_ref_found`]
/// finds it.
enum Lookup {
    /// In the packet, before the reference: what the reference names,
    /// before its path into the value is walked.
    Packet(Named),
    /// In the current value table, for a condition on a parameter the
    /// packet doesn't carry before it (undefined 168): the value read
    /// there, its path already walked.
    Table(Found),
}

/// The copy of a repeated entry a comparison reads: the path into the
/// value found, the type there, and the values read in its place at a
/// path of their own.
type OneCopy = (Vec<PathStep>, Arc<VType>, Copies);

/// Says whether a value's type is a repeated entry's copies of a
/// parameter or argument that is neither an array nor an aggregate:
/// the array [`Compiler::repeat`] makes of the copies, which keeps the
/// key of the one copy's type, where an array type of the document has
/// a key of its own.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// The type of one copy and how many there are, or `None` for any other
/// type.
pub(crate) fn copies_of(
    vt: &VType,
) -> Option<(&Arc<VType>, &crate::model::Count)> {
    let Encoding::Array(a) = &vt.enc else {
        return None;
    };
    let scalar = !matches!(a.elem.kind.as_str(), "array" | "aggregate");
    (vt.kind == "array" && a.dims == 1 && a.elem.key == vt.key && scalar)
        .then_some((&a.elem, &a.count))
}

/// Compares a value with an enumeration label that stands for more than
/// one raw value: equal to it is equal to any of them, and unequal to it
/// is unequal to all of them.
///
/// # Arguments
///
/// * `local`  - The value compared.
/// * `op`     - `==` or `!=`.
/// * `spans`  - The (first, last) raw values of each of the label's
///              entries.
/// * `text`   - The comparison as written.
/// * `member` - The path to the part of the value compared.
/// * `target` - The type of that part, or `None` for the whole value.
/// * `recs`   - The records of the model.
///
/// # Returns
///
/// The terms.
fn label_term(
    local: &Shared<Local>,
    op: &str,
    spans: &[(i64, i64)],
    text: &str,
    member: &[PathStep],
    target: Option<Arc<VType>>,
    recs: &mut Records,
) -> Term {
    let crit = |recs: &mut Records, o: &str, v: i64| {
        Term::Criterion(Shared::new(
            recs,
            Criterion {
                local: *local,
                op: o.into(),
                value: Some(Lit::Int(v.into())),
                text: text.into(),
                path: member.to_vec(),
                target: target.clone(),
                other: None,
                other_path: Vec::new(),
                other_target: None,
                raw: false,
                other_raw: false,
                fallback: Vec::new(),
                other_fallback: Vec::new(),
                copy_paths: Vec::new(),
            },
        ))
    };
    let all = |recs: &mut Records, terms| {
        Term::AllOf(Shared::new(
            recs,
            AllOf {
                terms,
                text: text.into(),
            },
        ))
    };
    let any = |recs: &mut Records, terms| {
        Term::AnyOf(Shared::new(
            recs,
            AnyOf {
                terms,
                text: text.into(),
            },
        ))
    };
    let mut terms = Vec::with_capacity(spans.len());
    if op == "==" {
        for &(lo, hi) in spans {
            terms.push(if lo == hi {
                crit(recs, "==", lo)
            } else {
                let both = vec![crit(recs, ">=", lo), crit(recs, "<=", hi)];
                all(recs, both)
            });
        }
        any(recs, terms)
    } else {
        for &(lo, hi) in spans {
            terms.push(if lo == hi {
                crit(recs, "!=", lo)
            } else {
                let either = vec![crit(recs, "<", lo), crit(recs, ">", hi)];
                any(recs, either)
            });
        }
        all(recs, terms)
    }
}

/// Lists the scalar parts of an array's or aggregate's value, each with
/// the path to it and its type, for [`Compiler::whole_compare`].
///
/// # Arguments
///
/// * `vt`     - The type of the value.
/// * `path`   - The path to it.
/// * `value`  - The value, as [`super::json::compound_initial`] gives it.
/// * `name`   - The name of what is compared, for messages.
/// * `where_` - What it is in, for messages.
/// * `out`    - Where the parts go, in order.
///
/// # Errors
///
/// Unsupported, for an array whose size varies, or whose layout several
/// values give; Invalid, for a member the value leaves out.
pub(super) fn whole_leaves(
    vt: &Arc<VType>,
    path: Vec<PathStep>,
    value: &Lit,
    name: &str,
    where_: &str,
    out: &mut Vec<(Vec<PathStep>, Arc<VType>, Lit)>,
) -> Result<()> {
    match (&vt.enc, value) {
        (Encoding::Array(e), Lit::Array(items)) => {
            let crate::model::Count::Int(n) = e.count else {
                return unsupported(format!(
                    "{where_}: a comparison of {name} with an array of type \
                     {} whose size another value gives",
                    vt.key
                ));
            };
            if e.irregular {
                return unsupported(format!(
                    "{where_}: a comparison of {name} with an array of type \
                     {} whose layout several values give",
                    vt.key
                ));
            }
            for (i, item) in items.iter().enumerate() {
                let mut p = path.clone();
                p.push(PathStep::Index(crate::model::Index {
                    i: i as i64,
                    count: Some(n),
                    stride: 0,
                    per: 1,
                    need: 0,
                }));
                whole_leaves(&e.elem, p, item, name, where_, out)?;
            }
            Ok(())
        }
        (Encoding::Aggregate(e), Lit::Aggregate(members)) => {
            for (m, v) in e.members.iter().zip(members) {
                let Some(v) = v else {
                    return invalid(format!(
                        "{where_}: the value {name} is compared with leaves \
                         out member {}, so there is nothing to compare it \
                         with; give every member",
                        repr(&m.name)
                    ));
                };
                let mut p = path.clone();
                p.push(PathStep::Field(m.ident.clone()));
                whole_leaves(&m.vtype, p, v, name, where_, out)?;
            }
            Ok(())
        }
        (_, v) => {
            out.push((path, vt.clone(), v.clone()));
            Ok(())
        }
    }
}

/// Gives the operator that compares the other way: `b flipped(op) a`
/// holds when `a op b` does.
///
/// # Arguments
///
/// * `op` - The comparison operator.
///
/// # Returns
///
/// The flipped operator.
fn flipped(op: &str) -> &'static str {
    match op {
        "==" => "==",
        "!=" => "!=",
        "<" => ">",
        "<=" => ">=",
        ">" => "<",
        ">=" => "<=",
        o => panic!("unknown comparison {o}"),
    }
}

/// Says whether a comparison operator holds of an ordering.
///
/// # Arguments
///
/// * `op` - The comparison operator.
/// * `o`  - How the first value compares with the second.
///
/// # Returns
///
/// Whether `first op second` holds.
fn op_holds(op: &str, o: std::cmp::Ordering) -> bool {
    use std::cmp::Ordering::*;
    match op {
        "==" => o == Equal,
        "!=" => o != Equal,
        "<" => o == Less,
        "<=" => o != Greater,
        ">" => o == Greater,
        ">=" => o != Less,
        o => panic!("unknown comparison {o}"),
    }
}

/// One side of a comparison of two values: a value of the packet, and
/// how a comparison with `useCalibratedValue` false reads it.
#[derive(Debug, Clone)]
struct Side {
    /// The value's Local.
    local: Shared<Local>,
    /// The earlier values of its parameter or argument read in its place
    /// where the packet leaves it out, in order (see
    /// [`Criterion::fallback`]).
    fallback: Vec<Shared<Local>>,
    /// The path to the part of it compared.
    path: Vec<PathStep>,
    /// The values among `fallback` read at another path than `path`,
    /// each with its own (see [`Criterion::copy_paths`]).
    copy_paths: Vec<(Shared<Local>, Vec<PathStep>)>,
    /// The type of that part.
    vt: Arc<VType>,
    /// Its name, for messages.
    name: String,
    /// How its raw value is read, or `None` for the value held.
    raw: Option<RawForm>,
}

impl Side {
    /// Gives the value that is read where the packet holds none of the
    /// side's values, which is absent only where it may be left out too.
    ///
    /// # Returns
    ///
    /// The last of its fallbacks, or its value where it has none.
    fn last(&self) -> &Shared<Local> {
        self.fallback.last().unwrap_or(&self.local)
    }

    /// Gives the type of what is compared: the raw value's when it is
    /// kept beside the value held, else the value's.
    ///
    /// # Returns
    ///
    /// The type.
    fn compared(&self) -> Arc<VType> {
        match &self.raw {
            Some(RawForm::Kept(t)) => t.clone(),
            _ => self.vt.clone(),
        }
    }

    /// Says whether what is compared is a raw value kept beside the value
    /// held.
    ///
    /// # Returns
    ///
    /// True if it is.
    fn kept(&self) -> bool {
        matches!(self.raw, Some(RawForm::Kept(_)))
    }

    /// Says whether what is compared is the raw text of a boolean.
    ///
    /// # Returns
    ///
    /// True if it is.
    fn is_text(&self) -> bool {
        matches!(self.raw, Some(RawForm::Text))
    }

    /// Gives the kind of what is compared.
    ///
    /// # Returns
    ///
    /// The kind of the raw value's type when it is kept, `string` for a
    /// string held as binary data, else the value's kind.
    fn kind(&self) -> &str {
        match &self.raw {
            Some(RawForm::Kept(t)) => t.kind.as_str(),
            Some(RawForm::Bytes) => "string",
            _ => self.vt.kind.as_str(),
        }
    }

    /// Describes what is compared, for messages.
    ///
    /// # Returns
    ///
    /// Its kind, and for a raw value that isn't the value held, that it
    /// is raw.
    fn described(&self) -> String {
        match &self.raw {
            Some(RawForm::Kept(_)) => format!("raw {}", self.kind()),
            Some(RawForm::Text) => "raw text of bool".into(),
            _ => self.kind().into(),
        }
    }

    /// Says whether what is compared may be ordered, with `<` and the
    /// like.
    ///
    /// # Returns
    ///
    /// False for booleans, strings, binary data and the raw text of a
    /// boolean.
    fn ordered(&self) -> bool {
        !self.is_text() && !matches!(self.kind(), "bool" | "string" | "binary")
    }

    /// Gives the values of a boolean held as text, each with its text.
    ///
    /// # Returns
    ///
    /// True with its `oneStringValue` and false with its
    /// `zeroStringValue`.
    fn texts(&self) -> [(Lit, String); 2] {
        [
            (Lit::Bool(true), self.vt.one_string.clone()),
            (Lit::Bool(false), self.vt.zero_string.clone()),
        ]
    }
}

impl Compiler<'_> {
    /// Compiles a RestrictionCriteria, IncludeCondition or DiscreteLookup.
    ///
    /// # Arguments
    ///
    /// * `mc`      - The XTCE match criteria.
    /// * `path`    - The key of the SpaceSystem it is written in.
    /// * `scope`   - The values decoded before it, which it may use.
    /// * `where_`  - What it is in, for error messages.
    /// * `arg_key` - In a command, gives the key of an argument from its name;
    ///               `None` elsewhere.
    ///
    /// # Returns
    ///
    /// Its terms, all of which must hold.
    ///
    /// # Errors
    ///
    /// Unsupported, if it is of an unsupported form, or uses a value that
    /// isn't decoded before it.
    pub(crate) fn match_(
        &mut self,
        mc: CritRef<'_>,
        path: &Key,
        scope: &[Shared<Local>],
        where_: &str,
        arg_key: ArgKey<'_>,
    ) -> Result<Vec<Term>> {
        use x::ArgumentBooleanExpressionChoice as AB;
        use x::BooleanExpressionChoice as B;
        /// A comparison: what it compares, its operator and the value.
        type Cmp<'c> = (XRef, Option<x::ComparisonOperatorsType>, &'c str);
        // A custom criterion's name, inputs and defining element's
        // address.
        let (name, inputs, def, external) = match mc {
            CritRef::Custom(alg) => (
                &alg.name,
                inputs_of(alg),
                alg as *const _ as usize,
                alg.external_algorithm_set.as_ref(),
            ),
            CritRef::ACustom(alg) => (
                &alg.name,
                arg_inputs_of(alg),
                alg as *const _ as usize,
                alg.external_algorithm_set.as_ref(),
            ),
            _ => (&String::new(), Vec::new(), 0, None),
        };
        let comps: Vec<Cmp<'_>> = match mc {
            CritRef::Boolean(b) => {
                let c = match &b.choice {
                    B::Condition(c) => BoolRef::Condition(c),
                    B::ANDedConditions(c) => BoolRef::And(c),
                    B::ORedConditions(c) => BoolRef::Or(c),
                };
                return Ok(
                    vec![self.boolean(c, path, scope, where_, arg_key)?],
                );
            }
            CritRef::ABoolean(b) => {
                let c = match &b.choice {
                    AB::Condition(c) => BoolRef::ACondition(c),
                    AB::ANDedConditions(c) => BoolRef::AAnd(c),
                    AB::ORedConditions(c) => BoolRef::AOr(c),
                };
                return Ok(
                    vec![self.boolean(c, path, scope, where_, arg_key)?],
                );
            }
            CritRef::Custom(_) | CritRef::ACustom(_) => {
                let q = self.algorithm(AlgorithmDef {
                    kind: "criterion",
                    name,
                    path,
                    def: format!("element {def:#x}"),
                    external,
                    where_,
                })?;
                let hook = self.hook("criterion", &q, 0);
                let inputs = self.hook_inputs(
                    hook, &inputs, path, scope, where_, arg_key, None,
                )?;
                return Ok(vec![Term::Custom(Shared::new(
                    &mut self.recs,
                    Custom {
                        hook,
                        inputs,
                        text: format!("{name}(...)"),
                    },
                ))]);
            }
            CritRef::Comparison(c) => {
                vec![(XRef::comparison(c), c.comparison_operator, &c.value)]
            }
            CritRef::List(l) => l
                .comparison
                .iter()
                .map(|c| {
                    (XRef::comparison(c), c.comparison_operator, &c.value[..])
                })
                .collect(),
            CritRef::AComparison(c) => {
                vec![(XRef::arg_comparison(c), c.comparison_operator, &c.value)]
            }
            CritRef::AList(l) => l
                .comparison
                .iter()
                .map(|c| {
                    (
                        XRef::arg_comparison(c),
                        c.comparison_operator,
                        &c.value[..],
                    )
                })
                .collect(),
        };
        let mut out = Vec::new();
        for (r, op, value) in comps {
            let op = op.map(|o| o.as_str()).unwrap_or("==");
            out.push(self.comparison(
                &r,
                op,
                Some(value),
                path,
                scope,
                where_,
                arg_key,
                None,
            )?);
        }
        Ok(out)
    }

    /// Compiles one alternative of a BooleanExpression.
    ///
    /// # Arguments
    ///
    /// * `c`       - The alternative.
    /// * `path`    - The key of the SpaceSystem it is written in.
    /// * `scope`   - The values decoded before it, which it may use.
    /// * `where_`  - What it is in, for error messages.
    /// * `arg_key` - In a command, gives the key of an argument from its name;
    ///               `None` elsewhere.
    ///
    /// # Returns
    ///
    /// The term: a Criterion, AllOf or AnyOf.
    ///
    /// # Errors
    ///
    /// Unsupported, if it is of an unsupported form.
    pub(crate) fn boolean(
        &mut self,
        c: BoolRef<'_>,
        path: &Key,
        scope: &[Shared<Local>],
        where_: &str,
        arg_key: ArgKey<'_>,
    ) -> Result<Term> {
        let (and, alts): (bool, Vec<BoolRef<'_>>) = match c {
            BoolRef::Condition(cc) => {
                let lhs = XRef::param(&cc.parameter_instance_ref);
                let op = cc.comparison_operator.as_str();
                return match &cc.choice {
                    x::ComparisonCheckChoice::Value(v) => self.comparison(
                        &lhs,
                        op,
                        Some(v),
                        path,
                        scope,
                        where_,
                        arg_key,
                        None,
                    ),
                    x::ComparisonCheckChoice::ParameterInstanceRef(r) => self
                        .comparison(
                            &lhs,
                            op,
                            None,
                            path,
                            scope,
                            where_,
                            arg_key,
                            Some(&XRef::param(r)),
                        ),
                };
            }
            BoolRef::And(a) => (
                true,
                a.items
                    .iter()
                    .map(|i| match i {
                        x::ANDedConditionsChoice::Condition(c) => {
                            BoolRef::Condition(c)
                        }
                        x::ANDedConditionsChoice::ORedConditions(o) => {
                            BoolRef::Or(o)
                        }
                    })
                    .collect(),
            ),
            BoolRef::Or(o) => (
                false,
                o.items
                    .iter()
                    .map(|i| match i {
                        x::ORedConditionsChoice::Condition(c) => {
                            BoolRef::Condition(c)
                        }
                        x::ORedConditionsChoice::ANDedConditions(a) => {
                            BoolRef::And(a)
                        }
                    })
                    .collect(),
            ),
            BoolRef::ACondition(cc) => {
                use x::ArgumentComparisonCheckChoice1 as L;
                use x::ArgumentComparisonCheckChoice2 as R;
                let lhs = match &cc.choice1 {
                    L::ParameterInstanceRef(p) => XRef::param(p),
                    L::ArgumentInstanceRef(a) => XRef::argument(a),
                };
                let op = cc.comparison_operator.as_str();
                let (text, other) = match &cc.choice2 {
                    R::Value(v) => (Some(&v[..]), None),
                    R::ParameterInstanceRef(p) => (None, Some(XRef::param(p))),
                    R::ArgumentInstanceRef(a) => {
                        (None, Some(XRef::argument(a)))
                    }
                };
                return self.comparison(
                    &lhs,
                    op,
                    text,
                    path,
                    scope,
                    where_,
                    arg_key,
                    other.as_ref(),
                );
            }
            BoolRef::AAnd(a) => (
                true,
                a.items
                    .iter()
                    .map(|i| match i {
                        x::ArgumentANDedConditionsChoice::Condition(c) => {
                            BoolRef::ACondition(c)
                        }
                        x::ArgumentANDedConditionsChoice::ORedConditions(o) => {
                            BoolRef::AOr(o)
                        }
                    })
                    .collect(),
            ),
            BoolRef::AOr(o) => (
                false,
                o.items
                    .iter()
                    .map(|i| match i {
                        x::ArgumentORedConditionsChoice::Condition(c) => {
                            BoolRef::ACondition(c)
                        }
                        x::ArgumentORedConditionsChoice::ANDedConditions(a) => {
                            BoolRef::AAnd(a)
                        }
                    })
                    .collect(),
            ),
        };
        let mut terms = Vec::new();
        for a in alts {
            terms.push(self.boolean(a, path, scope, where_, arg_key)?);
        }
        let joiner = if and { " and " } else { " or " };
        let texts: Vec<String> =
            terms.iter().map(|t| t.text(&self.recs)).collect();
        let text = format!("({})", texts.join(joiner));
        Ok(if and {
            Term::AllOf(Shared::new(&mut self.recs, AllOf { terms, text }))
        } else {
            Term::AnyOf(Shared::new(&mut self.recs, AnyOf { terms, text }))
        })
    }

    /// Finds the value that a reference names.
    ///
    /// # Arguments
    ///
    /// * `r`       - The reference.
    /// * `path`    - The key of the SpaceSystem it is written in.
    /// * `scope`   - The values decoded before it.
    /// * `where_`  - What it is in, for error messages.
    /// * `arg_key` - In a command, gives the key of an argument from its name;
    ///               `None` elsewhere.
    ///
    /// # Returns
    ///
    /// The value's Local, the path to it there, its type and its name.
    ///
    /// # Errors
    ///
    /// Unsupported, if it isn't decoded before, or is an array or
    /// aggregate.
    pub fn value_ref(
        &mut self,
        r: &XRef,
        path: &Key,
        scope: &[Shared<Local>],
        where_: &str,
        arg_key: ArgKey<'_>,
    ) -> Result<Found> {
        let found =
            self.value_ref_whole(r, path, scope, where_, arg_key, CRITERION)?;
        if found.2.kind == "array" || found.2.kind == "aggregate" {
            return unsupported(format!(
                "{where_}: criterion on {}, which is an {}",
                found.3, found.2.kind
            ));
        }
        Ok(found)
    }

    /// Finds the value a reference names, as [`Compiler::value_ref`] does,
    /// an array or aggregate too, as a custom algorithm's input may be.
    ///
    /// # Arguments
    ///
    /// * `r`       - The reference.
    /// * `path`    - The key of the SpaceSystem it is written in.
    /// * `scope`   - The values decoded before it.
    /// * `where_`  - What it is in, for error messages.
    /// * `arg_key` - In a command, gives the key of an argument from its name;
    ///               `None` elsewhere.
    /// * `what`    - What the reference is, put before the value's name in
    ///               a message, such as [`CRITERION`].
    ///
    /// # Returns
    ///
    /// The value's Local, the path to it there, its type and its name.
    ///
    /// # Errors
    ///
    /// Unsupported, if it isn't decoded before.
    pub(crate) fn value_ref_whole(
        &mut self,
        r: &XRef,
        path: &Key,
        scope: &[Shared<Local>],
        where_: &str,
        arg_key: ArgKey<'_>,
        what: &str,
    ) -> Result<Found> {
        let reader = if what == CRITERION {
            Reader::Condition
        } else {
            Reader::Other(what)
        };
        let (found, rest) =
            self.value_ref_pick(r, path, scope, where_, arg_key, reader)?;
        if !rest.is_empty() {
            return not_yet_picked(where_, &found.3, found.0.get(&self.recs));
        }
        Ok(found)
    }

    /// Finds the value a reference names, as [`Compiler::value_ref_whole`]
    /// does, with the values read in its place where the packet leaves it
    /// out, as [`instance_pick`] gives them.
    ///
    /// # Arguments
    ///
    /// * `r`       - The reference.
    /// * `path`    - The key of the SpaceSystem it is written in.
    /// * `scope`   - The values decoded before it.
    /// * `where_`  - What it is in, for error messages.
    /// * `arg_key` - In a command, gives the key of an argument from its name;
    ///               `None` elsewhere.
    /// * `reader`  - What the reference is read for, which says how a
    ///               value the packet may leave out is read and what
    ///               messages call it.
    ///
    /// # Returns
    ///
    /// The value's Local, the path to it there, its type and its name;
    /// and the values read in its place, in order.
    ///
    /// # Errors
    ///
    /// Unsupported, if it isn't decoded before, or the values read in its
    /// place are of another shape than it.
    pub(crate) fn value_ref_pick(
        &mut self,
        r: &XRef,
        path: &Key,
        scope: &[Shared<Local>],
        where_: &str,
        arg_key: ArgKey<'_>,
        reader: Reader<'_>,
    ) -> Result<(Found, Vec<Shared<Local>>)> {
        let mut named = match self
            .value_ref_found(r, path, scope, where_, arg_key, reader)?
        {
            Lookup::Packet(named) => named,
            Lookup::Table(found) => return Ok((found, Vec::new())),
        };
        let found = self.value_ref_shaped(&named, where_)?;
        self.read_left_out(r, path, reader, &mut named, where_)?;
        Ok((found, named.1))
    }

    /// Finds the value a comparison's reference names, as
    /// [`Compiler::value_ref_pick`] does; but where the value is a
    /// repeated entry's copies of a parameter that is neither an array nor
    /// an aggregate, the one copy that instance 0 names, as
    /// [`Compiler::one_copy`] chooses it.
    ///
    /// # Arguments
    ///
    /// * `r`       - The reference.
    /// * `path`    - The key of the SpaceSystem it is written in.
    /// * `scope`   - The values decoded before it.
    /// * `where_`  - What it is in, for error messages.
    /// * `arg_key` - In a command, gives the key of an argument from its
    ///               name; `None` elsewhere.
    /// * `reader`  - What the reference is read for, which says how a
    ///               value the packet may leave out is read and what
    ///               messages call it.
    ///
    /// # Returns
    ///
    /// As [`Compiler::value_ref_pick`]'s, and the values read in its place
    /// at a path of their own (see [`Criterion::copy_paths`]).
    ///
    /// # Errors
    ///
    /// As [`Compiler::value_ref_pick`]'s, and as [`Compiler::one_copy`]'s.
    fn value_ref_copy(
        &mut self,
        r: &XRef,
        path: &Key,
        scope: &[Shared<Local>],
        where_: &str,
        arg_key: ArgKey<'_>,
        reader: Reader<'_>,
    ) -> Result<(Found, Vec<Shared<Local>>, Copies)> {
        let mut named = match self
            .value_ref_found(r, path, scope, where_, arg_key, reader)?
        {
            Lookup::Packet(named) => named,
            Lookup::Table(found) => return Ok((found, Vec::new(), Vec::new())),
        };
        if named.3.is_empty() {
            // The value read from the table where the packet leaves the
            // copies out is one value, read at a path of its own, so it
            // is gathered before the copy is chosen.
            self.read_left_out(r, path, reader, &mut named, where_)?;
            let (local, rest, pkey, members) = &named;
            if let Some((member, vt, copies)) =
                self.one_copy(r, pkey, local, rest, where_)?
            {
                let pkey = ref_text(pkey, members);
                return Ok(((*local, member, vt, pkey), named.1, copies));
            }
            let found = self.value_ref_shaped(&named, where_)?;
            return Ok((found, named.1, Vec::new()));
        }
        let found = self.value_ref_shaped(&named, where_)?;
        self.read_left_out(r, path, reader, &mut named, where_)?;
        Ok((found, named.1, Vec::new()))
    }

    /// Adds to the values read in a value's place the one a condition
    /// reads where the packet leaves out the entry that holds it, as
    /// [`Compiler::left_out`] gives it (undefined 37, settled;
    /// `docs/cvt-design.rst`, O7): for a condition's reference to a
    /// parameter whose last value found the packet may leave out.
    ///
    /// # Arguments
    ///
    /// * `r`      - The reference.
    /// * `path`   - The key of the SpaceSystem it is written in.
    /// * `reader` - What the reference is read for.
    /// * `named`  - What [`Compiler::value_ref_found`] found, whose values
    ///              read in its place gain the one read from the table.
    /// * `where_` - What the reference is in, for error messages.
    ///
    /// # Errors
    ///
    /// As [`Compiler::left_out`]'s.
    fn read_left_out(
        &mut self,
        r: &XRef,
        path: &Key,
        reader: Reader<'_>,
        named: &mut Named,
        where_: &str,
    ) -> Result<()> {
        let (local, rest, pkey, members) = &*named;
        let last = rest.last().unwrap_or(local);
        let cond = matches!(reader, Reader::Condition);
        if cond && !r.arg && last.get(&self.recs).optional {
            let (pkey, members) = (pkey.clone(), members.clone());
            let t = self.left_out(r, path, &members, &pkey, where_)?;
            named.1.push(t);
        }
        Ok(())
    }

    /// Finds the value a reference names among those decoded before it,
    /// and those read in its place, refusing it where it isn't decoded
    /// before, as [`Compiler::value_ref_pick`] says.
    ///
    /// # Arguments
    ///
    /// * `r`       - The reference.
    /// * `path`    - The key of the SpaceSystem it is written in.
    /// * `scope`   - The values decoded before it.
    /// * `where_`  - What it is in, for error messages.
    /// * `arg_key` - In a command, gives the key of an argument from its
    ///               name; `None` elsewhere.
    /// * `reader`  - What the reference is read for, which says how a
    ///               value the packet may leave out is read and what
    ///               messages call it.
    ///
    /// # Returns
    ///
    /// Where the packet holds the value: its Local, the values read in
    /// its place, in order, its qualified name, and the member and
    /// element steps the reference takes into it. Where a condition reads
    /// it from the current value table: the value found there, as
    /// [`Compiler::value_ref_pick`] gives it.
    ///
    /// # Errors
    ///
    /// As [`Compiler::value_ref_pick`]'s, but for those of shape.
    fn value_ref_found(
        &mut self,
        r: &XRef,
        path: &Key,
        scope: &[Shared<Local>],
        where_: &str,
        arg_key: ArgKey<'_>,
        reader: Reader<'_>,
    ) -> Result<Lookup> {
        let what = reader.text();
        let crit = !matches!(reader, Reader::Other(_));
        let (found, pkey, members) =
            self.ref_local(r, path, scope, where_, arg_key)?;
        let (found, rest) = match found {
            Some((l, rest)) => (Some(l), rest),
            None => (None, Vec::new()),
        };
        let found = match (found, self.later_args.get(&pkey)) {
            (None, Some(Some(later))) if r.arg => Some(*later),
            (None, Some(None)) if r.arg => {
                return self.later_argument(&r.name, where_);
            }
            (found, _) => found,
        };
        let Some(local) = found else {
            // The Green Book says a condition can't refer forward, and
            // gives an example that does (contradictory 79).
            if !r.arg && self.ahead.contains(&pkey) && self.restricting {
                // Criteria on its own entries, which a derived container
                // tests once they are decoded (contradictory 17); a
                // container compiled where that can't be done, such as
                // one a ContainerRefEntry includes or one derived from an
                // included abstract container (contradictory 22), is
                // refused.
                return unsupported(format!(
                    "{where_}: its RestrictionCriteria compare {pkey}, one \
                     of its own entries, which the packet decodes after \
                     them; tcs-xtce tests such criteria once a derived \
                     container's own entries are decoded (contradictory \
                     17), but not for a container that a ContainerRefEntry \
                     includes, or one derived from an included abstract \
                     container (contradictory 22): compare a value of the \
                     base instead"
                ));
            }
            if !r.arg && self.ahead.contains(&pkey) {
                return crate::resolve::rejected_only(
                    "forward-condition",
                    where_,
                    &format!(
                        "{what} {pkey}, which the packet decodes after it; \
                         the Green Book (5.8.4) says a condition \"cannot \
                         refer 'forward'\", though its own example there \
                         does (contradictory 79): put {pkey} before it in \
                         the packet, or name a value decoded before it"
                    ),
                );
            }
            // A condition's comparison on a parameter the packet doesn't
            // carry before it (undefined 168).
            if let Some(of) = self.condition.clone().filter(|_| !r.arg && crit)
            {
                // Read from the current value table, for the run-time
                // codec; refused otherwise.
                if let (true, Some(node)) = (self.table, self.table_node) {
                    let found = self.table_ref(
                        &of, node, r, path, &members, where_, None,
                    )?;
                    return Ok(Lookup::Table(found));
                }
                return outside_packet(&of, where_, &r.name, &pkey);
            }
            return not_decoded(where_, &pkey);
        };
        Ok(Lookup::Packet((local, rest, pkey, members)))
    }

    /// Gives the path into a value a reference names and the type there,
    /// as [`Compiler::value_ref_pick`] does, once
    /// [`Compiler::value_ref_found`] has found it.
    ///
    /// # Arguments
    ///
    /// * `named`  - The value, the values read in its place, in order, its
    ///              qualified name and the member and element steps the
    ///              reference takes, as [`Compiler::value_ref_found`]
    ///              gives them.
    /// * `where_` - What the reference is in, for error messages.
    ///
    /// # Returns
    ///
    /// The value's Local, the path to it there, its type and its name.
    ///
    /// # Errors
    ///
    /// Unsupported, where a step isn't in the value, or the values read
    /// in its place are of another shape than it.
    fn value_ref_shaped(&self, named: &Named, where_: &str) -> Result<Found> {
        let (local, rest, pkey, members) = named;
        let local = *local;
        let lvt = local.get(&self.recs).vt().clone();
        let (member, vt) = walk_members(
            &lvt,
            members,
            &format!("{where_}: criterion on {pkey}"),
        )?;
        // A value read in its place is read at the same path, as the
        // same type: one of another shape, such as an entry's copies
        // where it isn't repeated, can't be.
        for l in rest {
            let other = l.get(&self.recs);
            let same = walk_members(other.vt(), members, where_)
                .is_ok_and(|(m, t)| m == member && t.kind == vt.kind)
                && other.vt().kind == lvt.kind;
            if !same {
                return unsupported(format!(
                    "{where_}: it reads {pkey}, whose value here is {} if \
                     the packet holds that, but an earlier value of it, of \
                     another shape, where it doesn't, as {} is an entry the \
                     packet may leave out. Choosing between values of \
                     different shapes, such as a repeated entry's copies \
                     and one value, is not yet supported, though the \
                     document is valid: read a value the packet always \
                     holds",
                    local.get(&self.recs).name,
                    local.get(&self.recs).name
                ));
            }
        }
        let pkey = ref_text(pkey, members);
        Ok((local, member, vt, pkey))
    }

    /// Reads a parameter that a condition names, which an entry before
    /// the condition holds but which the packet may leave out, such as
    /// one whose IncludeCondition doesn't hold: where the packet leaves
    /// it out, the condition reads the current value table's value, the
    /// value from the last packet that held it. XTCE settles it: an entry
    /// whose IncludeCondition doesn't hold is as if it doesn't exist
    /// (XTCE 1.3 schema, lines 689 and 726; 660.1-G-2, 5.8.3, p. 5-29),
    /// and a parameter the container doesn't hold is read from the table
    /// (660.1-G-2, 3.4.4, p. 3-18; the user, 2027-01-01, Q-dp-10). The
    /// run-time codec reads it from its table, and the generated codecs
    /// from the one they keep for such values (`docs/cvt-design.rst`).
    ///
    /// # Arguments
    ///
    /// * `r`       - The reference.
    /// * `path`    - The key of the SpaceSystem it is written in.
    /// * `members` - The member and index steps after the parameter's name.
    /// * `pkey`    - The parameter's key.
    /// * `where_`  - What the condition is in, for error messages.
    ///
    /// # Returns
    ///
    /// The value read from the table in the packet's place.
    ///
    /// # Errors
    ///
    /// Unsupported, for an earlier instance or a member or element of the
    /// parameter, which the table isn't read for in the packet's place
    /// yet, outside a container or meta-command, or as reading the table
    /// refuses it (see `table_ref`).
    fn left_out(
        &mut self,
        r: &XRef,
        path: &Key,
        members: &[Step],
        pkey: &str,
        where_: &str,
    ) -> Result<Shared<Local>> {
        let what = format!(
            "it reads parameter {pkey}, which an entry before it holds, but \
             the packet may leave that entry out, as an IncludeCondition \
             that doesn't hold does, and then the condition reads the value \
             from the last packet that held it, from the current value table \
             (undefined 37)"
        );
        let (Some(node), Some(of)) = (self.table_node, self.condition.clone())
        else {
            return unsupported(format!(
                "{where_}: {what}, which is read only as a container or \
                 meta-command is decoded or encoded: compare a parameter the \
                 packet always holds"
            ));
        };
        if r.instance != 0 {
            return unsupported(format!(
                "{where_}: {what}; reading instance {} of it, an earlier \
                 value, from the table in the packet's place is not yet \
                 supported: compare instance 0",
                r.instance
            ));
        }
        if !members.is_empty() {
            return unsupported(format!(
                "{where_}: {what}; reading a member or element of a \
                 parameter from the table, in the packet's place, is not yet \
                 supported: compare a parameter of its own"
            ));
        }
        let (l, ..) =
            self.table_ref(&of, node, r, path, members, where_, Some(&what))?;
        Ok(l)
    }

    /// Makes the value a condition reads from the current value table
    /// (CVT): a parameter that no entry of the packet holds before the
    /// condition, which the Green Book reads as the parameter's last
    /// recorded value (660.1-G-2, 3.4.4, p. 3-18; 5.8.3 and 5.8.4, p.
    /// 5-29; undefined 168). It is recorded as a [`TableRead`] of the
    /// packet being compiled, which the run-time codec binds to the
    /// parameter's slot when the mission is read. What XTCE leaves open
    /// about it is refused unless `--resolve-open` reads it: a raw value
    /// a value no packet gave has none of (`raw-of-unencoded`, incomplete
    /// 35; O5), an algorithm's output that an alarm or ValidityCondition
    /// reads (`derivation-order`, undefined 185; O6), a value its
    /// ValidityCondition may withhold (`withheld-across-packets`,
    /// undefined 119; O3), and a value the table may have none of yet
    /// (undefined 129; O2 for the conditions read as a packet is
    /// decoded). An earlier instance further back than
    /// `Options::history_depth` is refused, naming it; what the table
    /// can't give yet, such as a whole array or aggregate, is refused as
    /// not yet supported.
    ///
    /// [`TableRead`]: crate::model::TableRead
    ///
    /// # Arguments
    ///
    /// * `of`      - What the condition is.
    /// * `node`    - The packet being compiled.
    /// * `r`       - The reference.
    /// * `path`    - The key of the SpaceSystem it is written in.
    /// * `members` - The member and index steps after the parameter's name.
    /// * `where_`  - What it is in, for error messages.
    /// * `why`     - Words messages begin with, saying what is read and
    ///               why from the table; `None` for a parameter the packet
    ///               doesn't carry before the reference.
    ///
    /// # Returns
    ///
    /// The value: the scalar the reference names, with no path into it,
    /// its type and its name as the reference writes it.
    ///
    /// # Errors
    ///
    /// Unsupported, for what the table can't give yet, a whole array or
    /// aggregate among them, for an earlier instance past the history
    /// depth, and for a point whose reading refuses it; Invalid or
    /// Unsupported, as resolving the parameter, its type or its members
    /// refuses them.
    #[allow(clippy::too_many_arguments)] // a reference and its context
    pub(crate) fn table_ref(
        &mut self,
        of: &CondOf,
        node: Shared<crate::model::Node>,
        r: &XRef,
        path: &Key,
        members: &[Step],
        where_: &str,
        why: Option<&str>,
    ) -> Result<Found> {
        let (key, _) = self.param_ref(&r.name, path)?;
        let pkey = qname(&key);
        let name = as_written(&r.name, &pkey);
        let head = match why {
            Some(w) => w.to_string(),
            None => format!(
                "it reads parameter {name}, which this packet doesn't carry \
                 before it, so it is read from the current value table \
                 (CVT), the parameter's last recorded value, as the Green \
                 Book reads it (CCSDS 660.1-G-2, 3.4.4, p. 3-18; undefined \
                 168)"
            ),
        };
        let what = |why: &str| format!("{where_}: {head}; {why}");
        // A negative instance is a value recorded before the latest, which
        // the table keeps in a ring as deep as the references reach (the
        // user's ruling of 2026-12-22, Q151 and Q206: outside the
        // container, 3.4.4 settles it).
        let Ok(back) = u32::try_from(r.instance.unsigned_abs()) else {
            return unsupported(what(&format!(
                "instance {} is more values before the latest than the \
                 table can keep, at most {}: read a later instance",
                r.instance,
                u32::MAX
            )));
        };
        if r.instance > 0 {
            return unsupported(what(&format!(
                "instance {} is a value yet to come, which a condition can't \
                 wait for: read instance 0 or an earlier one",
                r.instance
            )));
        }
        // Each earlier value is kept in a ring made with the table, so
        // how far back the mission may reach is a limit of its setup.
        if back > self.history_depth {
            return unsupported(what(&format!(
                "instance {} reads the {}, and the table keeps at most {} \
                 earlier value{} of a parameter, each in room made when the \
                 table is made: read a later instance, or raise \
                 \u{1}--history-depth to {back} or more",
                r.instance,
                values_back(back),
                self.history_depth,
                if self.history_depth == 1 { "" } else { "s" }
            )));
        }
        // An alarm or ValidityCondition judges a packet's values, which
        // an algorithm may compute outputs from before or after it.
        let judged = matches!(
            of.ctx(),
            NoValueCtx::Alarm | NoValueCtx::Context | NoValueCtx::Validity
        );
        if self.is_algorithm_output(&key) {
            if judged {
                return crate::resolve::rejected_only(
                    "derivation-order",
                    where_,
                    &format!(
                        "{head}; an algorithm computes it, and XTCE doesn't \
                         say whether an alarm or ValidityCondition of a \
                         packet reads the output computed from that packet \
                         or the one before (undefined 185): compare a \
                         parameter a packet holds"
                    ),
                );
            }
            return unsupported(what(
                "an algorithm gives it values, which the run-time codec \
                 doesn't record in the table, as it runs no algorithms: \
                 compare a parameter a packet holds",
            ));
        }
        let withhold = ["withhold", "withhold-calibration"]
            .into_iter()
            .find(|r| self.resolve.is("validity-effect", r));
        let withheld = match (withhold, self.validity_condition(&pkey)) {
            (Some(reading), Some(_)) => {
                self.withheld_across(where_, &head, reading)?;
                true
            }
            _ => false,
        };
        let (vt, initial) = self.param_value_parts(&key)?;
        let (member, mvt) = walk_members(
            &vt,
            members,
            &format!("{where_}: criterion on {pkey}"),
        )?;
        if matches!(mvt.kind.as_str(), "array" | "aggregate") {
            return unsupported(what(&format!(
                "reading a whole {} from the table is not yet supported: \
                 compare one of its members or elements",
                mvt.kind
            )));
        }
        let raw = r.calibrated == Some(false)
            && self.table_raw(&vt, &mvt, &pkey, where_, &head)?;
        let starts = initial_at(&vt, initial.as_ref(), &member);
        if starts && back > 0 {
            self.initial_in_history(where_, &head, back)?;
        }
        // A value the table always has, as an initialValue gives it one,
        // reads as no value where it is withheld, or has no raw value: one
        // no packet gave, of a type whose raw value is kept apart.
        let rawless = raw && crate::dynxtce::interp::keeps_raw(&mvt);
        let unset = if starts && back == 0 && !withheld && !rawless {
            Unset::Absent
        } else {
            self.unset_reading(of.ctx(), where_, &head, back)?
        };
        if !self.table {
            self.kept_refusals(where_, &head, raw, withheld, of.ctx())?;
        }
        // The value the table starts with, which the generated codecs'
        // table takes from here.
        let first = initial.filter(|_| starts && member.is_empty());
        let local = self.local(&r.name, &pkey, mvt.clone());
        {
            let l = local.get_mut(&mut self.recs);
            l.table = Some(TableRef {
                path: member,
                unset,
                back,
                withheld,
                raw,
            });
            l.initial = first;
        }
        let calibrator = of.ctx() == NoValueCtx::Calibrator;
        self.table_reads.push(crate::model::TableRead {
            local,
            node,
            calibrator,
        });
        Ok((local, Vec::new(), mvt, ref_text(&pkey, members)))
    }

    /// Refuses, in a mission read for the generated codecs, what the
    /// values they keep (`docs/cvt-design.rst`, "Values the generated
    /// codecs keep, and the following packet") can't hold yet: a raw
    /// value kept apart from the value, and a value its ValidityCondition
    /// may withhold across packets, and a read in an alarm or a
    /// ValidityCondition, which the generated codecs judge apart from
    /// decoding, in functions that take no table. The run-time codec's
    /// table reads them all.
    ///
    /// # Arguments
    ///
    /// * `where_`   - What the reference is in, for the message.
    /// * `head`     - Words the refusal begins with, saying what is read.
    /// * `raw`      - Whether the raw value is read.
    /// * `withheld` - Whether a ValidityCondition may withhold the value.
    /// * `ctx`      - What reads it.
    ///
    /// # Errors
    ///
    /// Unsupported, for each of them, naming the run-time codec.
    fn kept_refusals(
        &self,
        where_: &str,
        head: &str,
        raw: bool,
        withheld: bool,
        ctx: NoValueCtx,
    ) -> Result<()> {
        if matches!(
            ctx,
            NoValueCtx::Alarm | NoValueCtx::Context | NoValueCtx::Validity
        ) {
            return unsupported(format!(
                "{where_}: {head}; the generated codecs read their table \
                 only as a packet is decoded or encoded, not yet in an alarm \
                 or a ValidityCondition, which they judge apart from \
                 decoding: decode such packets with the run-time codec \
                 (Mission::unpack_with), whose table they read"
            ));
        }
        let why = if raw {
            "the raw value kept apart from the value"
        } else if withheld {
            "a value its ValidityCondition may withhold across packets"
        } else {
            return Ok(());
        };
        unsupported(format!(
            "{where_}: {head}; the generated codecs don't keep {why} in \
             their table yet: decode such packets with the run-time codec \
             (Mission::unpack_with), whose table keeps it"
        ))
    }

    /// Refuses the ValidityCondition of a parameter that no container
    /// holds, whose value is one set, or its initialValue: under
    /// `--resolve-open validity-without-packet:reject`, the default,
    /// whatever it reads, as XTCE doesn't say whether or when such a
    /// condition is judged (undefined 192); and under
    /// `no-value-yet-validity:reject`, the default, where it reads
    /// another parameter that may have no value yet (undefined 129): one
    /// with no initialValue, or an earlier value of any. A processor may
    /// judge such a parameter's initialValue at its start (the user,
    /// 2026-12-25, Q480), and its condition reads the other parameter's
    /// last recorded value (undefined 168). The packets' own
    /// ValidityConditions are refused as they are bound (see
    /// [`Self::unset_reading`]). The other readings of
    /// `no-value-yet-validity` refuse nothing here. Under
    /// `validity-without-packet:never` its reject refuses nothing here
    /// either: the condition is never judged, so whether what it reads
    /// has a value yet never arises (the user, 2026-12-30, suite #202).
    /// It is reached so only under `on-set` and `on-set-and-initial`,
    /// which judge the condition but aren't built yet; `reject` refuses
    /// the parameter before it.
    ///
    /// A container holds each parameter that an IndirectParameterRefEntry
    /// of it can name (see [`Self::held_params`]). `alarm-reevaluation`
    /// (incomplete 17) is never reached for such a condition, whatever it
    /// reads: being judged again concerns a sample of the judged
    /// parameter arriving in its packet, and such a parameter never comes
    /// in one (the user, 2026-12-27, Q-174-A, and 2026-12-31, Q-vwp-3).
    ///
    /// # Errors
    ///
    /// Unsupported, naming the point and the readings that relax it.
    pub(crate) fn refuse_unheld_validity(&mut self) -> Result<()> {
        let unheld_refused =
            self.resolve.is("validity-without-packet", "reject");
        // A condition never judged reads nothing, whether or not what it
        // reads has a value yet (suite #202).
        let unset_refused = self.resolve.is("no-value-yet-validity", "reject")
            && !self.resolve.is("validity-without-packet", "never");
        if !unheld_refused && !unset_refused {
            return Ok(());
        }
        let held = self.held_params();
        for key in self.params.keys().to_vec() {
            if held.contains(&key) {
                continue;
            }
            let lkey = qname(&key);
            let Some((ppath, mc)) = self.validity_condition(&lkey) else {
                continue;
            };
            let own = self.params.get(&key).map(|(_, p)| p.name.clone());
            let shown = as_written(&own.unwrap_or_default(), &lkey);
            if unheld_refused {
                let tag = "validity-without-packet";
                return crate::resolve::rejected_offering(
                    tag,
                    &format!("parameter {shown}"),
                    "it has a ValidityCondition, but no container holds \
                     it, so its values come only from a command's \
                     ParameterToSet, the program's sets or its \
                     initialValue, and XTCE doesn't say whether or when \
                     such a value's ValidityCondition is judged \
                     (undefined 192); remove the ValidityCondition, or \
                     place the parameter in a container",
                    &crate::resolve::implemented_others(tag),
                );
            }
            if !unset_refused {
                continue;
            }
            let where_ = format!("validity condition of {shown}");
            for r in match_refs(mc) {
                // A reference that names nothing is refused where the
                // document's references are checked.
                let Ok((rkey, steps)) = self.param_ref(&r.name, &ppath) else {
                    continue;
                };
                // A value yet to come is a later instance, which this
                // point, about a value that may not have come yet, isn't.
                if rkey == key || r.instance > 0 {
                    continue;
                }
                let pkey = qname(&rkey);
                let starts = r.instance == 0
                    && match self.param_value_parts(&rkey) {
                        Ok((vt, initial)) => walk_members(&vt, &steps, "")
                            .map_or(true, |(m, _)| {
                                initial_at(&vt, initial.as_ref(), &m)
                            }),
                        Err(_) => true,
                    };
                if starts {
                    continue;
                }
                let head = format!(
                    "no packet holds the parameter, so its value is one set \
                     or its initialValue, and it reads parameter {}, from \
                     the current value table, the parameter's last recorded \
                     value, as the Green Book reads it (CCSDS 660.1-G-2, \
                     3.4.4, p. 3-18; undefined 168)",
                    as_written(&r.name, &pkey)
                );
                let back = u32::try_from(r.instance.unsigned_abs())
                    .unwrap_or(u32::MAX);
                self.unset_reading(NoValueCtx::Validity, &where_, &head, back)?;
            }
        }
        Ok(())
    }

    /// Finds the parameters that the document's containers hold: those
    /// each SequenceContainer's entries name, whether or not the
    /// container is abstract or supported, so that a parameter only an
    /// unsupported container holds still counts as one a packet holds.
    /// An IndirectParameterRefEntry holds each parameter that the value
    /// of its ParameterInstance can name, as compiling the entry finds
    /// them (see [`Compiler::nameable`]): a boolean's by its strings
    /// even under `--resolve-open indirect-boolean:reject`, which
    /// refuses the entry, as an unsupported container's are counted.
    ///
    /// # Returns
    ///
    /// Their keys.
    fn held_params(&mut self) -> HashSet<Key> {
        let mut held = HashSet::new();
        let containers: Vec<_> = self
            .containers
            .iter()
            .map(|(_, (p, c))| (p.clone(), *c))
            .collect();
        for (path, c) in containers {
            let path = &path;
            for e in &c.entry_list.items {
                let name = match e {
                    x::EntryListChoice::ParameterRefEntry(p) => {
                        &p.parameter_ref
                    }
                    x::EntryListChoice::ParameterSegmentRefEntry(p) => {
                        &p.parameter_ref
                    }
                    x::EntryListChoice::ArrayParameterRefEntry(p) => {
                        &p.parameter_ref
                    }
                    x::EntryListChoice::IndirectParameterRefEntry(i) => {
                        held.extend(self.indirect_held(i, path));
                        continue;
                    }
                    x::EntryListChoice::ContainerRefEntry(_)
                    | x::EntryListChoice::ContainerSegmentRefEntry(_)
                    | x::EntryListChoice::StreamSegmentEntry(_) => continue,
                };
                // A reference that names nothing is refused where the
                // container is compiled.
                if let Ok((k, _)) = self.param_ref(name, path) {
                    held.insert(k);
                }
            }
        }
        held
    }

    /// Lists the parameters an IndirectParameterRefEntry can name, for
    /// [`Self::held_params`].
    ///
    /// # Arguments
    ///
    /// * `e`    - The entry.
    /// * `path` - The key of the SpaceSystem it is in.
    ///
    /// # Returns
    ///
    /// Their keys; none where its ParameterInstance names nothing, or a
    /// value whose type can't be had or names no parameter, each of
    /// which is refused where the container is compiled.
    fn indirect_held(
        &mut self,
        e: &x::IndirectParameterRefEntryType,
        path: &Key,
    ) -> Vec<Key> {
        let r = &e.parameter_instance.parameter_ref;
        let Ok((rkey, steps)) = self.param_ref(r, path) else {
            return Vec::new();
        };
        let Ok((vt, _)) = self.param_value_parts(&rkey) else {
            return Vec::new();
        };
        let Ok((_, vt)) = walk_members(&vt, &steps, "") else {
            return Vec::new();
        };
        self.nameable(e.alias_name_space.as_deref(), &vt, path)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|(_, k)| k)
            .collect()
    }

    /// Checks that `--resolve-open withheld-across-packets` says what a
    /// condition reading a parameter from the current value table finds
    /// where the parameter's ValidityCondition may withhold its value
    /// (undefined 119; `docs/cvt-design.rst`, O3): under `no-value`, the
    /// only reading built, a value judged invalid reads as no value.
    ///
    /// # Arguments
    ///
    /// * `where_`  - What the condition is in, for the refusal.
    /// * `head`    - Words the refusal begins with, saying what the
    ///               condition reads and why from the table.
    /// * `reading` - The withhold reading of `validity-effect` in force.
    ///
    /// # Errors
    ///
    /// Unsupported, under `reject`, the default, naming the reading that
    /// relaxes it and those of `validity-effect` that withhold nothing.
    fn withheld_across(
        &self,
        where_: &str,
        head: &str,
        reading: &str,
    ) -> Result<()> {
        if self.resolve.is("withheld-across-packets", "no-value") {
            return Ok(());
        }
        crate::resolve::rejected_offering(
            "withheld-across-packets",
            where_,
            &format!(
                "{head}; it has a ValidityCondition, and under \
                 \u{2}--resolve-open validity-effect:{reading} a value \
                 whose condition doesn't hold is absent to its readers as \
                 though the packet didn't hold it, but XTCE doesn't say \
                 what a reader in another packet finds then (undefined \
                 119): no-value reads it as no value yet, as the \
                 condition's no-value-yet- point decides. \
                 \u{1}--resolve-open validity-effect:mark-only and \
                 \u{1}--resolve-open validity-effect:no-alarm withhold \
                 nothing"
            ),
            &["no-value"],
        )
    }

    /// Says whether a condition that compares a parameter's raw value
    /// (useCalibratedValue false), read from the current value table,
    /// reads a raw value apart from the value, and checks that
    /// `--resolve-open` reads what XTCE leaves open about it: for a value
    /// no packet gave, which has no raw value until something encodes it,
    /// `raw-of-unencoded` (incomplete 35; `docs/cvt-design.rst`, O5);
    /// for a parameter whose type has no data encoding, `raw-no-encoding`
    /// (incomplete 31). A raw value that is the value itself, as an
    /// uncalibrated integer's is, needs neither.
    ///
    /// # Arguments
    ///
    /// * `vt`     - The parameter's type.
    /// * `mvt`    - The type of the member or element compared, or the
    ///              parameter's.
    /// * `pkey`   - The parameter's name, for messages.
    /// * `where_` - What the condition is in, for the refusal.
    /// * `head`   - Words the refusal begins with, saying what the
    ///              condition reads and why from the table.
    ///
    /// # Returns
    ///
    /// Whether it reads a raw value kept apart from the value.
    ///
    /// # Errors
    ///
    /// Unsupported, under either point's `reject`, the default, naming
    /// the reading that relaxes it; as [`raw_form`]'s.
    fn table_raw(
        &self,
        vt: &VType,
        mvt: &VType,
        pkey: &str,
        where_: &str,
        head: &str,
    ) -> Result<bool> {
        if self.unencoded_value(vt) {
            if self.resolve.is("raw-no-encoding", "calibrated-as-raw") {
                return Ok(false);
            }
            return crate::resolve::rejected_offering(
                "raw-no-encoding",
                where_,
                &format!(
                    "{head}; it compares its raw value (useCalibratedValue \
                     false), and its type has no data encoding, so XTCE \
                     doesn't say what its raw value is (incomplete 31)"
                ),
                &["calibrated-as-raw"],
            );
        }
        if raw_is_value(mvt, &self.resolve)
            || !matches!(raw_form(mvt, pkey, where_)?, RawForm::Kept(_))
        {
            return Ok(false);
        }
        // A raw value worked out from the value, as a boolean's on an
        // integer encoding is, every value has.
        if !crate::dynxtce::interp::keeps_raw(mvt)
            || self.resolve.is("raw-of-unencoded", "no-value")
        {
            return Ok(true);
        }
        crate::resolve::rejected_offering(
            "raw-of-unencoded",
            where_,
            &format!(
                "{head}; it compares its raw value (useCalibratedValue \
                 false), which differs from its value, and a value no \
                 packet gave, such as its initialValue or one the program \
                 set, has none until something encodes it, and XTCE \
                 doesn't say what a reader finds then (incomplete 35): \
                 no-value reads it as no value yet, as the condition's \
                 no-value-yet- point decides"
            ),
            &["no-value"],
        )
    }

    /// Checks that `--resolve-open initial-in-history` says whether a
    /// parameter's initialValue is one of the values a negative instance
    /// read from the current value table counts back over (undefined 37;
    /// `docs/cvt-design.rst`, O4): `counts`, the initialValue the first
    /// value recorded, as Yamcs reads it; or `not-counted`, only values
    /// recorded after the table is made counting.
    ///
    /// # Arguments
    ///
    /// * `where_` - What the condition is in, for the refusal.
    /// * `head`   - Words the refusal begins with, saying what the
    ///              condition reads and why from the table.
    /// * `back`   - How many values before the latest it reads.
    ///
    /// # Errors
    ///
    /// Unsupported, under `reject`, the default, naming the readings that
    /// relax it.
    fn initial_in_history(
        &self,
        where_: &str,
        head: &str,
        back: u32,
    ) -> Result<()> {
        match self.resolve.get("initial-in-history") {
            "counts" | "not-counted" => Ok(()),
            _ => crate::resolve::rejected_offering(
                "initial-in-history",
                where_,
                &format!(
                    "{head}; it reads the {}, and the parameter has an \
                     initialValue, the \
                     value it starts with, but XTCE doesn't say whether \
                     that is one of the values recorded before the latest \
                     (undefined 37): counts makes it the first value \
                     recorded, and not-counted counts only the values \
                     recorded after it",
                    values_back(back)
                ),
                &["counts", "not-counted"],
            ),
        }
    }

    /// Gives what a comparison of a parameter read from the current value
    /// table gives while the table has no value of it: one with no
    /// initialValue that no packet has given yet (undefined 129), as the
    /// `--resolve-open` point of the condition's context reads it.
    ///
    /// # Arguments
    ///
    /// * `ctx`    - The condition's context.
    /// * `where_` - What the condition is in, for the refusal.
    /// * `head`   - Words the refusal begins with, saying what the
    ///              condition reads and why from the table.
    /// * `back`   - How many values before the latest the condition
    ///              reads: 0 for the latest, which an initialValue would
    ///              give the table from the start, or more for an earlier
    ///              one, which the table has no value of until that many
    ///              more have come, whatever the parameter starts with.
    ///
    /// # Returns
    ///
    /// The reading.
    ///
    /// # Errors
    ///
    /// Unsupported, under the point's `reject`, naming the readings that
    /// relax it; for an alarm's AlarmConditions, whose point's other
    /// readings tcs-xtce doesn't implement yet, always.
    fn unset_reading(
        &self,
        ctx: NoValueCtx,
        where_: &str,
        head: &str,
        back: u32,
    ) -> Result<Unset> {
        let why = if back == 0 {
            "it has no initialValue, so the table may have no value of it \
             yet, and XTCE doesn't say what a condition reading such a \
             parameter gives (undefined 129)"
                .to_string()
        } else {
            format!(
                "the table has no {} until that many values have come, and \
                 XTCE doesn't say what a condition reading such a value \
                 gives (undefined 129)",
                values_back(back)
            )
        };
        // An initialValue relaxes the refusal of the latest value only.
        let cure = if back == 0 {
            ". Giving the parameter an initialValue relaxes it too"
        } else {
            ""
        };
        self.no_value_reading(ctx, where_, head, &why, cure)
    }

    /// Gives what a comparison of a parameter with no value gives, as the
    /// `--resolve-open` point of the condition's context reads it
    /// (undefined 129), for [`Self::unset_reading`] and
    /// [`Self::own_packet_ref`].
    ///
    /// # Arguments
    ///
    /// * `ctx`    - The condition's context.
    /// * `where_` - What the condition is in, for the refusal.
    /// * `head`   - Words the refusal begins with, saying what the
    ///              condition reads and why it may have no value.
    /// * `why`    - Why the point is asked, after `head`.
    /// * `cure`   - Words the refusal ends with, saying what else relaxes
    ///              it, beginning with `. `, or "".
    ///
    /// # Returns
    ///
    /// The reading.
    ///
    /// # Errors
    ///
    /// Unsupported, under the point's `reject`, naming the readings that
    /// relax it; for an alarm's AlarmConditions, whose point's other
    /// readings tcs-xtce doesn't implement yet, always.
    fn no_value_reading(
        &self,
        ctx: NoValueCtx,
        where_: &str,
        head: &str,
        why: &str,
        cure: &str,
    ) -> Result<Unset> {
        let (point, offered): (&str, &[&str]) = match ctx {
            NoValueCtx::Alarm => {
                let cure = if cure.is_empty() {
                    ""
                } else {
                    ". Give the parameter an initialValue"
                };
                return unsupported(format!(
                    "{where_}: {head}; {why}: \u{2}--resolve-open \
                     no-value-yet-alarm:reject, the default, rejects it, \
                     and tcs-xtce doesn't implement its other readings \
                     yet{cure}"
                ));
            }
            NoValueCtx::Decode => {
                ("no-value-yet-decode", &["false", "true", "packet-error"])
            }
            NoValueCtx::Context => {
                ("no-value-yet-context", &["not-evaluated", "false", "true"])
            }
            NoValueCtx::Validity => {
                ("no-value-yet-validity", &["not-evaluated", "false", "true"])
            }
            NoValueCtx::Calibrator => {
                ("no-value-yet-calibrator", &["packet-error"])
            }
        };
        Ok(match self.resolve.get(point) {
            "false" => Unset::False,
            "true" => Unset::True,
            "packet-error" => Unset::Error,
            "not-evaluated" => Unset::Absent,
            _ => {
                return crate::resolve::rejected_offering(
                    point,
                    where_,
                    &format!("{head}; {why}{cure}"),
                    offered,
                )
            }
        })
    }

    /// Chooses, for a comparison on a parameter that a RepeatEntry lays
    /// out several times, the one copy that instance 0 names, as
    /// `--resolve-open instance-zero` places it (contradictory 28): such
    /// copies are one parameter laid out again, not an array, so that
    /// undefined 77, which is about comparing a whole array or aggregate,
    /// doesn't apply. `reject` refuses a reference where the packet holds
    /// the parameter more than once before it, as it refuses one to a
    /// parameter that two entries place; `last` reads the last copy, and
    /// `first-in-packet` the first, of the value [`instance_pick`] found
    /// and of each value read in its place.
    ///
    /// # Arguments
    ///
    /// * `r`      - The reference.
    /// * `pkey`   - The parameter's qualified name.
    /// * `local`  - The value [`instance_pick`] found.
    /// * `rest`   - The values read in its place, in order.
    /// * `where_` - What the reference is in, for error messages.
    ///
    /// # Returns
    ///
    /// `None` where neither `local` nor any of `rest` is such copies;
    /// otherwise the path into `local` and the type there, and each of
    /// `rest` whose path differs, with its own.
    ///
    /// # Errors
    ///
    /// Unsupported: where `instance-zero:reject` refuses it; for a
    /// negative instance, or for the last copy where another value gives
    /// the count, which tcs-xtce doesn't read yet; and where the values
    /// read in its place are of another type than the copy.
    fn one_copy(
        &self,
        r: &XRef,
        pkey: &str,
        local: &Shared<Local>,
        rest: &[Shared<Local>],
        where_: &str,
    ) -> Result<Option<OneCopy>> {
        let recs = &self.recs;
        let values = std::iter::once(local).chain(rest);
        if !values
            .clone()
            .any(|l| copies_of(l.get(recs).vt()).is_some())
        {
            return Ok(None);
        }
        let times = |c: &crate::model::Count| match c {
            crate::model::Count::Int(n) => format!("{n} times"),
            crate::model::Count::Dyn(_) => "as many times as another \
                                            value gives"
                .into(),
        };
        if r.instance != 0 {
            return unsupported(format!(
                "{where_}: instance {} of {pkey}, which a RepeatEntry lays \
                 out several times: counting back over a repeated entry's \
                 copies is not yet supported, though the document is \
                 valid: read instance 0",
                r.instance
            ));
        }
        let zero = self.resolve.get("instance-zero");
        let mut out: Vec<(Shared<Local>, Vec<PathStep>, Arc<VType>)> =
            Vec::new();
        for l in values {
            let lvt = l.get(recs).vt().clone();
            let Some((elem, count)) = copies_of(&lvt) else {
                out.push((*l, Vec::new(), lvt));
                continue;
            };
            let fixed = match count {
                crate::model::Count::Int(n) => Some(*n),
                crate::model::Count::Dyn(_) => None,
            };
            let i = match zero {
                "last" => match fixed {
                    Some(n) => n - 1,
                    None => {
                        return unsupported(format!(
                            "{where_}: instance 0 of {pkey}, which a \
                             RepeatEntry lays out as many times as another \
                             value gives, is its last copy under \
                             \u{2}--resolve-open instance-zero:last; reading \
                             the last copy where the count isn't fixed is \
                             not yet supported, though the document is \
                             valid: give the RepeatEntry a FixedValue \
                             Count, or \u{1}--resolve-open \
                             instance-zero:first-in-packet"
                        ));
                    }
                },
                "first-in-packet" => 0,
                _ => {
                    return crate::resolve::rejected(
                        "instance-zero",
                        where_,
                        &format!(
                            "instance 0 of {pkey}, which the packet holds \
                             {} before it, as a RepeatEntry lays it out, is \
                             the last of them by one reading and the first \
                             by another (contradictory 28)",
                            times(count)
                        ),
                    );
                }
            };
            let step = PathStep::Index(Index {
                i,
                count: fixed,
                stride: 0,
                per: 1,
                need: 0,
            });
            out.push((*l, vec![step], elem.clone()));
        }
        let (_, member, vt) = out.remove(0);
        // A value read in its place must be of the copy's type.
        for (l, _, t) in &out {
            if t.kind != vt.kind || t.key != vt.key {
                return unsupported(format!(
                    "{where_}: it reads {pkey}, a copy of whose repeated \
                     entry is of type {}, but in its place, where the packet \
                     leaves it out, {}, of type {}. Choosing between values \
                     of different types is not yet supported, though the \
                     document is valid: read a value the packet always \
                     holds",
                    vt.key,
                    l.get(recs).name,
                    t.key
                ));
            }
        }
        let copies = out
            .into_iter()
            .filter(|(_, p, _)| *p != member)
            .map(|(l, p, _)| (l, p))
            .collect();
        Ok(Some((member, vt, copies)))
    }

    /// Refuses a command entry's IncludeCondition on an argument whose
    /// entry comes after it in the command (contradictory 79), as
    /// `--resolve-open forward-argument-condition:reject` does, offering
    /// `given-value`; or, under `given-value`, where the later entry is
    /// repeated or holds part of an array, which it doesn't read.
    ///
    /// # Arguments
    ///
    /// * `name`   - The argument's name, as the reference writes it.
    /// * `where_` - What the condition is in, for the message.
    ///
    /// # Returns
    ///
    /// Never.
    ///
    /// # Errors
    ///
    /// Always Unsupported.
    fn later_argument<T>(&self, name: &str, where_: &str) -> Result<T> {
        let name = repr(name);
        if self.resolve.is("forward-argument-condition", "given-value") {
            return unsupported(format!(
                "{where_}: an IncludeCondition compares argument {name}, \
                 whose entry comes after it in the command and is repeated \
                 or holds only part of an array; \u{2}--resolve-open \
                 forward-argument-condition:given-value compares the value the \
                 program gives an argument only where its later entry \
                 holds it whole and once: compare a value encoded before \
                 the condition, or give {name} such an entry"
            ));
        }
        crate::resolve::rejected_offering(
            "forward-argument-condition",
            where_,
            &format!(
                "an IncludeCondition compares argument {name}, whose entry \
                 comes after it in the command; the Green Book (5.8.4) says \
                 a condition \"cannot refer 'forward'\", though its own \
                 example there does (contradictory 79). A program building \
                 the command gives {name} a value, but a command being \
                 decoded doesn't hold it yet where the condition is read, \
                 so given-value tests the value given when the command is \
                 built, and refuses to decode such a command"
            ),
            &["given-value"],
        )
    }

    /// Finds the value that a reference names among those decoded before
    /// it, if it is one.
    ///
    /// # Arguments
    ///
    /// * `r`       - The reference.
    /// * `path`    - The key of the SpaceSystem it is written in.
    /// * `scope`   - The values decoded before it.
    /// * `where_`  - What it is in, for error messages.
    /// * `arg_key` - In a command, gives the key of an argument from its name;
    ///               `None` elsewhere.
    ///
    /// # Returns
    ///
    /// The value's Local and those read in its place where the packet
    /// leaves it out (see [`instance_pick`]), or None if it isn't decoded
    /// before; the key of the parameter or argument; and the path to a
    /// member.
    ///
    /// # Errors
    ///
    /// Unsupported, if the reference doesn't resolve.
    fn ref_local(
        &self,
        r: &XRef,
        path: &Key,
        scope: &[Shared<Local>],
        where_: &str,
        arg_key: ArgKey<'_>,
    ) -> Result<(Option<Pick>, String, Vec<Step>)> {
        let (pkey, members) = if r.arg {
            let Some(ak) = arg_key else {
                return invalid(format!(
                    "{where_}: comparison of argument {} outside a command",
                    repr(&r.name)
                ));
            };
            let (base, members) = member_path(&r.name)?;
            (ak(&base)?, members)
        } else {
            let (k, m) = self.param_ref(&r.name, path)?;
            (qname(&k), m)
        };
        let found = instance_pick(
            scope,
            &pkey,
            r.instance,
            where_,
            &self.resolve,
            &self.recs,
        )?;
        Ok((found, pkey, members))
    }

    /// Finds the value of a packet that an input of a custom algorithm
    /// names.
    ///
    /// # Arguments
    ///
    /// * `ch`     - The input.
    /// * `path`   - The key of the SpaceSystem it is written in.
    /// * `scope`  - The packet's values.
    /// * `where_` - What it is in, for error messages.
    ///
    /// # Returns
    ///
    /// The value's Local, or None for a constant.
    ///
    /// # Errors
    ///
    /// Unsupported, if the value isn't in the packet, or the reference
    /// doesn't resolve.
    pub(crate) fn input_local(
        &self,
        ch: &InputRef<'_>,
        path: &Key,
        scope: &[Shared<Local>],
        where_: &str,
    ) -> Result<Option<Shared<Local>>> {
        let Some(r) = input_xref(ch) else {
            return Ok(None);
        };
        match self.ref_local(&r, path, scope, where_, None)? {
            (Some((local, rest)), pkey, _) if !rest.is_empty() => {
                not_yet_picked(where_, &pkey, local.get(&self.recs))
            }
            (Some((local, _)), ..) => Ok(Some(local)),
            (None, pkey, _) => not_decoded(where_, &pkey),
        }
    }

    /// Says whether a telemetry packet carries a parameter a condition
    /// names: an entry before the condition, or one after it, which
    /// `--resolve-open forward-condition` settles (undefined 168).
    ///
    /// # Arguments
    ///
    /// * `name`  - The reference, as written.
    /// * `path`  - The key of the SpaceSystem it is written in.
    /// * `scope` - The values decoded before the condition.
    ///
    /// # Returns
    ///
    /// Whether it carries it; true for a reference that doesn't resolve,
    /// which compiling the condition refuses.
    fn carries(&self, name: &str, path: &Key, scope: &[Shared<Local>]) -> bool {
        let Ok((k, _)) = self.param_ref(name, path) else {
            return true;
        };
        let key = qname(&k);
        self.ahead.contains(&key)
            || scope.iter().any(|l| l.get(&self.recs).key == key)
    }

    /// Leaves out of a telemetry entry's IncludeCondition each comparison
    /// on a parameter its packet doesn't carry, as
    /// `--match-implementation include-condition-outside-packet:yamcs`
    /// reads it (undefined 168): such a comparison is false, so a
    /// ComparisonList or ANDedConditions that has one is false, and
    /// ORedConditions keep their other terms.
    ///
    /// # Arguments
    ///
    /// * `m`       - The condition.
    /// * `path`    - The key of the SpaceSystem it is written in.
    /// * `scope`   - The values decoded before it.
    /// * `missing` - Where the parameters not carried are added, as
    ///               written, each once.
    ///
    /// # Returns
    ///
    /// What is left of it. A CustomAlgorithm is kept whole: its inputs
    /// aren't comparisons, and compiling it refuses one the packet lacks.
    pub fn prune_outside(
        &self,
        m: &x::MatchCriteriaType,
        path: &Key,
        scope: &[Shared<Local>],
        missing: &mut Vec<String>,
    ) -> Pruned<x::MatchCriteriaType> {
        use x::BooleanExpressionChoice as B;
        use x::MatchCriteriaChoice as M;
        let mut lacks = |name: &str| {
            let out = !self.carries(name, path, scope);
            if out && !missing.iter().any(|n| n == name) {
                missing.push(name.to_string());
            }
            out
        };
        let choice = match &m.choice {
            M::Comparison(c) => {
                return if lacks(&c.parameter_ref) {
                    Pruned::Never
                } else {
                    Pruned::Kept
                };
            }
            M::ComparisonList(l) => {
                // Each is looked at, so that every one not carried is
                // named.
                let n = l.comparison.iter().filter(|c| lacks(&c.parameter_ref));
                return if n.count() > 0 {
                    Pruned::Never
                } else {
                    Pruned::Kept
                };
            }
            M::CustomAlgorithm(_) => return Pruned::Kept,
            M::BooleanExpression(b) => match &b.choice {
                B::Condition(c) => {
                    if check_lacks(c, &mut lacks) {
                        return Pruned::Never;
                    }
                    return Pruned::Kept;
                }
                B::ANDedConditions(a) => match prune_and(a, &mut lacks) {
                    Pruned::Kept => return Pruned::Kept,
                    Pruned::Never => return Pruned::Never,
                    Pruned::Rest(a) => B::ANDedConditions(a),
                },
                B::ORedConditions(o) => match prune_or(o, &mut lacks) {
                    Pruned::Kept => return Pruned::Kept,
                    Pruned::Never => return Pruned::Never,
                    Pruned::Rest(o) => B::ORedConditions(o),
                },
            },
        };
        let b = match &m.choice {
            M::BooleanExpression(b) => b,
            _ => unreachable!("only a BooleanExpression is rebuilt"),
        };
        Pruned::Rest(x::MatchCriteriaType {
            at: m.at,
            choice: M::BooleanExpression(x::BooleanExpressionType {
                at: b.at,
                choice,
            }),
        })
    }

    /// Compiles a comparison: `ref <op> text`, or with `other`, `ref <op>
    /// other`. A reference with `useCalibratedValue` false compares its
    /// raw value (see [`raw_form`]).
    ///
    /// # Arguments
    ///
    /// * `r`       - The reference to the value compared.
    /// * `op`      - The comparison operator, such as `==`.
    /// * `text`    - The value compared with, as written, or `None`.
    /// * `path`    - The key of the SpaceSystem it is written in.
    /// * `scope`   - The values decoded before it.
    /// * `where_`  - What it is in, for error messages.
    /// * `arg_key` - In a command, gives the key of an argument from its name;
    ///               `None` elsewhere.
    /// * `other`   - A second value to compare with, or `None`.
    ///
    /// # Returns
    ///
    /// The Criterion; for an enumeration label that stands for more than
    /// one raw value, terms holding for each of them, and for the raw
    /// text of a boolean compared with another value, terms holding for
    /// each text.
    ///
    /// # Errors
    ///
    /// Unsupported, if the operator doesn't fit the values, a value
    /// compared with another has an IncludeCondition, the comparison is
    /// of a raw value tcs-xtce doesn't keep, or it orders a label of more
    /// than one raw value.
    #[allow(clippy::too_many_arguments)] // a comparison and its context
    pub(crate) fn comparison(
        &mut self,
        r: &XRef,
        op: &str,
        text: Option<&str>,
        path: &Key,
        scope: &[Shared<Local>],
        where_: &str,
        arg_key: ArgKey<'_>,
        other: Option<&XRef>,
    ) -> Result<Term> {
        let a = self.side(r, path, scope, where_, arg_key, false)?;
        let b = match other {
            Some(o) => Some(self.side(o, path, scope, where_, arg_key, false)?),
            None => None,
        };
        let picks = (
            (a.local, a.fallback.clone()),
            b.as_ref().map(|b| (b.local, b.fallback.clone())),
        );
        let mut copies = a.copy_paths.clone();
        if let Some(b) = &b {
            copies.extend(b.copy_paths.iter().cloned());
        }
        let t = self.compare_sides(a, b, op, text, where_)?;
        self.set_fallbacks(&t, &picks.0, picks.1.as_ref(), &copies);
        Ok(t)
    }

    /// Gives each criterion of a comparison's term that reads a side's
    /// value the values read in its place where the packet leaves it out.
    ///
    /// # Arguments
    ///
    /// * `t`      - The comparison's term.
    /// * `a`      - The first side's value and the values read in its
    ///              place.
    /// * `b`      - The same for the second side, for a comparison of two.
    /// * `copies` - The values among them read at a path of their own
    ///              (see [`Criterion::copy_paths`]).
    fn set_fallbacks(
        &mut self,
        t: &Term,
        a: &Pick,
        b: Option<&Pick>,
        copies: &[(Shared<Local>, Vec<PathStep>)],
    ) {
        let mut crits = Vec::new();
        each_criterion(t, &mut crits, &self.recs);
        for c in crits {
            let c = c.get_mut(&mut self.recs);
            c.copy_paths = copies.to_vec();
            for (side, rest) in std::iter::once(a).chain(b) {
                if c.local.same(side) {
                    c.fallback.clone_from(rest);
                }
                if c.other.is_some_and(|o| o.same(side)) {
                    c.other_fallback.clone_from(rest);
                }
            }
        }
    }

    /// Compiles a comparison of the sides [`Compiler::comparison`] found.
    ///
    /// # Arguments
    ///
    /// * `a`      - The value compared.
    /// * `b`      - A second value to compare with, or `None`.
    /// * `op`     - The comparison operator, such as `==`.
    /// * `text`   - The value compared with, as written, or `None`.
    /// * `where_` - What it is in, for error messages.
    ///
    /// # Returns
    ///
    /// The term, as [`Compiler::comparison`] gives it, without the values
    /// read in the sides' places.
    ///
    /// # Errors
    ///
    /// As [`Compiler::comparison`].
    fn compare_sides(
        &mut self,
        a: Side,
        b: Option<Side>,
        op: &str,
        text: Option<&str>,
        where_: &str,
    ) -> Result<Term> {
        if op != "==" && op != "!=" && !a.ordered() {
            self.order_kind(&a, op, where_)?;
        }
        if let Some(b) = b {
            return self.two_values(a, b, op, where_);
        }
        // Nothing says what a comparison of an absent value with a
        // constant gives (undefined 34): refused, absent below every
        // value, as tcs-xtce 0 read it, or false. A value the packet may
        // leave out is absent only where those read in its place are too.
        if a.last().get(&self.recs).optional
            && self.resolve.is("absent-compare", "reject")
        {
            return crate::resolve::rejected(
                "absent-compare",
                where_,
                &format!(
                    "comparison {} {op} {}, where {} has an \
                     IncludeCondition, so may be absent, and XTCE doesn't \
                     say what a comparison of an absent value with a \
                     constant gives (undefined 34)",
                    a.name,
                    text.unwrap_or(""),
                    a.name
                ),
            );
        }
        if matches!(a.vt.kind.as_str(), "array" | "aggregate") {
            let lit = text.expect("a value to compare with");
            return self.whole_compare(&a, op, lit, where_);
        }
        if a.is_text() && op != "==" && op != "!=" {
            // Ordered as text, as order-kinds:natural asks.
            let lit = text.expect("a value to compare with");
            let ctext = format!("{} {op} {lit}", a.name);
            return Ok(self.text_order(&a, op, lit, &ctext));
        }
        let Side {
            local,
            path: member,
            vt,
            name: pkey,
            raw,
            ..
        } = a;
        let target = if member.is_empty() {
            None
        } else {
            Some(vt.clone())
        };
        let text = text.expect("a value to compare with");
        let ctext = format!("{pkey} {op} {text}");
        // The field's type, when what is compared is what it holds: its
        // raw value, or a value without a calibrator.
        let field: Option<&VType> = match &raw {
            Some(RawForm::Kept(rt)) => Some(rt),
            Some(_) => Some(&vt),
            None if vt.calibrator.is_none() => Some(&vt),
            None => None,
        };
        // A value too large is refused, as two annotations say, or cut
        // to the field's bits, as a third does (contradictory 11).
        let cut = match self.resolve.get("compare-range") {
            "truncate" => match field {
                Some(f) => truncated(f, text, where_)?,
                None => None,
            },
            _ => None,
        };
        let text = cut.as_deref().unwrap_or(text);
        let (value, kept) = match &raw {
            Some(form) => (
                raw_literal(&vt, form, text, where_, &self.resolve)?,
                matches!(form, RawForm::Kept(_)),
            ),
            None => (
                literal(
                    &vt,
                    text,
                    false,
                    where_,
                    ValueRules {
                        leap: &self.leap,
                        resolve: &self.resolve,
                        bools: BoolForm::XsBoolean,
                    },
                )?,
                false,
            ),
        };
        let value = self.float_value(value, field, &pkey, text, where_)?;
        let spans: Vec<(i64, i64)> = if vt.kind == "enum" && raw.is_none() {
            vt.labels
                .iter()
                .filter(|l| l.label == text.trim())
                .map(|l| (l.value, l.max_value))
                .collect()
        } else {
            Vec::new()
        };
        // Nothing says how a label of several raw values orders
        // (undefined 50): refused, or by its first Enumeration's value,
        // which the value read from it is.
        let by_first = self.resolve.is("enum-order", "first-value")
            && op != "=="
            && op != "!=";
        if !by_first
            && (spans.len() > 1
                || spans.first().is_some_and(|(lo, hi)| lo != hi))
        {
            if op != "==" && op != "!=" {
                return unsupported(format!(
                    "{where_}: {op} with label {} of {pkey}, which stands \
                     for more than one raw value, so it has no one place \
                     in their order; compare with == or !=, or give \
                     \x01--resolve-open enum-order:first-value to order it by \
                     the value of its first Enumeration",
                    repr(text)
                ));
            }
            return Ok(label_term(
                &local,
                op,
                &spans,
                &ctext,
                &member,
                target,
                &mut self.recs,
            ));
        }
        let target = match &raw {
            Some(RawForm::Kept(t)) => Some(t.clone()),
            _ => target,
        };
        Ok(Term::Criterion(Shared::new(
            &mut self.recs,
            Criterion {
                local,
                op: op.into(),
                value: Some(value),
                text: ctext,
                path: member,
                target,
                other: None,
                other_path: Vec::new(),
                other_target: None,
                raw: kept,
                other_raw: false,
                fallback: Vec::new(),
                other_fallback: Vec::new(),
                copy_paths: Vec::new(),
            },
        )))
    }

    /// Gives the float a value of the document is compared as: at double
    /// precision, or at its field's, as the schema's "truncated" to its
    /// size may mean (undefined 49).
    ///
    /// # Arguments
    ///
    /// * `value`  - The value, as read.
    /// * `field`  - The type of the field compared, when what is compared
    ///              is what it holds, or `None`.
    /// * `pkey`   - The name of what is compared, for messages.
    /// * `text`   - The value as written, for messages.
    /// * `where_` - What it is in, for messages.
    ///
    /// # Returns
    ///
    /// The value compared.
    ///
    /// # Errors
    ///
    /// Invalid, if `float-compare` refuses it, or it is outside what the
    /// field holds under `float-compare:encoded`.
    fn float_value(
        &self,
        value: Lit,
        field: Option<&VType>,
        pkey: &str,
        text: &str,
        where_: &str,
    ) -> Result<Lit> {
        // A float is compared at double precision, or at its field's, as
        // the schema's "truncated" to its size may mean (undefined 49).
        Ok(match (&value, field.map(|f| &f.enc)) {
            (Lit::Float(y), Some(Encoding::Float(e)))
                if self.resolve.is("float-compare", "reject")
                    && crate::dynxtce::interp::float_held(e, *y)
                        != Some(*y) =>
            {
                return crate::resolve::rejected(
                    "float-compare",
                    where_,
                    &format!(
                        "value {} isn't one the float encoding of {pkey} \
                         holds exactly, so it is compared as a double by \
                         one reading and at the encoding's precision by \
                         another (undefined 49)",
                        repr(text)
                    ),
                );
            }
            (Lit::Float(y), Some(Encoding::Float(e)))
                if self.resolve.is("float-compare", "encoded") =>
            {
                match crate::dynxtce::interp::float_held(e, *y) {
                    Some(h) => Lit::Float(h),
                    None => {
                        return invalid(format!(
                            "{where_}: value {} is outside what the float \
                             encoding of {pkey} holds, so it can't be \
                             compared at that encoding's precision, as \
                             \x02--resolve-open float-compare:encoded asks; \
                             write a value the encoding holds",
                            repr(text)
                        ))
                    }
                }
            }
            _ => value,
        })
    }

    /// Compiles `==` or `!=` on a whole array or aggregate and a value
    /// written as a JSON initialValue is, as `--resolve-open
    /// compare-whole:json-equal` asks: equal when every element and
    /// member is.
    ///
    /// # Arguments
    ///
    /// * `a`      - The array or aggregate compared.
    /// * `op`     - The comparison operator.
    /// * `lit`    - The value compared with, as written.
    /// * `where_` - What it is in, for error messages.
    ///
    /// # Returns
    ///
    /// The terms: for `==`, all of the elements' and members' criteria;
    /// for `!=`, any of theirs.
    ///
    /// # Errors
    ///
    /// Unsupported, for an operator that orders, or an array whose size
    /// varies; Invalid, if the value isn't one of the type, or leaves out
    /// a member; and as [`Compiler::float_value`] says.
    fn whole_compare(
        &mut self,
        a: &Side,
        op: &str,
        lit: &str,
        where_: &str,
    ) -> Result<Term> {
        let ctext = format!("{} {op} {lit}", a.name);
        if op != "==" && op != "!=" {
            return unsupported(format!(
                "{where_}: {op} on {}, a whole {}, which \x02--resolve-open \
                 compare-whole:json-equal compares only with == and !=",
                a.name, a.vt.kind
            ));
        }
        let value = super::json::compound_initial(
            &a.vt,
            lit,
            None,
            where_,
            ValueRules {
                leap: &self.leap,
                resolve: &self.resolve,
                bools: BoolForm::XsBoolean,
            },
        )?;
        let mut leaves = Vec::new();
        whole_leaves(
            &a.vt,
            a.path.clone(),
            &value,
            &a.name,
            where_,
            &mut leaves,
        )?;
        let mut terms = Vec::with_capacity(leaves.len());
        for (path, vt, v) in leaves {
            let field = vt.calibrator.is_none().then_some(vt.as_ref());
            let v = self.float_value(v, field, &a.name, lit, where_)?;
            let spans: Vec<(i64, i64)> = match (&vt.enc, vt.kind.as_str(), &v) {
                (_, "enum", Lit::Int(n)) => {
                    let named = vt
                        .labels
                        .iter()
                        .find(|l| BigInt::from(l.value) == *n)
                        .map(|l| l.label.clone());
                    vt.labels
                        .iter()
                        .filter(|l| Some(&l.label) == named.as_ref())
                        .map(|l| (l.value, l.max_value))
                        .collect()
                }
                _ => Vec::new(),
            };
            if spans.len() > 1 || spans.first().is_some_and(|(l, h)| l != h) {
                terms.push(label_term(
                    &a.local,
                    op,
                    &spans,
                    &ctext,
                    &path,
                    Some(vt.clone()),
                    &mut self.recs,
                ));
                continue;
            }
            terms.push(Term::Criterion(Shared::new(
                &mut self.recs,
                Criterion {
                    local: a.local,
                    op: op.into(),
                    value: Some(v),
                    text: ctext.clone(),
                    path,
                    target: Some(vt),
                    other: None,
                    other_path: Vec::new(),
                    other_target: None,
                    raw: false,
                    other_raw: false,
                    fallback: Vec::new(),
                    other_fallback: Vec::new(),
                    copy_paths: Vec::new(),
                },
            )));
        }
        Ok(self.join(op == "!=", terms, &ctext))
    }

    /// Finds one side of a comparison: the value a reference names, and
    /// how its raw value is read if the reference reads that. A raw
    /// value that differs from the value held is then kept beside it.
    ///
    /// # Arguments
    ///
    /// * `r`       - The reference.
    /// * `path`    - The key of the SpaceSystem it is written in.
    /// * `scope`   - The values decoded before it.
    /// * `where_`  - What it is in, for error messages.
    /// * `arg_key` - In a command, gives the key of an argument from its name;
    ///               `None` elsewhere.
    /// * `whole`   - Whether an array or aggregate may be the value, as a
    ///               custom algorithm's input may.
    ///
    /// # Returns
    ///
    /// The side.
    ///
    /// # Errors
    ///
    /// Unsupported, if the value isn't decoded before, is an array or
    /// aggregate without `whole`, or is a raw value tcs-xtce doesn't
    /// keep: one [`raw_form`] refuses, or one past the [`RAW_MEMBERS`]
    /// members and elements of one value whose raw values it keeps.
    fn side(
        &mut self,
        r: &XRef,
        path: &Key,
        scope: &[Shared<Local>],
        where_: &str,
        arg_key: ArgKey<'_>,
        whole: bool,
    ) -> Result<Side> {
        // A condition reads a value the packet left out from the current
        // value table (undefined 37, settled); an algorithm's input, the
        // only side that may be whole, is given it absent.
        let reader = if whole {
            Reader::Input
        } else {
            Reader::Condition
        };
        let mut copy_paths = Vec::new();
        let ((local, member, vt, name), fallback) = if whole {
            self.value_ref_pick(r, path, scope, where_, arg_key, reader)?
        } else {
            let (found, rest, copies) =
                self.value_ref_copy(r, path, scope, where_, arg_key, reader)?;
            copy_paths = copies;
            // Nothing says how a whole array or aggregate is compared
            // (undefined 77): refused, or with == and != only, as a JSON
            // initialValue gives it.
            if matches!(found.2.kind.as_str(), "array" | "aggregate")
                && self.resolve.is("compare-whole", "reject")
            {
                return crate::resolve::rejected(
                    "compare-whole",
                    where_,
                    &format!(
                        "a criterion on {}, which is a whole {}, and XTCE \
                         gives no form for a value to compare it with \
                         (undefined 77)",
                        found.3, found.2.kind
                    ),
                );
            }
            (found, rest)
        };
        // useCalibratedValue reads alike for parameters and arguments: an
        // argument's comparison is the same as a parameter's, the
        // calibrated value by default (contradictory 38, settled by the
        // schema's ArgumentInstanceRefType).
        let raw = if self.received && local.get(&self.recs).computed() {
            // A checksum field holds no field of the record: an alarm
            // reads the value received, kept beside them. It is a plain
            // unsigned integer, whose raw value is the value.
            Some(RawForm::Kept(vt.clone()))
        } else if r.calibrated == Some(false)
            && !raw_is_value(&vt, &self.resolve)
        {
            Some(raw_form(&vt, &name, where_)?)
        } else {
            None
        };
        if let Some(RawForm::Kept(t)) = &raw {
            for l in std::iter::once(&local).chain(&fallback) {
                let at = copy_paths
                    .iter()
                    .find(|(c, _)| c.same(l))
                    .map_or(&member, |(_, p)| p)
                    .clone();
                self.keep_raw(l, &at, t, &name, where_)?;
            }
        }
        Ok(Side {
            local,
            fallback,
            copy_paths,
            path: member,
            vt,
            name,
            raw,
        })
    }

    /// Has decoding and encoding keep a value's raw value, or a member's or
    /// element's, beside the value itself, for something that reads it:
    /// a comparison, or a MathOperationCalibrator's operand, with
    /// `useCalibratedValue` false.
    ///
    /// # Arguments
    ///
    /// * `local`  - The value.
    /// * `member` - The member and element steps into it; empty for the
    ///              whole value.
    /// * `t`      - The raw value's type.
    /// * `name`   - The value's name, for the message.
    /// * `where_` - What reads it, for the message.
    ///
    /// # Errors
    ///
    /// Unsupported, for a member or element past the [`RAW_MEMBERS`] of
    /// one value whose raw values tcs-xtce keeps.
    pub(super) fn keep_raw(
        &mut self,
        local: &Shared<Local>,
        member: &[PathStep],
        t: &Arc<VType>,
        name: &str,
        where_: &str,
    ) -> Result<()> {
        let l = local.get_mut(&mut self.recs);
        if member.is_empty() {
            if l.raw.is_none() {
                l.raw = Some(t.clone());
            }
        } else if l.raw_member(member).is_none() {
            if l.raw_members.len() == RAW_MEMBERS {
                return unsupported(format!(
                    "{where_}: the raw value of {name}, past the \
                     {RAW_MEMBERS} members and elements of one value whose \
                     raw values tcs-xtce keeps"
                ));
            }
            l.raw_members.push((member.to_vec(), t.clone()));
        }
        Ok(())
    }

    /// Refuses `<`, `<=`, `>` or `>=` on a boolean, a string, binary data
    /// or a boolean's raw text, which XTCE gives no order (undefined 78),
    /// unless `--resolve-open order-kinds:natural` orders them.
    ///
    /// # Arguments
    ///
    /// * `s`      - The side ordered.
    /// * `op`     - The comparison operator.
    /// * `where_` - What it is in, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, naming the issue, unless the order is natural.
    fn order_kind(&self, s: &Side, op: &str, where_: &str) -> Result<()> {
        if self.resolve.is("order-kinds", "natural") {
            return Ok(());
        }
        crate::resolve::rejected(
            "order-kinds",
            where_,
            &format!(
                "{op} on {} {}, which XTCE allows but gives no order: false \
                 before true, text by character and bytes by value are one \
                 reading (undefined 78)",
                s.described(),
                s.name
            ),
        )
    }

    /// Compiles a comparison of two values of the packet.
    ///
    /// # Arguments
    ///
    /// * `a`      - The value compared.
    /// * `b`      - The value it is compared with.
    /// * `op`     - The comparison operator, such as `==`.
    /// * `where_` - What it is in, for error messages.
    ///
    /// # Returns
    ///
    /// The Criterion; for the raw text of a boolean, terms holding for
    /// each text.
    ///
    /// # Errors
    ///
    /// Unsupported, if either has an IncludeCondition and
    /// `--resolve-open absent-compare` is `reject`, or is a boolean's raw
    /// text; if the two are of different kinds (undefined 79), but for an
    /// integer and a float under `--resolve-open compare-kinds:numeric`;
    /// if they are integers of different types under
    /// `compare-kinds:reject`; or if they are of a kind that isn't
    /// compared with another.
    fn two_values(
        &mut self,
        a: Side,
        b: Side,
        op: &str,
        where_: &str,
    ) -> Result<Term> {
        let text = format!("{} {op} {}", a.name, b.name);
        if let Some(w) = [&a, &b]
            .into_iter()
            .find(|s| matches!(s.vt.kind.as_str(), "array" | "aggregate"))
        {
            return unsupported(format!(
                "{where_}: comparison {text} of {}, a whole {}, with another \
                 value; \x02--resolve-open compare-whole:json-equal compares \
                 one only with a value written as a JSON initialValue is",
                w.name, w.vt.kind
            ));
        }
        let absent = [&a, &b]
            .into_iter()
            .find(|s| s.last().get(&self.recs).optional)
            .map(|s| s.name.clone());
        if let Some(name) = absent {
            // Nothing says what a comparison with an absent value gives
            // (undefined 34): refused, absent below every value, or false.
            // tcs-xtce 0 refused it, though it read a comparison with a
            // constant as optional does, and so its pin refuses it.
            let pinned = self.resolve.pinned("absent-compare") == Some(0);
            if pinned || self.resolve.is("absent-compare", "reject") {
                return crate::resolve::rejected_as(
                    "absent-compare",
                    where_,
                    &format!(
                        "comparison {text}, where {name} has an \
                         IncludeCondition, so may be absent, and XTCE \
                         doesn't say what a comparison with an absent \
                         value gives (undefined 34)"
                    ),
                    pinned,
                );
            }
            if a.is_text() || b.is_text() {
                return unsupported(format!(
                    "{where_}: comparison {text} of the raw text of a \
                     boolean, where {name} may be absent; compare the \
                     boolean's value instead"
                ));
            }
        }
        // The raw text of a boolean held as text, with that of another or
        // with a string.
        let texts = |x: &Side, y: &Side| {
            x.is_text() && (y.is_text() || y.kind() == "string")
        };
        if texts(&a, &b) {
            return Ok(self.text_terms(&a, &b, op, &text));
        }
        if texts(&b, &a) {
            return Ok(self.text_terms(&b, &a, flipped(op), &text));
        }
        // An integer and a float, which compare-kinds:numeric compares as
        // their values do, exactly (undefined 79); reject and same-kind,
        // as tcs-xtce did before 1.0, refuse them.
        let numeric = self.resolve.is("compare-kinds", "numeric");
        let mixed = !a.is_text()
            && !b.is_text()
            && matches!(
                (a.kind(), b.kind()),
                ("int", "float") | ("float", "int")
            );
        if mixed && !numeric {
            return crate::resolve::refused_under(
                &self.resolve,
                "compare-kinds",
                where_,
                &format!(
                    "comparison of {} {} and {} {}, an integer and a float, \
                     which XTCE doesn't say how to compare (undefined 79)",
                    a.described(),
                    a.name,
                    b.described(),
                    b.name
                ),
                &["numeric"],
            );
        }
        if mixed {
            if let Some(w) = [&a, &b].into_iter().find(|s| s.compared().wide())
            {
                return unsupported(format!(
                    "{where_}: comparison {text} of {}, an integer of more \
                     than 64 bits, with a float, which --resolve-open \
                     compare-kinds:numeric compares exactly only for \
                     integers of 64 bits or fewer (see Limitations)",
                    w.name
                ));
            }
        }
        // Two integers of different ParameterTypes or ArgumentTypes, which
        // the schema's "assumed to be of the same type" may be read as
        // leaving out (undefined 79); compare-kinds:numeric and
        // compare-kinds:same-kind compare them as their values do.
        let other_type = !a.is_text()
            && (a.kind(), b.kind()) == ("int", "int")
            && a.vt.key != b.vt.key;
        if other_type && self.resolve.is("compare-kinds", "reject") {
            return crate::resolve::rejected(
                "compare-kinds",
                where_,
                &format!(
                    "comparison of {} {} of type {} and {} {} of type {}, \
                     integers of different types, where the schema says the \
                     parameter compared with is \"assumed to be of the same \
                     type\" and doesn't say whether that means the same \
                     type or only the same kind of value (undefined 79)",
                    a.described(),
                    a.name,
                    a.vt.key,
                    b.described(),
                    b.name,
                    b.vt.key
                ),
            );
        }
        // Other kinds, such as a string with a number, which no reading
        // compares, as XTCE gives no conversion between them.
        if !mixed && (a.is_text() != b.is_text() || a.kind() != b.kind()) {
            return crate::resolve::refused_under(
                &self.resolve,
                "compare-kinds",
                where_,
                &format!(
                    "comparison of {} {} and {} {}, values of different \
                     kinds, which XTCE gives no way to compare (undefined \
                     79)",
                    a.described(),
                    a.name,
                    b.described(),
                    b.name
                ),
                &[],
            );
        }
        let ka = a.kind();
        if !matches!(
            ka,
            "int" | "enum" | "float" | "bool" | "string" | "binary"
        ) {
            return unsupported(format!(
                "{where_}: comparison of {} {} and {} {}",
                a.described(),
                a.name,
                b.described(),
                b.name
            ));
        }
        Ok(Term::Criterion(Shared::new(
            &mut self.recs,
            Criterion {
                local: a.local,
                op: op.into(),
                value: None,
                text,
                path: a.path.clone(),
                target: Some(a.compared()),
                other: Some(b.local),
                other_path: b.path.clone(),
                other_target: Some(b.compared()),
                raw: a.kept(),
                other_raw: b.kept(),
                fallback: Vec::new(),
                other_fallback: Vec::new(),
                copy_paths: Vec::new(),
            },
        )))
    }

    /// Compiles `<`, `<=`, `>` or `>=` on the raw text of a boolean held
    /// as text and a constant, ordered as text, as `--resolve-open
    /// order-kinds:natural` asks: the values whose text compares so.
    ///
    /// # Arguments
    ///
    /// * `a`    - The boolean held as text.
    /// * `op`   - The comparison operator.
    /// * `lit`  - The constant, as written.
    /// * `text` - The comparison as written.
    ///
    /// # Returns
    ///
    /// The term: any of the values whose text compares so, or none.
    fn text_order(
        &mut self,
        a: &Side,
        op: &str,
        lit: &str,
        text: &str,
    ) -> Term {
        let mut terms = Vec::new();
        for (va, sa) in a.texts() {
            if op_holds(op, sa.as_str().cmp(lit)) {
                terms.push(self.lit_term(a, "==", va, text));
            }
        }
        if terms.is_empty() {
            return self.never(a, text);
        }
        self.join(true, terms, text)
    }

    /// Makes a term that never holds, on a boolean side: that it is both
    /// true and false.
    ///
    /// # Arguments
    ///
    /// * `a`    - The boolean side.
    /// * `text` - The comparison it stands for, as written.
    ///
    /// # Returns
    ///
    /// The term.
    fn never(&mut self, a: &Side, text: &str) -> Term {
        let both = vec![
            self.lit_term(a, "==", Lit::Bool(true), text),
            self.lit_term(a, "==", Lit::Bool(false), text),
        ];
        self.join(false, both, text)
    }

    /// Compiles `a == b` or `a != b` of the raw text of a boolean held as
    /// text and another's raw text, or a string, as terms on the values
    /// held: the texts are equal when the boolean has the value whose
    /// string the other is.
    ///
    /// # Arguments
    ///
    /// * `a`    - The boolean held as text.
    /// * `b`    - The other boolean held as text, or the string.
    /// * `op`   - `==` or `!=`; any other operator orders the texts (see
    ///            [`Compiler::text_order_terms`]).
    /// * `text` - The comparison as written.
    ///
    /// # Returns
    ///
    /// The terms: for `==`, any of the pairs of values whose texts are the
    /// same; for `!=`, none of them.
    fn text_terms(&mut self, a: &Side, b: &Side, op: &str, text: &str) -> Term {
        if op != "==" && op != "!=" {
            return self.text_order_terms(a, b, op, text);
        }
        let eq = op == "==";
        // ==: a is va and b is vb; !=: a isn't va or b isn't vb.
        let o = if eq { "==" } else { "!=" };
        let mut pairs: Vec<(Lit, Lit)> = Vec::new();
        for (va, sa) in a.texts() {
            if !b.is_text() {
                pairs.push((va, Lit::Str(sa)));
                continue;
            }
            for (vb, sb) in b.texts() {
                if sa == sb {
                    pairs.push((va.clone(), vb));
                }
            }
        }
        let mut terms = Vec::new();
        for (va, vb) in pairs {
            let pair = vec![
                self.lit_term(a, o, va, text),
                self.lit_term(b, o, vb, text),
            ];
            terms.push(self.join(!eq, pair, text));
        }
        if terms.is_empty() {
            // No string is both's, so the texts never are equal: `a` is
            // one of its values, so this holds for `!=` and never for
            // `==`.
            let both = vec![
                self.lit_term(a, o, Lit::Bool(true), text),
                self.lit_term(a, o, Lit::Bool(false), text),
            ];
            return self.join(!eq, both, text);
        }
        self.join(eq, terms, text)
    }

    /// Compiles `<`, `<=`, `>` or `>=` of the raw text of a boolean held
    /// as text and another's raw text, or a string, ordered as text, as
    /// `--resolve-open order-kinds:natural` asks.
    ///
    /// # Arguments
    ///
    /// * `a`    - The boolean held as text.
    /// * `b`    - The other boolean held as text, or the string.
    /// * `op`   - The comparison operator.
    /// * `text` - The comparison as written.
    ///
    /// # Returns
    ///
    /// The terms: any of the pairs of values whose texts compare so; with
    /// a string, any of `a`'s values whose text the string compares with
    /// the other way.
    fn text_order_terms(
        &mut self,
        a: &Side,
        b: &Side,
        op: &str,
        text: &str,
    ) -> Term {
        let mut terms = Vec::new();
        for (va, sa) in a.texts() {
            if !b.is_text() {
                // a op b, where a's text is sa: b flipped(op) sa.
                let pair = vec![
                    self.lit_term(a, "==", va, text),
                    self.lit_term(b, flipped(op), Lit::Str(sa), text),
                ];
                terms.push(self.join(false, pair, text));
                continue;
            }
            for (vb, sb) in b.texts() {
                if op_holds(op, sa.cmp(&sb)) {
                    let pair = vec![
                        self.lit_term(a, "==", va.clone(), text),
                        self.lit_term(b, "==", vb, text),
                    ];
                    terms.push(self.join(false, pair, text));
                }
            }
        }
        if terms.is_empty() {
            return self.never(a, text);
        }
        self.join(true, terms, text)
    }

    /// Joins terms with AnyOf or AllOf.
    ///
    /// # Arguments
    ///
    /// * `any`   - Whether any must hold, not all.
    /// * `terms` - The terms.
    /// * `text`  - What they are, as written.
    ///
    /// # Returns
    ///
    /// The term.
    fn join(&mut self, any: bool, terms: Vec<Term>, text: &str) -> Term {
        let text = text.to_string();
        if any {
            Term::AnyOf(Shared::new(&mut self.recs, AnyOf { terms, text }))
        } else {
            Term::AllOf(Shared::new(&mut self.recs, AllOf { terms, text }))
        }
    }

    /// Makes the criterion comparing the value one side holds with a
    /// constant.
    ///
    /// # Arguments
    ///
    /// * `s`    - The side.
    /// * `op`   - The comparison operator.
    /// * `v`    - The constant.
    /// * `text` - The comparison it is part of, as written.
    ///
    /// # Returns
    ///
    /// The criterion.
    fn lit_term(&mut self, s: &Side, op: &str, v: Lit, text: &str) -> Term {
        Term::Criterion(Shared::new(
            &mut self.recs,
            Criterion {
                local: s.local,
                op: op.into(),
                value: Some(v),
                text: text.into(),
                path: s.path.clone(),
                target: (!s.path.is_empty()).then(|| s.vt.clone()),
                other: None,
                other_path: Vec::new(),
                other_target: None,
                raw: false,
                other_raw: false,
                fallback: Vec::new(),
                other_fallback: Vec::new(),
                copy_paths: Vec::new(),
            },
        ))
    }

    /// Compiles the inputs of one use of a custom algorithm, and notes
    /// them in its hook: the first use gives the inputs its function is
    /// given, and every other use must give them the same types.
    ///
    /// # Arguments
    ///
    /// * `hook`    - The algorithm's hook.
    /// * `inputs`  - The XTCE algorithm's inputs, from its InputSet.
    /// * `path`    - The key of the SpaceSystem it is defined in.
    /// * `scope`   - The values of the packet decoded before it is used.
    /// * `where_`  - What uses it, for error messages.
    /// * `arg_key` - In a command, gives the key of an argument from its name;
    ///               `None` elsewhere.
    /// * `own`     - For an alarm, the value it is of, which may be absent
    ///               but is there whenever the alarm is evaluated; `None`
    ///               elsewhere.
    ///
    /// # Returns
    ///
    /// The inputs, in order.
    ///
    /// # Errors
    ///
    /// Unsupported, if a value is of a kind tcs-xtce doesn't pass to a
    /// function, its raw value is one tcs-xtce doesn't keep, or the
    /// inputs differ from those of the algorithm's first use, or a value
    /// isn't decoded before, is an array or aggregate passed other than
    /// whole, or is a raw value tcs-xtce doesn't keep; Invalid, if two
    /// inputs have one name ([`distinct_input_names`]).
    #[allow(clippy::too_many_arguments)] // the inputs and their context
    pub(crate) fn hook_inputs(
        &mut self,
        hook: Shared<Hook>,
        inputs: &[InputRef<'_>],
        path: &Key,
        scope: &[Shared<Local>],
        where_: &str,
        arg_key: ArgKey<'_>,
        own: Option<&Shared<Local>>,
    ) -> Result<Vec<Input>> {
        let what = format!("custom algorithm {}", hook.get(&self.recs).name);
        distinct_input_names(inputs, &what, where_)?;
        let mut out = Vec::new();
        let mut shape = Vec::new();
        for ch in inputs {
            if let InputRef::Const(v) = ch {
                out.push(Input::Const(v.value.clone()));
                shape.push(HookInput {
                    name: v.constant_name.clone(),
                    ident: String::new(),
                    vtype: None,
                    raw: None,
                    optional: false,
                });
                continue;
            }
            let r = input_xref(ch).expect("not a constant");
            let side = self.side(&r, path, scope, where_, arg_key, true)?;
            if !side.fallback.is_empty() {
                return not_yet_picked(
                    where_,
                    &side.name,
                    side.local.get(&self.recs),
                );
            }
            if !matches!(
                side.vt.kind.as_str(),
                "int"
                    | "float"
                    | "enum"
                    | "bool"
                    | "string"
                    | "binary"
                    | "array"
                    | "aggregate"
            ) {
                return unsupported(format!(
                    "{where_}: custom algorithm input {} is a {} value",
                    side.name, side.vt.kind
                ));
            }
            let (vt, raw) = match side.raw {
                None | Some(RawForm::Held) => (side.vt, None),
                Some(RawForm::Text) => (side.vt, Some(RawInput::Text)),
                Some(RawForm::Bytes) => (side.vt, Some(RawInput::Bytes)),
                Some(RawForm::Kept(t)) => (t, Some(RawInput::Kept)),
            };
            let optional = side.local.get(&self.recs).optional
                && !own.is_some_and(|o| o.same(&side.local));
            shape.push(HookInput {
                name: input_name(ch),
                ident: String::new(),
                vtype: Some(vt.clone()),
                raw,
                optional,
            });
            out.push(Input::Value(side.local, side.path, vt, raw));
        }
        self.shape_hook(hook, shape, where_)?;
        Ok(out)
    }

    /// Notes the inputs one use of a custom algorithm gives its function:
    /// the first use's become the hook's, named for the generated code;
    /// a later use's must match them, and one that may lack a value makes
    /// that input optional.
    ///
    /// # Arguments
    ///
    /// * `hook`   - The algorithm's hook.
    /// * `shape`  - The inputs of this use, in order, not yet named.
    /// * `where_` - What uses it, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, if the inputs differ from those of the first use in
    /// number, name, type or how a raw value is read.
    fn shape_hook(
        &mut self,
        hook: Shared<Hook>,
        mut shape: Vec<HookInput>,
        where_: &str,
    ) -> Result<()> {
        if self.shaped.insert(hook) {
            name_inputs(&mut shape);
            hook.get_mut(&mut self.recs).inputs = shape;
            return Ok(());
        }
        let h = hook.get_mut(&mut self.recs);
        let same = h.inputs.len() == shape.len()
            && h.inputs.iter().zip(&shape).all(|(a, b)| {
                a.name == b.name
                    && a.raw == b.raw
                    && a.vtype.as_ref().map(|t| &t.key)
                        == b.vtype.as_ref().map(|t| &t.key)
            });
        if !same {
            return unsupported(format!(
                "{where_}: custom algorithm {} is given inputs that differ \
                 from those of its first use, in number, name or type; \
                 algorithms of one name are one algorithm, whose one \
                 function is given one set of inputs: give them names of \
                 their own",
                h.name
            ));
        }
        for (a, b) in h.inputs.iter_mut().zip(&shape) {
            a.optional |= b.optional;
        }
        Ok(())
    }
    /// Binds the inputs of one use of an algorithm whose function is given
    /// bytes, such as a checksum's or a transform's, to values the packet
    /// holds when the function is called, and notes them in its hook as
    /// [`Compiler::hook_inputs`] does. Every use is noted, those without
    /// inputs too, so that one algorithm can't be given inputs in one
    /// place and none in another.
    ///
    /// # Arguments
    ///
    /// * `hook`    - The algorithm's hook.
    /// * `inputs`  - The XTCE algorithm's inputs, from its InputSet.
    /// * `path`    - The key of the SpaceSystem it is written in.
    /// * `scope`   - The values decoded before the function is called.
    /// * `where_`  - What uses it, for error messages.
    /// * `arg_key` - In a command, gives the key of an argument from its
    ///               name; `None` elsewhere.
    /// * `runs`    - When the function is called, for error messages,
    ///               such as `its FromBinaryTransformAlgorithm Unzip runs
    ///               as Blob is decoded`.
    ///
    /// # Returns
    ///
    /// The inputs, in order.
    ///
    /// # Errors
    ///
    /// Unsupported, if an input is decoded after the function is called
    /// (undefined 85, `--resolve-open hook-input-order:reject`), isn't
    /// in the packet before then, is a checksum field, which encoding
    /// computes only once the packet is written (undefined 88,
    /// `--resolve-open checksum-input:reject`), or is refused as
    /// [`Compiler::hook_inputs`] refuses it.
    #[allow(clippy::too_many_arguments)] // the inputs and their context
    pub(crate) fn bytes_hook_inputs(
        &mut self,
        hook: Shared<Hook>,
        inputs: &[InputRef<'_>],
        path: &Key,
        scope: &[Shared<Local>],
        where_: &str,
        arg_key: ArgKey<'_>,
        runs: &str,
    ) -> Result<Vec<Input>> {
        for ch in inputs {
            let Some(r) = input_xref(ch) else {
                continue;
            };
            let (found, pkey, _) =
                self.ref_local(&r, path, scope, where_, arg_key)?;
            if let Some((l, rest)) = &found {
                if !rest.is_empty() {
                    return not_yet_picked(where_, &pkey, l.get(&self.recs));
                }
            }
            let Some((local, _)) = found else {
                if !r.arg && self.ahead.contains(&pkey) {
                    // An input decoded after the hook runs has no value
                    // yet (undefined 85): refused, with no reading.
                    return crate::resolve::rejected_only(
                        "hook-input-order",
                        where_,
                        &format!(
                            "{runs}, and its input {pkey} is a value which \
                             the packet decodes after that, so it has no \
                             value yet when the algorithm runs (undefined \
                             85); give an input decoded before the \
                             algorithm runs, or a Constant"
                        ),
                    );
                }
                return unsupported(format!(
                    "{where_}: {runs}, and its input {pkey} is a value \
                     which the packet doesn't hold before then; XTCE \
                     doesn't say what value such an input has, so tcs-xtce \
                     doesn't pass it (see Limitations in the manual): give \
                     an input decoded before the algorithm runs, or a \
                     Constant"
                ));
            };
            // A checksum field as an input (undefined 88): refused, or
            // the value received, with encoding refused at run time (see
            // computed_inputs).
            if local.get(&self.recs).computed()
                && !self.resolve.is("checksum-input", "received")
            {
                return crate::resolve::rejected(
                    "checksum-input",
                    where_,
                    &format!(
                        "{runs}, and its input {pkey} is a checksum field, \
                         whose value encoding computes only once the packet \
                         is written, after the algorithm has run, and XTCE \
                         doesn't say whether the input is the checksum \
                         received or the one about to be computed \
                         (undefined 88)"
                    ),
                );
            }
        }
        self.hook_inputs(hook, inputs, path, scope, where_, arg_key, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cmp::Ordering::{Equal, Greater, Less};

    #[test]
    fn an_int_compares_with_a_float_exactly() {
        // 2^53 + 1 is no double: rounded to one it equalled 2^53.
        let two53 = BigInt::from(1u64 << 53);
        let big = Num::Int(&two53 + 1);
        let f = Num::Float(9007199254740992.0);
        assert_eq!(num_cmp(&big, &f), Some(Greater));
        assert_eq!(num_cmp(&f, &big), Some(Less));
        assert_eq!(num_cmp(&Num::Int(two53), &f), Some(Equal));
        assert_eq!(num_cmp(&Num::Int(1.into()), &Num::Float(f64::NAN)), None);
    }
}
