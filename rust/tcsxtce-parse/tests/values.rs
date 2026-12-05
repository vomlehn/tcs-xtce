//! Looks the demo mission's parameter types up by their own paths, and
//! encodes and decodes lone values of them, outside any container.

use std::fs::File;
use std::path::PathBuf;

use tcsxtce_parse::dynxtce::{Datum, Mission, RunError, SetError};

/// Reads the demo mission.
///
/// # Returns
///
/// The mission.
fn demo() -> Mission {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/mission/demo.xtce");
    Mission::read_from([File::open(path).unwrap()]).unwrap()
}

#[test]
fn parameter_types_are_found_by_their_own_paths() {
    let m = demo();
    let demo = m.space_system(m.top(), "/Demo").unwrap();
    let mode = m.parameter_type(m.top(), "/Demo/ModeType").unwrap();
    assert_eq!(mode.kind(), "enum");
    // Relative to a base, as a parameter is.
    let again = m.parameter_type(demo, "ModeType").unwrap();
    assert_eq!(again.id(), mode.id());
    // The same handle as a slot of the type has.
    let slot = m.parameter(m.top(), "/Demo/Mode").unwrap();
    assert_eq!(m.slot_type(slot).id(), mode.id());
    let e = m.parameter_type(demo, "NoSuchType").unwrap_err();
    assert!(e.tried.contains(&"/Demo/NoSuchType".to_string()), "{e}");
    // A parameter isn't a type.
    assert!(m.parameter_type(demo, "Mode").is_err());
    // A handle of it goes to numbers and back.
    let (mission, index) = Mission::type_raw(mode.id());
    assert_eq!(m.type_from_raw(mission, index), Some(mode.id()));
}

#[test]
fn a_value_is_its_scalars_in_order() {
    let m = demo();
    let u3 = m.parameter_type(m.top(), "/Demo/U3").unwrap();
    assert_eq!(m.value_count(&u3), Some(1));
    let paths: Vec<String> = m
        .value_types(&u3)
        .unwrap()
        .into_iter()
        .map(|(p, _)| p)
        .collect();
    assert_eq!(paths, [""]);
    let probes = m.parameter_type(m.top(), "/Demo/ProbesType").unwrap();
    let scalars = m.value_types(&probes).unwrap();
    let paths: Vec<&str> = scalars.iter().map(|(p, _)| p.as_str()).collect();
    assert_eq!(
        paths,
        [
            "[0].Id",
            "[0].Gains[0]",
            "[0].Gains[1]",
            "[1].Id",
            "[1].Gains[0]",
            "[1].Gains[1]",
        ]
    );
    assert!(scalars.iter().all(|(_, t)| t.kind() == "int"));
    assert_eq!(m.value_count(&probes), Some(6));
    let u4 = m.parameter_type(m.top(), "/Demo/U4").unwrap();
    assert_eq!(scalars[0].1.id(), u4.id());
    // Each scalar's type is a type of the mission, as any other.
    assert_eq!(m.type_of(scalars[0].1.id()).kind(), "int");
}

#[test]
fn values_encode_and_decode_bit_after_bit() {
    let m = demo();
    let u3 = m.parameter_type(m.top(), "/Demo/U3").unwrap();
    assert_eq!(m.max_encoded_bytes(&u3), Some(1));
    let mut space = m.value_space(&u3);
    let mut out = [0xffu8; 4];
    // Three bits, padded with zero bits at the end.
    assert_eq!(m.encode(&u3, &[Datum::Int(5)], &mut space, &mut out), Ok(1));
    assert_eq!(out[0], 0b1010_0000);
    let mut got = [Datum::Int(0)];
    assert_eq!(m.decode(&u3, &out[..1], &mut space, &mut got), Ok(1));
    assert_eq!(got[0], Datum::Int(5));
    assert_eq!(
        m.encode(&u3, &[Datum::Int(8)], &mut space, &mut out),
        Err(SetError::OutOfRange)
    );

    // Two probes of a 4-bit Id and two 4-bit gains: three bytes, with no
    // padding between members.
    let probes = m.parameter_type(m.top(), "/Demo/ProbesType").unwrap();
    assert_eq!(m.max_encoded_bytes(&probes), Some(3));
    let mut space = m.value_space(&probes);
    let vals: Vec<Datum> = (1..=6).map(Datum::Int).collect();
    assert_eq!(m.encode(&probes, &vals, &mut space, &mut out), Ok(3));
    assert_eq!(out[..3], [0x12, 0x34, 0x56]);
    {
        let mut got = [Datum::Int(0); 6];
        assert_eq!(m.decode(&probes, &out[..3], &mut space, &mut got), Ok(3));
        assert_eq!(got.to_vec(), vals);
    }
    assert_eq!(
        m.encode(&probes, &vals[..5], &mut space, &mut out),
        Err(SetError::Count { want: 6 })
    );
    assert_eq!(
        m.encode(&probes, &vals, &mut space, &mut out[..2]),
        Err(SetError::Short { need: 3 })
    );
    // Too few bytes to decode.
    let mut got = [Datum::Int(0); 6];
    assert!(matches!(
        m.decode(&probes, &out[..2], &mut space, &mut got),
        Err(RunError::Packet(_))
    ));
}

