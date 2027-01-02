//! Commands: meta-commands, their arguments, argument assignments and
//! CommandContainers, the containers they include, and messages, as the
//! Python parser's `tc_node`, `tc_items`, `msg_node` and what they call
//! make them.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::generated as x;
use crate::pyfmt::repr;
use crate::xml::XmlElement;
use num_bigint::BigInt;

use super::bind::{dims_a, dims_p, LocRef, RepeatRef};
use super::checks::edc_items;
use super::container_segments::SegCond;
use super::containers::{
    be_sizes, check_tail, has_transform, holds_entries, included_sized,
    inherits_entries, EndSized, Indirect, Measure, SegRef, Segs, Sizing,
};
use super::criteria::BoolForm;
use super::criteria::{
    entry_text, literal, ArgKey, CondOf, CritRef, NoValueCtx, ValueRules,
};
use super::layout::check_aligned;
use super::types::{dyn_units, hex_bytes, IntValue, IntValueRef};
use super::{qname, Bin, Compiler, TypeTable};
use crate::dump::Shared;
use crate::model::Records;
use crate::model::{
    invalid, unsupported, walk, AllOf, Cond, Count, Criterion, DynSize,
    Encoding, Fixed, Item, Key, Lit, Local, Mark, Node, PathStep, Require,
    Result, Seek, Step, Term, VType, Value, MAX_FIELD_BITS,
};
use crate::model::{Alt, Choice};

/// The arguments visible in a meta-command: each one's name, with the key
/// of the meta-command that has it and its definition.
pub(crate) type ArgScope<'a> = HashMap<String, (Key, &'a x::ArgumentType)>;

/// Argument assignments that hold for a meta-command, one for each
/// argument assigned, in the order first assigned.
pub(crate) type Assigned = Vec<Assignment>;

/// What the ArgumentAssignments of a meta-command's BaseMetaCommands fix
/// of one argument: its whole value, or every element and member of it
/// (`x[0]`, `x.m`), each assigned by one ArgumentAssignment whose
/// argumentName names that part.
#[derive(Debug, Clone)]
pub(crate) struct Assignment {
    /// The argument's key: the qualified name of the meta-command that
    /// has it, `#` and its name.
    pub(crate) akey: String,
    /// The argument's name.
    pub(crate) name: String,
    /// The value assigned, as written; for an argument assigned by
    /// parts, each part's argumentName and value, as `x[0] = 1, x[1] =
    /// 2`.
    pub(crate) value: String,
    /// For an argument assigned by parts, each part, in the order
    /// assigned; empty for one assigned whole.
    pub(crate) parts: Vec<AssignedPart>,
    /// For an argument assigned by parts, its type, which the parts'
    /// steps start in; for an array or an aggregate argument assigned
    /// whole, its type too, as its value is compared element by element
    /// and member by member; `None` for any other argument assigned
    /// whole.
    pub(crate) vtype: Option<Arc<VType>>,
    /// For an argument assigned both whole and by parts, the whole value,
    /// as written, whose pieces the parts replace: under `--resolve-open
    /// assignment-whole-and-part:part-overrides` (undefined 173), or
    /// where a derived meta-command assigns parts of an argument its base
    /// assigns whole, under `assignment-parts-inherited:merge-parts`
    /// (undefined 174). `None` otherwise.
    pub(crate) whole: Option<String>,
}

impl Assignment {
    /// Says whether two assignments fix the same argument the same way:
    /// the same parts, if any, to the same values as written.
    ///
    /// # Arguments
    ///
    /// * `other` - The other assignment.
    ///
    /// # Returns
    ///
    /// Whether they do.
    pub(crate) fn same(&self, other: &Assignment) -> bool {
        self.akey == other.akey
            && self.value == other.value
            && self.parts.is_empty() == other.parts.is_empty()
    }

    /// Writes, in `value`, what an argument assigned by parts is
    /// assigned, as written: any whole value its parts replace pieces
    /// of, then each part, as `x = [1, 2], x[0] = 3`. An argument
    /// assigned whole keeps its value.
    fn retext(&mut self) {
        if self.parts.is_empty() {
            return;
        }
        let whole = self.whole.iter().map(|w| format!("{} = {w}", self.name));
        let parts = self
            .parts
            .iter()
            .map(|p| format!("{} = {}", p.name, p.value));
        self.value = whole.chain(parts).collect::<Vec<_>>().join(", ");
    }
}

/// The tag of the point an argument, or a part of one, assigned more than
/// once in one ArgumentAssignmentList is (undefined 172).
pub const REPEATED_ISSUE: &str = "assignment-repeated";

/// The tag of the point an argument assigned whole and by a part in one
/// ArgumentAssignmentList is (undefined 173), for `--resolve-open` and
/// `--match-implementation`.
pub const WHOLE_PART_ISSUE: &str = "assignment-whole-and-part";

/// The tag of the point parts of an argument assigned across the
/// meta-commands of an inheritance chain are (undefined 174).
pub const INHERITED_ISSUE: &str = "assignment-parts-inherited";

/// The tag of the point an assignment to an element of an array argument
/// whose size is known only when the command is sent is (undefined 175).
pub const VARIABLE_ISSUE: &str = "assignment-variable-element";

/// The tag of the point the whole value of an array or an aggregate
/// argument that an ArgumentAssignment's argumentValue gives is
/// (undefined 179).
pub const WHOLE_VALUE_ISSUE: &str = "assignment-whole-value";

/// One ArgumentAssignment to an element or member of an argument.
#[derive(Debug, Clone)]
pub(crate) struct AssignedPart {
    /// Its argumentName, as written, such as `x[0]` or `x.m`.
    pub(crate) name: String,
    /// The steps from the argument to the part: member names, and
    /// indexes, one for each of an array's dimensions.
    pub(crate) steps: Vec<Step>,
    /// The value assigned, as written.
    pub(crate) value: String,
}

/// What compiling a meta-command finds of its argument assignments, for
/// placing them among its criteria.
#[derive(Debug, Default)]
pub(crate) struct Assign {
    /// The assignments that hold for it.
    pub(crate) assigned: Assigned,
    /// The keys of the values its bases encode.
    pub(crate) before: HashSet<String>,
    /// Its restriction criteria, which aren't assignments.
    pub(crate) rc: Vec<Term>,
    /// Each assignment's criterion on the value its bases encode, by
    /// argument key.
    pub(crate) gate: HashMap<String, Term>,
    /// Each assignment's criterion on the last value it encodes, by
    /// argument key.
    pub(crate) own: HashMap<String, Term>,
}

/// The tag of the issue of `lastEntryForThisArrayInstance`.
const LAST_ISSUE: &str = "last-array-entry";

/// What an entry holds, of a CommandContainer or of a container a command
/// includes.
#[derive(Clone, Copy)]
enum Kind<'b> {
    /// A ParameterRefEntry or ArrayParameterRefEntry.
    Param {
        /// The parameter's reference.
        name: &'b str,
        /// Its RepeatEntry.
        rp: Option<RepeatRef<'b>>,
        /// Its DimensionList, for an array entry.
        dl: Option<Dims<'b>>,
        /// Its `lastEntryForThisArrayInstance`, false where it has none.
        last: bool,
    },
    /// An ArgumentRefEntry or ArrayArgumentRefEntry.
    Arg {
        /// The argument's name.
        name: &'b str,
        /// Its RepeatEntry.
        rp: Option<RepeatRef<'b>>,
        /// Its DimensionList, for an array entry.
        dl: Option<Dims<'b>>,
        /// Its `lastEntryForThisArrayInstance`, false where it has none.
        last: bool,
    },
    /// A segment entry.
    Seg(SegRef<'b>),
    /// An IndirectParameterRefEntry.
    Indirect(Indirect<'b>),
    /// A ContainerRefEntry.
    Container {
        /// The container's reference.
        name: &'b str,
        /// Its RepeatEntry.
        rp: Option<RepeatRef<'b>>,
    },
    /// A FixedValueEntry.
    Fixed(&'b x::ArgumentFixedValueEntryType),
}

/// A DimensionList, of either kind.
#[derive(Clone, Copy)]
enum Dims<'b> {
    /// A parameter entry's.
    P(&'b x::DimensionListType),
    /// An argument entry's.
    A(&'b x::ArgumentDimensionListType),
}

impl<'b> Dims<'b> {
    /// Lists each dimension's bounds.
    ///
    /// # Returns
    ///
    /// The starting and ending index of each.
    fn bounds(self) -> Vec<(IntValueRef<'b>, IntValueRef<'b>)> {
        match self {
            Dims::P(d) => dims_p(d),
            Dims::A(d) => dims_a(d),
        }
    }
}

/// An entry of a CommandContainer, or of a container a command includes.
#[derive(Clone, Copy)]
struct Entry<'b> {
    /// Its element's name, for error messages.
    name: &'static str,
    /// Its location.
    loc: Option<LocRef<'b>>,
    /// Its IncludeCondition.
    cond: Option<CritRef<'b>>,
    /// What it holds.
    kind: Kind<'b>,
}

/// Views the entries of a container a command includes.
///
/// # Arguments
///
/// * `sc` - The container.
///
/// # Returns
///
/// Its entries, in order.
fn tm_entries(sc: &x::SequenceContainerType) -> Vec<Entry<'_>> {
    use x::EntryListChoice as E;
    sc.entry_list
        .items
        .iter()
        .map(|ch| {
            macro_rules! e {
                ($v:expr, $name:literal, $kind:expr) => {
                    Entry {
                        name: $name,
                        loc: $v
                            .location_in_container_in_bits
                            .as_ref()
                            .map(LocRef::P),
                        cond: $v
                            .include_condition
                            .as_ref()
                            .map(CritRef::match_criteria),
                        kind: $kind,
                    }
                };
            }
            match ch {
                E::ParameterRefEntry(v) => e!(
                    v,
                    "ParameterRefEntry",
                    Kind::Param {
                        name: &v.parameter_ref,
                        rp: RepeatRef::of(v.repeat_entry.as_ref()),
                        dl: None,
                        last: false,
                    }
                ),
                E::ArrayParameterRefEntry(v) => e!(
                    v,
                    "ArrayParameterRefEntry",
                    Kind::Param {
                        name: &v.parameter_ref,
                        rp: RepeatRef::of(v.repeat_entry.as_ref()),
                        dl: v.dimension_list.as_ref().map(Dims::P),
                        last: false,
                    }
                ),
                E::ParameterSegmentRefEntry(v) => e!(
                    v,
                    "ParameterSegmentRefEntry",
                    Kind::Seg(SegRef::Param(v))
                ),
                E::ContainerSegmentRefEntry(v) => e!(
                    v,
                    "ContainerSegmentRefEntry",
                    Kind::Seg(SegRef::Container(v))
                ),
                E::StreamSegmentEntry(v) => {
                    e!(v, "StreamSegmentEntry", Kind::Seg(SegRef::Stream(v)))
                }
                E::IndirectParameterRefEntry(v) => e!(
                    v,
                    "IndirectParameterRefEntry",
                    Kind::Indirect((
                        v.alias_name_space.as_deref(),
                        RepeatRef::of(v.repeat_entry.as_ref()),
                        &v.parameter_instance,
                    ))
                ),
                E::ContainerRefEntry(v) => e!(
                    v,
                    "ContainerRefEntry",
                    Kind::Container {
                        name: &v.container_ref,
                        rp: RepeatRef::of(v.repeat_entry.as_ref()),
                    }
                ),
            }
        })
        .collect()
}

/// Refuses transform algorithms or ErrorDetectCorrect in a base container
/// of a container that a command includes or extends, as `--resolve-open
/// command-base-check-transform:reject` says (undefined 81).
///
/// # Arguments
///
/// * `where_` - What the command is, for the message.
/// * `name`   - The base container, as the message names it.
/// * `what`   - What it has: "transform algorithms" or
///              "ErrorDetectCorrect".
///
/// # Returns
///
/// Never.
///
/// # Errors
///
/// Always Unsupported, naming the issue.
pub(super) fn base_check_transform<T>(
    where_: &str,
    name: &str,
    what: &str,
) -> Result<T> {
    crate::resolve::rejected(
        "command-base-check-transform",
        where_,
        &format!(
            "{what} in {name}, a base container of a command's container, \
         and XTCE doesn't say whether they cover the entries of the \
         containers derived from it (undefined 81)"
        ),
    )
}

/// The tag of the point whether the SizeInBits of a container a command's
/// container extends pads that container's part of the command is, for
/// `--resolve-open` (the user's decisions Q-dp-26, 2027-01-01, and
/// Q-dp-27, 2027-01-02): settled, as it doesn't, with a reading that
/// pads it only so that `tcsxtce-0` gives what tcs-xtce 0 did.
const BASE_SIZE_PADS: &str = "base-size-pads";

/// Says why `--resolve-open base-size-pads:reject` refuses a command
/// whose container extends a container with a SizeInBits its entries
/// don't fill, for [`crate::resolve::rejected`].
///
/// # Arguments
///
/// * `name` - The container extended, as the message names it.
///
/// # Returns
///
/// The text.
fn base_pads_text(name: &str) -> String {
    format!(
        "its container, or one it includes, extends {name}, whose \
         SizeInBits its entries don't fill; a \
         base's size counts only where the base is itself the packet, not \
         in its part of a command that extends it, as for telemetry, since \
         CommandContainer inheritance follows the same rules (660.1-G-2, \
         4.4.5.2.3.4 c) and 4.4.5.2.4.9; the user's decisions Q-dp-26 and \
         Q-dp-27), which not-padded reads; tcs-xtce 0 padded the base's \
         part up to its size, which padded reads"
    )
}

/// What a CommandContainer's BaseContainer names.
enum CcBase {
    /// It has no BaseContainer.
    None,
    /// The CommandContainer of a meta-command, by its key in
    /// `mc_containers`.
    Command(Key),
    /// A container of a CommandContainerSet, or of telemetry, whose
    /// entries come first.
    Shared(Key),
}

/// Gives the RestrictionCriteria of a CommandContainer's BaseContainer.
///
/// # Arguments
///
/// * `cc` - The CommandContainer.
///
/// # Returns
///
/// The criteria, or nothing.
fn cc_criteria(
    cc: &x::CommandContainerType,
) -> Option<&x::RestrictionCriteriaType> {
    cc.base_container
        .as_ref()
        .and_then(|b| b.restriction_criteria.as_ref())
}

/// Views the entries of a CommandContainer.
///
/// # Arguments
///
/// * `cc` - The container.
///
/// # Returns
///
/// Its entries, in order.
fn tc_entries(cc: &x::CommandContainerType) -> Vec<Entry<'_>> {
    use x::CommandContainerEntryListChoice as E;
    cc.entry_list
        .items
        .iter()
        .map(|ch| {
            macro_rules! e {
                ($v:expr, $name:literal, $kind:expr) => {
                    Entry {
                        name: $name,
                        loc: $v
                            .location_in_container_in_bits
                            .as_ref()
                            .map(LocRef::A),
                        cond: $v
                            .include_condition
                            .as_ref()
                            .map(CritRef::arg_match),
                        kind: $kind,
                    }
                };
            }
            match ch {
                E::ParameterRefEntry(v) => e!(
                    v,
                    "ParameterRefEntry",
                    Kind::Param {
                        name: &v.parameter_ref,
                        rp: RepeatRef::arg(v.repeat_entry.as_ref()),
                        dl: None,
                        last: false,
                    }
                ),
                E::ArrayParameterRefEntry(v) => e!(
                    v,
                    "ArrayParameterRefEntry",
                    Kind::Param {
                        name: &v.parameter_ref,
                        rp: RepeatRef::arg(v.repeat_entry.as_ref()),
                        dl: v.dimension_list.as_ref().map(Dims::P),
                        last: v
                            .last_entry_for_this_array_instance
                            .unwrap_or(false),
                    }
                ),
                E::ArgumentRefEntry(v) => e!(
                    v,
                    "ArgumentRefEntry",
                    Kind::Arg {
                        name: &v.argument_ref,
                        rp: RepeatRef::arg(v.repeat_entry.as_ref()),
                        dl: None,
                        last: false,
                    }
                ),
                E::ArrayArgumentRefEntry(v) => e!(
                    v,
                    "ArrayArgumentRefEntry",
                    Kind::Arg {
                        name: &v.argument_ref,
                        rp: RepeatRef::arg(v.repeat_entry.as_ref()),
                        dl: v.dimension_list.as_ref().map(Dims::A),
                        last: v
                            .last_entry_for_this_array_instance
                            .unwrap_or(false),
                    }
                ),
                E::ParameterSegmentRefEntry(v) => e!(
                    v,
                    "ParameterSegmentRefEntry",
                    Kind::Seg(SegRef::AParam(v))
                ),
                E::ContainerSegmentRefEntry(v) => e!(
                    v,
                    "ContainerSegmentRefEntry",
                    Kind::Seg(SegRef::AContainer(v))
                ),
                E::StreamSegmentEntry(v) => {
                    e!(v, "StreamSegmentEntry", Kind::Seg(SegRef::AStream(v)))
                }
                E::IndirectParameterRefEntry(v) => e!(
                    v,
                    "IndirectParameterRefEntry",
                    Kind::Indirect((
                        v.alias_name_space.as_deref(),
                        RepeatRef::arg(v.repeat_entry.as_ref()),
                        &v.parameter_instance,
                    ))
                ),
                E::ContainerRefEntry(v) => e!(
                    v,
                    "ContainerRefEntry",
                    Kind::Container {
                        name: &v.container_ref,
                        rp: RepeatRef::arg(v.repeat_entry.as_ref()),
                    }
                ),
                E::FixedValueEntry(v) => {
                    e!(v, "FixedValueEntry", Kind::Fixed(v))
                }
            }
        })
        .collect()
}

/// Gives the key of an argument visible in a meta-command.
///
/// # Arguments
///
/// * `scope`  - The arguments visible, as `arg_scope` gives them.
/// * `name`   - The argument's name.
/// * `where_` - What refers to it, for error messages.
///
/// # Returns
///
/// Its key: the qualified name of the meta-command that has it, `#` and
/// its name.
///
/// # Errors
///
/// Unsupported, if no such argument is visible, as
/// [`unresolved_argument`] says.
pub(crate) fn arg_key_of(
    scope: &ArgScope<'_>,
    name: &str,
    where_: &str,
) -> Result<String> {
    match scope.get(name) {
        Some((owner, _)) => Ok(format!("{}#{name}", qname(owner))),
        None => unresolved_argument(where_, name, ""),
    }
}

/// Refuses a reference to an argument that the meta-command, with its
/// bases, hasn't: as Unsupported, since no validation rule of the XTCE
/// schema requires an argument a reference names to exist, as
/// [`super::unresolved`] says.
///
/// # Arguments
///
/// * `where_` - What refers to it, for error messages.
/// * `name`   - The argument's name, as written.
/// * `hint`   - More on the reference, starting `; `, or empty.
///
/// # Returns
///
/// Never a value: it is always the error.
///
/// # Errors
///
/// Always Unsupported.
pub(crate) fn unresolved_argument<T>(
    where_: &str,
    name: &str,
    hint: &str,
) -> Result<T> {
    super::unresolved(
        &format!("in {where_}"),
        "argument",
        name,
        None,
        &format!(
            "; name one of the arguments of the meta-command or of its \
             bases{hint}"
        ),
    )
}

/// Lists the arguments whose entries come after an entry in an entry
/// list, for [`Compiler::later_args`]: each by its key, with the Local
/// [`Compiler::args_ahead`] made for its first such entry, if it made one.
///
/// # Arguments
///
/// * `entries` - The entries of the entry list.
/// * `at`      - The entry's place in `entries`.
/// * `ahead`   - The Locals made ahead, by their entries' places.
/// * `key`     - Gives the key of an argument from its name.
///
/// # Returns
///
/// The arguments; one whose name doesn't resolve is left out, for its
/// entry to report.
fn later_args(
    entries: &[Entry<'_>],
    at: usize,
    ahead: &HashMap<usize, Shared<Local>>,
    key: &dyn Fn(&str) -> Result<String>,
) -> HashMap<String, Option<Shared<Local>>> {
    let mut out = HashMap::new();
    for (j, en) in entries.iter().enumerate().skip(at + 1) {
        let Kind::Arg { name, .. } = en.kind else {
            continue;
        };
        if let Ok(k) = key(name) {
            out.entry(k).or_insert_with(|| ahead.get(&j).copied());
        }
    }
    out
}

/// The tag of the departure Yamcs makes from what XTCE says an
/// IncludeCondition on an argument no entry of the command places
/// compares (undefined 171), for `--match-implementation`.
pub const UNPLACED_ISSUE: &str = "condition-unplaced-argument";

/// An argument that a command entry's IncludeCondition compares by
/// ArgumentInstanceRef and that no entry before the condition, or after
/// it in its entry list, places (undefined 171). Whether any entry of the
/// command places it is known only once all of the command is compiled.
#[derive(Debug, Clone)]
pub struct Unplaced {
    /// The argument's key: the qualified name of the meta-command that
    /// has it, `#` and its name.
    pub key: String,
    /// The argument's name, as the condition names it.
    pub name: String,
    /// The value the condition compares: the one the program gives the
    /// argument.
    pub local: Shared<Local>,
    /// The command, as messages name it.
    pub where_: String,
    /// The entry whose condition compares it, as messages name it, such
    /// as `entry 1, an ArgumentRefEntry`.
    pub entry: String,
    /// Whether the entry is one whose IncludeCondition Yamcs never reads,
    /// an ArgumentRefEntry or a FixedValueEntry, which
    /// `--match-implementation condition-unplaced-argument:yamcs` leaves
    /// the condition of out.
    pub skips: bool,
    /// Whether a base meta-command's condition compares it, which the
    /// meta-command being compiled inherits, settled with that base.
    pub inherited: bool,
}

/// Lists the arguments a command's criteria compare by
/// ArgumentInstanceRef, on either side of a comparison. A
/// CustomAlgorithm's inputs are not comparisons, and are left out.
///
/// # Arguments
///
/// * `c` - The criteria.
///
/// # Returns
///
/// The arguments' names, as written, in document order, each once.
fn compared_args<'c>(c: &CritRef<'c>) -> Vec<&'c str> {
    let mut out = Vec::new();
    match c {
        CritRef::AComparison(c) => comparison_arg(c, &mut out),
        CritRef::AList(l) => {
            for c in &l.comparison {
                comparison_arg(c, &mut out);
            }
        }
        CritRef::ABoolean(b) => {
            use x::ArgumentBooleanExpressionChoice as B;
            match &b.choice {
                B::Condition(c) => check_args(c, &mut out),
                B::ANDedConditions(a) => and_args(a, &mut out),
                B::ORedConditions(o) => or_args(o, &mut out),
            }
        }
        _ => {}
    }
    out
}

