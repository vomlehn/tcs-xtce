//! `packet_tool` for the codecs generated with `--dynamic-allocations
//! false`: prints exactly what `packet_tool` prints, and panics if
//! decoding, encoding, describing or parsing a packet allocates heap
//! memory. Like `packet_tool`, it fails unless each decoded packet reads
//! back from its description with `FromStr` as a packet with the same
//! description.
//!
//! Usage: `packet_tool_fixed VECTORS`

#[path = "../tests/mission/demo_fixed.rs"]
mod demo;

use std::alloc::{GlobalAlloc, Layout, System};
use std::fmt::{Display, Write as _};
use std::str::FromStr;
use std::sync::atomic::{AtomicUsize, Ordering};
use tcsxtce::fixed::{FixedBytes, FixedString};
use tcsxtce::packet::{Alarms, Codec, Outputs, Packet, ScanError, Validities};

/// The system allocator, counting the allocations made through it.
struct Counting;

static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        System.alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout)
    }

    unsafe fn realloc(
        &self,
        ptr: *mut u8,
        layout: Layout,
        new_size: usize,
    ) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        System.realloc(ptr, layout, new_size)
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Large enough for the description and encoding of any packet of the demo
/// mission.
type Text = FixedString<8192>;
type Bytes = FixedBytes<4096>;

/// Describes a packet's alarms, and the monitor's levels if they differ.
///
/// # Arguments
///
/// * `a` - The packet's alarms.
/// * `m` - The levels the alarm monitor gives for the same packet.
/// * `t` - Where to append ` | alarms: ...`, then ` | monitor: ...` when
///         `m` differs from `a`; nothing is appended when the packet has
///         no alarms.
///
/// # Panics
///
/// If the description doesn't fit in a `Text`.
fn alarm_text<const N: usize>(a: &Alarms<N>, m: &Alarms<N>, t: &mut Text) {
    if !a.as_slice().is_empty() {
        write!(t, " | alarms: {a}").expect("alarms too long");
        let (mut x, mut y) = (Text::new(), Text::new());
        write!(x, "{a}").expect("alarms too long");
        write!(y, "{m}").expect("alarms too long");
        if x.as_str() != y.as_str() {
            write!(t, " | monitor: {m}").expect("alarms too long");
        }
    }
}

/// Describes whether the ValidityConditions of a packet's fields hold.
///
/// # Arguments
///
/// * `v` - Each field's validity.
/// * `t` - Where to append ` | validity: ...`, if any field has a
///         ValidityCondition.
///
/// # Panics
///
/// If the description doesn't fit in a `Text`.
fn validity_text<const N: usize>(v: &Validities<N>, t: &mut Text) {
    if !v.as_slice().is_empty() {
        write!(t, " | validity: {v}").expect("validity too long");
    }
}

/// Describes the outputs of the MathAlgorithms a packet triggers.
///
/// # Arguments
///
/// * `o` - The algorithms' outputs.
/// * `t` - Where to append ` | derived: ...`, if there are outputs.
///
/// # Panics
///
/// If the description doesn't fit in a `Text`.
fn derived_text<const N: usize>(o: &Outputs<N>, t: &mut Text) {
    if !o.as_slice().is_empty() {
        write!(t, " | derived: {o}").expect("outputs too long");
    }
}

/// Decodes a packet, encodes it again and describes both, panicking if
/// any of that allocates heap memory.
///
/// # Arguments
///
/// * `codec`  - The codec to encode with, sized for the packet.
/// * `data`   - The packet's bytes.
/// * `alarms` - Appends a description of the decoded packet's alarms and
///              derived values to the text it is given.
///
/// # Returns
///
/// The line the tool prints for the vector.
///
/// # Panics
///
/// If decoding, encoding or describing the packet allocates heap
/// memory, or the description or encoding doesn't fit.
fn run<P: Packet + Display + FromStr<Err = ScanError<'static>>>(
    codec: &mut Codec,
    data: &[u8],
    alarms: impl FnOnce(&P, &mut Text),
) -> String {
    let mut text = Text::new();
    let mut alarmed = Text::new();
    let mut bytes = Bytes::new();
    let before = ALLOCATIONS.load(Ordering::Relaxed);
    let packet = P::decode(data);
    let again = packet.as_ref().map(|p| {
        write!(text, "{p}").expect("description too long");
        alarms(p, &mut alarmed);
        // Read back from its description, which must describe it again.
        let mut back = Text::new();
        match text.as_str().parse::<P>() {
            Ok(q) => write!(back, "{q}").expect("description too long"),
            Err(e) => write!(back, "error: {e}").expect("error too long"),
        }
        assert_eq!(
            back.as_str(),
            text.as_str(),
            "the packet does not read back from its description"
        );
        codec
            .encode(p)
            .map(|out| bytes.extend_from_slice(out).expect("packet too long"))
    });
    let after = ALLOCATIONS.load(Ordering::Relaxed);
    assert_eq!(before, after, "the codec allocated heap memory");
    match again {
        Err(e) => format!("error:{} | -", e.kind()),
        Ok(Err(e)) => format!(
            "{} | error:{}{}",
            text.as_str(),
            e.kind(),
            alarmed.as_str()
        ),
        Ok(Ok(())) => {
            format!("{} | {}{}", text.as_str(), hex(&bytes), alarmed.as_str())
        }
    }
}

