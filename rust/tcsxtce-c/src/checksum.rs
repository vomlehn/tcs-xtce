//! Error detection: `xtce_pk_checksum_spec` and the checksums, on
//! [`tcsxtce::packet::checksum`].

use core::ffi::{c_int, c_uint, c_void};

use safer_ffi::prelude::*;
use tcsxtce::flat;
use tcsxtce::packet::{self, Checksum, PacketError, Result};

use crate::error::{
    give, xtce_pk_error, Name, FIELD, XTCE_PK_CHECKSUM_FAILED,
    XTCE_PK_NO_ALGORITHM,
};

/// A CRC, `XTCE_PK_CRC`.
pub const XTCE_PK_CRC: c_int = 0;
/// Bytes summed, modulo 2^bits.
pub const XTCE_PK_SUM: c_int = 1;
/// The BSD sum checksum (`checksum-unix-sum:bsd`).
pub const XTCE_PK_UNIX_SUM: c_int = 2;
/// Fletcher's checksum of `bits` bits, B above A
/// (`checksum-fletcher:b-first`).
pub const XTCE_PK_FLETCHER: c_int = 3;
/// Adler-32.
pub const XTCE_PK_ADLER32: c_int = 4;
/// Luhn's check digit of decimal digits, one per 4 bits.
pub const XTCE_PK_LUHN: c_int = 5;
/// Verhoeff's check digit.
pub const XTCE_PK_VERHOEFF: c_int = 6;
/// Damm's check digit.
pub const XTCE_PK_DAMM: c_int = 7;
/// The exclusive or of `bits`-bit words.
pub const XTCE_PK_XOR: c_int = 8;
/// The parity bit.
pub const XTCE_PK_PARITY: c_int = 9;
/// The application's function `custom`.
pub const XTCE_PK_CUSTOM: c_int = 10;
/// RFC 1071's ones' complement sum of `bits`-bit words, complemented
/// (`checksum-sum:ones-complement`).
pub const XTCE_PK_SUM_ONES: c_int = 11;
/// The System V sum checksum (`checksum-unix-sum:sysv`).
pub const XTCE_PK_UNIX_SUM_SYSV: c_int = 12;
/// RFC 1146's Fletcher checksum of `bits` bits, A first
/// (`checksum-fletcher:a-first`).
pub const XTCE_PK_FLETCHER_A_FIRST: c_int = 13;
/// Fletcher's checksum of `bits` bits, B above A, of little-endian 16-bit
/// words (`checksum-fletcher:b-first-little-endian`).
pub const XTCE_PK_FLETCHER_LE: c_int = 14;

/// A CRC's data taken in the order its bytes come, its `data_word`.
pub const XTCE_PK_DATA_IN_ORDER: c_int = 0;
/// A CRC's data taken as little-endian words of the CRC's width
/// (`--resolve-open data-reflect-word:crc-width`).
pub const XTCE_PK_DATA_CRC_WIDTH: c_int = 1;
/// A CRC's data taken as one little-endian word, all it covers
/// (`--resolve-open data-reflect-word:whole-data`).
pub const XTCE_PK_DATA_WHOLE_DATA: c_int = 2;

/// Bits left over from a CRC's little-endian words refused, its
/// `data_tail` (`--resolve-open data-reflect-tail:reject`).
pub const XTCE_PK_TAIL_REJECT: c_int = 0;
/// Bits left over padded with zeros before them to a word
/// (`pad-front`).
pub const XTCE_PK_TAIL_PAD_FRONT: c_int = 1;
/// Bits left over padded with zeros after them to a word (`pad-back`).
pub const XTCE_PK_TAIL_PAD_BACK: c_int = 2;
/// Bits left over taken in the order they come (`leave`).
pub const XTCE_PK_TAIL_LEAVE: c_int = 3;

/// A custom checksum: stores the value of the bits from `start` to `end`
/// of the packet at `data` in `*out` and returns true, or returns false
/// if it can't compute it, which fails the packet with
/// `XTCE_PK_CHECKSUM_FAILED`.
pub type xtce_pk_checksum_fn =
    Option<extern "C" fn(*const u8, usize, usize, *mut u64) -> bool>;

/// A custom checksum, as `xtce_pk_checksum_fn`, given first the `ctx` its
/// call was given, such as the algorithm's inputs.
pub type xtce_pk_checksum_ctx_fn = Option<
    extern "C" fn(*const c_void, *const u8, usize, usize, *mut u64) -> bool,
