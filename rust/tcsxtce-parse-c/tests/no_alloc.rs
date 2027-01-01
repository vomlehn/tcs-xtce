//! Checks that the run-time codec's C interface allocates nothing once a
//! mission's store, scratch, values and streams are made: packing (a
//! packet of more than 4096 bytes among them), unpacking, measuring,
//! getting and setting values (wide integers among them), encoding and
//! decoding lone values, taking a stream's bytes, and failing and
//! describing the failure, as tcsxtce-parse's own `no_alloc` tests check
//! of the Rust.  It calls the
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
/// name, 5000 bytes of binary, a signed integer of 128 bits, one of 104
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
      <IntegerParameterType name="BigType" signed="true" sizeInBits="128">
        <IntegerDataEncoding sizeInBits="128" encoding="twosComplement"/>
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
const PACKET_BYTES: usize = 1 + 8 + 5000 + 16 + 13 + 1;

/// Gives a call's result's message.
///
/// # Arguments
///
/// * `r` - The result.
/// * `m` - The mission the call was given, if any.
///
/// # Returns
///
/// The message.
fn msg(r: &xtce_dyn_result, m: Option<&xtce_dyn_mission>) -> String {
    let mut buf = vec![0u8; 8192];
    let n = xtce_dyn_describe(r, m, c_slice::Mut::from(&mut buf[..]));
    String::from_utf8_lossy(&buf[..n]).into_owned()
}

/// Calls a function that makes an object and gives it through an `Out`,
/// and gives the object.
///
/// # Arguments
///
/// * `f` - Calls the function with the `Out`, and gives its result.
///
/// # Returns
///
/// The object.
fn made<B>(f: impl for<'a> FnOnce(Out<'a, Option<B>>) -> xtce_dyn_result) -> B {
    let mut b = ManuallyDrop::new(None);
    let r = f((&mut b).into());
    assert_eq!(r.status, 0, "{}", msg(&r, None));
    ManuallyDrop::into_inner(b).expect("an object")
}

/// Reads a mission, its strings' sizes counting what is inside them
/// (`--resolve-open string-size-includes:counted-in`), as [`LARGE`]'s
/// terminated string needs.
///
/// # Arguments
///
/// * `text` - Its document.
///
/// # Returns
///
/// The mission.
fn read(text: &[u8]) -> repr_c::Box<xtce_dyn_mission> {
    read_resolved(text, c"string-size-includes:counted-in")
}

/// Reads a mission, resolving what XTCE leaves open as `--resolve-open`
/// does.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `resolve` - The `--resolve-open` value.
///
/// # Returns
///
/// The mission.
fn read_resolved(text: &[u8], resolve: &CStr) -> repr_c::Box<xtce_dyn_mission> {
    let docs = [xtce_dyn_document {
        name: None,
        text: c_slice::Ref::from(text),
    }];
    made(|o| {
        xtce_dyn_mission_read_resolved(
            c_slice::Ref::from(&docs[..]),
            Some(resolve.into()),
            o,
            None,
        )
    })
}

/// Reads the --resolve-open readings a mission of tests/mission is read
/// with, from a file there of one reading a line, or from every `*.txt`
/// file of a directory there, in the order of their names (the demo's,
/// one file an issue), lines starting with # and empty lines left out,
/// as the Makefile reads them.
///
/// # Arguments
///
/// * `name` - The file's or the directory's name.
///
/// # Returns
///
/// The readings, joined with commas.
fn readings(name: &str) -> std::ffi::CString {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/mission");
    let path = path.join(name);
    let mut files = if path.is_dir() {
        fs::read_dir(&path)
            .expect("readings")
            .map(|e| e.expect("readings").path())
            .filter(|p| p.extension().is_some_and(|x| x == "txt"))
            .collect()
    } else {
        vec![path]
    };
    files.sort();
    let mut readings = Vec::new();
    for f in files {
        let text = fs::read_to_string(f).expect("readings");
        readings.extend(
            text.lines()
                .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
                .map(str::to_owned),
        );
    }
    std::ffi::CString::new(readings.join(",")).unwrap()
}

