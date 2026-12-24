//! What a mission's documents say about an item beyond how it is laid
//! out, as data, for C: the `xtce_dyn_unit` functions, over
//! [`Mission::units`]; `xtce_dyn_space_system_details` and `_text`, over
//! [`Mission::space_system_info`]; `xtce_dyn_find_item`, which looks a named
//! item up, and the `xtce_dyn_ancillary` functions over
//! [`Mission::ancillary_data`]; `xtce_dyn_parameter_properties`;
//! `xtce_dyn_algorithm_details` and `_text`; `xtce_dyn_integer_size`;
//! and `xtce_dyn_character_width`.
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
//! allocates but looking an item up, which is done while setting up:
//! each call reads what the mission resolved when it was read.
//!
//! [`Mission::units`]: tcsxtce_parse::dynxtce::Mission::units
//! [`Mission::space_system_info`]:
//!     tcsxtce_parse::dynxtce::Mission::space_system_info
//! [`Mission::ancillary_data`]:
//!     tcsxtce_parse::dynxtce::Mission::ancillary_data

use safer_ffi::prelude::*;
use tcsxtce_parse::dynxtce::{
    AncillaryData, CharacterWidth, CharacterWidthError, DataSource, ItemId,
    ItemKind, Mission, SystemType, Unit, UnitForm,
};

use super::commanding::{answer, give, write_text};
use super::{
    fail, lookup, slot, space, text, xtce_dyn_mission, xtce_dyn_result,
    xtce_dyn_slot, xtce_dyn_space, xtce_dyn_text, Missed, Told, FOREIGN,
    LOOK_BAD_PATH, LOOK_FOREIGN, XTCE_DYN_ERROR_ITEM_KIND,
    XTCE_DYN_ERROR_NOT_ALGORITHM, XTCE_DYN_ERROR_NOT_INTEGER,
    XTCE_DYN_ERROR_NOT_PARAMETER, XTCE_DYN_ERROR_NOT_STRING,
    XTCE_DYN_ERROR_NO_ANCILLARY, XTCE_DYN_ERROR_NO_CHARACTER_WIDTH,
    XTCE_DYN_ERROR_NO_TEXT, XTCE_DYN_ERROR_NO_UNIT, XTCE_DYN_ERROR_TOP,
    XTCE_DYN_ERROR_UNKNOWN, XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_STATUS_INTERNAL,
    XTCE_DYN_TEXT_ALGORITHM_TEXT, XTCE_DYN_TEXT_ANCILLARY_NAME,
    XTCE_DYN_TEXT_ANCILLARY_VALUE, XTCE_DYN_TEXT_ASSET_TYPE,
    XTCE_DYN_TEXT_CLASSIFICATION, XTCE_DYN_TEXT_DESCRIPTION,
    XTCE_DYN_TEXT_FACTOR, XTCE_DYN_TEXT_HREF, XTCE_DYN_TEXT_LANGUAGE,
    XTCE_DYN_TEXT_MIME_TYPE, XTCE_DYN_TEXT_UNIT,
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

/// What kind of SpaceSystem one is: one of the `XTCE_DYN_SYSTEM_TYPE_`
/// constants, in the XTCE 1.3 schema's order of SystemTypeType's values.
pub type xtce_dyn_system_type = i32;

/// `asset`: a whole asset, such as a spacecraft.
pub const XTCE_DYN_SYSTEM_TYPE_ASSET: xtce_dyn_system_type = 0;
/// `assetGroup`: a group of assets.
pub const XTCE_DYN_SYSTEM_TYPE_ASSET_GROUP: xtce_dyn_system_type = 1;
/// `assetComponent`: a part of an asset.
pub const XTCE_DYN_SYSTEM_TYPE_ASSET_COMPONENT: xtce_dyn_system_type = 2;
/// `unknown`: not said; the schema's default.
pub const XTCE_DYN_SYSTEM_TYPE_UNKNOWN: xtce_dyn_system_type = 3;

/// What a SpaceSystem says of itself: its numbers, with the XTCE 1.3
/// schema's defaults for the attributes not given. Its texts are written
/// by `xtce_dyn_space_system_text`.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct xtce_dyn_space_system_info {
    /// Its systemType: an `XTCE_DYN_SYSTEM_TYPE_` code,
    /// `XTCE_DYN_SYSTEM_TYPE_UNKNOWN` when not given.
    pub system_type: xtce_dyn_system_type,
    /// Whether it has a Header, to which a classification, given or
    /// the default, belongs: `XTCE_DYN_TEXT_CLASSIFICATION` writes it.
    pub has_classification: bool,
}

