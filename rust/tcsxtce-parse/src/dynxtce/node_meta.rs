//! What a mission's documents say of its containers and meta-commands
//! beyond how their packets are laid out: the checks a container's
//! BinaryEncoding gives in its ErrorDetectCorrect, and the values that the
//! ArgumentAssignments of a meta-command's included containers assign.
//!
//! Each is resolved when the mission is read -- the schema's defaults
//! filled in, the slots found -- and kept in tables, so asking allocates
//! nothing.

use super::{
    copy_name, expand, is_container_copies, step_text, Mission, NodeEntry,
    NodeId, SlotId, Step,
};
use crate::compile::{qname, Compiler};
use crate::generated as x;
use crate::model::{Encoding, Item, Key, Records, Require, Term};

/// The kind of a check, as the element of ErrorDetectCorrectType that
/// gives it is named (XTCE 1.3 schema, ErrorDetectCorrectType).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CheckAlgorithm {
    /// A Checksum, with its `name` attribute as the schema spells it,
    /// such as `sum8`, `fletcher16` or `custom`.
    Checksum(&'static str),
    /// A CRC: a cyclic redundancy check.
    Crc,
    /// An XOR: an exclusive-or of the bytes covered.
    Xor,
    /// A Parity.
    Parity,
}

impl CheckAlgorithm {
    /// Gives the name of the element of ErrorDetectCorrectType that gives
    /// the check, as the schema spells it.
    ///
    /// # Returns
    ///
    /// `Checksum`, `CRC`, `XOR` or `Parity`.
    pub fn element(&self) -> &'static str {
        match self {
            Self::Checksum(_) => "Checksum",
            Self::Crc => "CRC",
            Self::Xor => "XOR",
            Self::Parity => "Parity",
        }
    }
}

/// Where the bits a check covers are counted from, as the schema's
/// ReferencePointType names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum ReferencePoint {
    /// `start`: from the start of the container, the schema's default.
    #[default]
    Start,
    /// `end`: from the end of the container.
    End,
}

impl ReferencePoint {
    /// Gives the value as the schema spells it.
    ///
    /// # Returns
    ///
    /// `start` or `end`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
        }
    }
}

/// One check of a container's BinaryEncoding, an item of its
/// ErrorDetectCorrect, as the document writes it with the schema's
/// defaults filled in. It is given whether or not tcs-xtce computes and
/// verifies it: under `--resolve-open check-location:ignore` a check
/// whose parameterRef is left out is kept here, only unused (undefined
/// 104).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckInfo {
    /// Its kind, and a Checksum's name.
    pub algorithm: CheckAlgorithm,
    /// Its `reference` attribute: where the bits it covers are counted
    /// from; `start` when left out.
    pub reference: ReferencePoint,
    /// A CRC's `reflectData` attribute, `false` when left out; `None` for
    /// another kind of check, which has none.
    pub reflect_data: Option<bool>,
    /// A CRC's `reflectRemainder` attribute, `false` when left out; `None`
    /// for another kind of check, which has none.
    pub reflect_remainder: Option<bool>,
    /// The slot of the parameter its `parameterRef` names, which holds
    /// the value it computes; `None` where the check names none, or the
    /// parameter has no single slot.
    pub parameter: Option<SlotId>,
}

/// Who sets the value an ArgumentAssignment of an included container
/// assigns, as `--resolve-open included-assignment` reads it (undefined
/// 39).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SetBy {
    /// The application: the value is a field it sets, which encoding
    /// checks against the value assigned (`checked`, in a conditional or
    /// repeated copy).
    Application,
    /// The codec: encoding writes the value assigned and decoding checks
    /// it, and it has no slot (`fixed`, and `checked` in a plain copy).
    Codec,
}

impl SetBy {
    /// Gives the name the run-time API's other languages give the value.
    ///
    /// # Returns
    ///
    /// `application` or `codec`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Application => "application",
            Self::Codec => "codec",
        }
    }
}

