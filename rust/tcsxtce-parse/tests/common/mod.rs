//! What the codec's tests share: the demo mission's custom algorithms,
//! the same as the generated codecs' tests supply in
//! `examples/packet_tool.rs`.

use tcsxtce_parse::dynxtce::{Algorithm, Datum, InputView, Inputs, Mission};

/// Gives seconds as whole milliseconds.
///
/// # Arguments
///
/// * `s` - The seconds.
///
/// # Returns
///
/// The milliseconds, or `None` outside 0 to 2^32 - 1.
fn ms(s: f64) -> Option<u32> {
    let v = (s * 1000.0 + 0.5).floor();
    (0.0..4294967296.0).contains(&v).then_some(v as u32)
}

/// Gives an input as a number, as the demo's algorithms take them.
///
/// # Arguments
///
/// * `x` - The inputs.
/// * `i` - The input's place.
///
/// # Returns
///
/// The number: a Constant's text read as one, a boolean as 0 or 1, and
/// NaN for an absent input or one that is no number.
fn number(x: &Inputs<'_>, i: usize) -> f64 {
    match x.get(i) {
        Some(Datum::Int(v) | Datum::Enum(v)) => v as f64,
        Some(Datum::Float(v) | Datum::Time(v)) => v,
        Some(Datum::Bool(b)) => f64::from(u8::from(b)),
        Some(Datum::Str(s)) => s.parse().unwrap_or(f64::NAN),
        _ => f64::NAN,
    }
}

/// Gives whether the first input is even, IsEven's criterion.
///
/// # Arguments
///
/// * `x` - The inputs.
///
/// # Returns
///
/// Whether it is; it always says.
fn is_even(x: &Inputs<'_>) -> Option<bool> {
    Some(number(x, 0) % 2.0 == 0.0)
}

/// Gives the least and greatest inputs, MinMax's outputs.
///
/// # Arguments
///
/// * `x`   - The inputs.
/// * `out` - Where the least and greatest go.
///
/// # Returns
///
/// True: it always gives them.
fn min_max(x: &Inputs<'_>, out: &mut [f64]) -> bool {
    let v = (0..x.len()).map(|i| number(x, i));
    out[0] = v.clone().fold(f64::INFINITY, f64::min);
    out[1] = v.fold(f64::NEG_INFINITY, f64::max);
    true
}

/// Gives the alarm level of the first input, in bands of 50, Bands's.
///
/// # Arguments
///
/// * `x` - The inputs.
///
/// # Returns
///
/// The level; it always gives one.
fn bands(x: &Inputs<'_>) -> Option<u8> {
    Some((number(x, 0) / 50.0) as u8)
}

/// Gives the demo's Total: the sum of its inputs, b as 1000 when it is
/// absent, the answer as the length of its text and the code as its
/// bytes' sum.
///
/// # Arguments
///
/// * `x`   - The inputs.
/// * `out` - Where the sum goes.
///
/// # Returns
///
/// Whether every input is as Total expects.
fn total(x: &Inputs<'_>, out: &mut [f64]) -> bool {
    let int = |v: Option<InputView<'_>>| match v.and_then(|v| v.datum()) {
        Some(Datum::Int(i)) => Some(i as f64),
        _ => None,
    };
    let at = |name: &str| x.view(x.index(name)?);
    let (Some(items), Some(probe)) = (at("items"), at("probe")) else {
        return false;
    };
    let mut sum = 0.0;
    for k in 0..items.len() {
        sum += int(items.child(k)).unwrap_or(f64::NAN);
    }
    for m in ["Id", "Gain0", "Gain1"] {
        sum += int(probe.member(m)).unwrap_or(f64::NAN);
    }
    sum += int(at("a")).unwrap_or(f64::NAN);
    sum += if at("b").is_none() {
        1000.0
    } else {
        int(at("b")).unwrap_or(f64::NAN)
    };
    match (x.named("answer"), x.named("code"), x.named("two")) {
        (Some(Datum::Str(a)), Some(Datum::Binary(c)), Some(Datum::Str(t))) => {
            let Ok(two) = t.parse::<u32>() else {
                return false;
            };
            sum += a.len() as f64;
            sum += c.iter().map(|&b| f64::from(b)).sum::<f64>();
            sum += f64::from(two);
        }
        _ => return false,
    }
    out[0] = sum;
    !sum.is_nan()
}

/// Gives twice the sum of the bytes covered, Twice's checksum.
///
/// # Arguments
///
/// * `d`     - The data.
/// * `start` - The first bit covered.
/// * `end`   - The bit after the last.
///
/// # Returns
///
/// The checksum; it always gives one.
fn twice(d: &[u8], start: usize, end: usize) -> Option<u64> {
    Some(
        2 * d[start / 8..end / 8]
            .iter()
            .map(|&b| u64::from(b))
            .sum::<u64>(),
    )
}

