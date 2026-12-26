//! What a mission's documents say of its containers and meta-commands
//! beyond how their packets are laid out, as data, for C: the
//! `xtce_dyn_container_check` functions, over
//! [`Mission::container_checks`], and the `xtce_dyn_included_assignment`
//! functions, over [`Mission::included_assignments`].
//!
//! They follow the pattern of the commanding data: a `_count` function
//! giving how many there are, a function filling a struct the caller
//! gives with one's numbers, and a `_text` function writing one of its
//! texts, which an `XTCE_DYN_TEXT_` code names, into the caller's buffer,
//! as `snprintf` does. Nothing allocates: each call reads what the
//! mission resolved when it was read.
//!
//! [`Mission::container_checks`]:
//!     tcsxtce_parse::dynxtce::Mission::container_checks
//! [`Mission::included_assignments`]:
//!     tcsxtce_parse::dynxtce::Mission::included_assignments

use safer_ffi::prelude::*;
use tcsxtce_parse::dynxtce::{
    CheckAlgorithm, CheckInfo, IncludedAssignment, ReferencePoint, SetBy,
};

use super::commanding::{answer, give, write_text};
use super::{
    c_slot, fail, node, xtce_dyn_mission, xtce_dyn_node, xtce_dyn_result,
    xtce_dyn_slot, xtce_dyn_text, FOREIGN, XTCE_DYN_ERROR_NO_CHECK,
    XTCE_DYN_ERROR_NO_INCLUDED_ASSIGNMENT, XTCE_DYN_ERROR_NO_TEXT,
    XTCE_DYN_ERROR_UNKNOWN, XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_STATUS_INTERNAL,
    XTCE_DYN_TEXT_ARGUMENT, XTCE_DYN_TEXT_BY, XTCE_DYN_TEXT_NAME,
    XTCE_DYN_TEXT_VALUE,
};

/// The kind of a container's check: one of the `XTCE_DYN_EDC_`
/// constants, in the schema's order of ErrorDetectCorrectType's
/// elements.
pub type xtce_dyn_edc_algorithm = i32;

/// A Checksum, whose `name` `XTCE_DYN_TEXT_NAME` writes.
pub const XTCE_DYN_EDC_CHECKSUM: xtce_dyn_edc_algorithm = 0;
/// A CRC.
pub const XTCE_DYN_EDC_CRC: xtce_dyn_edc_algorithm = 1;
/// An XOR.
pub const XTCE_DYN_EDC_XOR: xtce_dyn_edc_algorithm = 2;
/// A Parity.
pub const XTCE_DYN_EDC_PARITY: xtce_dyn_edc_algorithm = 3;

/// Where the bits a check covers are counted from: one of the
/// `XTCE_DYN_REFERENCE_` constants, in the schema's order of
/// ReferencePointType's values.
pub type xtce_dyn_reference = i32;

/// `start`, the schema's default.
pub const XTCE_DYN_REFERENCE_START: xtce_dyn_reference = 0;
/// `end`.
pub const XTCE_DYN_REFERENCE_END: xtce_dyn_reference = 1;

/// Who sets the value an ArgumentAssignment of an included container
/// assigns: one of the `XTCE_DYN_SET_BY_` constants.
pub type xtce_dyn_set_by = i32;

/// The application: a field it sets, which encoding checks against the
/// value assigned.
pub const XTCE_DYN_SET_BY_APPLICATION: xtce_dyn_set_by = 0;
/// The codec: encoding writes the value assigned and decoding checks it,
/// and it has no slot.
pub const XTCE_DYN_SET_BY_CODEC: xtce_dyn_set_by = 1;

/// One check of a container's BinaryEncoding, as the document writes it
/// with the schema's defaults filled in: its numbers. A Checksum's name is
/// written by `xtce_dyn_container_check_text`.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_dyn_container_check_info {
    /// Its kind: an `XTCE_DYN_EDC_` code.
    pub algorithm: xtce_dyn_edc_algorithm,
    /// Its `reference`: an `XTCE_DYN_REFERENCE_` code,
    /// `XTCE_DYN_REFERENCE_START` when not given.
    pub reference: xtce_dyn_reference,
    /// Whether it has `reflectData` and `reflectRemainder`: true for a
    /// CRC alone.
    pub has_reflect: bool,
    /// A CRC's `reflectData`: false when not given, or for another kind.
    pub reflect_data: bool,
    /// A CRC's `reflectRemainder`: false when not given, or for another
    /// kind.
    pub reflect_remainder: bool,
    /// Whether `parameter` is a slot: false where the check has no
    /// `parameterRef`, or its parameter has no single slot.
    pub has_parameter: bool,
    /// The slot of the parameter its `parameterRef` names, where
    /// `has_parameter` is true.
    pub parameter: xtce_dyn_slot,
}