/// A kind of named item: one of the `XTCE_DYN_ITEM_` constants, in
/// alphabetical order of their names; a new kind is added after the last.
pub type xtce_dyn_item_kind = i32;

/// An algorithm of an AlgorithmSet.
pub const XTCE_DYN_ITEM_ALGORITHM: xtce_dyn_item_kind = 0;
/// An argument of a meta-command's own ArgumentList, its path the
/// meta-command's followed by the argument's name.
pub const XTCE_DYN_ITEM_ARGUMENT: xtce_dyn_item_kind = 1;
/// An argument type.
pub const XTCE_DYN_ITEM_ARGUMENT_TYPE: xtce_dyn_item_kind = 2;
/// A BlockMetaCommand.
pub const XTCE_DYN_ITEM_BLOCK_META_COMMAND: xtce_dyn_item_kind = 3;
/// A container of a CommandContainerSet.
pub const XTCE_DYN_ITEM_COMMAND_CONTAINER: xtce_dyn_item_kind = 4;
/// A SequenceContainer of a ContainerSet.
pub const XTCE_DYN_ITEM_CONTAINER: xtce_dyn_item_kind = 5;
/// A member of an aggregate type, its path the type's followed by the
/// member's name.
pub const XTCE_DYN_ITEM_MEMBER: xtce_dyn_item_kind = 6;
/// A Message of a MessageSet.
pub const XTCE_DYN_ITEM_MESSAGE: xtce_dyn_item_kind = 7;
/// A meta-command.
pub const XTCE_DYN_ITEM_META_COMMAND: xtce_dyn_item_kind = 8;
/// A parameter.
pub const XTCE_DYN_ITEM_PARAMETER: xtce_dyn_item_kind = 9;
/// A parameter type.
pub const XTCE_DYN_ITEM_PARAMETER_TYPE: xtce_dyn_item_kind = 10;
/// A service of a ServiceSet.
pub const XTCE_DYN_ITEM_SERVICE: xtce_dyn_item_kind = 11;
/// A SpaceSystem.
pub const XTCE_DYN_ITEM_SPACE_SYSTEM: xtce_dyn_item_kind = 12;
/// A stream of a StreamSet.
pub const XTCE_DYN_ITEM_STREAM: xtce_dyn_item_kind = 13;

/// A named item of a mission, as `xtce_dyn_find_item` looks one up.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct xtce_dyn_item {
    /// The mission's number.
    pub mission: u64,
    /// Its place in the mission's list of items.
    pub index: usize,
}

/// One AncillaryData of an item: its numbers. Its texts are written by
/// `xtce_dyn_ancillary_text`.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct xtce_dyn_ancillary_info {
    /// Whether it gives an href, which `XTCE_DYN_TEXT_HREF` writes.
    pub has_href: bool,
}

/// Where a parameter's value comes from: one of the
/// `XTCE_DYN_DATA_SOURCE_` constants, in the schemas' order of
/// TelemetryDataSourceType's values.
pub type xtce_dyn_data_source = i32;

/// `telemetered`.
pub const XTCE_DYN_DATA_SOURCE_TELEMETERED: xtce_dyn_data_source = 0;
/// `derived`.
pub const XTCE_DYN_DATA_SOURCE_DERIVED: xtce_dyn_data_source = 1;
/// `constant`.
pub const XTCE_DYN_DATA_SOURCE_CONSTANT: xtce_dyn_data_source = 2;
/// `local`.
pub const XTCE_DYN_DATA_SOURCE_LOCAL: xtce_dyn_data_source = 3;
/// `ground`.
pub const XTCE_DYN_DATA_SOURCE_GROUND: xtce_dyn_data_source = 4;