>;

/// An XTCE ErrorDetectCorrect algorithm and its parameters.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_pk_checksum_spec {
    /// The algorithm, an `XTCE_PK_*` kind.
    pub kind: c_int,
    /// The CRC's width, or the bits of a sum, Fletcher or XOR.
    pub bits: c_uint,
    /// The CRC's polynomial.
    pub poly: u64,
    /// The CRC's initial value.
    pub init: u64,
    /// What the CRC's remainder is XORed with.
    pub final_xor: u64,
    /// Whether the CRC reflects each byte of data.
    pub reflect_data: bool,
    /// Whether the CRC reflects its remainder.
    pub reflect_remainder: bool,
    /// Whether the parity is odd.
    pub odd: bool,
    /// The application's function, for `XTCE_PK_CUSTOM`.
    pub custom: xtce_pk_checksum_fn,
    /// Whether the CRC swaps the bytes of its remainder, after
    /// `reflect_remainder`'s reflection if both are set; last, so that
    /// an initializer written before it was added leaves it false.
    pub swap_remainder: bool,
    /// How the CRC's data is cut into little-endian words, an
    /// `XTCE_PK_DATA_*`; `XTCE_PK_DATA_IN_ORDER`, 0, leaves its bytes in
    /// the order they come, as an initializer written before it was
    /// added does.
    pub data_word: c_int,
    /// What the CRC does with bits left over from its little-endian
    /// words, an `XTCE_PK_TAIL_*`; unused with `XTCE_PK_DATA_IN_ORDER`.
    pub data_tail: c_int,
    /// The name of the custom algorithm `custom` computes, which an
    /// `XTCE_PK_CHECKSUM_FAILED` error gives as its `detail`, or NULL;
    /// last, so that an initializer written before it was added leaves it
    /// NULL.
    pub custom_name: Name,
}

/// Calls a C custom checksum.
///
/// # Arguments
///
/// * `f` - Calls the function with where the checksum goes.
///
/// # Returns
///
/// The checksum, or `None` if the function returned false.
fn call_sum(f: impl FnOnce(*mut u64) -> bool) -> Option<u64> {
    let mut v = 0;
    f(&mut v).then_some(v)
}

/// Gives how a C spec's CRC takes its data.
///
/// # Arguments
///
/// * `s` - The spec.
///
/// # Returns
///
/// `Some(None)` for its bytes in order, `Some(Some(..))` for
/// little-endian words, and `None` for a `data_word` or `data_tail` no
/// runtime has.
fn data_order(
    s: &xtce_pk_checksum_spec,
) -> Option<Option<packet::LittleEndian>> {
    use packet::{DataTail, DataWord};
    let word = match s.data_word {
        XTCE_PK_DATA_IN_ORDER => return Some(None),
        XTCE_PK_DATA_CRC_WIDTH => DataWord::CrcWidth,
        XTCE_PK_DATA_WHOLE_DATA => DataWord::WholeData,
        _ => return None,
    };
    let tail = match s.data_tail {
        XTCE_PK_TAIL_REJECT => DataTail::Reject,
        XTCE_PK_TAIL_PAD_FRONT => DataTail::PadFront,
        XTCE_PK_TAIL_PAD_BACK => DataTail::PadBack,
        XTCE_PK_TAIL_LEAVE => DataTail::Leave,
        _ => return None,
    };
    Some(Some(packet::LittleEndian { word, tail }))
}

