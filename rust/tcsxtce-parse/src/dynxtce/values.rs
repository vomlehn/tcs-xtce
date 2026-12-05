//! Lone values of a type, outside any container: how many scalar values
//! one is, their types, and encoding them to bytes and decoding them
//! back, as a container packs and unpacks a field of the type.

use std::sync::Arc;

use crate::buffer::Buffer;
use crate::model::{Count, Encoding, VType};
use crate::packet::{BitReader, BitWriter, PacketError};

use crate::dynxtce::api::{self, Datum, RunError, SetError};
use crate::dynxtce::interp::{self, Bufs, Val, Values};

/// Storage for encoding and decoding values of one type, made once so
/// that neither allocates: the value, the bytes it encodes into, and
/// what decoding reuses.
#[derive(Debug)]
pub struct ValueSpace {
    /// The number of the mission it belongs to.
    pub(crate) mission: u64,
    /// The place of its type in the mission's list.
    pub(crate) ty: usize,
    /// The value, with the room the type's largest needs.
    val: Val,
    /// The bytes encoding writes.
    buf: Buffer,
    /// The values sizes come from: none, as a lone value has no packet.
    vals: Values,
    /// What decoding reuses.
    bufs: Bufs,
}

/// Gives an array's shape when its size is fixed.
///
/// # Arguments
///
/// * `e` - The array's encoding.
///
/// # Returns
///
/// Each dimension's size, or `None` if another value gives a size.
fn fixed_shape(e: &crate::model::ArrayEnc) -> Option<Vec<i64>> {
    if !e.shape.is_empty() {
        return Some(e.shape.clone());
    }
    match &e.count {
        Count::Int(n) if e.dims <= 1 => Some(vec![*n]),
        _ => None,
    }
}

/// Lists the scalar values a value of a type is, in order: an
/// aggregate's members depth-first and an array's elements, the last
/// index fastest.
///
/// # Arguments
///
/// * `path` - The path of the value so far, empty for the whole.
/// * `vt`   - Its type.
/// * `out`  - Where each scalar's path and type go.
///
/// # Returns
///
/// `None` if an array in it has no fixed size.
pub(crate) fn scalars(
    path: &str,
    vt: &Arc<VType>,
    out: &mut Vec<(String, Arc<VType>)>,
) -> Option<()> {
    match &vt.enc {
        Encoding::Aggregate(a) => {
            // A member a copy is fixed at is no value of it.
            for m in a.members.iter().filter(|m| m.fixed.is_none()) {
                let p = if path.is_empty() {
                    m.name.clone()
                } else {
                    format!("{path}.{}", m.name)
                };
                scalars(&p, &m.vtype, out)?;
            }
            Some(())
        }
        Encoding::Array(a) => {
            let shape = fixed_shape(a)?;
            let total: i64 = shape.iter().product();
            let mut index = vec![0i64; shape.len()];
            for _ in 0..total {
                let mut p = path.to_string();
                for (k, i) in index.iter().enumerate() {
                    let at = a.starts.get(k).copied().unwrap_or(0) + i;
                    p.push_str(&format!("[{at}]"));
                }
                scalars(&p, &a.elem, out)?;
                // The last index fastest, as XTCE flattens arrays.
                for k in (0..shape.len()).rev() {
                    index[k] += 1;
                    if index[k] < shape[k] {
                        break;
                    }
                    index[k] = 0;
                }
            }
            Some(())
        }
        _ => {
            out.push((path.to_string(), vt.clone()));
            Some(())
        }
    }
}

/// Gives the most bits a value of a type encodes into.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// The bits, or `None` if nothing bounds them.
pub(crate) fn most_bits(vt: &VType) -> Option<i64> {
    match &vt.enc {
        Encoding::Array(e) => {
            let n = e.count.max_total();
            if n <= 0 && !matches!(e.count, Count::Int(0)) {
                return None;
            }
            let gaps = (n - 1).max(0) * e.gap.max_total();
            Some(n * most_bits(&e.elem)? + gaps)
        }
        Encoding::Aggregate(e) => match &e.transform {
            Some(t) => Some(t.bits()),
            None => {
                let mut sum = e.pad;
                for m in &e.members {
                    sum += m.skip + most_bits(&m.vtype)?;
                }
                Some(sum)
            }
        },
        Encoding::String(e) => (e.max_bits > 0).then_some(e.max_bits),
        Encoding::Binary(e) => {
            (!e.rest && !e.embedded && e.bits > 0).then_some(e.bits)
        }
        e => Some(e.bits()),
    }
}

