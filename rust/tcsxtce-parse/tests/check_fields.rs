//! Tests of checksum fields placed where their checks are hard to make:
//! under an IncludeCondition in transformed data, and split into
//! segments.

mod xtce;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::numbered;
use tcsxtce_parse::dynxtce::{Algorithm, Mission, Resolutions, RunError};
use tcsxtce_parse::setting::Spelling;

/// The reading of `sum8` to `sum32` the tests' sums are worked out under:
/// the sum of the octets (incomplete 24).
const OCTETS: &str = "checksum-sum:octets";

/// Reads a mission into the run-time codec, its Unxor and Xor transforms
/// XORing each byte with 0x5A, its sums read as [`OCTETS`] unless
/// `resolve` says otherwise.
///
/// # Arguments
///
/// * `text`    - The XTCE document.
/// * `resolve` - The `--resolve-open` choices, as it takes them.
///
/// # Returns
///
/// The mission.
fn run_time(text: &str, resolve: &[&str]) -> Mission {
    let all = std::iter::once(OCTETS).chain(resolve.iter().copied());
    let r = Resolutions::parse(all).unwrap();
    let mut m =
        Mission::read_from_with(numbered([text.as_bytes()]), &r).unwrap();
    assert_eq!(m.unsupported(), Vec::<String>::new());
    // As many bytes as there are room for.
    let xor = |b: &[u8], out: &mut [u8]| {
        let n = b.len().min(out.len());
        for (o, &x) in out.iter_mut().zip(&b[..n]) {
            *o = x ^ 0x5A;
        }
        n
    };
    if m.algorithms().iter().any(|a| a.0 == "Unxor") {
        m.set_algorithm(
            "Unxor",
            Algorithm::binary_from(move |b, out| {
                let n = xor(b, out);
                Some((n, n))
            }),
        )
        .unwrap();
        m.set_algorithm(
            "Xor",
            Algorithm::binary_to(move |b, out| Some(xor(b, out))),
        )
        .unwrap();
    }
    m
}

/// Decodes a packet P and encodes what it gave again.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `bytes` - The packet.
///
/// # Returns
///
/// The bytes encoding gave.
///
/// # Errors
///
/// The error decoding gave.
fn round_trip(m: &Mission, bytes: &[u8]) -> Result<Vec<u8>, RunError> {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    let got = m.unpack(p, bytes, &mut scratch)?;
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let mut out = Buffer::with_capacity(64);
    Ok(m.pack(got, &store, &mut out).unwrap().to_vec())
}

/// Says whether an error is a checksum's.
///
/// # Arguments
///
/// * `r` - What decoding gave.
///
/// # Returns
///
/// True for BadChecksum.
fn bad_checksum(r: Result<Vec<u8>, RunError>) -> bool {
    matches!(r, Err(RunError::Packet(e)) if e.kind() == "BadChecksum")
}

/// Builds a packet P of C, then Q, 16 bits transformed by Unxor and Xor
/// on the wire, holding A when C is 1 and G otherwise, then F; then D,
/// with P's sum8 in A.
///
/// # Arguments
///
/// * `sum` - The Checksum element's attributes after its parameterRef.
///
/// # Returns
///
/// The XTCE document.
fn gated_sum(sum: &str) -> String {
    xtce::mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="A" parameterTypeRef="U8"/>
          <Parameter name="C" parameterTypeRef="U8"/>
          <Parameter name="D" parameterTypeRef="U8"/>
          <Parameter name="F" parameterTypeRef="U8"/>
          <Parameter name="G" parameterTypeRef="U8"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="Q" abstract="true"><BinaryEncoding>
            <SizeInBits><FixedValue>16</FixedValue></SizeInBits>
            <FromBinaryTransformAlgorithm name="Unxor"/>
            <ToBinaryTransformAlgorithm name="Xor"/>
          </BinaryEncoding><EntryList>
            <ParameterRefEntry parameterRef="A"><IncludeCondition>
              <Comparison parameterRef="C" value="1"/>
            </IncludeCondition></ParameterRefEntry>
            <ParameterRefEntry parameterRef="G"><IncludeCondition>
              <Comparison parameterRef="C" value="1" comparisonOperator="!="/>
            </IncludeCondition></ParameterRefEntry>
            <ParameterRefEntry parameterRef="F"/>
          </EntryList></SequenceContainer>
          <SequenceContainer name="P"><BinaryEncoding><ErrorDetectCorrect>
            <Checksum name="sum8" parameterRef="A" {sum}/>
            </ErrorDetectCorrect></BinaryEncoding><EntryList>
            <ParameterRefEntry parameterRef="C"/>
            <ContainerRefEntry containerRef="Q"/>
            <ParameterRefEntry parameterRef="D"/>
          </EntryList></SequenceContainer>
        </ContainerSet>"#
        ),
        "",
    )
}

