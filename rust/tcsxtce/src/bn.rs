//! Integers of any number of bytes, held as byte slices, least significant
//! byte first and two's complement when signed: what the C interface's
//! `xtce_bn_` functions compute, as the crate bnum computes them for
//! integers whose size is known when the code is compiled.
//!
//! Every function takes its integers as slices of the same length, the
//! integers' size (at least one byte), and whether they are signed, and is
//! named after the bnum method it mirrors.  A function that writes an
//! integer writes it into `out` and takes each operand as an [`In`]: its
//! own bytes, or [`In::Out`], the integer being written, which C allows as
//! an operand (`xtce_bn_wrapping_add(x, x, y, n)`).  Each such function
//! reads and writes the bytes in the order the C functions do, so that it
//! gives what they give when an operand is the output, even where C
//! documents that it mustn't be.
//!
//! A function that needs room to work takes a `scratch` slice of the
//! integers' size; one of any other size (the C interface gives an empty
//! one when the caller's scratch is one of the integers) makes it fail.
//!
//! Nothing is allocated.  A size of zero bytes, a radix of zero, and a
//! divisor of zero for [`div_small`] are not allowed, and panic.

/// [`from_str_radix`] parsed the text.
pub const OK: i32 = 0;
/// [`from_str_radix`] was given no text.
pub const EMPTY: i32 = 1;
/// [`from_str_radix`] found a character that isn't a digit of the radix.
pub const INVALID_DIGIT: i32 = 2;
/// [`from_str_radix`]'s value is above the type's largest.
pub const POS_OVERFLOW: i32 = 3;
/// [`from_str_radix`]'s value is below the type's smallest.
pub const NEG_OVERFLOW: i32 = 4;

/// An operand of a function that writes an integer.
#[derive(Debug, Clone, Copy)]
pub enum In<'a> {
    /// Bytes of its own, which don't overlap the output.
    Bytes(&'a [u8]),
    /// The output itself, as it stands when each byte is read.
    Out,
}

impl<'a> In<'a> {
    /// Gives the operand's bytes as they stand.
    ///
    /// # Arguments
    ///
    /// * `out` - The output, which [`In::Out`] stands for.
    ///
    /// # Returns
    ///
    /// The operand's own bytes, or `out`.
    pub fn view<'b>(self, out: &'b [u8]) -> &'b [u8]
    where
        'a: 'b,
    {
        match self {
            In::Bytes(b) => b,
            In::Out => out,
        }
    }

    /// Reads one byte of the operand.
    ///
    /// # Arguments
    ///
    /// * `out` - The output, which [`In::Out`] stands for.
    /// * `i`   - The byte's index.
    ///
    /// # Returns
    ///
    /// The byte.
    fn at(self, out: &[u8], i: usize) -> u8 {
        match self {
            In::Bytes(b) => b[i],
            In::Out => out[i],
        }
    }

    /// Copies the operand into the output, as C's `memmove(out, a, n)`.
    ///
    /// # Arguments
    ///
    /// * `out` - The output, all of whose bytes are written.
    fn copy_to(self, out: &mut [u8]) {
        if let In::Bytes(b) = self {
            let n = out.len();
            out.copy_from_slice(&b[..n]);
        }
    }
}

// --- bits and constants ---------------------------------------------------

/// Whether an integer is negative.
///
/// # Arguments
///
/// * `a` - The integer, least significant byte first.
/// * `s` - Whether it is signed.
///
/// # Returns
///
/// True if it is signed and its top bit is set.
pub fn is_negative(a: &[u8], s: bool) -> bool {
    s && a[a.len() - 1] & 0x80 != 0
}

/// Whether an integer is zero.
pub fn is_zero(a: &[u8]) -> bool {
    a.iter().all(|&x| x == 0)
}

/// Whether an integer is one.
pub fn is_one(a: &[u8]) -> bool {
    a[1..].iter().all(|&x| x == 0) && a[0] == 1
}

/// Whether an integer is more than zero.
pub fn is_positive(a: &[u8], s: bool) -> bool {
    !is_negative(a, s) && !is_zero(a)
}

/// The sign of an integer.
///
/// # Arguments
///
/// * `a` - The integer, least significant byte first.
/// * `s` - Whether it is signed.
///
/// # Returns
///
/// -1, 0 or 1.
pub fn signum(a: &[u8], s: bool) -> i32 {
    if is_negative(a, s) {
        -1
    } else {
        i32::from(!is_zero(a))
    }
}

/// Bit `k` of an integer, 0 being the least significant.
///
/// # Arguments
///
/// * `a` - The integer, least significant byte first.
/// * `k` - The bit's number.
///
/// # Returns
///
/// The bit; false past the integer's top.
pub fn bit(a: &[u8], k: u32) -> bool {
    let i = (k / 8) as usize;
    i < a.len() && (a[i] >> (k % 8)) & 1 != 0
}

/// Sets or clears bit `k` of an integer; nothing past its top.
///
/// # Arguments
///
/// * `a`     - The integer, least significant byte first.
/// * `k`     - The bit's number, 0 being the least significant.
/// * `value` - Whether to set it.
pub fn set_bit(a: &mut [u8], k: u32, value: bool) {
    let m = 1u8 << (k % 8);
    let i = (k / 8) as usize;
    if i >= a.len() {
        return;
    }
    if value {
        a[i] |= m;
    } else {
        a[i] &= !m;
    }
}

/// Sets an integer to zero.
pub fn zero(out: &mut [u8]) {
    out.fill(0);
}

/// Sets an integer to one.
pub fn one(out: &mut [u8]) {
    out.fill(0);
    out[0] = 1;
}

/// Sets an integer to its type's smallest value, MIN.
///
/// # Arguments
///
/// * `out` - The integer.
/// * `s`   - Whether it is signed.
pub fn min(out: &mut [u8], s: bool) {
    let n = out.len();
    out.fill(0);
    if s {
        out[n - 1] = 0x80;
    }
}

/// Sets an integer to its type's largest value, MAX.
///
/// # Arguments
///
/// * `out` - The integer.
/// * `s`   - Whether it is signed.
pub fn max(out: &mut [u8], s: bool) {
    let n = out.len();
    out.fill(0xff);
    if s {
        out[n - 1] = 0x7f;
    }
}

// --- conversions ----------------------------------------------------------

/// Converts an integer to one of another size, as Rust's `as` converts:
/// truncated, or extended with its sign if it is signed.
///
/// # Arguments
///
/// * `out` - The result, in its first `n` bytes; when `a` is
///           [`In::Out`], it holds `a` too, so it is at least `na` bytes.
/// * `n`   - The result's size in bytes.
/// * `a`   - The integer, `na` bytes.
/// * `na`  - Its size in bytes, at least 1.
/// * `sa`  - Whether it is signed.
pub fn cast(out: &mut [u8], n: usize, a: In, na: usize, sa: bool) {
    let fill = if is_negative(&a.view(out)[..na], sa) {
        0xff
    } else {
        0
    };
    if let In::Bytes(b) = a {
        let m = na.min(n);
        out[..m].copy_from_slice(&b[..m]);
    }
    if n > na {
        out[na..n].fill(fill);
    }
}

/// Whether an integer has the same value as an integer of another size
/// and signedness: whether [`cast`] keeps it.
///
/// # Arguments
///
/// * `a`  - The integer, least significant byte first.
/// * `sa` - Whether it is signed.
/// * `n`  - The size of the other integer in bytes.
/// * `s`  - Whether the other integer is signed.
///
/// # Returns
///
/// True if `a`'s value is in the other integer's range.
pub fn fits(a: &[u8], sa: bool, n: usize, s: bool) -> bool {
    let neg = is_negative(a, sa);
    let fill = if neg { 0xff } else { 0 };
    if neg && !s {
        return false;
    }
    if a.iter().skip(n).any(|&x| x != fill) {
        return false;
    }
    if n > a.len() || !s {
        return true;
    }
    // The top bit kept must be the sign.
    (a[n - 1] & 0x80 != 0) == neg
}

/// Sets an integer to an unsigned 64-bit value, truncating it.
///
/// # Arguments
///
/// * `out` - The integer.
/// * `v`   - The value.
pub fn from_u64(out: &mut [u8], v: u64) {
    let mut v = v;
    for (i, o) in out.iter_mut().enumerate() {
        *o = if i < 8 { v as u8 } else { 0 };
        v >>= 8;
    }
}