impl ValueSpace {
    /// Makes storage for values of a type.
    ///
    /// # Arguments
    ///
    /// * `mission` - The number of the type's mission.
    /// * `ty`      - The type's place in the mission's list.
    /// * `vt`      - The type.
    /// * `plan`    - The mission's plan, whose functions the application
    ///               has supplied are copied now so that taking them again
    ///               doesn't allocate.
    ///
    /// # Returns
    ///
    /// The storage.
    pub(crate) fn new(
        mission: u64,
        ty: usize,
        vt: &VType,
        plan: &interp::Plan,
    ) -> Self {
        let mut val = plan.template(vt);
        fill_counts(vt, &mut val);
        let bytes = most_bits(vt).map_or(0, |b| ((b + 7) / 8) as usize);
        // The bytes decoded and encoded before they are converted grow as
        // they need, for a value with no largest size of its own in a
        // mission read with dynamic allocations.
        let work = plan.room(bytes);
        let (depth, cap) = interp::xform_nesting(vt);
        let mut vals = Values::new(Vec::new());
        vals.prepare(plan.hooks(), plan.rules);
        ValueSpace {
            mission,
            ty,
            val,
            buf: Buffer::with_capacity(bytes + 8),
            vals,
            bufs: Bufs {
                wire: Vec::with_capacity(4 * work + 8),
                text: String::with_capacity(4 * work + 8),
                xforms: (0..depth).map(|_| Vec::with_capacity(cap)).collect(),
            },
        }
    }
}

/// Marks every element of each array of fixed size as present.
///
/// # Arguments
///
/// * `vt` - The type.
/// * `v`  - Storage for a value of it.
fn fill_counts(vt: &VType, v: &mut Val) {
    match (&vt.enc, v) {
        (Encoding::Aggregate(e), Val::Agg(ms)) => {
            for (m, x) in e.members.iter().zip(ms) {
                fill_counts(&m.vtype, x);
            }
        }
        (Encoding::Array(e), Val::Arr(all, used)) => {
            if let Some(shape) = fixed_shape(e) {
                *used = (shape.iter().product::<i64>() as usize).min(all.len());
            }
            for x in all.iter_mut() {
                fill_counts(&e.elem, x);
            }
        }
        _ => {}
    }
}

/// Calls a function on each scalar of a value, in the order
/// [`scalars`] lists them.
///
/// # Arguments
///
/// * `vt` - The value's type.
/// * `v`  - The value.
/// * `f`  - The function, given each scalar's type and storage.
///
/// # Errors
///
/// The function's first.
fn each_scalar<E>(
    vt: &VType,
    v: &mut Val,
    f: &mut dyn FnMut(&VType, &mut Val) -> Result<(), E>,
) -> Result<(), E> {
    match (&vt.enc, v) {
        (Encoding::Aggregate(e), Val::Agg(ms)) => {
            for (m, x) in e.members.iter().zip(ms) {
                if m.fixed.is_none() {
                    each_scalar(&m.vtype, x, f)?;
                }
            }
            Ok(())
        }
        (Encoding::Array(e), Val::Arr(all, used)) => {
            for x in &mut all[..*used] {
                each_scalar(&e.elem, x, f)?;
            }
            Ok(())
        }
        (_, x) => f(vt, x),
    }
}