/// Adds the argument an ArgumentComparison compares, if it compares one,
/// for [`compared_args`].
///
/// # Arguments
///
/// * `c`   - The comparison.
/// * `out` - The names found so far.
fn comparison_arg<'c>(
    c: &'c x::ArgumentComparisonType,
    out: &mut Vec<&'c str>,
) {
    if let x::ArgumentComparisonChoice::ArgumentInstanceRef(a) = &c.choice {
        add_name(&a.argument_ref, out);
    }
}

/// Adds the arguments a Condition of an ArgumentBooleanExpression
/// compares, on either side, for [`compared_args`].
///
/// # Arguments
///
/// * `c`   - The Condition.
/// * `out` - The names found so far.
fn check_args<'c>(
    c: &'c x::ArgumentComparisonCheckType,
    out: &mut Vec<&'c str>,
) {
    if let x::ArgumentComparisonCheckChoice1::ArgumentInstanceRef(a) =
        &c.choice1
    {
        add_name(&a.argument_ref, out);
    }
    if let x::ArgumentComparisonCheckChoice2::ArgumentInstanceRef(a) =
        &c.choice2
    {
        add_name(&a.argument_ref, out);
    }
}

/// Adds the arguments ANDedConditions compare, for [`compared_args`].
///
/// # Arguments
///
/// * `a`   - The conditions.
/// * `out` - The names found so far.
fn and_args<'c>(a: &'c x::ArgumentANDedConditionsType, out: &mut Vec<&'c str>) {
    for i in &a.items {
        match i {
            x::ArgumentANDedConditionsChoice::Condition(c) => {
                check_args(c, out)
            }
            x::ArgumentANDedConditionsChoice::ORedConditions(o) => {
                or_args(o, out)
            }
        }
    }
}

/// Adds the arguments ORedConditions compare, for [`compared_args`].
///
/// # Arguments
///
/// * `o`   - The conditions.
/// * `out` - The names found so far.
fn or_args<'c>(o: &'c x::ArgumentORedConditionsType, out: &mut Vec<&'c str>) {
    for i in &o.items {
        match i {
            x::ArgumentORedConditionsChoice::Condition(c) => check_args(c, out),
            x::ArgumentORedConditionsChoice::ANDedConditions(a) => {
                and_args(a, out)
            }
        }
    }
}

/// Adds a name to a list unless it is there, for [`compared_args`].
///
/// # Arguments
///
/// * `name` - The name.
/// * `out`  - The list.
fn add_name<'c>(name: &'c str, out: &mut Vec<&'c str>) {
    if !out.contains(&name) {
        out.push(name);
    }
}

/// Gives the key of a meta-command's node in `nodes`, apart from those
/// of containers, which may have the same names.
///
/// # Arguments
///
/// * `key` - The meta-command's key.
///
/// # Returns
///
/// The node's key.
pub(crate) fn mc_node_key(key: &Key) -> Key {
    let mut out = vec!["meta-command".to_string()];
    out.extend(key.iter().cloned());
    out
}

pub(super) use crate::model::and_text;

/// Makes the criterion that an argument assignment fixes: `name ==
/// value` for one assigned whole; for one assigned by parts, all of a
/// comparison of each element and member the value holds (see
/// [`part_assignment`]).
///
/// # Arguments
///
/// * `local`  - The argument's value.
/// * `a`      - The assignment.
/// * `where_` - What assigns it, for error messages.
/// * `recs`   - The records of the model.
/// * `vx`     - The leap seconds and resolutions a value is read with.
///
/// # Returns
///
/// The criterion.
///
/// # Errors
///
/// Unsupported, if the value doesn't fit the argument's type, and as
/// [`part_assignment`] says.
fn assignment(
    local: Shared<Local>,
    a: &Assignment,
    where_: &str,
    recs: &mut Records,
    vx: ValueRules<'_>,
) -> Result<Term> {
    if !a.parts.is_empty() || a.vtype.is_some() {
        return part_assignment(local, a, where_, recs, vx);
    }
    let vt = local.get(recs).vt().clone();
    let value = literal(&vt, &a.value, false, where_, vx)?;
    Ok(Term::Criterion(Shared::new(
        recs,
        Criterion {
            local,
            op: "==".into(),
            value: Some(value),
            text: format!("{} = {}", a.name, a.value),
            path: Vec::new(),
            target: None,
            other: None,
            other_path: Vec::new(),
            other_target: None,
            raw: false,
            other_raw: false,
            fallback: Vec::new(),
            other_fallback: Vec::new(),
            copy_paths: Vec::new(),
        },
    )))
}

/// One element or member of an argument that an assignment gives a
/// value: its path into the argument, its type, and the value.
pub(super) type Leaf = (Vec<PathStep>, Arc<VType>, Lit);

/// Lists what an argument assigned by parts, or an array or an aggregate
/// argument assigned whole, is assigned: each element and member, its
/// path into the argument, its type and its value. A whole value, read as
/// `--resolve-open assignment-whole-value` says (undefined 179), gives
/// every one; a part assigned too replaces its piece of it (undefined 173
/// and 174).
///
/// # Arguments
///
/// * `a`      - The assignment, which has parts, or the type of an array
///              or an aggregate.
/// * `where_` - What assigns it, for error messages.
/// * `vx`     - The leap seconds and resolutions a value is read with.
///
/// # Returns
///
/// The elements and members assigned: those of the whole value, if any,
/// in the order laid out, then each part, in the order assigned.
///
/// # Errors
///
/// Invalid, if a value doesn't fit its type; and as [`whole_value`] says.
pub(super) fn part_leaves(
    a: &Assignment,
    where_: &str,
    vx: ValueRules<'_>,
) -> Result<Vec<Leaf>> {
    let argument = a.vtype.clone().expect("the type of an argument");
    let whole = match (&a.whole, a.parts.is_empty()) {
        (Some(w), _) => Some(w),
        (None, true) => Some(&a.value),
        (None, false) => None,
    };
    let mut leaves: Vec<Leaf> = Vec::with_capacity(a.parts.len());
    if let Some(w) = whole {
        let v = whole_value(&argument, &a.name, w, where_, vx)?;
        super::criteria::whole_leaves(
            &argument,
            Vec::new(),
            &v,
            &a.name,
            where_,
            &mut leaves,
        )?;
    }
    for p in &a.parts {
        let what = format!("{where_}: ArgumentAssignment {}", repr(&p.name));
        let (path, vt) =
            super::criteria::walk_members(&argument, &p.steps, &what)?;
        let v = literal(&vt, &p.value, false, &what, vx)?;
        // The part replaces the whole value's piece of it.
        leaves.retain(|(q, _, _)| !within(q, &path));
        leaves.push((path, vt, v));
    }
    Ok(leaves)
}

/// Says whether one path into a value leads to the place another leads
/// to, or into it: the same members, and elements of the same places.
///
/// # Arguments
///
/// * `path` - The path.
/// * `to`   - The other path.
///
/// # Returns
///
/// Whether `to` is the start of `path`.
fn within(path: &[PathStep], to: &[PathStep]) -> bool {
    path.len() >= to.len()
        && path.iter().zip(to).all(|(p, t)| match (p, t) {
            (PathStep::Field(p), PathStep::Field(t)) => p == t,
            (PathStep::Index(p), PathStep::Index(t)) => p.i == t.i,
            _ => false,
        })
}

/// Reads the whole value of an array or an aggregate argument that an
/// ArgumentAssignment's argumentValue gives, as `--resolve-open
/// assignment-whole-value` says (undefined 179): XTCE gives the form of
/// such a value only for an initialValue. `reject`, the default, refuses
/// it; `json` reads it as JSON, as an initialValue is, every element and
/// member given.
///
/// # Arguments
///
/// * `vt`     - The argument's type, an array or an aggregate.
/// * `name`   - The argument's name.
/// * `text`   - The argumentValue.
/// * `where_` - What assigns it, for error messages.
/// * `vx`     - The leap seconds and resolutions a value is read with.
///
/// # Returns
///
/// The value.
///
/// # Errors
///
/// Unsupported, naming the point, under `reject`, or for an array whose
/// size or layout another value gives; Invalid, under `json`, if the
/// text isn't JSON, leaves out an element or a member, or isn't a value
/// of the type.
fn whole_value(
    vt: &Arc<VType>,
    name: &str,
    text: &str,
    where_: &str,
    vx: ValueRules<'_>,
) -> Result<Lit> {
    if vx.resolve.is(WHOLE_VALUE_ISSUE, "reject") {
        return crate::resolve::rejected(
            WHOLE_VALUE_ISSUE,
            where_,
            &format!(
                "its ArgumentAssignment gives argument {}, of {} type {}, \
                 the whole value {}, and XTCE gives the form of an array's \
                 or an aggregate's whole value only for an initialValue, \
                 not for an argumentValue, whose form it gives for each \
                 scalar type alone (undefined 179). json reads it as JSON, \
                 as an initialValue is written, every element and member \
                 given; or assign the argument by its parts",
                repr(name),
                a_kind(&vt.kind),
                vt.key,
                repr(text)
            ),
        );
    }
    if let Some(inner) = varying_array(vt) {
        return unsupported(format!(
            "{where_}: its ArgumentAssignment gives argument {}, of {} \
             type {}, a whole value, which isn't yet supported where the \
             argument holds an array whose size or layout another value \
             gives (type {inner}): assign the argument in the commands that \
             send it",
            repr(name),
            a_kind(&vt.kind),
            vt.key
        ));
    }
    let here = format!("{where_}: ArgumentAssignment {}", repr(name));
    let v = super::json::whole_argument_value(vt, text, &here, vx)?;
    let mut leaves = Vec::new();
    super::criteria::whole_leaves(
        vt,
        Vec::new(),
        &v,
        name,
        &here,
        &mut leaves,
    )?;
    let flat: Vec<(Vec<PathStep>, Lit)> =
        leaves.into_iter().map(|(p, _, v)| (p, v)).collect();
    if compose(vt, &flat, 0).is_none() {
        // Only a reading that keeps an array of another size, such as
        // --match-implementation json-initial:yamcs, gets here.
        return invalid(format!(
            "{here}: argumentValue {} doesn't give every element of {} \
             type {}, and an argumentValue gives the whole value it \
             assigns: give one value for each element",
            repr(text),
            a_kind(&vt.kind),
            vt.key
        ));
    }
    Ok(v)
}

/// Finds an array, in a type or inside it, whose size or layout another
/// value gives.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// The array type's key, or `None` if there is none.
fn varying_array(vt: &VType) -> Option<String> {
    match &vt.enc {
        Encoding::Array(e)
            if e.irregular || !matches!(e.count, Count::Int(_)) =>
        {
            Some(vt.key.to_string())
        }
        Encoding::Array(e) => varying_array(&e.elem),
        Encoding::Aggregate(e) => {
            e.members.iter().find_map(|m| varying_array(&m.vtype))
        }
        _ => None,
    }
}

/// Says whether a type is an array of one dimension whose size is known
/// only when a value of it is sent, as another value gives it.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// Whether it is.
pub(super) fn variable_array(vt: &VType) -> bool {
    matches!(&vt.enc, Encoding::Array(e)
        if e.dims == 1 && !e.irregular && !matches!(e.count, Count::Int(_)))
}

