//! Tests of a negative binary SizeInBits, which XTCE gives no meaning
//! (undefined 52): refused as invalid, as a number of bits can't be
//! negative (the user's decision Q-dp-2, 2026-12-31), and read as Yamcs
//! 5.14.2 reads it with `--match-implementation negative-size:yamcs`
//! (Q-dp-7, 2027-01-01): encoding writes all the value's bytes
//! (`DataEncodingEncoder.encodeRawBinary`), decoding reads the size
//! divided by 8, rounded toward zero, bytes, none for -1 to -7 and a
//! failure for less (`DataEncodingDecoder.extractRawBinary`), or what a
//! decoding algorithm takes (`DataEncodingDecoder.extractRaw`), and
//! entries may follow it.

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

/// Builds [`rest_mission`] with B's size `size` rather than -1.
///
/// # Arguments
///
/// * `size`    - B's SizeInBits.
/// * `entries` - P's entries, naming A and B.
///
/// # Returns
///
/// The XTCE document.
fn sized_mission(size: i64, entries: &[&str]) -> String {
    rest_mission("", entries).replace(
        "<FixedValue>-1</FixedValue>",
        &format!("<FixedValue>{size}</FixedValue>"),
    )
}

/// Encodes a packet of P with A and B set.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `a` - A's value.
/// * `b` - B's value.
///
/// # Returns
///
/// The packet.
fn packed(m: &Mission, a: i128, b: &[u8]) -> Vec<u8> {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let slot = |n: &str| m.parameter(m.top(), n).unwrap();
    let mut store = m.store();
    store.set(slot("/Sat/A"), Datum::Int(a)).unwrap();
    store.set(slot("/Sat/B"), Datum::Binary(b)).unwrap();
    let mut out = Buffer::with_capacity(64);
    m.pack(p, &store, &mut out).unwrap().to_vec()
}

#[test]
fn a_size_below_32_bits_is_invalid_even_as_yamcs() {
    // Yamcs's XtceStaxReader casts the size to a 32-bit int, which this
    // one doesn't fit: no reading copies what that makes of it.
    let text = sized_mission(-4_294_967_297, &["A", "B"]);
    let e = Mission::read_from_with(numbered([text.as_bytes()]), &as_yamcs())
        .unwrap_err();
    assert!(matches!(e, Error::Invalid(_)), "{e}");
    let e = e.to_string();
    assert!(e.contains("binary size -4294967297 is negative"), "{e}");
    assert!(!e.contains("negative-size:yamcs"), "{e}");
}

#[test]
fn yamcs_decodes_no_bytes_for_a_size_of_minus_one_to_minus_seven() {
    // extractRawBinary: -1 / 8 to -7 / 8 are 0 bytes in Java; encoding
    // writes all of the value (encodeRawBinary).
    for size in [-1, -7] {
        let m = yamcs(&sized_mission(size, &["A", "B"]));
        assert_eq!(round_trip(&m, &[7]), (7, vec![], vec![7]), "{size}");
        assert_eq!(packed(&m, 7, &[1, 2, 3]), [7, 1, 2, 3], "{size}");
        // What follows A is no part of B: the packet is too long.
        let p = m.container(m.top(), "/Sat/P").unwrap();
        let mut scratch = m.scratch();
        assert!(m.unpack(p, &[7, 1, 2, 3], &mut scratch).is_err());
    }
}

#[test]
fn yamcs_fails_to_decode_a_size_of_minus_eight_or_less() {
    // extractRawBinary: -8 / 8 is -1 bytes, an array Java can't make;
    // encoding still writes all of the value.
    for size in [-8, -64] {
        let m = yamcs(&sized_mission(size, &["A", "B"]));
        let p = m.container(m.top(), "/Sat/P").unwrap();
        let mut scratch = m.scratch();
        let e = m.unpack(p, &[7], &mut scratch).unwrap_err();
        assert!(e.to_string().contains("size"), "{size}: {e}");
        assert_eq!(packed(&m, 7, &[1, 2]), [7, 1, 2], "{size}");
    }
}

