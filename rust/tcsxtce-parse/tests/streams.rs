//! Runs the demo mission's streams through the codec, as
//! `examples/stream_tool.rs` runs the generated code's, and checks that
//! they find the frames `tests/mission/streams.expected` gives.

use std::fs::File;
use std::path::PathBuf;
use std::sync::Arc;
use tcsxtce_parse::dynxtce::numbered;

use tcsxtce_parse::dynxtce::{Algorithm, Mission, StreamFault};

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
        .set_algorithm("Turn", Algorithm::bit_invert(|b| Some(b ^ 1)))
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
    check_frames(|i, data, f| streams[i].push(data, f).unwrap());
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
    check_frames(|i, data, f| streams[i].push(data, f).unwrap());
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
    use tcsxtce_parse::packet::SyncState::{Check, Lock, Search, Verify};
    let m = Arc::new(mission());
    let mut dl = m.stream("/Demo/Downlink").unwrap();
    let start = dl.sync_status(0).unwrap();
    assert_eq!((start.state, start.entered), (Search, [0; 4]));
    // As streams.txt's comments say: in Verify after B's sync, locked by
    // C's, Check where F's is missing, locked again by G's.
    let want = [Verify, Lock, Lock, Lock, Check, Lock, Lock];
    let lines = lines_of("downlink");
    assert_eq!(lines.len(), want.len());
    for (data, w) in lines.iter().zip(want) {
        dl.push(data, |_| {}).unwrap();
        assert_eq!(dl.sync_status(0).unwrap().state, w);
    }
    let end = dl.sync_status(0).unwrap();
    assert_eq!(end.entered, [0, 1, 2, 1]);
    assert!(!end.inverted);
    assert_eq!(dl.sync_status(1), None);
    // An owned stream gives the same.
    let mut owned = m.owned_stream("/Demo/Downlink").unwrap();
    for data in &lines {
        owned.push(data, |_| {}).unwrap();
    }
    assert_eq!(owned.sync_status(0), Some(end));
    // Nested is a VariableFrameStream, fed by Clear's frames, which
    // AutoInvert finds inverted, fed by the CustomStream Scrambled.
    let mut nested = m.stream("/Demo/Nested").unwrap();
    for data in lines_of("nested") {
        nested.push(&data, |_| {}).unwrap();
    }
    assert_eq!(nested.sync_status(0), None);
    let clear = nested.sync_status(1).unwrap();
    assert_eq!(clear.state, Lock);
    assert_eq!(nested.sync_status(2), None);
    assert_eq!(nested.sync_status(3), None);
}

/// Pushes every line of `streams.txt` for a stream through it, with an
/// InvertAlgorithm or DecodingAlgorithm in place of the demo's, until it
/// fails.
///
/// # Arguments
///
/// * `path`  - The qualified name of the stream pushed to.
/// * `lines` - Its name in `streams.txt`.
/// * `name`  - The algorithm's name, such as `Invert` or `Descramble`.
/// * `f`     - What it answers.
///
/// # Returns
///
/// The error, and its message.
fn hook_failure(
    path: &str,
    lines: &str,
    name: &str,
    f: Algorithm,
) -> (tcsxtce_parse::dynxtce::StreamError, String) {
    let mut m = mission();
    m.set_algorithm(name, f).unwrap();
    let m = Arc::new(m);
    let mut s = m.owned_stream(path).unwrap();
    for data in lines_of(lines) {
        if let Err(e) = s.push(&data, |_| {}) {
            let text =
                s.describe(&e, tcsxtce_parse::setting::Spelling::Library);
            return (e, text);
        }
    }
    panic!("{path} never asked {name}");
}

