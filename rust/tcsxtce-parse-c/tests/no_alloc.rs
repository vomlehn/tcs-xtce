//! Checks that the run-time codec's C interface allocates nothing once a
//! mission's store, scratch, values and streams are made: packing (a
//! packet of more than 4096 bytes among them), unpacking, measuring,
//! getting and setting values (wide integers among them), encoding and
//! decoding lone values, taking a stream's bytes, and failing, as
//! tcsxtce-parse's own `no_alloc` tests check of the Rust.  It calls the
//! functions as Rust, through safer_ffi's types; the only unsafe code is
//! the allocator that counts and the reading of what a function writes
//! through an `Out`, as C reads it.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::ffi::{c_void, CStr};
use std::fs;
use std::mem::ManuallyDrop;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use safer_ffi::prelude::*;
use tcsxtce_parse::dynxtce::WideInt;
use tcsxtce_parse_c::dynxtce::*;

/// Counts the allocations each thread makes.
struct Counting;

thread_local! {
    /// The allocations the thread has made so far: each test's own, so
    /// that the tests, which run at once on threads of their own, don't
    /// count one another's.  A `Cell`, as no other thread uses it.
    static ALLOCS: Cell<usize> = const { Cell::new(0) };
}

/// Counts an allocation of the thread's.
fn count() {
    // Not while the thread is being torn down.
    let _ = ALLOCS.try_with(|a| a.set(a.get() + 1));
}

/// Gives the allocations the thread has made so far.
///
/// # Returns
///
/// How many.
fn allocs() -> usize {
    ALLOCS.with(Cell::get)
}

// SAFETY: each function passes its arguments to the system allocator's,
// which keeps the promises GlobalAlloc asks for; counting touches only a
// thread-local counter.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        count();
        // SAFETY: as the caller promised.
        unsafe { System.alloc(l) }
    }

    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        // SAFETY: as the caller promised.
        unsafe { System.dealloc(p, l) }
    }

    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        count();
        // SAFETY: as the caller promised.
        unsafe { System.realloc(p, l, n) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

/// A mission whose one packet is more than 4096 bytes: an identifier, a
/// name, 5000 bytes of binary, a signed integer of 1000 bits, one of 104
/// bits, then a byte.
const LARGE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214" name="Large">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType>
      <StringParameterType name="Name8Type">
        <StringDataEncoding>
          <SizeInBits>
            <Fixed>
              <FixedValue>64</FixedValue>
            </Fixed>
            <TerminationChar>00</TerminationChar>
          </SizeInBits>
        </StringDataEncoding>
      </StringParameterType>
      <BinaryParameterType name="BlobType">
        <BinaryDataEncoding>
          <SizeInBits>
            <FixedValue>40000</FixedValue>
          </SizeInBits>
        </BinaryDataEncoding>
      </BinaryParameterType>
      <IntegerParameterType name="BigType" signed="true" sizeInBits="1000">
        <IntegerDataEncoding sizeInBits="1000" encoding="twosComplement"/>
      </IntegerParameterType>
      <IntegerParameterType name="MidType" signed="true" sizeInBits="104">
        <IntegerDataEncoding sizeInBits="104" encoding="twosComplement"/>
      </IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="Id" parameterTypeRef="U8"/>
      <Parameter name="Name" parameterTypeRef="Name8Type"/>
      <Parameter name="Blob" parameterTypeRef="BlobType"/>
      <Parameter name="Big" parameterTypeRef="BigType"/>
      <Parameter name="Mid" parameterTypeRef="MidType"/>
      <Parameter name="Tail" parameterTypeRef="U8"/>
    </ParameterSet>
    <ContainerSet>
      <SequenceContainer name="Packet">
        <EntryList>
          <ParameterRefEntry parameterRef="Id"/>
          <ParameterRefEntry parameterRef="Name"/>
          <ParameterRefEntry parameterRef="Blob"/>
          <ParameterRefEntry parameterRef="Big"/>
          <ParameterRefEntry parameterRef="Mid"/>
          <ParameterRefEntry parameterRef="Tail"/>
        </EntryList>
      </SequenceContainer>
    </ContainerSet>
  </TelemetryMetaData>
</SpaceSystem>
"#;

/// The bytes of a packet of [`LARGE`].
const PACKET_BYTES: usize = 1 + 8 + 5000 + 125 + 13 + 1;

/// Gives the thread's last failure's message.
///
/// # Returns
///
/// The message.
fn last_error() -> String {
    let mut buf = vec![0u8; 8192];
    let n = xtce_dyn_last_error(c_slice::Mut::from(&mut buf[..]));
    String::from_utf8_lossy(&buf[..n]).into_owned()
}

/// Reads a mission.
///
/// # Arguments
///
/// * `text` - Its document.
///
/// # Returns
///
/// The mission.
fn read(text: &[u8]) -> repr_c::Box<xtce_dyn_mission> {
    let docs = [c_slice::Ref::from(text)];
    let mut m = ManuallyDrop::new(None);
    let r =
        xtce_dyn_mission_read(c_slice::Ref::from(&docs[..]), (&mut m).into());
    assert_eq!(r, 0, "{}", last_error());
    ManuallyDrop::into_inner(m).expect("a mission")
}

/// Reads the demo mission.
///
/// # Returns
///
/// The mission.
fn demo() -> repr_c::Box<xtce_dyn_mission> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/mission/demo.xtce");
    read(&fs::read(path).unwrap())
}

