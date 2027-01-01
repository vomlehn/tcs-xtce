//! Tests of a binary SizeInBits of -1, which XTCE gives no meaning
//! (undefined 52): refused as invalid, as a number of bits can't be
//! negative (the user's decision Q-dp-2, 2026-12-31), and read as Yamcs
//! reads it with `--match-implementation negative-size:yamcs`.

mod xtce;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::numbered;
use tcsxtce_parse::dynxtce::{Algorithm, Datum, Error, Mission, Resolutions};
use tcsxtce_parse::setting::Spelling;
use xtce::mission;

/// Builds a mission of a packet P of an 8-bit A and binary data B of
/// size -1, in the order given.
///
/// # Arguments
///
/// * `transform` - XML to put in B's encoding after its size, such as a
///                 transform algorithm.
/// * `entries`   - P's entries, naming A and B.
///
/// # Returns
///
/// The XTCE document.
fn rest_mission(transform: &str, entries: &[&str]) -> String {
    let entries: String = entries
        .iter()
        .map(|n| format!(r#"<ParameterRefEntry parameterRef="{n}"/>"#))
        .collect();
    mission(
        &format!(
            r#"<ParameterTypeSet>
              <IntegerParameterType name="U8" signed="false">
                <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
              <BinaryParameterType name="Rest"><BinaryDataEncoding>
                <SizeInBits><FixedValue>-1</FixedValue></SizeInBits>
                {transform}</BinaryDataEncoding></BinaryParameterType>
            </ParameterTypeSet>
            <ParameterSet><Parameter name="A" parameterTypeRef="U8"/>
              <Parameter name="B" parameterTypeRef="Rest"/></ParameterSet>
            <ContainerSet><SequenceContainer name="P"><EntryList>
              {entries}</EntryList></SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

/// Gives the readings of `--match-implementation negative-size:yamcs`.
///
/// # Returns
///
/// The readings.
fn as_yamcs() -> Resolutions {
    let mut r = Resolutions::default();
    r.match_implementations(["negative-size:yamcs"]).unwrap();
    r
}

/// Reads a mission with `--match-implementation negative-size:yamcs`.
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Returns
///
/// The mission.
fn yamcs(text: &str) -> Mission {
    let resolve = as_yamcs();
    let m =
        Mission::read_from_with(numbered([text.as_bytes()]), &resolve).unwrap();
    assert_eq!(m.unsupported(), Vec::<String>::new());
    m
}

/// Decodes a packet of P and encodes it again.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `data` - The packet.
///
/// # Returns
///
/// A's value, B's value, and the packet encoded again.
fn round_trip(m: &Mission, data: &[u8]) -> (i128, Vec<u8>, Vec<u8>) {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    let got = m.unpack(p, data, &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let slot = |n: &str| m.parameter(m.top(), n).unwrap();
    let Some(Datum::Int(a)) = store.get(slot("/Sat/A")) else {
        panic!("A: {:?}", store.get(slot("/Sat/A")))
    };
    let Some(Datum::Binary(b)) = store.get(slot("/Sat/B")) else {
        panic!("B: {:?}", store.get(slot("/Sat/B")))
    };
    let b = b.to_vec();
    let mut out = Buffer::with_capacity(64);
    let packed = m.pack(got, &store, &mut out).unwrap().to_vec();
    (a, b, packed)
}

#[test]
fn a_size_of_minus_one_is_invalid() {
    let text = rest_mission("", &["A", "B"]);
    let resolve = Resolutions::parse(std::iter::empty::<&str>()).unwrap();
    let e = Mission::read_from_with(numbered([text.as_bytes()]), &resolve)
        .unwrap_err();
    assert!(matches!(e, Error::Invalid(_)), "{e}");
    let e = e.render(Spelling::CommandLine);
    for says in [
        "binary size -1 is negative",
        "undefined 52",
        "--match-implementation negative-size:yamcs",
    ] {
        assert!(e.contains(says), "{says}: {e}");
    }
    // It is no longer an open point.
    assert!(Resolutions::parse(["negative-size:reject"]).is_err());
    assert!(Resolutions::parse(["negative-size:rest-of-packet"]).is_err());
}

#[test]
fn any_other_negative_size_is_invalid_even_as_yamcs() {
    let text = rest_mission("", &["A", "B"])
        .replace("<FixedValue>-1</FixedValue>", "<FixedValue>-8</FixedValue>");
    let resolve = as_yamcs();
    let e = Mission::read_from_with(numbered([text.as_bytes()]), &resolve)
        .unwrap_err();
    assert!(matches!(e, Error::Invalid(_)), "{e}");
    assert!(e.to_string().contains("binary size -8 is negative"), "{e}");
}

#[test]
fn yamcs_reads_binary_data_of_size_minus_one_as_the_rest_of_the_packet() {
    let m = yamcs(&rest_mission("", &["A", "B"]));
    assert_eq!(
        round_trip(&m, &[7, 1, 2, 3]),
        (7, vec![1, 2, 3], vec![7, 1, 2, 3])
    );
    assert_eq!(round_trip(&m, &[7]), (7, vec![], vec![7]));
}

#[test]
fn yamcs_refuses_an_entry_after_the_rest_of_the_packet() {
    let text = rest_mission("", &["B", "A"]);
    let got = Mission::read_from_with(numbered([text.as_bytes()]), &as_yamcs())
        .unwrap_err()
        .render(Spelling::CommandLine);
    assert!(got.contains("make it the packet's last entry"), "{got}");
}

#[test]
fn yamcs_lets_a_decoding_algorithm_say_how_much_of_the_rest_it_takes() {
    // The algorithm takes a length byte and that many bytes after it;
    // A follows.
    let algorithms = r#"<FromBinaryTransformAlgorithm name="Counted"/>
        <ToBinaryTransformAlgorithm name="Count"/>"#;
    let mut m = yamcs(&rest_mission(algorithms, &["B", "A"]));
    m.set_algorithm(
        "Counted",
        Algorithm::binary_from(|b, out| {
            let n = usize::from(*b.first()?);
            let data = b.get(1..1 + n)?;
            out.get_mut(..n)?.copy_from_slice(data);
            Some((1 + n, n))
        }),
    )
    .unwrap();
    m.set_algorithm(
        "Count",
        Algorithm::binary_to(|b, out| {
            *out.first_mut()? = u8::try_from(b.len()).ok()?;
            out.get_mut(1..1 + b.len())?.copy_from_slice(b);
            Some(1 + b.len())
        }),
    )
    .unwrap();
    let data = [2, 0xaa, 0xbb, 9];
    assert_eq!(round_trip(&m, &data), (9, vec![0xaa, 0xbb], data.to_vec()));
}

#[test]
fn yamcs_still_refuses_an_embedded_command() {
    // Yamcs:EmbeddedTc sizes it by its own packet length field.
    let text = rest_mission("", &["A", "B"]).replace(
        r#"<BinaryParameterType name="Rest">"#,
        r#"<BinaryParameterType name="Rest"><AncillaryDataSet>
        <AncillaryData name="Yamcs:EmbeddedTc"/></AncillaryDataSet>"#,
    );
    let resolve = as_yamcs();
    let e = Mission::read_from_with(numbered([text.as_bytes()]), &resolve)
        .unwrap_err()
        .render(Spelling::CommandLine);
    assert!(e.contains("Yamcs:EmbeddedTc"), "{e}");
}

#[test]
fn yamcs_refuses_the_rest_of_the_packet_in_a_repeated_container() {
    // The first copy would take every later one.
    let text = rest_mission("", &["A", "B"]).replace(
        "</SequenceContainer></ContainerSet>",
        r#"</SequenceContainer><SequenceContainer name="R"><EntryList>
        <ContainerRefEntry containerRef="P"><RepeatEntry><Count>
        <FixedValue>2</FixedValue></Count></RepeatEntry>
        </ContainerRefEntry></EntryList></SequenceContainer>
        </ContainerSet>"#,
    );
    let resolve = as_yamcs();
    let e = Mission::read_from_with(numbered([text.as_bytes()]), &resolve)
        .unwrap_err()
        .render(Spelling::CommandLine);
    assert!(e.contains("a repeated container can't hold"), "{e}");
}
