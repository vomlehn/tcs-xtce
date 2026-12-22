//! Tests that a container included once keeps the ErrorDetectCorrect
//! checks and transform algorithms of its base containers, as a packet
//! that extends those bases does: a base's check covers the container
//! from its start, and a base's transform takes the base's own entries.

mod xtce;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::numbered;
use tcsxtce_parse::dynxtce::{Algorithm, Mission, Resolutions};
use xtce::mission;

/// XORs every byte with 0x5A, the decoding transform of the tests.
///
/// # Arguments
///
/// * `b`   - The bytes on the wire.
/// * `out` - Where the bytes it makes go.
///
/// # Returns
///
/// The bytes it took and those it made.
fn unflip(b: &[u8], out: &mut [u8]) -> Option<(usize, usize)> {
    for (o, &x) in out.iter_mut().zip(b) {
        *o = x ^ 0x5A;
    }
    Some((b.len(), b.len()))
}

/// XORs every byte with 0x5A, the encoding transform of the tests.
///
/// # Arguments
///
/// * `b`   - The bytes before the transform.
/// * `out` - Where the bytes on the wire go.
///
/// # Returns
///
/// The bytes it made.
fn flip(b: &[u8], out: &mut [u8]) -> Option<usize> {
    for (o, &x) in out.iter_mut().zip(b) {
        *o = x ^ 0x5A;
    }
    Some(b.len())
}

/// The mission of the tests: 8-bit parameters N, A and S, base container
/// B with entry A and the encoding given, C extending B with entry S,
/// and two packets: P, holding N and then C included once, and D, which
/// extends C directly after N's container.
///
/// # Arguments
///
/// * `encoding` - B's BinaryEncoding.
///
/// # Returns
///
/// The mission, with the transform functions set.
fn based(encoding: &str) -> Mission {
    let text = mission(
        &format!(
            r#"<ParameterTypeSet>
              <IntegerParameterType name="U8" signed="false">
                <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
            </ParameterTypeSet>
            <ParameterSet><Parameter name="N" parameterTypeRef="U8"/>
              <Parameter name="A" parameterTypeRef="U8"/>
              <Parameter name="S" parameterTypeRef="U8"/></ParameterSet>
            <ContainerSet>
              <SequenceContainer name="B" abstract="true">{encoding}
                <EntryList><ParameterRefEntry parameterRef="A"/></EntryList>
              </SequenceContainer>
              <SequenceContainer name="C" abstract="true"><EntryList>
                <ParameterRefEntry parameterRef="S"/></EntryList>
                <BaseContainer containerRef="B"/></SequenceContainer>
              <SequenceContainer name="P"><EntryList>
                <ParameterRefEntry parameterRef="N"/>
                <ContainerRefEntry containerRef="C"/></EntryList>
              </SequenceContainer>
              <SequenceContainer name="D"><EntryList>
                <ParameterRefEntry parameterRef="S"/></EntryList>
                <BaseContainer containerRef="B"/></SequenceContainer>
            </ContainerSet>"#
        ),
        "",
    );
    // C and D both derive from B with no criteria: derived-match:first,
    // as these tests decode C and D directly, never B.
    let r = Resolutions::parse(["derived-match:first,checksum-sum:octets"])
        .unwrap();
    let mut m =
        Mission::read_from_with(numbered([text.as_bytes()]), &r).unwrap();
    assert_eq!(m.unsupported(), Vec::<String>::new());
    for (name, f) in [
        ("Unflip", Algorithm::binary_from(unflip)),
        ("Flip", Algorithm::binary_to(flip)),
    ] {
        if m.algorithms().iter().any(|(n, _, _)| *n == name) {
            m.set_algorithm(name, f).unwrap();
        }
    }
    m
}

/// Decodes a packet and encodes what it decoded again.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `path` - The packet's container.
/// * `data` - The packet.
///
/// # Returns
///
/// A and S as decoded, and the packet encoded again.
///
/// # Errors
///
/// What decoding or encoding says, as text.
fn round_trip(
    m: &Mission,
    path: &str,
    data: &[u8],
) -> Result<(String, Vec<u8>), String> {
    let node = m.container(m.top(), path).unwrap();
    let mut scratch = m.scratch();
    let got = m
        .unpack(node, data, &mut scratch)
        .map_err(|e| e.to_string())?;
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let shown = ["/Sat/A", "/Sat/S"]
        .iter()
        .map(|p| format!("{:?}", store.get(m.parameter(m.top(), p).unwrap())))
        .collect::<Vec<_>>()
        .join(" ");
    let mut out = Buffer::with_capacity(64);
    let bytes = m
        .pack(got, &store, &mut out)
        .map(|b| b.to_vec())
        .map_err(|e| e.to_string())?;
    Ok((shown, bytes))
}

/// B's encoding: the sum8 of what it covers, in S.
const SUMMED: &str = r#"<BinaryEncoding><ErrorDetectCorrect>
  <Checksum name="sum8" parameterRef="S"/></ErrorDetectCorrect>
  </BinaryEncoding>"#;

/// B's encoding: its byte XORed with 0x5A on the wire.
const FLIPPED: &str = r#"<BinaryEncoding><SizeInBits><FixedValue>8
  </FixedValue></SizeInBits>
  <FromBinaryTransformAlgorithm name="Unflip"/>
  <ToBinaryTransformAlgorithm name="Flip"/></BinaryEncoding>"#;

#[test]
fn a_base_containers_check_covers_a_packet_extending_it() {
    // The reference: D extends B, whose check covers D from its start.
    let m = based(SUMMED);
    assert!(round_trip(&m, "/Sat/D", &[1, 1]).is_ok());
    let e = round_trip(&m, "/Sat/D", &[1, 2]).unwrap_err();
    assert!(e.contains("check"), "{e}");
}

#[test]
fn a_base_containers_check_covers_a_container_included_once() {
    // C included in P: B's check covers C from its start, A alone.
    let m = based(SUMMED);
    let (_, bytes) = round_trip(&m, "/Sat/P", &[9, 1, 1]).unwrap();
    assert_eq!(bytes, [9, 1, 1]);
    let e = round_trip(&m, "/Sat/P", &[9, 1, 2]).unwrap_err();
    assert!(e.contains("check"), "{e}");
}

#[test]
fn a_base_containers_transform_takes_a_packet_extending_its_entries() {
    // The reference: D extends B, whose transform takes A alone.
    let m = based(FLIPPED);
    let (shown, bytes) = round_trip(&m, "/Sat/D", &[0x5B, 7]).unwrap();
    assert_eq!(shown, "Some(Int(1)) Some(Int(7))");
    assert_eq!(bytes, [0x5B, 7]);
}

#[test]
fn a_base_containers_transform_takes_its_entries_when_included_once() {
    // C included in P: B's transform takes A, and S is as on the wire.
    let m = based(FLIPPED);
    let (shown, bytes) = round_trip(&m, "/Sat/P", &[9, 0x5B, 7]).unwrap();
    assert_eq!(shown, round_trip(&m, "/Sat/D", &[0x5B, 7]).unwrap().0);
    assert_eq!(bytes, [9, 0x5B, 7]);
}