/// Reads the demo mission, with the readings the Makefile gives it, from
/// tests/mission/demo-resolve-open/.
///
/// # Returns
///
/// The mission.
fn demo() -> repr_c::Box<xtce_dyn_mission> {
    let mission =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/mission");
    let resolve = readings("demo-resolve-open");
    read_resolved(&fs::read(mission.join("demo.xtce")).unwrap(), &resolve)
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
    let r = xtce_dyn_parameter(
        m,
        xtce_dyn_top(m),
        path(p),
        Some(&mut s),
        no_room(),
        None,
    );
    assert_eq!(r.status, 0, "{}", msg(&r, Some(m)));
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
    let r = xtce_dyn_parameter_type(
        m,
        xtce_dyn_top(m),
        path(p),
        Some(&mut t),
        no_room(),
        None,
    );
    assert_eq!(r.status, 0, "{}", msg(&r, Some(m)));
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
/// * `f` - Calls the function with the `Out`, and gives its result.
///
/// # Returns
///
/// The result and the value.
fn through_out<'a, T: Copy + 'a>(
    f: impl FnOnce(Out<'a, T>) -> xtce_dyn_result,
) -> (xtce_dyn_result, T) {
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
    let mut has = false;
    let (r, d) =
        through_out(|o| xtce_dyn_store_get(m, s, h, o, Some(&mut has)));
    assert_eq!(r.status, 0, "{}", msg(&r, Some(m)));
    assert!(has);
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
        no_room(),
        None,
    );
    assert_eq!(r.status, 0, "{}", msg(&r, Some(m)));
    assert_eq!(xtce_dyn_max_bytes(m, packet), PACKET_BYTES);
    let id = parameter(m, c"/Large/Id");
    let name = parameter(m, c"/Large/Name");
    let blob = parameter(m, c"/Large/Blob");
    let big = parameter(m, c"/Large/Big");
    let mid = parameter(m, c"/Large/Mid");
    // Id 3, "probe", 5000 bytes of 0x5a, -2 in 128 bits, -2^100 in 104,
    // then 7.
    let mut data = vec![3u8];
    data.extend_from_slice(b"probe\0\0\0");
    data.extend_from_slice(&[0x5a; 5000]);
    data.extend_from_slice(&[0xff; 15]);
    data.push(0xfe);
    data.extend_from_slice(&[0xf0]);
    data.extend_from_slice(&[0; 12]);
    data.push(7);
    assert_eq!(data.len(), PACKET_BYTES);
    let other_blob = vec![0xa5u8; 5000];
    let mut wide_le = vec![0u8; 16];
    wide_le[15] = 0x40;
    let mut store = made(|o| xtce_dyn_store_new(m, o));
    let mut scratch = made(|o| xtce_dyn_scratch_new(m, o));
    let mut text = [0u8; 256];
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
        assert_eq!(r.status, 0, "{}", msg(&r, Some(m)));
        let r = xtce_dyn_unpack(
            m,
            packet,
            c_slice::Ref::from(&data[..]),
            &mut scratch,
            Some(&mut node),
        );
        assert_eq!(r.status, 0, "{}", msg(&r, Some(m)));
        assert_eq!(xtce_dyn_commit(&mut store, &scratch).status, 0);
        assert_eq!(get(m, &mut store, id).i, 3);
        assert_eq!(get(m, &mut store, name).bytes.as_slice(), b"probe");
        assert_eq!(get(m, &mut store, blob).bytes.as_slice(), &data[9..5009]);
        // An integer of 128 bits whose value an `int64_t` holds isn't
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
            assert_eq!(r.status, 0, "{}", msg(&r, Some(m)));
        }
        // 2^126 is given as wide, in 16 bytes.
        let d = get(m, &mut store, big);
        assert_eq!(d.kind, XTCE_DYN_KIND_BIG);
        assert_eq!(d.bytes.len(), 16);
        assert_eq!(&d.bytes.as_slice()[..16], &wide_le[..]);
        let (r, out) = through_out(|o| xtce_dyn_pack(m, packet, &mut store, o));
        assert_eq!(r.status, 0, "{}", msg(&r, Some(m)));
        assert_eq!(out.len(), PACKET_BYTES);
        packed.copy_from_slice(out.as_slice());
        assert_eq!(packed[0], 4);
        assert_eq!(&packed[9..5009], &other_blob[..]);
        // Failing allocates nothing either, nor does describing why.
        let bogus = xtce_dyn_slot {
            mission: u64::MAX,
            index: 0,
        };
        let (r, _) =
            through_out(|o| xtce_dyn_store_get(m, &mut store, bogus, o, None));
        assert_eq!(r.status, XTCE_DYN_STATUS_ARGUMENT);
        assert_eq!(r.error, XTCE_DYN_ERROR_FOREIGN);
        let n =
            xtce_dyn_describe(&r, Some(m), c_slice::Mut::from(&mut text[..]));
        assert_eq!(&text[..n], b"a handle of another mission, or not a handle");
        let r = xtce_dyn_store_set(
            m,
            &mut store,
            id,
            &datum(XTCE_DYN_KIND_STR, 0, b"three"),
        );
        assert_eq!(r.status, XTCE_DYN_STATUS_SET);
        assert_eq!(r.error, XTCE_DYN_ERROR_SET_KIND);
        let n =
            xtce_dyn_describe(&r, Some(m), c_slice::Mut::from(&mut text[..]));
        assert_eq!(&text[..n], b"the slot holds int values");
        // A packet cut short in its blob.
        let r = xtce_dyn_unpack(
            m,
            packet,
            c_slice::Ref::from(&data[..20]),
            &mut scratch,
            None,
        );
        assert_eq!(r.status, XTCE_DYN_STATUS_PACKET);
        assert_eq!(r.error, XTCE_DYN_ERROR_PACKET);
        assert_eq!(r.packet, tcsxtce_c::error::XTCE_PK_TRUNCATED);
        let n =
            xtce_dyn_describe(&r, Some(m), c_slice::Mut::from(&mut text[..]));
        assert_eq!(&text[..n], b"packet too short for Blob");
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
    let i128 = parameter_type(dm, c"/Demo/WideI128");
    let mut n = 0;
    assert!(xtce_dyn_value_count(dm, probes, Some(&mut n)));
    assert_eq!(n, 6);
    let mut ps = made(|o| xtce_dyn_value_space_new(dm, probes, o));
    let mut ns = made(|o| xtce_dyn_value_space_new(dm, name, o));
    let mut ms = made(|o| xtce_dyn_value_space_new(lm, mid, o));
    let mut ws = made(|o| xtce_dyn_value_space_new(dm, i128, o));
    let probe_values: Vec<_> =
        (1..=6).map(|i| datum(XTCE_DYN_KIND_INT, i, &[])).collect();
    let name_value = [datum(XTCE_DYN_KIND_STR, 0, b"probe")];
    // -2^100, sign-extended to 16 bytes.
    let mut wide = [0u8; 16];
    wide[12] = 0xf0;
    wide[13..].fill(0xff);
    let mid_value = [datum(XTCE_DYN_KIND_BIG, 0, &wide)];
    // -2^120, the most a 128-bit integer may need, in 16 bytes, as
    // decoding gives it.
    let mut i128_le = [0u8; 16];
    i128_le[15] = 0xff;
    let i128_value = [datum(XTCE_DYN_KIND_BIG, 0, &i128_le)];
    let mut out = [0u8; 32];
    let mut cases = [
        (dm, probes, &mut ps, &probe_values[..]),
        (dm, name, &mut ns, &name_value[..]),
        (lm, mid, &mut ms, &mid_value[..]),
        (dm, i128, &mut ws, &i128_value[..]),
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
            assert_eq!(r.status, 0, "{}", msg(&r, Some(mi)));
            let mut got = [datum(XTCE_DYN_KIND_INT, 0, &[]); 6];
            let r = xtce_dyn_decode(
                mi,
                *t,
                s,
                c_slice::Ref::from(&out[..written]),
                c_slice::Mut::from(&mut got[..values.len()]),
                Some(&mut used),
            );
            assert_eq!(r.status, 0, "{}", msg(&r, Some(mi)));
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
    let mut d = made(|o| {
        xtce_dyn_stream(&m, path(c"/Demo/Downlink"), o, no_room(), None)
    });
    let frame: Vec<u8> = [0x1a, 0xcf, 0xfc, 0x1d, 0x01]
        .into_iter()
        .chain([0x11; 11])
        .collect();
    let before = allocs();
    for _ in 0..20 {
        let r = xtce_dyn_deframer_push(
            &mut d,
            c_slice::Ref::from(&frame[..]),
            count_frame,
            std::ptr::null_mut(),
            no_room(),
            None,
        );
        assert_eq!(r.status, 0);
    }
    let made = allocs() - before;
    assert_eq!(made, 0, "{made} allocations");
    assert!(FRAMES.load(Ordering::Relaxed) > 0);
}

/// Reads tests/mission/commanding.xtce, and looks its meta-command
/// Sat/Sub/Cmd up.
///
/// # Returns
///
/// The mission, and the meta-command.
fn commanding() -> (repr_c::Box<xtce_dyn_mission>, xtce_dyn_node) {
    let path_of = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/mission/commanding.xtce");
    let m = read_resolved(
        &fs::read(path_of).unwrap(),
        &readings("commanding-resolve-open.txt"),
    );
    let mut cmd = xtce_dyn_node {
        mission: 0,
        index: 0,
    };
    let r = xtce_dyn_meta_command(
        &m,
        xtce_dyn_top(&m),
        path(c"/Sat/Sub/Cmd"),
        Some(&mut cmd),
        no_room(),
        None,
    );
    assert_eq!(r.status, 0, "{}", msg(&r, Some(&m)));
    (m, cmd)
}

#[test]
fn verifiers_and_significances_are_given_without_allocating() {
    let (m, cmd) = commanding();
    let mut buf = [0u8; 64];
    let mut value = [0u8; 64];
    let mut seen = 0;
    let before = allocs();
    for i in 0..xtce_dyn_verifier_count(&m, cmd) {
        let mut v = xtce_dyn_verifier_info::default();
        let r = xtce_dyn_verifier(&m, cmd, i, Some(&mut v));
        assert_eq!(r.status, 0);
        for which in XTCE_DYN_TEXT_NAME..=XTCE_DYN_TEXT_PERCENT_PATH {
            let mut len = 0;
            let b = c_slice::Mut::from(&mut buf[..]);
            let r =
                xtce_dyn_verifier_text(&m, cmd, i, which, b, Some(&mut len));
            assert_eq!(r.status, 0);
            seen += len;
        }
        for j in 0..v.arguments {
            let r = xtce_dyn_verifier_argument(
                &m,
                cmd,
                i,
                j,
                c_slice::Mut::from(&mut buf[..]),
                None,
                c_slice::Mut::from(&mut value[..]),
                None,
            );
            assert_eq!(r.status, 0);
        }
        for k in 0..v.conditions {
            let r = xtce_dyn_verifier_condition(&m, cmd, i, k, None);
            assert_eq!(r.status, 0);
            for which in XTCE_DYN_TEXT_LEFT_PARAMETER..=XTCE_DYN_TEXT_RIGHT_PATH
            {
                let b = c_slice::Mut::from(&mut buf[..]);
                let r = xtce_dyn_verifier_condition_text(
                    &m, cmd, i, k, which, b, None,
                );
                assert_eq!(r.status, 0);
            }
        }
        // Failures, and their messages, allocate nothing either.
        let r = xtce_dyn_verifier_condition(&m, cmd, i, v.conditions, None);
        assert_eq!(r.error, XTCE_DYN_ERROR_NO_CONDITION);
        xtce_dyn_describe(&r, Some(&m), c_slice::Mut::from(&mut buf[..]));
    }
    for i in 0..xtce_dyn_significance_count(&m, cmd) {
        let mut s = xtce_dyn_significance_info::default();
        let r = xtce_dyn_significance(&m, cmd, i, Some(&mut s));
        assert_eq!(r.status, 0);
        for which in XTCE_DYN_TEXT_REASON..=XTCE_DYN_TEXT_AT_RISK {
            let b = c_slice::Mut::from(&mut buf[..]);
            let r = xtce_dyn_significance_text(&m, cmd, i, which, b, None);
            assert_eq!(r.status, 0);
        }
        for k in 0..s.conditions {
            let r = xtce_dyn_significance_condition(&m, cmd, i, k, None);
            assert_eq!(r.status, 0);
            let b = c_slice::Mut::from(&mut buf[..]);
            let r = xtce_dyn_significance_condition_text(
                &m,
                cmd,
                i,
                k,
                XTCE_DYN_TEXT_VALUE,
                b,
                None,
            );
            assert_eq!(r.status, 0);
        }
    }
    let mut has = false;
    let r = xtce_dyn_default_significance(&m, cmd, None, Some(&mut has));
    assert_eq!(r.status, 0);
    let made = allocs() - before;
    assert_eq!(made, 0, "{made} allocations");
    assert!(has && seen > 0);
}

#[test]
fn default_significances_are_given_without_allocating() {
    let path_of = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/mission/commanding.xtce");
    let resolve = readings("commanding-resolve-open.txt").into_bytes();
    let resolve = std::ffi::CString::new(resolve).unwrap();
    let m = read_resolved(&fs::read(path_of).unwrap(), &resolve);
    let mut cmd = xtce_dyn_node {
        mission: 0,
        index: 0,
    };
    let r = xtce_dyn_meta_command(
        &m,
        xtce_dyn_top(&m),
        path(c"/Sat/Sub/Cmd"),
        Some(&mut cmd),
        no_room(),
        None,
    );
    assert_eq!(r.status, 0, "{}", msg(&r, Some(&m)));
    let before = allocs();
    // Its own alone, which overrides its base's (incomplete 27), by its
    // place among all of them.
    let n = xtce_dyn_default_significance_count(&m, cmd);
    let mut place = usize::MAX;
    let r = xtce_dyn_default_significance_at(&m, cmd, 0, Some(&mut place));
    assert_eq!(r.status, 0);
    let past = xtce_dyn_default_significance_at(&m, cmd, 1, None);
    let made = allocs() - before;
    assert_eq!(made, 0, "{made} allocations");
    assert_eq!(n, 1);
    assert_eq!(place, 0);
    assert_eq!(past.error, XTCE_DYN_ERROR_NO_SIGNIFICANCE);
}

#[test]
fn block_steps_are_given_without_allocating() {
    let (m, _) = commanding();
    let mut seq = xtce_dyn_block {
        mission: 0,
        index: 0,
    };
    let r = xtce_dyn_block_meta_command(
        &m,
        xtce_dyn_top(&m),
        path(c"/Sat/Sub/Seq"),
        Some(&mut seq),
        no_room(),
        None,
    );
    assert_eq!(r.status, 0, "{}", msg(&r, Some(&m)));
    let mut name = [0u8; 64];
    let mut value = [0u8; 64];
    let mut seen = 0;
    let before = allocs();
    let mut len = 0;
    let r = xtce_dyn_block_path(
        &m,
        seq,
        c_slice::Mut::from(&mut name[..]),
        Some(&mut len),
    );
    assert_eq!(r.status, 0, "{}", msg(&r, Some(&m)));
    assert_eq!(&name[..len], b"/Sat/Sub/Seq");
    let steps = xtce_dyn_block_step_count(&m, seq);
    for i in 0..steps {
        let mut s = xtce_dyn_block_step_info {
            command: xtce_dyn_node {
                mission: 0,
                index: 0,
            },
            arguments: 0,
        };
        let r = xtce_dyn_block_step(&m, seq, i, Some(&mut s));
        assert_eq!(r.status, 0, "{}", msg(&r, Some(&m)));
        for j in 0..s.arguments {
            let mut len = 0;
            let r = xtce_dyn_block_step_argument(
                &m,
                seq,
                i,
                j,
                c_slice::Mut::from(&mut name[..]),
                Some(&mut len),
                c_slice::Mut::from(&mut value[..]),
                None,
            );
            assert_eq!(r.status, 0, "{}", msg(&r, Some(&m)));
            seen += len;
        }
    }
    // A failure, and its message, allocates nothing either.
    let r = xtce_dyn_block_step(&m, seq, steps, None);
    assert_eq!(r.error, XTCE_DYN_ERROR_NO_STEP);
    xtce_dyn_describe(&r, Some(&m), c_slice::Mut::from(&mut name[..]));
    let made = allocs() - before;
    assert_eq!(made, 0, "{made} allocations");
    assert!(steps == 3 && seen > 0);
}

#[test]
fn constraints_interlocks_settings_and_suspensions_allocate_nothing() {
    let (m, cmd) = commanding();
    let mut buf = [0u8; 64];
    let mut value = [0u8; 64];
    let mut seen = 0;
    let mut text = |r: xtce_dyn_result, len: usize| {
        assert_eq!(r.status, 0, "{}", msg(&r, Some(&m)));
        seen += len;
    };
    let before = allocs();
    for i in 0..xtce_dyn_constraint_count(&m, cmd) {
        let mut c = xtce_dyn_constraint_info::default();
        text(xtce_dyn_constraint(&m, cmd, i, Some(&mut c)), 0);
        for which in [XTCE_DYN_TEXT_BY, XTCE_DYN_TEXT_TIME_OUT] {
            let mut len = 0;
            let b = c_slice::Mut::from(&mut buf[..]);
            let r =
                xtce_dyn_constraint_text(&m, cmd, i, which, b, Some(&mut len));
            text(r, len);
        }
        for j in 0..c.arguments {
            let r = xtce_dyn_constraint_argument(
                &m,
                cmd,
                i,
                j,
                c_slice::Mut::from(&mut buf[..]),
                None,
                c_slice::Mut::from(&mut value[..]),
                None,
            );
            text(r, 0);
        }
        for k in 0..c.conditions {
            text(xtce_dyn_constraint_condition(&m, cmd, i, k, None), 0);
            let b = c_slice::Mut::from(&mut buf[..]);
            let r = xtce_dyn_constraint_condition_text(
                &m,
                cmd,
                i,
                k,
                XTCE_DYN_TEXT_LEFT_PARAMETER,
                b,
                None,
            );
            text(r, 0);
        }
    }
    let mut has = false;
    text(xtce_dyn_interlock(&m, cmd, None, Some(&mut has)), 0);
    for which in [XTCE_DYN_TEXT_BY, XTCE_DYN_TEXT_SCOPE] {
        let mut len = 0;
        let b = c_slice::Mut::from(&mut buf[..]);
        text(
            xtce_dyn_interlock_text(&m, cmd, which, b, Some(&mut len)),
            len,
        );
    }
    for i in 0..xtce_dyn_parameter_to_set_count(&m, cmd) {
        let mut s = xtce_dyn_parameter_to_set_info::default();
        text(xtce_dyn_parameter_to_set(&m, cmd, i, Some(&mut s)), 0);
        for which in [
            XTCE_DYN_TEXT_BY,
            XTCE_DYN_TEXT_PARAMETER,
            XTCE_DYN_TEXT_PATH,
            XTCE_DYN_TEXT_VALUE,
        ] {
            let mut len = 0;
            let b = c_slice::Mut::from(&mut buf[..]);
            let r = xtce_dyn_parameter_to_set_text(
                &m,
                cmd,
                i,
                which,
                b,
                Some(&mut len),
            );
            text(r, len);
        }
        for k in 0..s.postfix {
            text(xtce_dyn_parameter_to_set_postfix(&m, cmd, i, k, None), 0);
            for which in XTCE_DYN_TEXT_PARAMETER..=XTCE_DYN_TEXT_ARGUMENT {
                let mut len = 0;
                let b = c_slice::Mut::from(&mut buf[..]);
                let r = xtce_dyn_parameter_to_set_postfix_text(
                    &m,
                    cmd,
                    i,
                    k,
                    which,
                    b,
                    Some(&mut len),
                );
                text(r, len);
            }
        }
    }
    for i in 0..xtce_dyn_alarm_suspension_count(&m, cmd) {
        text(xtce_dyn_alarm_suspension(&m, cmd, i, None), 0);
        let mut len = 0;
        let b = c_slice::Mut::from(&mut buf[..]);
        let r = xtce_dyn_alarm_suspension_text(
            &m,
            cmd,
            i,
            XTCE_DYN_TEXT_TIME,
            b,
            Some(&mut len),
        );
        text(r, len);
    }
    // A failure, and its message, allocates nothing either.
    let r = xtce_dyn_parameter_to_set_postfix(&m, cmd, 0, 0, None);
    assert_eq!(r.error, XTCE_DYN_ERROR_NO_POSTFIX);
    xtce_dyn_describe(&r, Some(&m), c_slice::Mut::from(&mut buf[..]));
    let made = allocs() - before;
    assert_eq!(made, 0, "{made} allocations");
    assert!(has && seen > 0);
}

#[test]
fn units_are_given_without_allocating() {
    let m = demo();
    let t = parameter(&m, c"/Demo/Temperature");
    let mut buf = [0u8; 64];
    let mut u = xtce_dyn_unit_info::default();
    let mut len = 0;
    let before = allocs();
    let n = xtce_dyn_unit_count(&m, t);
    let r = xtce_dyn_unit(&m, t, 0, Some(&mut u));
    let w = xtce_dyn_unit_text(
        &m,
        t,
        0,
        XTCE_DYN_TEXT_UNIT,
        c_slice::Mut::from(&mut buf[..]),
        Some(&mut len),
    );
    // A failure, and its message, allocates nothing either.
    let past = xtce_dyn_unit(&m, t, 1, None);
    xtce_dyn_describe(&past, Some(&m), c_slice::Mut::from(&mut buf[32..]));
    let made = allocs() - before;
    assert_eq!(made, 0, "{made} allocations");
    assert_eq!(r.status, 0, "{}", msg(&r, Some(&m)));
    assert_eq!(w.status, 0, "{}", msg(&w, Some(&m)));
    assert_eq!(n, 1);
    assert_eq!(u.power, 1.0);
    assert_eq!(u.form, XTCE_DYN_UNIT_FORM_CALIBRATED);
    assert!(!u.has_description);
    assert_eq!(&buf[..len], b"degC");
    assert_eq!(past.error, XTCE_DYN_ERROR_NO_UNIT);
}

#[test]
fn metadata_is_given_without_allocating() {
    let m = demo();
    let top = xtce_dyn_top(&m);
    let origin = parameter(&m, c"/Demo/Origin");
    let count = parameter(&m, c"/Demo/ScienceCount");
    let mut ss = xtce_dyn_space {
        mission: 0,
        index: 0,
    };
    let r = xtce_dyn_space_system(
        &m,
        top,
        path(c"/Demo"),
        Some(&mut ss),
        no_room(),
        None,
    );
    assert_eq!(r.status, 0, "{}", msg(&r, Some(&m)));
    let mut alg = xtce_dyn_item::default();
    let r = xtce_dyn_find_item(
        &m,
        top,
        XTCE_DYN_ITEM_ALGORITHM,
        path(c"/Demo/SpeedToKph"),
        Some(&mut alg),
        no_room(),
        None,
    );
    assert_eq!(r.status, 0, "{}", msg(&r, Some(&m)));
    let mut buf = [0u8; 512];
    let mut len = 0;
    let mut info = xtce_dyn_space_system_info::default();
    let mut a = xtce_dyn_algorithm_info::default();
    let mut bits = 0i64;
    let mut width = xtce_dyn_character_width_info::default();
    let before = allocs();
    let i = xtce_dyn_space_system_details(&m, ss, Some(&mut info));
    let t = xtce_dyn_space_system_text(
        &m,
        ss,
        XTCE_DYN_TEXT_ASSET_TYPE,
        c_slice::Mut::from(&mut buf[..32]),
        Some(&mut len),
    );
    let n = xtce_dyn_ancillary_count(&m, alg);
    let d = xtce_dyn_algorithm_details(&m, alg, Some(&mut a));
    let s = xtce_dyn_integer_size(&m, count, Some(&mut bits));
    // The demo's string gives no characterWidth, so it holds all of
    // Unicode; asking a width of an integer is refused, and the message
    // allocates nothing either.
    let w = xtce_dyn_character_width(&m, origin, Some(&mut width));
    let no = xtce_dyn_character_width(&m, count, None);
    let wrote =
        xtce_dyn_describe(&no, Some(&m), c_slice::Mut::from(&mut buf[32..]));
    let made = allocs() - before;
    assert_eq!(made, 0, "{made} allocations");
    for r in [&i, &t, &d, &s, &w] {
        assert_eq!(r.status, 0, "{}", msg(r, Some(&m)));
    }
    assert_eq!(info.system_type, XTCE_DYN_SYSTEM_TYPE_UNKNOWN);
    assert_eq!(&buf[..len], b"unknown");
    assert_eq!(n, 0);
    assert!(!a.has_thread, "a MathAlgorithm has no thread");
    assert_eq!(bits, 64);
    assert_eq!(width.kind, XTCE_DYN_CHARACTER_WIDTH_UNICODE);
    assert_eq!(no.error, XTCE_DYN_ERROR_NOT_STRING);
    let text = String::from_utf8_lossy(&buf[32..32 + wrote]);
    assert!(text.contains("isn't a string type"), "{text}");
}

/// Gives no room for a message, for a call given none.
///
/// # Returns
///
/// An empty buffer.
fn no_room() -> c_slice::Mut<'static, u8> {
    c_slice::Mut::default()
}