/// A parameter's ParameterProperties, with the schemas' defaults for the
/// attributes not given.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct xtce_dyn_parameter_properties_info {
    /// Whether the parameter gives ParameterProperties; the other
    /// members are false and 0 where it doesn't, the defaults belonging
    /// to the element.
    pub present: bool,
    /// Whether they give a dataSource, which has no default.
    pub has_data_source: bool,
    /// Its dataSource, an `XTCE_DYN_DATA_SOURCE_` code, where given.
    pub data_source: xtce_dyn_data_source,
    /// Its readOnly: false when not given.
    pub read_only: bool,
    /// Its persistence: true when not given.
    pub persistence: bool,
}

/// What an algorithm of an AlgorithmSet says of itself: its numbers. Its
/// AlgorithmText is written by `xtce_dyn_algorithm_text`.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct xtce_dyn_algorithm_info {
    /// Whether its kind has a thread attribute: false for a
    /// MathAlgorithm.
    pub has_thread: bool,
    /// Its thread: false when not given.
    pub thread: bool,
    /// Whether it gives an AlgorithmText.
    pub has_text: bool,
}

/// What a query of a string type's characterWidth reports: one of the
/// `XTCE_DYN_CHARACTER_WIDTH_` constants.
pub type xtce_dyn_character_width_kind = i32;

/// The type gives no width, under `--resolve-open
/// string-character-width-absent:absent`.
pub const XTCE_DYN_CHARACTER_WIDTH_ABSENT: xtce_dyn_character_width_kind = 0;
/// The width in bits the type gives, or inherits: 8, 16 or 32.
pub const XTCE_DYN_CHARACTER_WIDTH_BITS: xtce_dyn_character_width_kind = 1;
/// The type gives no width, and `--resolve-open
/// string-character-width-absent:unicode` reads it as holding every
/// character of Unicode.
pub const XTCE_DYN_CHARACTER_WIDTH_UNICODE: xtce_dyn_character_width_kind = 2;

/// A string type's characterWidth, as a query reports it.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct xtce_dyn_character_width_info {
    /// What is reported: an `XTCE_DYN_CHARACTER_WIDTH_` code.
    pub kind: xtce_dyn_character_width_kind,
    /// The width in bits, for `XTCE_DYN_CHARACTER_WIDTH_BITS`; 0
    /// otherwise.
    pub bits: u32,
}

/// Gives the Rust kind of an item kind's code.
///
/// # Arguments
///
/// * `kind` - An `XTCE_DYN_ITEM_` code.
///
/// # Returns
///
/// The kind, or `None` for a code that isn't one.
fn item_kind(kind: xtce_dyn_item_kind) -> Option<ItemKind> {
    usize::try_from(kind)
        .ok()
        .and_then(|k| ItemKind::ALL.get(k))
        .copied()
}

/// Gives the Rust handle of an item.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The C handle.
///
/// # Returns
///
/// The Rust handle.
///
/// # Errors
///
/// `FOREIGN` for a handle that isn't the mission's.
fn item_of(m: &Mission, h: xtce_dyn_item) -> Result<ItemId, xtce_dyn_result> {
    m.item_from_raw(h.mission, h.index).ok_or(FOREIGN)
}

/// Gives an item's C handle.
///
/// # Arguments
///
/// * `i` - The Rust handle.
///
/// # Returns
///
/// The C handle.
fn c_item(i: ItemId) -> xtce_dyn_item {
    let (mission, index) = Mission::item_raw(i);
    xtce_dyn_item { mission, index }
}