/// The value an ArgumentAssignment assigns in one copy of a container
/// that a meta-command includes: the assignment of the BaseMetaCommand of
/// the meta-command whose CommandContainer is included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncludedAssignment {
    /// The argument's name through the includes that copy it, as error
    /// messages name it, such as `LimitsContainer[1].LimitKind`.
    pub argument: String,
    /// The qualified name of the meta-command whose CommandContainer is
    /// included, which the assignment holds for.
    pub by: String,
    /// The argumentValue, as the document writes it.
    pub value: String,
    /// Who sets the value.
    pub set_by: SetBy,
    /// The slot the application sets, for [`SetBy::Application`]; `None`
    /// for [`SetBy::Codec`], or where the argument has no single slot.
    pub slot: Option<SlotId>,
}

/// Gives the BinaryEncoding of a node's own container, with the key of
/// the SpaceSystem the container is written in.
///
/// # Arguments
///
/// * `c` - The parser, with its tables.
/// * `n` - The node.
///
/// # Returns
///
/// The SpaceSystem's key and the BinaryEncoding, if the container gives
/// one; `None` for a Message, which has no container of its own.
fn own_encoding<'a>(
    c: &Compiler<'a>,
    n: &NodeEntry,
) -> Option<(Key, &'a x::ContainerBinaryDataEncodingType)> {
    if n.message {
        return None;
    }
    if n.command {
        let (path, mc) = c.mcs.get(&n.key)?;
        let be = mc.command_container.as_ref()?.binary_encoding.as_ref()?;
        return Some((path.clone(), be));
    }
    let (path, sc) = c
        .containers
        .get(&n.key)
        .or_else(|| c.tc_containers.get(&n.key))?;
    Some((path.clone(), sc.binary_encoding.as_ref()?))
}

impl Mission {
    /// Finds each node's checks, as the document writes them, for
    /// [`Mission::container_checks`].
    ///
    /// # Arguments
    ///
    /// * `c` - The parser the mission was read with, with its tables.
    pub(crate) fn find_checks(&mut self, c: &Compiler<'_>) {
        use x::ErrorDetectCorrectChoice as E;
        let mut all = Vec::with_capacity(self.nodes.len());
        for n in &self.nodes {
            let Some((space, be)) = own_encoding(c, n) else {
                all.push(Vec::new());
                continue;
            };
            let edc = be
                .error_detect_correct
                .as_ref()
                .map(|e| e.items.as_slice())
                .unwrap_or_default();
            let mut checks = Vec::with_capacity(edc.len());
            for item in edc {
                let (algorithm, reference, reflect, pref) = match item {
                    E::Checksum(v) => (
                        CheckAlgorithm::Checksum(v.name.as_str()),
                        v.reference,
                        None,
                        &v.parameter_ref,
                    ),
                    E::CRC(v) => (
                        CheckAlgorithm::Crc,
                        v.reference,
                        Some((
                            v.reflect_data.unwrap_or(false),
                            v.reflect_remainder.unwrap_or(false),
                        )),
                        &v.parameter_ref,
                    ),
                    E::XOR(v) => (
                        CheckAlgorithm::Xor,
                        v.reference,
                        None,
                        &v.parameter_ref,
                    ),
                    E::Parity(v) => (
                        CheckAlgorithm::Parity,
                        v.reference,
                        None,
                        &v.parameter_ref,
                    ),
                };
                let parameter = pref.as_deref().and_then(|r| {
                    let key = c.resolve_param(r, &space).ok()?;
                    match self.owner_slots.get(qname(&key).as_str()) {
                        Some(&(first, 1)) => Some(SlotId {
                            mission: self.id,
                            index: first,
                        }),
                        _ => None,
                    }
                });
                checks.push(CheckInfo {
                    algorithm,
                    reference: match reference.unwrap_or_default() {
                        x::ReferencePointType::Start => ReferencePoint::Start,
                        x::ReferencePointType::End => ReferencePoint::End,
                    },
                    reflect_data: reflect.map(|r| r.0),
                    reflect_remainder: reflect.map(|r| r.1),
                    parameter,
                });
            }
            all.push(checks);
        }
        self.checks = all;
    }
}