/// Looks a container up, giving the whole message of a failure to a
/// buffer of a size.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `p`    - The container's path.
/// * `room` - The buffer's bytes.
///
/// # Returns
///
/// The result, the bytes the message needs, and those written, to the
/// NUL.
fn lookup_why(
    m: &xtce_dyn_mission,
    p: &CStr,
    room: usize,
) -> (xtce_dyn_result, usize, Vec<u8>) {
    let mut n = xtce_dyn_node {
        mission: 0,
        index: 0,
    };
    let mut buf = vec![0xffu8; room];
    let mut len = usize::MAX;
    let r = xtce_dyn_container(
        m,
        xtce_dyn_top(m),
        path(p),
        Some(&mut n),
        c_slice::Mut::from(&mut buf[..]),
        Some(&mut len),
    );
    let end = buf.iter().position(|&b| b == 0).unwrap_or(room);
    buf.truncate(end);
    (r, len, buf)
}

#[test]
fn a_message_is_cut_short_to_fit() {
    let m = read(LARGE.as_bytes());
    let (r, len, _) = lookup_why(&m, c"/Large/Nothing", 0);
    assert_eq!(r.status, XTCE_DYN_STATUS_LOOKUP);
    assert_eq!(r.error, XTCE_DYN_ERROR_NOT_FOUND);
    assert_eq!(msg(&r, Some(&m)), "no such container");
    let mut small = [0xffu8; 8];
    let n = xtce_dyn_describe(&r, None, c_slice::Mut::from(&mut small[..]));
    assert_eq!(n, "no such container".len());
    assert_eq!(&small, b"no such\0");
    // The lookup's own message names the path, and is cut short alike,
    // with the bytes the whole of it needs.
    let (_, whole, text) = lookup_why(&m, c"/Large/Nothing", 256);
    let text = String::from_utf8(text).unwrap();
    assert!(text.contains("/Large/Nothing"), "{text}");
    assert_eq!(whole, text.len());
    assert_eq!(len, whole);
    let (_, cut, part) = lookup_why(&m, c"/Large/Nothing", 8);
    assert_eq!(cut, whole);
    assert_eq!(part, &text.as_bytes()[..7]);
    // Success leaves an empty message.
    let (r, len, text) = lookup_why(&m, c"/Large/Packet", 16);
    assert_eq!((r.status, len, text.len()), (0, 0, 0));
}