#[test]
fn a_conditional_checksum_field_in_transformed_data_is_checked() {
    // The sum covers C, before Q: Q's transform computes it first. Before,
    // the field's IncludeCondition was refused as unsupported. F and D
    // follow the field, so where the bits stop is read as up to it.
    let m = run_time(&gated_sum(""), &["check-span:to-field"]);
    // C 1: A is C's sum, 1, 0x5B on the wire; F 7, 0x5D; D 9.
    let with = [1, 0x5B, 0x5D, 9];
    assert_eq!(round_trip(&m, &with).unwrap(), with);
    assert!(bad_checksum(round_trip(&m, &[1, 0x5C, 0x5D, 9])));
    // C 2: G 3, 0x59, and no A, so nothing is checked.
    let without = [2, 0x59, 0x5D, 9];
    assert_eq!(round_trip(&m, &without).unwrap(), without);
}

#[test]
fn a_conditional_checksum_field_before_its_bits_is_checked() {
    // The sum covers D, after Q: computed once P is written, and put
    // into Q's bytes, which are transformed again.
    let m = run_time(&gated_sum(r#"bitsFromReference="24""#), &[]);
    // C 1: A is D's sum, 9, 0x53 on the wire.
    let with = [1, 0x53, 0x5D, 9];
    assert_eq!(round_trip(&m, &with).unwrap(), with);
    assert!(bad_checksum(round_trip(&m, &[1, 0x52, 0x5D, 9])));
    let without = [2, 0x59, 0x5D, 9];
    assert_eq!(round_trip(&m, &without).unwrap(), without);
}

/// Builds a packet P of X, the first segment of S, Y and the second
/// segment of S, with P's checksum in S.
///
/// # Arguments
///
/// * `s_type` - The XML of S's type, named ST.
/// * `name`   - The checksum's name.
/// * `bits`   - The bits of each segment.
///
/// # Returns
///
/// The XTCE document.
fn split_sum(s_type: &str, name: &str, bits: i64) -> String {
    xtce::mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <IntegerParameterType name="U16" signed="false">
          <IntegerDataEncoding sizeInBits="16"/></IntegerParameterType>
          {s_type}
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="X" parameterTypeRef="U16"/>
          <Parameter name="S" parameterTypeRef="ST"/>
          <Parameter name="Y" parameterTypeRef="U8"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P"><BinaryEncoding><ErrorDetectCorrect>
            <Checksum name="{name}" parameterRef="S"/>
            </ErrorDetectCorrect></BinaryEncoding><EntryList>
            <ParameterRefEntry parameterRef="X"/>
            <ParameterSegmentRefEntry parameterRef="S" sizeInBits="{bits}"/>
            <ParameterRefEntry parameterRef="Y"/>
            <ParameterSegmentRefEntry parameterRef="S" sizeInBits="{bits}"/>
          </EntryList></SequenceContainer>
        </ContainerSet>"#
        ),
        "",
    )
}

/// S as an 8-bit unsigned integer.
const S8: &str = r#"<IntegerParameterType name="ST" signed="false">
    <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>"#;

/// S as a 16-bit little-endian unsigned integer.
const S16_LE: &str = r#"<IntegerParameterType name="ST" signed="false">
    <IntegerDataEncoding sizeInBits="16" byteOrder="leastSignificantByteFirst"/>
    </IntegerParameterType>"#;

#[test]
fn a_checksum_field_split_into_segments_is_rejected_by_default() {
    let text = split_sum(S8, "sum8", 4);
    let e = xtce::unsupported(&text);
    for want in [
        "checksum field S is split into ParameterSegmentRefEntry segments",
        "(undefined 83)",
        "--resolve-open segmented-check:reject rejects it",
        "its other resolution, first-segment",
    ] {
        assert!(e.contains(want), "{want}: {e}");
    }
}