/// An InvertAlgorithm that can't answer, or answers neither 0 nor 1,
/// stops its stream with an error that names the stream and the
/// algorithm, rather than the stream going on with the bit's complement
/// or the answer as given; in a stream fed by one, the error says how
/// deep it is.
#[test]
fn an_invert_algorithm_that_fails_stops_the_stream() {
    use tcsxtce_parse::packet::SyncError;
    let (e, text) = hook_failure(
        "/Demo/Clear",
        "clear",
        "Invert",
        Algorithm::bit_invert(|_| None),
    );
    assert_eq!(e.depth, 0);
    assert!(
        matches!(e.why, StreamFault::Sync(SyncError::Failed { .. })),
        "{e:?}"
    );
    assert!(text.contains("stream /Demo/Clear"), "{text}");
    assert!(text.contains("InvertAlgorithm Invert"), "{text}");
    let (e, text) = hook_failure(
        "/Demo/Clear",
        "clear",
        "Invert",
        Algorithm::bit_invert(|_| Some(2)),
    );
    assert!(
        matches!(
            e.why,
            StreamFault::Sync(SyncError::NotABit { answer: 2, .. })
        ),
        "{e:?}"
    );
    assert!(text.contains("answered 2"), "{text}");
    let (e, text) = hook_failure(
        "/Demo/Nested",
        "clear",
        "Invert",
        Algorithm::bit_invert(|_| None),
    );
    assert_eq!(e.depth, 1);
    assert!(text.contains("stream /Demo/Clear"), "{text}");
    let (e, text) = hook_failure(
        "/Demo/Unveiled",
        "unveiled",
        "Turn",
        Algorithm::bit_invert_in(|_, _| Some(3)),
    );
    assert!(
        matches!(
            e.why,
            StreamFault::Sync(SyncError::NotABit { answer: 3, .. })
        ),
        "{e:?}"
    );
    assert!(text.contains("InvertAlgorithm Turn"), "{text}");
}

/// A DecodingAlgorithm that can't decode the bytes it is given stops its
/// CustomStream with an error that names the stream and the algorithm,
/// rather than the stream going on without them; in a stream fed by one,
/// the error says how deep it is.
#[test]
fn a_decoding_algorithm_that_fails_stops_the_stream() {
    let (e, text) = hook_failure(
        "/Demo/Scrambled",
        "scrambled",
        "Descramble",
        Algorithm::stream_decode(|_, _| false),
    );
    assert_eq!((e.depth, e.why), (0, StreamFault::Decode));
    assert_eq!(e.why.kind(), "DecodeFailed");
    assert!(text.contains("stream /Demo/Scrambled"), "{text}");
    assert!(text.contains("Descramble"), "{text}");
    let (e, text) = hook_failure(
        "/Demo/Nested",
        "nested",
        "Descramble",
        Algorithm::stream_decode(|_, _| false),
    );
    assert_eq!((e.depth, e.why), (2, StreamFault::Decode));
    assert!(text.contains("stream /Demo/Scrambled"), "{text}");
    // One given Constants.
    let (e, text) = hook_failure(
        "/Demo/Veiled",
        "veiled",
        "Unveil",
        Algorithm::stream_decode_in(|_, _, _| false),
    );
    assert_eq!((e.depth, e.why), (0, StreamFault::Decode));
    assert!(text.contains("stream /Demo/Veiled"), "{text}");
    assert!(text.contains("Unveil"), "{text}");
}

/// A push that fails, through a function's answer or through something
/// the front end says failed, leaves the stream as it was before the
/// call, so that the same bytes pushed again give what a new stream
/// gives.
#[test]
fn push_or_restore_leaves_a_failed_stream_as_it_was() {
    let data = lines_of("unveiled").concat();
    let mut m = mission();
    m.set_algorithm(
        "Turn",
        Algorithm::bit_invert_in(|_, b| {
            if FAIL.load(std::sync::atomic::Ordering::Relaxed) {
                None
            } else {
                Some(b ^ 1)
            }
        }),
    )
    .unwrap();
    let m = Arc::new(m);
    let mut want = Vec::new();
    let mut fresh = m.owned_stream("/Demo/Unveiled").unwrap();
    fresh.push(&data, |f| want.push(f.to_vec())).unwrap();
    assert!(!want.is_empty());
    let mut s = m.owned_stream("/Demo/Unveiled").unwrap();
    let before = format!("{:?}", s.sync_status(0));
    FAIL.store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(s.push_or_restore(&data, |_| {}, || false).is_err());
    FAIL.store(false, std::sync::atomic::Ordering::Relaxed);
    assert_eq!(format!("{:?}", s.sync_status(0)), before);
    assert_eq!(s.push_or_restore(&data, |_| {}, || true), Ok(true));
    assert_eq!(format!("{:?}", s.sync_status(0)), before);
    let mut got = Vec::new();
    s.push_or_restore(&data, |f| got.push(f.to_vec()), || false)
        .unwrap();
    assert_eq!(got, want);
}

/// Whether the test's Turn fails.
static FAIL: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