/// Gives the numbers of what a SpaceSystem says of itself.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The SpaceSystem.
/// * `out` - Where its numbers go, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN` for a
/// handle that isn't the mission's, or with `XTCE_DYN_ERROR_TOP` for the
/// top, which is no SpaceSystem of the documents;
/// `XTCE_DYN_STATUS_INTERNAL` with `XTCE_DYN_ERROR_UNKNOWN` for a
/// systemType this interface doesn't know.
#[ffi_export]
pub fn xtce_dyn_space_system_details(
    m: &xtce_dyn_mission,
    h: xtce_dyn_space,
    out: Option<&mut xtce_dyn_space_system_info>,
) -> xtce_dyn_result {
    answer(space_info(m, h).and_then(|i| {
        let system_type = match i.system_type {
            SystemType::Asset => XTCE_DYN_SYSTEM_TYPE_ASSET,
            SystemType::AssetGroup => XTCE_DYN_SYSTEM_TYPE_ASSET_GROUP,
            SystemType::AssetComponent => XTCE_DYN_SYSTEM_TYPE_ASSET_COMPONENT,
            SystemType::Unknown => XTCE_DYN_SYSTEM_TYPE_UNKNOWN,
            _ => return Err(UNKNOWN),
        };
        give(
            out,
            xtce_dyn_space_system_info {
                system_type,
                has_classification: i.classification.is_some(),
            },
        );
        Ok(())
    }))
}

/// Finds what a SpaceSystem says of itself.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The SpaceSystem.
///
/// # Returns
///
/// The information.
///
/// # Errors
///
/// `FOREIGN` for a handle that isn't the mission's;
/// `XTCE_DYN_ERROR_TOP` for the top.
fn space_info(
    m: &xtce_dyn_mission,
    h: xtce_dyn_space,
) -> Result<&tcsxtce_parse::dynxtce::SpaceSystemInfo, xtce_dyn_result> {
    let s = space(&m.m, h).ok_or(FOREIGN)?;
    m.m.space_system_info(s)
        .ok_or(fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_TOP))
}

/// Writes one of the texts of what a SpaceSystem says of itself.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `h`     - The SpaceSystem.
/// * `which` - Which text: `XTCE_DYN_TEXT_CLASSIFICATION` or
///             `XTCE_DYN_TEXT_ASSET_TYPE`.
/// * `buf`   - Where the text goes.
/// * `len`   - Where the bytes the text takes go, without its NUL, or
///             NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_TOP`, or `XTCE_DYN_ERROR_NO_TEXT` for a `which` that
/// isn't a SpaceSystem's.
#[ffi_export]
pub fn xtce_dyn_space_system_text(
    m: &xtce_dyn_mission,
    h: xtce_dyn_space,
    which: xtce_dyn_text,
    buf: c_slice::Mut<'_, u8>,
    len: Option<&mut usize>,
) -> xtce_dyn_result {
    let t = space_info(m, h).and_then(|i| {
        Ok(match which {
            XTCE_DYN_TEXT_CLASSIFICATION => {
                i.classification.as_deref().unwrap_or("")
            }
            XTCE_DYN_TEXT_ASSET_TYPE => i.asset_type.as_str(),
            _ => return Err(NO_TEXT),
        })
    });
    write_text(t, buf, len)
}

/// Looks a named item up from a base, as the other lookups do: by its
/// absolute path, or one relative to the base.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `base`    - The SpaceSystem the path is relative to.
/// * `kind`    - What kind of item it is: an `XTCE_DYN_ITEM_` code.
/// * `path`    - The path, NUL-terminated.
/// * `out`     - Where the handle goes.
/// * `why`     - Where the whole message goes on failure, naming the path
///               and the places tried.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_LOOKUP`; or `XTCE_DYN_STATUS_ARGUMENT` with
/// `XTCE_DYN_ERROR_ITEM_KIND` for a kind that isn't one.
#[ffi_export]
pub fn xtce_dyn_find_item(
    m: &xtce_dyn_mission,
    base: xtce_dyn_space,
    kind: xtce_dyn_item_kind,
    path: Option<char_p::Ref<'_>>,
    out: Option<&mut xtce_dyn_item>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    lookup(&m.m, out, Told::new(why, why_len), || {
        let b = space(&m.m, base).ok_or(LOOK_FOREIGN)?;
        let k = item_kind(kind)
            .ok_or(fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_ITEM_KIND))?;
        let p = text(path).ok_or(LOOK_BAD_PATH)?;
        m.m.item(b, k, p).map(c_item).map_err(Missed::Look)
    })
}

