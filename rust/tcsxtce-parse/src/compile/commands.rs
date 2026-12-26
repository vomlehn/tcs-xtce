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
use super::containers::{
    check_tail, has_transform, holds_entries, included_sized, inherits_entries,
    EndSized, Indirect, SegRef, Segs,
};
use super::criteria::{
    entry_text, literal, ArgKey, CondOf, CritRef, ValueRules,
};
use super::layout::check_aligned;
use super::types::{dyn_units, hex_bytes, IntValue, IntValueRef};
use super::{qname, Bin, Compiler, TypeTable};
use crate::dump::Shared;
use crate::model::Records;
use crate::model::{
    invalid, unsupported, walk, Cond, Count, Criterion, DynSize, Fixed, Item,
    Key, Local, Mark, Node, Require, Result, Seek, Term, VType, Value,
    MAX_FIELD_BITS,
};
use crate::model::{Alt, Choice};

/// The arguments visible in a meta-command: each one's name, with the key
/// of the meta-command that has it and its definition.
pub type ArgScope<'a> = HashMap<String, (Key, &'a x::ArgumentType)>;

/// Argument assignments that hold for a meta-command: (argument key,
/// argument name, value as written), in the order first assigned.
pub type Assigned = Vec<(String, String, String)>;

/// What compiling a meta-command finds of its argument assignments, for
/// placing them among its criteria.
#[derive(Debug, Default)]
pub struct Assign {
    /// The assignments that hold for it.
    pub assigned: Assigned,
    /// The keys of the values its bases encode.
    pub before: HashSet<String>,
    /// Its restriction criteria, which aren't assignments.
    pub rc: Vec<Term>,
    /// Each assignment's criterion on the value its bases encode, by
    /// argument key.
    pub gate: HashMap<String, Term>,
    /// Each assignment's criterion on the last value it encodes, by
    /// argument key.
    pub own: HashMap<String, Term>,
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

/// Why a CommandContainer without a BaseContainer, of a meta-command with
/// a BaseMetaCommand, is rejected under `--resolve-open
/// command-container-base:reject`.
const COMMAND_BASE_WHY: &str = "its CommandContainer has no BaseContainer, \
    and whether it extends its BaseMetaCommand's container then is read both \
    ways (contradictory 25)";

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
/// Unsupported, if no such argument is visible.
pub fn arg_key_of(
    scope: &ArgScope<'_>,
    name: &str,
    where_: &str,
) -> Result<String> {
    match scope.get(name) {
        Some((owner, _)) => Ok(format!("{}#{name}", qname(owner))),
        None => invalid(format!(
            "{where_}: unknown argument {}",
            crate::pyfmt::repr(name)
        )),
    }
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
pub fn mc_node_key(key: &Key) -> Key {
    let mut out = vec!["meta-command".to_string()];
    out.extend(key.iter().cloned());
    out
}

pub(super) use crate::model::and_text;

/// Makes the criterion that an argument assignment fixes.
///
/// # Arguments
///
/// * `local`  - The argument's value.
/// * `name`   - The argument's name.
/// * `text`   - The value assigned, as written.
/// * `where_` - What assigns it, for error messages.
/// * `recs`   - The records of the model.
/// * `vx`     - The leap seconds and resolutions a value is read with.
///
/// # Returns
///
/// The criterion `name == text`.
///
/// # Errors
///
/// Unsupported, if the value doesn't fit the argument's type.
fn assignment(
    local: Shared<Local>,
    name: &str,
    text: &str,
    where_: &str,
    recs: &mut Records,
    vx: ValueRules<'_>,
) -> Result<Term> {
    let vt = local.get(recs).vt().clone();
    let value = literal(&vt, text, false, where_, vx)?;
    Ok(Term::Criterion(Shared::new(
        recs,
        Criterion {
            local,
            op: "==".into(),
            value: Some(value),
            text: format!("{name} = {text}"),
            path: Vec::new(),
            target: None,
            other: None,
            other_path: Vec::new(),
            other_target: None,
            raw: false,
            other_raw: false,
        },
    )))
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
    for (akey, name, value) in assigned.drain(..) {
        match values
            .iter()
            .rev()
            .find(|l| l.get(recs).key == akey)
            .cloned()
        {
            Some(lc) => {
                crit.push(assignment(lc, &name, &value, where_, recs, vx)?);
                written.push(value);
            }
            None => left.push((akey, name, value)),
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

impl<'a> Compiler<'a> {
    /// Refuses what tcs-xtce doesn't support in a CommandContainer: its
    /// own ancillary data, as [`super::refuse_own_ancillary`] does an
    /// element's; and handles its checks that name no field for their
    /// value, as [`Compiler::check_locations`] does.
    ///
    /// # Arguments
    ///
    /// * `cc`     - The CommandContainer.
    /// * `where_` - What includes it, for messages.
    ///
    /// # Errors
    ///
    /// As [`super::refuse_own_ancillary`] and
    /// [`Compiler::check_locations`].
    fn cc_unsupported(
        &mut self,
        cc: &x::CommandContainerType,
        where_: &str,
    ) -> Result<()> {
        let what = format!("{where_}: command container {}", cc.name);
        super::refuse_own_ancillary(
            &|w| cc.write_xml(w, "CommandContainer"),
            &what,
        )?;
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
    pub fn mc_key(&self, ref_: &str, path: &[String]) -> Result<Key> {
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
    /// Invalid, if it names none; Unsupported, if the nearest container of
    /// the name is a meta-command's CommandContainer.
    pub fn tc_key(&self, ref_: &str, path: &[String]) -> Result<Key> {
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
    /// Invalid, if it names no container.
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
    pub fn arg_scope(&self, key: &Key, seen: &[Key]) -> Result<ArgScope<'a>> {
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
    /// Unsupported, if the argument isn't visible, its type isn't
    /// supported, or it has AncillaryData of a removed tcs-xtce extension.
    pub fn arg_local(
        &mut self,
        scope: &ArgScope<'a>,
        name: &str,
        where_: &str,
    ) -> Result<Shared<Local>> {
        let Some((owner, a)) = scope.get(name).cloned() else {
            return invalid(format!(
                "{where_}: unknown argument {}",
                crate::pyfmt::repr(name)
            ));
        };
        let opath = self.mcs.get(&owner).unwrap().0.clone();
        let tkey = self.resolve_type(
            &a.argument_type_ref,
            &opath,
            TypeTable::Arg,
            "argument type",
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
                },
            )?),
            None => lvt.initial.clone(),
        };
        local.get_mut(&mut self.recs).initial = initial;
        Ok(local)
    }

    /// Compiles a Message: the container it names, chosen by its
    /// MatchCriteria, like a container derived from it with no entries of
    /// its own. Where that container has a BaseContainer, XTCE reads the
    /// message both with the base's entries and without (contradictory
    /// 60): `--resolve-open message-container:with-base` takes them, as
    /// for a container derived from it; `reject` refuses it.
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
    pub fn msg_node(&mut self, key: &Key) -> Result<Shared<Node>> {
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
        let built: Result<()> = (|| {
            super::refuse_own_ancillary(
                &|w| m.write_xml(w, "Message"),
                &where_,
            )?;
            let ckey =
                self.container_key(&m.container_ref.container_ref, &path)?;
            let base = self.tm_node(&ckey)?;
            self.message_base(&ckey, &base, &where_)?;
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

    /// Refuses, under `--resolve-open message-container:reject`, a
    /// message whose container's BaseContainer the schema and the
    /// Element Description read differently (contradictory 60): one whose
    /// base lays out values, or that has RestrictionCriteria.
    ///
    /// # Arguments
    ///
    /// * `ckey`   - The key of the message's container.
    /// * `cont`   - The container's node.
    /// * `where_` - What the message is, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, under `reject`, for such a message.
    fn message_base(
        &self,
        ckey: &Key,
        cont: &Shared<Node>,
        where_: &str,
    ) -> Result<()> {
        let (_, sc) = self.containers.get(ckey).unwrap();
        if sc.base_container.is_none()
            || !self.resolve.is("message-container", "reject")
        {
            return Ok(());
        }
        let c = cont.get(&self.recs);
        let laid = c.base.is_some_and(|b| !b.all_items(&self.recs).is_empty());
        if !laid && c.criteria.is_empty() {
            return Ok(());
        }
        crate::resolve::rejected(
            "message-container",
            where_,
            &format!(
                "its container {} has a BaseContainer, whose entries and \
                 criteria the schema puts in the message and the Element \
                 Description leaves out (contradictory 60): name a container \
                 without one, or one whose base lays out nothing",
                c.key
            ),
        )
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
    pub fn tc_node(&mut self, key: &Key) -> Result<Shared<Node>> {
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
        let pack = self.resolve.is("abstract-packet", "pack");
        let node = Shared::new(
            &mut self.recs,
            Node {
                kind: "tc".into(),
                key: qname(key),
                name: mc.name.clone(),
                in_command_metadata: true,
                // Under abstract-packet:pack an abstract one is a packet
                // of its own entries, so concrete from here on.
                abstract_: mc.abstract_.unwrap_or(false) && !pack,
                abstract_packet: mc.abstract_.unwrap_or(false) && pack,
                building: true,
                ..Node::default()
            },
        );
        self.nodes.insert(nkey, node);
        self.set_node_place(&node, key, mc.at);
        match self.tc_build(&node, key, &path, mc) {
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
            if bmc.argument_assignment_list.is_none()
                && self.resolve.is("base-assignments", "reject")
            {
                return crate::resolve::rejected(
                    "base-assignments",
                    &where_,
                    &format!(
                        "its BaseMetaCommand, {}, has no \
                         ArgumentAssignmentList, which the schema lets it \
                         leave out but the annotation of \
                         BaseMetaCommandType calls required (contradictory \
                         24)",
                        qname(&bkey)
                    ),
                );
            }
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
        if base.is_some()
            && unbased
            && self.resolve.is("command-container-base", "reject")
        {
            return crate::resolve::rejected(
                "command-container-base",
                &where_,
                COMMAND_BASE_WHY,
            );
        }
        let detached =
            unbased && self.resolve.is("command-container-base", "no-extend");
        if base.is_some() && detached {
            // Its CommandContainer is "only inherited if the BaseContainer
            // is explicitly set" (Element Description, 4.4.5.2.3.4): its
            // packet is its own entries alone.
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
                prefix = self.foreign_base(
                    bc,
                    &scope,
                    &where_,
                    &what,
                    &mut values,
                    &[],
                )?;
                if let Some(rc) = cc_criteria(cc) {
                    let terms = self.match_(
                        CritRef::restriction(rc),
                        path,
                        &values,
                        &where_,
                        Some(&ak),
                    )?;
                    self.command_criteria(&terms, &qname(bc), &where_)?;
                    prefix.extend(asserted(terms, qname(bc), true, &self.recs));
                }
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
            // With command-container-base:extend, a CommandContainer without a
            // BaseContainer still extends the container of its
            // BaseMetaCommand, as Yamcs reads it.
            self.cc_unsupported(cc, &where_)?;
            // Its checks cover the command from its start, and its
            // transform only its own entries (undefined 159 and 160).
            let inherits = holds_entries(&prefix, &self.recs)
                || base.as_ref().is_some_and(|b| {
                    holds_entries(&b.all_items(&self.recs), &self.recs)
                });
            self.derived_check_span(be, inherits, &what)?;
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
                let own = self.tc_items(
                    &entries,
                    be,
                    &scope,
                    path,
                    &where_,
                    &mut values,
                    0,
                    &[],
                )?;
                self.number_after_bases(&values, from);
                prefix.extend(own);
                node.get_mut(&mut self.recs).items = prefix;
                // A size covers the whole command, base containers'
                // entries too.
                let all = node.all_items(&self.recs);
                let pad =
                    self.tc_size_pad(be, &all, 0, &where_, &values, path)?;
                node.get_mut(&mut self.recs).items.extend(pad);
            }
        }
        let inc = std::mem::take(&mut self.included_checks);
        self.node_included.insert(node.index(), inc);
        self.assignment_criteria(node, assigned, &where_)?;
        self.place_assignments(node);
        self.check_rest(node, &where_)?;
        check_tail(node, &where_, &self.recs)?;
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
    /// Unsupported, if one assigns an argument that isn't visible.
    fn assigned(
        &self,
        mc: &x::MetaCommandType,
        scope: &ArgScope<'a>,
        inherited: Assigned,
        where_: &str,
    ) -> Result<Assigned> {
        let mut out = inherited;
        for asg in mc
            .base_meta_command
            .iter()
            .flat_map(|b| b.argument_assignment_list.iter())
            .flat_map(|l| l.argument_assignment.iter())
        {
            let name = &asg.argument_name;
            let Some((owner, _)) = scope.get(name) else {
                return invalid(format!(
                    "{where_}: assignment to unknown argument {}",
                    crate::pyfmt::repr(name)
                ));
            };
            let akey = format!("{}#{name}", qname(owner));
            let value = asg.argument_value.clone();
            match out.iter_mut().find(|(k, _, _)| *k == akey) {
                Some(e) => *e = (akey, name.clone(), value),
                None => out.push((akey, name.clone(), value)),
            }
        }
        Ok(out)
    }

    /// Makes the criteria of a meta-command's argument assignments, once
    /// its entries are compiled: on the value its bases encode, for
    /// choosing it, and on the last value it encodes, for checking it. An
    /// assignment to an argument it doesn't encode has none.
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
        let after = node.scope(&self.recs);
        let mut a = Assign {
            before: before
                .iter()
                .map(|l| l.get(&self.recs).key.clone())
                .collect(),
            rc: node.get(&self.recs).criteria.clone(),
            ..Assign::default()
        };
        for (akey, name, value) in &assigned {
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
                    name,
                    value,
                    where_,
                    &mut self.recs,
                    ValueRules {
                        leap: &self.leap,
                        resolve: &self.resolve,
                    },
                )?;
                let out = if gate { &mut a.gate } else { &mut a.own };
                out.insert(akey.clone(), c);
            }
        }
        a.assigned = assigned;
        self.node_assign.insert(node.index(), a);
        Ok(())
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
                a.assigned
                    .iter()
                    .find(|(k, _, _)| k == akey)
                    .map(|(_, _, v)| v.clone())
            })
        };
        let Some(mine) = value(node) else {
            return false;
        };
        node.descendants(&self.recs)
            .iter()
            .all(|d| value(d).as_ref() == Some(&mine))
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
    pub fn place_assignments(&mut self, node: &Shared<Node>) {
        let Some(a) = self.node_assign.get(&node.index()) else {
            return;
        };
        let chain = node.chain(&self.recs);
        let abstract_ = node.get(&self.recs).abstract_;
        let mut gate = Vec::new();
        let mut own = Vec::new();
        for (akey, _, _) in &a.assigned {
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

    /// Makes ahead, under `--resolve-open forward-condition:given-value`,
    /// the Local of each argument entry that an IncludeCondition before it
    /// may compare (contradictory 79): the first entry of each argument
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
        if !self.resolve.is("forward-condition", "given-value") {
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
        stack: &[Key],
    ) -> Result<Vec<Item>> {
        let ak = |n: &str| arg_key_of(scope, n, where_);
        let arg_key: ArgKey<'_> = Some(&ak);
        let mut items: Vec<Item> = Vec::new();
        let mut segs = Segs::default();
        let cs: Vec<(SegRef<'a>, bool)> = entries
            .iter()
            .filter_map(|en| match en.kind {
                Kind::Seg(
                    e @ (SegRef::Container(_) | SegRef::AContainer(_)),
                ) => Some((e, en.cond.is_some())),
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
        for (i, en) in entries.iter().enumerate() {
            let entry_fills = self.tail_fills.len();
            let cond = match en.cond {
                Some(c) => {
                    // An argument whose entry comes later (contradictory
                    // 79), which given-value reads.
                    self.later_args = later_args(entries, i, &ahead, &ak);
                    // One on a parameter the command doesn't carry before
                    // it is refused as not yet supported (undefined 168).
                    let outer = self.condition.replace(CondOf::Named {
                        what: format!(
                            "{}: its IncludeCondition",
                            entry_text(i + 1, en.name, None)
                        ),
                    });
                    let got = self.match_(c, path, values, where_, arg_key);
                    self.condition = outer;
                    self.later_args.clear();
                    Some(got?)
                }
                None => None,
            };
            let forward = cond.as_ref().is_some_and(|c| {
                c.iter()
                    .flat_map(|t| t.locals(&self.recs))
                    .any(|l| ahead.values().any(|a| a.same(&l)))
            });
            let loc =
                self.location(en.loc, start, path, values, where_, arg_key)?;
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
                        cond.is_some(),
                        values,
                        arg_key,
                    )?;
                    let mut after = Vec::new();
                    if let Some(es) = es {
                        let bits = self.segment_bits(seg, path, where_)?;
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
                    let local = if let Some(l) = ahead.remove(&i) {
                        // Made ahead, for a condition before it.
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
            self.tc_conditional = outer;
            let refuse = self.resolve.is("overlap", "runtime-error");
            let after = self.resolve.is("next-self-sized", "after-previous");
            Self::next_seek(
                &mut items,
                &mut out,
                where_,
                refuse,
                after,
                cond.is_some(),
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
        let (chain, command_base) =
            self.include_chain(ckey, stack, where_, true)?;
        let mut inner: Vec<Item> = Vec::new();
        if let Some(bc) = command_base {
            // Under command-container-extend:own-arguments (contradictory
            // 23), the meta-command's container its root extends comes
            // first, its entries holding the command's own arguments.
            let owner = self.mc_containers.get(&bc).unwrap().clone();
            let reading = "command-container-extend:own-arguments";
            inner.extend(self.foreign_include(
                &owner, scope, where_, values, stack, reading,
            )?);
        }
        let (cpath, inc) = self.tc_containers.get(ckey).unwrap().clone();
        let be = inc.binary_encoding.as_ref();
        let what = format!("{where_}: container {}", qname(ckey));
        let inherits =
            inherits_entries(&chain) || holds_entries(&inner, &self.recs);
        if !base {
            self.derived_check_span(be, inherits, &what)?;
        }
        // Under derived-transform-span:own-entries its transform covers its
        // own entries only, as one a command extends always does
        // (undefined 160).
        let own = self.own_transform(be, inherits, false, !base, &what)?;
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
            if own && i + 1 == chain.len() {
                inner.extend(self.own_entries_transformed(
                    &entries, kbe, scope, kpath, where_, values, &st, key,
                )?);
            } else {
                inner.extend(self.tc_items(
                    &entries, kbe, scope, kpath, where_, values, m, &st,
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
        let mut out = self.pad_and_wrap(
            if own { None } else { be },
            inner,
            m,
            where_,
            values,
            &cpath,
            ckey,
            before,
            &ak,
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

    /// Finishes a container a command includes or extends: a Mark at its
    /// start, its items, padding up to its size, and all of it in a
    /// Transform if it has transform algorithms.
    ///
    /// # Arguments
    ///
    /// * `be`     - The container's BinaryEncoding.
    /// * `inner`  - Its items.
    /// * `m`      - The id of the Mark at its start.
    /// * `where_` - What the command is, for error messages.
    /// * `values` - The values encoded by its end.
    /// * `path`   - The key of the SpaceSystem it is in.
    /// * `key`    - The container's key, or its meta-command's.
    /// * `start`  - How many of `values` were encoded before it.
    /// * `ak`     - Finds an argument its transform names.
    ///
    /// # Returns
    ///
    /// The items.
    ///
    /// # Errors
    ///
    /// As [`Compiler::tc_size_pad`] and [`Compiler::wrap_transform`].
    #[allow(clippy::too_many_arguments)] // a command's parts and context
    fn pad_and_wrap(
        &mut self,
        be: Bin<'a>,
        inner: Vec<Item>,
        m: i64,
        where_: &str,
        values: &[Shared<Local>],
        path: &Key,
        key: &Key,
        start: usize,
        ak: &dyn Fn(&str) -> Result<String>,
    ) -> Result<Vec<Item>> {
        let pad = self.tc_size_pad(be, &inner, m, where_, values, path)?;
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
        mine.extend(
            self.tc_items(entries, be, scope, path, where_, values, mk, stack)?,
        );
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
    /// Invalid, if the reference names nothing; Unsupported, if its
    /// criteria have a NextContainer, which orders packets in a stream,
    /// a commanding system's work (contradictory 18).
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
    /// Unsupported, if it does under `command-base-other:reject`;
    /// Invalid, if a reference names nothing.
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
            Some(k) => !self.extends_base_container(&k, base)?,
            None => true,
        };
        if other && self.resolve.is("command-base-other", "reject") {
            return crate::resolve::rejected(
                "command-base-other",
                what,
                &format!(
                    "it extends {}, which isn't the CommandContainer of its \
                     BaseMetaCommand {}; XTCE's documents disagree on \
                     whether it may, and don't say whether the \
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
        if bkey.is_some() && cc.base_container.is_none() {
            // Read as the meta-command's own packet is (contradictory 25).
            match self.resolve.get("command-container-base") {
                "reject" => {
                    return crate::resolve::rejected(
                        "command-container-base",
                        &what,
                        COMMAND_BASE_WHY,
                    )
                }
                "no-extend" => bkey = None,
                _ => {}
            }
        }
        match (self.cc_base(cc, &path, &what)?, &bkey) {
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
                // Under command-container-base:extend, its BaseMetaCommand's.
                inner.extend(
                    self.mc_include(bk, where_, values, &stack, false)?,
                );
            }
            (CcBase::Command(bc), None) => inner.extend(
                self.foreign_base(&bc, &scope, where_, &what, values, &stack)?,
            ),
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
        self.cc_unsupported(cc, where_)?;
        // A meta-command's container that a ContainerRefEntry includes may
        // have its transform cover the whole of it; its BaseMetaCommand's,
        // inherited, covers its own entries only (undefined 160).
        let inherits = holds_entries(&inner, &self.recs);
        if assign {
            self.derived_check_span(be, inherits, &what)?;
        }
        let own = self.own_transform(be, inherits, false, assign, &what)?;
        let entries = tc_entries(cc);
        let mid = values.len();
        if own {
            inner.extend(self.own_entries_transformed(
                &entries, be, &scope, &path, where_, values, &stack, key,
            )?);
        } else {
            inner.extend(self.tc_items(
                &entries, be, &scope, &path, where_, values, m, &stack,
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
            },
        )?);
        let mut out = self.pad_and_wrap(
            if own { None } else { be },
            inner,
            m,
            where_,
            values,
            &path,
            key,
            start,
            &ak,
        )?;
        if assign {
            // A container a command includes: its checks cover it.
            out.extend(self.command_checks(be, &path, key, m, values, where_)?);
        }
        Ok(out)
    }

    /// Gives the items for the CommandContainer of another meta-command
    /// that a meta-command's CommandContainer extends without inheriting
    /// from it, where `--resolve-open foreign-command-container` lets it
    /// (undefined 73).
    ///
    /// # Arguments
    ///
    /// * `bc`     - The other container's key in `mc_containers`.
    /// * `scope`  - The extending meta-command's arguments.
    /// * `where_` - What extends it, for error messages.
    /// * `what`   - The extending CommandContainer, for error messages.
    /// * `values` - The values encoded so far; grows as entries are added.
    /// * `stack`  - As [`Compiler::foreign_include`] takes it.
    ///
    /// # Returns
    ///
    /// The items, as [`Compiler::foreign_include`] gives them.
    ///
    /// # Errors
    ///
    /// Unsupported, under `foreign-command-container:reject`; otherwise as
    /// [`Compiler::foreign_include`].
    fn foreign_base(
        &mut self,
        bc: &Key,
        scope: &ArgScope<'a>,
        where_: &str,
        what: &str,
        values: &mut Vec<Shared<Local>>,
        stack: &[Key],
    ) -> Result<Vec<Item>> {
        let owner = self.mc_containers.get(bc).unwrap().clone();
        if self.resolve.is("foreign-command-container", "reject") {
            return crate::resolve::rejected(
                "foreign-command-container",
                what,
                &format!(
                    "it extends {}, the CommandContainer of meta-command {}, \
                     which isn't its BaseMetaCommand, and XTCE doesn't say \
                     whose arguments that container's ArgumentRefEntry \
                     elements then hold (undefined 73)",
                    qname(bc),
                    qname(&owner)
                ),
            );
        }
        let reading = "foreign-command-container:own-arguments";
        self.foreign_include(&owner, scope, where_, values, stack, reading)
    }

    /// Gives the items for the CommandContainer of another meta-command
    /// that a meta-command's CommandContainer extends without inheriting
    /// from it, as `--resolve-open foreign-command-container:own-arguments`
    /// reads it (undefined 73), or that a CommandContainerSet container a
    /// command includes or extends extends, as
    /// `command-container-extend:own-arguments` reads it (contradictory
    /// 23): its entries hold the command's arguments of the same names.
    /// What it extends in turn is included as `foreign-command-container`
    /// says; its RestrictionCriteria are asserted, and it is padded to its
    /// size and transformed, as an included container is.
    ///
    /// # Arguments
    ///
    /// * `owner`   - The key of the meta-command whose container it is.
    /// * `scope`   - The command's arguments.
    /// * `where_`  - What extends it, for error messages.
    /// * `values`  - The values encoded so far; grows as entries are
    ///               added.
    /// * `stack`   - The keys of the meta-commands whose containers are
    ///               being included, each after `meta-command`, to find
    ///               loops.
    /// * `reading` - The `--resolve-open` reading that lets it be
    ///               extended, for error messages.
    ///
    /// # Returns
    ///
    /// The items, starting with a Mark and in a Transform if the container
    /// has transform algorithms.
    ///
    /// # Errors
    ///
    /// Invalid, if an entry names an argument the extending meta-command
    /// hasn't; Unsupported, if the meta-command has a BaseMetaCommand,
    /// whose assignments the reading doesn't place, or its container has
    /// ErrorDetectCorrect; Cycle, if it extends itself.
    #[allow(clippy::too_many_arguments)] // a command's parts and context
    fn foreign_include(
        &mut self,
        owner: &Key,
        scope: &ArgScope<'a>,
        where_: &str,
        values: &mut Vec<Shared<Local>>,
        stack: &[Key],
        reading: &str,
    ) -> Result<Vec<Item>> {
        let stack = self.enter_command(owner, stack, where_, "extends")?;
        let (path, mc) = self.mcs.get(owner).unwrap().clone();
        let what = format!(
            "{where_}: the CommandContainer of {}, which it extends",
            qname(owner)
        );
        let Some(cc) = &mc.command_container else {
            return invalid(format!("{what}: it has none"));
        };
        if mc.base_meta_command.is_some() {
            return unsupported(format!(
                "{what}: {} has a BaseMetaCommand, whose container and \
                 argument assignments \x02--resolve-open {reading} doesn't say \
                 how to take; extend a meta-command without one",
                qname(owner)
            ));
        }
        let be = cc.binary_encoding.as_ref();
        if !edc_items(be).is_empty() {
            return base_check_transform(
                where_,
                &format!("the CommandContainer of {}", qname(owner)),
                "ErrorDetectCorrect",
            );
        }
        let ak = |n: &str| arg_key_of(scope, n, where_);
        let m = self.next_id();
        let start = values.len();
        let mut inner: Vec<Item> = Vec::new();
        match self.cc_base(cc, &path, &what)? {
            CcBase::Shared(sh) => inner.extend(
                self.tc_include(&sh, scope, where_, values, &stack, true)?,
            ),
            CcBase::Command(bc) => inner.extend(
                self.foreign_base(&bc, scope, where_, &what, values, &stack)?,
            ),
            CcBase::None => {}
        }
        inner.extend(self.asserted_criteria(
            cc_criteria(cc),
            &path,
            values,
            where_,
            &ak,
            owner,
            true,
        )?);
        self.cc_unsupported(cc, where_)?;
        // Extended, not included: its transform covers its own entries
        // only (undefined 160).
        let inherits = holds_entries(&inner, &self.recs);
        let own = self.own_transform(be, inherits, false, false, &what)?;
        let entries = tc_entries(cc);
        if own {
            inner.extend(self.own_entries_transformed(
                &entries, be, scope, &path, &what, values, &stack, owner,
            )?);
        } else {
            inner.extend(self.tc_items(
                &entries, be, scope, &path, &what, values, m, &stack,
            )?);
        }
        self.pad_and_wrap(
            if own { None } else { be },
            inner,
            m,
            where_,
            values,
            &path,
            owner,
            start,
            &ak,
        )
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
        &self,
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
        // --resolve-open repeated-check says (undefined 31).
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
        if 8 * (bytes.len() as i64) < bits
            && self.resolve.is("fixed-value-short", "reject")
        {
            return crate::resolve::rejected(
                "fixed-value-short",
                where_,
                &format!(
                    "FixedValueEntry {} has fewer than its {bits} bits, and \
                     XTCE doesn't say what fills the rest (ambiguous 3)",
                    e.binary_value
                ),
            );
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
        || (c.op == "==" && c.path.is_empty() && c.other.is_none() && !c.raw)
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
pub fn asserted(
    terms: Vec<Term>,
    container: String,
    in_commands: bool,
    recs: &Records,
) -> Vec<Item> {
    let fixes = |t: &Term| match t {
        Term::Criterion(c) => {
            let c = c.get(recs);
            c.op == "==" && c.path.is_empty() && c.other.is_none()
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
