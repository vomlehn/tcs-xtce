//! The example in the crate's README, which must compile and run.

use std::fs::File;
use tcsxtce_parse::dynxtce::{Datum, Mission, Resolutions};

/// Runs the README's example.
#[test]
fn readme_example() -> Result<(), Box<dyn std::error::Error>> {
    // The demo mission reaches points XTCE leaves open, which tcs-xtce
    // rejects by default; it is read as tcs-xtce 0 read them by default,
    // its checksum fields not of whole bytes as their raw bits, and its
    // inverted stream as inverted in its levels, which tcs-xtce 0 did too.
    let old = Resolutions::parse([
        "all:tcsxtce-0",
        "check-field:raw-bits",
        "invert-target:levels",
    ])?;
    // Each document goes with the name messages give it, here its file's.
    let m = Mission::read_from_with(
        [(
            "demo.xtce",
            File::open(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../tests/mission/demo.xtce"
            ))?,
        )],
        &old,
    )?;
    let root = m.container(m.top(), "/Demo/CCSDSPacket")?;
    let (mut scratch, mut store) = (m.scratch(), m.store());
    // The demo mission's housekeeping packet, SeqCount 42.
    let packet = [
        0x08, 0x64, 0xc0, 0x2a, 0x00, 0x12, 0x01, 0xa0, 0x4e, 0x28, 0x05, 0xdc,
        0x04, 0x03, 0x02, 0x01, 0x3f, 0xc0, 0x00, 0x00, 0xff, 0xfe, 0x80, 0x50,
        0xfc,
    ];
    m.unpack(root, &packet, &mut scratch)?;
    store.commit(&scratch)?;
    let seq = m.parameter(m.top(), "/Demo/SeqCount")?;
    assert_eq!(store.get(seq), Some(Datum::Int(42)));
    // The README's section on threads.
    use std::sync::Arc;

    let m = Arc::new(m);
    std::thread::scope(|s| {
        for _ in 0..4 {
            let m = Arc::clone(&m);
            s.spawn(move || {
                let (mut scratch, mut store) = (m.scratch(), m.store());
                m.unpack(root, &packet, &mut scratch).unwrap();
                store.commit(&scratch).unwrap();
            });
        }
    });
    Ok(())
}
