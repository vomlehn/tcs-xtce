//! Checks that unpacking, committing and packing the demo mission's
//! packets, and evaluating their alarms and derived values, allocates
//! nothing once the store, scratch and alarm monitor are made, as the
//! codecs generated with `--dynamic-allocations false` don't: every
//! string, binary value and array has the room its largest value needs
//! from the start, and integers of more than 64 bits are held in a fixed
//! width. The message of a packet that fails is written into a buffer
//! the test supplies, without allocating either. Deframing a stream, and
//! with dynamic allocations, setting a string or binary value with no
//! largest size, are checked too.

mod common;
mod demo;
mod xtce;

use std::alloc::{GlobalAlloc, Layout, System};
use std::fs::File;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use tcsxtce_parse::dynxtce::numbered;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{
    from_le_bytes, Algorithm, Datum, Mission, Options, Resolutions, RunError,
    Source, WIDE_BYTES,
};

/// Counts the allocations the test makes.
struct Counting;

/// The allocations made so far.
static ALLOCS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(l) }
    }

    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }

    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.realloc(p, l, n) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

/// Gives a file of the demo mission.
///
/// # Arguments
///
/// * `name` - Its name.
///
/// # Returns
///
/// Its path.
fn mission_file(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/mission")
        .join(name)
}

#[test]
fn packets_unpack_and_pack_without_allocating() {
    let mut m = Mission::read_from_with(
        numbered([File::open(mission_file("demo.xtce")).unwrap()]),
        &demo::resolutions(),
    )
    .unwrap();
    common::set_algorithms(&mut m);
    let top = m.top();
    let tm = m.container(top, "/Demo/CCSDSPacket").unwrap();
    let tc = m.meta_command(top, "/Demo/CCSDSCommand").unwrap();
    let hk = m.container(top, "/Demo/Housekeeping").unwrap();
    let vectors = std::fs::read_to_string(mission_file("vectors.txt")).unwrap();
    let packets: Vec<(tcsxtce_parse::dynxtce::NodeId, Vec<u8>, String)> =
        vectors
            .lines()
            .filter_map(|v| {
                let (code, note) = v.split_once('#').unwrap_or((v, ""));
                let mut w = code.split_whitespace();
                let (kind, h) = (w.next()?, w.next()?);
                let node = match kind {
                    "tm" => tm,
                    "tc" => tc,
                    _ => hk,
                };
                let data = (0..h.len())
                    .step_by(2)
                    .map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap())
                    .collect();
                Some((node, data, note.trim().to_string()))
            })
            .collect();
    let mut store = m.store();
    let mut scratch = m.scratch();
    let mut out = Buffer::with_capacity(70_000);
    let mut message = [0u8; 512];
    let mut mon = m.monitor();
    let mut t = 0.0;
    let mut clean = 0;
    let mut failed = 0;
    let mut allocating = Vec::new();
    for (node, data, note) in &packets {
        // Measuring each prefix allocates nothing either.
        let before = ALLOCS.load(Ordering::Relaxed);
        for k in [0, 1, data.len() / 2, data.len()] {
            let _ = m.measure(*node, &data[..k], &mut scratch);
        }
        let made = ALLOCS.load(Ordering::Relaxed) - before;
        if made != 0 {
            allocating.push(format!("measuring {note} ({made} allocations)"));
        }
        let before = ALLOCS.load(Ordering::Relaxed);
        let got = match m.unpack(*node, data, &mut scratch) {
            Ok(got) => got,
            // A packet that fails to decode allocates nothing either, nor
            // does saying why.
            Err(e @ RunError::Packet(_)) => {
                let (text, _) = m.describe_into(
                    &e,
                    Some(Source::Scratch(&scratch)),
                    &mut message,
                );
                assert!(!text.is_empty());
                let made = ALLOCS.load(Ordering::Relaxed) - before;
                if made == 0 {
                    failed += 1;
                } else {
                    allocating.push(format!("{note} ({made} allocations)"));
                }
                continue;
            }
            Err(_) => continue,
        };
        store.commit(&scratch).unwrap();
        t += 1.0;
        let mut worst = None;
        m.alarms(&scratch, |_, _, l| worst = worst.max(l)).unwrap();
        m.monitor_alarms(&scratch, &mut mon, t, |_, _, l| worst = worst.max(l))
            .unwrap();
        let mut sum = 0.0;
        m.derived(&scratch, |_, v| {
            if let tcsxtce_parse::packet::Derived::Float(x) = v {
                sum += x;
            }
        })
        .unwrap();
        if m.pack(got, &store, &mut out).is_err() {
            continue;
        }
        let made = ALLOCS.load(Ordering::Relaxed) - before;
        if made == 0 {
            clean += 1;
        } else {
            allocating.push(format!("{note} ({made} allocations)"));
        }
    }
    eprintln!("no_alloc: {clean} packets allocate nothing");
    assert!(
        allocating.is_empty(),
        "these packets allocate:\n{}",
        allocating.join("\n")
    );
    assert!(clean > 120, "only {clean} packets were run");
    assert!(failed > 20, "only {failed} packets failed");
    copies_a_program_sets_pack_without_allocating(&m);
    wide_checksums_pack_again_without_allocating(&m);
    raw_values_pack_without_allocating();
    many_outputs_derive_without_allocating();
    deframing_allocates_nothing(&m);
    unbounded_values_grow_only_with_dynamic_allocations();
}