/// Gives the Rust runtime's algorithm that a C spec gives, other than a
/// custom one.
///
/// # Arguments
///
/// * `s` - The spec.
///
/// # Returns
///
/// The algorithm, or `None` for a custom one, a kind no runtime has, or
/// a CRC's `data_word` or `data_tail` no runtime has.
fn algorithm(s: &xtce_pk_checksum_spec) -> Option<Checksum> {
    Some(match s.kind {
        XTCE_PK_CRC => Checksum::Crc {
            width: s.bits,
            poly: s.poly,
            init: s.init,
            final_xor: s.final_xor,
            reflect_data: s.reflect_data,
            reflect_remainder: s.reflect_remainder,
            swap_remainder: s.swap_remainder,
            little_endian: data_order(s)?,
        },
        XTCE_PK_SUM => Checksum::Sum(s.bits),
        XTCE_PK_UNIX_SUM => Checksum::UnixSum,
        XTCE_PK_FLETCHER => Checksum::Fletcher(s.bits),
        XTCE_PK_ADLER32 => Checksum::Adler32,
        XTCE_PK_LUHN => Checksum::Luhn,
        XTCE_PK_VERHOEFF => Checksum::Verhoeff,
        XTCE_PK_DAMM => Checksum::Damm,
        XTCE_PK_XOR => Checksum::Xor(s.bits),
        XTCE_PK_PARITY => Checksum::Parity(s.odd),
        XTCE_PK_SUM_ONES => Checksum::SumOnes(s.bits),
        XTCE_PK_UNIX_SUM_SYSV => Checksum::UnixSumSysv,
        XTCE_PK_FLETCHER_A_FIRST => Checksum::FletcherAFirst(s.bits),
        XTCE_PK_FLETCHER_LE => Checksum::FletcherLe(s.bits),
        _ => return None,
    })
}

/// Computes the checksum a C spec gives over bits of a packet.  A kind no
/// runtime has fails as a custom checksum with no function does.
///
/// # Arguments
///
/// * `s`     - The spec.
/// * `data`  - The packet.
/// * `start` - The first bit the checksum covers.
/// * `end`   - The bit past the last it covers.
///
/// # Returns
///
/// The checksum.
///
/// # Errors
///
/// As [`compute_skip`].
pub fn compute(
    s: &xtce_pk_checksum_spec,
    data: &[u8],
    start: usize,
    end: usize,
) -> Result<u64> {
    compute_skip(s, data, start, end, 0, 0)
}

/// Computes the checksum a C spec gives over bits of a packet less a hole
/// in them, as [`packet::checksum_skip`] does.
///
/// # Arguments
///
/// * `s`         - The spec.
/// * `data`      - The packet.
/// * `start`     - The first bit the checksum covers.
/// * `end`       - The bit past the last it covers.
/// * `skip`      - The first bit of the hole.
/// * `skip_bits` - The bits of the hole; 0 for none.
///
/// # Returns
///
/// The checksum.
///
/// # Errors
///
/// `InvalidValue` for a Luhn, Verhoeff or Damm digit that isn't decimal;
/// `NoAlgorithm` for a custom checksum with no function or with a hole,
/// or a kind no runtime has; and `ChecksumFailed` when a custom
/// checksum's function returns false.
pub fn compute_skip(
    s: &xtce_pk_checksum_spec,
    data: &[u8],
    start: usize,
    end: usize,
    skip: usize,
    skip_bits: usize,
) -> Result<u64> {
    match (algorithm(s), s.custom) {
        (Some(a), _) => {
            packet::checksum_skip(&a, data, start, end, skip, skip_bits, FIELD)
        }
        (None, Some(f)) if s.kind == XTCE_PK_CUSTOM && skip_bits == 0 => {
            flat::custom_checksum(
                |d: &[u8], a, b| call_sum(|v| f(d.as_ptr(), a, b, v)),
                data,
                start,
                end,
            )
            .ok_or(PacketError::ChecksumFailed {
                field: FIELD,
                algorithm: FIELD,
            })
        }
        _ => Err(PacketError::NoAlgorithm { name: FIELD }),
    }
}

/// Computes a custom checksum given `ctx`.
///
/// # Arguments
///
/// * `f`     - The checksum, or `None` when the application hasn't set it.
/// * `ctx`   - What `f` is given first.
/// * `data`  - The packet.
/// * `start` - The first bit it covers.
/// * `end`   - The bit past the last it covers.
///
/// # Returns
///
/// The checksum.
///
/// # Errors
///
/// `NoAlgorithm` when `f` is `None`, and `ChecksumFailed` when it returns
/// false.
pub fn compute_ctx(
    f: xtce_pk_checksum_ctx_fn,
    ctx: *const c_void,
    data: &[u8],
    start: usize,
    end: usize,
) -> Result<u64> {
    let f = f.ok_or(PacketError::NoAlgorithm { name: FIELD })?;
    flat::custom_checksum(
        |d: &[u8], a, b| call_sum(|v| f(ctx, d.as_ptr(), a, b, v)),
        data,
        start,
        end,
    )
    .ok_or(PacketError::ChecksumFailed {
        field: FIELD,
        algorithm: FIELD,
    })
}

