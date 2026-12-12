//! A mission's BlockMetaCommands, as data, for C: the `xtce_dyn_block`
//! functions, over [`Mission::block`], [`Mission::block_path`],
//! [`Mission::block_steps`] and [`Mission::block_step_command`].
//!
//! A block is looked up by path, as a meta-command is, and gives its
//! steps by index: each step's numbers -- the handle of the meta-command
//! it sends and how many argument values it gives -- go into a struct the
//! caller gives, and each (argument, value) pair is written into the
//! caller's buffers, as `snprintf` does. Sending the steps is the
//! application's.
//!
//! [`Mission::block`]: tcsxtce_parse::dynxtce::Mission::block
//! [`Mission::block_path`]: tcsxtce_parse::dynxtce::Mission::block_path
//! [`Mission::block_steps`]: tcsxtce_parse::dynxtce::Mission::block_steps
//! [`Mission::block_step_command`]:
//!     tcsxtce_parse::dynxtce::Mission::block_step_command

use safer_ffi::prelude::*;
use tcsxtce_parse::dynxtce::{BlockId, BlockStep, Mission};

use super::commanding::{answer, give, write_assignment, write_text};
use super::{
    c_node, fail, lookup, space, text, xtce_dyn_mission, xtce_dyn_node,
    xtce_dyn_result, xtce_dyn_space, Missed, Told, FOREIGN, LOOK_BAD_PATH,
    LOOK_FOREIGN, XTCE_DYN_ERROR_NO_STEP, XTCE_DYN_ERROR_NO_STEP_ARGUMENT,
    XTCE_DYN_STATUS_ARGUMENT,
};

/// A BlockMetaCommand of a mission.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_dyn_block {
    /// The mission's number.
    pub mission: u64,
    /// Its place in the mission's list of blocks.
    pub index: usize,
}

/// One step of a BlockMetaCommand: its numbers. The argument values it
/// gives are written by `xtce_dyn_block_step_argument`.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_dyn_block_step_info {
    /// The meta-command it sends; a MetaCommandRef it names is followed
    /// to the meta-command it imports.
    pub command: xtce_dyn_node,
    /// The number of argument values the step gives of its own; the
    /// meta-command's ArgumentAssignments and initial values give the
    /// others.
    pub arguments: usize,
}

/// Gives a block's C handle.
///
/// # Arguments
///
/// * `b` - The Rust handle.
///
/// # Returns
///
/// The C handle.
fn c_block(b: BlockId) -> xtce_dyn_block {
    let (mission, index) = Mission::block_raw(b);
    xtce_dyn_block { mission, index }
}

/// Gives the Rust handle of a block.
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
fn block_of(
    m: &xtce_dyn_mission,
    h: xtce_dyn_block,
) -> Result<BlockId, xtce_dyn_result> {
    m.m.block_from_raw(h.mission, h.index).ok_or(FOREIGN)
}

/// Finds one of a block's steps.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The block.
/// * `i` - The step's place.
///
/// # Returns
///
/// The block's Rust handle, and the step.
///
/// # Errors
///
/// `FOREIGN` for a handle that isn't the mission's;
/// `XTCE_DYN_ERROR_NO_STEP` past the last step.
fn step_at(
    m: &xtce_dyn_mission,
    h: xtce_dyn_block,
    i: usize,
) -> Result<(BlockId, &BlockStep), xtce_dyn_result> {
    let b = block_of(m, h)?;
    let s = m.m.block_steps(b).get(i);
    let s = s.ok_or(fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NO_STEP))?;
    Ok((b, s))
}

/// Looks a BlockMetaCommand up from a base, as `xtce_dyn_meta_command`
/// looks a meta-command up.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `base`    - The SpaceSystem the path is relative to.
/// * `path`    - The path, NUL-terminated.
/// * `out`     - Where the handle goes.
/// * `why`     - Where the whole message goes on failure, naming the path
///               and the places tried.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_LOOKUP`.
#[ffi_export]
pub fn xtce_dyn_block_meta_command(
    m: &xtce_dyn_mission,
    base: xtce_dyn_space,
    path: Option<char_p::Ref<'_>>,
    out: Option<&mut xtce_dyn_block>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    lookup(&m.m, out, Told::new(why, why_len), || {
        let b = space(&m.m, base).ok_or(LOOK_FOREIGN)?;
        let p = text(path).ok_or(LOOK_BAD_PATH)?;
        m.m.block(b, p).map(c_block).map_err(Missed::Look)
    })
}

/// Writes a BlockMetaCommand's path, such as `/Sat/Sub/Seq`.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The block.
/// * `buf` - Where the path goes.
/// * `len` - Where the bytes the path takes go, without its NUL, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN` for a
/// handle that isn't the mission's.
#[ffi_export]
pub fn xtce_dyn_block_path(
    m: &xtce_dyn_mission,
    h: xtce_dyn_block,
    buf: c_slice::Mut<'_, u8>,
    len: Option<&mut usize>,
) -> xtce_dyn_result {
    let p = block_of(m, h).map(|b| m.m.block_path(b));
    write_text(p, buf, len)
}

/// Gives how many steps a BlockMetaCommand has.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The block.
///
/// # Returns
///
/// The count; 0 for a handle that isn't the mission's.
#[ffi_export]
pub fn xtce_dyn_block_step_count(
    m: &xtce_dyn_mission,
    h: xtce_dyn_block,
) -> usize {
    block_of(m, h).map_or(0, |b| m.m.block_steps(b).len())
}

/// Gives the numbers of one of a BlockMetaCommand's steps, which are in
/// the order they are sent.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The block.
/// * `i`   - The step's place.
/// * `out` - Where its numbers go, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN` for a
/// handle that isn't the mission's, or with `XTCE_DYN_ERROR_NO_STEP` past
/// the last step.
#[ffi_export]
pub fn xtce_dyn_block_step(
    m: &xtce_dyn_mission,
    h: xtce_dyn_block,
    i: usize,
    out: Option<&mut xtce_dyn_block_step_info>,
) -> xtce_dyn_result {
    answer(step_at(m, h, i).map(|(b, s)| {
        give(
            out,
            xtce_dyn_block_step_info {
                command: c_node(m.m.block_step_command(b, i)),
                arguments: s.arguments.len(),
            },
        )
    }))
}

/// Writes one of the argument values a BlockMetaCommand's step gives: an
/// argument, and its value, as written.
///
/// # Arguments
///
/// * `m`         - The mission.
/// * `h`         - The block.
/// * `i`         - The step's place.
/// * `j`         - The value's place.
/// * `name`      - Where the argument's name goes.
/// * `name_len`  - Where the bytes the name takes go, without its NUL, or
///                 NULL.
/// * `value`     - Where the value goes.
/// * `value_len` - Where the bytes the value takes go, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN`,
/// `XTCE_DYN_ERROR_NO_STEP`, or `XTCE_DYN_ERROR_NO_STEP_ARGUMENT` past the
/// step's last value.
#[ffi_export]
pub fn xtce_dyn_block_step_argument(
    m: &xtce_dyn_mission,
    h: xtce_dyn_block,
    i: usize,
    j: usize,
    name: c_slice::Mut<'_, u8>,
    name_len: Option<&mut usize>,
    value: c_slice::Mut<'_, u8>,
    value_len: Option<&mut usize>,
) -> xtce_dyn_result {
    let args = step_at(m, h, i).map(|(_, s)| s.arguments.as_slice());
    write_assignment(
        args,
        j,
        XTCE_DYN_ERROR_NO_STEP_ARGUMENT,
        name,
        name_len,
        value,
        value_len,
    )
}
