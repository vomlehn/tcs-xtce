//! What a mission's documents say about an item beyond how it is laid
//! out, as data, for C: the `xtce_dyn_unit` functions, over
//! [`Mission::units`].
//!
//! Each kind of property of an item has functions of its own, in the
//! pattern the commanding data follow: a `_count` function giving how
//! many there are, a function filling a struct the caller gives with an
//! item's numbers, and a `_text` function writing one of its texts, which
//! an `XTCE_DYN_TEXT_` code names, into the caller's buffer, as
//! `snprintf` does. A further kind of property gets functions of its
//! own, its texts' codes after the last, and its errors' codes after the
//! last; no struct, function or code already given changes, so a program
//! built with this header goes on working with a newer library. Nothing
//! allocates: each call reads what the mission resolved when it was
//! read.
//!
//! [`Mission::units`]: tcsxtce_parse::dynxtce::Mission::units

use safer_ffi::prelude::*;
use tcsxtce_parse::dynxtce::{Unit, UnitForm};

use super::commanding::{answer, give, write_text};
use super::{
    fail, slot, xtce_dyn_mission, xtce_dyn_result, xtce_dyn_slot,
    xtce_dyn_text, FOREIGN, XTCE_DYN_ERROR_NO_TEXT, XTCE_DYN_ERROR_NO_UNIT,
    XTCE_DYN_ERROR_UNKNOWN, XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_STATUS_INTERNAL,
    XTCE_DYN_TEXT_DESCRIPTION, XTCE_DYN_TEXT_FACTOR, XTCE_DYN_TEXT_UNIT,
};

/// Which value of a parameter or argument a Unit applies to: one of the
/// `XTCE_DYN_UNIT_FORM_` constants, in the schema's order of
/// UnitFormType's values.
pub type xtce_dyn_unit_form = i32;

/// `calibrated`: the engineering value; the schema's default.
pub const XTCE_DYN_UNIT_FORM_CALIBRATED: xtce_dyn_unit_form = 0;
/// `uncalibrated`: the raw value as a number, before calibration.
pub const XTCE_DYN_UNIT_FORM_UNCALIBRATED: xtce_dyn_unit_form = 1;
/// `raw`: the raw value as it is encoded.
pub const XTCE_DYN_UNIT_FORM_RAW: xtce_dyn_unit_form = 2;

/// One Unit of a slot's type's UnitSet: its numbers, with the schema's
/// defaults for the attributes not given. Its texts are written by
/// `xtce_dyn_unit_text`.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct xtce_dyn_unit_info {
    /// Its `power`, the unit's exponent: 1 when not given.
    pub power: f64,
    /// Its `form`: an `XTCE_DYN_UNIT_FORM_` code,
    /// `XTCE_DYN_UNIT_FORM_CALIBRATED` when not given.
    pub form: xtce_dyn_unit_form,
    /// Whether it gives a `description`, which `XTCE_DYN_TEXT_DESCRIPTION`
    /// writes.
    pub has_description: bool,
}

/// A text that a Unit doesn't have.
const NO_TEXT: xtce_dyn_result =
    fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NO_TEXT);

/// A value of a kind this interface doesn't know, from a newer codec
/// library than it was built for.
const UNKNOWN: xtce_dyn_result =
    fail(XTCE_DYN_STATUS_INTERNAL, XTCE_DYN_ERROR_UNKNOWN);

/// Finds one of the Units of a slot's type.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The slot.
/// * `i` - The Unit's place.
///
/// # Returns
///
/// The Unit.
///
/// # Errors
///
/// `FOREIGN` for a handle that isn't the mission's;
/// `XTCE_DYN_ERROR_NO_UNIT` past the last Unit.
fn unit_at(
    m: &xtce_dyn_mission,
    h: xtce_dyn_slot,
    i: usize,
) -> Result<&Unit, xtce_dyn_result> {
    let s = slot(&m.m, h).ok_or(FOREIGN)?;
    m.m.units(s)
        .get(i)
        .ok_or(fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NO_UNIT))
}