/// Sets an integer to a signed 64-bit value, truncating it.
///
/// # Arguments
///
/// * `out` - The integer.
/// * `v`   - The value.
pub fn from_i64(out: &mut [u8], v: i64) {
    from_u64(out, v as u64);
    if v < 0 && out.len() > 8 {
        out[8..].fill(0xff);
    }
}

/// Converts an integer to a u64, if it fits one.
///
/// # Arguments
///
/// * `a` - The integer, least significant byte first.
/// * `s` - Whether it is signed.
///
/// # Returns
///
/// The value, or `None` if it doesn't fit.
pub fn to_u64(a: &[u8], s: bool) -> Option<u64> {
    if !fits(a, s, 8, false) {
        return None;
    }
    let k = a.len().min(8);
    Some(a[..k].iter().rev().fold(0, |v, &x| (v << 8) | u64::from(x)))
}

/// Converts an integer to an i64, if it fits one.
///
/// # Arguments
///
/// * `a` - The integer, least significant byte first.
/// * `s` - Whether it is signed.
///
/// # Returns
///
/// The value, or `None` if it doesn't fit.
pub fn to_i64(a: &[u8], s: bool) -> Option<i64> {
    if !fits(a, s, 8, true) {
        return None;
    }
    let mut b = [0u8; 8];
    cast(&mut b, 8, In::Bytes(a), a.len(), s);
    Some(i64::from_le_bytes(b))
}

/// Reads an integer from bytes least significant first.  A signed integer
/// takes the slice's top bit as its sign, as bnum does.
///
/// # Arguments
///
/// * `out` - The integer, in its first `n` bytes; left alone if the
///           value doesn't fit.  When `src` is [`In::Out`] it holds the
///           bytes too, so it is at least `len` bytes.
/// * `n`   - The integer's size in bytes, at least 1.
/// * `s`   - Whether the integer, and so the slice, is signed.
/// * `src` - The bytes.
/// * `len` - How many there are; none is zero.
///
/// # Returns
///
/// False if the slice's value doesn't fit the integer.
pub fn from_le_slice(
    out: &mut [u8],
    n: usize,
    s: bool,
    src: In,
    len: usize,
) -> bool {
    if len == 0 {
        out[..n].fill(0);
        return true;
    }
    let (neg, ok) = {
        let v = &src.view(out)[..len];
        (is_negative(v, s), fits(v, s, n, s))
    };
    if !ok {
        return false;
    }
    for i in 0..n {
        out[i] = if i < len {
            src.at(out, i)
        } else if neg {
            0xff
        } else {
            0
        };
    }
    true
}

/// Reverses the order of an integer's bytes: little to big endian, or
/// back.
///
/// # Arguments
///
/// * `out` - The result.
/// * `a`   - The integer.
pub fn swap_bytes(out: &mut [u8], a: In) {
    let n = out.len();
    for i in 0..n / 2 {
        let t = a.at(out, i);
        out[i] = a.at(out, n - 1 - i);
        out[n - 1 - i] = t;
    }
    if n % 2 == 1 {
        out[n / 2] = a.at(out, n / 2);
    }
}

/// Reads an integer from bytes most significant first, as
/// [`from_le_slice`] does from bytes least significant first.
///
/// # Arguments
///
/// * `out` - The integer, in its first `n` bytes; left alone if the
///           value doesn't fit.  When `src` is [`In::Out`] it holds the
///           bytes too, so it is at least `len` bytes.
/// * `n`   - The integer's size in bytes, at least 1.
/// * `s`   - Whether the integer, and so the slice, is signed.
/// * `src` - The bytes.
/// * `len` - How many there are; none is zero.
///
/// # Returns
///
/// False if the slice's value doesn't fit the integer.
pub fn from_be_slice(
    out: &mut [u8],
    n: usize,
    s: bool,
    src: In,
    len: usize,
) -> bool {
    if len == 0 {
        out[..n].fill(0);
        return true;
    }
    let sign = |x: u8| if s && x & 0x80 != 0 { 0xff } else { 0 };
    let fill = sign(src.at(out, 0));
    let (mut off, mut len) = (0, len);
    if len > n {
        if (0..len - n).any(|i| src.at(out, i) != fill) {
            return false;
        }
        off = len - n;
        len = n;
        if s && sign(src.at(out, off)) != fill {
            return false;
        }
    }
    for i in 0..n {
        out[i] = if i < len {
            src.at(out, off + len - 1 - i)
        } else {
            fill
        };
    }
    true
}

/// The bytes of an integer most significant first.
pub fn to_be_bytes(out: &mut [u8], a: In) {
    swap_bytes(out, a);
}

/// Reverses the order of an integer's bits.
///
/// # Arguments
///
/// * `out` - The result.
/// * `a`   - The integer.
pub fn reverse_bits(out: &mut [u8], a: In) {
    swap_bytes(out, a);
    for x in out.iter_mut() {
        *x = x.reverse_bits();
    }
}

// --- comparison -----------------------------------------------------------

/// Compares two integers of the same type.
///
/// # Arguments
///
/// * `a` - The first operand.
/// * `b` - The second operand, of `a`'s size.
/// * `s` - Whether they are signed.
///
/// # Returns
///
/// -1, 0 or 1 as `a` is less than, equal to or greater than `b`.
pub fn cmp(a: &[u8], b: &[u8], s: bool) -> i32 {
    let an = is_negative(a, s);
    if an != is_negative(b, s) {
        return if an { -1 } else { 1 };
    }
    for i in (0..a.len()).rev() {
        if a[i] != b[i] {
            return if a[i] < b[i] { -1 } else { 1 };
        }
    }
    0
}

/// Compares two integers of any sizes and signedness as their values
/// compare.
///
/// # Arguments
///
/// * `a`  - The first integer, least significant byte first.
/// * `sa` - Whether it is signed.
/// * `b`  - The second integer, least significant byte first.
/// * `sb` - Whether it is signed.
///
/// # Returns
///
/// -1, 0 or 1 as `a` is less than, equal to or greater than `b`.
pub fn cmp_mixed(a: &[u8], sa: bool, b: &[u8], sb: bool) -> i32 {
    let an = is_negative(a, sa);
    let bn = is_negative(b, sb);
    if an != bn {
        return if an { -1 } else { 1 };
    }
    let ext = |v: &[u8], neg: bool, i: usize| match v.get(i) {
        Some(&x) => x,
        None if neg => 0xff,
        None => 0,
    };
    for i in (0..a.len().max(b.len())).rev() {
        let (x, y) = (ext(a, an, i), ext(b, bn, i));
        if x != y {
            return if x < y { -1 } else { 1 };
        }
    }
    0
}

/// Sets `out` to the smaller of two integers, `a` if they are equal.
///
/// # Arguments
///
/// * `out` - The result.
/// * `a`   - The first operand.
/// * `b`   - The second operand.
/// * `s`   - Whether they are signed.
pub fn min_of(out: &mut [u8], a: In, b: In, s: bool) {
    if cmp(a.view(out), b.view(out), s) <= 0 {
        a.copy_to(out);
    } else {
        b.copy_to(out);
    }
}

/// Sets `out` to the larger of two integers, `a` if they are equal.
///
/// # Arguments
///
/// * `out` - The result.
/// * `a`   - The first operand.
/// * `b`   - The second operand.
/// * `s`   - Whether they are signed.
pub fn max_of(out: &mut [u8], a: In, b: In, s: bool) {
    if cmp(a.view(out), b.view(out), s) >= 0 {
        a.copy_to(out);
    } else {
        b.copy_to(out);
    }
}

// --- bitwise operations ---------------------------------------------------

/// Sets each byte of `out` to a function of the operands' bytes there.
///
/// # Arguments
///
/// * `out` - The result.
/// * `a`   - The first operand.
/// * `b`   - The second operand.
/// * `op`  - The function.
fn bytewise(out: &mut [u8], a: In, b: In, op: impl Fn(u8, u8) -> u8) {
    for i in 0..out.len() {
        out[i] = op(a.at(out, i), b.at(out, i));
    }
}

/// Inverts every bit of an integer.
pub fn not(out: &mut [u8], a: In) {
    bytewise(out, a, a, |x, _| !x);
}

/// The bitwise AND of two integers.
pub fn bitand(out: &mut [u8], a: In, b: In) {
    bytewise(out, a, b, |x, y| x & y);
}

