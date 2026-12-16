//! Checks that encoding and decoding lone values of the demo mission's
//! parameter types allocates nothing once each type's storage is made:
//! a script's variables can then hold XTCE values with every allocation
//! made when the script is parsed.

use std::alloc::{GlobalAlloc, Layout, System};
use std::fs::File;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use tcsxtce_parse::dynxtce::numbered;

use tcsxtce_parse::dynxtce::{Datum, Mission};

mod demo;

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

#[test]
fn values_encode_and_decode_without_allocating() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/mission/demo.xtce");
    let m = Mission::read_from_with(
        numbered([File::open(path).unwrap()]),
        &demo::resolutions(),
    )
    .unwrap();
    let probes = m.parameter_type(m.top(), "/Demo/ProbesType").unwrap();
    let mode = m.parameter_type(m.top(), "/Demo/ModeType").unwrap();
    let name = m.parameter_type(m.top(), "/Demo/Name8Type").unwrap();
    let value = Datum::Enum(mode.labels()[0].1 as i128);
    let mut ps = m.value_space(&probes);
    let mut ms = m.value_space(&mode);
    let mut ns = m.value_space(&name);
    let vals: Vec<Datum> = (1..=6).map(Datum::Int).collect();
    let mut out = [0u8; 16];
    let before = ALLOCS.load(Ordering::Relaxed);
    for _ in 0..100 {
        // What decoding gives borrows the storage until it is dropped.
        let n = m.encode(&probes, &vals, &mut ps, &mut out).unwrap();
        let mut got = [Datum::Int(0); 6];
        m.decode(&probes, &out[..n], &mut ps, &mut got).unwrap();
        let n = m.encode(&mode, &[value], &mut ms, &mut out).unwrap();
        let mut one = [Datum::Int(0)];
        m.decode(&mode, &out[..n], &mut ms, &mut one).unwrap();
        let n = m
            .encode(&name, &[Datum::Str("probe")], &mut ns, &mut out)
            .unwrap();
        let mut one = [Datum::Int(0)];
        m.decode(&name, &out[..n], &mut ns, &mut one).unwrap();
    }
    assert_eq!(ALLOCS.load(Ordering::Relaxed) - before, 0);
}