/// Checks that packing a packet with a checksum field of more than 64
/// bits, which the program sets, allocates nothing, time after time.
/// Packing reads the field back once its check is written, and then
/// decodes what it packed to compare the program's value with it, into
/// the same workspace: the field's storage there is made at setup as
/// room for a wide integer, and reading it back must keep it so, or
/// decoding into it makes it again. Called from the one test.
///
/// # Arguments
///
/// * `m` - The demo mission.
fn wide_checksums_pack_again_without_allocating(m: &Mission) {
    let top = m.top();
    let tm = m.container(top, "/Demo/CCSDSPacket").unwrap();
    // From vectors.txt: a 72-bit WideBoxSum of 0x51.
    let h = "0a3fc02a001400000000000000000b123400000000000000005177";
    let data: Vec<u8> = (0..h.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap())
        .collect();
    let mut scratch = m.scratch();
    let node = m.unpack(tm, &data, &mut scratch).unwrap();
    assert_eq!(node, m.container(top, "/Demo/WideFramed").unwrap());
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let slot = m.entry(node, "WideBoxSum").unwrap();
    store.set(slot, Datum::Int(0x51)).unwrap();
    let mut out = Buffer::with_capacity(256);
    for round in 0..3 {
        let before = ALLOCS.load(Ordering::Relaxed);
        let packed = m.pack(node, &store, &mut out).unwrap();
        let made = ALLOCS.load(Ordering::Relaxed) - before;
        assert_eq!(packed, &data[..]);
        assert_eq!(made, 0, "packing WideFramed ({round}) allocates");
    }
}