/// The bitwise OR of two integers.
pub fn bitor(out: &mut [u8], a: In, b: In) {
    bytewise(out, a, b, |x, y| x | y);
}

/// The bitwise exclusive OR of two integers.
pub fn bitxor(out: &mut [u8], a: In, b: In) {
    bytewise(out, a, b, |x, y| x ^ y);
}

/// Counts the bits of an integer that are set.
pub fn count_ones(a: &[u8]) -> u32 {
    a.iter().map(|x| x.count_ones()).sum()
}

/// Counts the bits of an integer that are clear.
pub fn count_zeros(a: &[u8]) -> u32 {
    (8 * a.len()) as u32 - count_ones(a)
}

/// Counts an integer's leading (most significant) bits that equal `one`.
///
/// # Arguments
///
/// * `a`   - The integer, least significant byte first.
/// * `one` - Whether to count ones rather than zeros.
///
/// # Returns
///
/// The number of such bits, up to 8 times the integer's size.
pub fn leading(a: &[u8], one: bool) -> u32 {
    let mut c = 0;
    for &x in a.iter().rev() {
        let b = if one { !x } else { x };
        if b != 0 {
            return c + b.leading_zeros();
        }
        c += 8;
    }
    c
}

/// Counts an integer's trailing (least significant) bits that equal
/// `one`.
///
/// # Arguments
///
/// * `a`   - The integer, least significant byte first.
/// * `one` - Whether to count ones rather than zeros.
///
/// # Returns
///
/// The number of such bits, up to 8 times the integer's size.
pub fn trailing(a: &[u8], one: bool) -> u32 {
    let mut c = 0;
    for &x in a {
        let b = if one { !x } else { x };
        if b != 0 {
            return c + b.trailing_zeros();
        }
        c += 8;
    }
    c
}

/// Counts an integer's leading zero bits.
pub fn leading_zeros(a: &[u8]) -> u32 {
    leading(a, false)
}

/// Counts an integer's leading one bits.
pub fn leading_ones(a: &[u8]) -> u32 {
    leading(a, true)
}

/// Counts an integer's trailing zero bits.
pub fn trailing_zeros(a: &[u8]) -> u32 {
    trailing(a, false)
}

/// Counts an integer's trailing one bits.
pub fn trailing_ones(a: &[u8]) -> u32 {
    trailing(a, true)
}

/// The bits needed to hold an integer as unsigned: its bits less its
/// leading zeros.
pub fn bit_width(a: &[u8]) -> u32 {
    (8 * a.len()) as u32 - leading_zeros(a)
}

/// Whether an integer, as unsigned, is a power of two.
pub fn is_power_of_two(a: &[u8]) -> bool {
    count_ones(a) == 1
}

// --- shifts and rotations -------------------------------------------------

/// Shifts an integer left by any number of bits, zeros coming in.
///
/// # Arguments
///
/// * `out` - The result.
/// * `a`   - The integer.
/// * `k`   - The number of bits; 8 times the size or more gives zero.
pub fn shl_bits(out: &mut [u8], a: In, k: usize) {
    let (q, r) = (k / 8, (k % 8) as u32);
    // From the top down, each byte reads only those below it.
    for i in (0..out.len()).rev() {
        let hi = if i >= q {
            u32::from(a.at(out, i - q))
        } else {
            0
        };
        let lo = if i > q {
            u32::from(a.at(out, i - q - 1))
        } else {
            0
        };
        let low = if r != 0 { lo >> (8 - r) } else { 0 };
        out[i] = ((hi << r) | low) as u8;
    }
}

/// Shifts an integer right by any number of bits, copies of `fill` coming
/// in.
///
/// # Arguments
///
/// * `out`  - The result.
/// * `a`    - The integer.
/// * `k`    - The number of bits; 8 times the size or more leaves only
///            `fill`.
/// * `fill` - The byte shifted in: 0, or 0xff to extend a sign.
pub fn shr_bits(out: &mut [u8], a: In, k: usize, fill: u8) {
    let n = out.len();
    let (q, r) = (k / 8, (k % 8) as u32);
    let get = |out: &[u8], j: usize| {
        u32::from(if j < n { a.at(out, j) } else { fill })
    };
    // From the bottom up, each byte reads only those above it.
    for i in 0..n {
        let lo = get(out, i.saturating_add(q));
        let hi = get(out, i.saturating_add(q).saturating_add(1));
        let high = if r != 0 { hi << (8 - r) } else { 0 };
        out[i] = ((lo >> r) | high) as u8;
    }
}

/// The byte a right shift brings in: copies of the sign.
///
/// # Arguments
///
/// * `a` - The integer.
/// * `s` - Whether it is signed.
///
/// # Returns
///
/// 0xff for a negative integer, else 0.
fn sign_fill(a: &[u8], s: bool) -> u8 {
    if is_negative(a, s) {
        0xff
    } else {
        0
    }
}

/// bnum's overflowing_shl: shifts left by `k` modulo the number of bits.
///
/// # Arguments
///
/// * `out` - The result.
/// * `a`   - The integer.
/// * `k`   - The number of bits.
///
/// # Returns
///
/// Whether `k` was the number of bits or more.
pub fn overflowing_shl(out: &mut [u8], a: In, k: u32) -> bool {
    let bits = 8 * out.len();
    shl_bits(out, a, k as usize % bits);
    k as usize >= bits
}

/// bnum's overflowing_shr: shifts right by `k` modulo the number of bits,
/// a signed integer shifting in copies of its sign.
///
/// # Arguments
///
/// * `out` - The result.
/// * `a`   - The integer.
/// * `s`   - Whether it is signed.
/// * `k`   - The number of bits.
///
/// # Returns
///
/// Whether `k` was the number of bits or more.
pub fn overflowing_shr(out: &mut [u8], a: In, s: bool, k: u32) -> bool {
    let bits = 8 * out.len();
    let fill = sign_fill(a.view(out), s);
    shr_bits(out, a, k as usize % bits, fill);
    k as usize >= bits
}

/// Shifts left by `k` modulo the number of bits.
pub fn wrapping_shl(out: &mut [u8], a: In, k: u32) {
    overflowing_shl(out, a, k);
}

/// Shifts right by `k` modulo the number of bits.
pub fn wrapping_shr(out: &mut [u8], a: In, s: bool, k: u32) {
    overflowing_shr(out, a, s, k);
}

/// Shifts left, failing if `k` is the number of bits or more.
pub fn checked_shl(out: &mut [u8], a: In, k: u32) -> bool {
    !overflowing_shl(out, a, k)
}

/// Shifts right, failing if `k` is the number of bits or more.
pub fn checked_shr(out: &mut [u8], a: In, s: bool, k: u32) -> bool {
    !overflowing_shr(out, a, s, k)
}

/// Shifts left by any number of bits, every bit going for that many or
/// more.
pub fn unbounded_shl(out: &mut [u8], a: In, k: u32) {
    let bits = 8 * out.len();
    shl_bits(out, a, (k as usize).min(bits));
}

/// Shifts right by any number of bits, only copies of the sign left for
/// that many or more.
pub fn unbounded_shr(out: &mut [u8], a: In, s: bool, k: u32) {
    let bits = 8 * out.len();
    let fill = sign_fill(a.view(out), s);
    shr_bits(out, a, (k as usize).min(bits), fill);
}

/// Rotates an integer's bits left (toward the most significant).  `a`
/// must not be [`In::Out`] for the result to be the rotation.
///
/// # Arguments
///
/// * `out` - The result.
/// * `a`   - The integer.
/// * `k`   - The number of bits, taken modulo the number of bits.
pub fn rotate_left(out: &mut [u8], a: In, k: u32) {
    let bits = 8 * out.len();
    let k = k % bits as u32;
    for i in 0..bits {
        let v = (a.at(out, i / 8) >> (i % 8)) & 1 != 0;
        set_bit(out, ((i + k as usize) % bits) as u32, v);
    }
}

/// Rotates an integer's bits right (toward the least significant).  `a`
/// must not be [`In::Out`] for the result to be the rotation.
///
/// # Arguments
///
/// * `out` - The result.
/// * `a`   - The integer.
/// * `k`   - The number of bits, taken modulo the number of bits.
pub fn rotate_right(out: &mut [u8], a: In, k: u32) {
    let bits = 8 * out.len();
    let left = (bits - k as usize % bits) as u32 % bits as u32;
    rotate_left(out, a, left);
}

// --- addition and subtraction ---------------------------------------------

