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