/// Finds one of an item's AncillaryData.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The item.
/// * `i` - The AncillaryData's place.
///
/// # Returns
///
/// The AncillaryData.
///
/// # Errors
///
/// `FOREIGN` for a handle that isn't the mission's;
/// `XTCE_DYN_ERROR_NO_ANCILLARY` past the last.
fn ancillary_at(
    m: &xtce_dyn_mission,
    h: xtce_dyn_item,
    i: usize,
) -> Result<&AncillaryData, xtce_dyn_result> {
    let item = item_of(&m.m, h)?;
    m.m.ancillary_data(item)
        .get(i)
        .ok_or(fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NO_ANCILLARY))
}

/// Gives how many AncillaryData an item's AncillaryDataSet has; a type's
/// as inherited from its base type, as `--resolve-open base-type-merge`
/// reads it (contradictory 9).
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The item.
///
/// # Returns
///
/// The count; 0 for an item with no AncillaryDataSet, or a handle that
/// isn't the mission's.
#[ffi_export]
pub fn xtce_dyn_ancillary_count(
    m: &xtce_dyn_mission,
    h: xtce_dyn_item,
) -> usize {
    item_of(&m.m, h).map_or(0, |i| m.m.ancillary_data(i).len())
}

/// Gives the numbers of one of an item's AncillaryData, in document
/// order.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The item.
/// * `i`   - The AncillaryData's place.
/// * `out` - Where its numbers go, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN` for a
/// handle that isn't the mission's, or with `XTCE_DYN_ERROR_NO_ANCILLARY`
/// past the last.
#[ffi_export]
pub fn xtce_dyn_ancillary(
    m: &xtce_dyn_mission,
    h: xtce_dyn_item,
    i: usize,
    out: Option<&mut xtce_dyn_ancillary_info>,
) -> xtce_dyn_result {
    answer(ancillary_at(m, h, i).map(|a| {
        give(
            out,
            xtce_dyn_ancillary_info {
                has_href: a.href.is_some(),
            },
        )
    }))
}

/// Writes one of the texts of one of an item's AncillaryData.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `h`     - The item.
/// * `i`     - The AncillaryData's place.
/// * `which` - Which text: `XTCE_DYN_TEXT_ANCILLARY_NAME`,
///             `_ANCILLARY_VALUE`, `_MIME_TYPE` or `_HREF`.
/// * `buf`   - Where the text goes.
/// * `len`   - Where the bytes the text takes go, without its NUL, or
///             NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_ANCILLARY`, or `XTCE_DYN_ERROR_NO_TEXT` for a
/// `which` that isn't an AncillaryData's.
#[ffi_export]
pub fn xtce_dyn_ancillary_text(
    m: &xtce_dyn_mission,
    h: xtce_dyn_item,
    i: usize,
    which: xtce_dyn_text,
    buf: c_slice::Mut<'_, u8>,
    len: Option<&mut usize>,
) -> xtce_dyn_result {
    let t = ancillary_at(m, h, i).and_then(|a| {
        Ok(match which {
            XTCE_DYN_TEXT_ANCILLARY_NAME => a.name.as_str(),
            XTCE_DYN_TEXT_ANCILLARY_VALUE => a.value.as_str(),
            XTCE_DYN_TEXT_MIME_TYPE => a.mime_type.as_str(),
            XTCE_DYN_TEXT_HREF => a.href.as_deref().unwrap_or(""),
            _ => return Err(NO_TEXT),
        })
    });
    write_text(t, buf, len)
}

/// Gives the code of a dataSource.
///
/// # Arguments
///
/// * `d` - The dataSource.
///
/// # Returns
///
/// Its `XTCE_DYN_DATA_SOURCE_` code.
///
/// # Errors
///
/// `UNKNOWN` for a dataSource this interface doesn't know.
fn data_source(d: DataSource) -> Result<xtce_dyn_data_source, xtce_dyn_result> {
    Ok(match d {
        DataSource::Telemetered => XTCE_DYN_DATA_SOURCE_TELEMETERED,
        DataSource::Derived => XTCE_DYN_DATA_SOURCE_DERIVED,
        DataSource::Constant => XTCE_DYN_DATA_SOURCE_CONSTANT,
        DataSource::Local => XTCE_DYN_DATA_SOURCE_LOCAL,
        DataSource::Ground => XTCE_DYN_DATA_SOURCE_GROUND,
        _ => return Err(UNKNOWN),
    })
}