/// Adds two integers and a carry, as unsigned.
///
/// # Arguments
///
/// * `out`   - The result.
/// * `a`     - The first operand.
/// * `b`     - The second operand.
/// * `carry` - The carry in, 0 or 1.
///
/// # Returns
///
/// The carry out, 0 or 1.
pub fn add(out: &mut [u8], a: In, b: In, carry: u32) -> u32 {
    let mut carry = carry;
    for i in 0..out.len() {
        let x = u32::from(a.at(out, i))
            .wrapping_add(u32::from(b.at(out, i)))
            .wrapping_add(carry);
        out[i] = x as u8;
        carry = x >> 8;
    }
    carry
}

/// Subtracts one integer from another, as unsigned.
///
/// # Arguments
///
/// * `out` - The result.
/// * `a`   - The integer subtracted from.
/// * `b`   - The integer subtracted.
///
/// # Returns
///
/// The borrow out, 0 or 1.
pub fn sub(out: &mut [u8], a: In, b: In) -> u32 {
    let mut borrow = 0u32;
    for i in 0..out.len() {
        let x = u32::from(a.at(out, i))
            .wrapping_sub(u32::from(b.at(out, i)))
            .wrapping_sub(borrow);
        out[i] = x as u8;
        borrow = (x >> 8) & 1;
    }
    borrow
}

/// Adds two integers, wrapping on overflow.
///
/// # Arguments
///
/// * `out` - The result.
/// * `a`   - The first operand.
/// * `b`   - The second operand.
/// * `s`   - Whether they are signed.
///
/// # Returns
///
/// Whether the sum overflowed.
pub fn overflowing_add(out: &mut [u8], a: In, b: In, s: bool) -> bool {
    let an = is_negative(a.view(out), s);
    let bn = is_negative(b.view(out), s);
    let carry = add(out, a, b, 0);
    if !s {
        return carry != 0;
    }
    an == bn && is_negative(out, s) != an
}

/// Subtracts one integer from another, wrapping on overflow.
///
/// # Arguments
///
/// * `out` - The result.
/// * `a`   - The integer subtracted from.
/// * `b`   - The integer subtracted.
/// * `s`   - Whether they are signed.
///
/// # Returns
///
/// Whether the difference overflowed.
pub fn overflowing_sub(out: &mut [u8], a: In, b: In, s: bool) -> bool {
    let an = is_negative(a.view(out), s);
    let bn = is_negative(b.view(out), s);
    let borrow = sub(out, a, b);
    if !s {
        return borrow != 0;
    }
    an != bn && is_negative(out, s) != an
}

/// Negates an integer, wrapping on overflow.  An unsigned integer
/// overflows unless it is zero, and a signed one only if it is MIN.
///
/// # Arguments
///
/// * `out` - The result.
/// * `a`   - The integer.
/// * `s`   - Whether it is signed.
///
/// # Returns
///
/// Whether the negation overflowed.
pub fn overflowing_neg(out: &mut [u8], a: In, s: bool) -> bool {
    let (zero, an) = {
        let v = a.view(out);
        (is_zero(v), is_negative(v, s))
    };
    let mut carry = 1u32;
    for i in 0..out.len() {
        let x = u32::from(!a.at(out, i)) + carry;
        out[i] = x as u8;
        carry = x >> 8;
    }
    if !s {
        return !zero;
    }
    // Only MIN is its own negation, apart from zero.
    an && is_negative(out, s)
}

/// Takes an integer's absolute value, wrapping on overflow (MIN stays
/// MIN).
///
/// # Arguments
///
/// * `out` - The result.
/// * `a`   - The integer.
/// * `s`   - Whether it is signed.
///
/// # Returns
///
/// Whether it overflowed, which only MIN does.
pub fn overflowing_abs(out: &mut [u8], a: In, s: bool) -> bool {
    if !is_negative(a.view(out), s) {
        a.copy_to(out);
        return false;
    }
    overflowing_neg(out, a, s)
}

/// An integer's absolute value as unsigned, which always fits.
pub fn unsigned_abs(out: &mut [u8], a: In, s: bool) {
    overflowing_abs(out, a, s);
}

/// The absolute difference |a - b| of two integers, as unsigned, which
/// always fits.  Neither operand may be [`In::Out`] for the result to be
/// the difference.
///
/// # Arguments
///
/// * `out` - The result.
/// * `a`   - The first operand.
/// * `b`   - The second operand.
/// * `s`   - Whether they are signed.
pub fn abs_diff(out: &mut [u8], a: In, b: In, s: bool) {
    if cmp(a.view(out), b.view(out), s) >= 0 {
        sub(out, a, b);
    } else {
        sub(out, b, a);
    }
}

// --- multiplication and division ------------------------------------------

/// How to read an integer's magnitude a byte at a time without storing
/// it: the bytes of `-a` are 0 below its lowest non-zero byte `z`,
/// `-a[z]` at `z`, and `!a[k]` above.
#[derive(Debug, Clone, Copy)]
struct Mag {
    /// The index of the lowest non-zero byte, or the size if none is.
    z: usize,
    /// Whether the integer is negative.
    neg: bool,
}

impl Mag {
    /// Starts reading an integer's magnitude.
    ///
    /// # Arguments
    ///
    /// * `a` - The integer.
    /// * `s` - Whether it is signed.
    ///
    /// # Returns
    ///
    /// How to read it.
    fn of(a: &[u8], s: bool) -> Mag {
        Mag {
            z: a.iter().position(|&x| x != 0).unwrap_or(a.len()),
            neg: is_negative(a, s),
        }
    }

    /// Gives one byte of the magnitude.
    ///
    /// # Arguments
    ///
    /// * `k` - The byte's index; 0 is the least significant.
    /// * `x` - The integer's byte `k`.
    ///
    /// # Returns
    ///
    /// The magnitude's byte, 0 to 255.
    fn byte(self, k: usize, x: u8) -> u32 {
        u32::from(if !self.neg {
            x
        } else if k < self.z {
            0
        } else if k == self.z {
            x.wrapping_neg()
        } else {
            !x
        })
    }
}

/// Whether an unsigned magnitude fits a signed integer of the same size:
/// whether it is at most MAX, or at most MIN's magnitude if `neg`.
///
/// # Arguments
///
/// * `a`   - The magnitude, least significant byte first.
/// * `neg` - Whether the value is negative.
///
/// # Returns
///
/// True if the signed value fits.
pub fn mag_fits(a: &[u8], neg: bool) -> bool {
    let n = a.len();
    if a[n - 1] & 0x80 == 0 {
        return true;
    }
    if !neg || a[n - 1] != 0x80 {
        return false;
    }
    is_zero(&a[..n - 1])
}

/// Negates an integer in place, ignoring overflow.
pub fn negate(a: &mut [u8]) {
    overflowing_neg(a, In::Out, false);
}

/// Multiplies two integers, wrapping on overflow.  Neither operand may be
/// [`In::Out`] for the result to be the product.
///
/// # Arguments
///
/// * `out` - The result.
/// * `a`   - The first operand.
/// * `b`   - The second operand.
/// * `s`   - Whether they are signed.
///
/// # Returns
///
/// Whether the product overflowed.
pub fn overflowing_mul(out: &mut [u8], a: In, b: In, s: bool) -> bool {
    let n = out.len();
    let ma = Mag::of(a.view(out), s);
    let mb = Mag::of(b.view(out), s);
    let neg = ma.neg != mb.neg;
    let mut acc = 0u64;
    // The low n bytes of the product of the magnitudes, a column at a
    // time.
    for k in 0..n {
        for i in 0..=k {
            let x = u64::from(ma.byte(i, a.at(out, i)));
            let y = u64::from(mb.byte(k - i, b.at(out, k - i)));
            acc = acc.wrapping_add(x * y);
        }
        out[k] = acc as u8;
        acc >>= 8;
    }
    // The bytes above are non-zero if a carry or a term reaches them.
    let mut high = acc != 0;
    let mut i = 1;
    while i < n && !high {
        if ma.byte(i, a.at(out, i)) != 0 {
            let mut j = n - i;
            while j < n && !high {
                high = mb.byte(j, b.at(out, j)) != 0;
                j += 1;
            }
        }
        i += 1;
    }
    if s {
        high = high || !mag_fits(out, neg);
    }
    if neg {
        negate(out);
    }
    high
}

