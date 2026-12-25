//! Tests of a transform algorithm the document gives only one way: a
//! FromBinaryTransformAlgorithm with no ToBinaryTransformAlgorithm, which
//! can decode a value and not encode it, or the reverse. The run-time
//! codec fails with OneWay, whose message says the transform algorithm
//! is given only the other way and names the value, rather than
//! NotInvertible's, which is about calibrators.

mod xtce;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::numbered;
use tcsxtce_parse::dynxtce::{
    Algorithm, Datum, Mission, Resolutions, RunError,
};
use xtce::{mission, TCSXTCE_0};

/// Builds telemetry whose container P holds B, two bytes of binary data
/// with the one transform algorithm `algorithm`.
///
/// # Arguments
///
/// * `algorithm` - The element of B's transform algorithm, such as
///                 "FromBinaryTransformAlgorithm"; it is named F.
///
/// # Returns
///
/// The XTCE document.
fn doc(algorithm: &str) -> String {
    mission(
        &format!(
            r#"<ParameterTypeSet><BinaryParameterType name="X">
            <BinaryDataEncoding><SizeInBits><FixedValue>16</FixedValue>
            </SizeInBits><{algorithm} name="F"/></BinaryDataEncoding>
            </BinaryParameterType></ParameterTypeSet>
            <ParameterSet><Parameter name="B" parameterTypeRef="X"/>
            </ParameterSet><ContainerSet><SequenceContainer name="P">
            <EntryList><ParameterRefEntry parameterRef="B"/></EntryList>
            </SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

/// Reads the mission into the run-time codec under tcs-xtce 0's readings,
/// with F set to copy the bytes it is given.
///
/// # Arguments
///
/// * `algorithm` - B's transform algorithm, as [`doc`] takes it.
///
/// # Returns
///
/// The mission.
fn runtime(algorithm: &str) -> Mission {
    let r = Resolutions::parse([TCSXTCE_0]).unwrap();
    let mut m =
        Mission::read_from_with(numbered([doc(algorithm).as_bytes()]), &r)
            .unwrap();
    let f = if algorithm.starts_with("From") {
        Algorithm::binary_from(|d, o| {
            o[..d.len()].copy_from_slice(d);
            Some((d.len(), d.len()))
        })
    } else {
        Algorithm::binary_to(|d, o| {
            o[..d.len()].copy_from_slice(d);
            Some(d.len())
        })
    };
    m.set_algorithm("F", f).unwrap();
    m
}

/// Checks that an error is OneWay, and that its message names B and the
/// transform algorithms, and says nothing about calibrators.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `e` - The error.
///
/// # Panics
///
/// If it isn't, or doesn't.
fn one_way(m: &Mission, e: &RunError) {
    let RunError::Packet(c) = e else {
        panic!("not a packet error: {e}");
    };
    assert_eq!(c.error.kind(), "OneWay");
    let got = m.describe(e);
    assert!(got.starts_with("B can't be packed"), "{got}");
    assert!(
        got.contains("a transform algorithm only the other way"),
        "{got}"
    );
    assert!(got.contains("ToBinaryTransformAlgorithm encodes"), "{got}");
    assert!(
        got.contains("FromBinaryTransformAlgorithm decodes"),
        "{got}"
    );
    assert!(!got.contains("calibrator"), "{got}");
    assert!(!got.contains("field"), "{got}");
}

#[test]
fn a_value_with_only_a_decoding_transform_is_refused_in_packing() {
    let m = runtime("FromBinaryTransformAlgorithm");
    let p = m.container(m.top(), "/Sat/P").unwrap();
    // It decodes.
    let mut scratch = m.scratch();
    assert_eq!(m.unpack(p, &[1, 2], &mut scratch).unwrap(), p);
    // It doesn't encode.
    let mut store = m.store();
    store
        .set(
            m.parameter(m.top(), "/Sat/B").unwrap(),
            Datum::Binary(&[1, 2]),
        )
        .unwrap();
    let mut out = Buffer::with_capacity(8);
    let e = m.pack(p, &store, &mut out).unwrap_err();
    one_way(&m, &e);
}

#[test]
fn a_value_with_only_an_encoding_transform_is_refused_in_unpacking() {
    let m = runtime("ToBinaryTransformAlgorithm");
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    let e = m.unpack(p, &[1, 2], &mut scratch).unwrap_err();
    one_way(&m, &e);
}