/// Seconds as whole milliseconds, or None outside 0 to 2^32 - 1.
fn ms(s: f64) -> Option<u32> {
    let v = (s * 1000.0 + 0.5).floor();
    (0.0..4294967296.0).contains(&v).then_some(v as u32)
}

/// The demo mission's custom algorithms, the same in every version of this
/// tool.
fn set_hooks() {
    demo::hooks::IS_EVEN.set(|v| Some(v.hk_a % 2 == 0)).ok();
    demo::hooks::MIN_MAX
        .set(|v, out| {
            // The Constant `ten` is text, which the algorithm reads as a
            // number.
            let ten = v.ten.parse().unwrap_or(f64::NAN);
            let all = [f64::from(v.hk_a), f64::from(v.hk_c), ten];
            out[0] = all.iter().copied().fold(f64::INFINITY, f64::min);
            out[1] = all.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            true
        })
        .ok();
    demo::hooks::BANDS.set(|v| Some(v.a / 50)).ok();
    demo::hooks::TOTAL.set(total).ok();
    demo::hooks::TWICE
        .set(|d, start, end| {
            Some(
                2 * d[start / 8..end / 8]
                    .iter()
                    .map(|&b| u64::from(b))
                    .sum::<u64>(),
            )
        })
        .ok();
    // The demo's transforms: Expand doubles every byte, Shrink takes every
    // other one (and gives nothing when a pair differs); Mask and Unmask
    // are XOR 0x5A.
    demo::hooks::EXPAND
        .set(|b, out| {
            if 2 * b.len() > out.len() {
                return Some(2 * b.len()); // the room it needs
            }
            for (i, &x) in b.iter().enumerate() {
                out[2 * i] = x;
                out[2 * i + 1] = x;
            }
            Some(2 * b.len())
        })
        .ok();
    demo::hooks::SHRINK
        .set(|b, out| {
            if b.len() % 2 != 0 || b.chunks(2).any(|p| p[0] != p[1]) {
                return None;
            }
            if b.len() / 2 > out.len() {
                return Some((b.len(), b.len() / 2)); // the room it needs
            }
            for (o, p) in out.iter_mut().zip(b.chunks(2)) {
                *o = p[0];
            }
            Some((b.len(), b.len() / 2))
        })
        .ok();
    demo::hooks::MASK
        .set(|b, out| {
            for (o, &x) in out.iter_mut().zip(b) {
                *o = x ^ 0x5A;
            }
            Some(b.len())
        })
        .ok();
    demo::hooks::UNMASK
        .set(|b, out| {
            for (o, &x) in out.iter_mut().zip(b) {
                *o = x ^ 0x5A;
            }
            Some((b.len(), b.len()))
        })
        .ok();
    // Stuff and Unstuff frame bytes with their length; MsFrom and MsTo are
    // milliseconds in four bytes, VarFrom and VarTo milliseconds in a
    // varint.
    demo::hooks::STUFF
        .set(|b, out| {
            if b.len() > 255 {
                return None;
            }
            if b.len() + 1 > out.len() {
                return Some(b.len() + 1); // the room it needs
            }
            out[0] = b.len() as u8;
            out[1..=b.len()].copy_from_slice(b);
            Some(b.len() + 1)
        })
        .ok();
    demo::hooks::UNSTUFF
        .set(|b, out| {
            let n = usize::from(*b.first()?);
            if b.len() <= n {
                return None;
            }
            if n > out.len() {
                return Some((n + 1, n)); // the room it needs
            }
            out[..n].copy_from_slice(&b[1..=n]);
            Some((n + 1, n))
        })
        .ok();
    demo::hooks::MS_FROM
        .set(|b| {
            let v = u32::from_be_bytes(b.get(..4)?.try_into().ok()?);
            Some((4, f64::from(v) / 1000.0))
        })
        .ok();
    demo::hooks::MS_TO
        .set(|s, out| {
            let v = ms(s)?;
            if out.len() < 4 {
                return Some(4); // the room it needs
            }
            out[..4].copy_from_slice(&v.to_be_bytes());
            Some(4)
        })
        .ok();
    demo::hooks::VAR_FROM
        .set(|b| {
            let mut v = 0u64;
            for (i, &x) in b.iter().take(5).enumerate() {
                v |= u64::from(x & 0x7F) << (7 * i);
                if x & 0x80 == 0 {
                    return Some((i + 1, v as f64 / 1000.0));
                }
            }
            None
        })
        .ok();
    demo::hooks::VAR_TO
        .set(|s, out| {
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
                return Some(n); // the room it needs
            }
            out[..n].copy_from_slice(&buf[..n]);
            Some(n)
        })
        .ok();
}