#[test]
fn a_document_that_isnt_xtce_says_why() {
    let docs = [xtce_dyn_document {
        name: None,
        text: c_slice::Ref::from(&b"<nothing/>"[..]),
    }];
    let mut m = ManuallyDrop::new(None);
    let mut e = ManuallyDrop::new(None);
    let r = xtce_dyn_mission_read(
        c_slice::Ref::from(&docs[..]),
        (&mut m).into(),
        Some((&mut e).into()),
    );
    assert!(ManuallyDrop::into_inner(m).is_none());
    assert_eq!(r.status, XTCE_DYN_STATUS_READ);
    assert_eq!((r.error, r.n), (XTCE_DYN_ERROR_READ, 0));
    assert_eq!((r.document, r.issues), (0, 1));
    assert!(msg(&r, None).starts_with("document 1 "));
    let e = ManuallyDrop::into_inner(e).expect("a read error");
    assert_eq!(name(&e, 0), "document 1");
    assert!(!text(&e).is_empty());
    xtce_dyn_read_error_free(Some(e));
}

/// A document with an issue in each of two containers: each holds a
/// parameter that doesn't exist. The containers start at lines 3 and 6,
/// column 3.
const TWO_ISSUES: &[u8] = b"<SpaceSystem \
    xmlns=\"http://www.omg.org/spec/XTCE/20250214\" name=\"Sat\">