/// Where an operand of a division is: bytes of its own, or the quotient
/// or remainder being written.
#[derive(Debug, Clone, Copy)]
enum Src<'a> {
    /// Bytes of its own.
    Bytes(&'a [u8]),
    /// The quotient.
    Q,
    /// The remainder.
    R,
}

impl<'a> Src<'a> {
    /// Gives an operand that is relative to one output relative to the
    /// division's.
    ///
    /// # Arguments
    ///
    /// * `a`   - The operand.
    /// * `out` - What [`In::Out`] stands for: [`Src::Q`] or [`Src::R`].
    ///
    /// # Returns
    ///
    /// The operand.
    fn of(a: In<'a>, out: Src<'a>) -> Src<'a> {
        match a {
            In::Bytes(b) => Src::Bytes(b),
            In::Out => out,
        }
    }

    /// Gives the operand's bytes as they stand.
    ///
    /// # Arguments
    ///
    /// * `q` - The quotient.
    /// * `r` - The remainder.
    ///
    /// # Returns
    ///
    /// The bytes.
    fn view<'b>(self, q: &'b [u8], r: &'b [u8]) -> &'b [u8]
    where
        'a: 'b,
    {
        match self {
            Src::Bytes(b) => b,
            Src::Q => q,
            Src::R => r,
        }
    }
}

/// Divides one integer by another, rounding toward zero as Rust does, so
/// that the remainder has the sign of the dividend.  MIN / -1 overflows to
/// MIN, with a remainder of 0.
///
/// # Arguments
///
/// * `q` - The quotient.
/// * `r` - The remainder, of `q`'s size.
/// * `a` - The dividend.
/// * `b` - The divisor.
/// * `s` - Whether they are signed.
///
/// # Returns
///
/// Whether the quotient overflowed, or `None`, leaving `q` and `r`
/// unspecified, if `b` is zero or `r` isn't `q`'s size.
fn div_rem_src(
    q: &mut [u8],
    r: &mut [u8],
    a: Src,
    b: Src,
    s: bool,
) -> Option<bool> {
    let n = q.len();
    if r.len() != n {
        return None;
    }
    let ma = Mag::of(a.view(q, r), s);
    let mb = Mag::of(b.view(q, r), s);
    if mb.z == n {
        return None;
    }
    // The dividend's magnitude in `q`: byte k reads only a[k] (and the
    // already read a[z]), so `q` may be `a`.
    for k in 0..n {
        let x = a.view(q, r)[k];
        q[k] = ma.byte(k, x) as u8;
    }
    r.fill(0);
    // Restoring division: shift (r, q) left a bit at a time, and take the
    // divisor's magnitude from r when r holds it.
    for _ in 0..8 * n {
        let (top, carry) = (r[n - 1] >> 7, q[n - 1] >> 7);
        let mut ge = top != 0;
        shl_bits(r, In::Out, 1);
        r[0] |= carry;
        shl_bits(q, In::Out, 1);
        let mut k = n;
        while !ge && k > 0 {
            k -= 1;
            let d = mb.byte(k, b.view(q, r)[k]);
            if u32::from(r[k]) != d {
                ge = u32::from(r[k]) > d;
                break;
            }
            if k == 0 {
                ge = true;
            }
        }
        if ge {
            let mut borrow = 0u32;
            for k in 0..n {
                let d = mb.byte(k, b.view(q, r)[k]);
                let x = u32::from(r[k]).wrapping_sub(d).wrapping_sub(borrow);
                r[k] = x as u8;
                borrow = (x >> 8) & 1;
            }
            q[0] |= 1;
        }
    }
    if ma.neg != mb.neg {
        negate(q);
    }
    if ma.neg {
        negate(r);
    }
    // Only MIN / -1 has a quotient that doesn't fit.
    Some(s && ma.neg == mb.neg && is_negative(q, s))
}

/// Divides one integer by another, rounding toward zero as Rust does, so
/// that the remainder has the sign of the dividend.  MIN / -1 overflows to
/// MIN, with a remainder of 0.
///
/// # Arguments
///
/// * `q` - The quotient.
/// * `r` - The remainder, of `q`'s size.
/// * `a` - The dividend; [`In::Out`] is `q`.
/// * `b` - The divisor; [`In::Out`] is `q`, which gives no quotient.
/// * `s` - Whether they are signed.
///
/// # Returns
///
/// Whether the quotient overflowed, or `None`, leaving `q` and `r`
/// unspecified, if `b` is zero or `r` isn't `q`'s size.
pub fn div_rem(
    q: &mut [u8],
    r: &mut [u8],
    a: In,
    b: In,
    s: bool,
) -> Option<bool> {
    div_rem_src(q, r, Src::of(a, Src::Q), Src::of(b, Src::Q), s)
}

/// Copies the dividend into the room for the quotient, for the functions
/// that give only the remainder.
///
/// # Arguments
///
/// * `scratch` - The room.
/// * `out`     - The remainder, which [`In::Out`] stands for.
/// * `a`       - The dividend.
///
/// # Returns
///
/// False, copying nothing, if `scratch` isn't `out`'s size.
fn copy_dividend(scratch: &mut [u8], out: &[u8], a: In) -> bool {
    if scratch.len() != out.len() {
        return false;
    }
    scratch.copy_from_slice(&a.view(out)[..out.len()]);
    true
}

/// Divides one integer by another, rounding toward zero.
///
/// # Arguments
///
/// * `out`     - The quotient.
/// * `a`       - The dividend.
/// * `b`       - The divisor.
/// * `s`       - Whether they are signed.
/// * `scratch` - Room for the remainder, of `out`'s size.
///
/// # Returns
///
/// False, leaving `out` unspecified, if `b` is zero or the quotient
/// overflows (MIN / -1).
pub fn checked_div(
    out: &mut [u8],
    a: In,
    b: In,
    s: bool,
    scratch: &mut [u8],
) -> bool {
    let (a, b) = (Src::of(a, Src::Q), Src::of(b, Src::Q));
    div_rem_src(out, scratch, a, b, s) == Some(false)
}

/// Takes the remainder of dividing one integer by another, rounding
/// toward zero, so that it has the sign of `a`.
///
/// # Arguments
///
/// * `out`     - The remainder.
/// * `a`       - The dividend.
/// * `b`       - The divisor.
/// * `s`       - Whether they are signed.
/// * `scratch` - Room for the quotient, of `out`'s size.
///
/// # Returns
///
/// False, leaving `out` unspecified, if `b` is zero or the quotient
/// overflows (MIN % -1).
pub fn checked_rem(
    out: &mut [u8],
    a: In,
    b: In,
    s: bool,
    scratch: &mut [u8],
) -> bool {
    copy_dividend(scratch, out, a)
        && div_rem_src(scratch, out, Src::Q, Src::of(b, Src::R), s)
            == Some(false)
}

/// bnum's overflowing_div: divides one integer by another, rounding
/// toward zero and wrapping on overflow (MIN / -1 is MIN).
///
/// # Arguments
///
/// * `out`     - The quotient.
/// * `a`       - The dividend.
/// * `b`       - The divisor.
/// * `s`       - Whether they are signed.
/// * `scratch` - Room for the remainder, of `out`'s size.
///
/// # Returns
///
/// Whether the quotient overflowed, or `None`, leaving `out`
/// unspecified, if `b` is zero, where bnum panics.
pub fn overflowing_div(
    out: &mut [u8],
    a: In,
    b: In,
    s: bool,
    scratch: &mut [u8],
) -> Option<bool> {
    let (a, b) = (Src::of(a, Src::Q), Src::of(b, Src::Q));
    div_rem_src(out, scratch, a, b, s)
}

/// bnum's overflowing_rem: takes the remainder of dividing one integer by
/// another, rounding toward zero (MIN % -1 is 0, and overflowed).
///
/// # Arguments
///
/// * `out`     - The remainder.
/// * `a`       - The dividend.
/// * `b`       - The divisor.
/// * `s`       - Whether they are signed.
/// * `scratch` - Room for the quotient, of `out`'s size.
///
/// # Returns
///
/// Whether the quotient overflowed, or `None`, leaving `out`
/// unspecified, if `b` is zero, where bnum panics.
pub fn overflowing_rem(
    out: &mut [u8],
    a: In,
    b: In,
    s: bool,
    scratch: &mut [u8],
) -> Option<bool> {
    if !copy_dividend(scratch, out, a) {
        return None;
    }
    div_rem_src(scratch, out, Src::Q, Src::of(b, Src::R), s)
}

