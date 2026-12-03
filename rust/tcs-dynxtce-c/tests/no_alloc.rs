//! Checks that the C interface allocates nothing once a mission's store,
//! scratch, values and streams are made: packing (a packet of more than
//! 4096 bytes among them), unpacking, measuring, getting and setting
//! values (wide integers among them), encoding and decoding lone values,
//! and taking a stream's bytes, as tcs-dynxtce's own `no_alloc` and
//! `values_no_alloc` tests check of the Rust. It calls the C functions,
//! which are `unsafe` because C calls them with raw pointers; each call
//! passes what the function's Safety section asks for.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::ffi::{c_void, CStr};
use std::fs;
use std::path::PathBuf;
use std::ptr;

use tcs_dynxtce_c::*;

/// Counts the allocations each thread makes.
struct Counting;

thread_local! {
    /// The allocations the thread has made so far: each test's own, so
    /// that the tests, which run at once on threads of their own, don't
    /// count one another's. A `Cell`, as no other thread uses it.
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

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        count();
        unsafe { System.alloc(l) }
    }

    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }

    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        count();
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

/// Reads a mission.
///
/// # Arguments
///
/// * `text` - Its document.
///
/// # Returns
///
/// The mission, to free with `tcs_dynxtce_mission_free`.
fn read(text: &[u8]) -> *mut tcs_dynxtce_mission {
    let docs = [text.as_ptr()];
    let lens = [text.len()];
    let mut m = ptr::null_mut();
    // SAFETY: one document of `lens[0]` bytes, and room for the mission.
    let r = unsafe {
        tcs_dynxtce_mission_read(docs.as_ptr(), lens.as_ptr(), 1, &mut m)
    };
    assert_eq!(r, 0, "{}", last_error());
    m
}

/// Gives the thread's last failure's message.
///
/// # Returns
///
/// The message.
fn last_error() -> String {
    // SAFETY: the message is NUL-terminated and lives until the next
    // call, after this copy is made.
    unsafe { CStr::from_ptr(tcs_dynxtce_last_error()) }
        .to_string_lossy()
        .into_owned()
}

/// Looks a parameter up.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `path` - Its path, NUL-terminated.
///
/// # Returns
///
/// Its slot.
fn parameter(m: *const tcs_dynxtce_mission, path: &CStr) -> tcs_dynxtce_slot {
    let mut s = tcs_dynxtce_slot {
        mission: 0,
        index: 0,
    };
    // SAFETY: `m` is a mission, `path` a C string, and `s` room for a
    // slot.
    let r = unsafe {
        tcs_dynxtce_parameter(m, tcs_dynxtce_top(m), path.as_ptr(), &mut s)
    };
    assert_eq!(r, 0, "{}", last_error());
    s
}