/// The value an ArgumentAssignment of a container a meta-command includes
/// assigns in one copy of the container: its numbers. Its texts are
/// written by `xtce_dyn_included_assignment_text`.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_dyn_included_assignment_info {
    /// Who sets it: an `XTCE_DYN_SET_BY_` code.
    pub set_by: xtce_dyn_set_by,
    /// Whether `slot` is a slot: true for `XTCE_DYN_SET_BY_APPLICATION`,
    /// unless the argument has no single slot.
    pub has_slot: bool,
    /// The slot the application sets, where `has_slot` is true.
    pub slot: xtce_dyn_slot,
}

/// A text that what was asked about doesn't have.
const NO_TEXT: xtce_dyn_result =
    fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NO_TEXT);

/// A value of a kind this interface doesn't know, from a newer codec
/// library than it was built for.
const UNKNOWN: xtce_dyn_result =
    fail(XTCE_DYN_STATUS_INTERNAL, XTCE_DYN_ERROR_UNKNOWN);

/// The handle of no slot, where a struct's `has_` member says it has none.
const NO_SLOT: xtce_dyn_slot = xtce_dyn_slot {
    mission: 0,
    index: 0,
};

/// Finds one of a container's checks.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The container or meta-command.
/// * `i` - The check's place.
///
/// # Returns
///
/// The check.
///
/// # Errors
///
/// `FOREIGN` for a handle that isn't the mission's;
/// `XTCE_DYN_ERROR_NO_CHECK` past the last.
fn check_at(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
) -> Result<&CheckInfo, xtce_dyn_result> {
    let n = node(&m.m, h).ok_or(FOREIGN)?;
    m.m.container_checks(n)
        .get(i)
        .ok_or(fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NO_CHECK))
}

/// Gives a check's numbers.
///
/// # Arguments
///
/// * `c` - The check.
///
/// # Returns
///
/// Its numbers.
///
/// # Errors
///
/// `UNKNOWN` for a kind or reference this interface doesn't know.
fn check_info(
    c: &CheckInfo,
) -> Result<xtce_dyn_container_check_info, xtce_dyn_result> {
    let algorithm = match c.algorithm {
        CheckAlgorithm::Checksum(_) => XTCE_DYN_EDC_CHECKSUM,
        CheckAlgorithm::Crc => XTCE_DYN_EDC_CRC,
        CheckAlgorithm::Xor => XTCE_DYN_EDC_XOR,
        CheckAlgorithm::Parity => XTCE_DYN_EDC_PARITY,
        _ => return Err(UNKNOWN),
    };
    let reference = match c.reference {
        ReferencePoint::Start => XTCE_DYN_REFERENCE_START,
        ReferencePoint::End => XTCE_DYN_REFERENCE_END,
        _ => return Err(UNKNOWN),
    };
    Ok(xtce_dyn_container_check_info {
        algorithm,
        reference,
        has_reflect: c.reflect_data.is_some(),
        reflect_data: c.reflect_data.unwrap_or(false),
        reflect_remainder: c.reflect_remainder.unwrap_or(false),
        has_parameter: c.parameter.is_some(),
        parameter: c.parameter.map_or(NO_SLOT, c_slot),
    })
}

/// Gives how many checks a container's BinaryEncoding gives in its
/// ErrorDetectCorrect: those of the container itself, or of a
/// meta-command's CommandContainer, as written, whether or not they are
/// computed and verified (under `--resolve-open check-location:ignore` one
/// with no parameterRef is neither; undefined 104).
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The container or meta-command.
///
/// # Returns
///
/// The count; 0 for a container that gives none, a Message, or a handle
/// that isn't the mission's.
#[ffi_export]
pub fn xtce_dyn_container_check_count(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
) -> usize {
    node(&m.m, h).map_or(0, |n| m.m.container_checks(n).len())
}

/// Gives the numbers of one of a container's checks, in document order,
/// with the schema's defaults filled in.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The container or meta-command.
/// * `i`   - The check's place.
/// * `out` - Where its numbers go, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN` for a
/// handle that isn't the mission's, or with `XTCE_DYN_ERROR_NO_CHECK`
/// past the last; `XTCE_DYN_STATUS_INTERNAL` with
/// `XTCE_DYN_ERROR_UNKNOWN` for a kind of check this interface doesn't
/// know.
#[ffi_export]
pub fn xtce_dyn_container_check(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    out: Option<&mut xtce_dyn_container_check_info>,
) -> xtce_dyn_result {
    answer(check_at(m, h, i).and_then(check_info).map(|c| give(out, c)))
}

