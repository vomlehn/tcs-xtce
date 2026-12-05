//! Tests of the codecs generated from `tests/mission/demo-assigned.xtce`
//! with `--resolve-open included-assignment:fixed`: every copy of an
//! included container that an argument assignment fixes is written by the
//! codec, and has no field.

#[path = "mission/demo_assigned.rs"]
mod demo_assigned;

use demo_assigned::*;
use tcsxtce::packet::{Packet, PacketError};

#[test]
fn a_conditional_copy_writes_what_it_is_fixed_at() {
    let both = SetLimits {
        both: true,
        lo: 1,
        hi: 2,
        lo2: Some(3),
        hi2: Some(4),
    };
    let bytes = both.to_bytes().unwrap();
    assert_eq!(bytes, [1, 7, 0, 1, 0, 2, 7, 0, 3, 0, 4]);
    assert_eq!(SetLimits::decode(&bytes).unwrap(), both);
    let one = SetLimits {
        both: false,
        lo2: None,
        hi2: None,
        ..both
    };
    assert_eq!(one.to_bytes().unwrap(), [0, 7, 0, 1, 0, 2]);
    // Decoding checks each copy's.
    let mut bad = bytes.clone();
    bad[6] = 8;
    assert!(matches!(
        SetLimits::decode(&bad),
        Err(PacketError::Mismatch {
            container: "/Asg/Limits",
            criterion: "LimitKind = 7",
        })
    ));
}

#[test]
fn a_repeated_copy_writes_what_it_is_fixed_at() {
    // No LimitKind is set: the copies have none.
    let many = SetMany {
        limits_container: vec![
            LimitsContainer { lo: 1, hi: 2 },
            LimitsContainer { lo: 3, hi: 4 },
        ],
    };
    let bytes = many.to_bytes().unwrap();
    assert_eq!(bytes, [2, 7, 0, 1, 0, 2, 7, 0, 3, 0, 4]);
    assert_eq!(SetMany::decode(&bytes).unwrap(), many);
    let mut bad = bytes.clone();
    bad[6] = 8;
    assert!(matches!(
        SetMany::decode(&bad),
        Err(PacketError::Mismatch {
            container: "/Asg/Limits",
            criterion: "LimitKind = 7",
        })
    ));
}

#[test]
fn a_fixed_count_gives_a_fixed_size() {
    // Len, fixed at 3, gives each copy's Values count and Blob bytes.
    let samples = SetSamples {
        samples_container: vec![
            SamplesContainer {
                values: vec![1, 2, 3],
                blob: b"abc".to_vec(),
            },
            SamplesContainer {
                values: vec![4, 5, 6],
                blob: b"def".to_vec(),
            },
        ],
    };
    let bytes = samples.to_bytes().unwrap();
    assert_eq!(
        bytes,
        [2, 3, 1, 2, 3, b'a', b'b', b'c', 3, 4, 5, 6, b'd', b'e', b'f']
    );
    assert_eq!(SetSamples::decode(&bytes).unwrap(), samples);
    let mut bad = bytes.clone();
    bad[1] = 2;
    assert!(matches!(
        SetSamples::decode(&bad),
        Err(PacketError::Mismatch {
            container: "/Asg/Samples",
            criterion: "Len = 3",
        })
    ));
    // A copy of another size can't be encoded.
    let short = SetSamples {
        samples_container: vec![SamplesContainer {
            values: vec![1, 2],
            blob: b"abc".to_vec(),
        }],
    };
    assert!(short.to_bytes().is_err());
}
