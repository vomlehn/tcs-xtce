//! Runs the demo mission's streams through the codec, as
//! `examples/stream_tool.rs` runs the generated code's, and checks that
//! they find the frames `tests/mission/streams.expected` gives.

use std::fs::File;
use std::path::PathBuf;
use std::sync::Arc;
use tcsxtce_parse::dynxtce::numbered;

use tcsxtce_parse::dynxtce::{Algorithm, Mission};

mod common;
mod demo;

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

/// Writes bytes in hexadecimal.
///
/// # Arguments
///
/// * `b` - The bytes.
///
/// # Returns
///
/// The digits.
fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// The demo's streams, by the names `streams.txt` gives them.
const NAMES: [&str; 10] = [
    "downlink",
    "uplink",
    "deep",
    "beacon",
    "relay",
    "scrambled",
    "clear",
    "nested",
    "veiled",
    "unveiled",
];

/// Gives the qualified name of one of the demo's streams.
///
/// # Arguments
///
/// * `name` - Its name in `streams.txt`.
///
/// # Returns
///
/// Its qualified name.
fn stream_path(name: &str) -> String {
    let mut key = name.to_string();
    key[..1].make_ascii_uppercase();
    format!("/Demo/{key}")
}

/// Reads the demo mission, with its stream algorithms set.
///
/// # Returns
///
/// The mission.
fn mission() -> Mission {
    let mut m = Mission::read_from_with(
        numbered([File::open(mission_file("demo.xtce")).unwrap()]),
        &demo::resolutions(),
    )
    .unwrap();
    // Not set yet: the streams that need them can't be made.
    let e = m.stream("/Demo/Scrambled").unwrap_err();
    assert!(e.to_string().contains("Descramble"), "{e}");
    // Turn has Constants, so it must be given them.
    let e = m
        .set_algorithm("Turn", Algorithm::bit_invert(|b| b ^ 1))
        .unwrap_err();
    assert!(e.to_string().contains("Algorithm::bit_invert_in"), "{e}");
    common::set_algorithms(&mut m);
    m
}

/// Pushes the bytes of `streams.txt` through streams and checks that
/// they find the frames `streams.expected` gives.
///
/// # Arguments
///
/// * `push` - Pushes bytes through the stream of a place in [`NAMES`],
///            giving each frame to the function it is given.
fn check_frames(mut push: impl FnMut(usize, &[u8], &mut dyn FnMut(&[u8]))) {
    let text = std::fs::read_to_string(mission_file("streams.txt")).unwrap();
    let mut got = String::new();
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("");
        let mut words = line.split_whitespace();
        let (Some(name), Some(h)) = (words.next(), words.next()) else {
            continue;
        };
        let data: Vec<u8> = (0..h.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap())
            .collect();
        let i = NAMES.iter().position(|n| *n == name).unwrap();
        let mut frames = Vec::new();
        push(i, &data, &mut |f| frames.push(hex(f)));
        if frames.is_empty() {
            got += &format!("{name}: -\n");
        } else {
            got += &format!("{name}: {}\n", frames.join(" "));
        }
    }
    let want =
        std::fs::read_to_string(mission_file("streams.expected")).unwrap();
    assert_eq!(got, want);
}

#[test]
fn streams_find_the_frames_the_generated_code_finds() {
    let m = mission();
    let mut streams: Vec<_> = NAMES
        .iter()
        .map(|n| m.stream(&stream_path(n)).unwrap())
        .collect();
    check_frames(|i, data, f| streams[i].push(data, f));
    let dl = m.stream_container("/Demo/Downlink").unwrap().unwrap();
    assert_eq!(m.path_of_node(dl), "/Demo/DlFrame");
    assert_eq!(m.stream_container("/Demo/Scrambled").unwrap(), None);
}

#[test]
fn owned_streams_outlive_the_missions_they_were_made_from() {
    let m = Arc::new(mission());
    let mut streams: Vec<_> = NAMES
        .iter()
        .map(|n| m.owned_stream(&stream_path(n)).unwrap())
        .collect();
    assert!(m.owned_stream("/Demo/NoSuchStream").is_err());
    drop(m);
    check_frames(|i, data, f| streams[i].push(data, f));
}

/// Gives the bytes of each line of `streams.txt` for one stream.
///
/// # Arguments
///
/// * `name` - The stream's name in `streams.txt`.
///
/// # Returns
///
/// Each line's bytes, in order.
fn lines_of(name: &str) -> Vec<Vec<u8>> {
    let text = std::fs::read_to_string(mission_file("streams.txt")).unwrap();
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("");
        let mut words = line.split_whitespace();
        if words.next() != Some(name) {
            continue;
        }
        let h = words.next().unwrap();
        out.push(
            (0..h.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap())
                .collect(),
        );
    }
    out
}

#[test]
fn a_streams_sync_status_follows_its_state_machine() {
    use tcsxtce_parse::packet::SyncState::{Check, Lock, Search};
    let m = Arc::new(mission());
    let mut dl = m.stream("/Demo/Downlink").unwrap();
    let start = dl.sync_status(0).unwrap();
    assert_eq!((start.state, start.entered), (Search, [0; 4]));
    // As streams.txt's comments say: locked by B's sync, Check where F's
    // is missing, locked again by G's.
    let want = [Lock, Lock, Lock, Lock, Check, Lock, Lock];
    let lines = lines_of("downlink");
    assert_eq!(lines.len(), want.len());
    for (data, w) in lines.iter().zip(want) {
        dl.push(data, |_| {});
        assert_eq!(dl.sync_status(0).unwrap().state, w);
    }
    let end = dl.sync_status(0).unwrap();
    assert_eq!(end.entered, [0, 1, 2, 1]);
    assert!(!end.inverted);
    assert_eq!(dl.sync_status(1), None);
    // An owned stream gives the same.
    let mut owned = m.owned_stream("/Demo/Downlink").unwrap();
    for data in &lines {
        owned.push(data, |_| {});
    }
    assert_eq!(owned.sync_status(0), Some(end));
    // Nested is a VariableFrameStream, fed by Clear's frames, which
    // AutoInvert finds inverted, fed by the CustomStream Scrambled.
    let mut nested = m.stream("/Demo/Nested").unwrap();
    for data in lines_of("nested") {
        nested.push(&data, |_| {});
    }
    assert_eq!(nested.sync_status(0), None);
    let clear = nested.sync_status(1).unwrap();
    assert_eq!(clear.state, Lock);
    assert_eq!(nested.sync_status(2), None);
    assert_eq!(nested.sync_status(3), None);
}