/// What one ArgumentAssignment assigns to a member of a repeated
/// container's copies.
struct MemberAssignment {
    /// The member's steps within one copy: the includes that copy it
    /// there, then its name.
    tail: Vec<Step>,
    /// The qualified name of the meta-command whose assignment it is.
    by: String,
    /// The argumentValue, as written.
    value: String,
    /// Who sets it.
    set_by: SetBy,
}

/// Lists the ArgumentAssignments that assign members of a repeated
/// container's copies, in the order of the members.
///
/// # Arguments
///
/// * `agg`  - The aggregate type of one copy.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// Each assignment, with its member's steps within a copy.
fn member_assignments(
    agg: &crate::model::AggregateEnc,
    recs: &Records,
) -> Vec<MemberAssignment> {
    let mut out = Vec::new();
    for m in &agg.members {
        let mut tail = Vec::new();
        for (c, k) in &m.copy {
            tail.push(Step::Name(c.clone()));
            tail.push(Step::Index(*k));
        }
        tail.push(Step::Name(m.name.clone()));
        // Under included-assignment:fixed: the codec writes it.
        if let Some(f) = &m.fixed {
            if let Some(value) = f.check.assigned.first() {
                out.push(MemberAssignment {
                    tail,
                    by: f.check.container.clone(),
                    value: value.clone(),
                    set_by: SetBy::Codec,
                });
            }
            continue;
        }
        // Otherwise a criterion on the copy checks the member.
        for r in agg.checks.iter().filter(|r| !r.assigned.is_empty()) {
            for (t, value) in r.criteria.iter().zip(&r.assigned) {
                let Term::Criterion(c) = t else {
                    continue;
                };
                let c = c.get(recs);
                let on_member = matches!(
                    c.path.as_slice(),
                    [crate::model::PathStep::Field(f)] if *f == m.ident
                );
                if on_member {
                    out.push(MemberAssignment {
                        tail: tail.clone(),
                        by: r.container.clone(),
                        value: value.clone(),
                        set_by: SetBy::Application,
                    });
                }
            }
        }
    }
    out
}

/// Says whether a Require is made from ArgumentAssignments.
///
/// # Arguments
///
/// * `r` - The Require.
///
/// # Returns
///
/// Whether it is.
fn is_assignment(r: &Require) -> bool {
    !r.assigned.is_empty()
}