/// Gives a Unit's numbers.
///
/// # Arguments
///
/// * `u` - The Unit.
///
/// # Returns
///
/// Its numbers.
///
/// # Errors
///
/// `UNKNOWN` for a form this interface doesn't know.
fn unit_info(u: &Unit) -> Result<xtce_dyn_unit_info, xtce_dyn_result> {
    let form = match u.form {
        UnitForm::Calibrated => XTCE_DYN_UNIT_FORM_CALIBRATED,
        UnitForm::Uncalibrated => XTCE_DYN_UNIT_FORM_UNCALIBRATED,
        UnitForm::Raw => XTCE_DYN_UNIT_FORM_RAW,
        _ => return Err(UNKNOWN),
    };
    Ok(xtce_dyn_unit_info {
        power: u.power,
        form,
        has_description: u.description.is_some(),
    })
}

/// Gives one of a Unit's texts.
///
/// # Arguments
///
/// * `u`     - The Unit.
/// * `which` - Which text: an `XTCE_DYN_TEXT_` code.
///
/// # Returns
///
/// The text, empty for a description not given.
///
/// # Errors
///
/// `NO_TEXT` for a code that isn't a Unit's.
fn unit_text(u: &Unit, which: xtce_dyn_text) -> Result<&str, xtce_dyn_result> {
    Ok(match which {
        XTCE_DYN_TEXT_UNIT => &u.text,
        XTCE_DYN_TEXT_FACTOR => &u.factor,
        XTCE_DYN_TEXT_DESCRIPTION => u.description.as_deref().unwrap_or(""),
        _ => return Err(NO_TEXT),
    })
}

/// Gives how many Units the UnitSet of a slot's type has: for a parameter
/// or argument its type's, for a member or element its own type's, as
/// inherited from a base type, as `--resolve-open base-type-merge`
/// reads it (contradictory 9).
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The slot.
///
/// # Returns
///
/// The count; 0 for a type with no UnitSet, a time, or a handle that
/// isn't the mission's.
#[ffi_export]
pub fn xtce_dyn_unit_count(m: &xtce_dyn_mission, h: xtce_dyn_slot) -> usize {
    slot(&m.m, h).map_or(0, |s| m.m.units(s).len())
}

/// Gives the numbers of one of the Units of a slot's type, in document
/// order.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The slot.
/// * `i`   - The Unit's place.
/// * `out` - Where its numbers go, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN` for a
/// handle that isn't the mission's, or with `XTCE_DYN_ERROR_NO_UNIT` past
/// the last Unit; `XTCE_DYN_STATUS_INTERNAL` with `XTCE_DYN_ERROR_UNKNOWN`
/// for a form this interface doesn't know.
#[ffi_export]
pub fn xtce_dyn_unit(
    m: &xtce_dyn_mission,
    h: xtce_dyn_slot,
    i: usize,
    out: Option<&mut xtce_dyn_unit_info>,
) -> xtce_dyn_result {
    answer(unit_at(m, h, i).and_then(unit_info).map(|u| give(out, u)))
}

/// Writes one of the texts of one of the Units of a slot's type.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `h`     - The slot.
/// * `i`     - The Unit's place.
/// * `which` - Which text: `XTCE_DYN_TEXT_UNIT`, `_FACTOR` or
///             `_DESCRIPTION`.
/// * `buf`   - Where the text goes.
/// * `len`   - Where the bytes the text takes go, without its NUL, or
///             NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_UNIT`, or `XTCE_DYN_ERROR_NO_TEXT` for a `which`
/// that isn't a Unit's.
#[ffi_export]
pub fn xtce_dyn_unit_text(
    m: &xtce_dyn_mission,
    h: xtce_dyn_slot,
    i: usize,
    which: xtce_dyn_text,
    buf: c_slice::Mut<'_, u8>,
    len: Option<&mut usize>,
) -> xtce_dyn_result {
    write_text(unit_at(m, h, i).and_then(|u| unit_text(u, which)), buf, len)
}
