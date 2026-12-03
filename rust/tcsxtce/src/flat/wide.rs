//! Integers of more than 64 bits as raw fields, in byte slices: the C
//! interface's `xtce_pk_wide_` functions, on [`crate::bn`].
//!
//! A field or value is a slice of bytes, least significant first, and two's
//! complement when it is a signed value; a raw field of `bits` bits is held
//! the same way, unsigned.  The functions change the slice in place, as C's
//! do, and the const-generic `wide_` functions of [`crate::packet`], which
//! generated Rust calls, are these on a copy of their bnum integer.

use crate::bn::{self, In};
use crate::packet::{rounded, IntEncoding, PacketError, Result, Rounding};

/// The bytes of a 64-bit unsigned integer, to compare it with a wider
/// one.
///
/// # Arguments
///
/// * `v` - The integer.
///
/// # Returns
///
/// Its bytes, least significant first.
pub fn le64_u(v: u64) -> [u8; 8] {
    v.to_le_bytes()
}

/// The bytes of a 64-bit signed integer, to compare it with a wider one.
///
/// # Arguments
///
/// * `v` - The integer.
///
/// # Returns
///
/// Its bytes, least significant first, two's complement.
pub fn le64_i(v: i64) -> [u8; 8] {
    v.to_le_bytes()
}

/// The number of bits in an integer of `v`'s size.
fn width(v: &[u8]) -> u32 {
    (8 * v.len()) as u32
}

/// Clears the bits of an integer from bit `k` up.
///
/// # Arguments
///
/// * `v` - The integer, least significant byte first.
/// * `k` - The first bit to clear.
pub fn keep(v: &mut [u8], k: u32) {
    let drop = width(v).wrapping_sub(k);
    bn::unbounded_shl(v, In::Out, drop);
    bn::unbounded_shr(v, In::Out, false, drop);
}

/// Converts a raw field to its value in place, as
/// [`to_signed`](crate::packet::to_signed) does.
///
/// # Arguments
///
/// * `v`    - The raw field; replaced by its value, two's complement.
/// * `bits` - The field's size in bits.
/// * `enc`  - Its integer encoding.
pub fn to_signed(v: &mut [u8], bits: u32, enc: IntEncoding) {
    let k = width(v).wrapping_sub(bits);
    if enc == IntEncoding::Unsigned || !bn::bit(v, bits.wrapping_sub(1)) {
        return;
    }
    match enc {
        IntEncoding::TwosComplement => {
            bn::wrapping_shl(v, In::Out, k);
            bn::wrapping_shr(v, In::Out, true, k);
            return;
        }
        IntEncoding::OnesComplement => bn::not(v, In::Out),
        _ => {}
    }
    keep(v, bits.wrapping_sub(1));
    bn::wrapping_neg(v, In::Out);
}

/// Checks that an unsigned value fits in a field.
///
/// # Arguments
///
/// * `v`     - The value, least significant byte first.
/// * `bits`  - The field's size in bits.
/// * `field` - The field's name, for errors.
///
/// # Errors
///
/// `OutOfRange` if it does not fit in `bits` bits.
pub fn from_unsigned(v: &[u8], bits: u32, field: &'static str) -> Result<()> {
    if bn::bit_width(v) > bits {
        return Err(PacketError::OutOfRange { field });
    }
    Ok(())
}