/// Divides one integer by another, Euclidean style: the remainder is
/// never negative, and a = b * q + r.
///
/// # Arguments
///
/// * `q` - The quotient.
/// * `r` - The remainder, of `q`'s size.
/// * `a` - The dividend.
/// * `b` - The divisor.
/// * `s` - Whether they are signed.
///
/// # Returns
///
/// Whether the quotient overflowed, or `None`, leaving `q` and `r`
/// unspecified, if `b` is zero or `r` isn't `q`'s size.
fn div_rem_euclid_src(
    q: &mut [u8],
    r: &mut [u8],
    a: Src,
    b: Src,
    s: bool,
) -> Option<bool> {
    if r.len() != q.len() {
        return None;
    }
    let bn = is_negative(b.view(q, r), s);
    let overflow = div_rem_src(q, r, a, b, s)?;
    if is_negative(r, s) {
        // r + |b|, and the quotient one further from zero.
        {
            let b = match b {
                Src::Bytes(x) => In::Bytes(x),
                Src::Q => In::Bytes(&*q),
                Src::R => In::Out,
            };
            if bn {
                sub(r, In::Out, b);
            } else {
                add(r, In::Out, b, 0);
            }
        }
        let step: fn(u8) -> (u8, bool) = if bn {
            |x| x.overflowing_add(1)
        } else {
            |x| x.overflowing_sub(1)
        };
        for x in q.iter_mut() {
            let (y, carry) = step(*x);
            *x = y;
            if !carry {
                break;
            }
        }
    }
    Some(overflow)
}

/// Divides one integer by another, Euclidean style: the remainder is
/// never negative, and a = b * q + r.
///
/// # Arguments
///
/// * `q` - The quotient.
/// * `r` - The remainder, of `q`'s size.
/// * `a` - The dividend; [`In::Out`] is `q`.
/// * `b` - The divisor; [`In::Out`] is `q`, which gives no quotient.
/// * `s` - Whether they are signed.
///
/// # Returns
///
/// Whether the quotient overflowed, or `None`, leaving `q` and `r`
/// unspecified, if `b` is zero or `r` isn't `q`'s size.
pub fn div_rem_euclid(
    q: &mut [u8],
    r: &mut [u8],
    a: In,
    b: In,
    s: bool,
) -> Option<bool> {
    div_rem_euclid_src(q, r, Src::of(a, Src::Q), Src::of(b, Src::Q), s)
}

/// Divides one integer by another, Euclidean style.
///
/// # Arguments
///
/// * `out`     - The quotient.
/// * `a`       - The dividend.
/// * `b`       - The divisor.
/// * `s`       - Whether they are signed.
/// * `scratch` - Room for the remainder, of `out`'s size.
///
/// # Returns
///
/// False, leaving `out` unspecified, if `b` is zero or the quotient
/// overflows (MIN / -1).
pub fn checked_div_euclid(
    out: &mut [u8],
    a: In,
    b: In,
    s: bool,
    scratch: &mut [u8],
) -> bool {
    let (a, b) = (Src::of(a, Src::Q), Src::of(b, Src::Q));
    div_rem_euclid_src(out, scratch, a, b, s) == Some(false)
}

/// Takes the Euclidean remainder, never negative, of dividing one integer
/// by another.
///
/// # Arguments
///
/// * `out`     - The remainder.
/// * `a`       - The dividend.
/// * `b`       - The divisor.
/// * `s`       - Whether they are signed.
/// * `scratch` - Room for the quotient, of `out`'s size.
///
/// # Returns
///
/// False, leaving `out` unspecified, if `b` is zero or the quotient
/// overflows (MIN % -1).
pub fn checked_rem_euclid(
    out: &mut [u8],
    a: In,
    b: In,
    s: bool,
    scratch: &mut [u8],
) -> bool {
    copy_dividend(scratch, out, a)
        && div_rem_euclid_src(scratch, out, Src::Q, Src::of(b, Src::R), s)
            == Some(false)
}

// --- wrapping, checked and saturating forms -------------------------------

/// Adds, wrapping on overflow.
pub fn wrapping_add(out: &mut [u8], a: In, b: In) {
    add(out, a, b, 0);
}

/// Subtracts, wrapping on overflow.
pub fn wrapping_sub(out: &mut [u8], a: In, b: In) {
    sub(out, a, b);
}

/// Multiplies, wrapping on overflow.
pub fn wrapping_mul(out: &mut [u8], a: In, b: In, s: bool) {
    overflowing_mul(out, a, b, s);
}

/// Negates, wrapping on overflow.
pub fn wrapping_neg(out: &mut [u8], a: In) {
    overflowing_neg(out, a, false);
}

/// Takes the absolute value, MIN staying MIN.
pub fn wrapping_abs(out: &mut [u8], a: In, s: bool) {
    overflowing_abs(out, a, s);
}

/// Adds, failing on overflow.
pub fn checked_add(out: &mut [u8], a: In, b: In, s: bool) -> bool {
    !overflowing_add(out, a, b, s)
}

/// Subtracts, failing on overflow.
pub fn checked_sub(out: &mut [u8], a: In, b: In, s: bool) -> bool {
    !overflowing_sub(out, a, b, s)
}

/// Multiplies, failing on overflow.
pub fn checked_mul(out: &mut [u8], a: In, b: In, s: bool) -> bool {
    !overflowing_mul(out, a, b, s)
}

/// Negates, failing on overflow.
pub fn checked_neg(out: &mut [u8], a: In, s: bool) -> bool {
    !overflowing_neg(out, a, s)
}

/// Takes the absolute value, failing for MIN.
pub fn checked_abs(out: &mut [u8], a: In, s: bool) -> bool {
    !overflowing_abs(out, a, s)
}

/// Sets an integer to the value an overflowing operation saturates to.
///
/// # Arguments
///
/// * `out`      - The integer.
/// * `s`        - Whether it is signed.
/// * `negative` - Whether the exact result is negative: MIN if so, else
///                MAX.
pub fn saturate(out: &mut [u8], s: bool, negative: bool) {
    if negative {
        min(out, s);
    } else {
        max(out, s);
    }
}

/// Adds, saturating at MIN or MAX on overflow.
///
/// # Arguments
///
/// * `out` - The result.
/// * `a`   - The first operand.
/// * `b`   - The second operand.
/// * `s`   - Whether they are signed.
pub fn saturating_add(out: &mut [u8], a: In, b: In, s: bool) {
    let an = is_negative(a.view(out), s);
    if overflowing_add(out, a, b, s) {
        saturate(out, s, an);
    }
}

/// Subtracts, saturating at MIN or MAX on overflow.
///
/// # Arguments
///
/// * `out` - The result.
/// * `a`   - The integer subtracted from.
/// * `b`   - The integer subtracted.
/// * `s`   - Whether they are signed.
pub fn saturating_sub(out: &mut [u8], a: In, b: In, s: bool) {
    let an = is_negative(a.view(out), s);
    if overflowing_sub(out, a, b, s) {
        saturate(out, s, !s || an);
    }
}

/// Multiplies, saturating at MIN or MAX on overflow.  Neither operand may
/// be [`In::Out`] for the result to be the product.
///
/// # Arguments
///
/// * `out` - The result.
/// * `a`   - The first operand.
/// * `b`   - The second operand.
/// * `s`   - Whether they are signed.
pub fn saturating_mul(out: &mut [u8], a: In, b: In, s: bool) {
    let neg = is_negative(a.view(out), s) != is_negative(b.view(out), s);
    if overflowing_mul(out, a, b, s) {
        saturate(out, s, neg);
    }
}

/// Negates, saturating at MIN or MAX on overflow.
///
/// # Arguments
///
/// * `out` - The result.
/// * `a`   - The integer.
/// * `s`   - Whether it is signed.
pub fn saturating_neg(out: &mut [u8], a: In, s: bool) {
    let an = is_negative(a.view(out), s);
    if overflowing_neg(out, a, s) {
        saturate(out, s, !an);
    }
}

/// Takes the absolute value, MIN giving MAX.
pub fn saturating_abs(out: &mut [u8], a: In, s: bool) {
    if overflowing_abs(out, a, s) {
        max(out, s);
    }
}

// --- small operands -------------------------------------------------------