/// Gives a path as C gives it.
///
/// # Arguments
///
/// * `path` - The path.
///
/// # Returns
///
/// It, for the functions that take a C string.
fn path(path: &CStr) -> Option<char_p::Ref<'_>> {
    Some(path.into())
}

/// Looks a parameter up.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `p` - Its path.
///
/// # Returns
///
/// Its slot.
fn parameter(m: &xtce_dyn_mission, p: &CStr) -> xtce_dyn_slot {
    let mut s = xtce_dyn_slot {
        mission: 0,
        index: 0,
    };
    let r = xtce_dyn_parameter(m, xtce_dyn_top(m), path(p), Some(&mut s));
    assert_eq!(r, 0, "{}", last_error());
    s
}

/// Looks a parameter type up.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `p` - Its path.
///
/// # Returns
///
/// The type.
fn parameter_type(m: &xtce_dyn_mission, p: &CStr) -> xtce_dyn_type {
    let mut t = xtce_dyn_type {
        mission: 0,
        index: 0,
    };
    let r = xtce_dyn_parameter_type(m, xtce_dyn_top(m), path(p), Some(&mut t));
    assert_eq!(r, 0, "{}", last_error());
    t
}

/// Makes a datum.
///
/// # Arguments
///
/// * `kind`  - Its kind.
/// * `i`     - Its integer.
/// * `bytes` - Its bytes.
///
/// # Returns
///
/// The datum, borrowing the bytes.
fn datum(kind: xtce_dyn_kind, i: i64, bytes: &[u8]) -> xtce_dyn_datum<'_> {
    xtce_dyn_datum {
        kind,
        i,
        f: 0.0,
        b: false,
        bytes: c_slice::Ref::from(bytes),
    }
}

/// Calls a function that gives a value through an `Out`, and gives the
/// value.  The `Out` and the value share a lifetime, as safer_ffi has
/// it, so safe Rust can't read what was written while the borrow lasts;
/// C, which these functions are for, reads it through a pointer, as this
/// does.
///
/// # Arguments
///
/// * `f` - Calls the function with the `Out`, and gives its status.
///
/// # Returns
///
/// The status and the value.
fn through_out<'a, T: Copy + 'a>(
    f: impl FnOnce(Out<'a, T>) -> i32,
) -> (i32, T) {
    let mut v = std::mem::MaybeUninit::<T>::uninit();
    let p: *mut std::mem::MaybeUninit<T> = &mut v;
    // SAFETY: `p` points to `v`, which outlives the call and is not
    // otherwise used until the read below.
    let r = f(unsafe { &mut *p }.into());
    // SAFETY: every function this test calls writes its `Out` whatever
    // it returns, so `v` holds a `T`; `T` is `Copy`.
    (r, unsafe { p.read().assume_init() })
}

/// Gives a slot's value.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `s` - The store.
/// * `h` - The slot.
///
/// # Returns
///
/// The value, borrowing the store.
fn get<'a>(
    m: &xtce_dyn_mission,
    s: &'a mut xtce_dyn_store,
    h: xtce_dyn_slot,
) -> xtce_dyn_datum<'a> {
    let (r, d) = through_out(|o| xtce_dyn_store_get(m, s, h, o));
    assert_eq!(r, 1, "{}", last_error());
    d
}

/// The frames [`count_frame`] has been given.
static FRAMES: AtomicUsize = AtomicUsize::new(0);

/// Counts a stream's frames, in [`FRAMES`].
///
/// # Arguments
///
/// * `ctx`   - Not used.
/// * `frame` - The frame.
/// * `len`   - Its bytes.
extern "C" fn count_frame(_ctx: *mut c_void, _frame: *const u8, _len: usize) {
    FRAMES.fetch_add(1, Ordering::Relaxed);
}