<TelemetryMetaData><ContainerSet>
  <SequenceContainer name=\"P\"><EntryList>
  <ParameterRefEntry parameterRef=\"Nope\"/></EntryList>
  </SequenceContainer>
  <SequenceContainer name=\"Q\"><EntryList>
  <ParameterRefEntry parameterRef=\"Gone\"/></EntryList>
  </SequenceContainer>
</ContainerSet></TelemetryMetaData></SpaceSystem>
";

/// Gives the name of the file an issue of a read error is in.
///
/// # Arguments
///
/// * `e` - The read error.
/// * `i` - The issue's place.
///
/// # Returns
///
/// The name.
fn name(e: &xtce_dyn_read_error, i: usize) -> String {
    let mut buf = vec![0u8; 256];
    let mut len = 0;
    let r = xtce_dyn_read_error_name(
        e,
        i,
        c_slice::Mut::from(&mut buf[..]),
        Some(&mut len),
    );
    assert_eq!(r.status, XTCE_DYN_STATUS_OK);
    String::from_utf8_lossy(&buf[..len]).into_owned()
}

/// Gives what an issue of a read error says, without where.
///
/// # Arguments
///
/// * `e` - The read error.
/// * `i` - The issue's place.
///
/// # Returns
///
/// The message.
fn message(e: &xtce_dyn_read_error, i: usize) -> String {
    let mut buf = vec![0u8; 1024];
    let mut len = 0;
    let r = xtce_dyn_read_error_message(
        e,
        i,
        c_slice::Mut::from(&mut buf[..]),
        Some(&mut len),
    );
    assert_eq!(r.status, XTCE_DYN_STATUS_OK);
    String::from_utf8_lossy(&buf[..len]).into_owned()
}

/// Gives the whole of what a read error says.
///
/// # Arguments
///
/// * `e` - The read error.
///
/// # Returns
///
/// The text.
fn text(e: &xtce_dyn_read_error) -> String {
    // The first call, into no buffer, gives the text's length; the second
    // writes the text into a buffer of that length and its NUL, as
    // snprintf does.
    let mut len = 0;
    let r = xtce_dyn_read_error_text(
        e,
        c_slice::Mut::from(&mut [][..]),
        Some(&mut len),
    );
    assert_eq!(r.status, XTCE_DYN_STATUS_OK);
    let mut buf = vec![0u8; len + 1];
    let r = xtce_dyn_read_error_text(
        e,
        c_slice::Mut::from(&mut buf[..]),
        Some(&mut len),
    );
    assert_eq!(r.status, XTCE_DYN_STATUS_OK);
    assert_eq!(len + 1, buf.len());
    String::from_utf8_lossy(&buf[..len]).into_owned()
}

#[test]
fn every_issue_of_a_document_says_where_it_is() {
    let docs = [xtce_dyn_document {
        name: Some(c"sat.xtce".into()),
        text: c_slice::Ref::from(TWO_ISSUES),
    }];
    let mut m = ManuallyDrop::new(None);
    let mut e = ManuallyDrop::new(None);
    let r = xtce_dyn_mission_read(
        c_slice::Ref::from(&docs[..]),
        (&mut m).into(),
        Some((&mut e).into()),
    );
    assert!(ManuallyDrop::into_inner(m).is_none());
    assert_eq!(r.error, XTCE_DYN_ERROR_MODEL_INVALID);
    assert_eq!((r.document, r.line, r.column), (0, 3, 3));
    assert_eq!((r.issues, r.reserved), (2, [0; 4]));
    let e = ManuallyDrop::into_inner(e).expect("a read error");
    assert_eq!(xtce_dyn_read_error_issues(&e), 2);
    let issue = |i| {
        let mut out = ManuallyDrop::new(xtce_dyn_issue {
            document: 9,
            line: 9,
            column: 9,
            reserved: [9; 4],
        });
        let r = xtce_dyn_read_error_issue(&e, i, (&mut *out).into());
        (r, ManuallyDrop::into_inner(out))
    };
    let (r, first) = issue(0);
    assert_eq!(r.status, XTCE_DYN_STATUS_OK);
    assert_eq!((first.document, first.line, first.column), (0, 3, 3));
    assert_eq!(first.reserved, [0; 4]);
    let (r, second) = issue(1);
    assert_eq!(r.status, XTCE_DYN_STATUS_OK);
    assert_eq!((second.document, second.line, second.column), (0, 6, 3));
    let (r, _) = issue(2);
    assert_eq!(
        (r.status, r.error),
        (XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NO_ISSUE)
    );
    assert_eq!(name(&e, 1), "sat.xtce");
    assert!(message(&e, 0).contains("'Nope'"), "{}", message(&e, 0));
    assert!(message(&e, 1).contains("'Gone'"), "{}", message(&e, 1));
    let whole = text(&e);
    assert!(
        whole.starts_with("issues in the XTCE documents:"),
        "{whole}"
    );
    assert!(whole.contains("\n  sat.xtce: 3:3: "), "{whole}");
    assert!(whole.contains("\n  sat.xtce: 6:3: "), "{whole}");
    xtce_dyn_read_error_free(Some(e));
}

#[test]
fn an_argument_that_isnt_usable_says_why_in_no_document() {
    let docs = [xtce_dyn_document {
        name: None,
        text: c_slice::Ref::from(TWO_ISSUES),
    }];
    let mut m = ManuallyDrop::new(None);
    let mut e = ManuallyDrop::new(None);
    let r = xtce_dyn_mission_read_resolved(
        c_slice::Ref::from(&docs[..]),
        Some(c"no-such-issue:nothing".into()),
        (&mut m).into(),
        Some((&mut e).into()),
    );
    assert!(ManuallyDrop::into_inner(m).is_none());
    assert_eq!(r.error, XTCE_DYN_ERROR_RESOLVE);
    assert_eq!((r.document, r.line, r.column), (usize::MAX, 0, 0));
    let e = ManuallyDrop::into_inner(e).expect("a read error");
    assert_eq!(xtce_dyn_read_error_issues(&e), 1);
    assert_eq!(name(&e, 0), "");
    assert!(text(&e).contains("no-such-issue"), "{}", text(&e));
    xtce_dyn_read_error_free(Some(e));
}