#[test]
fn a_segmented_checksum_covers_the_bits_before_its_first_segment() {
    // Before, it was refused as unsupported.
    let m = run_time(
        &split_sum(S8, "sum8", 4),
        &["segmented-check:first-segment", "check-span:to-field"],
    );
    // X is 0x5A01; S, the sum of its bytes, 0x5B: 5 in the first segment,
    // B in the second, after Y, 0x33.
    let p = [0x5A, 0x01, 0x53, 0x3B];
    assert_eq!(round_trip(&m, &p).unwrap(), p);
    assert!(bad_checksum(round_trip(&m, &[0x5A, 0x01, 0x53, 0x3C])));
}

#[test]
fn a_segmented_little_endian_checksum_is_split_as_encoded() {
    let m = run_time(
        &split_sum(S16_LE, "sum16", 8),
        &["segmented-check:first-segment", "check-span:to-field"],
    );
    // X is 0xF020; S, the sum of its bytes, 0x0110, encoded 10 01: 10 in
    // the first segment, 01 in the second, after Y, 0x33.
    let p = [0xF0, 0x20, 0x10, 0x33, 0x01];
    assert_eq!(round_trip(&m, &p).unwrap(), p);
    assert!(bad_checksum(round_trip(
        &m,
        &[0xF0, 0x20, 0x10, 0x33, 0x02]
    )));
}

/// Builds a packet P of X and a 72-bit little-endian checksum field S
/// holding P's sum8.
///
/// # Returns
///
/// The XTCE document.
fn wide_le_sum() -> String {
    xtce::mission(
        r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U16" signed="false">
          <IntegerDataEncoding sizeInBits="16"/></IntegerParameterType>
          <IntegerParameterType name="ST" signed="false">
          <IntegerDataEncoding sizeInBits="72"
            byteOrder="leastSignificantByteFirst"/></IntegerParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="X" parameterTypeRef="U16"/>
          <Parameter name="S" parameterTypeRef="ST"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P"><BinaryEncoding><ErrorDetectCorrect>
            <Checksum name="sum8" parameterRef="S"/>
            </ErrorDetectCorrect></BinaryEncoding><EntryList>
            <ParameterRefEntry parameterRef="X"/>
            <ParameterRefEntry parameterRef="S"/>
          </EntryList></SequenceContainer>
        </ContainerSet>"#,
        "",
    )
}

#[test]
fn a_wide_little_endian_checksum_field_is_read_back_after_packing() {
    // Packing reads S back once its check is written. Before, a field of
    // more than 64 bits was read back as one of at most 64: a
    // little-endian one overflowed, a panic in a debug build and 0 in a
    // release build, and the value replaced S's storage, made at setup as
    // a wide integer's.
    let m = run_time(&wide_le_sum(), &[xtce::TCSXTCE_0]);
    // X is 0x5A01; S, the sum of its bytes, 0x5B, least significant
    // byte first.
    let p = [0x5A, 0x01, 0x5B, 0, 0, 0, 0, 0, 0, 0, 0];
    assert_eq!(round_trip(&m, &p).unwrap(), p);
    assert!(bad_checksum(round_trip(
        &m,
        &[0x5A, 0x01, 0x5C, 0, 0, 0, 0, 0, 0, 0, 0]
    )));
}

/// Builds a packet P of A, B and K, K holding the sum16 of A and B in 8
/// bits: a check wider than its field.
///
/// # Returns
///
/// The XTCE document.
fn wide_sum() -> String {
    xtce::mission(
        r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="A" parameterTypeRef="U8"/>
          <Parameter name="B" parameterTypeRef="U8"/>
          <Parameter name="K" parameterTypeRef="U8"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P"><BinaryEncoding><ErrorDetectCorrect>
            <Checksum name="sum16" parameterRef="K"/>
            </ErrorDetectCorrect></BinaryEncoding><EntryList>
            <ParameterRefEntry parameterRef="A"/>
            <ParameterRefEntry parameterRef="B"/>
            <ParameterRefEntry parameterRef="K"/>
          </EntryList></SequenceContainer>
        </ContainerSet>"#,
        "",
    )
}