/// Writes one of the texts of one of a container's checks.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `h`     - The container or meta-command.
/// * `i`     - The check's place.
/// * `which` - Which text: `XTCE_DYN_TEXT_NAME`, a Checksum's `name` as
///             the schema spells it, such as `sum8`; empty for another
///             kind of check.
/// * `buf`   - Where the text goes.
/// * `len`   - Where the bytes the text takes go, without its NUL, or
///             NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_CHECK`, or `XTCE_DYN_ERROR_NO_TEXT` for a `which`
/// that isn't a check's.
#[ffi_export]
pub fn xtce_dyn_container_check_text(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    which: xtce_dyn_text,
    buf: c_slice::Mut<'_, u8>,
    len: Option<&mut usize>,
) -> xtce_dyn_result {
    let t = check_at(m, h, i).and_then(|c| match which {
        XTCE_DYN_TEXT_NAME => Ok(match c.algorithm {
            CheckAlgorithm::Checksum(name) => name,
            _ => "",
        }),
        _ => Err(NO_TEXT),
    });
    write_text(t, buf, len)
}

/// Finds one of the values a meta-command's included containers'
/// ArgumentAssignments assign.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The meta-command.
/// * `i` - The value's place.
///
/// # Returns
///
/// The value.
///
/// # Errors
///
/// `FOREIGN` for a handle that isn't the mission's;
/// `XTCE_DYN_ERROR_NO_INCLUDED_ASSIGNMENT` past the last.
fn included_at(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
) -> Result<&IncludedAssignment, xtce_dyn_result> {
    let n = node(&m.m, h).ok_or(FOREIGN)?;
    m.m.included_assignments(n).get(i).ok_or(fail(
        XTCE_DYN_STATUS_ARGUMENT,
        XTCE_DYN_ERROR_NO_INCLUDED_ASSIGNMENT,
    ))
}

/// Gives how many values the ArgumentAssignments of the containers a
/// meta-command includes assign: one for each copy of each argument
/// assigned, as `--resolve-open included-assignment` reads them
/// (undefined 39).
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The meta-command.
///
/// # Returns
///
/// The count; 0 for a container, a meta-command that includes no
/// container whose meta-command assigns any, or a handle that isn't the
/// mission's.
#[ffi_export]
pub fn xtce_dyn_included_assignment_count(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
) -> usize {
    node(&m.m, h).map_or(0, |n| m.m.included_assignments(n).len())
}

/// Gives the numbers of one of the values a meta-command's included
/// containers' ArgumentAssignments assign, in the order of its entries:
/// under `included-assignment:checked`, one in a conditional or repeated
/// copy is set by the application, which encoding checks; under `fixed`,
/// and in a plain copy under `checked`, the codec writes it.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The meta-command.
/// * `i`   - The value's place.
/// * `out` - Where its numbers go, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN` for a
/// handle that isn't the mission's, or with
/// `XTCE_DYN_ERROR_NO_INCLUDED_ASSIGNMENT` past the last;
/// `XTCE_DYN_STATUS_INTERNAL` with `XTCE_DYN_ERROR_UNKNOWN` for a setter
/// this interface doesn't know.
#[ffi_export]
pub fn xtce_dyn_included_assignment(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    out: Option<&mut xtce_dyn_included_assignment_info>,
) -> xtce_dyn_result {
    answer(
        included_at(m, h, i)
            .and_then(|a| {
                let set_by = match a.set_by {
                    SetBy::Application => XTCE_DYN_SET_BY_APPLICATION,
                    SetBy::Codec => XTCE_DYN_SET_BY_CODEC,
                    _ => return Err(UNKNOWN),
                };
                Ok(xtce_dyn_included_assignment_info {
                    set_by,
                    has_slot: a.slot.is_some(),
                    slot: a.slot.map_or(NO_SLOT, c_slot),
                })
            })
            .map(|a| give(out, a)),
    )
}

/// Writes one of the texts of one of the values a meta-command's
/// included containers' ArgumentAssignments assign.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `h`     - The meta-command.
/// * `i`     - The value's place.
/// * `which` - Which text: `XTCE_DYN_TEXT_ARGUMENT`, the argument's name
///             through the includes, such as `LimitsContainer[1].Kind`;
///             `_BY`, the qualified name of the meta-command whose
///             assignment it is; or `_VALUE`, the argumentValue as
///             written.
/// * `buf`   - Where the text goes.
/// * `len`   - Where the bytes the text takes go, without its NUL, or
///             NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_INCLUDED_ASSIGNMENT`, or `XTCE_DYN_ERROR_NO_TEXT`
/// for a `which` that isn't one of its texts.
#[ffi_export]
pub fn xtce_dyn_included_assignment_text(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    i: usize,
    which: xtce_dyn_text,
    buf: c_slice::Mut<'_, u8>,
    len: Option<&mut usize>,
) -> xtce_dyn_result {
    let t = included_at(m, h, i).and_then(|a| {
        Ok(match which {
            XTCE_DYN_TEXT_ARGUMENT => a.argument.as_str(),
            XTCE_DYN_TEXT_BY => a.by.as_str(),
            XTCE_DYN_TEXT_VALUE => a.value.as_str(),
            _ => return Err(NO_TEXT),
        })
    });
    write_text(t, buf, len)
}