/// Checks that packing raw values a program sets, and then engineering
/// values again, time after time, allocates nothing and writes the raw
/// values as they are, for four calibrated values: R, a float on a
/// 96-bit integer encoding, a raw value wider than its engineering
/// value's storage; N, a 128-bit integer on a 16-bit encoding, an
/// engineering value held as a wide integer over a narrow raw value; W,
/// a 128-bit integer on a 96-bit encoding, both wide; and U, a float on
/// a 128-bit unsigned encoding, whose raw value 2^127 + 5 an `i128`
/// can't hold. A raw value is put into the room setup made for the
/// engineering value, and the engineering value back into it; U's, which
/// has no such room, is held unboxed. Called from the one test.
fn raw_values_pack_without_allocating() {
    let text = xtce::mission(
        r#"
        <ParameterTypeSet>
          <FloatParameterType name="RT" sizeInBits="64">
            <IntegerDataEncoding sizeInBits="96"><DefaultCalibrator>
              <PolynomialCalibrator><Term coefficient="0.5" exponent="1"/>
              </PolynomialCalibrator></DefaultCalibrator>
            </IntegerDataEncoding></FloatParameterType>
          <IntegerParameterType name="NT" sizeInBits="128" signed="false">
            <IntegerDataEncoding sizeInBits="16"><DefaultCalibrator>
              <PolynomialCalibrator><Term coefficient="2" exponent="1"/>
              </PolynomialCalibrator></DefaultCalibrator>
            </IntegerDataEncoding></IntegerParameterType>
          <IntegerParameterType name="WT" sizeInBits="128" signed="false">
            <IntegerDataEncoding sizeInBits="96"><DefaultCalibrator>
              <PolynomialCalibrator><Term coefficient="2" exponent="1"/>
              </PolynomialCalibrator></DefaultCalibrator>
            </IntegerDataEncoding></IntegerParameterType>
          <FloatParameterType name="UT" sizeInBits="64">
            <IntegerDataEncoding sizeInBits="128"><DefaultCalibrator>
              <PolynomialCalibrator><Term coefficient="0.5" exponent="1"/>
              </PolynomialCalibrator></DefaultCalibrator>
            </IntegerDataEncoding></FloatParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="R" parameterTypeRef="RT"/>
          <Parameter name="N" parameterTypeRef="NT"/>
          <Parameter name="W" parameterTypeRef="WT"/>
          <Parameter name="U" parameterTypeRef="UT"/>
        </ParameterSet>
        <ContainerSet><SequenceContainer name="P"><EntryList>
          <ParameterRefEntry parameterRef="R"/>
          <ParameterRefEntry parameterRef="N"/>
          <ParameterRefEntry parameterRef="W"/>
          <ParameterRefEntry parameterRef="U"/>
        </EntryList></SequenceContainer></ContainerSet>"#,
        "",
    );
    // The engineering values are packed through the calibrators inverted
    // (undefined 158).
    let r = Resolutions::parse([
        "wide-calibration:double",
        "calibrated-rounding:half-up",
        "calibrator-inverse:invert",
    ])
    .unwrap();
    let m = Mission::read_from_with(numbered([text.as_bytes()]), &r).unwrap();
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let slot = |name| m.entry(p, name).unwrap();
    let (rs, ns, ws, us) = (slot("R"), slot("N"), slot("W"), slot("U"));
    // U's raw value, 2^127 + 5, as a wide integer: its 16 bytes, then
    // zeros for its sign.
    let u = (1u128 << 127) + 5;
    let mut le = [0u8; WIDE_BYTES];
    le[..16].copy_from_slice(&u.to_le_bytes());
    let u_raw = from_le_bytes(&le).unwrap();
    // R's raw value 2^62 (bytes 0-11), N's 5 (12-13), W's 9 (14-25) and
    // U's 2^127 + 5 (26-41: 80, fourteen zeros, 05), each written as it
    // is, most significant byte first.
    let mut raw = [0u8; 42];
    raw[4] = 0x40;
    raw[13] = 5;
    raw[25] = 9;
    raw[26] = 0x80;
    raw[41] = 5;
    // R 2^62, raw 2^63; N 12, raw 6; W 14, raw 7; U 2^62, raw 2^63, whose
    // top byte is U's ninth.
    let mut eng = [0u8; 42];
    eng[4] = 0x80;
    eng[13] = 6;
    eng[25] = 7;
    eng[34] = 0x80;
    let mut store = m.store();
    let mut out = Buffer::with_capacity(64);
    for round in 0..3 {
        store.set_raw(rs, Datum::Int(1 << 62)).unwrap();
        store.set_raw(ns, Datum::Int(5)).unwrap();
        store.set_raw(ws, Datum::Int(9)).unwrap();
        store.set_raw(us, Datum::Big(&u_raw)).unwrap();
        let before = ALLOCS.load(Ordering::Relaxed);
        let packed = m.pack(p, &store, &mut out).unwrap();
        let made = ALLOCS.load(Ordering::Relaxed) - before;
        assert_eq!(packed, &raw[..], "raw values ({round})");
        assert_eq!(made, 0, "packing raw values ({round}) allocates");
        // The raw value set is given back as it was set.
        assert_eq!(
            store.get_raw(us).value(),
            Some(Datum::Big(&u_raw)),
            "({round})"
        );
        store.set(rs, Datum::Float(2f64.powi(62))).unwrap();
        store.set(ns, Datum::Int(12)).unwrap();
        store.set(ws, Datum::Int(14)).unwrap();
        store.set(us, Datum::Float(2f64.powi(62))).unwrap();
        let before = ALLOCS.load(Ordering::Relaxed);
        let packed = m.pack(p, &store, &mut out).unwrap();
        let made = ALLOCS.load(Ordering::Relaxed) - before;
        assert_eq!(packed, &eng[..], "engineering values ({round})");
        assert_eq!(made, 0, "packing engineering values ({round}) allocates");
    }
}