/// Looks a parameter type up.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `path` - Its path, NUL-terminated.
///
/// # Returns
///
/// The type.
fn parameter_type(
    m: *const tcs_dynxtce_mission,
    path: &CStr,
) -> tcs_dynxtce_type {
    let mut t = tcs_dynxtce_type {
        mission: 0,
        index: 0,
    };
    // SAFETY: `m` is a mission, `path` a C string, and `t` room for a
    // type.
    let r = unsafe {
        tcs_dynxtce_parameter_type(m, tcs_dynxtce_top(m), path.as_ptr(), &mut t)
    };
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
fn datum(kind: tcs_dynxtce_kind, i: i64, bytes: &[u8]) -> tcs_dynxtce_datum {
    tcs_dynxtce_datum {
        kind,
        i,
        f: 0.0,
        b: false,
        bytes: bytes.as_ptr(),
        len: bytes.len(),
    }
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
fn get(
    m: *const tcs_dynxtce_mission,
    s: *mut tcs_dynxtce_store,
    h: tcs_dynxtce_slot,
) -> tcs_dynxtce_datum {
    let mut d = datum(tcs_dynxtce_kind::Int, 0, &[]);
    // SAFETY: `m` is a mission, `s` one of its stores, and `d` room for
    // a datum.
    let r = unsafe { tcs_dynxtce_store_get(m, s, h, &mut d) };
    assert_eq!(r, 1, "{}", last_error());
    d
}

/// Gives a datum's bytes.
///
/// # Arguments
///
/// * `d` - The datum, whose bytes are still valid.
///
/// # Returns
///
/// The bytes.
fn bytes_of(d: &tcs_dynxtce_datum) -> &[u8] {
    // SAFETY: the datum's `len` bytes, which live as long as its store.
    unsafe { std::slice::from_raw_parts(d.bytes, d.len) }
}

/// Counts a stream's frames.
///
/// # Arguments
///
/// * `ctx`   - The count, a `usize`.
/// * `frame` - The frame.
/// * `len`   - Its bytes.
unsafe extern "C" fn count_frame(ctx: *mut c_void, _: *const u8, _: usize) {
    // SAFETY: `ctx` is the `usize` the test passes.
    unsafe { *(ctx as *mut usize) += 1 };
}

#[test]
fn the_c_interface_packs_and_unpacks_without_allocating() {
    let m = read(LARGE.as_bytes());
    let mut packet = tcs_dynxtce_node {
        mission: 0,
        index: 0,
    };
    // SAFETY: `m` is a mission, the path a C string, and `packet` room
    // for a node.
    let r = unsafe {
        tcs_dynxtce_container(
            m,
            tcs_dynxtce_top(m),
            c"/Large/Packet".as_ptr(),
            &mut packet,
        )
    };
    assert_eq!(r, 0, "{}", last_error());
    // SAFETY: `m` is a mission.
    assert_eq!(unsafe { tcs_dynxtce_max_bytes(m, packet) }, PACKET_BYTES);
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
    // SAFETY: `m` is a mission.
    let (store, scratch) =
        unsafe { (tcs_dynxtce_store_new(m), tcs_dynxtce_scratch_new(m)) };
    let mut node = packet;
    let mut out: *const u8 = ptr::null();
    let mut len = 0usize;
    let mut what = tcs_dynxtce_measured::Not;
    let mut count = 0usize;
    let mut packed = vec![0u8; PACKET_BYTES];
    let before = allocs();
    for _ in 0..10 {
        // SAFETY: `m` is a mission, `scratch` and `store` its, `data` has
        // `data.len()` bytes, and the rest are room for what goes there.
        unsafe {
            assert_eq!(
                tcs_dynxtce_measure(
                    m,
                    packet,
                    data.as_ptr(),
                    data.len() / 2,
                    scratch,
                    &mut what,
                    &mut count,
                ),
                0
            );
            assert_eq!(
                tcs_dynxtce_unpack(
                    m,
                    packet,
                    data.as_ptr(),
                    data.len(),
                    scratch,
                    &mut node,
                ),
                0
            );
            assert_eq!(tcs_dynxtce_commit(store, scratch), 0);
        }
        assert_eq!(get(m, store, id).i, 3);
        assert_eq!(bytes_of(&get(m, store, name)), b"probe");
        assert_eq!(bytes_of(&get(m, store, blob)), &data[9..5009]);
        // An integer of 1000 bits whose value an `int64_t` holds isn't
        // given as wide; one of 104 bits whose value it doesn't is.
        let d = get(m, store, big);
        assert_eq!((d.kind, d.i), (tcs_dynxtce_kind::Int, -2));
        let d = get(m, store, mid);
        assert_eq!(d.kind, tcs_dynxtce_kind::Big);
        assert_eq!(d.len, 16);
        let sets = [
            (id, datum(tcs_dynxtce_kind::Int, 4, &[])),
            (name, datum(tcs_dynxtce_kind::Str, 0, b"beacon")),
            (blob, datum(tcs_dynxtce_kind::Binary, 0, &other_blob)),
            (big, datum(tcs_dynxtce_kind::Big, 0, &wide_le)),
        ];
        for (h, d) in &sets {
            // SAFETY: `m` is a mission, `store` its, and `d` a datum
            // whose bytes are `len` long.
            assert_eq!(
                unsafe { tcs_dynxtce_store_set(m, store, *h, d) },
                0,
                "{}",
                last_error()
            );
        }
        // 2^998 is given as wide, in a whole `WideInt`'s bytes.
        let d = get(m, store, big);
        assert_eq!(d.kind, tcs_dynxtce_kind::Big);
        assert_eq!(d.len, std::mem::size_of::<tcs_dynxtce::WideInt>());
        assert_eq!(&bytes_of(&d)[..125], &wide_le[..]);
        // SAFETY: `m` is a mission, `store` its, and `out` and `len`
        // room for what goes there.
        let r =
            unsafe { tcs_dynxtce_pack(m, packet, store, &mut out, &mut len) };
        assert_eq!(r, 0, "{}", last_error());
        assert_eq!(len, PACKET_BYTES);
        // SAFETY: the `len` bytes packing gave, kept in the store.
        packed.copy_from_slice(unsafe { std::slice::from_raw_parts(out, len) });
        assert_eq!(packed[0], 4);
        assert_eq!(&packed[9..5009], &other_blob[..]);
        // A failure with a fixed message allocates nothing either.
        let bogus = tcs_dynxtce_slot {
            mission: u64::MAX,
            index: 0,
        };
        let mut d = datum(tcs_dynxtce_kind::Int, 0, &[]);
        // SAFETY: as `get`'s.
        let r = unsafe { tcs_dynxtce_store_get(m, store, bogus, &mut d) };
        assert_eq!(r, tcs_dynxtce_status::Argument as i32);
    }
    let made = allocs() - before;
    assert_eq!(made, 0, "{made} allocations");
    assert_ne!(what, tcs_dynxtce_measured::Not);
    assert_eq!(node.index, packet.index);
    // SAFETY: each came from its function and isn't used again.
    unsafe {
        tcs_dynxtce_scratch_free(scratch);
        tcs_dynxtce_store_free(store);
        tcs_dynxtce_mission_free(m);
    }
}

#[test]
fn the_c_interface_encodes_and_decodes_without_allocating() {
    let m = read(LARGE.as_bytes());
    let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/mission/demo.xtce");
    let demo = read(&fs::read(demo).unwrap());
    let probes = parameter_type(demo, c"/Demo/ProbesType");
    let name = parameter_type(demo, c"/Demo/Name8Type");
    let mid = parameter_type(m, c"/Large/MidType");
    let mut n = 0;
    // SAFETY: `demo` is a mission and `n` room for a `size_t`.
    assert!(unsafe { tcs_dynxtce_value_count(demo, probes, &mut n) });
    assert_eq!(n, 6);
    // SAFETY: each mission is the type's.
    let (ps, ns, ms) = unsafe {
        (
            tcs_dynxtce_values_new(demo, probes),
            tcs_dynxtce_values_new(demo, name),
            tcs_dynxtce_values_new(m, mid),
        )
    };
    let probe_values: Vec<_> = (1..=6)
        .map(|i| datum(tcs_dynxtce_kind::Int, i, &[]))
        .collect();
    let name_value = [datum(tcs_dynxtce_kind::Str, 0, b"probe")];
    // -2^100, sign-extended to 16 bytes.
    let mut wide = [0u8; 16];
    wide[12] = 0xf0;
    wide[13..].fill(0xff);
    let mid_value = [datum(tcs_dynxtce_kind::Big, 0, &wide)];
    let mut out = [0u8; 32];
    let mut got = [datum(tcs_dynxtce_kind::Int, 0, &[]); 6];
    let cases = [
        (demo, probes, ps, &probe_values[..]),
        (demo, name, ns, &name_value[..]),
        (m, mid, ms, &mid_value[..]),
    ];
    let before = allocs();
    for _ in 0..10 {
        for &(mi, t, s, values) in &cases {
            let (mut written, mut used) = (0, 0);
            // SAFETY: `mi` is a mission, `s` storage made for `t`,
            // `values` has its `len()` datums, `out` and `got` their
            // `len()` bytes and datums, and the rest room for a `size_t`.
            unsafe {
                let r = tcs_dynxtce_encode(
                    mi,
                    t,
                    s,
                    values.as_ptr(),
                    values.len(),
                    out.as_mut_ptr(),
                    out.len(),
                    &mut written,
                );
                assert_eq!(r, 0, "{}", last_error());
                let r = tcs_dynxtce_decode(
                    mi,
                    t,
                    s,
                    out.as_ptr(),
                    written,
                    got.as_mut_ptr(),
                    values.len(),
                    &mut used,
                );
                assert_eq!(r, 0, "{}", last_error());
            }
            assert_eq!(used, written);
            for (g, v) in got.iter().zip(values) {
                assert_eq!(g.kind, v.kind);
                assert_eq!(g.i, v.i);
                assert_eq!(bytes_of(g), bytes_of(v));
            }
        }
    }
    let made = allocs() - before;
    assert_eq!(made, 0, "{made} allocations");
    // SAFETY: each came from its function and isn't used again.
    unsafe {
        tcs_dynxtce_values_free(ps);
        tcs_dynxtce_values_free(ns);
        tcs_dynxtce_values_free(ms);
        tcs_dynxtce_mission_free(m);
        tcs_dynxtce_mission_free(demo);
    }
}

#[test]
fn the_c_interface_deframes_without_allocating() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/mission/demo.xtce");
    let m = read(&fs::read(path).unwrap());
    let mut d = ptr::null_mut();
    // SAFETY: `m` is a mission, the path a C string, and `d` room for a
    // stream.
    let r =
        unsafe { tcs_dynxtce_stream(m, c"/Demo/Downlink".as_ptr(), &mut d) };
    assert_eq!(r, 0, "{}", last_error());
    let frame: Vec<u8> = [0x1a, 0xcf, 0xfc, 0x1d, 0x01]
        .into_iter()
        .chain([0x11; 11])
        .collect();
    let mut frames = 0usize;
    let before = allocs();
    for _ in 0..20 {
        // SAFETY: `d` is a stream, `frame` has its `len()` bytes, and
        // `frames` is the `usize` `count_frame` counts in.
        unsafe {
            tcs_dynxtce_deframer_push(
                d,
                frame.as_ptr(),
                frame.len(),
                count_frame,
                &mut frames as *mut usize as *mut c_void,
            )
        };
    }
    let made = allocs() - before;
    assert_eq!(made, 0, "{made} allocations");
    assert!(frames > 0);
    // SAFETY: each came from its function and isn't used again.
    unsafe {
        tcs_dynxtce_deframer_free(d);
        tcs_dynxtce_mission_free(m);
    }
}

#[test]
fn a_long_message_is_cut_short() {
    let m = read(LARGE.as_bytes());
    let mut path = vec![b'x'; 10_000];
    path.push(0);
    let path = CStr::from_bytes_with_nul(&path).unwrap();
    let mut n = tcs_dynxtce_node {
        mission: 0,
        index: 0,
    };
    // SAFETY: `m` is a mission, `path` a C string, and `n` room for a
    // node.
    let r = unsafe {
        tcs_dynxtce_container(m, tcs_dynxtce_top(m), path.as_ptr(), &mut n)
    };
    assert_eq!(r, tcs_dynxtce_status::Lookup as i32);
    let e = last_error();
    assert_eq!(e.len(), 4095, "{e}");
    assert!(e.ends_with("xxx..."), "{e}");
    // SAFETY: `m` came from `read` and isn't used again.
    unsafe { tcs_dynxtce_mission_free(m) };
}