/// Converts a signed value to its raw field in place, as
/// [`from_signed`](crate::packet::from_signed) does.
///
/// # Arguments
///
/// * `v`     - The value, two's complement; replaced by the raw field.
///             When it fails, a ones' complement or sign-magnitude value is
///             left as its magnitude, as C leaves it.
/// * `bits`  - The field's size in bits.
/// * `enc`   - Its integer encoding.
/// * `field` - The field's name, for errors.
///
/// # Errors
///
/// `OutOfRange` if the encoding can't hold the value in `bits` bits.
pub fn from_signed(
    v: &mut [u8],
    bits: u32,
    enc: IntEncoding,
    field: &'static str,
) -> Result<()> {
    let neg = bn::is_negative(v, true);
    let top = width(v).wrapping_sub(bits).wrapping_add(1);
    let out = Err(PacketError::OutOfRange { field });
    match enc {
        IntEncoding::Unsigned if neg => out,
        IntEncoding::Unsigned => from_unsigned(v, bits, field),
        IntEncoding::TwosComplement => {
            // It fits if the bits from its sign bit up are all the same.
            let same = if neg {
                bn::leading_ones(v)
            } else {
                bn::leading_zeros(v)
            };
            if same < top {
                return out;
            }
            keep(v, bits);
            Ok(())
        }
        _ => {
            bn::unsigned_abs(v, In::Out, true);
            if bn::leading_zeros(v) < top {
                return out;
            }
            if !neg {
                return Ok(());
            }
            if enc == IntEncoding::SignMagnitude {
                bn::set_bit(v, bits.wrapping_sub(1), true);
            } else {
                bn::not(v, In::Out);
                keep(v, bits);
            }
            Ok(())
        }
    }
}

/// [`int_to_f64`](crate::packet::int_to_f64) for a raw field of more than
/// 64 bits: rounded to the nearest double, ties to even, as bnum converts.
///
/// # Arguments
///
/// * `raw`     - The raw field; [`In::Out`] is `scratch`.
/// * `bits`    - The bits of the field.
/// * `enc`     - Its integer encoding.
/// * `scratch` - Room for the field's value, of the field's size.
///
/// # Returns
///
/// The value as a double.
pub fn to_double(
    raw: In,
    bits: u32,
    enc: IntEncoding,
    scratch: &mut [u8],
) -> f64 {
    if enc == IntEncoding::Unsigned {
        return bn::to_f64(raw.view(scratch), false);
    }
    if let In::Bytes(b) = raw {
        scratch.copy_from_slice(b);
    }
    to_signed(scratch, bits, enc);
    bn::to_f64(scratch, true)
}

/// [`f64_to_int`](crate::packet::f64_to_int) for a raw field of more than
/// 64 bits: rounds an engineering value to the field.
///
/// # Arguments
///
/// * `x`     - The engineering value, after any inverse calibrator.
/// * `bits`  - The bits of the field.
/// * `enc`   - Its integer encoding.
/// * `mode`  - How it is rounded.
/// * `field` - The field's name, for errors.
/// * `out`   - The raw field.
///
/// # Errors
///
/// `OutOfRange` unless the field holds the rounded value.
pub fn double_to_wide(
    x: f64,
    bits: u32,
    enc: IntEncoding,
    mode: Rounding,
    field: &'static str,
    out: &mut [u8],
) -> Result<()> {
    let unsigned = enc == IntEncoding::Unsigned;
    let r = rounded(x, mode, unsigned);
    // 2 to the power of the bits in the field's bytes, past any double
    // from 1024.
    let n = width(out);
    let lim = if n < 1024 {
        f64::from_bits(u64::from(1023 + n) << 52)
    } else {
        f64::INFINITY
    };
    let fail = Err(PacketError::OutOfRange { field });
    if !r.is_finite() {
        return fail;
    }
    if unsigned {
        if r < 0.0 || r >= lim {
            return fail;
        }
        bn::from_f64(out, false, r);
        return from_unsigned(out, bits, field);
    }
    if r < -lim / 2.0 || r >= lim / 2.0 {
        return fail;
    }
    bn::from_f64(out, true, r);
    from_signed(out, bits, enc, field)
}

/// [`bcd_decode`](crate::packet::bcd_decode) for a raw field of more than
/// 64 bits, in place.
///
/// # Arguments
///
/// * `v`       - The raw field; replaced by its value.
/// * `bits`    - The field's size in bits.
/// * `packed`  - Whether it is packed BCD.
/// * `field`   - The field's name, for errors.
/// * `scratch` - Room to work in, of `v`'s size.  One of another size (as
///               the C interface gives when C's scratch is `v`) gives 0,
///               as C does then.
///
/// # Errors
///
/// `InvalidValue` for any bits that are not BCD.
pub fn bcd_decode(
    v: &mut [u8],
    bits: u32,
    packed: bool,
    field: &'static str,
    scratch: &mut [u8],
) -> Result<()> {
    let width = if packed { 4 } else { 8 };
    if scratch.len() != v.len() {
        v.fill(0);
        return Ok(());
    }
    scratch.copy_from_slice(v);
    v.fill(0);
    let mut shift = bits;
    while shift >= width {
        shift -= width;
        let d = (0..width)
            .fold(0, |d, i| d | u32::from(bn::bit(scratch, shift + i)) << i);
        if d > 9 {
            return Err(PacketError::InvalidValue { field });
        }
        bn::mul_small(v, In::Out, 10, d);
    }
    Ok(())
}