/// Doubles every byte, Expand's transform.
///
/// # Arguments
///
/// * `b`   - The bytes.
/// * `out` - Where the result goes.
///
/// # Returns
///
/// The bytes it makes, or the room it needs.
fn expand(b: &[u8], out: &mut [u8]) -> Option<usize> {
    if 2 * b.len() > out.len() {
        return Some(2 * b.len());
    }
    for (i, &x) in b.iter().enumerate() {
        out[2 * i] = x;
        out[2 * i + 1] = x;
    }
    Some(2 * b.len())
}

/// Takes every other byte, Shrink's transform; nothing when a pair
/// differs.
///
/// # Arguments
///
/// * `b`   - The bytes.
/// * `out` - Where the result goes.
///
/// # Returns
///
/// The bytes it took and those it made, or the room it needs.
fn shrink(b: &[u8], out: &mut [u8]) -> Option<(usize, usize)> {
    if !b.len().is_multiple_of(2) || b.chunks(2).any(|p| p[0] != p[1]) {
        return None;
    }
    if b.len() / 2 > out.len() {
        return Some((b.len(), b.len() / 2));
    }
    for (o, p) in out.iter_mut().zip(b.chunks(2)) {
        *o = p[0];
    }
    Some((b.len(), b.len() / 2))
}

/// XORs every byte with a key, what each XOR transform of the tests does.
///
/// # Arguments
///
/// * `k`   - The key.
/// * `b`   - The bytes.
/// * `out` - Where the result goes, as much of it as fits.
///
/// # Returns
///
/// How many bytes it takes and makes: all of `b`.
pub fn xor(k: u8, b: &[u8], out: &mut [u8]) -> usize {
    for (o, &x) in out.iter_mut().zip(b) {
        *o = x ^ k;
    }
    b.len()
}

/// XORs each byte with a key, giving what it decodes in pieces, what
/// each XOR stream of the demo does.
///
/// # Arguments
///
/// * `k`    - The key.
/// * `data` - The bytes.
/// * `out`  - Called with the bytes it decodes, in pieces.
fn xor_pieces(k: u8, data: &[u8], out: &mut dyn FnMut(&[u8])) {
    let mut buf = [0u8; 64];
    for chunk in data.chunks(buf.len()) {
        for (b, &x) in buf.iter_mut().zip(chunk) {
            *b = x ^ k;
        }
        out(&buf[..chunk.len()]);
    }
}

/// XORs every byte with 0x5A, Mask's transform.
///
/// # Arguments
///
/// * `b`   - The bytes.
/// * `out` - Where the result goes.
///
/// # Returns
///
/// The bytes it makes.
fn mask(b: &[u8], out: &mut [u8]) -> Option<usize> {
    Some(xor(0x5A, b, out))
}

/// XORs every byte with 0x5A, Unmask's transform.
///
/// # Arguments
///
/// * `b`   - The bytes.
/// * `out` - Where the result goes.
///
/// # Returns
///
/// The bytes it took and those it made.
fn unmask(b: &[u8], out: &mut [u8]) -> Option<(usize, usize)> {
    let n = xor(0x5A, b, out);
    Some((n, n))
}

/// Frames bytes with their length, Stuff's transform.
///
/// # Arguments
///
/// * `b`   - The bytes.
/// * `out` - Where the result goes.
///
/// # Returns
///
/// The bytes it makes, or the room it needs; nothing for more than 255.
fn stuff(b: &[u8], out: &mut [u8]) -> Option<usize> {
    if b.len() > 255 {
        return None;
    }
    if b.len() + 1 > out.len() {
        return Some(b.len() + 1);
    }
    out[0] = b.len() as u8;
    out[1..=b.len()].copy_from_slice(b);
    Some(b.len() + 1)
}

/// Takes bytes framed with their length, Unstuff's transform.
///
/// # Arguments
///
/// * `b`   - The bytes.
/// * `out` - Where the result goes.
///
/// # Returns
///
/// The bytes it took and those it made, or the room it needs.
fn unstuff(b: &[u8], out: &mut [u8]) -> Option<(usize, usize)> {
    let n = usize::from(*b.first()?);
    if b.len() <= n {
        return None;
    }
    if n > out.len() {
        return Some((n + 1, n));
    }
    out[..n].copy_from_slice(&b[1..=n]);
    Some((n + 1, n))
}

/// Reads milliseconds in four bytes, MsFrom's.
///
/// # Arguments
///
/// * `b` - The bytes.
///
/// # Returns
///
/// The bytes it took and the seconds.
fn ms_from(b: &[u8]) -> Option<(usize, f64)> {
    let v = u32::from_be_bytes(b.get(..4)?.try_into().ok()?);
    Some((4, f64::from(v) / 1000.0))
}