/// Computes out = a * m + add, as unsigned.
///
/// # Arguments
///
/// * `out` - The result.
/// * `a`   - The integer.
/// * `m`   - The multiplier, below 2^24.
/// * `add` - The addend, below 2^24.
///
/// # Returns
///
/// The carry out: what is left above the integer's bytes.
pub fn mul_small(out: &mut [u8], a: In, m: u32, add: u32) -> u32 {
    let mut c = u64::from(add);
    for i in 0..out.len() {
        c = c.wrapping_add(u64::from(a.at(out, i)) * u64::from(m));
        out[i] = c as u8;
        c >>= 8;
    }
    c as u32
}

/// Computes out = a / d, as unsigned.
///
/// # Arguments
///
/// * `out` - The result.
/// * `a`   - The integer.
/// * `d`   - The divisor, from 1 to 2^24.
///
/// # Returns
///
/// The remainder.
pub fn div_small(out: &mut [u8], a: In, d: u32) -> u32 {
    let d = u64::from(d);
    let mut r = 0u64;
    for i in (0..out.len()).rev() {
        r = (r << 8) | u64::from(a.at(out, i));
        out[i] = (r / d) as u8;
        r %= d;
    }
    r as u32
}

// --- text -----------------------------------------------------------------

/// Writes an integer in a radix, with lowercase digits after a '-' if
/// negative, as bnum's to_str_radix does.
///
/// # Arguments
///
/// * `a`       - The integer; [`In::Out`] is `scratch`.
/// * `s`       - Whether it is signed.
/// * `radix`   - The radix, 2 to 36.
/// * `scratch` - Room to work in, of the integer's size.
/// * `buf`     - Where to write the text, NUL-terminated.
///
/// # Returns
///
/// The text's length without the NUL; if that is `buf`'s length or more,
/// `buf` was too small and holds only part of it.
pub fn to_str_radix(
    a: In,
    s: bool,
    radix: u32,
    scratch: &mut [u8],
    buf: &mut [u8],
) -> usize {
    // The NUL is C's: a radix of 37 gives it as a digit.
    const DIGITS: &[u8; 37] = b"0123456789abcdefghijklmnopqrstuvwxyz\0";
    let cap = buf.len();
    let neg = is_negative(a.view(scratch), s);
    unsigned_abs(scratch, a, s);
    let mut len = 0;
    // The digits least significant first, then turned round.
    loop {
        let d = div_small(scratch, In::Out, radix);
        if len < cap {
            buf[len] = DIGITS[d as usize];
        }
        len += 1;
        if is_zero(scratch) {
            break;
        }
    }
    if neg {
        if len < cap {
            buf[len] = b'-';
        }
        len += 1;
    }
    if len < cap {
        buf[..len].reverse();
        buf[len] = 0;
    } else if cap > 0 {
        buf[cap - 1] = 0;
    }
    len
}

/// Parses an integer: an optional '+' (or, if signed, '-'), then digits
/// in a radix of either case, as bnum's from_str_radix does.
///
/// # Arguments
///
/// * `out`   - The integer; unspecified on failure.
/// * `s`     - Whether it is signed.
/// * `text`  - The text.
/// * `radix` - The radix, 2 to 36.
///
/// # Returns
///
/// [`OK`], or why it failed: [`EMPTY`], [`INVALID_DIGIT`],
/// [`POS_OVERFLOW`] or [`NEG_OVERFLOW`].
pub fn from_str_radix(out: &mut [u8], s: bool, text: &[u8], radix: u32) -> i32 {
    let len = text.len();
    let mut neg = false;
    let mut i = 0;
    if len > 0 && (text[0] == b'+' || (text[0] == b'-' && s)) {
        neg = text[0] == b'-';
        i = 1;
    }
    if i == len {
        return if len > 0 { INVALID_DIGIT } else { EMPTY };
    }
    let overflow = if neg { NEG_OVERFLOW } else { POS_OVERFLOW };
    out.fill(0);
    for &c in &text[i..] {
        let d = match c {
            b'0'..=b'9' => u32::from(c - b'0'),
            b'a'..=b'z' => u32::from(c - b'a') + 10,
            b'A'..=b'Z' => u32::from(c - b'A') + 10,
            _ => 36,
        };
        if d >= radix {
            return INVALID_DIGIT;
        }
        // `out` holds the magnitude, as unsigned.  As in bnum,
        // overflowing that stops at once, before any invalid digit after
        // it, but the range of a signed integer is checked only once
        // every digit is.
        if mul_small(out, In::Out, radix, d) != 0 {
            return overflow;
        }
    }
    if s && !mag_fits(out, neg) {
        return overflow;
    }
    if neg {
        negate(out);
    }
    OK
}

// --- floats ---------------------------------------------------------------

/// Bit `k` of an integer's magnitude.
///
/// # Arguments
///
/// * `a`   - The integer.
/// * `neg` - Whether it is negative.
/// * `low` - Its lowest set bit: past it, a negative value's magnitude is
///           its bits inverted.
/// * `k`   - The bit's number.
///
/// # Returns
///
/// The magnitude's bit.
pub fn mag_bit(a: &[u8], neg: bool, low: u32, k: u32) -> bool {
    if !neg || k < low {
        return bit(a, k);
    }
    k == low || !bit(a, k)
}

/// Converts an integer to a double, as bnum's `as` converts: to the
/// nearest, ties to even, and infinite past the largest double; a negative
/// value is its magnitude's negated.
///
/// # Arguments
///
/// * `a` - The integer, least significant byte first.
/// * `s` - Whether it is signed.
///
/// # Returns
///
/// The double.
pub fn to_f64(a: &[u8], s: bool) -> f64 {
    let neg = is_negative(a, s);
    let low = trailing_zeros(a);
    if is_zero(a) {
        return 0.0;
    }
    let mb = |k: u32| mag_bit(a, neg, low, k);
    // The magnitude's width: a negative value's is its top bit's, less one
    // when all the bits above its lowest are set (a power of two).
    let mut w = (8 * a.len()) as u32;
    while w > 0 && !mb(w - 1) {
        w -= 1;
    }
    let shift = w.saturating_sub(53);
    let mut mant = 0u64;
    for i in (shift..w).rev() {
        mant = (mant << 1) | u64::from(mb(i));
    }
    let top = w.wrapping_sub(1);
    if top < 1024
        && shift != 0
        && mb(shift - 1)
        && (mant & 1 != 0 || low != shift - 1)
    {
        // At least a half, and not a tie with an even mantissa.
        mant += 1;
        if mant >> 53 != 0 {
            mant >>= 1;
            w += 1;
        }
    }
    let mut bits = if w.wrapping_sub(1) >= 1024 {
        0x7ff0_0000_0000_0000
    } else {
        mant <<= 53 - w.min(53);
        (u64::from(w - 1 + 1023) << 52) | (mant & ((1 << 52) - 1))
    };
    if neg {
        bits |= 1 << 63;
    }
    f64::from_bits(bits)
}

/// Converts a double to an unsigned integer, as bnum casts it: toward
/// zero, but [1/2, 1) other than 1/2 is 1; a negative value is 0, a NaN 0
/// and anything too large MAX.
///
/// # Arguments
///
/// * `out` - The integer.
/// * `x`   - The double.
pub fn uint_from_f64(out: &mut [u8], x: f64) {
    let n = out.len();
    let bits = x.to_bits();
    let mut exp = ((bits >> 52) & 0x7ff) as i32;
    let mut mant = bits & ((1 << 52) - 1);
    out.fill(0);
    if exp == 0x7ff && mant != 0 {
        return; // NaN
    }
    if exp == 0 && mant == 0 {
        return; // zero
    }
    if bits >> 63 != 0 {
        return; // negative
    }
    if exp == 0x7ff {
        max(out, false); // infinite
        return;
    }
    if exp == 0 {
        return; // subnormal: less than a half
    }
    mant |= 1 << 52;
    exp -= 1023;
    if exp < -1 {
        return;
    }
    if exp == -1 {
        // In [1/2, 1): exactly a half is 0 (ties to even).
        if mant != 1 << 52 {
            out[0] = 1;
        }
        return;
    }
    if exp as usize >= 8 * n {
        max(out, false);
        return;
    }
    if exp <= 52 {
        mant >>= 52 - exp;
        exp = 0;
    } else {
        exp -= 52;
    }
    let exp = exp as u32;
    let mut i = 0;
    while i < 64 && ((exp + i) as usize) < 8 * n {
        if (mant >> i) & 1 != 0 {
            set_bit(out, exp + i, true);
        }
        i += 1;
    }
}