/// A document whose container `/Sat/P` holds `/Sat/X`, of type `/Sat/T`,
/// an 8-bit raw value calibrated by 1x + 2 + 3x: two terms of exponent 1
/// (contradictory 86).
const TWO_LINEAR_TERMS: &[u8] = b"<SpaceSystem \
    xmlns=\"http://www.omg.org/spec/XTCE/20250214\" name=\"Sat\">\
    <TelemetryMetaData><ParameterTypeSet>\
    <FloatParameterType name=\"T\" sizeInBits=\"64\">\
    <IntegerDataEncoding sizeInBits=\"8\">\
    <DefaultCalibrator><PolynomialCalibrator>\
    <Term coefficient=\"1\" exponent=\"1\"/>\
    <Term coefficient=\"2\" exponent=\"0\"/>\
    <Term coefficient=\"3\" exponent=\"1\"/>\
    </PolynomialCalibrator></DefaultCalibrator>\
    </IntegerDataEncoding></FloatParameterType>\
    </ParameterTypeSet><ParameterSet>\
    <Parameter name=\"X\" parameterTypeRef=\"T\"/></ParameterSet>\
    <ContainerSet><SequenceContainer name=\"P\"><EntryList>\
    <ParameterRefEntry parameterRef=\"X\"/></EntryList>\
    </SequenceContainer></ContainerSet>\
    </TelemetryMetaData></SpaceSystem>";

#[test]
fn polynomial_terms_of_one_exponent_add() {
    // Contradictory 86: each Term is a term of the polynomial, so two of
    // one exponent both count, with no option, and
    // polynomial-terms:yamcs keeps only the last, as Yamcs does. Float
    // values held as integers round the inverse calibrator's raw value
    // (undefined 14). Raw 2 is 2 + 4 * 2 when the coefficients add,
    // 2 + 3 * 2 when the last stands.
    for (matched, want) in
        [(None, 10.0), (Some(c"polynomial-terms:yamcs"), 8.0)]
    {
        let docs = [xtce_dyn_document {
            name: None,
            text: c_slice::Ref::from(TWO_LINEAR_TERMS),
        }];
        let mission = made(|o| {
            xtce_dyn_mission_read_match(
                c_slice::Ref::from(&docs[..]),
                Some(c"calibrated-rounding:half-up".into()),
                matched.map(Into::into),
                0,
                None,
                o,
                None,
            )
        });
        let mi = &*mission;
        let t = parameter_type(mi, c"/Sat/T");
        let mut space = made(|o| xtce_dyn_value_space_new(mi, t, o));
        let mut got = [datum(XTCE_DYN_KIND_INT, 0, &[])];
        let mut used = 0;
        let r = xtce_dyn_decode(
            mi,
            t,
            &mut space,
            c_slice::Ref::from(&[2u8][..]),
            c_slice::Mut::from(&mut got[..]),
            Some(&mut used),
        );
        assert_eq!(r.status, 0, "{}", msg(&r, Some(mi)));
        assert_eq!((got[0].kind, got[0].f), (XTCE_DYN_KIND_FLOAT, want));
    }
}

/// Reads a document that must be refused as unsupported, and gives why.
///
/// # Arguments
///
/// * `doc`     - The document.
/// * `resolve` - The `--resolve-open` value.
///
/// # Returns
///
/// What the refusal says.
fn refused_unsupported(doc: &[u8], resolve: &CStr) -> String {
    let docs = [xtce_dyn_document {
        name: None,
        text: c_slice::Ref::from(doc),
    }];
    let mut m = ManuallyDrop::new(None);
    let mut e = ManuallyDrop::new(None);
    let r = xtce_dyn_mission_read_resolved(
        c_slice::Ref::from(&docs[..]),
        Some(resolve.into()),
        (&mut m).into(),
        Some((&mut e).into()),
    );
    assert!(ManuallyDrop::into_inner(m).is_none());
    assert_eq!(r.error, XTCE_DYN_ERROR_MODEL_UNSUPPORTED);
    let e = ManuallyDrop::into_inner(e).expect("a read error");
    let why = text(&e);
    xtce_dyn_read_error_free(Some(e));
    why
}

/// A document of SpaceSystem `Sat` whose container `P` has an idlePattern
/// and 4 bits no entry occupies (contradictory 21).
const IDLE_PATTERN: &[u8] = b"<SpaceSystem \
    xmlns=\"http://www.omg.org/spec/XTCE/20250214\" name=\"Sat\">\
    <TelemetryMetaData><ParameterTypeSet>\
    <IntegerParameterType name=\"U4\" signed=\"false\">\
    <IntegerDataEncoding sizeInBits=\"4\"/></IntegerParameterType>\
    </ParameterTypeSet><ParameterSet>\
    <Parameter name=\"A\" parameterTypeRef=\"U4\"/></ParameterSet>\
    <ContainerSet><SequenceContainer name=\"P\" idlePattern=\"0xAA\">\
    <EntryList><ParameterRefEntry parameterRef=\"A\"/></EntryList>\
    </SequenceContainer></ContainerSet></TelemetryMetaData></SpaceSystem>";

#[test]
fn idle_pattern_follows_the_reading() {
    // Refused under reject, naming the setting.
    let why =
        refused_unsupported(IDLE_PATTERN, c"all:tcsxtce-0,idle-pattern:reject");
    assert!(why.contains("\"idle-pattern:reject\" rejects it"), "{why}");
    // tcs-xtce 0's whole-container, which ignored the pattern, is gone,
    // and its pin refuses it too (contradictory 21).
    let why = refused_unsupported(IDLE_PATTERN, c"all:tcsxtce-0");
    assert!(why.contains("idle-pattern"), "{why}");
}

/// A document whose FixedFrameStream `/Sat/S` carries container F, with
/// the Element Description's sync pattern 1ACFFC1D and a
/// patternLengthInBits of 8 (contradictory 43).
const LONG_SYNC: &[u8] = b"<SpaceSystem \
    xmlns=\"http://www.omg.org/spec/XTCE/20250214\" name=\"Sat\">\
    <TelemetryMetaData><ParameterTypeSet>\
    <IntegerParameterType name=\"U8\" signed=\"false\">\
    <IntegerDataEncoding sizeInBits=\"8\"/></IntegerParameterType>\
    </ParameterTypeSet><ParameterSet>\
    <Parameter name=\"A\" parameterTypeRef=\"U8\"/></ParameterSet>\
    <ContainerSet><SequenceContainer name=\"F\"><EntryList>\
    <ParameterRefEntry parameterRef=\"A\"/></EntryList>\
    </SequenceContainer></ContainerSet><StreamSet>\
    <FixedFrameStream name=\"S\" frameLengthInBits=\"16\">\
    <ContainerRef containerRef=\"F\"/>\
    <SyncStrategy verifyToLockGoodFrames=\"0\">\
    <SyncPattern pattern=\"1ACFFC1D\" patternLengthInBits=\"8\"/>\
    </SyncStrategy></FixedFrameStream></StreamSet>\
    </TelemetryMetaData></SpaceSystem>";

#[test]
fn a_sync_pattern_longer_than_its_length_is_truncated_from_the_left() {
    // Taken by default, as the schema says (contradictory 43), where it
    // used to be refused.
    read(LONG_SYNC);
}