/// Encodes a value of a type from its scalars.
///
/// # Arguments
///
/// * `vt`     - The type.
/// * `count`  - How many scalars are given.
/// * `value`  - Gives each scalar by its place, in the order [`scalars`]
///              lists them.
/// * `space`  - Storage made for the type.
/// * `plan`   - The mission's plan: the functions the application has
///              supplied, and how values are rounded.
/// * `out`    - Where the bytes go.
///
/// # Returns
///
/// How many bytes were written: the bits, padded with zero bits to whole
/// bytes.
///
/// # Errors
///
/// Count, for the wrong number of values; Kind or OutOfRange, as setting
/// a slot of the type gives, OutOfRange also if the encoding can't hold
/// it; Short, if `out` is too small; Encode, if the runtime can't encode
/// the value otherwise.
pub(crate) fn encode<'v>(
    vt: &VType,
    count: usize,
    value: &mut dyn FnMut(usize) -> Result<Datum<'v>, SetError>,
    space: &mut ValueSpace,
    plan: &interp::Plan,
    out: &mut [u8],
) -> Result<usize, SetError> {
    let mut n = 0;
    each_scalar::<SetError>(vt, &mut space.val, &mut |_, _| {
        n += 1;
        Ok(())
    })?;
    if n != count {
        return Err(SetError::Count { want: n });
    }
    let mut i = 0;
    each_scalar(vt, &mut space.val, &mut |t, x| {
        let d = value(i)?;
        i += 1;
        api::check_datum(t, d, plan.rules)?;
        let cap = match t.kind.as_str() {
            "string" => interp::str_cap(t),
            "binary" => interp::bytes_cap(t),
            _ => 0,
        };
        api::put_datum(t, cap, x, d)?;
        if t.wide() {
            interp::check_valid(t, x).map_err(|_| SetError::OutOfRange)?;
        }
        Ok(())
    })?;
    space.vals.prepare(plan.hooks(), plan.rules);
    let mut w = BitWriter::new(&mut space.buf);
    interp::write_value(&mut w, vt, &space.val, &space.vals).map_err(|e| {
        match e {
            PacketError::OutOfRange { .. } => SetError::OutOfRange,
            e => SetError::Encode(e),
        }
    })?;
    drop(w);
    let bytes = space.buf.as_bytes();
    if out.len() < bytes.len() {
        return Err(SetError::Short { need: bytes.len() });
    }
    out[..bytes.len()].copy_from_slice(bytes);
    Ok(bytes.len())
}

/// Decodes a value of a type into its scalars.
///
/// # Arguments
///
/// * `vt`    - The type.
/// * `field` - The number of its name, for errors.
/// * `bytes` - The bytes.
/// * `space` - Storage made for the type, which strings and binary values
///             borrow from.
/// * `plan`  - The mission's plan: the functions the application has
///             supplied, and how values are rounded.
/// * `each`  - Given each scalar's place and value, in the order [`scalars`]
///             lists them, and an enumeration's label, if its value has
///             one.
///
/// # Returns
///
/// How many bytes the value took, and how many scalars it has.
///
/// # Errors
///
/// Packet, if the bytes don't decode as the type.
pub(crate) fn decode<'s>(
    vt: &VType,
    field: u32,
    bytes: &[u8],
    space: &'s mut ValueSpace,
    plan: &interp::Plan,
    each: &mut dyn FnMut(usize, Datum<'s>, Option<&str>),
) -> Result<(usize, usize), RunError> {
    space.vals.prepare(plan.hooks(), plan.rules);
    let mut r = BitReader::new(bytes);
    interp::read_value(
        &mut r,
        vt,
        &mut space.val,
        &space.vals,
        &mut space.bufs,
    )
    .map_err(|error| RunError::Packet(interp::CodecError { error, field }))?;
    let used = r.position().div_ceil(8);
    let mut i = 0;
    walk(vt, &space.val, &mut |t, x| {
        let d = match api::to_datum(x) {
            Datum::Float(f) if crate::dynxtce::time_kind(t).is_some() => {
                Datum::Time(f)
            }
            d => d,
        };
        let label = match d {
            Datum::Enum(v) => crate::dynxtce::enum_label(t, v),
            _ => None,
        };
        each(i, d, label);
        i += 1;
    });
    Ok((used, i))
}

/// The error for decoding into room for another number of scalars than
/// the type has.
///
/// # Arguments
///
/// * `field` - The number of the type's name.
///
/// # Returns
///
/// The error.
pub(crate) fn wrong_count(field: u32) -> RunError {
    RunError::Packet(interp::CodecError {
        error: PacketError::BadSize { field: "" },
        field,
    })
}

/// Calls a function on each scalar of a value, as [`each_scalar`] does,
/// without changing it.
///
/// # Arguments
///
/// * `vt` - The value's type.
/// * `v`  - The value.
/// * `f`  - The function, given each scalar's type and value.
fn walk<'v>(vt: &VType, v: &'v Val, f: &mut dyn FnMut(&VType, &'v Val)) {
    match (&vt.enc, v) {
        (Encoding::Aggregate(e), Val::Agg(ms)) => {
            for (m, x) in e.members.iter().zip(ms) {
                if m.fixed.is_none() {
                    walk(&m.vtype, x, f);
                }
            }
        }
        (Encoding::Array(e), Val::Arr(all, used)) => {
            for x in &all[..*used] {
                walk(&e.elem, x, f);
            }
        }
        (_, x) => f(vt, x),
    }
}