/// Converts a double to an integer, as bnum's `as` converts: toward zero
/// (see [`uint_from_f64`]), saturating at MIN and MAX, and a NaN as 0.
///
/// # Arguments
///
/// * `out` - The integer.
/// * `s`   - Whether it is signed.
/// * `x`   - The double.
pub fn from_f64(out: &mut [u8], s: bool, x: f64) {
    let top = (8 * out.len() - 1) as u32;
    if !s {
        uint_from_f64(out, x);
    } else if x.to_bits() >> 63 != 0 {
        uint_from_f64(out, -x);
        // MIN's magnitude or more is MIN.
        if bit(out, top) {
            min(out, true);
        } else {
            wrapping_neg(out, In::Out);
        }
    } else {
        uint_from_f64(out, x);
        if bit(out, top) {
            max(out, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_in_place_carries() {
        let mut x = [0xff, 0xff, 0x00];
        let one = [1, 0, 0];
        assert!(!overflowing_add(&mut x, In::Out, In::Bytes(&one), false));
        assert_eq!(x, [0, 0, 1]);
        // x + x with both operands the output.
        wrapping_add(&mut x, In::Out, In::Out);
        assert_eq!(x, [0, 0, 2]);
    }

    #[test]
    fn signed_overflow_and_saturation() {
        let max16 = [0xff, 0x7f];
        let one = [1, 0];
        let mut r = [0; 2];
        assert!(overflowing_add(
            &mut r,
            In::Bytes(&max16),
            In::Bytes(&one),
            true
        ));
        assert_eq!(r, [0, 0x80]);
        saturating_add(&mut r, In::Bytes(&max16), In::Bytes(&one), true);
        assert_eq!(r, max16);
        let min16 = [0, 0x80];
        assert!(!checked_neg(&mut r, In::Bytes(&min16), true));
        saturating_abs(&mut r, In::Bytes(&min16), true);
        assert_eq!(r, max16);
    }

    #[test]
    fn division_rounds_toward_zero() {
        let (mut q, mut r) = ([0u8; 2], [0u8; 2]);
        let a = (-7i16).to_le_bytes();
        let b = 2i16.to_le_bytes();
        let o = div_rem(&mut q, &mut r, In::Bytes(&a), In::Bytes(&b), true);
        assert_eq!(o, Some(false));
        assert_eq!(i16::from_le_bytes(q), -3);
        assert_eq!(i16::from_le_bytes(r), -1);
        let o =
            div_rem_euclid(&mut q, &mut r, In::Bytes(&a), In::Bytes(&b), true);
        assert_eq!(o, Some(false));
        assert_eq!(i16::from_le_bytes(q), -4);
        assert_eq!(i16::from_le_bytes(r), 1);
        let zero = [0u8; 2];
        let mut s = [0u8; 2];
        assert!(!checked_div(
            &mut q,
            In::Bytes(&a),
            In::Bytes(&zero),
            true,
            &mut s
        ));
        // MIN / -1 overflows.
        let min16 = i16::MIN.to_le_bytes();
        let m1 = (-1i16).to_le_bytes();
        let o = overflowing_div(
            &mut q,
            In::Bytes(&min16),
            In::Bytes(&m1),
            true,
            &mut s,
        );
        assert_eq!((o, q), (Some(true), min16));
        // A scratch of the wrong size fails.
        assert!(!checked_rem(
            &mut q,
            In::Bytes(&a),
            In::Bytes(&b),
            true,
            &mut []
        ));
    }

    #[test]
    fn dividend_may_be_the_output() {
        let mut x = 1000u32.to_le_bytes();
        let b = 7u32.to_le_bytes();
        let mut s = [0u8; 4];
        assert!(checked_div(&mut x, In::Out, In::Bytes(&b), false, &mut s));
        assert_eq!(u32::from_le_bytes(x), 142);
        assert!(checked_rem(&mut x, In::Out, In::Bytes(&b), false, &mut s));
        assert_eq!(u32::from_le_bytes(x), 2);
    }

    #[test]
    fn multiplication_of_wide_values() {
        let a = (-300i32).to_le_bytes();
        let b = 70_000i32.to_le_bytes();
        let mut r = [0u8; 4];
        assert!(!overflowing_mul(&mut r, In::Bytes(&a), In::Bytes(&b), true));
        assert_eq!(i32::from_le_bytes(r), -21_000_000);
        let big = i32::MAX.to_le_bytes();
        assert!(overflowing_mul(
            &mut r,
            In::Bytes(&big),
            In::Bytes(&b),
            true
        ));
        assert_eq!(i32::from_le_bytes(r), i32::MAX.wrapping_mul(70_000));
    }

    #[test]
    fn text_round_trips() {
        let mut v = [0u8; 17];
        assert_eq!(from_str_radix(&mut v, true, b"-123456789abcdef", 16), OK);
        let mut s = [0u8; 17];
        let mut buf = [0u8; 40];
        let len = to_str_radix(In::Bytes(&v), true, 16, &mut s, &mut buf);
        assert_eq!(&buf[..len + 1], b"-123456789abcdef\0");
        // Too small a buffer holds the start, NUL-terminated.
        let mut small = [0u8; 4];
        assert_eq!(
            to_str_radix(In::Bytes(&v), true, 16, &mut s, &mut small),
            16
        );
        // The digits least significant first, as C leaves them.
        assert_eq!(&small, b"fed\0");
        assert_eq!(from_str_radix(&mut v, false, b"-1", 10), INVALID_DIGIT);
        assert_eq!(from_str_radix(&mut v, false, b"", 10), EMPTY);
        let mut b = [0u8; 1];
        assert_eq!(from_str_radix(&mut b, true, b"128", 10), POS_OVERFLOW);
        assert_eq!(from_str_radix(&mut b, true, b"-128", 10), OK);
        assert_eq!(b, [0x80]);
    }

    #[test]
    fn floats_round_to_even_and_saturate() {
        // 2^53 + 1 rounds to 2^53.
        let v = ((1u64 << 53) + 1).to_le_bytes();
        assert_eq!(to_f64(&v, false), (1u64 << 53) as f64);
        let m = (-5i64).to_le_bytes();
        assert_eq!(to_f64(&m, true), -5.0);
        let mut r = [0u8; 2];
        from_f64(&mut r, true, -1e9);
        assert_eq!(r, i16::MIN.to_le_bytes());
        from_f64(&mut r, false, 0.75);
        assert_eq!(r, [1, 0]);
        from_f64(&mut r, false, 0.5);
        assert_eq!(r, [0, 0]);
        from_f64(&mut r, true, f64::NAN);
        assert_eq!(r, [0, 0]);
    }

    #[test]
    fn conversions_between_sizes() {
        let m = (-2i16).to_le_bytes();
        let mut r = [0u8; 4];
        cast(&mut r, 4, In::Bytes(&m), 2, true);
        assert_eq!(i32::from_le_bytes(r), -2);
        // Widened in place: the output holds the operand.
        let mut w = [0xfe, 0xff, 0, 0];
        cast(&mut w, 4, In::Out, 2, true);
        assert_eq!(i32::from_le_bytes(w), -2);
        assert!(fits(&r, true, 1, true));
        assert!(!fits(&r, true, 8, false));
        assert_eq!(to_i64(&r, true), Some(-2));
        assert_eq!(to_u64(&r, true), None);
        let mut o = [0u8; 2];
        assert!(from_be_slice(&mut o, 2, true, In::Bytes(&[0xff, 0x80]), 2));
        assert_eq!(i16::from_le_bytes(o), -128);
        assert!(!from_le_slice(&mut o, 2, false, In::Bytes(&[0, 0, 1]), 3));
    }

    #[test]
    fn shifts_and_rotations() {
        let a = 0x8001u16.to_le_bytes();
        let mut r = [0u8; 2];
        assert!(overflowing_shl(&mut r, In::Bytes(&a), 17));
        assert_eq!(u16::from_le_bytes(r), 0x0002);
        unbounded_shr(&mut r, In::Bytes(&a), true, 100);
        assert_eq!(r, [0xff, 0xff]);
        rotate_right(&mut r, In::Bytes(&a), 1);
        assert_eq!(u16::from_le_bytes(r), 0xc000);
        assert_eq!(leading_zeros(&[0x10, 0]), 11);
        assert_eq!(trailing_ones(&[0xff, 0x01]), 9);
        assert_eq!(cmp_mixed(&[0xff], true, &[0, 1], false), -1);
    }
}