/// Makes the criterion of an argument assigned by parts, or of an array
/// or an aggregate argument assigned whole (undefined 179): all of a
/// comparison of each element and member of the value its entry places
/// with the value assigned to it. Where the parts assign the whole
/// argument, as they must in a meta-command that can be sent (see
/// [`Compiler::assigned`]), and the entry places part of an array
/// argument (an ArrayArgumentRefEntry with a DimensionList), the
/// criterion compares the elements it places. Where they assign only some
/// of it -- in an abstract meta-command under `--resolve-open
/// assignment-parts-inherited:merge-parts` (undefined 174), or an array
/// whose size is known only when the command is sent, under
/// `assignment-variable-element:refuse-if-short` (undefined 175) -- it
/// compares each part assigned that the entry places.
///
/// # Arguments
///
/// * `local`  - The argument's value.
/// * `a`      - The assignment.
/// * `where_` - What assigns it, for error messages.
/// * `recs`   - The records of the model.
/// * `vx`     - The leap seconds and resolutions a value is read with.
///
/// # Returns
///
/// The criterion: an AllOf of one `==` comparison for each element and
/// member, each with its path into `local`.
///
/// # Errors
///
/// Invalid, if a value doesn't fit its part's type; Unsupported, if the
/// entry places the argument repeated, or in a shape other than its
/// type's.
fn part_assignment(
    local: Shared<Local>,
    a: &Assignment,
    where_: &str,
    recs: &mut Records,
    vx: ValueRules<'_>,
) -> Result<Term> {
    let argument = a.vtype.clone().expect("the type of an argument");
    let leaves = part_leaves(a, where_, vx)?;
    let flat: Vec<(Vec<PathStep>, Lit)> = leaves
        .iter()
        .map(|(p, _, v)| (p.clone(), v.clone()))
        .collect();
    let l = local.get(recs);
    let unplaced = || {
        unsupported(format!(
            "{where_}: the ArgumentAssignments to {} aren't yet \
             supported where its entry places it repeated, by a \
             RepeatEntry, or in a shape other than its type's: assign \
             the argument where its entry places it once and whole",
            part_or_whole(a)
        ))
    };
    let parts = match (compose(&argument, &flat, 0), &l.whole) {
        // The packet holds the elements of the argument at `at`.
        (Some(whole), Some(w)) => {
            let Lit::Array(all) = &whole else {
                unreachable!("a whole argument that is an array");
            };
            let part = w.at.iter().map(|&k| all[k].clone()).collect();
            let mut parts = Vec::new();
            super::criteria::whole_leaves(
                l.vt(),
                Vec::new(),
                &Lit::Array(part),
                &a.name,
                where_,
                &mut parts,
            )?;
            parts
        }
        (Some(whole), None) if same_shape(l.vt(), &argument) => {
            let mut parts = Vec::new();
            super::criteria::whole_leaves(
                l.vt(),
                Vec::new(),
                &whole,
                &a.name,
                where_,
                &mut parts,
            )?;
            parts
        }
        // Only some parts assigned: each one the entry places, an
        // element's index counted among the elements it places.
        (None, Some(w)) => leaves
            .into_iter()
            .filter_map(|(mut path, vt, v)| {
                let PathStep::Index(ix) = path.first_mut()? else {
                    return None;
                };
                let k = w.at.iter().position(|&k| k as i64 == ix.i)?;
                ix.i = k as i64;
                ix.count = Some(w.at.len() as i64);
                Some((path, vt, v))
            })
            .collect(),
        (None, None) if l.vt().key == argument.key => leaves,
        _ => return unplaced(),
    };
    let text = a.value.clone();
    let terms = parts
        .into_iter()
        .map(|(path, target, v)| {
            Term::Criterion(Shared::new(
                recs,
                Criterion {
                    local,
                    op: "==".into(),
                    value: Some(v),
                    text: text.clone(),
                    path,
                    target: Some(target),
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
        })
        .collect();
    Ok(Term::AllOf(Shared::new(recs, AllOf { terms, text })))
}

/// Puts together the value of an array or aggregate from values of each
/// of its elements and members, each given by its path into the whole.
///
/// # Arguments
///
/// * `vt`     - The type of the whole.
/// * `leaves` - Each value, with its path; a value whose path ends at
///              `depth` is the whole's.
/// * `depth`  - How many steps of the paths lead to the whole.
///
/// # Returns
///
/// The value, an array's elements in the order they are laid out; `None`
/// if the values leave out an element or member, or an array's size
/// varies.
pub(super) fn compose(
    vt: &VType,
    leaves: &[(Vec<PathStep>, Lit)],
    depth: usize,
) -> Option<Lit> {
    if let Some((_, v)) = leaves.iter().find(|(p, _)| p.len() == depth) {
        return Some(v.clone());
    }
    let below =
        |keep: &dyn Fn(&PathStep) -> bool| -> Vec<(Vec<PathStep>, Lit)> {
            leaves
                .iter()
                .filter(|(p, _)| p.get(depth).is_some_and(keep))
                .cloned()
                .collect()
        };
    match &vt.enc {
        Encoding::Array(e) => {
            let Count::Int(n) = e.count else {
                return None;
            };
            (0..n)
                .map(|i| {
                    let mine =
                        below(&|s| matches!(s, PathStep::Index(x) if x.i == i));
                    compose(&e.elem, &mine, depth + 1)
                })
                .collect::<Option<Vec<_>>>()
                .map(Lit::Array)
        }
        Encoding::Aggregate(e) => e
            .members
            .iter()
            .map(|m| {
                let mine = below(
                    &|s| matches!(s, PathStep::Field(f) if *f == m.ident),
                );
                compose(&m.vtype, &mine, depth + 1).map(Some)
            })
            .collect::<Option<Vec<_>>>()
            .map(Lit::Aggregate),
        _ => None,
    }
}

/// Says whether two types have the same shape: arrays of the same fixed
/// size and dimensions, of elements of the same shape; aggregates of
/// members of the same shapes; or neither array nor aggregate.
///
/// # Arguments
///
/// * `a` - One type.
/// * `b` - The other.
///
/// # Returns
///
/// Whether they do.
fn same_shape(a: &VType, b: &VType) -> bool {
    match (&a.enc, &b.enc) {
        (Encoding::Array(x), Encoding::Array(y)) => {
            matches!((&x.count, &y.count),
                (Count::Int(m), Count::Int(n)) if m == n)
                && x.dims == y.dims
                && x.shape == y.shape
                && same_shape(&x.elem, &y.elem)
        }
        (Encoding::Aggregate(x), Encoding::Aggregate(y)) => {
            x.members.len() == y.members.len()
                && x.members
                    .iter()
                    .zip(&y.members)
                    .all(|(m, n)| same_shape(&m.vtype, &n.vtype))
        }
        (Encoding::Array(_) | Encoding::Aggregate(_), _)
        | (_, Encoding::Array(_) | Encoding::Aggregate(_)) => false,
        _ => true,
    }
}

/// Lists the steps to every element and member of a type that holds no
/// array or aggregate, as an ArgumentAssignment's argumentName gives
/// them after the argument's name: member names, and indexes, one for
/// each of an array's dimensions in the order its DimensionList gives
/// them.
///
/// # Arguments
///
/// * `vt`     - The type.
/// * `prefix` - The steps to it.
/// * `out`    - Where the steps go, in the order the parts are laid out.
///
/// # Returns
///
/// `None` if an array's size varies, or several values give its layout,
/// so that its elements can't be listed.
pub(super) fn part_steps(
    vt: &VType,
    prefix: &[Step],
    out: &mut Vec<Vec<Step>>,
) -> Option<()> {
    match &vt.enc {
        Encoding::Array(e) => {
            if e.irregular || !matches!(e.count, Count::Int(_)) {
                return None;
            }
            // The starts and sizes are listed in layout order, the last
            // fastest: a column-major array's dimensions last first.
            let sizes: Vec<i64> =
                e.sizes.iter().map(|s| s.unwrap_or(0)).collect();
            let total: i64 = sizes.iter().product();
            for flat in 0..total {
                let mut rest = flat;
                let mut index = vec![0; sizes.len()];
                for k in (0..sizes.len()).rev() {
                    index[k] = e.starts[k] + rest % sizes[k];
                    rest /= sizes[k];
                }
                if e.column_major {
                    index.reverse();
                }
                let mut p = prefix.to_vec();
                p.extend(index.into_iter().map(Step::Index));
                part_steps(&e.elem, &p, out)?;
            }
            Some(())
        }
        Encoding::Aggregate(e) => {
            for m in &e.members {
                let mut p = prefix.to_vec();
                p.push(Step::Name(m.name.clone()));
                part_steps(&m.vtype, &p, out)?;
            }
            Some(())
        }
        _ => {
            out.push(prefix.to_vec());
            Some(())
        }
    }
}

/// Writes the steps to a part of an argument as an argumentName gives
/// them, such as `x[0].m`.
///
/// # Arguments
///
/// * `name`  - The argument's name.
/// * `steps` - The steps.
///
/// # Returns
///
/// The text.
pub(super) fn steps_text(name: &str, steps: &[Step]) -> String {
    let mut out = name.to_string();
    for s in steps {
        match s {
            Step::Name(m) => {
                out.push('.');
                out.push_str(m);
            }
            Step::Index(i) => out.push_str(&format!("[{i}]")),
        }
    }
    out
}

/// Checks the argument assignments of an included meta-command whose
/// arguments some values hold, and removes them from those still to
/// check.
///
/// # Arguments
///
/// * `assigned` - The assignments still to check.
/// * `values`   - The values encoded since the last check.
/// * `key`      - The meta-command's key.
/// * `where_`   - What includes it, for error messages.
/// * `recs`     - The records of the model.
/// * `vx`       - The leap seconds and resolutions a value is read with.
///
/// # Returns
///
/// A Require that fixes them, or nothing if there are none.
///
/// # Errors
///
/// Unsupported, if a value assigned doesn't fit its argument's type.
fn assignment_require(
    assigned: &mut Assigned,
    values: &[Shared<Local>],
    key: &Key,
    where_: &str,
    recs: &mut Records,
    vx: ValueRules<'_>,
) -> Result<Vec<Item>> {
    let mut crit = Vec::new();
    let mut written = Vec::new();
    let mut left = Vec::new();
    for a in assigned.drain(..) {
        match values
            .iter()
            .rev()
            .find(|l| l.get(recs).key == a.akey)
            .cloned()
        {
            Some(lc) => {
                crit.push(assignment(lc, &a, where_, recs, vx)?);
                written.push(a.value);
            }
            None => left.push(a),
        }
    }
    *assigned = left;
    if crit.is_empty() {
        return Ok(Vec::new());
    }
    let text = and_text(&crit, recs);
    Ok(vec![Item::Require(Require {
        criteria: crit,
        container: qname(key),
        text,
        fixes: true,
        late: false,
        in_command_metadata: false,
        assigned: written,
    })])
}

/// Says what an assignment assigns, for messages: an argument whole, or
/// its parts.
///
/// # Arguments
///
/// * `a` - The assignment.
///
/// # Returns
///
/// The text, such as `argument 'x' whole` or `'x[0]'`.
fn part_or_whole(a: &Assignment) -> String {
    let names: Vec<String> = a.parts.iter().map(|p| repr(&p.name)).collect();
    match (a.parts.is_empty(), &a.whole) {
        (true, _) => format!("argument {} whole", repr(&a.name)),
        (false, Some(_)) => format!(
            "argument {} whole and {} of it",
            repr(&a.name),
            names.join(", ")
        ),
        (false, None) => {
            format!("{} of argument {}", names.join(", "), repr(&a.name))
        }
    }
}

/// Gives a kind of type with its article, for messages.
///
/// # Arguments
///
/// * `kind` - The kind, such as `int` or `enum`.
///
/// # Returns
///
/// The text, such as `an int`.
pub(super) fn a_kind(kind: &str) -> String {
    if kind.starts_with(['a', 'e', 'i', 'o', 'u']) {
        format!("an {kind}")
    } else {
        format!("a {kind}")
    }
}

impl<'a> Compiler<'a> {
    /// Refuses what tcs-xtce doesn't support in a CommandContainer: its
    /// own ancillary data, as [`super::refuse_own_ancillary`] does an
    /// element's, and a rate whose bounds are out of order, as
    /// [`super::refuse_rate_bounds`] does; and handles its checks that
    /// name no field for their value, as [`Compiler::check_locations`]
    /// does.
    ///
    /// # Arguments
    ///
    /// * `cc`     - The CommandContainer.
    /// * `path`   - The key of the SpaceSystem its meta-command is in.
    /// * `where_` - What includes it, for messages.
    ///
    /// # Errors
    ///
    /// As [`super::refuse_own_ancillary`], [`super::refuse_rate_bounds`],
    /// [`Compiler::check_rate_streams`] and [`Compiler::check_locations`].
    fn cc_unsupported(
        &mut self,
        cc: &x::CommandContainerType,
        path: &[String],
        where_: &str,
    ) -> Result<()> {
        let what = format!("{where_}: command container {}", cc.name);
        super::refuse_own_ancillary(
            &|w| cc.write_xml(w, "CommandContainer"),
            &what,
        )?;
        super::refuse_rate_bounds(
            cc.default_rate_in_stream.as_ref(),
            cc.rate_in_stream_set.as_ref(),
            &what,
        )?;
        self.check_rate_streams(cc.rate_in_stream_set.as_ref(), path, &what)?;
        self.check_locations(cc.binary_encoding.as_ref(), &what)
    }

    /// Resolves a reference to a meta-command.
    ///
    /// # Arguments
    ///
    /// * `ref_` - The reference.
    /// * `path` - The key of the SpaceSystem it is written in.
    ///
    /// # Returns
    ///
    /// The meta-command's key; a name a MetaCommandRef gives is followed
    /// to the meta-command it imports.
    ///
    /// # Errors
    ///
    /// Unsupported, if it names none.
    pub(crate) fn mc_key(&self, ref_: &str, path: &[String]) -> Result<Key> {
        let has = |k: &[String]| {
            self.mcs.contains(k) || self.mc_imports.contains_key(k)
        };
        let key = self.resolve(ref_, path, &has, "meta-command")?;
        Ok(self.mc_imports.get(&key).cloned().unwrap_or(key))
    }

    /// Resolves a reference to a container a command may include: one of
    /// a CommandContainerSet or of telemetry.
    ///
    /// # Arguments
    ///
    /// * `ref_` - The reference.
    /// * `path` - The key of the SpaceSystem it is written in.
    ///
    /// # Returns
    ///
    /// The container's key in `tc_containers`.
    ///
    /// # Errors
    ///
    /// Unsupported, if it names none (see "References that name nothing"
    /// in the manual), or if the nearest container of the name is a
    /// meta-command's CommandContainer.
    pub(crate) fn tc_key(&self, ref_: &str, path: &[String]) -> Result<Key> {
        let key = self.any_container_key(ref_, path)?;
        if !self.tc_containers.contains(&key) {
            return unsupported(format!(
                "container reference {} in {} names the CommandContainer {} \
                 of a meta-command, which can't be used here",
                repr(ref_.trim()),
                qname(path),
                qname(&key)
            ));
        }
        Ok(key)
    }

    /// Resolves a reference to a meta-command's CommandContainer.
    ///
    /// # Arguments
    ///
    /// * `ref_` - The reference.
    /// * `path` - The key of the SpaceSystem it is written in.
    ///
    /// # Returns
    ///
    /// The CommandContainer's key in `mc_containers`, or `None` if the
    /// nearest container of the name is of a CommandContainerSet or of
    /// telemetry.
    ///
    /// # Errors
    ///
    /// Unsupported, if it names no container (see "References that name
    /// nothing" in the manual).
    fn mcc_key(&self, ref_: &str, path: &[String]) -> Result<Option<Key>> {
        let key = self.any_container_key(ref_, path)?;
        Ok(self.mc_containers.contains_key(&key).then_some(key))
    }

    /// Collects the arguments visible in a MetaCommand: its own and its
    /// bases'.
    ///
    /// # Arguments
    ///
    /// * `key`  - The MetaCommand's key.
    /// * `seen` - The keys of the meta-commands derived from it, to find
    ///            cycles; empty when called from outside.
    ///
    /// # Returns
    ///
    /// The arguments; its own replace its bases'.
    ///
    /// # Errors
    ///
    /// Cycle, if the inheritance chain is a loop; Unsupported, if a base
    /// doesn't resolve.
    pub(crate) fn arg_scope(
        &self,
        key: &Key,
        seen: &[Key],
    ) -> Result<ArgScope<'a>> {
        let (path, mc) = self.mcs.get(key).unwrap().clone();
        if seen.contains(key) {
            return Err(self.cycle(
                key,
                mc.at,
                &format!(
                    "meta-command inheritance loop through {}",
                    qname(key)
                ),
            ));
        }
        let mut scope = ArgScope::new();
        if let Some(b) = &mc.base_meta_command {
            let bkey = self.mc_key(&b.meta_command_ref, &path)?;
            let mut s = seen.to_vec();
            s.push(key.clone());
            scope.extend(self.arg_scope(&bkey, &s)?);
        }
        for a in mc.argument_list.iter().flat_map(|l| l.argument.iter()) {
            scope.insert(a.name.clone(), (key.clone(), a));
        }
        Ok(scope)
    }

    /// Makes a new value of an argument, for an entry that holds it.
    ///
    /// # Arguments
    ///
    /// * `scope`  - The arguments visible, as `arg_scope` gives them.
    /// * `name`   - The argument's name.
    /// * `where_` - What refers to it, for error messages.
    ///
    /// # Returns
    ///
    /// The Local, with the argument's type.
    ///
    /// # Errors
    ///
    /// Unsupported, if the argument isn't visible, as
    /// [`unresolved_argument`] says, its type isn't supported, or it has
    /// AncillaryData of a removed tcs-xtce extension; Invalid, if its
    /// argumentTypeRef names no type.
    pub(crate) fn arg_local(
        &mut self,
        scope: &ArgScope<'a>,
        name: &str,
        where_: &str,
    ) -> Result<Shared<Local>> {
        let Some((owner, a)) = scope.get(name).cloned() else {
            return unresolved_argument(where_, name, "");
        };
        let opath = self.mcs.get(&owner).unwrap().0.clone();
        let tkey = self.resolve_type_ref(
            &a.argument_type_ref,
            &opath,
            TypeTable::Arg,
        )?;
        let vt = self.vtype(&tkey, TypeTable::Arg)?;
        let local =
            self.local(&a.name, &format!("{}#{}", qname(&owner), a.name), vt);
        let lvt = local.get(&self.recs).vt().clone();
        let key = local.get(&self.recs).key.clone();
        super::refuse_own_ancillary(
            &|w| a.write_xml(w, "Argument"),
            &format!("argument {key}"),
        )?;
        // The argument's initialValue takes precedence over its type's.
        let initial = match &a.initial_value {
            Some(v) => Some(super::criteria::initial(
                &lvt,
                super::xtype::InitialValue::Text(v),
                &format!("argument {key}"),
                ValueRules {
                    leap: &self.leap,
                    resolve: &self.resolve,
                    bools: BoolForm::XsBoolean,
                },
            )?),
            None => lvt.initial.clone(),
        };
        local.get_mut(&mut self.recs).initial = initial;
        Ok(local)
    }

    /// Compiles a Message: the container it names, chosen by its
    /// MatchCriteria, like a container derived from it with no entries of
    /// its own. Where that container has a BaseContainer, the message has
    /// the base's entries and criteria, as any container derived from it
    /// does (XTCE 1.3 specification, 6.1.2.3.1, p. 14); the Element
    /// Description's "those items should be ignored for Message" (4.3.5,
    /// p. 4-155) contradicts that, and the normative text wins
    /// (contradictory 60).
    ///
    /// # Arguments
    ///
    /// * `key` - The Message's key.
    ///
    /// # Returns
    ///
    /// Its Node; one that can't be compiled has an `error` saying why.
    ///
    /// # Errors
    ///
    /// Cycle, if compiling its container finds a loop.
    pub(crate) fn msg_node(&mut self, key: &Key) -> Result<Shared<Node>> {
        let (path, m) = self.messages.get(key).unwrap().clone();
        let node = Shared::new(
            &mut self.recs,
            Node {
                kind: "tm".into(),
                key: qname(key),
                name: m.name.clone(),
                abstract_: false,
                message: true,
                ..Node::default()
            },
        );
        // Messages are named apart from containers.
        let mut mkey = vec!["message".to_string()];
        mkey.extend(key.iter().cloned());
        self.nodes.insert(mkey, node);
        self.set_node_place(&node, key, m.at);
        let where_ = format!("message {}", node.get(&self.recs).key);
        // A value its MatchCriteria read from the table is its.
        let outer_node = self.table_node.replace(node);
        let built: Result<()> = (|| {
            super::refuse_own_ancillary(
                &|w| m.write_xml(w, "Message"),
                &where_,
            )?;
            let ckey =
                self.container_key(&m.container_ref.container_ref, &path)?;
            let base = self.tm_node(&ckey)?;
            if base.get(&self.recs).error.is_some() {
                return unsupported(format!(
                    "base container {} is not supported",
                    base.get(&self.recs).key
                ));
            }
            node.get_mut(&mut self.recs).base = Some(base);
            let crit = self.match_(
                CritRef::match_criteria(&m.match_criteria),
                &path,
                &base.scope(&self.recs),
                &where_,
                None,
            )?;
            if crit.is_empty() {
                return invalid(format!(
                    "{where_}: MatchCriteria with no comparisons"
                ));
            }
            self.message_layout(key, &crit, &where_)?;
            node.get_mut(&mut self.recs).criteria = crit;
            base.get_mut(&mut self.recs).children.push(node);
            Ok(())
        })();
        self.table_node = outer_node;
        match built {
            Ok(()) => {}
            Err(e) => {
                let m = self.node_failed(&node, e)?;
                let n = node.get_mut(&mut self.recs);
                n.error = Some(m);
                n.base = None;
            }
        }
        self.order.push(node);
        Ok(node)
    }

    /// Lists the keys of the messages a message is a candidate among: those
    /// of its MessageSet, and those of each service whose MessageRefSet
    /// names it.
    ///
    /// # Arguments
    ///
    /// * `key` - The message's key.
    ///
    /// # Returns
    ///
    /// Each set of candidates, the message among them.
    fn message_candidates(&self, key: &Key) -> Vec<Vec<Key>> {
        let path = &key[..key.len() - 1];
        let mut sets = vec![self
            .messages
            .keys()
            .iter()
            .filter(|k| &k[..k.len() - 1] == path)
            .cloned()
            .collect::<Vec<Key>>()];
        let has = |k: &[String]| self.messages.contains(k);
        for skey in self.services.keys().to_vec() {
            let (spath, sv) = self.services.get(&skey).unwrap();
            let x::ServiceChoice::MessageRefSet(set) = &sv.choice else {
                continue;
            };
            let refs: Vec<Key> = set
                .message_ref
                .iter()
                .filter_map(|m| {
                    self.resolve(&m.message_ref, spath, &has, "message").ok()
                })
                .collect();
            if refs.contains(key) {
                sets.push(refs);
            }
        }
        sets
    }

    /// Checks, as `--resolve-open message-match-layout` says (incomplete
    /// 21), where the parameters a message's MatchCriteria compare are
    /// among the messages it is a candidate among, when their containers
    /// differ: `each-candidate` decodes a packet by each message's
    /// container in turn and tests its criteria there, as tcs-xtce 0 did;
    /// `shared-base` needs each parameter at one place in a container
    /// that every candidate's container is or derives from, and refuses
    /// a document where one isn't; `reject` refuses it too, as the
    /// readings differ there. Where the candidates share one container,
    /// or the parameters are in a base they all share, the readings
    /// agree.
    ///
    /// # Arguments
    ///
    /// * `key`    - The message's key.
    /// * `crit`   - Its criteria.
    /// * `where_` - What the message is, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, under `reject` and `shared-base`, for a parameter not
    /// in a base the candidates' containers all share.
    fn message_layout(
        &mut self,
        key: &Key,
        crit: &[Term],
        where_: &str,
    ) -> Result<()> {
        if self.resolve.is("message-match-layout", "each-candidate") {
            return Ok(());
        }
        for set in self.message_candidates(key) {
            let mut chains: Vec<Vec<Shared<Node>>> = Vec::new();
            let mut names: Vec<String> = Vec::new();
            for m in &set {
                let (mpath, msg) = self.messages.get(m).unwrap().clone();
                let Ok(ckey) = self
                    .container_key(&msg.container_ref.container_ref, &mpath)
                else {
                    continue;
                };
                let c = self.tm_node(&ckey)?;
                let chain = c.chain(&self.recs);
                if !chains.iter().any(|h| h.last() == chain.last()) {
                    names.push(qname(m));
                    chains.push(chain);
                }
            }
            if chains.len() < 2 {
                continue;
            }
            // The containers every candidate's container is or derives
            // from.
            let shared: Vec<Shared<Node>> = chains[0]
                .iter()
                .filter(|n| chains.iter().all(|h| h.contains(n)))
                .cloned()
                .collect();
            let laid: Vec<Shared<Local>> = shared
                .iter()
                .flat_map(|n| walk(&n.get(&self.recs).items, true, &self.recs))
                .filter_map(|i| match i {
                    Item::Value(v) => Some(v.local),
                    _ => None,
                })
                .collect();
            for t in crit {
                for l in t.locals(&self.recs) {
                    if laid.iter().any(|x| x.same(&l)) {
                        continue;
                    }
                    let what = format!(
                        "its MatchCriteria compare {}, which the containers \
                         of the messages that tell a packet apart with it \
                         ({}) don't all lay out at one place in a container \
                         they share",
                        l.get(&self.recs).name,
                        names.join(", ")
                    );
                    if self.resolve.is("message-match-layout", "shared-base") {
                        return unsupported(format!(
                            "{where_}: under \x02--resolve-open \
                             message-match-layout:shared-base, {what}: lay it \
                             out in a base container they all derive from, or \
                             use \x01--resolve-open \
                             message-match-layout:each-candidate"
                        ));
                    }
                    return crate::resolve::rejected(
                        "message-match-layout",
                        where_,
                        &format!(
                            "{what}, and XTCE doesn't say where a message's \
                             criteria find their values (incomplete 21): \
                             in each message's own container, tried in turn, \
                             or in a base they all share; lay it out in a \
                             base container they all derive from"
                        ),
                    );
                }
            }
        }
        Ok(())
    }

    /// Compiles a MetaCommand, and its bases, once.
    ///
    /// # Arguments
    ///
    /// * `key` - The MetaCommand's key.
    ///
    /// # Returns
    ///
    /// Its Node; one that can't be compiled has an `error` saying why.
    ///
    /// # Errors
    ///
    /// Cycle, if its inheritance chain is a loop, or a container includes
    /// itself.
    pub(crate) fn tc_node(&mut self, key: &Key) -> Result<Shared<Node>> {
        // Meta-commands are named apart from containers, which may have
        // the same names.
        let nkey = mc_node_key(key);
        if let Some(n) = self.nodes.get(&nkey) {
            if n.get(&self.recs).building {
                let at = self.mcs.get(key).unwrap().1.at;
                return Err(self.cycle(
                    key,
                    at,
                    &format!(
                        "meta-command inheritance loop through {}",
                        qname(key)
                    ),
                ));
            }
            return Ok(*n);
        }
        let (path, mc) = self.mcs.get(key).unwrap().clone();
        let node = Shared::new(
            &mut self.recs,
            Node {
                kind: "tc".into(),
                key: qname(key),
                name: mc.name.clone(),
                in_command_metadata: true,
                abstract_: mc.abstract_.unwrap_or(false),
                building: true,
                ..Node::default()
            },
        );
        self.nodes.insert(nkey, node);
        self.set_node_place(&node, key, mc.at);
        // What a meta-command being compiled has noted of the arguments
        // its conditions compare (undefined 171), kept while this one is.
        let outer_unplaced = std::mem::take(&mut self.unplaced);
        let outer_placed = std::mem::take(&mut self.args_placed);
        // A value its conditions read from the table is its.
        let outer_node = self.table_node.replace(node);
        let built = self.tc_build(&node, key, &path, mc);
        self.table_node = outer_node;
        self.unplaced = outer_unplaced;
        self.args_placed = outer_placed;
        match built {
            Ok(()) => {}
            Err(e) => {
                let m = self.node_failed(&node, e)?;
                let n = node.get_mut(&mut self.recs);
                n.error = Some(m);
                n.base = None;
            }
        }
        node.get_mut(&mut self.recs).building = false;
        self.order.push(node);
        Ok(node)
    }

    /// Builds a MetaCommand's node, for `tc_node`.
    ///
    /// # Arguments
    ///
    /// * `node` - The node, being built.
    /// * `key`  - The MetaCommand's key.
    /// * `path` - The key of the SpaceSystem it is defined in.
    /// * `mc`   - The MetaCommand.
    ///
    /// # Errors
    ///
    /// Unsupported, if it can't be compiled; Cycle, for a loop.
    fn tc_build(
        &mut self,
        node: &Shared<Node>,
        key: &Key,
        path: &Key,
        mc: &'a x::MetaCommandType,
    ) -> Result<()> {
        let nkey = node.get(&self.recs).key.clone();
        let where_ = format!("meta-command {nkey}");
        super::refuse_own_ancillary(
            &|w| mc.write_xml(w, "MetaCommand"),
            &where_,
        )?;
        let mut base: Option<Shared<Node>> = None;
        let mut base_key: Option<Key> = None;
        let mut assigned = Vec::new();
        let scope = self.arg_scope(key, &[])?;
        let ak = |n: &str| arg_key_of(&scope, n, &where_);
        if let Some(bmc) = &mc.base_meta_command {
            let bkey = self.mc_key(&bmc.meta_command_ref, path)?;
            // The list may be left out (contradictory 24): the schema's
            // minOccurs="0" decides, not its annotation's "required".
            base_key = Some(bkey.clone());
            let b = self.tc_node(&bkey)?;
            if b.get(&self.recs).error.is_some() {
                return unsupported(format!(
                    "base meta-command {} is not supported",
                    b.get(&self.recs).key
                ));
            }
            node.get_mut(&mut self.recs).base = Some(b);
            let inherited = self
                .node_assign
                .get(&b.index())
                .map(|a| a.assigned.clone())
                .unwrap_or_default();
            assigned = self.assigned(mc, &scope, inherited, &where_)?;
            base = Some(b);
        }
        let unbased = mc
            .command_container
            .as_ref()
            .is_some_and(|cc| cc.base_container.is_none());
        // Its CommandContainer is "only inherited if the BaseContainer is
        // explicitly set" (Element Description, 4.4.5.2.3.4; contradictory
        // 25): its packet is its own entries alone, unless
        // `--match-implementation command-container-base:yamcs` copies
        // Yamcs, which extends its BaseMetaCommand's container.
        let detached =
            unbased && self.resolve.departs("command-container-base").is_none();
        if base.is_some() && detached {
            base = None;
            node.get_mut(&mut self.recs).base = None;
        }
        let what = format!("{where_}: its CommandContainer");
        if let Some(cc) = &mc.command_container {
            if self.other_base_container(cc, path, base_key.as_ref(), &what)? {
                // Under command-base-other:named, the container it names
                // is its base, and its BaseMetaCommand's isn't included
                // (contradictory 80).
                base = None;
                node.get_mut(&mut self.recs).base = None;
            }
        }
        // A base's padding up to its own SizeInBits counts only where the
        // base is the packet, not in the part of this command that is the
        // base's, as --resolve-open base-size-pads reads it (the user's
        // decisions Q-dp-26, 2027-01-01, and Q-dp-27, 2027-01-02).
        if let Some(b) = &base {
            if mc.command_container.is_some() {
                self.refuse_base_pads(b, &where_)?;
            } else if self.resolve.is(BASE_SIZE_PADS, "not-padded") {
                // Without a CommandContainer of its own, its packet is its
                // base's container, whose padding is then its own too.
                let pad = b.get(&self.recs).own_items.clone();
                node.get_mut(&mut self.recs).own_items = pad;
            }
        }
        // A check in the container its CommandContainer extends, its
        // BaseMetaCommand's or a base of that, may or may not cover its own
        // entries (undefined 81).
        let extended = match (&mc.command_container, &base) {
            (Some(_), Some(b)) => b.chain(&self.recs),
            _ => Vec::new(),
        };
        for n in extended {
            let edc = self.node_edc.get(&n.index()).cloned().flatten();
            if !edc_items(edc.and_then(|e| e.0)).is_empty() {
                let key = n.get(&self.recs).key.clone();
                return base_check_transform(
                    &where_,
                    &format!("the CommandContainer of {key}"),
                    "ErrorDetectCorrect",
                );
            }
        }
        // The arguments its bases' conditions compare that no entry of
        // theirs places, whose values the program gives (undefined 171).
        for b in base.iter().flat_map(|b| b.chain(&self.recs)) {
            for local in b.get(&self.recs).given.clone() {
                let l = local.get(&self.recs);
                self.unplaced.push(Unplaced {
                    key: l.key.clone(),
                    name: l.name.clone(),
                    local,
                    where_: where_.clone(),
                    entry: String::new(),
                    skips: false,
                    inherited: true,
                });
            }
        }
        self.included_checks = Vec::new();
        self.tc_conditional = false;
        if let Some(cc) = &mc.command_container {
            let be = cc.binary_encoding.as_ref();
            self.node_edc.insert(node.index(), Some((be, path.clone())));
            let mut values = base
                .as_ref()
                .map(|b| b.scope(&self.recs))
                .unwrap_or_default();
            let mut prefix: Vec<Item> = Vec::new();
            let cb = self.cc_base(cc, path, &what)?;
            if let CcBase::Shared(sh) = &cb {
                prefix = self.tc_include(
                    sh,
                    &scope,
                    &where_,
                    &mut values,
                    &[],
                    true,
                )?;
                if let Some(rc) = cc_criteria(cc) {
                    let terms = self.match_(
                        CritRef::restriction(rc),
                        path,
                        &values,
                        &where_,
                        Some(&ak),
                    )?;
                    self.command_criteria(&terms, &qname(sh), &where_)?;
                    prefix.extend(asserted(terms, qname(sh), true, &self.recs));
                }
            } else if let (CcBase::Command(bc), None) = (&cb, &base) {
                // Another meta-command's CommandContainer, which this
                // one extends without inheriting from it (undefined 73).
                return self.private_container(bc, &what);
            } else if let CcBase::Command(_) = &cb {
                // The container of its BaseMetaCommand, or, through bases
                // with no CommandContainer of their own, theirs, as
                // other_base_container found.
                if let Some(rc) = cc_criteria(cc) {
                    // Like argument assignments: what they fix, encoding
                    // writes, and decoding picks the command by them.
                    let bscope = base.as_ref().unwrap().scope(&self.recs);
                    let terms = self.match_(
                        CritRef::restriction(rc),
                        path,
                        &bscope,
                        &where_,
                        Some(&ak),
                    )?;
                    let bkey =
                        base.as_ref().unwrap().get(&self.recs).key.clone();
                    self.command_criteria(&terms, &bkey, &where_)?;
                    node.get_mut(&mut self.recs).criteria.extend(terms);
                }
            }
            // Under --match-implementation command-container-base:yamcs, a
            // CommandContainer without a BaseContainer still extends the
            // container of its BaseMetaCommand, as Yamcs reads it.
            self.cc_unsupported(cc, path, &where_)?;
            // Its checks cover the command from its start, and its
            // transform only its own entries (undefined 159 and 160).
            let inherits = holds_entries(&prefix, &self.recs)
                || base.as_ref().is_some_and(|b| {
                    holds_entries(&b.all_items(&self.recs), &self.recs)
                });
            self.own_transform(be, inherits, false, false, &what)?;
            let entries = tc_entries(cc);
            let from = values.len();
            if has_transform(be) {
                // Its checks are in it.
                self.node_edc.insert(node.index(), None);
                let m = self.next_id();
                let mut inner = vec![Item::Mark(Mark { id: m })];
                inner.extend(self.tc_items(
                    &entries,
                    be,
                    &scope,
                    path,
                    &where_,
                    &mut values,
                    m,
                    m,
                    &[],
                )?);
                self.number_after_bases(&values, from);
                let outer = values[..from].to_vec();
                let wrapped = self.wrap_transform(
                    be, inner, m, &where_, path, &nkey, None, &outer,
                )?;
                prefix.extend(wrapped);
                node.get_mut(&mut self.recs).items = prefix;
            } else {
                // A size of its own counts its own entries only, not
                // those it extends (the user's decision Q-dp-4,
                // 2026-12-31, on 660.1-G-2, 9.3.2.5, p. 9-7, whose
                // PWHTMRPacket is such a command): from a Mark at their
                // start, from which its end is measured too. Without a
                // BinaryEncoding, it has the size of the container it
                // extends, as the Element Description's Table 4-19 says
                // of containers and 4.4.5.2.3.4 c) and 4.4.5.2.4.9 of
                // CommandContainers, read as inherited-size says
                // (ambiguous 9); whole-packet, the tcsxtce-0 pin, gives it
                // none, as tcs-xtce 0 did (the user's decision Q-dp-25,
                // 2027-01-01: the pin reproduces tcs-xtce 0 exactly).
                let derived = base.is_some() || matches!(cb, CcBase::Shared(_));
                let sz = self.cc_sizing(key, be, path, derived, &what)?;
                let own_mark = (inherits && sz.own).then(|| {
                    let id = self.next_id();
                    prefix.push(Item::Mark(Mark { id }));
                    id
                });
                let own = self.tc_items(
                    &entries,
                    sz.be,
                    &scope,
                    path,
                    &where_,
                    &mut values,
                    0,
                    own_mark.unwrap_or(0),
                    &[],
                )?;
                self.number_after_bases(&values, from);
                prefix.extend(own);
                node.get_mut(&mut self.recs).items = prefix;
                let all = node.all_items(&self.recs);
                let at = Measure::from(0, own_mark);
                let pad = self
                    .tc_size_pad(sz.be, &all, at, &where_, &values, &sz.path)?;
                self.place_mc_pad(node, key, pad);
            }
        }
        self.settle_unplaced(node, &where_)?;
        let inc = std::mem::take(&mut self.included_checks);
        self.node_included.insert(node.index(), inc);
        self.assignment_criteria(node, assigned, &where_)?;
        self.place_assignments(node);
        self.check_rest(node, &where_)?;
        let fit = self.resolve.is("end-not-last", "fit");
        check_tail(node, &where_, fit, &self.recs)?;
        check_aligned(&node.all_items(&self.recs), &where_, &self.recs)?;
        if let Err(e) = self.reject_layout(node, &where_) {
            self.layout_refused.insert(node.index());
            return Err(e);
        }
        if !node.get(&self.recs).abstract_ {
            let checks = self.node_checks(node, &where_)?;
            node.get_mut(&mut self.recs).checks = checks;
        }
        let (significance, verifiers, sending) = self.commanding(key)?;
        let n = node.get_mut(&mut self.recs);
        n.significance = significance;
        n.verifiers = verifiers;
        n.constraints = sending.constraints;
        n.interlock = sending.interlock;
        n.to_set = sending.to_set;
        n.suspensions = sending.suspensions;
        if let Some(b) = base {
            let pos = self.mcs.position(key).unwrap();
            let len = self.mcs.keys().len();
            self.adopt(&b, node, pos, len);
        }
        Ok(())
    }

    /// Gives the argument assignments that hold for a meta-command: its
    /// BaseMetaCommand's ArgumentAssignments, each replacing an inherited
    /// one to the same argument, as the Green Book's Table 4-20 says.
    ///
    /// An ArgumentAssignment may name an element or member of an argument
    /// (`x[0]`, `x.m`), as the schema's ExpandedNameReferenceNoPathType
    /// allows; the ones to parts of one argument are gathered into one
    /// assignment of it, which they must, together, assign whole in a
    /// meta-command that can be sent. Parts of one argument assigned in
    /// more than one meta-command of the chain, or the argument whole in
    /// one and by parts in another, are read as `--resolve-open
    /// assignment-parts-inherited` says (undefined 174); a part that both
    /// assign is the derived one's, as Table 4-20 has it, under each of
    /// its readings that reads them.
    ///
    /// # Arguments
    ///
    /// * `mc`        - The XTCE MetaCommand.
    /// * `scope`     - Its arguments, as `arg_scope` gives them.
    /// * `inherited` - The assignments that hold for its base.
    /// * `where_`    - What it is, for error messages.
    ///
    /// # Returns
    ///
    /// The assignments, in the order first assigned.
    ///
    /// # Errors
    ///
    /// Invalid, if one assigns an argument that isn't visible, or names a
    /// part the argument hasn't (see [`Compiler::assignment_part`]);
    /// Unsupported, for what [`Compiler::own_assigned`] refuses, under
    /// `assignment-parts-inherited:reject` for parts assigned across the
    /// chain, or for an argument left assigned only in part (see
    /// [`Compiler::whole_by_parts`]).
    fn assigned(
        &mut self,
        mc: &x::MetaCommandType,
        scope: &ArgScope<'a>,
        inherited: Assigned,
        where_: &str,
    ) -> Result<Assigned> {
        let mut out = inherited;
        for a in self.own_assigned(mc, scope, where_)? {
            match out.iter().position(|e| e.akey == a.akey) {
                Some(i) if out[i].parts.is_empty() && a.parts.is_empty() => {
                    out[i] = a;
                }
                Some(i) => out[i] = self.inherit_parts(&out[i], a, where_)?,
                None => out.push(a),
            }
        }
        // An abstract meta-command, never sent, may leave parts to the
        // commands derived from it: whether they may give them is
        // assignment-parts-inherited's, asked where they do.
        if mc.abstract_ != Some(true) {
            for a in out.iter().filter(|a| !a.parts.is_empty()) {
                self.whole_by_parts(a, where_)?;
            }
        }
        Ok(out)
    }

    /// Combines a derived meta-command's assignment to an argument with
    /// its base's, where either assigns parts of it (undefined 174), as
    /// `--resolve-open assignment-parts-inherited` says: refused under
    /// `reject`; under `merge-parts`, each part the derived one's where
    /// it assigns that part, its base's otherwise; under
    /// `derived-replaces-argument`, the derived one's alone.
    ///
    /// # Arguments
    ///
    /// * `base`   - The assignment that holds for the base.
    /// * `own`    - The derived meta-command's assignment.
    /// * `where_` - What the derived meta-command is, for error messages.
    ///
    /// # Returns
    ///
    /// The assignment that holds for the derived meta-command.
    ///
    /// # Errors
    ///
    /// Unsupported, naming the point, under `reject`.
    fn inherit_parts(
        &self,
        base: &Assignment,
        own: Assignment,
        where_: &str,
    ) -> Result<Assignment> {
        match self.resolve.get(INHERITED_ISSUE) {
            "reject" => {
                let (b, o) = (part_or_whole(base), part_or_whole(&own));
                crate::resolve::rejected(
                    INHERITED_ISSUE,
                    where_,
                    &format!(
                        "it assigns {o} while a base meta-command assigns \
                         {b}, and no XTCE document says what a derived \
                         meta-command's assignment to an argument, or to a \
                         part of it, does to its base's assignments to \
                         other parts of it (undefined 174). merge-parts \
                         takes each part from the nearest meta-command \
                         that assigns it; derived-replaces-argument takes \
                         the derived meta-command's assignments to the \
                         argument alone"
                    ),
                )
            }
            // An assignment that gives every part, whole, is nearest for
            // each.
            "merge-parts" if !own.parts.is_empty() && own.whole.is_none() => {
                let mut m = base.clone();
                if m.parts.is_empty() {
                    m.whole = Some(std::mem::take(&mut m.value));
                    m.vtype.clone_from(&own.vtype);
                }
                for p in own.parts {
                    match m.parts.iter_mut().find(|q| q.steps == p.steps) {
                        Some(q) => *q = p,
                        None => m.parts.push(p),
                    }
                }
                m.retext();
                Ok(m)
            }
            _ => Ok(own),
        }
    }

    /// Gives a meta-command's own argument assignments, those of its
    /// BaseMetaCommand's ArgumentAssignmentList: one for each argument,
    /// those to parts of an argument gathered into one. An argument, or a
    /// part of one, assigned again is read as `--resolve-open
    /// assignment-repeated` says (undefined 172); an argument assigned
    /// whole and by parts, as `assignment-whole-and-part` and its
    /// `--match-implementation` say (undefined 173); and the whole value of
    /// an array or an aggregate, as `assignment-whole-value` says
    /// (undefined 179).
    ///
    /// # Arguments
    ///
    /// * `mc`     - The XTCE MetaCommand.
    /// * `scope`  - Its arguments, as `arg_scope` gives them.
    /// * `where_` - What it is, for error messages.
    ///
    /// # Returns
    ///
    /// The assignments, in the order first assigned.
    ///
    /// # Errors
    ///
    /// Invalid, as [`Compiler::assignment_part`] says, or if a value
    /// doesn't fit its part's type; Unsupported, naming the point, under
    /// the `reject` reading of any of the points, or as
    /// [`Compiler::assignment_part`] and [`part_leaves`] say.
    fn own_assigned(
        &mut self,
        mc: &x::MetaCommandType,
        scope: &ArgScope<'a>,
        where_: &str,
    ) -> Result<Assigned> {
        let mut out: Assigned = Vec::new();
        for asg in mc
            .base_meta_command
            .iter()
            .flat_map(|b| b.argument_assignment_list.iter())
            .flat_map(|l| l.argument_assignment.iter())
        {
            let written = &asg.argument_name;
            let (name, steps) = self.assignment_ref(scope, written, where_)?;
            let owner = &scope[&name].0;
            let akey = format!("{}#{name}", qname(owner));
            let value = asg.argument_value.clone();
            let prev = out.iter().position(|e| e.akey == akey);
            if steps.is_empty() {
                let Some(i) = prev else {
                    // An array's or an aggregate's whole value is compared
                    // element by element and member by member.
                    let vt = self.arg_type(scope, &name, where_)?;
                    let compound = matches!(
                        vt.enc,
                        Encoding::Array(_) | Encoding::Aggregate(_)
                    );
                    out.push(Assignment {
                        akey,
                        name,
                        value,
                        parts: Vec::new(),
                        vtype: compound.then_some(vt),
                        whole: None,
                    });
                    continue;
                };
                let e = &mut out[i];
                if e.parts.is_empty() {
                    self.assigned_again(where_, written)?;
                    e.value = value;
                    continue;
                }
                match e.whole {
                    Some(_) => self.assigned_again(where_, written)?,
                    None => self.whole_and_part(where_, e, written)?,
                };
                e.whole = Some(value);
                continue;
            }
            let vt =
                self.assignment_part(scope, &name, written, &steps, where_)?;
            let part = AssignedPart {
                name: written.clone(),
                steps,
                value,
            };
            let Some(i) = prev else {
                out.push(Assignment {
                    akey,
                    name,
                    value: String::new(),
                    parts: vec![part],
                    vtype: Some(vt),
                    whole: None,
                });
                continue;
            };
            let e = &mut out[i];
            if e.parts.is_empty() {
                self.whole_and_part(where_, e, written)?;
                e.whole = Some(std::mem::take(&mut e.value));
                e.vtype = Some(vt);
                e.parts.push(part);
                continue;
            }
            match e.parts.iter_mut().find(|p| p.steps == part.steps) {
                Some(p) => {
                    self.assigned_again(where_, written)?;
                    *p = part;
                }
                None => e.parts.push(part),
            }
        }
        let vx = ValueRules {
            leap: &self.leap,
            resolve: &self.resolve,
            bools: BoolForm::XsBoolean,
        };
        let yamcs = self.resolve.departs(WHOLE_PART_ISSUE).is_some();
        for a in out.iter_mut().filter(|a| a.vtype.is_some()) {
            if let (Some(w), true) = (&a.whole, yamcs) {
                // Yamcs matches assignments by whole argument names only,
                // and so takes the whole value and leaves the parts out.
                a.value = w.clone();
                a.whole = None;
                a.parts.clear();
            }
            part_leaves(a, where_, vx)?;
            a.retext();
        }
        Ok(out)
    }

    /// Refuses, under `--resolve-open assignment-repeated:reject`, an
    /// ArgumentAssignment to an argument, or a part of one, that the same
    /// ArgumentAssignmentList assigns earlier (undefined 172): a
    /// BaseMetaCommand's, or a BlockMetaCommand step's; under `last-wins`
    /// the later one replaces it.
    ///
    /// # Arguments
    ///
    /// * `where_`  - What the list is in, for the message.
    /// * `written` - The later ArgumentAssignment's argumentName.
    ///
    /// # Errors
    ///
    /// Unsupported, naming the point, under `reject`.
    pub(super) fn assigned_again(
        &self,
        where_: &str,
        written: &str,
    ) -> Result<()> {
        if !self.resolve.is(REPEATED_ISSUE, "reject") {
            return Ok(());
        }
        crate::resolve::rejected(
            REPEATED_ISSUE,
            where_,
            &format!(
                "its ArgumentAssignmentList assigns {} more than once, and \
                 no XTCE document says whether a list may assign an \
                 argument, or an element or member of one, twice, nor \
                 which value then holds (undefined 172). last-wins takes \
                 the last value given",
                repr(written)
            ),
        )
    }

    /// Refuses, under `--resolve-open assignment-whole-and-part:reject`,
    /// an ArgumentAssignmentList that assigns an argument whole and a
    /// part of it (undefined 173). Under `part-overrides` each part
    /// replaces its piece of the whole value; under
    /// `--match-implementation assignment-whole-and-part:yamcs` the whole
    /// value is taken, the parts left out (see
    /// [`Compiler::own_assigned`]). Either reads the whole value as
    /// `assignment-whole-value` says (undefined 179).
    ///
    /// # Arguments
    ///
    /// * `where_`  - What the list is in, for the message.
    /// * `earlier` - The argument's assignment earlier in the list.
    /// * `written` - The later ArgumentAssignment's argumentName.
    ///
    /// # Errors
    ///
    /// Unsupported, naming the point, under `reject`.
    fn whole_and_part(
        &self,
        where_: &str,
        earlier: &Assignment,
        written: &str,
    ) -> Result<()> {
        if self.resolve.departs(WHOLE_PART_ISSUE).is_some()
            || !self.resolve.is(WHOLE_PART_ISSUE, "reject")
        {
            return Ok(());
        }
        crate::resolve::rejected(
            WHOLE_PART_ISSUE,
            where_,
            &format!(
                "its ArgumentAssignmentList assigns {} and {}, and no XTCE \
                 document says whether the assignment to the whole or the \
                 one to the part holds for the part (undefined 173). \
                 part-overrides takes the whole value with each part \
                 assigned replacing its piece of it; \
                 \u{1}--match-implementation {WHOLE_PART_ISSUE}:yamcs takes \
                 the whole value and leaves the parts out, as Yamcs does",
                part_or_whole(earlier),
                repr(written)
            ),
        )
    }

    /// Checks that an argument's assignments to its parts assign every
    /// element and member of it, as a meta-command that can be sent
    /// needs: where they don't, the rest would be the program's to give,
    /// which isn't yet supported. An array argument whose size is known
    /// only when the command is sent, whose elements are assigned under
    /// `--resolve-open assignment-variable-element:refuse-if-short`
    /// (undefined 175), is never assigned whole by its parts, and isn't
    /// checked.
    ///
    /// # Arguments
    ///
    /// * `a`      - The assignment, its parts gathered.
    /// * `where_` - What it is, for error messages.
    ///
    /// # Errors
    ///
    /// Invalid, if a value doesn't fit its part's type; Unsupported, if a
    /// part is left unassigned.
    fn whole_by_parts(&self, a: &Assignment, where_: &str) -> Result<()> {
        let vt = a.vtype.clone().expect("the type of an argument");
        if variable_array(&vt) {
            return Ok(());
        }
        let vx = ValueRules {
            leap: &self.leap,
            resolve: &self.resolve,
            bools: BoolForm::XsBoolean,
        };
        let leaves: Vec<(Vec<PathStep>, Lit)> = part_leaves(a, where_, vx)?
            .into_iter()
            .map(|(p, _, v)| (p, v))
            .collect();
        if compose(&vt, &leaves, 0).is_some() {
            return Ok(());
        }
        let mut all = Vec::new();
        let missing: Vec<String> = match part_steps(&vt, &[], &mut all) {
            Some(()) => all
                .iter()
                .filter(|s| !a.parts.iter().any(|p| p.steps == **s))
                .map(|s| repr(&steps_text(&a.name, s)))
                .collect(),
            None => Vec::new(),
        };
        if missing.is_empty() {
            return unsupported(format!(
                "{where_}: the ArgumentAssignments to parts of argument \
                 {} (such as {}) aren't yet supported where it holds an \
                 array whose size another value gives: assign the \
                 argument's parts in the commands that send it",
                repr(&a.name),
                repr(&a.parts[0].name)
            ));
        }
        unsupported(format!(
            "{where_}: the ArgumentAssignments to parts of argument {} \
             leave {} unassigned, and an argument assigned only in part \
             isn't yet supported: assign every element and member of \
             {}, or none of it",
            repr(&a.name),
            missing.join(", "),
            repr(&a.name)
        ))
    }

    /// Reads an ArgumentAssignment's argumentName: the name of an argument
    /// visible in a meta-command, then any steps to an element or member
    /// of it, as the schema's ExpandedNameReferenceNoPathType allows
    /// (`x`, `x[0]`, `x.m`, `x[1][2].m[0]`).
    ///
    /// # Arguments
    ///
    /// * `scope`   - The meta-command's arguments.
    /// * `written` - The argumentName, as written.
    /// * `where_`  - What it is in, for error messages.
    ///
    /// # Returns
    ///
    /// The argument's name, and the steps.
    ///
    /// # Errors
    ///
    /// Invalid, if the argumentName isn't of the form the schema allows;
    /// Unsupported, if it names no argument the meta-command has, as
    /// [`unresolved_argument`] says.
    pub(super) fn assignment_ref(
        &self,
        scope: &ArgScope<'a>,
        written: &str,
        where_: &str,
    ) -> Result<(String, Vec<Step>)> {
        let form = || {
            invalid(format!(
                "{where_}: ArgumentAssignment argumentName {} isn't a name \
                 the schema allows there (ExpandedNameReferenceNoPathType): \
                 give an argument's name, with no SpaceSystem path, followed \
                 by any [index] and .member steps to a part of it, such as \
                 x, x[0] or x.m",
                repr(written)
            ))
        };
        if written.contains(['/', ':', ' ', '\t']) {
            return form();
        }
        let Ok((name, steps)) = super::types::member_path(written) else {
            return form();
        };
        if name.is_empty() || name.contains(['.', '[', ']']) {
            return form();
        }
        if !scope.contains_key(&name) {
            let hint = if steps.is_empty() {
                String::new()
            } else {
                format!("; it is the start of argumentName {}", repr(written))
            };
            return unresolved_argument(where_, &name, &hint);
        }
        Ok((name, steps))
    }

    /// Checks the steps of an ArgumentAssignment to a part of an argument
    /// against the argument's type: each index into an array, one for
    /// each of its dimensions, inside its indexes; each member one its
    /// aggregate has; and the part one that an argumentValue can give,
    /// neither an array nor an aggregate.
    ///
    /// # Arguments
    ///
    /// * `scope`   - The meta-command's arguments.
    /// * `name`    - The argument's name.
    /// * `written` - The argumentName, as written.
    /// * `steps`   - Its steps.
    /// * `where_`  - What it is in, for error messages.
    ///
    /// # Returns
    ///
    /// The argument's type.
    ///
    /// # Errors
    ///
    /// Invalid, if a step doesn't fit the type it is applied to, or the
    /// part is an array or aggregate; Unsupported, for an index outside
    /// the array's indexes, as [`super::valid_but_unusable`] says, or an
    /// index into an array whose size or layout another value gives.
    pub(super) fn assignment_part(
        &mut self,
        scope: &ArgScope<'a>,
        name: &str,
        written: &str,
        steps: &[Step],
        where_: &str,
    ) -> Result<Arc<VType>> {
        let argument = self.arg_type(scope, name, where_)?;
        let here = format!("{where_}: ArgumentAssignment {}", repr(written));
        let mut vt = argument.clone();
        let mut done: Vec<Step> = Vec::new();
        let mut rest = steps;
        while let Some(step) = rest.first() {
            let so_far = repr(&steps_text(name, &done));
            match step {
                Step::Index(_) => {
                    let Encoding::Array(e) = &vt.enc else {
                        return invalid(format!(
                            "{here}: it indexes {so_far}, whose type {} is \
                             {}, not an array: remove the index, or name an \
                             array",
                            vt.key,
                            a_kind(&vt.kind)
                        ));
                    };
                    let n = usize::try_from(e.dims).unwrap_or(0);
                    let given = rest
                        .iter()
                        .take_while(|s| matches!(s, Step::Index(_)))
                        .count();
                    if given < n {
                        return invalid(format!(
                            "{here}: it gives {given} index{} for {so_far}, \
                             whose type {} has {n} dimension{}: give one \
                             index for each dimension, such as {}",
                            if given == 1 { "" } else { "es" },
                            vt.key,
                            if n == 1 { "" } else { "s" },
                            steps_text(
                                &steps_text(name, &done),
                                &vec![Step::Index(0); n]
                            )
                        ));
                    }
                    // An array the argument is, whose size alone is
                    // given when the command is sent (undefined 175).
                    let sent = done.is_empty() && variable_array(&vt);
                    if sent && self.resolve.is(VARIABLE_ISSUE, "reject") {
                        return crate::resolve::rejected(
                            VARIABLE_ISSUE,
                            &here,
                            &format!(
                                "it assigns an element of argument {so_far}, \
                                 an array of type {} whose size is known \
                                 only when the command is sent, and no XTCE \
                                 document says what such an assignment does \
                                 when the array sent is too short to hold \
                                 the element (undefined 175). \
                                 refuse-if-short accepts it, and refuses to \
                                 send a command whose array is too short",
                                vt.key
                            ),
                        );
                    }
                    if !sent
                        && (e.irregular || !matches!(e.count, Count::Int(_)))
                    {
                        return unsupported(format!(
                            "{here}: an ArgumentAssignment to an element of \
                             {so_far}, an array of type {} whose size or \
                             layout another value gives, isn't yet \
                             supported: assign the argument where its type \
                             is an array of a fixed size",
                            vt.key
                        ));
                    }
                    // The starts and sizes are in layout order, a
                    // column-major array's dimensions last first; the
                    // indexes are in the DimensionList's. A size another
                    // value gives bounds an index from below only.
                    let mut dims: Vec<(i64, Option<i64>)> = e
                        .starts
                        .iter()
                        .zip(&e.sizes)
                        .map(|(s, z)| (*s, *z))
                        .collect();
                    if e.column_major {
                        dims.reverse();
                    }
                    for (k, (start, size)) in dims.iter().enumerate() {
                        let Step::Index(i) = rest[k] else {
                            unreachable!("an index");
                        };
                        let end = size.map(|z| start + z);
                        if i < *start || end.is_some_and(|end| i >= end) {
                            let which = if n == 1 {
                                String::new()
                            } else {
                                format!(" in dimension {}", k + 1)
                            };
                            let range = match end {
                                Some(end) => {
                                    format!("{start} to {}", end - 1)
                                }
                                None => format!("from {start}"),
                            };
                            return super::valid_but_unusable(
                                &format!(
                                    "{here}: index {i} of {so_far} is \
                                     outside its type {}'s indexes{which}, \
                                     {range}",
                                    vt.key
                                ),
                                super::INDEX_RANGE_BASIS,
                                super::INDEX_RANGE_CANT,
                                "give an index inside them",
                            );
                        }
                    }
                    done.extend(rest[..n].iter().cloned());
                    rest = &rest[n..];
                    vt = e.elem.clone();
                }
                Step::Name(m) => {
                    let Encoding::Aggregate(e) = &vt.enc else {
                        return super::unresolved_member(
                            &here,
                            m,
                            &format!(
                                "{so_far}, whose type {} is {}, not an \
                                 aggregate",
                                vt.key,
                                a_kind(&vt.kind)
                            ),
                            &[],
                        );
                    };
                    let Some(mm) = e.members.iter().find(|x| x.name == *m)
                    else {
                        let names: Vec<&str> =
                            e.members.iter().map(|x| x.name.as_str()).collect();
                        return super::unresolved_member(
                            &here,
                            m,
                            &format!("{so_far}, of aggregate type {}", vt.key),
                            &names,
                        );
                    };
                    done.push(step.clone());
                    rest = &rest[1..];
                    vt = mm.vtype.clone();
                }
            }
        }
        if vt.kind == "array" || vt.kind == "aggregate" {
            let (first, how) = if vt.kind == "array" {
                ("[...]", "element")
            } else {
                (".member", "member")
            };
            return invalid(format!(
                "{here}: it names {}, of {} type {}, and an argumentValue \
                 can give no {} value: assign each {how} of it, as \
                 {written}{first}",
                repr(written),
                vt.kind,
                vt.key,
                vt.kind
            ));
        }
        Ok(argument)
    }

    /// Makes the criteria of a meta-command's argument assignments, once
    /// its entries are compiled: on the value its bases encode, for
    /// choosing it, and on the last value it encodes, for checking it. An
    /// assignment to an argument it doesn't encode has none, but for one
    /// that no entry places and an IncludeCondition compares
    /// (undefined 171), whose criterion fixes the value the condition
    /// compares.
    ///
    /// # Arguments
    ///
    /// * `node`     - The meta-command's node.
    /// * `assigned` - The assignments that hold for it.
    /// * `where_`   - What it is, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, if a value assigned doesn't fit its argument's type.
    fn assignment_criteria(
        &mut self,
        node: &Shared<Node>,
        assigned: Assigned,
        where_: &str,
    ) -> Result<()> {
        let base = node.get(&self.recs).base;
        let before = base.map(|b| b.scope(&self.recs)).unwrap_or_default();
        let mut after = node.scope(&self.recs);
        // The arguments the program gives that no entry places, which a
        // condition compares (undefined 171): one assigned is fixed, and
        // the condition compares the value assigned.
        after.extend(node.never_held(&self.recs));
        let mut a = Assign {
            before: before
                .iter()
                .map(|l| l.get(&self.recs).key.clone())
                .collect(),
            rc: node.get(&self.recs).criteria.clone(),
            ..Assign::default()
        };
        for asg in &assigned {
            let akey = &asg.akey;
            for (scope, gate) in [(&before, true), (&after, false)] {
                let Some(lc) = scope
                    .iter()
                    .rev()
                    .find(|l| l.get(&self.recs).key == *akey)
                    .cloned()
                else {
                    continue;
                };
                let c = assignment(
                    lc,
                    asg,
                    where_,
                    &mut self.recs,
                    ValueRules {
                        leap: &self.leap,
                        resolve: &self.resolve,
                        bools: BoolForm::XsBoolean,
                    },
                )?;
                if let Term::AllOf(t) = &c {
                    self.part_assignments.insert(t.index());
                }
                let out = if gate { &mut a.gate } else { &mut a.own };
                out.insert(akey.clone(), c);
            }
        }
        let elements = if node.get(&self.recs).abstract_ {
            Vec::new()
        } else {
            self.assigned_elements(&after, &a.own, &assigned)
        };
        node.get_mut(&mut self.recs).assigned_elements = elements;
        a.assigned = assigned;
        self.node_assign.insert(node.index(), a);
        Ok(())
    }

    /// Lists the elements of array arguments whose size is known only when
    /// the command is sent that a concrete meta-command's assignments
    /// assign, under `--resolve-open
    /// assignment-variable-element:refuse-if-short` (undefined 175), for
    /// encoding to check that the array the program gives holds each.
    ///
    /// # Arguments
    ///
    /// * `after`    - The values the meta-command encodes.
    /// * `own`      - Each assignment's criterion on the last value it
    ///                encodes, by argument key.
    /// * `assigned` - The assignments that hold for it.
    ///
    /// # Returns
    ///
    /// Each array's value and the place of an element, counted from 0, as
    /// [`crate::model::Node::assigned_elements`] holds them.
    fn assigned_elements(
        &self,
        after: &[Shared<Local>],
        own: &HashMap<String, Term>,
        assigned: &Assigned,
    ) -> Vec<(Shared<Local>, usize)> {
        let mut out: Vec<(Shared<Local>, usize)> = Vec::new();
        for asg in assigned {
            if !asg.vtype.as_deref().is_some_and(variable_array) {
                continue;
            }
            let Some(lc) = after
                .iter()
                .rev()
                .find(|l| l.get(&self.recs).key == asg.akey)
            else {
                continue;
            };
            // The comparisons the assignment's criterion makes, each with
            // the element's place first in its path.
            let Some(t) = own.get(&asg.akey) else {
                continue;
            };
            for c in t.all_criteria(&self.recs) {
                let c = c.get(&self.recs);
                if let Some(PathStep::Index(ix)) = c.path.first() {
                    let at = usize::try_from(ix.i).unwrap_or(0);
                    if !out.contains(&(*lc, at)) {
                        out.push((*lc, at));
                    }
                }
            }
        }
        out.sort_by_key(|(l, at)| (l.index(), *at));
        out
    }

    /// Says whether an assignment holds alike for a meta-command and every
    /// command derived from it.
    ///
    /// # Arguments
    ///
    /// * `node` - The meta-command's node.
    /// * `akey` - The argument's key.
    ///
    /// # Returns
    ///
    /// Whether it does.
    fn shared_assignment(&self, node: &Shared<Node>, akey: &str) -> bool {
        let value = |n: &Shared<Node>| {
            self.node_assign.get(&n.index()).and_then(|a| {
                a.assigned.iter().find(|a| a.akey == akey).cloned()
            })
        };
        let Some(mine) = value(node) else {
            return false;
        };
        node.descendants(&self.recs)
            .iter()
            .all(|d| value(d).is_some_and(|v| v.same(&mine)))
    }

    /// Places a meta-command's argument assignments among its criteria.
    ///
    /// An assignment is checked by the first meta-command of the chain
    /// whose bases encode the argument and for which it holds alike in
    /// every command derived from it: among its criteria, which choose
    /// it. An assignment that no meta-command of the chain can check so,
    /// because a derived command replaces it or the argument is encoded
    /// later, is among the own_criteria of a concrete one that encodes it,
    /// which check it once no derived command matches.
    ///
    /// # Arguments
    ///
    /// * `node` - The meta-command's node.
    pub(crate) fn place_assignments(&mut self, node: &Shared<Node>) {
        let Some(a) = self.node_assign.get(&node.index()) else {
            return;
        };
        let chain = node.chain(&self.recs);
        let abstract_ = node.get(&self.recs).abstract_;
        let mut gate = Vec::new();
        let mut own = Vec::new();
        for akey in a.assigned.iter().map(|a| &a.akey) {
            let top = chain.iter().find(|m| {
                self.node_assign
                    .get(&m.index())
                    .is_some_and(|ma| ma.before.contains(akey))
                    && self.shared_assignment(m, akey)
            });
            match top {
                Some(t) if t.same(node) => gate.push(a.gate[akey].clone()),
                None if !abstract_ => {
                    if let Some(c) = a.own.get(akey) {
                        own.push(c.clone());
                    }
                }
                _ => {}
            }
        }
        gate.extend(a.rc.iter().cloned());
        let n = node.get_mut(&mut self.recs);
        n.criteria = gate;
        n.own_criteria = own;
    }

    /// Makes ahead, under `--resolve-open
    /// forward-argument-condition:given-value`, the Local of each argument
    /// entry that an IncludeCondition before it may compare (contradictory
    /// 79): the first entry of each argument
    /// that holds it whole and once, neither repeated nor part of an
    /// array, and comes after an entry with an IncludeCondition. Its
    /// entry then encodes that Local, so that the condition compares the
    /// value the program gives it. None under the other readings.
    ///
    /// # Arguments
    ///
    /// * `entries` - The entries of the entry list.
    /// * `scope`   - The arguments visible, as `arg_scope` gives them.
    /// * `where_`  - What the command is, for error messages.
    ///
    /// # Returns
    ///
    /// The Locals, by the places of their entries in `entries`.
    ///
    /// # Errors
    ///
    /// Invalid, if an entry names no argument the command has.
    fn args_ahead(
        &mut self,
        entries: &[Entry<'a>],
        scope: &ArgScope<'a>,
        where_: &str,
    ) -> Result<HashMap<usize, Shared<Local>>> {
        let mut out = HashMap::new();
        if !self.resolve.is("forward-argument-condition", "given-value") {
            return Ok(out);
        }
        let Some(first) = entries.iter().position(|en| en.cond.is_some())
        else {
            return Ok(out);
        };
        let mut seen = HashSet::new();
        for (i, en) in entries.iter().enumerate().skip(first + 1) {
            let Kind::Arg { name, rp, dl, .. } = en.kind else {
                continue;
            };
            if !seen.insert(name) || rp.is_some() || dl.is_some() {
                continue;
            }
            out.insert(i, self.arg_local(scope, name, where_)?);
        }
        Ok(out)
    }

    /// Finds, under `--resolve-open
    /// forward-argument-condition:given-value`, the value a base
    /// meta-command's IncludeCondition compares of an argument that no
    /// entry of the base places (undefined 171 for the
    /// base alone), for the first entry of the derived meta-command
    /// being compiled that holds the argument whole and once to hold:
    /// judged by the derived one's packet, the argument comes after the
    /// condition (contradictory 79), and the condition compares the value
    /// the program gives it.
    ///
    /// # Arguments
    ///
    /// * `name`   - The argument, as the entry names it.
    /// * `key`    - Gives the key of an argument from its name.
    /// * `values` - The values encoded before the entry.
    ///
    /// # Returns
    ///
    /// The value, or `None` where there is no such argument, another
    /// reading holds, or an entry before this one holds it already.
    fn inherited_given(
        &self,
        name: &str,
        key: &dyn Fn(&str) -> Result<String>,
        values: &[Shared<Local>],
    ) -> Option<Shared<Local>> {
        if !self.resolve.is("forward-argument-condition", "given-value") {
            return None;
        }
        let k = key(name).ok()?;
        let u = self.unplaced.iter().find(|u| u.inherited && u.key == k)?;
        let held = values.iter().any(|l| l.same(&u.local));
        (!held).then_some(u.local)
    }

    /// Notes, before a command entry's IncludeCondition is compiled, each
    /// argument it compares that no entry before it, and none after it in
    /// its entry list, places (undefined 171), with the Local the
    /// condition then compares: the one noted for it before, a base
    /// meta-command's among them, or a new one. Whether another entry of
    /// the command places it is settled once the command is compiled
    /// ([`Compiler::settle_unplaced`]).
    ///
    /// # Arguments
    ///
    /// * `c`      - The condition.
    /// * `kind`   - The entry's element, such as `ArgumentRefEntry`.
    /// * `scope`  - The arguments visible, as `arg_scope` gives them.
    /// * `values` - The values encoded before the entry.
    /// * `where_` - What the command is, for error messages.
    /// * `entry`  - The entry, as messages name it.
    ///
    /// # Returns
    ///
    /// Whether the condition is to be left out, the entry always there:
    /// under `--match-implementation condition-unplaced-argument:yamcs`,
    /// for an ArgumentRefEntry or a FixedValueEntry whose condition
    /// compares such an argument, as Yamcs never reads their conditions.
    ///
    /// # Errors
    ///
    /// Invalid, if an argument has a type that can't be compiled.
    fn note_unplaced(
        &mut self,
        c: CritRef<'a>,
        kind: &str,
        scope: &ArgScope<'a>,
        values: &[Shared<Local>],
        where_: &str,
        entry: &str,
    ) -> Result<bool> {
        let mut met = false;
        for name in compared_args(&c) {
            // One that names no argument is refused as the condition is
            // compiled.
            let Ok(key) = arg_key_of(scope, name, where_) else {
                continue;
            };
            let placed = values.iter().any(|l| l.get(&self.recs).key == key);
            if placed || self.later_args.contains_key(&key) {
                continue;
            }
            let local = match self.unplaced.iter().find(|u| u.key == key) {
                Some(u) => u.local,
                None => self.arg_local(scope, name, where_)?,
            };
            self.later_args.insert(key.clone(), Some(local));
            self.unplaced.push(Unplaced {
                key,
                name: name.to_string(),
                local,
                where_: where_.to_string(),
                entry: entry.to_string(),
                skips: matches!(kind, "ArgumentRefEntry" | "FixedValueEntry"),
                inherited: false,
            });
            met = true;
        }
        let yamcs = self.resolve.departs(UNPLACED_ISSUE).is_some();
        Ok(met
            && yamcs
            && matches!(kind, "ArgumentRefEntry" | "FixedValueEntry"))
    }

    /// Settles, once a meta-command is compiled, each argument its
    /// entries' IncludeConditions compare that no entry before the
    /// condition placed (undefined 171). One that another entry of the
    /// command places is refused as before, as not decoded before the
    /// condition. One that no entry places is given by the program, a
    /// field of the command though not in its packet, or fixed, where an
    /// ArgumentAssignment assigns it, the condition comparing the value
    /// assigned; one whose condition `--match-implementation
    /// condition-unplaced-argument:yamcs` left out needs nothing more but
    /// a warning. One a base meta-command's condition compares that
    /// this one places after it is contradictory 79's, judged by this
    /// one's packet (see [`Compiler::derived_places`]).
    ///
    /// # Arguments
    ///
    /// * `node`   - The meta-command's node, its items made.
    /// * `where_` - What it is, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, naming the point.
    fn settle_unplaced(
        &mut self,
        node: &Shared<Node>,
        where_: &str,
    ) -> Result<()> {
        let list = std::mem::take(&mut self.unplaced);
        let mut placed = std::mem::take(&mut self.args_placed);
        for l in node.scope(&self.recs) {
            placed.insert(l.get(&self.recs).key.clone());
        }
        if let Some(b) = node.get(&self.recs).base {
            if let Some(p) = self.placed_by_node.get(&b.index()) {
                placed.extend(p.iter().cloned());
            }
        }
        self.placed_by_node.insert(node.index(), placed.clone());
        let mut given: Vec<Shared<Local>> = Vec::new();
        let scope = node.scope(&self.recs);
        for u in &list {
            let name = repr(&u.name);
            if u.inherited {
                // Placed by an entry of its own, or of a base derived from
                // the one whose condition compares it, after the condition:
                // contradictory 79's, which given-value reads where that
                // entry holds the value the condition compares.
                let held = scope.iter().any(|l| l.same(&u.local));
                if placed.contains(&u.key) && !held {
                    return self.derived_places(where_, &name);
                }
                // An assigned one is fixed, the condition comparing the
                // value assigned, as with any assigned argument.
                continue;
            }
            if placed.contains(&u.key) {
                // Placed after the condition, by an entry of another
                // entry list, as before this point.
                return unsupported(format!(
                    "{}: criterion on {}, which is not decoded before it",
                    u.where_, u.key
                ));
            }
            let what = format!(
                "{}: {}: its IncludeCondition compares argument {name}, \
                 which no entry of the command places",
                u.where_, u.entry
            );
            if self.resolve.departs(UNPLACED_ISSUE).is_some() && u.skips {
                self.warn(format!(
                    "{what} (undefined 171); under \
                         \u{2}--match-implementation {UNPLACED_ISSUE}:yamcs \
                         the condition is left out and the entry is always \
                         there, as Yamcs never reads the IncludeCondition of \
                         an ArgumentRefEntry or a FixedValueEntry"
                ));
                continue;
            }
            // The condition compares the value the program gives the
            // argument when it builds the command, as XTCE resolves an
            // ArgumentInstanceRef within the meta-command (undefined 171).
            // One assigned is fixed, as any assigned argument is, and the
            // condition compares the value assigned; it is still given,
            // for decoding to fail on.
            if !given.iter().any(|l| l.same(&u.local)) {
                given.push(u.local);
            }
        }
        node.get_mut(&mut self.recs).given = given;
        Ok(())
    }

    /// Refuses a derived meta-command that places, after the condition, an
    /// argument a base meta-command's IncludeCondition compares and no
    /// entry of the base places (undefined 171 for the base alone):
    /// judged by its own packet, the argument's entry comes after the
    /// condition, as contradictory 79 says, which `--resolve-open
    /// forward-argument-condition:reject` refuses, offering
    /// `given-value`; and
    /// which every reading refuses where its entry doesn't hold the
    /// argument whole and once, or a container it includes holds it.
    ///
    /// # Arguments
    ///
    /// * `where_` - What the derived meta-command is, for the message.
    /// * `name`   - The argument, quoted.
    ///
    /// # Returns
    ///
    /// Never.
    ///
    /// # Errors
    ///
    /// Always Unsupported.
    fn derived_places<T>(&self, where_: &str, name: &str) -> Result<T> {
        if self.resolve.is("forward-argument-condition", "given-value") {
            return unsupported(format!(
                "{where_}: it places argument {name}, which an \
                 IncludeCondition of a base meta-command compares and no \
                 entry before the condition places, in an entry that is \
                 repeated, holds only part of an array or is in a container \
                 it includes; \u{2}--resolve-open \
                 forward-argument-condition:given-value compares the value \
                 the program gives such an argument only where the derived \
                 meta-command's own entry holds it whole and once \
                 (contradictory 79): give {name} such an entry"
            ));
        }
        crate::resolve::rejected_offering(
            "forward-argument-condition",
            where_,
            &format!(
                "it places argument {name}, which an IncludeCondition of a \
                 base meta-command compares, after the condition; the Green \
                 Book (5.8.4) says a condition \"cannot refer 'forward'\", \
                 though its own example there does (contradictory 79). A \
                 program building the command gives {name} a value, but a \
                 command being decoded doesn't hold it yet where the \
                 condition is read, so given-value tests the value given \
                 when the command is built, and refuses to decode such a \
                 command"
            ),
            &["given-value"],
        )
    }

    /// Compiles a CommandContainer's entries, or those of a container it
    /// includes, into items.
    ///
    /// # Arguments
    ///
    /// * `entries` - The container's entries.
    /// * `be`      - The container's BinaryEncoding.
    /// * `scope`   - The arguments visible, as `arg_scope` gives them.
    /// * `path`    - The key of the SpaceSystem the container is in.
    /// * `where_`  - What the command is, for error messages.
    /// * `values`  - The values encoded so far (base meta-commands first);
    ///               grows as entries are added.
    /// * `start`   - The id of the Mark at the container's start.
    /// * `end`     - The id of the Mark its end is measured from: `start`,
    ///               or, where its SizeInBits counts its own entries only
    ///               (the user's decision Q-dp-4, 2026-12-31), the one at
    ///               their start.
    /// * `stack`   - The keys of the containers being included (a
    ///               meta-command's after `meta-command`), to find ones
    ///               that include themselves.
    ///
    /// # Returns
    ///
    /// The items.
    ///
    /// # Errors
    ///
    /// Unsupported, if an entry uses something not supported; Cycle, if a
    /// container includes itself.
    #[allow(clippy::too_many_arguments)] // a command's parts and context
    fn tc_items(
        &mut self,
        entries: &[Entry<'a>],
        be: Bin<'a>,
        scope: &ArgScope<'a>,
        path: &Key,
        where_: &str,
        values: &mut Vec<Shared<Local>>,
        start: i64,
        end: i64,
        stack: &[Key],
    ) -> Result<Vec<Item>> {
        let ak = |n: &str| arg_key_of(scope, n, where_);
        let arg_key: ArgKey<'_> = Some(&ak);
        let mut items: Vec<Item> = Vec::new();
        let mut segs = Segs::default();
        let cs: Vec<(SegRef<'a>, SegCond)> = entries
            .iter()
            .filter_map(|en| match en.kind {
                Kind::Seg(
                    e @ (SegRef::Container(_) | SegRef::AContainer(_)),
                ) => Some((e, en.cond.map(|c| c.xml_text()))),
                _ => None,
            })
            .collect();
        if !cs.is_empty() {
            self.plan_container_segments(
                &cs,
                path,
                values,
                where_,
                &mut segs,
                &mut |c, e, inner| {
                    let (r, at) = match e {
                        SegRef::Container(e) => (&e.container_ref, e.at),
                        SegRef::AContainer(e) => (&e.container_ref, e.at),
                        _ => unreachable!("a container segment"),
                    };
                    let k = c.tc_key(r, path)?;
                    if stack.contains(&k) {
                        return Err(c.cycle(
                            path,
                            at,
                            &format!(
                                "{where_}: container includes itself, a loop"
                            ),
                        ));
                    }
                    c.tc_include(&k, scope, where_, inner, stack, false)
                },
            )?;
        }
        // How many times each meta-command's container is included so far.
        let mut included: HashMap<String, i64> = HashMap::new();
        let pending = self.tail_fills.len();
        let mut ahead = self.args_ahead(entries, scope, where_)?;
        if stack.is_empty() {
            // An argument a base's condition compares (contradictory 79,
            // where a derived meta-command places it).
            for (j, l) in &mut ahead {
                if let Kind::Arg { name, .. } = entries[*j].kind {
                    if let Some(b) = self.inherited_given(name, &ak, values) {
                        *l = b;
                    }
                }
            }
        }
        for (i, en) in entries.iter().enumerate() {
            let entry_fills = self.tail_fills.len();
            let cond = match en.cond {
                Some(c) => {
                    // An argument whose entry comes later (contradictory
                    // 79), which given-value reads.
                    self.later_args = later_args(entries, i, &ahead, &ak);
                    let text = entry_text(i + 1, en.name, None);
                    // One no entry before it places (undefined 171).
                    let skip = self.note_unplaced(
                        c, en.name, scope, values, where_, &text,
                    );
                    let got = match skip {
                        Ok(true) => Ok(None),
                        Ok(false) => {
                            // One on a parameter the command doesn't carry
                            // before it is refused as not yet supported
                            // (undefined 168).
                            let outer = self.condition.replace(CondOf::Named {
                                what: format!("{text}: its IncludeCondition"),
                                ctx: NoValueCtx::Decode,
                            });
                            let got =
                                self.match_(c, path, values, where_, arg_key);
                            self.condition = outer;
                            got.map(Some)
                        }
                        Err(e) => Err(e),
                    };
                    self.later_args.clear();
                    got?
                }
                None => None,
            };
            // A condition on a value decoding hasn't read where it is: an
            // argument whose entry comes later (contradictory 79), or one
            // no entry places (undefined 171).
            let forward = cond.as_ref().is_some_and(|c| {
                c.iter().flat_map(|t| t.locals(&self.recs)).any(|l| {
                    ahead.values().any(|a| a.same(&l))
                        || self.unplaced.iter().any(|u| u.local.same(&l))
                })
            });
            let loc = self
                .location(en.loc, start, end, path, values, where_, arg_key)?;
            let mut out = loc;
            let at_end = matches!(out.last(), Some(Item::EndSeek(_)));
            if at_end && matches!(en.kind, Kind::Container { .. }) {
                if let Kind::Container { name, rp } = en.kind {
                    if self.mc_owner(name, path).is_some() && rp.is_none() {
                        return unsupported(format!(
                            "{where_}: a {} located from the container's end",
                            en.name
                        ));
                    }
                }
            }
            let before = values.clone();
            // The checks of a container it includes are made where that
            // ends, when it is there.
            let outer = self.tc_conditional;
            self.tc_conditional = outer || cond.is_some();
            match en.kind {
                Kind::Seg(seg) => {
                    let es = match out.last() {
                        Some(Item::EndSeek(es)) => Some(es.clone()),
                        _ => None,
                    };
                    let before = values.clone();
                    let got = self.segment(
                        seg,
                        path,
                        where_,
                        &mut segs,
                        cond.as_deref(),
                        values,
                        arg_key,
                    )?;
                    let mut after = Vec::new();
                    if let Some(es) = es {
                        let bits =
                            self.segment_bits(seg, path, where_, &segs, &got)?;
                        let (s, a) = self.end_seek(
                            &es,
                            be,
                            super::containers::segment_sized(&got, bits),
                            where_,
                            Some(&before),
                            path,
                            arg_key,
                        )?;
                        super::containers::put_place(&mut out, s);
                        after = a;
                    }
                    out.extend(got);
                    out.extend(after);
                }
                Kind::Indirect(ind) => {
                    let got =
                        self.indirect(ind, path, values, where_, arg_key)?;
                    self.end_indirect(
                        &mut out, got, be, where_, &before, path, arg_key,
                    )?;
                }
                Kind::Container { name, rp } => {
                    if let Some(owner) = self.mc_owner(name, path) {
                        let cname = self.mc_container_name(&owner);
                        if rp.is_none() {
                            let first = values.len();
                            let got = self.mc_include(
                                &owner, where_, values, stack, true,
                            )?;
                            // Each value it copies here is in this copy.
                            let k = included.entry(cname.clone()).or_insert(0);
                            for v in &values[first..] {
                                v.get_mut(&mut self.recs)
                                    .copy
                                    .insert(0, (cname.clone(), *k));
                            }
                            *k += 1;
                            out.extend(got);
                        } else {
                            let vt =
                                self.mc_container_type(&owner, where_, stack)?;
                            let local = self.local(&cname, &qname(&owner), vt);
                            let got = vec![self.repeated(
                                local, rp, path, where_, values, arg_key,
                            )?];
                            self.end_place(
                                &mut out,
                                got,
                                |c, got| {
                                    included_sized(got, name, where_, &c.recs)
                                },
                                be,
                                where_,
                                &before,
                                path,
                                arg_key,
                            )?;
                        }
                    } else {
                        let ckey = self.tc_key(name, path)?;
                        let got = if rp.is_none() {
                            self.tc_include(
                                &ckey, scope, where_, values, stack, false,
                            )?
                        } else {
                            vec![self.repeated_container(
                                &ckey, true, rp, path, where_, stack, values,
                                arg_key,
                            )?]
                        };
                        self.end_place(
                            &mut out,
                            got,
                            |c, got| included_sized(got, name, where_, &c.recs),
                            be,
                            where_,
                            &before,
                            path,
                            arg_key,
                        )?;
                    }
                }
                Kind::Param { name, rp, dl, last }
                | Kind::Arg { name, rp, dl, last } => {
                    if last {
                        return crate::resolve::rejected(
                            LAST_ISSUE,
                            where_,
                            &format!(
                                "{} {} has lastEntryForThisArrayInstance \
                                 \"true\", which the schema gives no meaning \
                                 (undefined 68); leave it out, as its \
                                 default, false, is read",
                                en.name, name
                            ),
                        );
                    }
                    if matches!(en.kind, Kind::Arg { .. }) {
                        // Placed, for settling the arguments conditions
                        // compare (undefined 171).
                        if let Ok(k) = ak(name) {
                            self.args_placed.insert(k);
                        }
                    }
                    let whole =
                        stack.is_empty() && rp.is_none() && dl.is_none();
                    let base_cond = match en.kind {
                        Kind::Arg { .. } if whole => {
                            self.inherited_given(name, &ak, values)
                        }
                        _ => None,
                    };
                    let local = if let Some(l) = ahead.remove(&i) {
                        // Made ahead, for a condition before it.
                        l
                    } else if let Some(l) = base_cond {
                        // The one a base's condition compares, which this
                        // entry holds (contradictory 79).
                        l
                    } else if matches!(en.kind, Kind::Arg { .. }) {
                        self.arg_local(scope, name, where_)?
                    } else {
                        self.param_local(name, path)?
                    };
                    let (full, initial) = {
                        let l = local.get(&self.recs);
                        (l.vt().clone(), l.initial.clone())
                    };
                    let local =
                        self.subset(local, dl.map(Dims::bounds), path, where_)?;
                    // The program gives an argument whole, even where the
                    // packet holds part of it.
                    if matches!(en.kind, Kind::Arg { .. }) && rp.is_none() {
                        self.whole_argument(local, &full, initial);
                    }
                    let local = self.repeat(local, rp, path, where_)?;
                    let local = self.bind(local, values, where_, arg_key)?;
                    let mut after = Vec::new();
                    if let Some(Item::EndSeek(es)) = out.last() {
                        let es = es.clone();
                        let (s, a) = self.end_seek(
                            &es,
                            be,
                            EndSized::Value(local),
                            where_,
                            Some(values),
                            path,
                            arg_key,
                        )?;
                        super::containers::put_place(&mut out, s);
                        after = a;
                    }
                    out.push(Item::Value(Value {
                        local,
                        assembled: 0,
                    }));
                    out.extend(after);
                    values.push(local);
                }
                Kind::Fixed(e) => {
                    let got =
                        self.fixed_entry(e, path, where_, values, arg_key)?;
                    self.end_place(
                        &mut out,
                        got,
                        |c, got| Ok(fixed_sized(got, &c.recs)),
                        be,
                        where_,
                        &before,
                        path,
                        arg_key,
                    )?;
                }
            }
            // A parameter whose dataSource isn't telemetered (undefined
            // 170), once the entry is otherwise read.
            let placed = match en.kind {
                Kind::Param { name, .. } => Some(name),
                Kind::Seg(seg) => seg.parameter_ref(),
                _ => None,
            };
            if let Some(pref) = placed {
                let entry = entry_text(i + 1, en.name, Some(pref));
                self.placed_source(pref, path, where_, &entry)?;
                self.placed_constant(pref, path, where_, &entry, &out)?;
            }
            self.tc_conditional = outer;
            let rules = self.next_rules();
            Self::next_seek(
                &mut items,
                &mut out,
                where_,
                rules,
                cond.as_deref(),
                &self.recs,
            )?;
            match cond {
                None => items.extend(out),
                Some(cond) => {
                    for it in walk(&out, true, &self.recs) {
                        if let Item::Value(v) = it {
                            v.local.get_mut(&mut self.recs).optional = true;
                        }
                    }
                    // An entry there only under its condition ends the
                    // packet only when it is there.
                    out.extend(
                        self.tail_fills.drain(entry_fills..).map(Item::Fill),
                    );
                    items.push(Item::Cond(Cond {
                        criteria: cond,
                        items: out,
                        group: 0,
                        choice: Choice::Exclusive,
                        alt: Alt::Entry,
                        forward,
                    }));
                }
            }
        }
        items.extend(self.tail_fills.drain(pending..).map(Item::Fill));
        Self::no_next(&items, where_, &self.recs)?;
        self.raw_segments(&mut items, segs, values)?;
        Ok(items)
    }

    /// Compiles a container that a command includes or extends: its
    /// bases' entries, then its own, each base's RestrictionCriteria
    /// checked after its entries, and padding up to its size; then, for one
    /// it includes, its ErrorDetectCorrect checks, as for telemetry.
    ///
    /// # Arguments
    ///
    /// * `ckey`   - The container's key in `tc_containers`.
    /// * `scope`  - The arguments visible, as `arg_scope` gives them.
    /// * `where_` - What the command is, for error messages.
    /// * `values` - The values encoded so far; grows as entries are added.
    /// * `stack`  - The keys of the containers being included, to find ones
    ///              that include themselves.
    /// * `base`   - Whether a CommandContainer extends it, rather than
    ///              including it.
    ///
    /// # Returns
    ///
    /// The items, starting with a Mark and in a Transform if the container
    /// has transform algorithms.
    ///
    /// # Errors
    ///
    /// Unsupported, if a base of a command has ErrorDetectCorrect or
    /// transform algorithms (undefined 81); Cycle, if a container includes
    /// itself.
    #[allow(clippy::too_many_arguments)] // a command's parts and context
    fn tc_include(
        &mut self,
        ckey: &Key,
        scope: &ArgScope<'a>,
        where_: &str,
        values: &mut Vec<Shared<Local>>,
        stack: &[Key],
        base: bool,
    ) -> Result<Vec<Item>> {
        let m = self.next_id();
        let ak = |n: &str| arg_key_of(scope, n, where_);
        // The values its size may come from, read before it.
        let before = values.len();
        let chain = self.include_chain(ckey, stack, where_, true)?;
        let mut inner: Vec<Item> = Vec::new();
        let (cpath, inc) = self.tc_containers.get(ckey).unwrap().clone();
        let be = inc.binary_encoding.as_ref();
        let what = format!("{where_}: container {}", qname(ckey));
        let inherits =
            inherits_entries(&chain) || holds_entries(&inner, &self.recs);
        // Under derived-transform-span:own-entries its transform covers its
        // own entries only, as one a command extends always does
        // (undefined 160).
        let own = self.own_transform(be, inherits, false, !base, &what)?;
        // The size that sizes it, and what that counts (the user's
        // decisions Q-dp-4, 2026-12-31, and Q-dp-6, 2027-01-01).
        // Under whole-packet, one a command includes or extends has no
        // inherited size: it isn't a packet, and tcs-xtce 0 gave it none
        // (Q-dp-25).
        let sz = self.sizing(ckey, true, &what, false)?;
        let mut own_mark = None;
        for (i, (kpath, c, key)) in chain.iter().enumerate() {
            let kbe = c.binary_encoding.as_ref();
            self.check_locations(
                kbe,
                &format!("{where_}: container {}", qname(key)),
            )?;
            let is_base = base || i + 1 < chain.len();
            if is_base && !edc_items(kbe).is_empty() {
                return base_check_transform(
                    where_,
                    &qname(key),
                    "ErrorDetectCorrect",
                );
            }
            if i + 1 < chain.len() && has_transform(kbe) {
                return base_check_transform(
                    where_,
                    &qname(key),
                    "transform algorithms",
                );
            }
            let mut st = stack.to_vec();
            st.push(key.clone());
            let entries = tm_entries(c);
            let last = i + 1 == chain.len();
            if own && last {
                inner.extend(self.own_entries_transformed(
                    &entries, kbe, scope, kpath, where_, values, &st, key,
                )?);
            } else {
                // A size of its own counts its own entries only (the
                // user's decision Q-dp-4, 2026-12-31), as does an
                // inherited one under inherited-size:inherit-literally:
                // from a Mark at their start.
                let mark = i > 0 && (be_sizes(kbe) || (last && sz.own));
                let end = if mark {
                    let id = self.next_id();
                    inner.push(Item::Mark(Mark { id }));
                    if last {
                        own_mark = Some(id);
                    }
                    id
                } else {
                    m
                };
                inner.extend(self.tc_items(
                    &entries, kbe, scope, kpath, where_, values, m, end, &st,
                )?);
            }
            let rc = c
                .base_container
                .as_ref()
                .and_then(|b| b.restriction_criteria.as_ref());
            // A container of telemetry's, which a command may include,
            // isn't in CommandMetaData.
            let in_commands = self.containers.get(key).is_none();
            inner.extend(self.asserted_criteria(
                rc,
                kpath,
                values,
                where_,
                &ak,
                key,
                in_commands,
            )?);
        }
        // One a CommandContainer extends isn't the packet: its size pads
        // its part of the command only as base-size-pads says (the user's
        // decision Q-dp-27, 2027-01-02).
        let name = qname(ckey);
        let extended = base.then_some(name.as_str());
        if be.is_none() {
            // A size it inherits, under inherited-size:inherit-literally
            // or whole-packet (ambiguous 9).
            let at = Measure::from(m, own_mark);
            let pad = self.base_pad(extended, where_, |c| {
                c.tc_size_pad(sz.be, &inner, at, where_, values, &sz.path)
            })?;
            inner.extend(pad);
        }
        let mut out = self.pad_and_wrap(
            if own { None } else { be },
            inner,
            m,
            own_mark,
            where_,
            values,
            &cpath,
            ckey,
            before,
            &ak,
            extended,
        )?;
        if !base {
            out.extend(
                self.command_checks(be, &cpath, ckey, m, values, where_)?,
            );
        }
        Ok(out)
    }

    /// Asserts a container's RestrictionCriteria, in a command: what they
    /// fix, the command fixes.
    ///
    /// # Arguments
    ///
    /// * `rc`          - The criteria, if it has any.
    /// * `path`        - The key of the SpaceSystem the container is in.
    /// * `values`      - The values encoded so far.
    /// * `where_`      - What the command is, for error messages.
    /// * `ak`          - Finds an argument a criterion names.
    /// * `key`         - The container's key, or its meta-command's.
    /// * `in_commands` - Whether the container is in CommandMetaData, a
    ///                   meta-command's or a CommandContainerSet's, not
    ///                   telemetry's (incomplete 7).
    ///
    /// # Returns
    ///
    /// The items asserting them; nothing for no criteria.
    ///
    /// # Errors
    ///
    /// As [`Compiler::match_`].
    #[allow(clippy::too_many_arguments)] // the criteria and their context
    fn asserted_criteria(
        &mut self,
        rc: Option<&x::RestrictionCriteriaType>,
        path: &Key,
        values: &[Shared<Local>],
        where_: &str,
        ak: &dyn Fn(&str) -> Result<String>,
        key: &Key,
        in_commands: bool,
    ) -> Result<Vec<Item>> {
        let Some(rc) = rc else {
            return Ok(Vec::new());
        };
        let terms = self.match_(
            CritRef::restriction(rc),
            path,
            values,
            where_,
            Some(ak),
        )?;
        self.command_criteria(&terms, &qname(key), where_)?;
        Ok(asserted(terms, qname(key), in_commands, &self.recs))
    }

    /// Rejects, as `--resolve-open command-criteria:reject` asks, a
    /// RestrictionCriteria in commanding with a criterion that fixes no
    /// value, which the readings of undefined 38 send differently: the
    /// value the application gives, checked against it, or one the system
    /// works out to make it true. A criterion on a checksum field is left
    /// to `check-criteria`.
    ///
    /// # Arguments
    ///
    /// * `terms`     - The criteria, ANDed.
    /// * `container` - The container they restrict, for the message.
    /// * `where_`    - What the command is, for the message.
    ///
    /// # Errors
    ///
    /// Unsupported, if it is rejected.
    pub(super) fn command_criteria(
        &self,
        terms: &[Term],
        container: &str,
        where_: &str,
    ) -> Result<()> {
        if !self.resolve.is("command-criteria", "reject") {
            return Ok(());
        }
        let Some(t) = terms.iter().find(|t| !settled(t, &self.recs)) else {
            return Ok(());
        };
        crate::resolve::rejected(
            "command-criteria",
            where_,
            &format!(
                "the RestrictionCriteria of container {container} has {}, \
                 which fixes no value as an == comparison with a constant \
                 does, and XTCE doesn't say what is sent for it: the value \
                 the application gives, checked against it, or one worked \
                 out to make it true (undefined 38)",
                repr(&t.text(&self.recs))
            ),
        )
    }

    /// Puts a Mark at the start of a command container's own entries,
    /// where its SizeInBits counts those only, not those it extends (the
    /// user's decision Q-dp-4, 2026-12-31, on 660.1-G-2, 9.3.2.5, p. 9-7),
    /// as its own does and an inherited one does under
    /// `--resolve-open inherited-size:inherit-literally`.
    ///
    /// # Arguments
    ///
    /// * `counts_own` - Whether it extends entries and its size counts its
    ///                  own entries only.
    /// * `inner`      - Its items so far, those it extends; the Mark is
    ///                  put after them.
    ///
    /// # Returns
    ///
    /// The Mark's id, or `None` where there is none.
    fn own_tc_mark(
        &mut self,
        counts_own: bool,
        inner: &mut Vec<Item>,
    ) -> Option<i64> {
        if !counts_own {
            return None;
        }
        let id = self.next_id();
        inner.push(Item::Mark(Mark { id }));
        Some(id)
    }

    /// Finishes a container a command includes or extends: a Mark at its
    /// start, its items, padding up to its size, and all of it in a
    /// Transform if it has transform algorithms.
    ///
    /// # Arguments
    ///
    /// * `be`       - The container's BinaryEncoding.
    /// * `inner`    - Its items.
    /// * `m`        - The id of the Mark at its start.
    /// * `own`      - The id of the Mark at the start of its own entries,
    ///                among `inner`, where its size counts those only (the
    ///                user's decision Q-dp-4, 2026-12-31).
    /// * `where_`   - What the command is, for error messages.
    /// * `values`   - The values encoded by its end.
    /// * `path`     - The key of the SpaceSystem it is in.
    /// * `key`      - The container's key, or its meta-command's.
    /// * `start`    - How many of `values` were encoded before it.
    /// * `ak`       - Finds an argument its transform names.
    /// * `extended` - Its name, where a CommandContainer extends it,
    ///                whose padding is then as [`Compiler::base_pad`]
    ///                gives it; `None` for one included.
    ///
    /// # Returns
    ///
    /// The items.
    ///
    /// # Errors
    ///
    /// As [`Compiler::tc_size_pad`], [`Compiler::base_pad`] and
    /// [`Compiler::wrap_transform`].
    #[allow(clippy::too_many_arguments)] // a command's parts and context
    fn pad_and_wrap(
        &mut self,
        be: Bin<'a>,
        inner: Vec<Item>,
        m: i64,
        own: Option<i64>,
        where_: &str,
        values: &[Shared<Local>],
        path: &Key,
        key: &Key,
        start: usize,
        ak: &dyn Fn(&str) -> Result<String>,
        extended: Option<&str>,
    ) -> Result<Vec<Item>> {
        let at = Measure::from(m, own);
        let pad = self.base_pad(extended, where_, |c| {
            c.tc_size_pad(be, &inner, at, where_, values, path)
        })?;
        let mut items = vec![Item::Mark(Mark { id: m })];
        items.extend(inner);
        items.extend(pad);
        let before = Some((&values[..start], Some(ak)));
        self.wrap_transform(
            be,
            items,
            m,
            where_,
            path,
            &qname(key),
            before,
            &values[..start],
        )
    }

    /// Compiles a container's own entries in a command, in a Transform of
    /// their own, as `--resolve-open derived-transform-span:own-entries`
    /// reads the transform algorithms of a container that inherits
    /// entries (undefined 160): a Mark at their start, the entries, and
    /// the container's checks, all in the Transform.
    ///
    /// # Arguments
    ///
    /// * `entries` - The container's own entries.
    /// * `be`      - The container's BinaryEncoding.
    /// * `scope`   - The arguments visible, as `arg_scope` gives them.
    /// * `path`    - The key of the SpaceSystem the container is in.
    /// * `where_`  - What the command is, for error messages.
    /// * `values`  - The values encoded so far; grows as entries are added.
    /// * `stack`   - The keys of the containers being included.
    /// * `key`     - The container's key, or its meta-command's.
    ///
    /// # Returns
    ///
    /// The items: one Transform.
    ///
    /// # Errors
    ///
    /// As [`Compiler::tc_items`] and [`Compiler::wrap_transform`].
    #[allow(clippy::too_many_arguments)] // a command's parts and context
    fn own_entries_transformed(
        &mut self,
        entries: &[Entry<'a>],
        be: Bin<'a>,
        scope: &ArgScope<'a>,
        path: &Key,
        where_: &str,
        values: &mut Vec<Shared<Local>>,
        stack: &[Key],
        key: &Key,
    ) -> Result<Vec<Item>> {
        let ak = |n: &str| arg_key_of(scope, n, where_);
        let mk = self.next_id();
        let at = values.len();
        let mut mine = vec![Item::Mark(Mark { id: mk })];
        mine.extend(self.tc_items(
            entries, be, scope, path, where_, values, mk, mk, stack,
        )?);
        let before = &values[..at];
        self.wrap_transform(
            be,
            mine,
            mk,
            where_,
            path,
            &qname(key),
            Some((before, Some(&ak))),
            before,
        )
    }

    /// Gives the ErrorDetectCorrect checks of a container a command
    /// includes, which cover it, as [`Compiler::included_edc`] does.
    ///
    /// # Arguments
    ///
    /// * `be`     - The container's BinaryEncoding.
    /// * `path`   - The key of the SpaceSystem it is in.
    /// * `key`    - The container's key, or its meta-command's.
    /// * `m`      - The id of the Mark at its start.
    /// * `values` - The values encoded by its end.
    /// * `where_` - What the command is, for error messages.
    ///
    /// # Returns
    ///
    /// The items to follow it.
    ///
    /// # Errors
    ///
    /// As [`Compiler::included_edc`].
    fn command_checks(
        &mut self,
        be: Bin<'a>,
        path: &Key,
        key: &Key,
        m: i64,
        values: &[Shared<Local>],
        where_: &str,
    ) -> Result<Vec<Item>> {
        let cond = self.tc_conditional;
        self.included_edc(be, path, &qname(key), m, values, cond, where_)
    }

    /// Marks a meta-command's CommandContainer as being included, to find
    /// one that includes or extends itself.
    ///
    /// # Arguments
    ///
    /// * `key`    - The meta-command's key.
    /// * `stack`  - The keys of the containers being included, a
    ///              meta-command's after `meta-command`.
    /// * `where_` - What includes it, for error messages.
    /// * `verb`   - What it does to itself in a loop, for error messages:
    ///              includes or extends.
    ///
    /// # Returns
    ///
    /// The stack, with it added.
    ///
    /// # Errors
    ///
    /// Cycle, if it is already on the stack.
    fn enter_command(
        &self,
        key: &Key,
        stack: &[Key],
        where_: &str,
        verb: &str,
    ) -> Result<Vec<Key>> {
        let mut mark = vec!["meta-command".to_string()];
        mark.extend(key.iter().cloned());
        if stack.contains(&mark) {
            let at = self.mcs.get(key).unwrap().1.at;
            return Err(self.cycle(
                key,
                at,
                &format!(
                    "{where_}: the CommandContainer of {} {verb} itself, a \
                     loop",
                    qname(key)
                ),
            ));
        }
        let mut stack = stack.to_vec();
        stack.push(mark);
        Ok(stack)
    }

    /// Finds the meta-command whose CommandContainer a reference names.
    ///
    /// # Arguments
    ///
    /// * `ref_` - The reference.
    /// * `path` - The key of the SpaceSystem it is written in.
    ///
    /// # Returns
    ///
    /// The meta-command's key, or `None` if `ref_` names a container of a
    /// CommandContainerSet or of telemetry, or nothing.
    fn mc_owner(&self, ref_: &str, path: &Key) -> Option<Key> {
        let k = self.mcc_key(ref_, path).ok().flatten()?;
        self.mc_containers.get(&k).cloned()
    }

    /// Gives the padding up to the SizeInBits of a container a command's
    /// CommandContainer extends, a base meta-command's CommandContainer
    /// or a container of a CommandContainerSet or of telemetry, as
    /// `--resolve-open base-size-pads` reads it. The point is settled (the
    /// user's decisions Q-dp-26, 2027-01-01, and Q-dp-27, 2027-01-02): a
    /// base's size counts only where the base is itself the packet, not in
    /// its part of a command that extends it, as for telemetry, since the
    /// Element Description says CommandContainer inheritance follows the
    /// same rules as container inheritance (660.1-G-2, 4.4.5.2.3.4 c), p.
    /// 4-164, and 4.4.5.2.4.9, p. 4-168), and Yamcs 5.14.2 pads no
    /// command's base (`MetaCommandContainerProcessor.encode`, which
    /// never reads a container's size). `not-padded`, the default, gives
    /// none, without making it; `reject` refuses a container whose padding
    /// would be anything; `padded`, which tcs-xtce 0 read and `tcsxtce-0`
    /// gives, pads it.
    ///
    /// # Arguments
    ///
    /// * `extended` - The container's name, where a CommandContainer
    ///                extends it; `None` for one included, whose padding
    ///                is always made.
    /// * `where_`   - What the command is, for the refusal.
    /// * `pad`      - Makes the padding.
    ///
    /// # Returns
    ///
    /// The padding to put after its entries.
    ///
    /// # Errors
    ///
    /// Unsupported, under `base-size-pads:reject` where the padding would
    /// be anything; and as `pad`.
    fn base_pad(
        &mut self,
        extended: Option<&str>,
        where_: &str,
        pad: impl FnOnce(&mut Self) -> Result<Vec<Item>>,
    ) -> Result<Vec<Item>> {
        let Some(name) = extended else {
            return pad(self);
        };
        match self.resolve.get(BASE_SIZE_PADS) {
            "padded" => pad(self),
            "reject" => {
                if pad(self)?.is_empty() {
                    return Ok(Vec::new());
                }
                crate::resolve::rejected(
                    BASE_SIZE_PADS,
                    where_,
                    &base_pads_text(name),
                )
            }
            _ => Ok(Vec::new()),
        }
    }

    /// Refuses, under `--resolve-open base-size-pads:reject`, a command
    /// whose container extends a base meta-command's CommandContainer
    /// whose padding up to its SizeInBits is anything: the readings of
    /// [`Compiler::base_pad`] differ on it.
    ///
    /// # Arguments
    ///
    /// * `base`   - The node of its BaseMetaCommand.
    /// * `where_` - What the command is, for the refusal.
    ///
    /// # Errors
    ///
    /// Unsupported, as above.
    fn refuse_base_pads(
        &self,
        base: &Shared<Node>,
        where_: &str,
    ) -> Result<()> {
        if !self.resolve.is(BASE_SIZE_PADS, "reject") {
            return Ok(());
        }
        for n in base.chain(&self.recs) {
            if self.mc_padded.get(&n.index()) == Some(&true) {
                let name = format!(
                    "the CommandContainer of {}",
                    n.get(&self.recs).key
                );
                return crate::resolve::rejected(
                    BASE_SIZE_PADS,
                    where_,
                    &base_pads_text(&name),
                );
            }
        }
        Ok(())
    }

    /// Puts the padding up to the SizeInBits of a meta-command's
    /// CommandContainer in its node: after its items, or, where another
    /// meta-command's container extends it and `--resolve-open
    /// base-size-pads:not-padded` holds, in its `own_items`, there only
    /// when it is the packet, as a telemetry container's is.
    ///
    /// # Arguments
    ///
    /// * `node` - The meta-command's node.
    /// * `key`  - Its key.
    /// * `pad`  - The padding.
    fn place_mc_pad(&mut self, node: &Shared<Node>, key: &Key, pad: Vec<Item>) {
        let extended = self.extended_mcs().contains(key);
        if extended {
            self.mc_padded.insert(node.index(), !pad.is_empty());
        }
        let own = extended && self.resolve.is(BASE_SIZE_PADS, "not-padded");
        let n = node.get_mut(&mut self.recs);
        if own {
            n.own_items = pad;
        } else {
            n.items.extend(pad);
        }
    }

    /// Finds the meta-commands whose CommandContainer another
    /// meta-command's CommandContainer extends, as [`Compiler::tc_build`]
    /// takes it: one with a BaseContainer naming its BaseMetaCommand's
    /// container, or, under `--match-implementation
    /// command-container-base:yamcs`, with none; and every meta-command up
    /// the chain of BaseMetaCommands from there. References that name
    /// nothing are left out here, and refused where they are compiled.
    ///
    /// # Returns
    ///
    /// Their keys.
    fn extended_mcs(&mut self) -> &HashSet<Key> {
        if self.mc_extended.is_none() {
            let yamcs =
                self.resolve.departs("command-container-base").is_some();
            let mut out = HashSet::new();
            for (_, (path, mc)) in self.mcs.iter() {
                let (Some(cc), Some(b)) =
                    (&mc.command_container, &mc.base_meta_command)
                else {
                    continue;
                };
                let extends = match &cc.base_container {
                    Some(bc) => {
                        matches!(
                            self.mcc_key(&bc.container_ref, path),
                            Ok(Some(_))
                        )
                    }
                    None => yamcs,
                };
                if !extends {
                    continue;
                }
                let mut at = self.mc_key(&b.meta_command_ref, path).ok();
                while let Some(k) = at {
                    if !out.insert(k.clone()) {
                        break;
                    }
                    let (kpath, kmc) = self.mcs.get(&k).unwrap();
                    at = kmc.base_meta_command.as_ref().and_then(|b| {
                        self.mc_key(&b.meta_command_ref, kpath).ok()
                    });
                }
            }
            self.mc_extended = Some(out);
        }
        self.mc_extended.as_ref().unwrap()
    }

    /// Finds the SizeInBits that sizes a meta-command's CommandContainer,
    /// and what it counts, as [`Compiler::read_sizing`] reads it: its own,
    /// or, without a BinaryEncoding, the one it inherits from the
    /// container it extends, as the Element Description's Table 4-19 (p.
    /// 4-153) says of containers and 4.4.5.2.3.4 c) (p. 4-164) and
    /// 4.4.5.2.4.9 (p. 4-168) of CommandContainer inheritance, read as
    /// `--resolve-open inherited-size` says (ambiguous 9). Under
    /// `--match-implementation container-size:yamcs`, which leaves a
    /// command container's size out, none is inherited. Under
    /// `whole-packet`, the tcsxtce-0 pin, none is inherited either, for a
    /// command's own container and one a command includes alike: tcs-xtce
    /// 0 gave a CommandContainer no inherited size, and the pin
    /// reproduces tcs-xtce 0 exactly (the user's decision Q-dp-25,
    /// 2027-01-01).
    ///
    /// # Arguments
    ///
    /// * `key`     - The meta-command's key.
    /// * `be`      - Its CommandContainer's BinaryEncoding.
    /// * `path`    - The key of the SpaceSystem it is in.
    /// * `derived` - Whether its container extends another.
    /// * `what`    - What it is, for the refusal.
    ///
    /// # Returns
    ///
    /// The size, as [`Compiler::read_sizing`] gives it.
    ///
    /// # Errors
    ///
    /// Unsupported, where `inherited-size:reject` refuses an inherited
    /// size; Invalid, if a reference names nothing.
    fn cc_sizing(
        &self,
        key: &Key,
        be: Bin<'a>,
        path: &Key,
        derived: bool,
        what: &str,
    ) -> Result<Sizing<'a>> {
        let found = if be.is_some()
            || self.resolve.departs("container-size").is_some()
        {
            (be, path.clone())
        } else {
            self.cc_sized(key)?
        };
        self.read_sizing(be, path.clone(), derived, found, what, false)
    }

    /// Finds the BinaryEncoding that sizes a meta-command's
    /// CommandContainer, as Table 4-19 gives it: its own, if it has one;
    /// else that of the container it extends, found the same way up the
    /// chain of what each extends: a meta-command's CommandContainer,
    /// through BaseMetaCommands without one, or a container of a
    /// CommandContainerSet or of telemetry, whose own chain
    /// [`Compiler::sized_in`] follows.
    ///
    /// # Arguments
    ///
    /// * `key` - The meta-command's key.
    ///
    /// # Returns
    ///
    /// The BinaryEncoding, if any, and the key of the SpaceSystem it is
    /// written in.
    ///
    /// # Errors
    ///
    /// Invalid, if a reference names nothing.
    fn cc_sized(&self, key: &Key) -> Result<(Bin<'a>, Key)> {
        let yamcs = self.resolve.departs("command-container-base").is_some();
        let mut seen: Vec<Key> = Vec::new();
        let mut at = key.clone();
        loop {
            let (path, mc) = self.mcs.get(&at).unwrap().clone();
            if seen.contains(&at) {
                // A loop of BaseMetaCommands is refused where their
                // arguments are collected.
                return Ok((None, path));
            }
            seen.push(at.clone());
            let base = match &mc.base_meta_command {
                Some(b) => Some(self.mc_key(&b.meta_command_ref, &path)?),
                None => None,
            };
            let next = match &mc.command_container {
                // Without one, it has its BaseMetaCommand's.
                None => base,
                Some(cc) => {
                    if let Some(be) = &cc.binary_encoding {
                        return Ok((Some(be), path));
                    }
                    match &cc.base_container {
                        Some(b) => {
                            match self.mcc_key(&b.container_ref, &path)? {
                                Some(k) => Some(self.mc_containers[&k].clone()),
                                None => {
                                    let k =
                                        self.tc_key(&b.container_ref, &path)?;
                                    return Ok(self.sized_in(&k, true));
                                }
                            }
                        }
                        None if yamcs => base,
                        None => None,
                    }
                }
            };
            let Some(next) = next else {
                return Ok((None, path));
            };
            at = next;
        }
    }

    /// Finds what a meta-command's CommandContainer extends.
    ///
    /// # Arguments
    ///
    /// * `cc`   - The CommandContainer.
    /// * `path` - The path of the SpaceSystem it is in.
    /// * `what` - The CommandContainer, for error messages.
    ///
    /// # Returns
    ///
    /// What its BaseContainer names.
    ///
    /// # Errors
    ///
    /// Unsupported, if the reference names nothing (see "References that
    /// name nothing" in the manual), or if its criteria have a
    /// NextContainer, which orders packets in a stream, a commanding
    /// system's work (contradictory 18).
    fn cc_base(
        &mut self,
        cc: &x::CommandContainerType,
        path: &Key,
        what: &str,
    ) -> Result<CcBase> {
        if cc_criteria(cc).is_some_and(|r| r.next_container.is_some()) {
            return crate::resolve::rejected(
                "command-next-container",
                what,
                "a NextContainer in its RestrictionCriteria, which \
                 names the container that must follow it in a stream \
                 (contradictory 18): ordering the packets sent is a \
                 commanding system's work, which tcs-xtce doesn't do; \
                 leave the NextContainer out",
            );
        }
        let Some(b) = &cc.base_container else {
            return Ok(CcBase::None);
        };
        if let Some(k) = self.mcc_key(&b.container_ref, path)? {
            return Ok(CcBase::Command(k));
        }
        Ok(CcBase::Shared(self.tc_key(&b.container_ref, path)?))
    }

    /// Says whether a meta-command's CommandContainer is the container,
    /// or extends that, of its BaseMetaCommand: the first meta-command up
    /// its chain of BaseMetaCommands that has a CommandContainer.
    ///
    /// # Arguments
    ///
    /// * `bc`   - The key in `mc_containers` of the CommandContainer that
    ///            its BaseContainer names.
    /// * `base` - The key of its BaseMetaCommand.
    ///
    /// # Returns
    ///
    /// True if `bc` is that container.
    ///
    /// # Errors
    ///
    /// Invalid, if a BaseMetaCommand names nothing.
    fn extends_base_container(&self, bc: &Key, base: &Key) -> Result<bool> {
        let owner = self.mc_containers.get(bc);
        let mut seen: Vec<Key> = Vec::new();
        let mut at = Some(base.clone());
        while let Some(k) = at {
            if owner == Some(&k) {
                return Ok(true);
            }
            let (path, mc) = self.mcs.get(&k).unwrap().clone();
            if mc.command_container.is_some() || seen.contains(&k) {
                // A loop of BaseMetaCommands is refused where their
                // arguments are collected.
                return Ok(false);
            }
            seen.push(k);
            at = match &mc.base_meta_command {
                Some(b) => Some(self.mc_key(&b.meta_command_ref, &path)?),
                None => None,
            };
        }
        Ok(false)
    }

    /// Finds whether a CommandContainer of a meta-command with a
    /// BaseMetaCommand extends a container other than its
    /// BaseMetaCommand's, which XTCE's documents both allow and forbid
    /// (contradictory 80).
    ///
    /// # Arguments
    ///
    /// * `cc`   - The CommandContainer.
    /// * `path` - The path of the SpaceSystem it is in.
    /// * `base` - The key of its BaseMetaCommand, or `None` if it has none
    ///            whose container it extends.
    /// * `what` - The CommandContainer, for error messages.
    ///
    /// # Returns
    ///
    /// True if it does, under `--resolve-open command-base-other:named`,
    /// where the container it names is its base and its BaseMetaCommand's
    /// container isn't included.
    ///
    /// # Errors
    ///
    /// Unsupported, if it extends another meta-command's CommandContainer
    /// than its BaseMetaCommand's, whatever the reading, or another
    /// container under `command-base-other:reject`, or if a reference
    /// names nothing (see "References that name nothing" in the manual).
    fn other_base_container(
        &self,
        cc: &x::CommandContainerType,
        path: &Key,
        base: Option<&Key>,
        what: &str,
    ) -> Result<bool> {
        let (Some(base), Some(b)) = (base, &cc.base_container) else {
            return Ok(false);
        };
        let other = match self.mcc_key(&b.container_ref, path)? {
            Some(k) if !self.extends_base_container(&k, base)? => {
                // Another meta-command's CommandContainer, private to it
                // (XTCE 1.3 schema, line 2039): refused whatever
                // command-base-other says, before its reject could name a
                // reading that would take it (contradictory 80).
                return self.private_container(&k, what);
            }
            Some(_) => false,
            None => true,
        };
        if other && self.resolve.is("command-base-other", "reject") {
            return crate::resolve::rejected(
                "command-base-other",
                what,
                &format!(
                    "it extends {}, which isn't the CommandContainer of its \
                     BaseMetaCommand {} but a container of a \
                     CommandContainerSet or of telemetry; XTCE's documents \
                     disagree on whether it may, and don't say whether the \
                     BaseMetaCommand's container is then included too \
                     (contradictory 80)",
                    b.container_ref,
                    qname(base)
                ),
            );
        }
        Ok(other)
    }

    /// Gives the items for the CommandContainer of a meta-command, which a
    /// command includes: those of the container it extends (its
    /// BaseMetaCommand's, included the same way, or another), then its
    /// own, with its own arguments; its argument assignments, which fix
    /// what they assign; and padding up to its size.
    ///
    /// # Arguments
    ///
    /// * `key`    - The meta-command's key.
    /// * `where_` - What includes it, for error messages.
    /// * `values` - The values encoded so far; grows as entries are added.
    /// * `stack`  - The keys of the containers being included (a
    ///              meta-command's after `meta-command`), to find ones that
    ///              include themselves.
    /// * `assign` - Whether the items check the argument assignments that
    ///              hold for it; false for its BaseMetaCommand's, whose own
    ///              may be replaced.
    ///
    /// # Returns
    ///
    /// The items, starting with a Mark and in a Transform if the container
    /// has transform algorithms.
    ///
    /// # Errors
    ///
    /// Unsupported, if it has no CommandContainer or has
    /// ErrorDetectCorrect, its container extends another than its
    /// BaseMetaCommand's, or an assignment or criterion is invalid; Cycle,
    /// if it includes itself.
    fn mc_include(
        &mut self,
        key: &Key,
        where_: &str,
        values: &mut Vec<Shared<Local>>,
        stack: &[Key],
        assign: bool,
    ) -> Result<Vec<Item>> {
        let stack = self.enter_command(key, stack, where_, "includes")?;
        let (path, mc) = self.mcs.get(key).unwrap().clone();
        let Some(cc) = &mc.command_container else {
            return invalid(format!(
                "{where_}: meta-command {} has no CommandContainer",
                qname(key)
            ));
        };
        let be = cc.binary_encoding.as_ref();
        if !assign && !edc_items(be).is_empty() {
            return base_check_transform(
                where_,
                &format!("the CommandContainer of {}", qname(key)),
                "ErrorDetectCorrect",
            );
        }
        let scope = self.arg_scope(key, &[])?;
        let ak = |n: &str| arg_key_of(&scope, n, where_);
        let m = self.next_id();
        let start = values.len();
        let mut inner: Vec<Item> = Vec::new();
        let mut bkey = match &mc.base_meta_command {
            Some(b) => Some(self.mc_key(&b.meta_command_ref, &path)?),
            None => None,
        };
        let what = format!("{where_}: the CommandContainer of {}", qname(key));
        if self.other_base_container(cc, &path, bkey.as_ref(), &what)? {
            // The container it names is its base (contradictory 80).
            bkey = None;
        }
        if bkey.is_some()
            && cc.base_container.is_none()
            && self.resolve.departs("command-container-base").is_none()
        {
            // Read as the meta-command's own packet is (contradictory 25).
            bkey = None;
        }
        let cb = self.cc_base(cc, &path, &what)?;
        // Whether it extends a container, whose entries come first.
        let derived = bkey.is_some() || matches!(cb, CcBase::Shared(_));
        match (cb, &bkey) {
            (CcBase::Shared(sh), _) => inner.extend(
                self.tc_include(&sh, &scope, where_, values, &stack, true)?,
            ),
            (CcBase::Command(bc), Some(_)) => {
                // Its BaseMetaCommand's, or that of a base further up,
                // whose own have none.
                let owner = self.mc_containers.get(&bc).unwrap().clone();
                inner.extend(
                    self.mc_include(&owner, where_, values, &stack, false)?,
                );
            }
            (CcBase::None, Some(bk)) => {
                // Under --match-implementation command-container-base:yamcs,
                // its BaseMetaCommand's.
                inner.extend(
                    self.mc_include(bk, where_, values, &stack, false)?,
                );
            }
            (CcBase::Command(bc), None) => {
                return self.private_container(&bc, &what)
            }
            (CcBase::None, None) => {}
        }
        let mut assigned = if assign {
            self.chain_assigned(key, where_)?
        } else {
            Vec::new()
        };
        // Those to arguments its bases encode, then those to its own.
        inner.extend(assignment_require(
            &mut assigned,
            &values[start..],
            key,
            where_,
            &mut self.recs,
            ValueRules {
                leap: &self.leap,
                resolve: &self.resolve,
                bools: BoolForm::XsBoolean,
            },
        )?);
        inner.extend(self.asserted_criteria(
            cc_criteria(cc),
            &path,
            values,
            where_,
            &ak,
            key,
            true,
        )?);
        self.cc_unsupported(cc, &path, where_)?;
        // A meta-command's container that a ContainerRefEntry includes may
        // have its transform cover the whole of it; its BaseMetaCommand's,
        // inherited, covers its own entries only (undefined 160).
        let inherits = holds_entries(&inner, &self.recs);
        let own = self.own_transform(be, inherits, false, assign, &what)?;
        let entries = tc_entries(cc);
        let mid = values.len();
        let mut own_mark = None;
        // The size that sizes it: its own, or, one a command includes
        // having none, the one it inherits from the container it extends,
        // read as inherited-size says, with none under whole-packet, as
        // tcs-xtce 0 gave none (the user's decision Q-dp-25, 2027-01-01). One
        // a CommandContainer extends has its own alone, which pads it only
        // as base-size-pads says.
        let sz = if assign {
            self.cc_sizing(key, be, &path, derived, &what)?
        } else {
            Sizing {
                be,
                path: path.clone(),
                own: derived && be_sizes(be),
            }
        };
        if own {
            inner.extend(self.own_entries_transformed(
                &entries, be, &scope, &path, where_, values, &stack, key,
            )?);
        } else {
            own_mark = self.own_tc_mark(inherits && sz.own, &mut inner);
            inner.extend(self.tc_items(
                &entries,
                sz.be,
                &scope,
                &path,
                where_,
                values,
                m,
                own_mark.unwrap_or(m),
                &stack,
            )?);
        }
        inner.extend(assignment_require(
            &mut assigned,
            &values[mid..],
            key,
            where_,
            &mut self.recs,
            ValueRules {
                leap: &self.leap,
                resolve: &self.resolve,
                bools: BoolForm::XsBoolean,
            },
        )?);
        if be.is_none() {
            // A size it inherits, under inherited-size:inherit-literally.
            let at = Measure::from(m, own_mark);
            let pad =
                self.tc_size_pad(sz.be, &inner, at, where_, values, &sz.path)?;
            inner.extend(pad);
        }
        let name = format!("the CommandContainer of {}", qname(key));
        let mut out = self.pad_and_wrap(
            if own { None } else { be },
            inner,
            m,
            own_mark,
            where_,
            values,
            &path,
            key,
            start,
            &ak,
            (!assign).then_some(name.as_str()),
        )?;
        if assign {
            // A container a command includes: its checks cover it.
            out.extend(self.command_checks(be, &path, key, m, values, where_)?);
        }
        Ok(out)
    }

    /// Gives the argument assignments that hold for a meta-command,
    /// through its BaseMetaCommands.
    ///
    /// # Arguments
    ///
    /// * `key`    - The meta-command's key.
    /// * `where_` - What includes it, for error messages.
    ///
    /// # Returns
    ///
    /// The assignments, as `assigned` gives them.
    ///
    /// # Errors
    ///
    /// Unsupported, if one assigns an argument that isn't visible; Cycle,
    /// if the inheritance chain is a loop.
    pub(super) fn chain_assigned(
        &mut self,
        key: &Key,
        where_: &str,
    ) -> Result<Assigned> {
        let scope = self.arg_scope(key, &[])?;
        let (path, mc) = self.mcs.get(key).unwrap().clone();
        let inherited = match &mc.base_meta_command {
            Some(b) => {
                let bkey = self.mc_key(&b.meta_command_ref, &path)?;
                self.chain_assigned(&bkey, where_)?
            }
            None => Vec::new(),
        };
        self.assigned(mc, &scope, inherited, where_)
    }

    /// Numbers a meta-command's inclusions of each container after its
    /// bases': in packet order through the chain, the base's first.
    ///
    /// # Arguments
    ///
    /// * `values` - The meta-command's values, its bases' first.
    /// * `from`   - Where its own start.
    fn number_after_bases(&mut self, values: &[Shared<Local>], from: usize) {
        let mut counts: HashMap<String, i64> = HashMap::new();
        for v in &values[..from] {
            if let Some((c, k)) = v.get(&self.recs).copy.first() {
                let n = counts.entry(c.clone()).or_insert(0);
                *n = (*n).max(k + 1);
            }
        }
        if counts.is_empty() {
            return;
        }
        for v in &values[from..] {
            let l = v.get_mut(&mut self.recs);
            if let Some((c, k)) = l.copy.first_mut() {
                *k += counts.get(c).copied().unwrap_or(0);
            }
        }
    }

    /// Gives the name of a meta-command's CommandContainer.
    ///
    /// # Arguments
    ///
    /// * `key` - The meta-command's key.
    ///
    /// # Returns
    ///
    /// The name; the meta-command's own if it has no container.
    fn mc_container_name(&self, key: &Key) -> String {
        self.mcs
            .get(key)
            .unwrap()
            .1
            .command_container
            .as_ref()
            .map(|c| c.name.clone())
            .unwrap_or_else(|| key.last().unwrap().clone())
    }

    /// Compiles the aggregate for a repeated CommandContainer of a
    /// meta-command, as `container_type` does, with its arguments as
    /// members, once.
    ///
    /// # Arguments
    ///
    /// * `key`    - The meta-command's key.
    /// * `where_` - What repeats it, for error messages.
    /// * `stack`  - The keys of the containers being included (a
    ///              meta-command's after `meta-command`), to find ones that
    ///              include themselves.
    ///
    /// # Returns
    ///
    /// The aggregate type.
    ///
    /// # Errors
    ///
    /// Unsupported, if its entries can't be the members of an aggregate.
    fn mc_container_type(
        &mut self,
        key: &Key,
        where_: &str,
        stack: &[Key],
    ) -> Result<Arc<VType>> {
        let mut ckey = vec!["meta-command".to_string()];
        ckey.extend(key.iter().cloned());
        if let Some(t) = self.ctypes.get(&ckey) {
            return Ok(t.clone());
        }
        let name = self.mc_container_name(key);
        let what =
            format!("{where_}: repeated CommandContainer of {}", qname(key));
        // Its checks, and those of what it includes, cover each copy, as
        // undefined 31 reads them, each copy its own.
        let pending = self.included_checks.len();
        let outer = std::mem::replace(&mut self.tc_conditional, false);
        let mut scope = Vec::new();
        let got = self.mc_include(key, where_, &mut scope, stack, true);
        self.tc_conditional = outer;
        let mut items = got?;
        let inside = self.included_checks.split_off(pending);
        // mc_include starts with its Mark.
        let m = match items.first() {
            Some(Item::Mark(mk)) => mk.id,
            Some(Item::Transform(t)) => t.get(&self.recs).start,
            _ => unreachable!("a Mark or Transform first"),
        };
        self.copy_checks(&mut items, Vec::new(), inside, m, &scope, &what)?;
        let vt = self.aggregate_of(
            &items,
            m,
            &what,
            &qname(key),
            &name,
            None,
            crate::model::CONTAINER_COPY_DOC,
        )?;
        super::containers::repeated_negative(&vt, &what)?;
        self.ctypes.insert(ckey, vt.clone());
        Ok(vt)
    }

    /// Compiles a FixedValueEntry of any size, repeated as its RepeatEntry
    /// says.
    ///
    /// # Arguments
    ///
    /// * `e`       - The XTCE entry.
    /// * `path`    - The key of the SpaceSystem it is in.
    /// * `where_`  - What it is in, for error messages.
    /// * `values`  - The values before it, which a RepeatEntry may name.
    /// * `arg_key` - Finds an argument a RepeatEntry names.
    ///
    /// # Returns
    ///
    /// Fixed items of at most 64 bits each, most significant first, with a
    /// Seek between repeats that have an Offset; or, repeated as other
    /// values say, one Fixed of all its bits whose count and gap are
    /// theirs.
    ///
    /// # Errors
    ///
    /// Invalid, if its size is less than a bit, or its Count or Offset is
    /// out of range; Unsupported, if a value its RepeatEntry names can't
    /// give a count.
    fn fixed_entry(
        &mut self,
        e: &x::ArgumentFixedValueEntryType,
        path: &Key,
        where_: &str,
        values: &[Shared<Local>],
        arg_key: ArgKey<'_>,
    ) -> Result<Vec<Item>> {
        let bits = e.size_in_bits;
        let text = e.binary_value.trim();
        let bytes =
            hex_bytes(if text.is_empty() { "0" } else { text }, where_)?;
        if 8 * (bytes.len() as i64) < bits {
            if self.resolve.departs("fixed-value-short").is_some() {
                // Yamcs refuses it (see DEPARTURES).
                return unsupported(format!(
                    "{where_}: FixedValueEntry {} has fewer than its {bits} \
                     bits, which \x02--match-implementation \
                     fixed-value-short:yamcs refuses, as Yamcs does; give \
                     binaryValue all {bits} bits, or leave the option out \
                     to have the leading bits zero",
                    e.binary_value
                ));
            }
            // The schema puts the value at the least significant end, so
            // the bits above it are zero, but says it "should have
            // sufficient bit length" (ambiguous 3).
            self.warn(format!(
                "{where_}: FixedValueEntry {} has fewer than its {bits} \
                 bits, which XTCE says it should have; its leading bits are \
                 zero: write them in binaryValue",
                e.binary_value
            ));
        }
        if bits < 1 {
            return invalid(format!(
                "{where_}: FixedValueEntry {} in {bits} bits",
                e.binary_value
            ));
        }
        if self.resolve.is("fixed-value-check", "reject") {
            return crate::resolve::rejected(
                "fixed-value-check",
                where_,
                &format!(
                    "FixedValueEntry {}, and XTCE doesn't say whether \
                     decoding a packet checks that its bits hold that value \
                     (undefined 10)",
                    e.binary_value
                ),
            );
        }
        // XTCE: "If the value is larger, the most significant unnecessary
        // bits are dropped" (XTCE 1.3 schema, line 346).
        let value: BigInt =
            BigInt::from_bytes_be(num_bigint::Sign::Plus, &bytes)
                & ((BigInt::from(1) << (bits as usize)) - 1);
        // Most significant first: a short first part, then 64 bits each.
        let one: Vec<Item> = Fixed::once(bits, value.clone())
            .parts()
            .map(|(n, part)| Item::Fixed(Fixed::once(n, part.into())))
            .collect();
        let Some(rp) = RepeatRef::arg(e.repeat_entry.as_ref()) else {
            return Ok(one);
        };
        let (count, gap) = self.repeat_values(rp, path, where_)?;
        let (IntValue::Int(count), IntValue::Int(gap)) = (&count, &gap) else {
            // As many times as other values say: one Fixed of all its bits,
            // whose count and gap are bound to them.
            let mut bound = |v: IntValue, step: i64| match v {
                IntValue::Int(n) => Ok(Count::Int(n)),
                IntValue::Dyn(d) => {
                    let (mut d, rng) =
                        self.bind_dyn(&d, values, where_, arg_key)?;
                    d.max = dyn_units(&d, &rng, MAX_FIELD_BITS / step.max(1));
                    Ok(Count::Dyn(Box::new(d)))
                }
            };
            let count = match bound(count, bits)? {
                // XTCE: "The value must be positive".
                Count::Dyn(d) => Count::Dyn(Box::new(DynSize {
                    positive: true,
                    ..*d
                })),
                c => c,
            };
            let gap = bound(gap, 1)?;
            return Ok(vec![Item::Fixed(Fixed {
                bits,
                value,
                count,
                gap,
            })]);
        };
        let (count, gap) = (*count, *gap);
        let mut out = Vec::new();
        for i in 0..count {
            if i != 0 && gap != 0 {
                out.push(Item::Seek(Box::new(Seek::new(
                    None,
                    Count::Int(gap),
                ))));
            }
            out.extend(one.iter().cloned());
        }
        Ok(out)
    }
}

/// Gives what a FixedValueEntry located from its container's end takes.
///
/// # Arguments
///
/// * `got`  - Its items, as `fixed_entry` gives them.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// The span of its repeats, when values give their count or the bits
/// between them, or else its bits.
fn fixed_sized(got: &[Item], recs: &Records) -> EndSized {
    if let [Item::Fixed(f)] = got {
        if f.varies() {
            return EndSized::Span(Box::new(crate::model::Span {
                count: f.count.clone(),
                each: f.bits,
                gap: f.gap.clone(),
                whole: false,
            }));
        }
    }
    let bits = super::layout::static_end(got, -1, recs)
        .expect("a fixed value's repeats, with fixed counts and gaps")
        .0;
    EndSized::Bits(bits)
}

/// Says whether a criterion of a RestrictionCriteria in commanding sends
/// the same whichever way undefined 38 is read: an `==` comparison of a
/// value's engineering value with a constant, which fixes the value, or
/// one on a checksum field, which `check-criteria` reads.
///
/// # Arguments
///
/// * `t`    - The criterion.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// Whether it does.
fn settled(t: &Term, recs: &Records) -> bool {
    let Term::Criterion(c) = t else {
        return false;
    };
    let c = c.get(recs);
    c.local.get(recs).computed()
        || (c.op == "=="
            && c.path.is_empty()
            && c.other.is_none()
            && !c.raw
            && !c.picks())
}

/// Makes the Requires of a RestrictionCriteria in commanding, where, as
/// the Element Description says (4.4.5.2.4.8), "RestrictionCriteria are
/// assertions. The system processes the expressions to determine which
/// values will make the expressions true": the `==` comparisons it ANDs
/// fix their values when encoding, as argument assignments do, and the
/// rest are checked.
///
/// # Arguments
///
/// * `terms`       - The criteria, ANDed.
/// * `container`   - The container they restrict, for messages.
/// * `in_commands` - Whether they are a RestrictionCriteria in
///                   CommandMetaData, whose values encoding fills in under
///                   every reading of `--resolve-open restriction-encode`
///                   (incomplete 7).
/// * `recs`        - The records of the model.
///
/// # Returns
///
/// A Require that fixes the values, then one that checks the rest, each
/// left out if it would have no criteria.
pub(crate) fn asserted(
    terms: Vec<Term>,
    container: String,
    in_commands: bool,
    recs: &Records,
) -> Vec<Item> {
    let fixes = |t: &Term| match t {
        Term::Criterion(c) => {
            let c = c.get(recs);
            c.op == "==" && c.path.is_empty() && c.other.is_none() && !c.picks()
        }
        _ => false,
    };
    let (fix, rest): (Vec<Term>, Vec<Term>) =
        terms.into_iter().partition(|t| fixes(t));
    [(fix, true), (rest, false)]
        .into_iter()
        .filter(|(ts, _)| !ts.is_empty())
        .map(|(ts, fixes)| {
            let text = and_text(&ts, recs);
            Item::Require(Require {
                criteria: ts,
                container: container.clone(),
                text,
                fixes,
                late: false,
                in_command_metadata: in_commands && fixes,
                assigned: Vec::new(),
            })
        })
        .collect()
}