/// Gives a parameter's ParameterProperties, with the schemas' defaults
/// for the attributes not given: readOnly false, persistence true.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The parameter, as `xtce_dyn_find_item` gives it.
/// * `out` - Where they go, or NULL; `present` false where the
///           parameter gives none.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN` for a
/// handle that isn't the mission's, or with `XTCE_DYN_ERROR_NOT_PARAMETER`
/// for an item that isn't a parameter; `XTCE_DYN_STATUS_INTERNAL` with
/// `XTCE_DYN_ERROR_UNKNOWN` for a dataSource this interface doesn't know.
#[ffi_export]
pub fn xtce_dyn_parameter_properties(
    m: &xtce_dyn_mission,
    h: xtce_dyn_item,
    out: Option<&mut xtce_dyn_parameter_properties_info>,
) -> xtce_dyn_result {
    let r = item_of(&m.m, h).and_then(|i| {
        if m.m.item_kind(i) != ItemKind::Parameter {
            return Err(fail(
                XTCE_DYN_STATUS_ARGUMENT,
                XTCE_DYN_ERROR_NOT_PARAMETER,
            ));
        }
        let info = match m.m.parameter_properties(i) {
            None => xtce_dyn_parameter_properties_info::default(),
            Some(p) => xtce_dyn_parameter_properties_info {
                present: true,
                has_data_source: p.data_source.is_some(),
                data_source: match p.data_source {
                    Some(d) => data_source(d)?,
                    None => 0,
                },
                read_only: p.read_only,
                persistence: p.persistence,
            },
        };
        give(out, info);
        Ok(())
    });
    answer(r)
}

/// Finds an algorithm's information.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The algorithm.
///
/// # Returns
///
/// The information.
///
/// # Errors
///
/// `FOREIGN` for a handle that isn't the mission's;
/// `XTCE_DYN_ERROR_NOT_ALGORITHM` for an item that isn't an algorithm.
fn algorithm_of(
    m: &xtce_dyn_mission,
    h: xtce_dyn_item,
) -> Result<&tcsxtce_parse::dynxtce::AlgorithmInfo, xtce_dyn_result> {
    let i = item_of(&m.m, h)?;
    m.m.algorithm_info(i)
        .ok_or(fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NOT_ALGORITHM))
}

/// Gives the numbers of what an algorithm of an AlgorithmSet says of
/// itself, with the schemas' defaults: thread false.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The algorithm, as `xtce_dyn_find_item` gives it.
/// * `out` - Where its numbers go, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN` for a
/// handle that isn't the mission's, or with `XTCE_DYN_ERROR_NOT_ALGORITHM`
/// for an item that isn't an algorithm.
#[ffi_export]
pub fn xtce_dyn_algorithm_details(
    m: &xtce_dyn_mission,
    h: xtce_dyn_item,
    out: Option<&mut xtce_dyn_algorithm_info>,
) -> xtce_dyn_result {
    answer(algorithm_of(m, h).map(|a| {
        give(
            out,
            xtce_dyn_algorithm_info {
                has_thread: a.thread.is_some(),
                thread: a.thread.unwrap_or(false),
                has_text: a.text.is_some(),
            },
        )
    }))
}