#[test]
fn yamcs_lets_entries_follow_data_of_a_negative_size() {
    // No bytes decoded for B, then A; B's bytes, then A, encoded.
    let m = yamcs(&sized_mission(-1, &["B", "A"]));
    assert_eq!(round_trip(&m, &[9]), (9, vec![], vec![9]));
    assert_eq!(packed(&m, 9, &[1, 2]), [1, 2, 9]);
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

/// Builds a mission of telemetry: an 8-bit integer type U8, a binary
/// type Neg of size `size`, further types, and a packet P of an 8-bit A
/// then Q, with further containers.
///
/// # Arguments
///
/// * `size`  - The binary type's SizeInBits.
/// * `types` - Further parameter types.
/// * `q`     - The type of Q, the value after A.
/// * `more`  - Further containers.
///
/// # Returns
///
/// The XTCE document.
fn held_mission(size: i64, types: &str, q: &str, more: &str) -> String {
    mission(
        &format!(
            r#"<ParameterTypeSet>
              <IntegerParameterType name="U8" signed="false">
                <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
              <BinaryParameterType name="Neg"><BinaryDataEncoding>
                <SizeInBits><FixedValue>{size}</FixedValue></SizeInBits>
                </BinaryDataEncoding></BinaryParameterType>
              {types}
            </ParameterTypeSet>
            <ParameterSet><Parameter name="A" parameterTypeRef="U8"/>
              <Parameter name="Q" parameterTypeRef="{q}"/></ParameterSet>
            <ContainerSet><SequenceContainer name="P"><EntryList>
              <ParameterRefEntry parameterRef="A"/>
              <ParameterRefEntry parameterRef="Q"/></EntryList>
              </SequenceContainer>{more}</ContainerSet>"#
        ),
        "",
    )
}

/// An array type of two elements of Neg, for [`held_mission`].
const NEG_PAIR: &str = r#"<ArrayParameterType name="Pair"
    arrayTypeRef="Neg"><DimensionList><Dimension><StartingIndex>
    <FixedValue>0</FixedValue></StartingIndex><EndingIndex>
    <FixedValue>1</FixedValue></EndingIndex></Dimension></DimensionList>
    </ArrayParameterType>"#;

/// An aggregate type of a Neg then a U8, for [`held_mission`].
const NEG_FIRST: &str = r#"<AggregateParameterType name="Rec"><MemberList>
    <Member name="N" typeRef="Neg"/><Member name="T" typeRef="U8"/>
    </MemberList></AggregateParameterType>"#;

/// A container R repeating P twice, for [`held_mission`].
const TWICE: &str = r#"<SequenceContainer name="R"><EntryList>
    <ContainerRefEntry containerRef="P"><RepeatEntry><Count>
    <FixedValue>2</FixedValue></Count></RepeatEntry></ContainerRefEntry>
    </EntryList></SequenceContainer>"#;

/// Decodes a packet of a container, then encodes it again from what was
/// decoded.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `name` - The container's path.
/// * `data` - The packet.
///
/// # Returns
///
/// The packet encoded again.
///
/// # Errors
///
/// The decoding's failure, as text.
fn again(m: &Mission, name: &str, data: &[u8]) -> Result<Vec<u8>, String> {
    let p = m.container(m.top(), name).unwrap();
    let mut scratch = m.scratch();
    let got = m.unpack(p, data, &mut scratch).map_err(|e| e.to_string())?;
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let mut out = Buffer::with_capacity(64);
    Ok(m.pack(got, &store, &mut out).unwrap().to_vec())
}

/// Encodes a packet of a container from values set by path.
///
/// # Arguments
///
/// * `m`      - The mission.
/// * `name`   - The container's path.
/// * `values` - The values, each a path, taken as a parameter's or as
///              an entry of the container, and the value.
///
/// # Returns
///
/// The packet.
fn packed_with(m: &Mission, name: &str, values: &[(&str, Datum)]) -> Vec<u8> {
    let p = m.container(m.top(), name).unwrap();
    let mut store = m.store();
    for (path, v) in values {
        let slot = m
            .parameter(m.top(), path)
            .or_else(|_| m.entry(p, path))
            .unwrap();
        store.set(slot, *v).unwrap();
    }
    let mut out = Buffer::with_capacity(64);
    m.pack(p, &store, &mut out).unwrap().to_vec()
}

#[test]
fn yamcs_reads_each_array_element_of_a_negative_size() {
    // SequenceEntryProcessor.extractArray reads each element as a lone
    // value; MetaCommandContainerProcessor.doEncodeRawValue writes all
    // the bytes of each.
    for size in [-1, -7] {
        let m = yamcs(&held_mission(size, NEG_PAIR, "Pair", ""));
        assert_eq!(again(&m, "/Sat/P", &[7]), Ok(vec![7]), "{size}");
        let got = packed_with(
            &m,
            "/Sat/P",
            &[
                ("/Sat/A", Datum::Int(7)),
                ("/Sat/Q[0]", Datum::Binary(&[1, 2])),
                ("/Sat/Q[1]", Datum::Binary(&[3])),
            ],
        );
        assert_eq!(got, [7, 1, 2, 3], "{size}");
    }
    for size in [-8, -64] {
        let m = yamcs(&held_mission(size, NEG_PAIR, "Pair", ""));
        let e = again(&m, "/Sat/P", &[7]).unwrap_err();
        assert!(e.contains("size"), "{size}: {e}");
    }
}

#[test]
fn yamcs_reads_an_aggregate_member_of_a_negative_size() {
    // extractAggregateDataType reads each member as a lone value; the
    // member after it follows it.
    for size in [-1, -7] {
        let m = yamcs(&held_mission(size, NEG_FIRST, "Rec", ""));
        assert_eq!(again(&m, "/Sat/P", &[7, 9]), Ok(vec![7, 9]), "{size}");
        let got = packed_with(
            &m,
            "/Sat/P",
            &[
                ("/Sat/A", Datum::Int(7)),
                ("/Sat/Q.N", Datum::Binary(&[1, 2])),
                ("/Sat/Q.T", Datum::Int(9)),
            ],
        );
        assert_eq!(got, [7, 1, 2, 9], "{size}");
    }
    for size in [-8, -64] {
        let m = yamcs(&held_mission(size, NEG_FIRST, "Rec", ""));
        let e = again(&m, "/Sat/P", &[7, 9]).unwrap_err();
        assert!(e.contains("size"), "{size}: {e}");
    }
}

#[test]
fn yamcs_reads_a_negative_size_in_each_copy_of_a_repeated_container() {
    // SequenceContainerProcessor.extract reads a repeated entry once for
    // each copy, each by the same path as the entry alone.
    for size in [-1, -7] {
        let m = yamcs(&held_mission(size, "", "Neg", TWICE));
        assert_eq!(again(&m, "/Sat/R", &[7, 8]), Ok(vec![7, 8]), "{size}");
        let got = packed_with(
            &m,
            "/Sat/R",
            &[
                ("P[0].A", Datum::Int(7)),
                ("P[0].Q", Datum::Binary(&[1, 2])),
                ("P[1].A", Datum::Int(8)),
                ("P[1].Q", Datum::Binary(&[3])),
            ],
        );
        assert_eq!(got, [7, 1, 2, 8, 3], "{size}");
    }
    for size in [-8, -64] {
        let m = yamcs(&held_mission(size, "", "Neg", TWICE));
        let e = again(&m, "/Sat/R", &[7, 8]).unwrap_err();
        assert!(e.contains("size"), "{size}: {e}");
    }
}

#[test]
fn yamcs_still_refuses_a_negative_size_in_a_repeated_command_container() {
    // MetaCommandContainerProcessor.encode leaves a RepeatEntry out:
    // Yamcs has no behaviour here to copy.
    let text = mission(
        "",
        r#"<ArgumentTypeSet><BinaryArgumentType name="Neg">
          <BinaryDataEncoding><SizeInBits><FixedValue>-1</FixedValue>
          </SizeInBits></BinaryDataEncoding></BinaryArgumentType>
        </ArgumentTypeSet>
        <MetaCommandSet><MetaCommand name="Part"><ArgumentList>
          <Argument name="B" argumentTypeRef="Neg"/></ArgumentList>
          <CommandContainer name="PartC"><EntryList>
          <ArgumentRefEntry argumentRef="B"/></EntryList>
          </CommandContainer></MetaCommand>
        <MetaCommand name="Twice"><CommandContainer name="TwiceC">
          <EntryList><ContainerRefEntry containerRef="PartC"><RepeatEntry>
          <Count><FixedValue>2</FixedValue></Count></RepeatEntry>
          </ContainerRefEntry></EntryList></CommandContainer>
        </MetaCommand></MetaCommandSet>"#,
    );
    let resolve = as_yamcs();
    let e = Mission::read_from_with(numbered([text.as_bytes()]), &resolve)
        .unwrap_err()
        .render(Spelling::CommandLine);
    assert!(e.contains("MetaCommandContainerProcessor.encode"), "{e}");
    assert!(e.contains("give it a size"), "{e}");
}