/// A document whose container `/Sat/P` holds A, an unsigned byte, and K,
/// the CRC-8 (polynomial 07) of A with reflectData="true" (ambiguous 11).
const REFLECTED_CRC: &[u8] = b"<SpaceSystem \
    xmlns=\"http://www.omg.org/spec/XTCE/20250214\" name=\"Sat\">\
    <TelemetryMetaData><ParameterTypeSet>\
    <IntegerParameterType name=\"U8\" signed=\"false\">\
    <IntegerDataEncoding sizeInBits=\"8\"/></IntegerParameterType>\
    </ParameterTypeSet><ParameterSet>\
    <Parameter name=\"A\" parameterTypeRef=\"U8\"/>\
    <Parameter name=\"K\" parameterTypeRef=\"U8\"/></ParameterSet>\
    <ContainerSet><SequenceContainer name=\"P\"><BinaryEncoding>\
    <ErrorDetectCorrect><CRC width=\"8\" parameterRef=\"K\" \
    reflectData=\"true\"><Polynomial>07</Polynomial></CRC>\
    </ErrorDetectCorrect></BinaryEncoding><EntryList>\
    <ParameterRefEntry parameterRef=\"A\"/>\
    <ParameterRefEntry parameterRef=\"K\"/></EntryList>\
    </SequenceContainer></ContainerSet>\
    </TelemetryMetaData></SpaceSystem>";

#[test]
fn a_crc_with_reflect_data_follows_the_reading() {
    let why = refused_unsupported(REFLECTED_CRC, c"data-reflect:reject");
    assert!(why.contains("(ambiguous 11)"), "{why}");
    assert!(why.contains("data-reflect"), "{why}");
    read_resolved(REFLECTED_CRC, c"data-reflect:reflect-bits");
}

/// A document whose container `/Sat/P` holds X, an unsigned byte whose
/// alarm is the CustomAlarm Level (undefined 42).
const CUSTOM_ALARM: &[u8] = b"<SpaceSystem \
    xmlns=\"http://www.omg.org/spec/XTCE/20250214\" name=\"Sat\">\
    <TelemetryMetaData><ParameterTypeSet>\
    <IntegerParameterType name=\"T\" signed=\"false\">\
    <IntegerDataEncoding sizeInBits=\"8\"/><DefaultAlarm><CustomAlarm>\
    <InputAlgorithm name=\"Level\"><InputSet>\
    <InputParameterInstanceRef parameterRef=\"X\" inputName=\"x\"/>\
    </InputSet></InputAlgorithm></CustomAlarm></DefaultAlarm>\
    </IntegerParameterType></ParameterTypeSet><ParameterSet>\
    <Parameter name=\"X\" parameterTypeRef=\"T\"/></ParameterSet>\
    <ContainerSet><SequenceContainer name=\"P\"><EntryList>\
    <ParameterRefEntry parameterRef=\"X\"/></EntryList>\
    </SequenceContainer></ContainerSet>\
    </TelemetryMetaData></SpaceSystem>";

#[test]
fn a_custom_alarm_follows_the_reading() {
    let why = refused_unsupported(CUSTOM_ALARM, c"custom-alarm-level:reject");
    assert!(why.contains("(undefined 42)"), "{why}");
    assert!(why.contains("custom-alarm-level"), "{why}");
    read_resolved(CUSTOM_ALARM, c"custom-alarm-level:hook-level");
}

/// Reads a mission file of tests/mission.
///
/// # Arguments
///
/// * `name` - The file's name.
///
/// # Returns
///
/// Its bytes.
fn mission_file(name: &str) -> Vec<u8> {
    let mission =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/mission");
    fs::read(mission.join(name)).expect("a mission")
}

/// Unpacks a packet of a container with the C interface.
///
/// # Arguments
///
/// * `m`         - The mission.
/// * `container` - The container's path.
/// * `data`      - The packet.
///
/// # Returns
///
/// The result.
fn unpack_as(
    m: &xtce_dyn_mission,
    container: &CStr,
    data: &[u8],
) -> xtce_dyn_result {
    let mut packet = xtce_dyn_node {
        mission: 0,
        index: 0,
    };
    let r = xtce_dyn_container(
        m,
        xtce_dyn_top(m),
        path(container),
        Some(&mut packet),
        no_room(),
        None,
    );
    assert_eq!(r.status, 0, "{}", msg(&r, Some(m)));
    let mut scratch = made(|o| xtce_dyn_scratch_new(m, o));
    xtce_dyn_unpack(m, packet, c_slice::Ref::from(data), &mut scratch, None)
}

#[test]
fn a_crc_with_little_endian_data_follows_the_readings() {
    // Incomplete 23: tests/mission/little-endian-crc.xtce, whose packets
    // rust/tests/little_endian_crc.rs works out.
    let doc = mission_file("little-endian-crc.xtce");
    let why = refused_unsupported(
        &doc,
        c"data-reflect:little-endian,crc-init:direct-register",
    );
    assert!(why.contains("(incomplete 23)"), "{why}");
    assert!(why.contains("data-reflect-word"), "{why}");
    let why = refused_unsupported(
        &doc,
        c"data-reflect:little-endian,data-reflect-word:crc-width,\
          check-span:to-field,crc-init:direct-register",
    );
    assert!(why.contains("data-reflect-direction"), "{why}");
    assert!(why.contains("data-reflect-tail"), "{why}");
    let common = "data-reflect:little-endian,check-span:to-field,\
                  data-reflect-direction:independent,\
                  crc-init:direct-register";
    for (set, odd, bits) in [
        (
            "data-reflect-word:crc-width,data-reflect-tail:pad-front",
            &[0x31, 0x32, 0x33, 0xe7, 0x12][..],
            &[0x31, 0x5f, 0x70][..],
        ),
        (
            "data-reflect-word:crc-width,data-reflect-tail:pad-back",
            &[0x31, 0x32, 0x33, 0xb1, 0xe4],
            &[0x31, 0x55, 0xb0],
        ),
        (
            "data-reflect-word:whole-data,data-reflect-tail:leave",
            &[0x31, 0x32, 0x33, 0x15, 0xec],
            &[0x31, 0x55, 0x40],
        ),
    ] {
        let flags = std::ffi::CString::new(format!("{common},{set}")).unwrap();
        let mission = read_resolved(&doc, &flags);
        let m = &*mission;
        for (c, data) in [
            (c"/Le/Odd", odd),
            (c"/Le/Bits", bits),
            (c"/Le/Dir", &[0x31, 0x32, 0x05, 0xaa]),
        ] {
            let r = unpack_as(m, c, data);
            assert_eq!(r.status, 0, "{set} {c:?}: {}", msg(&r, Some(m)));
            let mut bad = data.to_vec();
            bad[0] ^= 1;
            let r = unpack_as(m, c, &bad);
            assert_eq!(r.packet, tcsxtce_c::error::XTCE_PK_BAD_CHECKSUM);
        }
    }
    // Under the default data-reflect-tail:reject, data whose size varies
    // is refused when a packet leaves bits over.
    let tail = read_resolved(
        &mission_file("little-endian-tail.xtce"),
        c"data-reflect:little-endian,data-reflect-word:crc-width,\
          crc-init:direct-register",
    );
    let m = &*tail;
    let r = unpack_as(m, c"/Tail/Var", &[0x01, 0x41, 0x33, 0xd3]);
    assert_eq!(r.status, 0, "{}", msg(&r, Some(m)));
    let r = unpack_as(m, c"/Tail/Var", &[0x02, 0x41, 0x42, 0, 0]);
    assert_eq!(r.status, XTCE_DYN_STATUS_PACKET);
    assert_eq!(r.packet, tcsxtce_c::error::XTCE_PK_PART_WORD);
    assert_eq!((r.n, r.got_i), (24, 16));
    // A run-time message names settings as C writes them.
    let spell = |s: &str| format!("the resolve argument \"{s}\"");
    assert_eq!(
        msg(&r, Some(m)),
        format!(
            "the CRC in Sum16 takes its data in little-endian order, 16 \
             bits at a time ({}), but the data it covers is 24 bits long, \
             not a whole number of 16-bit words, and {} refuses the bits \
             left over (incomplete 23): see that the sizes in the packet \
             are right, or take the bits left over with {}, {} or {}",
            spell("data-reflect:little-endian"),
            spell("data-reflect-tail:reject"),
            spell("data-reflect-tail:pad-front"),
            spell("data-reflect-tail:pad-back"),
            spell("data-reflect-tail:leave"),
        )
    );
}