/// Writes milliseconds in four bytes, MsTo's.
///
/// # Arguments
///
/// * `s`   - The seconds.
/// * `out` - Where the bytes go.
///
/// # Returns
///
/// The bytes it makes, or the room it needs.
fn ms_to(s: f64, out: &mut [u8]) -> Option<usize> {
    let v = ms(s)?;
    if out.len() < 4 {
        return Some(4);
    }
    out[..4].copy_from_slice(&v.to_be_bytes());
    Some(4)
}

/// Reads milliseconds in a varint, VarFrom's.
///
/// # Arguments
///
/// * `b` - The bytes.
///
/// # Returns
///
/// The bytes it took and the seconds.
fn var_from(b: &[u8]) -> Option<(usize, f64)> {
    let mut v = 0u64;
    for (i, &x) in b.iter().take(5).enumerate() {
        v |= u64::from(x & 0x7F) << (7 * i);
        if x & 0x80 == 0 {
            return Some((i + 1, v as f64 / 1000.0));
        }
    }
    None
}

/// Writes milliseconds in a varint, VarTo's.
///
/// # Arguments
///
/// * `s`   - The seconds.
/// * `out` - Where the bytes go.
///
/// # Returns
///
/// The bytes it makes, or the room it needs.
fn var_to(s: f64, out: &mut [u8]) -> Option<usize> {
    let mut v = ms(s)?;
    let mut n = 0;
    let mut buf = [0u8; 5];
    while v >= 0x80 {
        buf[n] = (v & 0x7F) as u8 | 0x80;
        v >>= 7;
        n += 1;
    }
    buf[n] = v as u8;
    n += 1;
    if n > out.len() {
        return Some(n);
    }
    out[..n].copy_from_slice(&buf[..n]);
    Some(n)
}

/// XORs each byte with 0x55, the demo's Descramble.
///
/// # Arguments
///
/// * `data` - The bytes.
/// * `out`  - Called with the bytes it decodes, in pieces.
///
/// # Returns
///
/// True: it decodes every byte.
fn descramble(data: &[u8], out: &mut dyn FnMut(&[u8])) -> bool {
    xor_pieces(0x55, data, out);
    true
}

/// Flips a bit, the demo's Invert.
///
/// # Arguments
///
/// * `bit` - The bit.
///
/// # Returns
///
/// The other bit.
fn invert(bit: u8) -> Option<u8> {
    Some(bit ^ 1)
}

/// XORs each byte with its Constant mask, 0x0F, the demo's Unveil.
///
/// # Arguments
///
/// * `x`    - Its Constants: the mask.
/// * `data` - The bytes.
/// * `out`  - Called with the bytes it decodes, in pieces.
///
/// # Returns
///
/// True: it decodes every byte.
fn unveil(x: &Inputs<'_>, data: &[u8], out: &mut dyn FnMut(&[u8])) -> bool {
    xor_pieces(number(x, 0) as u8, data, out);
    true
}

/// XORs a bit with its Constant ones, 1, the demo's Turn.
///
/// # Arguments
///
/// * `x`   - Its Constants: ones.
/// * `bit` - The bit.
///
/// # Returns
///
/// The bit once inverted.
fn turn(x: &Inputs<'_>, bit: u8) -> Option<u8> {
    Some(bit ^ number(x, 0) as u8)
}

/// Supplies the demo mission's custom algorithms.
///
/// # Arguments
///
/// * `m` - The demo mission.
pub fn set_algorithms(m: &mut Mission) {
    let all = [
        ("IsEven", Algorithm::criterion(is_even)),
        ("MinMax", Algorithm::outputs(min_max)),
        ("Bands", Algorithm::alarm(bands)),
        ("Total", Algorithm::outputs(total)),
        ("Twice", Algorithm::checksum(twice)),
        ("Expand", Algorithm::binary_to(expand)),
        ("Shrink", Algorithm::binary_from(shrink)),
        ("Mask", Algorithm::binary_to(mask)),
        ("Unmask", Algorithm::binary_from(unmask)),
        ("Stuff", Algorithm::binary_to(stuff)),
        ("Unstuff", Algorithm::binary_from(unstuff)),
        ("MsFrom", Algorithm::time_from(ms_from)),
        ("MsTo", Algorithm::time_to(ms_to)),
        ("VarFrom", Algorithm::time_from(var_from)),
        ("VarTo", Algorithm::time_to(var_to)),
        ("Descramble", Algorithm::stream_decode(descramble)),
        ("Invert", Algorithm::bit_invert(invert)),
        ("Unveil", Algorithm::stream_decode_in(unveil)),
        ("Turn", Algorithm::bit_invert_in(turn)),
    ];
    for (name, f) in all {
        m.set_algorithm(name, f).unwrap();
    }
}