impl Mission {
    /// Finds the values each node's included containers'
    /// ArgumentAssignments assign, in the order of the node's entries,
    /// for [`Mission::included_assignments`].
    pub(crate) fn find_included(&mut self) {
        let model = self.model.clone();
        let recs = &model.recs;
        let fixed = self.resolve.is("included-assignment", "fixed");
        let mut all = Vec::with_capacity(self.nodes.len());
        for (ni, n) in self.nodes.iter().enumerate() {
            let node = NodeId {
                mission: self.id,
                index: ni,
            };
            let mut out = Vec::new();
            let items = crate::model::walk(&n.node.all_items(recs), true, recs);
            for it in &items {
                match it {
                    Item::Require(r) if is_assignment(r) => {
                        for (t, value) in r.criteria.iter().zip(&r.assigned) {
                            // An assignment to parts of an argument makes
                            // an AllOf of comparisons of its parts.
                            let Some(c) = t.all_criteria(recs).first().copied()
                            else {
                                continue;
                            };
                            let l = c.get(recs).local.get(recs);
                            let argument =
                                copy_name(l).unwrap_or_else(|| l.name.clone());
                            // As the packet's fixed values are found
                            // (compile/mission.rs, fixed_of): a plain
                            // copy's always, a conditional one's under
                            // fixed alone.
                            let set_by = if fixed || !l.optional || l.computed()
                            {
                                SetBy::Codec
                            } else {
                                SetBy::Application
                            };
                            let slot = match set_by {
                                SetBy::Application => {
                                    self.entry(node, &argument).ok()
                                }
                                SetBy::Codec => None,
                            };
                            out.push(IncludedAssignment {
                                argument,
                                by: r.container.clone(),
                                value: value.clone(),
                                set_by,
                                slot,
                            });
                        }
                    }
                    Item::Value(v) => {
                        let l = v.local.get(recs);
                        if !is_container_copies(l.vt()) {
                            continue;
                        }
                        let Encoding::Array(a) = &l.vt().enc else {
                            continue;
                        };
                        let Encoding::Aggregate(agg) = &a.elem.enc else {
                            continue;
                        };
                        let assigned = member_assignments(agg, recs);
                        if assigned.is_empty() {
                            continue;
                        }
                        let mut entries = Vec::new();
                        if expand("", &[], l.vt(), None, true, &mut entries)
                            .is_err()
                        {
                            continue;
                        }
                        for e in &entries {
                            for ma in &assigned {
                                if !e.steps.ends_with(&ma.tail) {
                                    continue;
                                }
                                let steps: String =
                                    e.steps.iter().map(step_text).collect();
                                let argument = format!("{}{steps}", l.name);
                                // The copies' own slots, not those a
                                // lookup of the name may find: a plain
                                // copy of the container can have it too.
                                let slot = match ma.set_by {
                                    SetBy::Application => self
                                        .entry_by_id
                                        .get(&l.id)
                                        .and_then(|&o| {
                                            self.slot(
                                                &self.entries[o],
                                                &e.steps,
                                                "entry",
                                                &argument,
                                            )
                                            .ok()
                                        }),
                                    SetBy::Codec => None,
                                };
                                out.push(IncludedAssignment {
                                    argument,
                                    by: ma.by.clone(),
                                    value: ma.value.clone(),
                                    set_by: ma.set_by,
                                    slot,
                                });
                            }
                        }
                    }
                    _ => {}
                }
            }
            all.push(out);
        }
        self.included = all;
    }

    /// Gives the checks a container's BinaryEncoding gives in its
    /// ErrorDetectCorrect, as the document writes them with the schema's
    /// defaults filled in: those of the container itself, or of a
    /// meta-command's CommandContainer, not those of its bases or of the
    /// containers it includes. A check is given under every reading of
    /// `--resolve-open check-location`, as written, though under `ignore`
    /// one whose parameterRef is left out is neither computed nor
    /// verified (undefined 104). It doesn't allocate.
    ///
    /// # Arguments
    ///
    /// * `node` - The container's or meta-command's handle, which must be
    ///            this mission's.
    ///
    /// # Returns
    ///
    /// The checks, in document order; none for a container that gives
    /// none, or a Message.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn container_checks(&self, node: NodeId) -> &[CheckInfo] {
        assert_eq!(node.mission, self.id, "a NodeId of another mission");
        &self.checks[node.index]
    }

    /// Gives the values that the ArgumentAssignments of the containers a
    /// meta-command includes assign, one for each copy of each argument
    /// assigned, in the order of the meta-command's entries, as
    /// `--resolve-open included-assignment` reads them (undefined 39):
    /// under `checked`, a value in a conditional or repeated copy is a
    /// field the application sets, which encoding checks against the
    /// value; under `fixed`, and in a plain copy under `checked`, the
    /// codec writes it and it has no slot. Under `reject` a meta-command
    /// that has such a value in a conditional or repeated copy is refused.
    /// It doesn't allocate.
    ///
    /// # Arguments
    ///
    /// * `node` - The meta-command's handle, which must be this mission's.
    ///
    /// # Returns
    ///
    /// The values; none for a container, or a meta-command that includes
    /// no container whose meta-command assigns any.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn included_assignments(&self, node: NodeId) -> &[IncludedAssignment] {
        assert_eq!(node.mission, self.id, "a NodeId of another mission");
        &self.included[node.index]
    }
}