/// Writes one of the texts of an algorithm's AlgorithmText.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `h`     - The algorithm.
/// * `which` - Which text: `XTCE_DYN_TEXT_LANGUAGE` or
///             `XTCE_DYN_TEXT_ALGORITHM_TEXT`.
/// * `buf`   - Where the text goes.
/// * `len`   - Where the bytes the text takes go, without its NUL, or
///             NULL.
///
/// # Returns
///
/// Success, an empty text where the algorithm has no AlgorithmText;
/// `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NOT_ALGORITHM`, or `XTCE_DYN_ERROR_NO_TEXT` for a
/// `which` that isn't an algorithm's.
#[ffi_export]
pub fn xtce_dyn_algorithm_text(
    m: &xtce_dyn_mission,
    h: xtce_dyn_item,
    which: xtce_dyn_text,
    buf: c_slice::Mut<'_, u8>,
    len: Option<&mut usize>,
) -> xtce_dyn_result {
    let t = algorithm_of(m, h).and_then(|a| {
        let t = a.text.as_ref();
        Ok(match which {
            XTCE_DYN_TEXT_LANGUAGE => t.map_or("", |t| t.language.as_str()),
            XTCE_DYN_TEXT_ALGORITHM_TEXT => t.map_or("", |t| t.text.as_str()),
            _ => return Err(NO_TEXT),
        })
    });
    write_text(t, buf, len)
}

/// Gives the own sizeInBits of the integer type of a slot -- for a
/// parameter or argument its type's, for a member or element its own
/// type's -- as inherited from its base type, 32, the schemas' default,
/// where it is not given. It is the type's size, kept apart from its
/// encoding's.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The slot.
/// * `out` - Where the size goes, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN` for a
/// handle that isn't the mission's, or with `XTCE_DYN_ERROR_NOT_INTEGER`
/// for a slot whose type isn't an integer type.
#[ffi_export]
pub fn xtce_dyn_integer_size(
    m: &xtce_dyn_mission,
    h: xtce_dyn_slot,
    out: Option<&mut i64>,
) -> xtce_dyn_result {
    let r = slot(&m.m, h).ok_or(FOREIGN).and_then(|s| {
        m.m.integer_size_in_bits(s)
            .ok_or(fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NOT_INTEGER))
    });
    answer(r.map(|b| give(out, b)))
}

/// Gives the characterWidth of the string type of a slot, as inherited
/// from its base type. Where the type gives none, XTCE gives no default,
/// and the reading of `--resolve-open string-character-width-absent` the
/// mission was read with says what is reported: under `reject`, the
/// default, an error; under `absent`, `XTCE_DYN_CHARACTER_WIDTH_ABSENT`;
/// under `unicode`, `XTCE_DYN_CHARACTER_WIDTH_UNICODE`.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The slot.
/// * `out` - Where the width goes, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN` for a
/// handle that isn't the mission's, with `XTCE_DYN_ERROR_NOT_STRING` for a
/// slot whose type isn't a string type, or with
/// `XTCE_DYN_ERROR_NO_CHARACTER_WIDTH` where the type gives none, under
/// `reject`; `XTCE_DYN_STATUS_INTERNAL` with `XTCE_DYN_ERROR_UNKNOWN` for
/// a width this interface doesn't know.
#[ffi_export]
pub fn xtce_dyn_character_width(
    m: &xtce_dyn_mission,
    h: xtce_dyn_slot,
    out: Option<&mut xtce_dyn_character_width_info>,
) -> xtce_dyn_result {
    let r = slot(&m.m, h).ok_or(FOREIGN).and_then(|s| {
        let w = m.m.character_width(s).map_err(|e| match e {
            CharacterWidthError::NotString => {
                fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NOT_STRING)
            }
            CharacterWidthError::Absent => fail(
                XTCE_DYN_STATUS_ARGUMENT,
                XTCE_DYN_ERROR_NO_CHARACTER_WIDTH,
            ),
            _ => UNKNOWN,
        })?;
        Ok(match w {
            None => xtce_dyn_character_width_info {
                kind: XTCE_DYN_CHARACTER_WIDTH_ABSENT,
                bits: 0,
            },
            Some(CharacterWidth::Bits(bits)) => xtce_dyn_character_width_info {
                kind: XTCE_DYN_CHARACTER_WIDTH_BITS,
                bits,
            },
            Some(CharacterWidth::Unicode) => xtce_dyn_character_width_info {
                kind: XTCE_DYN_CHARACTER_WIDTH_UNICODE,
                bits: 0,
            },
            Some(_) => return Err(UNKNOWN),
        })
    });
    answer(r.map(|w| give(out, w)))
}