/// How many outputs [`many_outputs_derive_without_allocating`]'s
/// CustomAlgorithm gives: more than the 32 the codec once gathered on the
/// stack, which it gathered on the heap past that.
const MANY: usize = 40;

/// Checks that evaluating a CustomAlgorithm with [`MANY`] outputs
/// allocates nothing, time after time: the room its function writes them
/// into is made with the scratch, as large as the mission's largest
/// algorithm needs. Called from the one test.
fn many_outputs_derive_without_allocating() {
    let params: String = (0..MANY)
        .map(|j| format!(r#"<Parameter name="O{j}" parameterTypeRef="F"/>"#))
        .collect();
    let outs: String = (0..MANY)
        .map(|j| format!(r#"<OutputParameterRef parameterRef="O{j}"/>"#))
        .collect();
    let text = xtce::mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
            <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <FloatParameterType name="F" sizeInBits="64"/>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="X" parameterTypeRef="U8"/>{params}
        </ParameterSet>
        <ContainerSet><SequenceContainer name="P"><EntryList>
          <ParameterRefEntry parameterRef="X"/>
        </EntryList></SequenceContainer></ContainerSet>
        <AlgorithmSet><CustomAlgorithm name="Many">
          <InputSet><InputParameterInstanceRef parameterRef="X"/></InputSet>
          <OutputSet>{outs}</OutputSet>
          <TriggerSet><OnContainerUpdateTrigger containerRef="P"/>
          </TriggerSet>
        </CustomAlgorithm></AlgorithmSet>"#
        ),
        "",
    );
    let mut m = Mission::read_from(numbered([text.as_bytes()])).unwrap();
    // Each output j is X + j.
    let many = Algorithm::outputs(|x, out: &mut [f64]| {
        let Some(Datum::Int(v)) = x.get(0) else {
            return false;
        };
        for (j, o) in out.iter_mut().enumerate() {
            *o = v as f64 + j as f64;
        }
        true
    });
    m.set_algorithm("Many", many).unwrap();
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    for x in [3u8, 7, 11] {
        m.unpack(p, &[x], &mut scratch).unwrap();
        let (mut count, mut last) = (0, None);
        let before = ALLOCS.load(Ordering::Relaxed);
        m.derived(&scratch, |_, v| {
            count += 1;
            last = match v {
                tcsxtce_parse::packet::Derived::Float(x) => Some(x),
                _ => None,
            };
        })
        .unwrap();
        let made = ALLOCS.load(Ordering::Relaxed) - before;
        assert_eq!(made, 0, "deriving {MANY} outputs ({x}) allocates");
        assert_eq!(count, MANY, "({x})");
        let want = f64::from(x) + (MANY - 1) as f64;
        assert_eq!(last, Some(want), "({x})");
    }
}

/// Checks that a stream deframes the bytes pushed through it without
/// allocating, once it is made. Called from the one test.
///
/// # Arguments
///
/// * `m` - The demo mission.
fn deframing_allocates_nothing(m: &Mission) {
    let mut dl = m.stream("/Demo/Downlink").unwrap();
    let h = "1acffc1d011111111111111111111111";
    let frame: Vec<u8> = (0..h.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap())
        .collect();
    let mut frames = 0;
    let before = ALLOCS.load(Ordering::Relaxed);
    for _ in 0..4 {
        if let Err(e) = dl.push(&frame, |_| frames += 1) {
            panic!("the demo's downlink refused its frame: {e:?}");
        }
    }
    let made = ALLOCS.load(Ordering::Relaxed) - before;
    assert!(frames > 0, "no frames found");
    assert_eq!(made, 0, "deframing allocates");
}

/// Checks that a binary value with no largest size of its own, which the
/// maximum field size bounds, is set without allocating in a mission read
/// without dynamic allocations, having that room from the start, and
/// that with them its storage starts empty and grows. The value is
/// unbounded.xtce's, as every value of the demo has a largest size.
/// Called from the one test.
fn unbounded_values_grow_only_with_dynamic_allocations() {
    let big = vec![0x5au8; 60_000];
    let read = |dynamic_allocations| {
        let opts = Options {
            dynamic_allocations,
            ..Options::default()
        };
        Mission::read_from_opts(
            numbered([File::open(mission_file("unbounded.xtce")).unwrap()]),
            &opts,
        )
        .unwrap()
    };
    for (m, grows) in [(&read(false), false), (&read(true), true)] {
        let rest = m.parameter_slots(m.top(), "/Unbounded/Blob").unwrap();
        let slot = rest.get(0).unwrap();
        assert!(m.unbounded().contains(&slot));
        let mut store = m.store();
        let before = ALLOCS.load(Ordering::Relaxed);
        store.set(slot, Datum::Binary(&big)).unwrap();
        let made = ALLOCS.load(Ordering::Relaxed) - before;
        assert_eq!(made != 0, grows, "{made} allocations");
        assert!(
            matches!(store.get(slot), Some(Datum::Binary(b)) if b == &big[..])
        );
    }
}

/// Checks that a store a program fills, never unpacked into, packs the
/// copies of repeated entries and containers, and a subset of an array,
/// from the room it was made with, and that unpacking what it packs, and
/// committing that, makes nothing either. Called from the one test, as
/// the allocation count is the whole program's.
///
/// # Arguments
///
/// * `m` - The demo mission.
fn copies_a_program_sets_pack_without_allocating(m: &Mission) {
    let top = m.top();
    let cases: [(&str, &[(&str, i128)]); 5] = [
        (
            "/Demo/Plan",
            &[
                ("SeqCount", 6),
                ("Leg.Mode", 1),
                ("Leg.Count", 2),
                ("Points[0]", 10),
                ("Points[1]", 20),
            ],
        ),
        (
            "/Demo/Fill",
            &[("SeqCount", 6), ("Slots[2]", 1), ("Slots[3]", 2)],
        ),
        (
            "/Demo/Pairs",
            &[
                ("SeqCount", 5),
                ("Pair[0].PairA", 1),
                ("Pair[0].PairB", 2),
                ("Pair[1].PairA", 3),
                ("Pair[1].PairB", 4),
            ],
        ),
        (
            "/Demo/SetManyLimits",
            &[
                ("SeqCount", 3),
                ("LimitsContainer[0].LimitKind", 7),
                ("LimitsContainer[0].Lo", -1),
                ("LimitsContainer[0].Hi", 1),
            ],
        ),
        // Integers of more than 64 bits, held in a fixed width.
        (
            "/Demo/SetWide",
            &[("SeqCount", 1), ("Offset", -5), ("Key", 1 << 100)],
        ),
    ];
    let mut out = Buffer::with_capacity(256);
    let mut scratch = m.scratch();
    let mut back = m.store();
    for (path, values) in cases {
        let cmd = m.meta_command(top, path).unwrap();
        let mut store = m.store();
        // PacketLength is an ordinary field, which unpacking doesn't
        // check: any value packs and unpacks again.
        store
            .set(m.entry(cmd, "PacketLength").unwrap(), Datum::Int(0))
            .unwrap();
        for (name, v) in values {
            let slot = m.entry(cmd, name).unwrap();
            let d = match m.slot_type(slot).kind() {
                "enum" => Datum::Enum(*v),
                _ => Datum::Int(*v),
            };
            store.set(slot, d).unwrap();
        }
        let before = ALLOCS.load(Ordering::Relaxed);
        let packed = m.pack(cmd, &store, &mut out).unwrap();
        let made = ALLOCS.load(Ordering::Relaxed) - before;
        assert_eq!(made, 0, "packing {path} allocates");
        let before = ALLOCS.load(Ordering::Relaxed);
        let got = m.unpack(cmd, packed, &mut scratch).unwrap();
        back.commit(&scratch).unwrap();
        let made = ALLOCS.load(Ordering::Relaxed) - before;
        assert_eq!(got, cmd, "{path}");
        assert_eq!(made, 0, "unpacking {path} allocates");
    }
}
