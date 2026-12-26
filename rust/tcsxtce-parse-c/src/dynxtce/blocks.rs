//! A mission's BlockMetaCommands, as data, for C: the `xtce_dyn_block`
//! functions, over [`Mission::block`], [`Mission::block_path`],
//! [`Mission::block_steps`] and [`Mission::block_step_command`].
//!
//! A block is looked up by path, as a meta-command is, and gives its
//! steps by index: each step's numbers -- the handle of the meta-command
//! it sends and how many argument values it gives -- go into a struct the
//! caller gives, and each (argument, value) pair is written into the
//! caller's buffers, as `snprintf` does. `xtce_dyn_pack_block` packs a
//! block's packets, as `--resolve-open block-packets` reads a block, over
//! [`Mission::pack_block`]; sending them is the application's.
//!
//! [`Mission::block`]: tcsxtce_parse::dynxtce::Mission::block
//! [`Mission::block_path`]: tcsxtce_parse::dynxtce::Mission::block_path
//! [`Mission::block_steps`]: tcsxtce_parse::dynxtce::Mission::block_steps
//! [`Mission::block_step_command`]:
//!     tcsxtce_parse::dynxtce::Mission::block_step_command
//! [`Mission::pack_block`]: tcsxtce_parse::dynxtce::Mission::pack_block

use core::ffi::c_void;
use std::fmt;

use safer_ffi::prelude::*;
use tcsxtce_parse::dynxtce::{
    BlockFault, BlockId, BlockStep, Form, Mission, RunError,
};

use super::commanding::{answer, give, write_assignment, write_text};
use super::{
    c_node, fail, guard, lookup, number, run_error, space, text,
    xtce_dyn_mission, xtce_dyn_node, xtce_dyn_result, xtce_dyn_space, Missed,
    Told, FOREIGN, LOOK_BAD_PATH, LOOK_FOREIGN, OK,
    XTCE_DYN_ERROR_BLOCK_STEP_VALUE, XTCE_DYN_ERROR_NO_STEP,
    XTCE_DYN_ERROR_NO_STEP_ARGUMENT, XTCE_DYN_STATUS_ARGUMENT,
    XTCE_DYN_STATUS_SET,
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

/// Called with each packet of a block: its bytes, `len` of them, which
/// last only for the call.
pub type xtce_dyn_packet_fn =
    extern "C" fn(ctx: *mut c_void, packet: *const u8, len: usize);

/// Packs a BlockMetaCommand's packets, as `--resolve-open block-packets`
/// reads a block (ambiguous 110): under `per-step`, one for each step, in
/// order; under `joined`, one holding each step's packet after the one
/// before. A block of more than one step is refused when the mission is
/// read under `reject`. Each step is packed with the values it gives, read
/// from their text, and the others its meta-command gives. Every step is
/// packed before `f` is called, so `f` is called with none if a step
/// can't be packed. Packing a block allocates; it is for tools, not for
/// programs that mustn't allocate.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `h`    - The block.
/// * `f`    - Called with each packet, in the order it is to be sent.
/// * `ctx`  - What `f` is given first.
/// * `step` - Where the step that couldn't be packed goes, from 0, or
///            NULL; `SIZE_MAX` on success, and for a failure of no step.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_SET` with `XTCE_DYN_ERROR_BLOCK_STEP_VALUE`
/// for a value a step gives that can't be given to its argument; what
/// `xtce_dyn_pack` gives for a step's meta-command that can't be packed;
/// or `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_FOREIGN` for a
/// handle that isn't the mission's.
#[ffi_export]
pub fn xtce_dyn_pack_block(
    m: &xtce_dyn_mission,
    h: xtce_dyn_block,
    f: xtce_dyn_packet_fn,
    ctx: *mut c_void,
    step: Option<&mut usize>,
) -> xtce_dyn_result {
    let mut at = usize::MAX;
    let r = guard(|| {
        let b = match block_of(m, h) {
            Ok(b) => b,
            Err(e) => return e,
        };
        let packed = m.m.pack_block(b, |p| f(ctx, p.as_ptr(), p.len()));
        let Err(e) = packed else {
            return OK;
        };
        at = e.step;
        match *e.error {
            BlockFault::Value { argument, .. } => xtce_dyn_result {
                n: e.step,
                mission: number(&m.m),
                at: h.index,
                member: argument,
                ..fail(XTCE_DYN_STATUS_SET, XTCE_DYN_ERROR_BLOCK_STEP_VALUE)
            },
            BlockFault::Run(ref r) => {
                let node = m.m.block_step_command(b, e.step);
                run_error(&m.m, r, Some(node))
            }
            // A kind of failure added later, as a packing's.
            _ => run_error(&m.m, &RunError::Foreign, None),
        }
    });
    if let Some(step) = step {
        *step = at;
    }
    r
}

/// Writes the message of an `XTCE_DYN_ERROR_BLOCK_STEP_VALUE`: given the
/// mission, the block and step it is about and why the value can't be
/// given, found by giving it again, as packing the block gave it.
///
/// # Arguments
///
/// * `r` - The result.
/// * `m` - The mission the result is of, if it was given.
/// * `f` - Where the message goes.
///
/// # Errors
///
/// Fails if writing fails, which writing to a buffer, as `describe`
/// does, never does.
pub(super) fn describe_step_value(
    r: &xtce_dyn_result,
    m: Option<&Mission>,
    f: &mut dyn fmt::Write,
) -> fmt::Result {
    let found = m.and_then(|m| {
        let b = m.block_from_raw(r.mission, r.at)?;
        let (name, value) =
            m.block_steps(b).get(r.n)?.arguments.get(r.member)?;
        let node = m.block_step_command(b, r.n);
        let mut store = m.store();
        let why = m
            .set_field_text(&mut store, node, name, Form::Engineering, value)
            .err()?;
        Some((m.block_path(b), why))
    });
    match found {
        Some((path, why)) => write!(
            f,
            "BlockMetaCommand {path}, step {}: {why}",
            r.n.saturating_add(1)
        ),
        None => write!(
            f,
            "a value step {} of a BlockMetaCommand gives can't be given to \
             its argument (block number {} of the mission, value number \
             {}; give the mission for their names)",
            r.n.saturating_add(1),
            r.at,
            r.member.saturating_add(1)
        ),
    }
}