/// The demo's Total: the sum of its inputs, b as 1000 when it is absent,
/// the answer as the length of its text and the code as its bytes' sum.
///
/// # Arguments
///
/// * `v`   - The inputs.
/// * `out` - Where the sum goes.
///
/// # Returns
///
/// Whether the Constant two is a number, which it is.
fn total(v: &demo::hooks::TotalInputs<'_>, out: &mut [f64]) -> bool {
    let Ok(two) = v.two.parse::<u32>() else {
        return false;
    };
    let p = v.probe;
    let sum = u32::from(v.a)
        + v.b.map_or(1000, u32::from)
        + v.items.iter().map(|&x| u32::from(x)).sum::<u32>()
        + u32::from(p.id_)
        + u32::from(p.gain0)
        + u32::from(p.gain1)
        + v.answer.len() as u32
        + v.code.iter().map(|&x| u32::from(x)).sum::<u32>()
        + two;
    out[0] = f64::from(sum);
    true
}

/// Prints the line for each vector in the file on the command line.
///
/// # Panics
///
/// Without a vectors file, if it can't be read or holds bad hex, or if
/// handling a packet allocates heap memory.
fn main() {
    set_hooks();
    let path = std::env::args()
        .nth(1)
        .expect("usage: packet_tool_fixed VECTORS");
    let text = std::fs::read_to_string(path).expect("cannot read vectors");
    // Created once, during initialization, sized for the largest packet.
    let mut tm = Codec::for_packet::<demo::CCSDSPacketKind>();
    let mut tc = Codec::for_packet::<demo::CCSDSCommandKind>();
    let mut hk = Codec::for_packet::<demo::Housekeeping>();
    let mut mon = demo::AlarmMonitor::default();
    let mut index = 0u32;
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("");
        let mut words = line.split_whitespace();
        let (Some(kind), Some(h)) = (words.next(), words.next()) else {
            continue;
        };
        let data: Vec<u8> = (0..h.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&h[i..i + 2], 16).expect("bad hex"))
            .collect();
        let time = f64::from(index);
        index += 1;
        let out = match kind {
            "tm" => run(&mut tm, &data, |p: &demo::CCSDSPacketKind, t| {
                let mut a = Alarms::<{ demo::CCSDSPacketKind::ALARMS }>::new();
                let mut m = a;
                p.alarms(&mut a).expect("judging the demo's alarms");
                p.monitor(&mut mon, time, &mut m)
                    .expect("monitoring the demo's alarms");
                alarm_text(&a, &m, t);
                validity_text(
                    &p.validity().expect("evaluating the demo's validity"),
                    t,
                );
                derived_text(
                    &p.algorithms().expect("running the demo's algorithms"),
                    t,
                )
            }),
            "tc" => run(&mut tc, &data, |p: &demo::CCSDSCommandKind, t| {
                let mut a = Alarms::<{ demo::CCSDSCommandKind::ALARMS }>::new();
                let mut m = a;
                p.alarms(&mut a).expect("judging the demo's alarms");
                p.monitor(&mut mon, time, &mut m)
                    .expect("monitoring the demo's alarms");
                alarm_text(&a, &m, t);
                validity_text(
                    &p.validity().expect("evaluating the demo's validity"),
                    t,
                );
                derived_text(
                    &p.algorithms().expect("running the demo's algorithms"),
                    t,
                )
            }),
            "hk" => run(&mut hk, &data, |p: &demo::Housekeeping, t| {
                let mut a = Alarms::<{ demo::Housekeeping::ALARMS }>::new();
                let mut m = a;
                p.alarms(&mut a).expect("judging the demo's alarms");
                p.monitor(&mut mon, time, &mut m)
                    .expect("monitoring the demo's alarms");
                alarm_text(&a, &m, t);
                validity_text(
                    &p.validity().expect("evaluating the demo's validity"),
                    t,
                );
                derived_text(
                    &p.algorithms().expect("running the demo's algorithms"),
                    t,
                )
            }),
            _ => panic!("unknown vector kind {kind}"),
        };
        println!("{out}");
    }
}