#[test]
fn the_c_interface_packs_and_unpacks_without_allocating() {
    let m = read(LARGE.as_bytes());
    let m = &*m;
    let mut packet = xtce_dyn_node {
        mission: 0,
        index: 0,
    };
    let r = xtce_dyn_container(
        m,
        xtce_dyn_top(m),
        path(c"/Large/Packet"),
        Some(&mut packet),
    );
    assert_eq!(r, 0, "{}", last_error());
    assert_eq!(xtce_dyn_max_bytes(m, packet), PACKET_BYTES);
    let id = parameter(m, c"/Large/Id");
    let name = parameter(m, c"/Large/Name");
    let blob = parameter(m, c"/Large/Blob");
    let big = parameter(m, c"/Large/Big");
    let mid = parameter(m, c"/Large/Mid");
    // Id 3, "probe", 5000 bytes of 0x5a, -2 in 1000 bits, -2^100 in 104,
    // then 7.
    let mut data = vec![3u8];
    data.extend_from_slice(b"probe\0\0\0");
    data.extend_from_slice(&[0x5a; 5000]);
    data.extend_from_slice(&[0xff; 124]);
    data.push(0xfe);
    data.extend_from_slice(&[0xf0]);
    data.extend_from_slice(&[0; 12]);
    data.push(7);
    assert_eq!(data.len(), PACKET_BYTES);
    let other_blob = vec![0xa5u8; 5000];
    let mut wide_le = vec![0u8; 125];
    wide_le[124] = 0x40;
    let mut store = xtce_dyn_store_new(m);
    let mut scratch = xtce_dyn_scratch_new(m);
    let mut node = packet;
    let mut what = XTCE_DYN_MEASURED_NOT;
    let mut count = 0usize;
    let mut packed = vec![0u8; PACKET_BYTES];
    let before = allocs();
    for _ in 0..10 {
        let r = xtce_dyn_measure(
            m,
            packet,
            c_slice::Ref::from(&data[..data.len() / 2]),
            &mut scratch,
            Some(&mut what),
            Some(&mut count),
        );
        assert_eq!(r, 0, "{}", last_error());
        let r = xtce_dyn_unpack(
            m,
            packet,
            c_slice::Ref::from(&data[..]),
            &mut scratch,
            Some(&mut node),
        );
        assert_eq!(r, 0, "{}", last_error());
        assert_eq!(xtce_dyn_commit(&mut store, &scratch), 0);
        assert_eq!(get(m, &mut store, id).i, 3);
        assert_eq!(get(m, &mut store, name).bytes.as_slice(), b"probe");
        assert_eq!(get(m, &mut store, blob).bytes.as_slice(), &data[9..5009]);
        // An integer of 1000 bits whose value an `int64_t` holds isn't
        // given as wide; one of 104 bits whose value it doesn't is.
        let d = get(m, &mut store, big);
        assert_eq!((d.kind, d.i), (XTCE_DYN_KIND_INT, -2));
        let d = get(m, &mut store, mid);
        assert_eq!(d.kind, XTCE_DYN_KIND_BIG);
        assert_eq!(d.bytes.len(), 16);
        let sets = [
            (id, datum(XTCE_DYN_KIND_INT, 4, &[])),
            (name, datum(XTCE_DYN_KIND_STR, 0, b"beacon")),
            (blob, datum(XTCE_DYN_KIND_BINARY, 0, &other_blob)),
            (big, datum(XTCE_DYN_KIND_BIG, 0, &wide_le)),
        ];
        for (h, d) in &sets {
            let r = xtce_dyn_store_set(m, &mut store, *h, d);
            assert_eq!(r, 0, "{}", last_error());
        }
        // 2^998 is given as wide, in a whole `WideInt`'s bytes.
        let d = get(m, &mut store, big);
        assert_eq!(d.kind, XTCE_DYN_KIND_BIG);
        assert_eq!(d.bytes.len(), std::mem::size_of::<WideInt>());
        assert_eq!(&d.bytes.as_slice()[..125], &wide_le[..]);
        let (r, out) = through_out(|o| xtce_dyn_pack(m, packet, &mut store, o));
        assert_eq!(r, 0, "{}", last_error());
        assert_eq!(out.len(), PACKET_BYTES);
        packed.copy_from_slice(out.as_slice());
        assert_eq!(packed[0], 4);
        assert_eq!(&packed[9..5009], &other_blob[..]);
        // A failure with a fixed message allocates nothing either.
        let bogus = xtce_dyn_slot {
            mission: u64::MAX,
            index: 0,
        };
        let (r, _) =
            through_out(|o| xtce_dyn_store_get(m, &mut store, bogus, o));
        assert_eq!(r, XTCE_DYN_STATUS_ARGUMENT);
    }
    let made = allocs() - before;
    assert_eq!(made, 0, "{made} allocations");
    assert_ne!(what, XTCE_DYN_MEASURED_NOT);
    assert_eq!(node.index, packet.index);
}

