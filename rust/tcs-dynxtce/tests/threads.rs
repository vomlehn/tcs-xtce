//! Checks that a mission, and what is made from it, may be sent to and
//! shared between threads, and that one mission packs and unpacks from
//! several threads at once, each with a store and scratch of its own or
//! sharing one store.

use std::fs::File;
use std::path::PathBuf;
use std::sync::Arc;

use tcs_dynxtce::{Datum, Mission, NodeId};
use tcs_xtce::buffer::Buffer;

mod common;

/// Checks, when it compiles, that a type may be sent to another thread
/// and shared between threads.
fn send_sync<T: Send + Sync>() {}

#[test]
fn the_public_types_are_send_and_sync() {
    send_sync::<Mission>();
    send_sync::<tcs_dynxtce::Store>();
    send_sync::<tcs_dynxtce::Scratch>();
    send_sync::<tcs_dynxtce::Monitor>();
    send_sync::<tcs_dynxtce::Deframer<'static>>();
    send_sync::<tcs_dynxtce::Algorithm>();
    send_sync::<tcs_dynxtce::Datum>();
    send_sync::<tcs_dynxtce::Type>();
    send_sync::<tcs_dynxtce::NodeId>();
    send_sync::<tcs_dynxtce::SlotId>();
    send_sync::<tcs_dynxtce::Slots>();
    send_sync::<tcs_dynxtce::SpaceSystemId>();
    send_sync::<tcs_dynxtce::TypeId>();
    send_sync::<tcs_dynxtce::Error>();
    send_sync::<tcs_dynxtce::LookupError>();
    send_sync::<tcs_dynxtce::RunError>();
    send_sync::<tcs_dynxtce::interp::Plan>();
    send_sync::<tcs_dynxtce::interp::Workspace>();
    send_sync::<tcs_dynxtce::interp::Decoded<'static>>();
    send_sync::<tcs_xtce_model::model::Mission>();
    send_sync::<tcs_xtce_model::model::VType>();
    send_sync::<tcs_xtce_model::dump::Shared<tcs_xtce_model::model::Node>>();
    send_sync::<tcs_xtce_model::cell::Frozen>();
}

/// Reads the demo mission, with the functions its algorithms need.
///
/// # Returns
///
/// The mission.
fn demo() -> Mission {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/mission/demo.xtce");
    let mut m = Mission::read_from([File::open(path).unwrap()]).unwrap();
    common::set_algorithms(&mut m);
    m
}

/// Reads hexadecimal.
///
/// # Arguments
///
/// * `h` - The digits.
///
/// # Returns
///
/// The bytes.
fn bytes(h: &str) -> Vec<u8> {
    (0..h.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap())
        .collect()
}

/// A housekeeping packet, which packs to the same bytes again.
const HK: &str = "0864c02a001201a04e2805dc040302013fc00000fffe8050fc";
/// A packet with a length field and a CRC, which packing computes.
const CHECKED: &str = "0990c02a000a0712345a00a7a57b5586b8";

/// How many threads use the mission at once.
const THREADS: usize = 8;
/// How many times each thread unpacks and packs each packet.
const ROUNDS: usize = 200;

/// Unpacks a packet, commits it, checks a value and packs it again,
/// checking the bytes.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `root` - The container the packet is unpacked as.
/// * `hex`  - The packet.
/// * `path` - The container it must be.
fn round_trip(m: &Mission, root: NodeId, hex: &str, path: &str) {
    let top = m.top();
    let seq = m.parameter(top, "/Demo/SeqCount").unwrap();
    let data = bytes(hex);
    let mut scratch = m.scratch();
    let mut store = m.store();
    let mut out = Buffer::with_capacity(256);
    for _ in 0..ROUNDS {
        let node = m.unpack(root, &data, &mut scratch).unwrap();
        assert_eq!(m.path_of_node(node), path);
        store.commit(&scratch).unwrap();
        assert_eq!(store.get(seq), Some(Datum::Int(42)));
        let packed = m.pack(node, &store, &mut out).unwrap();
        assert_eq!(packed, &data[..]);
    }
}

#[test]
fn one_mission_packs_and_unpacks_on_many_threads_at_once() {
    let m = Arc::new(demo());
    let root = m.container(m.top(), "/Demo/CCSDSPacket").unwrap();
    std::thread::scope(|s| {
        for i in 0..THREADS {
            let m = Arc::clone(&m);
            s.spawn(move || {
                if i % 2 == 0 {
                    round_trip(&m, root, HK, "/Demo/Housekeeping");
                } else {
                    round_trip(&m, root, CHECKED, "/Demo/Checked");
                }
            });
        }
    });
}

#[test]
fn threads_pack_from_one_shared_store() {
    let m = demo();
    let root = m.container(m.top(), "/Demo/CCSDSPacket").unwrap();
    let data = bytes(HK);
    let mut scratch = m.scratch();
    let node = m.unpack(root, &data, &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let store = &store;
    let m = &m;
    let data = &data;
    std::thread::scope(|s| {
        for _ in 0..THREADS {
            s.spawn(move || {
                let mut out = Buffer::with_capacity(256);
                for _ in 0..ROUNDS {
                    let packed = m.pack(node, store, &mut out).unwrap();
                    assert_eq!(packed, &data[..]);
                }
            });
        }
    });
}

#[test]
fn a_mission_dropped_on_another_thread_frees_its_model() {
    let m = demo();
    let store = m.store();
    std::thread::spawn(move || drop(m)).join().unwrap();
    // The store keeps the frozen model alive until it is dropped too.
    drop(store);
}