#[test]
fn a_check_wider_than_its_field_is_cut_to_its_low_bits() {
    // Undefined 26: check-size:low-bits holds a 16-bit sum's low 8 bits
    // in an 8-bit field, as CRC tools hold a truncated CRC.
    let text = wide_sum();
    let got = xtce::resolved(&text, "check-size:reject").unwrap_err();
    assert!(got.contains("larger than its 8-bit field"), "{got}");
    assert!(got.contains("check-size:reject rejects it"), "{got}");
    let m = run_time(&text, &[xtce::TCSXTCE_0, "check-size:low-bits"]);
    // 0xF0 + 0x20 is 0x110: the field holds 0x10.
    let p = [0xF0, 0x20, 0x10];
    assert_eq!(round_trip(&m, &p).unwrap(), p);
    assert!(bad_checksum(round_trip(&m, &[0xF0, 0x20, 0x11])));
    // tcs-xtce 0 refused it, and so its pin does.
    let got = xtce::resolved(&text, "check-size:tcsxtce-0").unwrap_err();
    assert!(got.contains("check-size:tcsxtce-0 rejects it"), "{got}");
}

#[test]
fn a_check_narrower_than_its_field_needs_zeros_above_it() {
    // Undefined 26: check-size:low-bits holds a sum8 in the low 8 bits of
    // a 16-bit field, zeros above, and decoding needs those bits zero
    // (zero-above): only the low bits compared would take 01 10 too.
    let text = wide_sum().replace(
        r#"<Checksum name="sum16" parameterRef="K"/>"#,
        r#"<Checksum name="sum8" parameterRef="K"/>"#,
    );
    let text = text.replace(
        r#"<Parameter name="K" parameterTypeRef="U8"/>"#,
        r#"<Parameter name="K" parameterTypeRef="U16"/>"#,
    );
    let text = text.replace(
        "</ParameterTypeSet>",
        r#"<IntegerParameterType name="U16" signed="false">
          <IntegerDataEncoding sizeInBits="16"/></IntegerParameterType>
        </ParameterTypeSet>"#,
    );
    let m = run_time(&text, &[xtce::TCSXTCE_0, "check-size:low-bits"]);
    // 0xF0 + 0x20 is 0x110: its low 8 bits, 0x10, with zeros above.
    let p = [0xF0, 0x20, 0x00, 0x10];
    assert_eq!(round_trip(&m, &p).unwrap(), p);
    assert!(bad_checksum(round_trip(&m, &[0xF0, 0x20, 0x01, 0x10])));
    assert!(bad_checksum(round_trip(&m, &[0xF0, 0x20, 0x00, 0x11])));
}

#[test]
fn direction_wins_reflects_with_reflect_data_alone() {
    // Undefined 51: under crc-direction:direction-wins only a direction
    // written decides, so reflectData alone reflects the data: 01 00 is
    // taken as 80 00, whose CRC-8 (polynomial 07) is 0xB6; unreflected it
    // would be 0x15.
    let text = wide_sum().replace(
        r#"<Checksum name="sum16" parameterRef="K"/>"#,
        r#"<CRC width="8" parameterRef="K" reflectData="true">
             <Polynomial>07</Polynomial></CRC>"#,
    );
    let m = run_time(&text, &[xtce::TCSXTCE_0, "crc-direction:direction-wins"]);
    let p = [0x01, 0x00, 0xB6];
    assert_eq!(round_trip(&m, &p).unwrap(), p);
    assert!(bad_checksum(round_trip(&m, &[0x01, 0x00, 0x15])));
}

#[test]
fn reflect_both_reflects_the_remainder_too() {
    // Undefined 51: under crc-direction:reflect-both a direction of
    // leastSignificantBitFirst is the usual reflected CRC, reflecting the
    // data and the remainder: 01 00's CRC-8 (polynomial 07) is 0x6D so,
    // 0xB6 with the data alone reflected, as the other readings give.
    let text = wide_sum().replace(
        r#"<Checksum name="sum16" parameterRef="K"/>"#,
        r#"<CRC width="8" parameterRef="K"
             direction="leastSignificantBitFirst">
             <Polynomial>07</Polynomial></CRC>"#,
    );
    let m = run_time(&text, &[xtce::TCSXTCE_0, "crc-direction:reflect-both"]);
    let p = [0x01, 0x00, 0x6D];
    assert_eq!(round_trip(&m, &p).unwrap(), p);
    assert!(bad_checksum(round_trip(&m, &[0x01, 0x00, 0xB6])));
    let m = run_time(&text, &[xtce::TCSXTCE_0, "crc-direction:reflect-once"]);
    let p = [0x01, 0x00, 0xB6];
    assert_eq!(round_trip(&m, &p).unwrap(), p);
}