/// Takes an alarm level, and does nothing with it.
///
/// # Arguments
///
/// * `_ctx`     - Unused.
/// * `_pattern` - Unused.
/// * `_len`     - Unused.
/// * `_index`   - Unused.
/// * `_rank`    - Unused.
/// * `_level`   - Unused.
extern "C" fn ignore_level(
    _ctx: *mut c_void,
    _pattern: *const std::ffi::c_char,
    _len: usize,
    _index: *const u32,
    _rank: usize,
    _level: std::ffi::c_int,
) {
}

#[test]
fn a_reason_naming_a_setting_is_cut_short_without_allocating() {
    // Checking the alarms of the values the demo mission's SetMode sets
    // is refused, as command-alarm-check:reject refuses it by default,
    // and the refusal names the setting that allows it.
    let m = demo();
    let m = &*m;
    let mut node = xtce_dyn_node {
        mission: 0,
        index: 0,
    };
    let r = xtce_dyn_meta_command(
        m,
        xtce_dyn_top(m),
        path(c"/Demo/SetMode"),
        Some(&mut node),
        no_room(),
        None,
    );
    assert_eq!(r.status, 0, "{}", msg(&r, Some(m)));
    let store = made(|o| xtce_dyn_store_new(m, o));
    let r = xtce_dyn_set_alarms(
        m,
        node,
        &store,
        ignore_level,
        std::ptr::null_mut(),
    );
    assert_eq!(r.error, XTCE_DYN_ERROR_UNSUPPORTED);
    let mut whole = vec![0u8; 2048];
    let mut small = [0xffu8; 16];
    let before = allocs();
    let n = xtce_dyn_describe(&r, Some(m), c_slice::Mut::from(&mut whole[..]));
    let k = xtce_dyn_describe(&r, Some(m), c_slice::Mut::from(&mut small[..]));
    let made = allocs() - before;
    assert_eq!(made, 0, "{made} allocations");
    let text = String::from_utf8(whole[..n].to_vec()).unwrap();
    // In C's terms, not the Rust library's.
    assert!(text.contains("the resolve argument"), "{text}");
    assert!(!text.contains("Resolutions::parse"), "{text}");
    // The whole length is reported; what fits is kept, then a NUL.
    assert_eq!(k, n);
    assert_eq!(&small[..15], &text.as_bytes()[..15]);
    assert_eq!(small[15], 0);
}

#[test]
fn a_changed_constant_says_another_value_through_the_c_bridge() {
    // Undefined 176: the C bridge's result has no room for the text of
    // the value the packet holds, so its message says "another value",
    // and names the parameter, or the member checked, and the value it
    // must have.
    let doc = mission_file("constant-changed.xtce");
    let mission = read_resolved(
        &doc,
        c"string-fixed-padding:keep-padding,boolean-value:boolean,\
          unlisted-enum:runtime-error,absent-initial:absent,\
          constant-no-initial:unchecked,calibrator-inverse:invert,\
          calibrated-rounding:half-up",
    );
    let m = &*mission;
    let r = unpack_as(m, c"/Kc/Int", &[1, 5]);
    assert_eq!(r.status, 0, "{}", msg(&r, Some(m)));
    for (c, data, name, expected) in [
        (c"/Kc/Int", &[1u8, 7][..], "KI", "5"),
        (c"/Kc/Partial", &[1, 1, 3], "KP.Hi", "2"),
    ] {
        let r = unpack_as(m, c, data);
        assert_eq!(r.packet, tcsxtce_c::error::XTCE_PK_CHANGED, "{c:?}");
        let got = msg(&r, Some(m));
        assert!(
            got.starts_with(&format!(
                "the packet holds another value for {name}, but {name} is \
                 held constant"
            )),
            "{got}"
        );
        assert!(
            got.contains(&format!("initialValue, is {expected}:")),
            "{got}"
        );
    }
}

/// A mission whose container P holds parameter Q twice.
const TWICE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214" name="Sat">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="Q" parameterTypeRef="U8"/>
    </ParameterSet>
    <ContainerSet>
      <SequenceContainer name="P">
        <EntryList>
          <ParameterRefEntry parameterRef="Q"/>
          <ParameterRefEntry parameterRef="Q"/>
        </EntryList>
      </SequenceContainer>
    </ContainerSet>
  </TelemetryMetaData>
</SpaceSystem>
"#;

#[test]
fn a_parameter_held_twice_fails_at_commit_through_the_c_bridge() {
    // Contradictory 28: under instance-zero:reject committing a packet
    // that holds two values of Q fails, naming Q (the user, 2026-12-27).
    let mission = read_resolved(TWICE.as_bytes(), c"instance-zero:reject");
    let m = &*mission;
    let mut packet = xtce_dyn_node {
        mission: 0,
        index: 0,
    };
    let r = xtce_dyn_container(
        m,
        xtce_dyn_top(m),
        path(c"/Sat/P"),
        Some(&mut packet),
        no_room(),
        None,
    );
    assert_eq!(r.status, 0, "{}", msg(&r, Some(m)));
    let mut store = made(|o| xtce_dyn_store_new(m, o));
    let mut scratch = made(|o| xtce_dyn_scratch_new(m, o));
    let data = [1u8, 2];
    let r = xtce_dyn_unpack(
        m,
        packet,
        c_slice::Ref::from(&data[..]),
        &mut scratch,
        None,
    );
    assert_eq!(r.status, 0, "{}", msg(&r, Some(m)));
    let r = xtce_dyn_commit(&mut store, &scratch);
    assert_eq!(
        (r.status, r.error),
        (XTCE_DYN_STATUS_SET, XTCE_DYN_ERROR_SET_HELD_TWICE)
    );
    let got = msg(&r, Some(m));
    assert!(
        got.starts_with(
            "/Sat/Q: the packet holds more than one value of the parameter"
        ),
        "{got}"
    );
}

#[test]
fn a_parameter_held_twice_is_kept_without_allocating() {
    // Under instance-zero:last the second value of Q, which a field
    // other than the one holding Q's slot gives, is kept in the slot.
    let mission = read_resolved(TWICE.as_bytes(), c"instance-zero:last");
    let m = &*mission;
    let mut packet = xtce_dyn_node {
        mission: 0,
        index: 0,
    };
    let r = xtce_dyn_container(
        m,
        xtce_dyn_top(m),
        path(c"/Sat/P"),
        Some(&mut packet),
        no_room(),
        None,
    );
    assert_eq!(r.status, 0, "{}", msg(&r, Some(m)));
    let q = parameter(m, c"/Sat/Q");
    let mut store = made(|o| xtce_dyn_store_new(m, o));
    let mut scratch = made(|o| xtce_dyn_scratch_new(m, o));
    let before = allocs();
    for i in 0..10u8 {
        let data = [i, i + 1];
        let r = xtce_dyn_unpack(
            m,
            packet,
            c_slice::Ref::from(&data[..]),
            &mut scratch,
            None,
        );
        assert_eq!(r.status, 0, "{}", msg(&r, Some(m)));
        assert_eq!(xtce_dyn_commit(&mut store, &scratch).status, 0);
        assert_eq!(get(m, &mut store, q).i, i64::from(i) + 1);
    }
    let made = allocs() - before;
    assert_eq!(made, 0, "{made} allocations");
}