/// Gives C a custom checksum computed given `ctx`, recording the error,
/// which names the algorithm as its detail.
///
/// # Arguments
///
/// * `got` - What [`compute_ctx`] gave.
/// * `f`   - The checksum field, for the error.
/// * `alg` - The custom algorithm, for the error.
/// * `err` - The error to fill in, or `None`.
/// * `out` - Filled in with the checksum.
///
/// # Returns
///
/// 0, or the error's code.
pub fn answer_ctx(
    got: Result<u64>,
    f: Name,
    alg: Name,
    mut err: Option<&mut xtce_pk_error>,
    out: &mut u64,
) -> c_int {
    let code = give(err.as_deref_mut(), got, f, out);
    if code == XTCE_PK_CHECKSUM_FAILED {
        if let Some(e) = err {
            e.detail = alg;
        }
    }
    code
}

/// Gives C the checksum a C spec gives, recording the error: a kind no
/// runtime has names itself as the error's detail.
///
/// # Arguments
///
/// * `s`   - The spec.
/// * `got` - What [`compute`] gave.
/// * `f`   - The checksum field, for the error.
/// * `err` - The error to fill in, or `None`.
/// * `out` - Filled in with the checksum.
///
/// # Returns
///
/// 0, or the error's code.
pub fn answer(
    s: &xtce_pk_checksum_spec,
    got: Result<u64>,
    f: Name,
    mut err: Option<&mut xtce_pk_error>,
    out: &mut u64,
) -> c_int {
    let code = give(err.as_deref_mut(), got, f, out);
    let known = algorithm(s).is_some() || s.kind == XTCE_PK_CUSTOM;
    if code == XTCE_PK_CHECKSUM_FAILED {
        if let Some(e) = err {
            e.detail = s.custom_name;
        }
    } else if code == XTCE_PK_NO_ALGORITHM && !known {
        if let Some(e) = err {
            // Not from the generator, which writes only the kinds above: a
            // spec built or damaged by hand.
            e.detail = Some(c!("unknown checksum kind"));
        }
    }
    code
}

/// Gets a word of data for a checksum, stopping at bit `end` and padding
/// with zero bits.
///
/// # Arguments
///
/// * `data`  - The packet.
/// * `q`     - The bit the word starts at.
/// * `end`   - The bit past the last the checksum covers.
/// * `width` - The word's size in bits, 1 to 64.
/// * `n`     - Filled in with the number of data bits in the word.
///
/// # Returns
///
/// The word, its first bit most significant.
#[ffi_export]
pub fn xtce_pk_word_at(
    data: c_slice::Ref<'_, u8>,
    q: usize,
    end: usize,
    width: c_uint,
    n: &mut c_uint,
) -> u64 {
    let (w, got) = flat::word_at(data.as_slice(), q, end, width);
    *n = got;
    w
}

/// Reverses the order of the low bits of a value, as reflected CRCs need.
///
/// # Arguments
///
/// * `v`    - The value.
/// * `bits` - How many of its low bits to reverse, up to 64.
///
/// # Returns
///
/// Those bits in reverse order; higher bits of `v` are dropped.
#[ffi_export]
pub fn xtce_pk_reflect(v: u64, bits: c_uint) -> u64 {
    flat::reflect(v, bits)
}

/// Computes an XTCE ErrorDetectCorrect algorithm over bits of a packet.
///
/// # Arguments
///
/// * `s`     - The algorithm and its parameters.
/// * `data`  - The packet, at least to bit `end`.
/// * `start` - The first bit the checksum covers.
/// * `end`   - The bit past the last it covers; before `start`, none.
/// * `f`     - The checksum field, for the error.
/// * `err`   - The error to fill in, or NULL.
/// * `out`   - Filled in with the checksum.
///
/// # Returns
///
/// 0, `XTCE_PK_INVALID_VALUE` or `XTCE_PK_NO_ALGORITHM`.
#[ffi_export]
pub fn xtce_pk_checksum(
    s: &xtce_pk_checksum_spec,
    data: c_slice::Ref<'_, u8>,
    start: usize,
    end: usize,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut u64,
) -> c_int {
    let got = compute(s, data.as_slice(), start, end);
    answer(s, got, f, err, out)
}