/// A mission whose packet P holds A, a checksum field S and B, in the
/// order given, with a sum8 over P.
///
/// # Arguments
///
/// * `order`     - The ParameterRefEntry elements of P, in order.
/// * `reference` - The checksum's reference and bitsFromReference
///                 attributes.
///
/// # Returns
///
/// The XTCE document.
fn spanned(order: &str, reference: &str) -> String {
    xtce::mission(
        &format!(
            r#"<ParameterTypeSet><IntegerParameterType name="U8"
              signed="false"><IntegerDataEncoding sizeInBits="8"/>
              </IntegerParameterType></ParameterTypeSet>
            <ParameterSet><Parameter name="A" parameterTypeRef="U8"/>
              <Parameter name="S" parameterTypeRef="U8"/>
              <Parameter name="B" parameterTypeRef="U8"/></ParameterSet>
            <ContainerSet><SequenceContainer name="P"><BinaryEncoding>
              <ErrorDetectCorrect><Checksum name="sum8"
              parameterRef="S" {reference}/></ErrorDetectCorrect>
              </BinaryEncoding><EntryList>{order}</EntryList>
            </SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

#[test]
fn check_span_rejects_bits_after_a_checks_field() {
    // XTCE doesn't say where an error check stops (undefined 25): up to
    // its field, as check-span:to-field reads it, or to the container's
    // end, leaving the field out, as the Element Description's parity.
    let e = |names: &[&str]| {
        names
            .iter()
            .map(|n| format!(r#"<ParameterRefEntry parameterRef="{n}"/>"#))
            .collect::<String>()
    };
    let last = e(&["A", "B", "S"]);
    let inside = e(&["A", "S", "B"]);
    let start = r#"reference="start""#;
    let end = r#"reference="end" bitsFromReference="8""#;
    let doc = |o: &str, r: &str| spanned(o, r);
    xtce::assert_rejects(
        &doc(&inside, start),
        &doc(&last, start),
        "check-span:reject",
    );
    let got =
        xtce::resolved(&doc(&inside, start), "check-span:reject").unwrap_err();
    assert!(got.contains("(undefined 25)"), "{got}");
    assert!(
        got.contains("its other resolutions, exclude-field, to-field"),
        "{got}"
    );
    // From the end, the field must be the last bitsFromReference bits.
    // Where it isn't, to-field's bits take it in, and so it is refused.
    covers_own_field(&doc(&inside, end));
    assert_eq!(
        xtce::resolved(&doc(&last, end), "check-span:reject"),
        Ok(())
    );
    let wide = r#"reference="end" bitsFromReference="16""#;
    xtce::assert_rejected(&doc(&last, wide), "check-span:reject");
    // A field before the bits start is outside them either way.
    let before = e(&["S", "A", "B"]);
    let skip = r#"reference="start" bitsFromReference="8""#;
    assert_eq!(
        xtce::resolved(&doc(&before, skip), "check-span:reject"),
        Ok(())
    );
    // Under to-field and exclude-field each other one is taken.
    for (o, r) in [(&inside, start), (&last, wide)] {
        let ok = xtce::resolved(&doc(o, r), "check-span:to-field");
        assert_eq!(ok, Ok(()), "{o} {r}");
        let ok = xtce::resolved(&doc(o, r), "check-span:exclude-field");
        assert_eq!(ok, Ok(()), "{o} {r}");
    }
}

/// A mission whose packet P holds N, of `bits` bits, and then S, an
/// 8-bit field holding P's CRC-8, last. A CRC, as the named checksums
/// refuse bits that aren't whole octets (undefined 142).
///
/// # Arguments
///
/// * `bits`      - N's size in bits.
/// * `reference` - The checksum's reference and bitsFromReference
///                 attributes.
///
/// # Returns
///
/// The XTCE document.
fn short(bits: u32, reference: &str) -> String {
    xtce::mission(
        &format!(
            r#"<ParameterTypeSet><IntegerParameterType name="N"
              signed="false"><IntegerDataEncoding sizeInBits="{bits}"/>
              </IntegerParameterType><IntegerParameterType name="U8"
              signed="false"><IntegerDataEncoding sizeInBits="8"/>
              </IntegerParameterType></ParameterTypeSet>
            <ParameterSet><Parameter name="N" parameterTypeRef="N"/>
              <Parameter name="S" parameterTypeRef="U8"/></ParameterSet>
            <ContainerSet><SequenceContainer name="P"><BinaryEncoding>
              <ErrorDetectCorrect><CRC width="8" parameterRef="S"
              {reference}><Polynomial>07</Polynomial></CRC>
              </ErrorDetectCorrect></BinaryEncoding><EntryList>
              <ParameterRefEntry parameterRef="N"/>
              <ParameterRefEntry parameterRef="S"/></EntryList>
            </SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

#[test]
fn check_span_rejects_padding_after_a_checks_field() {
    // A packet ends with its last byte: after N's 4 bits and S's 8, 4
    // bits of padding follow S, which to-field leaves out and
    // exclude-field takes in. Before, reject took the packet, S being
    // its last entry.
    let start = r#"reference="start""#;
    let end = r#"reference="end" bitsFromReference="8""#;
    for r in [start, end] {
        let got = xtce::resolved(&short(4, r), "check-span:reject");
        let got = got.unwrap_err();
        assert!(got.contains("padding to the packet's last byte"), "{got}");
        assert_eq!(xtce::resolved(&short(8, r), "check-span:reject"), Ok(()));
        let ok = xtce::resolved(&short(4, r), "check-span:exclude-field");
        assert_eq!(ok, Ok(()), "{r}");
    }
    xtce::assert_rejects(
        &short(4, start),
        &short(8, start),
        "check-span:reject",
    );
    assert_eq!(
        xtce::resolved(&short(4, start), "check-span:to-field"),
        Ok(())
    );
    // With reference="end", to-field's bits run to 8 bits before the
    // packet's end, and so take in S's first 4.
    covers_own_field(&short(4, end));
}

/// Asserts that a check whose bits under `check-span:to-field` would
/// take in its own field is refused under `reject` and under `to-field`,
/// whose refusal names `exclude-field`, and taken under `exclude-field`.
///
/// # Arguments
///
/// * `doc` - The document.
///
/// # Panics
///
/// If any of that isn't so.
fn covers_own_field(doc: &str) {
    let got = xtce::resolved(doc, "check-span:reject").unwrap_err();
    assert!(got.contains("(undefined 25)"), "{got}");
    let got = xtce::resolved(doc, "check-span:to-field").unwrap_err();
    assert!(got.contains("among the bits it covers"), "{got}");
    assert!(
        got.contains("--resolve-open check-span:exclude-field"),
        "{got}"
    );
    assert_eq!(xtce::resolved(doc, "check-span:exclude-field"), Ok(()));
}

#[test]
fn check_span_rejects_a_conditional_containers_check() {
    // A check made where an included container ends, as one included
    // under a condition is, stops where a packet's does. Before, reject
    // took it, as it was looked at only in containers included once.
    let doc = |order: &str| {
        xtce::mission(
            &format!(
                r#"<ParameterTypeSet><IntegerParameterType name="U8"
                  signed="false"><IntegerDataEncoding sizeInBits="8"/>
                  </IntegerParameterType></ParameterTypeSet>
                <ParameterSet><Parameter name="A" parameterTypeRef="U8"/>
                  <Parameter name="S" parameterTypeRef="U8"/>
                  <Parameter name="B" parameterTypeRef="U8"/>
                  <Parameter name="C" parameterTypeRef="U8"/>
                </ParameterSet>
                <ContainerSet>
                  <SequenceContainer name="I" abstract="true">
                    <BinaryEncoding><ErrorDetectCorrect>
                      <Checksum name="sum8" parameterRef="S"/>
                    </ErrorDetectCorrect></BinaryEncoding>
                    <EntryList>{order}</EntryList></SequenceContainer>
                  <SequenceContainer name="P"><EntryList>
                    <ParameterRefEntry parameterRef="C"/>
                    <ContainerRefEntry containerRef="I"><IncludeCondition>
                      <Comparison parameterRef="C" value="1"/>
                    </IncludeCondition></ContainerRefEntry>
                  </EntryList></SequenceContainer>
                </ContainerSet>"#
            ),
            "",
        )
    };
    let e = |names: &[&str]| {
        names
            .iter()
            .map(|n| format!(r#"<ParameterRefEntry parameterRef="{n}"/>"#))
            .collect::<String>()
    };
    let inside = doc(&e(&["A", "S", "B"]));
    let last = doc(&e(&["A", "B", "S"]));
    xtce::assert_rejects(&inside, &last, "check-span:reject");
    // Under exclude-field, S covers A and B, from C's end to I's.
    let m = run_time(&inside, &["check-span:exclude-field"]);
    let p = [1, 0x10, 0x31, 0x21];
    assert_eq!(round_trip(&m, &p).unwrap(), p);
    assert!(bad_checksum(round_trip(&m, &[1, 0x10, 0x30, 0x21])));
    // Under to-field, A alone.
    let m = run_time(&inside, &["check-span:to-field"]);
    let p = [1, 0x10, 0x10, 0x21];
    assert_eq!(round_trip(&m, &p).unwrap(), p);
}

/// A mission whose packet P holds A, S, B and T, one byte each, with a
/// check in S and one in T.
///
/// # Arguments
///
/// * `s` - S's check, an ErrorDetectCorrect child.
///
/// # Returns
///
/// The XTCE document.
fn two_sums(s: &str) -> String {
    xtce::mission(
        &format!(
            r#"<ParameterTypeSet><IntegerParameterType name="U8"
              signed="false"><IntegerDataEncoding sizeInBits="8"/>
              </IntegerParameterType></ParameterTypeSet>
            <ParameterSet><Parameter name="A" parameterTypeRef="U8"/>
              <Parameter name="S" parameterTypeRef="U8"/>
              <Parameter name="B" parameterTypeRef="U8"/>
              <Parameter name="T" parameterTypeRef="U8"/></ParameterSet>
            <ContainerSet><SequenceContainer name="P"><BinaryEncoding>
              <ErrorDetectCorrect>{s}
              <Checksum name="sum8" parameterRef="T"/>
              </ErrorDetectCorrect></BinaryEncoding><EntryList>
              <ParameterRefEntry parameterRef="A"/>
              <ParameterRefEntry parameterRef="S"/>
              <ParameterRefEntry parameterRef="B"/>
              <ParameterRefEntry parameterRef="T"/></EntryList>
            </SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

#[test]
fn exclude_field_refuses_what_it_cant_leave_out() {
    // Two checks here hold each other's fields; field-order, tcs-xtce 0's
    // reading of undefined 140, lets the refusal checked here be reached.
    let refused = |text: &str, flags: &[&'static str]| {
        let all = flags
            .iter()
            .copied()
            .chain(["check-order:field-order", OCTETS]);
        let r = Resolutions::parse(all).unwrap();
        match Mission::read_from_with(numbered([text.as_bytes()]), &r) {
            Ok(_) => panic!("{flags:?}: read"),
            Err(e) => e.render(Spelling::CommandLine),
        }
    };
    let x = "check-span:exclude-field";
    // S covers B and T after it, and T is computed after S.
    let got = refused(
        &two_sums(r#"<Checksum name="sum8" parameterRef="S"/>"#),
        &[x],
    );
    assert!(got.contains("among them checksum field T"), "{got}");
    assert!(got.contains("covers bits on both sides"), "{got}");
    // A custom checksum's function is given one range.
    let echo = r#"<Checksum name="custom" parameterRef="S">
        <InputAlgorithm name="Echo"/></Checksum>"#;
    let got = refused(&two_sums(echo), &[x]);
    assert!(got.contains("a custom checksum"), "{got}");
    // A field split into segments, with Y after its first.
    let got = refused(
        &split_sum(S8, "sum8", 4),
        &[x, "segmented-check:first-segment"],
    );
    assert!(got.contains("split into segments"), "{got}");
    // Under reject, that one is refused too, as Y and the second segment
    // follow the first. Before, the field was taken to be where its last
    // segment is, and so last.
    let got = refused(
        &split_sum(S8, "sum8", 4),
        &["check-span:reject", "segmented-check:first-segment"],
    );
    assert!(got.contains("check-span:reject rejects it"), "{got}");
    // A field in transformed data, F after it.
    let got = refused(&gated_sum(""), &[x]);
    assert!(got.contains("in transformed data"), "{got}");
}

/// Builds a packet P of D, 7 bits, then Par, 1 bit, holding P's Odd
/// parity.
///
/// # Returns
///
/// The XTCE document.
fn one_bit_parity() -> String {
    xtce::mission(
        r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U7" signed="false">
          <IntegerDataEncoding sizeInBits="7"/></IntegerParameterType>
          <IntegerParameterType name="U1" signed="false">
          <IntegerDataEncoding sizeInBits="1"/></IntegerParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="D" parameterTypeRef="U7"/>
          <Parameter name="Par" parameterTypeRef="U1"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P"><BinaryEncoding><ErrorDetectCorrect>
            <Parity type="Odd" parameterRef="Par"/>
            </ErrorDetectCorrect></BinaryEncoding><EntryList>
            <ParameterRefEntry parameterRef="D"/>
            <ParameterRefEntry parameterRef="Par"/>
          </EntryList></SequenceContainer>
        </ContainerSet>"#,
        "",
    )
}

#[test]
fn check_field_reject_refuses_a_field_not_of_whole_bytes() {
    // tcs-xtce's reading of undefined 75 takes a field of whole bytes
    // only. Before, a 1-bit parity field passed check-field:reject.
    let text = one_bit_parity();
    let r = Resolutions::parse(["check-field:reject", "check-span:to-field"])
        .unwrap();
    let why = match Mission::read_from_with(numbered([text.as_bytes()]), &r) {
        Ok(m) => m.unsupported().join("; "),
        Err(e) => e.render(Spelling::CommandLine),
    };
    assert!(why.contains("check-field"), "{why}");
    assert!(why.contains("whole bytes"), "{why}");
    // raw-bits holds the parity in the bit: the octet 83 is D 100 0001,
    // two one bits, and Par 1, making three, odd; 82, Par 0, is even.
    let m = run_time(&text, &["check-field:raw-bits", "check-span:to-field"]);
    let good = [0x83];
    assert_eq!(round_trip(&m, &good).unwrap(), good);
    assert!(bad_checksum(round_trip(&m, &[0x82])));
}

/// [`wide_sum`]'s packet with a CRC-8 (polynomial 07) in K over A and B,
/// reflecting its data and its remainder.
///
/// # Returns
///
/// The XTCE document.
fn reflected_crc() -> String {
    wide_sum().replace(
        r#"<Checksum name="sum16" parameterRef="K"/>"#,
        r#"<CRC width="8" parameterRef="K" reflectData="true"
             reflectRemainder="true"><Polynomial>07</Polynomial></CRC>"#,
    )
}

#[test]
fn a_crc_converted_from_xtce_1_2_reflects_bits_with_no_option() {
    // Ambiguous 11 and 109: XTCE 1.2's CRCType annotation reverses the
    // bit order of the data and of the result, so a CRC of a document
    // converted from 1.2 reflects bits, with no option; XTCE 1.3's
    // reflectData and reflectRemainder stay open, refused by default.
    let text = reflected_crc();
    let read = |from: Option<&str>| {
        let mut doc = tcsxtce_parse::Document::from_bytes(text.as_bytes())
            .unwrap();
        if let Some(v) = from {
            doc.set_converted_from(v);
        }
        Mission::from_documents_with(
            &[("p.xtce".into(), doc)],
            &Resolutions::parse([OCTETS]).unwrap(),
        )
    };
    let got = read(None).map(|_| ()).unwrap_err();
    let got = got.render(Spelling::CommandLine);
    assert!(got.contains("data-reflect:reject"), "{got}");
    let m = read(Some("1.2")).unwrap();
    // 01 00 reflected is 80 00, whose CRC-8 is 0xB6, 0x6D reflected;
    // unreflected it would be 0x15.
    let p = [0x01, 0x00, 0x6D];
    assert_eq!(round_trip(&m, &p).unwrap(), p);
    assert!(bad_checksum(round_trip(&m, &[0x01, 0x00, 0x15])));
    // The same as the 1.3 readings that reflect bits give.
    let bits = run_time(
        &text,
        &["data-reflect:reflect-bits", "remainder-reflect:bit-reflect"],
    );
    assert_eq!(round_trip(&bits, &p).unwrap(), p);
}