#[test]
fn the_c_interface_encodes_and_decodes_without_allocating() {
    let large = read(LARGE.as_bytes());
    let demo = demo();
    let (lm, dm) = (&*large, &*demo);
    let probes = parameter_type(dm, c"/Demo/ProbesType");
    let name = parameter_type(dm, c"/Demo/Name8Type");
    let mid = parameter_type(lm, c"/Large/MidType");
    let i200 = parameter_type(dm, c"/Demo/WideI200");
    let mut n = 0;
    assert!(xtce_dyn_value_count(dm, probes, Some(&mut n)));
    assert_eq!(n, 6);
    let mut ps = xtce_dyn_value_space_new(dm, probes).unwrap();
    let mut ns = xtce_dyn_value_space_new(dm, name).unwrap();
    let mut ms = xtce_dyn_value_space_new(lm, mid).unwrap();
    let mut ws = xtce_dyn_value_space_new(dm, i200).unwrap();
    let probe_values: Vec<_> =
        (1..=6).map(|i| datum(XTCE_DYN_KIND_INT, i, &[])).collect();
    let name_value = [datum(XTCE_DYN_KIND_STR, 0, b"probe")];
    // -2^100, sign-extended to 16 bytes.
    let mut wide = [0u8; 16];
    wide[12] = 0xf0;
    wide[13..].fill(0xff);
    let mid_value = [datum(XTCE_DYN_KIND_BIG, 0, &wide)];
    // -2^150, wider than 128 bits, in a whole `WideInt`'s bytes, as
    // decoding gives it.
    let mut i200_le = vec![0xffu8; std::mem::size_of::<WideInt>()];
    i200_le[..18].fill(0);
    i200_le[18] = 0xc0;
    let i200_value = [datum(XTCE_DYN_KIND_BIG, 0, &i200_le)];
    let mut out = [0u8; 32];
    let mut cases = [
        (dm, probes, &mut ps, &probe_values[..]),
        (dm, name, &mut ns, &name_value[..]),
        (lm, mid, &mut ms, &mid_value[..]),
        (dm, i200, &mut ws, &i200_value[..]),
    ];
    let before = allocs();
    for _ in 0..10 {
        for (mi, t, s, values) in cases.iter_mut() {
            let (mut written, mut used) = (0, 0);
            let r = xtce_dyn_encode(
                mi,
                *t,
                s,
                c_slice::Ref::from(*values),
                c_slice::Mut::from(&mut out[..]),
                Some(&mut written),
            );
            assert_eq!(r, 0, "{}", last_error());
            let mut got = [datum(XTCE_DYN_KIND_INT, 0, &[]); 6];
            let r = xtce_dyn_decode(
                mi,
                *t,
                s,
                c_slice::Ref::from(&out[..written]),
                c_slice::Mut::from(&mut got[..values.len()]),
                Some(&mut used),
            );
            assert_eq!(r, 0, "{}", last_error());
            assert_eq!(used, written);
            for (g, v) in got.iter().zip(values.iter()) {
                assert_eq!(g.kind, v.kind);
                assert_eq!(g.i, v.i);
                assert_eq!(g.bytes.as_slice(), v.bytes.as_slice());
            }
        }
    }
    let made = allocs() - before;
    assert_eq!(made, 0, "{made} allocations");
}

#[test]
fn the_c_interface_deframes_without_allocating() {
    let m = demo();
    let mut d = ManuallyDrop::new(None);
    let r = xtce_dyn_stream(&m, path(c"/Demo/Downlink"), (&mut d).into());
    assert_eq!(r, 0, "{}", last_error());
    let mut d = ManuallyDrop::into_inner(d).expect("a stream");
    let frame: Vec<u8> = [0x1a, 0xcf, 0xfc, 0x1d, 0x01]
        .into_iter()
        .chain([0x11; 11])
        .collect();
    let before = allocs();
    for _ in 0..20 {
        xtce_dyn_deframer_push(
            &mut d,
            c_slice::Ref::from(&frame[..]),
            count_frame,
            std::ptr::null_mut(),
        );
    }
    let made = allocs() - before;
    assert_eq!(made, 0, "{made} allocations");
    assert!(FRAMES.load(Ordering::Relaxed) > 0);
}

#[test]
fn a_long_message_is_cut_short() {
    let m = read(LARGE.as_bytes());
    let mut p = vec![b'x'; 10_000];
    p.push(0);
    let p = CStr::from_bytes_with_nul(&p).unwrap();
    let mut n = xtce_dyn_node {
        mission: 0,
        index: 0,
    };
    let r = xtce_dyn_container(&m, xtce_dyn_top(&m), path(p), Some(&mut n));
    assert_eq!(r, XTCE_DYN_STATUS_LOOKUP);
    let e = last_error();
    assert_eq!(e.len(), 4096, "{e}");
    assert!(e.ends_with("xxx..."), "{e}");
}