#[test]
fn enumerations_and_strings_are_checked_and_kept() {
    let m = demo();
    let mode = m.parameter_type(m.top(), "/Demo/ModeType").unwrap();
    let (label, value) = mode.labels()[0];
    let mut space = m.value_space(&mode);
    let mut out = [0u8; 8];
    let n = m
        .encode(&mode, &[Datum::Enum(value as i128)], &mut space, &mut out)
        .unwrap();
    let mut got = [Datum::Int(0)];
    m.decode(&mode, &out[..n], &mut space, &mut got).unwrap();
    assert_eq!(got[0], Datum::Enum(value as i128), "{label}");
    assert_eq!(mode.label(value as i128), Some(label));
    // A label may stand for a range of values.
    assert_eq!(mode.label(20), Some("Error"));
    assert_eq!(mode.label(5), None);
    // Decoding one at a time gives each enumeration's label.
    let mut labels = Vec::new();
    m.decode_each(&mode, &[20], &mut space, &mut |_, _, l| {
        labels.push(l.map(str::to_string))
    })
    .unwrap();
    assert_eq!(labels, [Some("Error".to_string())]);
    assert_eq!(
        m.encode(&mode, &[Datum::Enum(99)], &mut space, &mut out),
        Err(SetError::OutOfRange)
    );
    assert_eq!(
        m.encode(&mode, &[Datum::Str("Safe")], &mut space, &mut out),
        Err(SetError::Kind { want: "enum" })
    );

    let name = m.parameter_type(m.top(), "/Demo/Name8Type").unwrap();
    assert_eq!(m.max_encoded_bytes(&name), Some(8));
    let mut space = m.value_space(&name);
    let mut out = [0u8; 8];
    assert_eq!(
        m.encode(&name, &[Datum::Str("probe")], &mut space, &mut out),
        Ok(8)
    );
    let mut got = [Datum::Int(0)];
    m.decode(&name, &out, &mut space, &mut got).unwrap();
    let Datum::Str(s) = got[0] else {
        panic!("not a string: {:?}", got[0]);
    };
    assert!(s.starts_with("probe"), "{s:?}");
}

#[test]
fn storage_belongs_to_its_type_and_mission() {
    let m = demo();
    let u3 = m.parameter_type(m.top(), "/Demo/U3").unwrap();
    let u4 = m.parameter_type(m.top(), "/Demo/U4").unwrap();
    let mut space = m.value_space(&u4);
    let mut out = [0u8; 1];
    assert_eq!(
        m.encode(&u3, &[Datum::Int(1)], &mut space, &mut out),
        Err(SetError::Foreign)
    );
    let other = demo();
    let mut space = m.value_space(&u3);
    assert_eq!(
        other.encode(&u3, &[Datum::Int(1)], &mut space, &mut out),
        Err(SetError::Foreign)
    );
}

#[test]
fn a_value_sized_by_another_is_refused_alone() {
    // BatchValuesType's count is the Size parameter's, which a value
    // decoded or encoded alone doesn't have.
    let m = demo();
    let values = m.parameter_type(m.top(), "/Demo/BatchValuesType").unwrap();
    let mut space = m.value_space(&values);
    let e = m
        .decode_each(&values, &[1, 2], &mut space, &mut |_, _, _| {})
        .unwrap_err();
    let RunError::Unsupported(w) = e else {
        panic!("{e:?}")
    };
    assert_eq!(
        m.describe(&e),
        "not supported yet: /Demo/BatchValuesType: a size or count of it \
         is another value's, which a value decoded or encoded alone \
         doesn't have"
    );
    assert!(m.reason(w).starts_with("/Demo/BatchValuesType: "));
    // Within an aggregate that holds its size, it is decoded alone.
    let batch = m.parameter_type(m.top(), "/Demo/BatchType").unwrap();
    let mut space = m.value_space(&batch);
    let mut got = Vec::new();
    m.decode_each(&batch, &[0x20, 0x10, 0x20], &mut space, &mut |_, d, _| {
        if let Datum::Int(i) = d {
            got.push(i)
        }
    })
    .unwrap();
    assert_eq!(got, [2, 1, 2]);
}