/// [`bcd_encode`](crate::packet::bcd_encode) for an unsigned value of more
/// than 64 bits, in place.
///
/// # Arguments
///
/// * `v`       - The value; replaced by the BCD field.
/// * `bits`    - The field's size in bits.
/// * `packed`  - Whether it is packed BCD.
/// * `field`   - The field's name, for errors.
/// * `scratch` - Room to work in, of `v`'s size.  One of another size (as
///               the C interface gives when C's scratch is `v`) gives 0,
///               as C does then.
///
/// # Errors
///
/// `OutOfRange` unless the field's digits hold the value.
pub fn bcd_encode(
    v: &mut [u8],
    bits: u32,
    packed: bool,
    field: &'static str,
    scratch: &mut [u8],
) -> Result<()> {
    let width = if packed { 4 } else { 8 };
    if scratch.len() != v.len() {
        v.fill(0);
        return Ok(());
    }
    scratch.copy_from_slice(v);
    v.fill(0);
    for i in 0..bits / width {
        let d = bn::div_small(scratch, In::Out, 10);
        for k in 0..4 {
            if (d >> k) & 1 != 0 {
                bn::set_bit(v, i * width + k, true);
            }
        }
    }
    // Whatever is left is more than the digits hold.
    if !bn::is_zero(scratch) {
        return Err(PacketError::OutOfRange { field });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_encodings_round_trip() {
        for enc in [
            IntEncoding::TwosComplement,
            IntEncoding::SignMagnitude,
            IntEncoding::OnesComplement,
        ] {
            for x in [-5i128, -1, 0, 1, 77, -(1 << 70), (1 << 70) - 1] {
                let mut v = x.to_le_bytes();
                from_signed(&mut v, 72, enc, "f").unwrap();
                to_signed(&mut v, 72, enc);
                assert_eq!(i128::from_le_bytes(v), x, "{enc:?} {x}");
            }
            let mut v = (1i128 << 71).to_le_bytes();
            assert!(from_signed(&mut v, 72, enc, "f").is_err());
        }
    }

    #[test]
    fn bcd_round_trips() {
        let mut s = [0u8; 16];
        let mut v = 123_456_789_012_345_678_901u128.to_le_bytes();
        bcd_encode(&mut v, 84, true, "f", &mut s).unwrap();
        assert_eq!(u128::from_le_bytes(v), 0x123_4567_8901_2345_6789_01);
        bcd_decode(&mut v, 84, true, "f", &mut s).unwrap();
        assert_eq!(u128::from_le_bytes(v), 123_456_789_012_345_678_901);
        let mut bad = 0xau128.to_le_bytes();
        assert!(bcd_decode(&mut bad, 84, true, "f", &mut s).is_err());
        let mut big = u128::MAX.to_le_bytes();
        assert!(bcd_encode(&mut big, 84, true, "f", &mut s).is_err());
    }

    #[test]
    fn doubles_convert() {
        let mut out = [0u8; 16];
        let enc = IntEncoding::TwosComplement;
        double_to_wide(-2.5, 72, enc, Rounding::HalfAway, "f", &mut out)
            .unwrap();
        let mut s = [0u8; 16];
        assert_eq!(to_double(In::Bytes(&out), 72, enc, &mut s), -3.0);
        assert!(double_to_wide(
            1e30,
            72,
            enc,
            Rounding::HalfAway,
            "f",
            &mut out
        )
        .is_err());
        assert!(double_to_wide(
            f64::NAN,
            72,
            IntEncoding::Unsigned,
            Rounding::Trunc,
            "f",
            &mut out
        )
        .is_err());
    }
}
