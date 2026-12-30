//! Tests of containers put back together from their
//! ContainerSegmentRefEntry segments: decoding and encoding them with the
//! run-time codec, their `order` attributes, and the segments refused
//! where they can't be put together (ambiguous 20 among them).

mod xtce;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{Datum, Mission};
use xtce::{
    assert_rejected, assert_unsupported, command, compile, mission, resolved,
    round_trip, runtime, unsupported,
};

/// The parameter types and parameters of the tests: 8-bit A, B, X and N,
/// a 16-bit W, and a 72-bit Big.
const PARAMETERS: &str = r#"<ParameterTypeSet>
  <IntegerParameterType name="U8" signed="false">
    <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
  <IntegerParameterType name="U16" signed="false">
    <IntegerDataEncoding sizeInBits="16"/></IntegerParameterType>
  <BinaryParameterType name="B72"><BinaryDataEncoding><SizeInBits>
    <FixedValue>72</FixedValue></SizeInBits></BinaryDataEncoding>
  </BinaryParameterType>
</ParameterTypeSet>
<ParameterSet>
  <Parameter name="A" parameterTypeRef="U8"/>
  <Parameter name="B" parameterTypeRef="U8"/>
  <Parameter name="X" parameterTypeRef="U8"/>
  <Parameter name="N" parameterTypeRef="U8"/>
  <Parameter name="W" parameterTypeRef="U16"/>
  <Parameter name="Big" parameterTypeRef="B72"/>
</ParameterSet>"#;

/// Builds a mission whose container `In` has some entries and whose
/// container `Out` has others, among them segments of `In`.
///
/// # Arguments
///
/// * `inner` - The XML of In's entries.
/// * `outer` - The XML of Out's entries.
///
/// # Returns
///
/// The XTCE document.
fn doc(inner: &str, outer: &str) -> String {
    mission(
        &format!(
            r#"{PARAMETERS}<ContainerSet>
              <SequenceContainer name="In"><EntryList>{inner}</EntryList>
              </SequenceContainer>
              <SequenceContainer name="Out"><EntryList>{outer}</EntryList>
              </SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

/// Gives the XML of a ParameterRefEntry.
///
/// # Arguments
///
/// * `name` - The parameter.
///
/// # Returns
///
/// The XML.
fn p(name: &str) -> String {
    format!(r#"<ParameterRefEntry parameterRef="{name}"/>"#)
}

/// Gives the XML of a ContainerSegmentRefEntry of `In`.
///
/// # Arguments
///
/// * `bits`  - Its sizeInBits.
/// * `order` - Its order attribute, if it has one.
///
/// # Returns
///
/// The XML.
fn seg(bits: i64, order: Option<i64>) -> String {
    let order = order.map_or(String::new(), |o| format!(r#" order="{o}""#));
    format!(
        r#"<ContainerSegmentRefEntry containerRef="In"
            sizeInBits="{bits}"{order}/>"#
    )
}

/// Gives the XML of a ContainerSegmentRefEntry of `In` with an
/// IncludeCondition: that a parameter is 1.
///
/// # Arguments
///
/// * `bits`  - Its sizeInBits.
/// * `on`    - The parameter the condition compares.
///
/// # Returns
///
/// The XML.
fn cond_seg(bits: i64, on: &str) -> String {
    format!(
        r#"<ContainerSegmentRefEntry containerRef="In" sizeInBits="{bits}">
            <IncludeCondition><Comparison parameterRef="{on}" value="1"/>
            </IncludeCondition></ContainerSegmentRefEntry>"#
    )
}

/// Decodes a packet of `Out` with the run-time codec, giving which values
/// it holds.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `data`  - The packet.
/// * `names` - The parameters whose values to give.
///
/// # Returns
///
/// Each parameter's value, as Debug text, or `None` where the packet
/// doesn't hold it.
fn unpack_some(
    m: &Mission,
    data: &[u8],
    names: &[&str],
) -> Vec<Option<String>> {
    let out = m.container(m.top(), "/Sat/Out").unwrap();
    let mut scratch = m.scratch();
    m.unpack(out, data, &mut scratch)
        .unwrap_or_else(|e| panic!("{}", m.describe(&e)));
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    names
        .iter()
        .map(|n| {
            let s = m.parameter(m.top(), &format!("/Sat/{n}")).unwrap();
            store.get(s).map(|d| format!("{d:?}"))
        })
        .collect()
}

/// Decodes a packet of `Out` with the run-time codec.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `data`  - The packet.
/// * `names` - The parameters whose values to give.
///
/// # Returns
///
/// Each parameter's value, as Debug text.
fn unpack(m: &Mission, data: &[u8], names: &[&str]) -> Vec<String> {
    let out = m.container(m.top(), "/Sat/Out").unwrap();
    let mut scratch = m.scratch();
    m.unpack(out, data, &mut scratch)
        .unwrap_or_else(|e| panic!("{}", m.describe(&e)));
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    names
        .iter()
        .map(|n| {
            let s = m.parameter(m.top(), &format!("/Sat/{n}")).unwrap();
            format!("{:?}", store.get(s).unwrap())
        })
        .collect()
}

/// Encodes a packet of `Out` with the run-time codec.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `set` - Each parameter's name and value.
///
/// # Returns
///
/// The packet's bytes.
fn pack(m: &Mission, set: &[(&str, i64)]) -> Vec<u8> {
    let out = m.container(m.top(), "/Sat/Out").unwrap();
    let mut store = m.store();
    for (name, v) in set {
        let s = m.parameter(m.top(), &format!("/Sat/{name}")).unwrap();
        store.set(s, Datum::Int(*v as i128)).unwrap();
    }
    let mut buf = Buffer::with_capacity(16);
    m.pack(out, &store, &mut buf)
        .map(|b| b.to_vec())
        .unwrap_or_else(|e| panic!("{}", m.describe(&e)))
}

/// Gives the Debug text of integer values.
///
/// # Arguments
///
/// * `vs` - The values.
///
/// # Returns
///
/// Their Debug text, as [`unpack`] gives it.
fn ints(vs: &[i64]) -> Vec<String> {
    vs.iter()
        .map(|v| format!("{:?}", Datum::Int(*v as i128)))
        .collect()
}

#[test]
fn segments_in_order_make_up_the_container() {
    // The schema's annotation of ContainerSegmentRefEntryType: "the first
    // part of a container is first" (XTCE 1.3 schema, line 508). In's first 8
    // bits are A, the rest B.
    let text = doc(
        &(p("A") + &p("B")),
        &(seg(8, None) + &p("X") + &seg(8, None)),
    );
    let m = runtime(&text, "");
    let got = unpack(&m, &[0xa1, 7, 0xb2], &["A", "X", "B"]);
    assert_eq!(got, ints(&[0xa1, 7, 0xb2]));
    assert_eq!(
        pack(&m, &[("A", 0x11), ("B", 0x22), ("X", 0x33)]),
        [0x11, 0x33, 0x22]
    );
    let back = round_trip(&m, "/Sat/Out", false, &[1, 2, 3]).unwrap();
    assert_eq!(back, [1, 2, 3]);
    // The packet holds In's parameters, not raw segments.
    let mm = compile(&text);
    let names = xtce::local_names(&mm, xtce::node(&mm, "Out"));
    assert!(!names.iter().any(|n| n.contains("Segment")), "{names:?}");
}

#[test]
fn a_parameter_split_between_segments_is_assembled() {
    // In is W (16 bits) then A: the first segment holds W's top 12 bits,
    // the second W's low 4 bits and A.
    let text = doc(
        &(p("W") + &p("A")),
        &(seg(12, None)
            + &p("X")
            + &seg(12, None)
            + "<ParameterRefEntry \
           parameterRef=\"N\"/>"),
    );
    let m = runtime(&text, "");
    // 0xabc, then X = 0x5a, then 0xd and A = 0xef, then N = 0x99, bits
    // laid out: abc 5a def 99 -> bytes ab c5 ad ef 99.
    let data = [0xab, 0xc5, 0xad, 0xef, 0x99];
    let got = unpack(&m, &data, &["W", "X", "A", "N"]);
    assert_eq!(got, ints(&[0xabcd, 0x5a, 0xef, 0x99]));
    let set = [("W", 0xabcd), ("X", 0x5a), ("A", 0xef), ("N", 0x99)];
    assert_eq!(pack(&m, &set), data);
    assert_eq!(round_trip(&m, "/Sat/Out", false, &data).unwrap(), data);
}

#[test]
fn order_attributes_say_which_part_each_segment_is() {
    // The second segment in the packet is In's first part, holding A.
    // The schema makes an order at least 1.
    let text = doc(
        &(p("A") + &p("B")),
        &(seg(8, Some(2)) + &p("X") + &seg(8, Some(1))),
    );
    let m = runtime(&text, "");
    let got = unpack(&m, &[0xb2, 7, 0xa1], &["A", "X", "B"]);
    assert_eq!(got, ints(&[0xa1, 7, 0xb2]));
    assert_eq!(
        pack(&m, &[("A", 0x11), ("B", 0x22), ("X", 0x33)]),
        [0x22, 0x33, 0x11]
    );
    // A split parameter, its low part first in the packet.
    let text = doc(&p("W"), &(seg(8, Some(2)) + &seg(8, Some(1))));
    let m = runtime(&text, "");
    assert_eq!(unpack(&m, &[0xcd, 0xab], &["W"]), ints(&[0xabcd]));
    assert_eq!(pack(&m, &[("W", 0x1234)]), [0x34, 0x12]);
    // All or none must have an order.
    let text = doc(&(p("A") + &p("B")), &(seg(8, Some(2)) + &seg(8, None)));
    let got = xtce::invalid(&text);
    assert!(got.contains("whose order is missing or repeated"), "{got}");
}

#[test]
fn repeated_segments_make_up_the_container() {
    let rep = r#"<ContainerSegmentRefEntry containerRef="In" sizeInBits="8">
        <RepeatEntry><Count><FixedValue>2</FixedValue></Count></RepeatEntry>
        </ContainerSegmentRefEntry>"#;
    let text = doc(&(p("A") + &p("B")), &(p("X") + rep));
    let m = runtime(&text, "");
    let got = unpack(&m, &[7, 0xa1, 0xb2], &["A", "X", "B"]);
    assert_eq!(got, ints(&[0xa1, 7, 0xb2]));
    // With an Offset between the repeats, whose bits aren't In's: written
    // as zeros.
    let gap = r#"<ContainerSegmentRefEntry containerRef="In" sizeInBits="8">
        <RepeatEntry><Count><FixedValue>2</FixedValue></Count>
        <Offset><FixedValue>8</FixedValue></Offset></RepeatEntry>
        </ContainerSegmentRefEntry>"#;
    let text = doc(&(p("A") + &p("B")), gap);
    let m = runtime(&text, "");
    let got = unpack(&m, &[0xa1, 0xff, 0xb2], &["A", "B"]);
    assert_eq!(got, ints(&[0xa1, 0xb2]));
    assert_eq!(pack(&m, &[("A", 1), ("B", 2)]), [1, 0, 2]);
}

#[test]
fn a_container_extending_another_is_checked_once_read() {
    // In extends Base, whose A must be 1: checked when all of In is read.
    let text = mission(
        &format!(
            r#"{PARAMETERS}<ContainerSet>
              <SequenceContainer name="Base" abstract="true"><EntryList>
              {}</EntryList></SequenceContainer>
              <SequenceContainer name="In"><EntryList>{}</EntryList>
              <BaseContainer containerRef="Base"><RestrictionCriteria>
              <Comparison parameterRef="A" value="1"/></RestrictionCriteria>
              </BaseContainer></SequenceContainer>
              <SequenceContainer name="Out"><EntryList>{}</EntryList>
              </SequenceContainer></ContainerSet>"#,
            p("A"),
            p("B"),
            seg(8, None) + &p("X") + &seg(8, None)
        ),
        "",
    );
    let m = runtime(&text, "");
    let got = unpack(&m, &[1, 7, 0xb2], &["A", "X", "B"]);
    assert_eq!(got, ints(&[1, 7, 0xb2]));
    let out = m.container(m.top(), "/Sat/Out").unwrap();
    let mut scratch = m.scratch();
    assert!(m.unpack(out, &[2, 7, 0xb2], &mut scratch).is_err());
}

#[test]
fn a_command_puts_the_container_together_too() {
    let text = mission(
        &format!(
            r#"{PARAMETERS}<ContainerSet><SequenceContainer name="In">
              <EntryList>{}</EntryList></SequenceContainer></ContainerSet>"#,
            p("A") + &p("B")
        ),
        &format!(
            "<MetaCommandSet>{}</MetaCommandSet>",
            command(
                "Cmd",
                "",
                &(seg(8, None).replace("\"In\"", "\"/Sat/In\"")
                    + &seg(8, None).replace("\"In\"", "\"/Sat/In\""))
            )
        ),
    );
    let m = runtime(&text, "");
    assert_eq!(round_trip(&m, "/Sat/Cmd", true, &[5, 6]).unwrap(), [5, 6]);
    let mm = compile(&text);
    let names = xtce::local_names(&mm, xtce::node(&mm, "Cmd"));
    assert_eq!(names, ["A", "B"]);
}

#[test]
fn segments_of_part_of_a_container_are_fields_of_their_own() {
    // The rest of In is in another packet.
    let text = doc(&(p("A") + &p("B")), &(seg(8, None) + &p("X")));
    let m = compile(&text);
    let names = xtce::local_names(&m, xtce::node(&m, "Out"));
    assert!(names.contains(&"InSegment0"), "{names:?}");
}

#[test]
fn segments_with_more_bits_than_the_container_are_rejected() {
    // Ambiguous 20: which segment is left short.
    let text = doc(
        &(p("A") + &p("B") + &p("N")),
        &(seg(16, None) + &seg(16, None)),
    );
    let got = unsupported(&text);
    assert!(got.contains("(ambiguous 20)"), "{got}");
    assert!(got.contains("have 32 bits, more than its 24"), "{got}");
    assert!(
        got.contains("one of its other resolutions, first-bits, last-bits"),
        "{got}"
    );
    assert_rejected(&text, "container-segment-bits:reject");
    // More than one copy of it.
    let text = doc(&(p("A") + &p("B")), &seg(16, None).repeat(2));
    assert_unsupported(&text, "more than one copy of it");
}

/// The readings of ambiguous 20 for segments that add up to more than
/// their container: the last segment short, or the first.
const FIRST_BITS: &str = "container-segment-bits:first-bits";

/// The reading of ambiguous 20 that leaves the first segment short.
const LAST_BITS: &str = "container-segment-bits:last-bits";

#[test]
fn first_bits_leaves_the_last_segment_short() {
    // In is A, B and N, 24 bits, in two 16-bit segments around X: the
    // first holds A and B, the second only N, taking 8 bits of the packet.
    let text = doc(
        &(p("A") + &p("B") + &p("N")),
        &(seg(16, None) + &p("X") + &seg(16, None)),
    );
    let m = runtime(&text, FIRST_BITS);
    let data = [0xa1, 0xb2, 7, 0xc3];
    let got = unpack(&m, &data, &["A", "B", "X", "N"]);
    assert_eq!(got, ints(&[0xa1, 0xb2, 7, 0xc3]));
    let set = [("A", 0xa1), ("B", 0xb2), ("X", 7), ("N", 0xc3)];
    assert_eq!(pack(&m, &set), data);
    assert_eq!(round_trip(&m, "/Sat/Out", false, &data).unwrap(), data);
}

#[test]
fn last_bits_leaves_the_first_segment_short() {
    // The same, counted back from In's end: the first segment holds only
    // A, the second B and N.
    let text = doc(
        &(p("A") + &p("B") + &p("N")),
        &(seg(16, None) + &p("X") + &seg(16, None)),
    );
    let m = runtime(&text, LAST_BITS);
    let data = [0xa1, 7, 0xb2, 0xc3];
    let got = unpack(&m, &data, &["A", "B", "X", "N"]);
    assert_eq!(got, ints(&[0xa1, 0xb2, 7, 0xc3]));
    let set = [("A", 0xa1), ("B", 0xb2), ("X", 7), ("N", 0xc3)];
    assert_eq!(pack(&m, &set), data);
    assert_eq!(round_trip(&m, "/Sat/Out", false, &data).unwrap(), data);
}

#[test]
fn a_short_segment_follows_the_order_attributes() {
    // The second segment in the packet is In's first part. Under
    // first-bits it holds A and B and the first in the packet, the last
    // part, only N; under last-bits it holds only A, and the first in the
    // packet B and N.
    let text = doc(
        &(p("A") + &p("B") + &p("N")),
        &(seg(16, Some(2)) + &p("X") + &seg(16, Some(1))),
    );
    let set = [("A", 0xa1), ("B", 0xb2), ("X", 7), ("N", 0xc3)];
    for (flags, data) in [
        (FIRST_BITS, [0xc3, 7, 0xa1, 0xb2]),
        (LAST_BITS, [0xb2, 0xc3, 7, 0xa1]),
    ] {
        let m = runtime(&text, flags);
        let got = unpack(&m, &data, &["A", "B", "X", "N"]);
        assert_eq!(got, ints(&[0xa1, 0xb2, 7, 0xc3]), "{flags}");
        assert_eq!(pack(&m, &set), data, "{flags}");
    }
}

#[test]
fn a_parameter_split_by_a_short_segment_is_assembled() {
    // In is W then A, 24 bits, in a 12-bit and a 20-bit segment. Under
    // first-bits the second holds W's low 4 bits and A, 12 bits; under
    // last-bits the first holds W's top 4 bits, the second the rest.
    let text = doc(&(p("W") + &p("A")), &(seg(12, None) + &seg(20, None)));
    let data = [0xab, 0xcd, 0xef];
    for flags in [FIRST_BITS, LAST_BITS] {
        let m = runtime(&text, flags);
        let got = unpack(&m, &data, &["W", "A"]);
        assert_eq!(got, ints(&[0xabcd, 0xef]), "{flags}");
        assert_eq!(pack(&m, &[("W", 0xabcd), ("A", 0xef)]), data);
    }
    // With X between them the packets differ: abc 5a def under
    // first-bits, a 5a bcdef under last-bits.
    let text = doc(
        &(p("W") + &p("A")),
        &(seg(12, None) + &p("X") + &seg(20, None)),
    );
    for (flags, data) in [
        (FIRST_BITS, vec![0xab, 0xc5, 0xad, 0xef]),
        (LAST_BITS, vec![0xa5, 0xab, 0xcd, 0xef]),
    ] {
        let m = runtime(&text, flags);
        let got = unpack(&m, &data, &["W", "X", "A"]);
        assert_eq!(got, ints(&[0xabcd, 0x5a, 0xef]), "{flags}");
        let set = [("W", 0xabcd), ("X", 0x5a), ("A", 0xef)];
        assert_eq!(pack(&m, &set), data, "{flags}");
    }
}

#[test]
fn a_segment_cut_to_no_bits_holds_none_of_the_container() {
    // In is A and B, 16 bits, in three 8-bit segments, X before the last:
    // 8 bits too many, all of the short segment's, which is cut to no
    // bits (the user's decision, 2026-12-28). Under first-bits the last
    // holds none of In; under last-bits the first does.
    let text = doc(
        &(p("A") + &p("B")),
        &(seg(8, None) + &seg(8, None) + &p("X") + &seg(8, None)),
    );
    let set = [("A", 0xa1), ("B", 0xb2), ("X", 7)];
    for (flags, data) in
        [(FIRST_BITS, [0xa1, 0xb2, 7]), (LAST_BITS, [0xa1, 7, 0xb2])]
    {
        let m = runtime(&text, flags);
        let got = unpack(&m, &data, &["A", "B", "X"]);
        assert_eq!(got, ints(&[0xa1, 0xb2, 7]), "{flags}");
        assert_eq!(pack(&m, &set), data, "{flags}");
        assert_eq!(
            round_trip(&m, "/Sat/Out", false, &data).unwrap(),
            data,
            "{flags}"
        );
    }
    // Under reject, segments with more bits than their container are
    // refused, a segment cut to no bits among them.
    assert_rejected(&text, "container-segment-bits:reject");
}

/// The readings a repeated segment located from the end needs besides
/// container-segment-bits: three copies of a Count of 2, the last copy
/// ending at the location, and a gap the location may leave checked.
const REPEAT_LAST_COPY: &str = "repeat-count:count-extra,\
                                repeat-back-location:last-copy,\
                                unused-bits:must-be-zero";

/// The same under first-bits, with the first copy ending at the location.
const FIRST_COPY: &str = "container-segment-bits:first-bits,\
                          repeat-count:count-extra,\
                          repeat-back-location:first-copy,\
                          unused-bits:must-be-zero";

#[test]
fn a_repeated_segment_cut_to_no_bits_is_located_from_the_end() {
    // As the conformance suite's row 5 of the area containers has it: In
    // is 16 bits, and its 8-bit segment's Count of 2 gives three copies
    // under repeat-count:count-extra (contradictory 15), the third, or
    // the first, cut to no bits, so that In is read as under count-all.
    // Located from the packet's end, the copies take 16 bits there, not
    // three sizeInBits' 24.
    let rep = r#"<ContainerSegmentRefEntry containerRef="In" sizeInBits="8">
        <LocationInContainerInBits referenceLocation="containerEnd">
        <FixedValue>0</FixedValue></LocationInContainerInBits>
        <RepeatEntry><Count><FixedValue>2</FixedValue></Count></RepeatEntry>
        </ContainerSegmentRefEntry>"#;
    let text = doc(&(p("A") + &p("B")), &(p("X") + rep));
    let data = [7, 0xa1, 0xb2];
    let set = [("A", 0xa1), ("B", 0xb2), ("X", 7)];
    for flags in [FIRST_BITS, LAST_BITS] {
        let flags = format!("{flags},{REPEAT_LAST_COPY}");
        let m = runtime(&text, &flags);
        let got = unpack(&m, &data, &["A", "B", "X"]);
        assert_eq!(got, ints(&[0xa1, 0xb2, 7]), "{flags}");
        assert_eq!(pack(&m, &set), data, "{flags}");
    }
    // Under first-copy, which measures every copy as the same size, the
    // copy cut short is refused.
    let got = resolved(&text, FIRST_COPY).unwrap_err();
    assert!(
        got.contains("one of whose copies is left short, holding fewer bits"),
        "{got}"
    );
}

#[test]
fn segments_short_by_more_than_one_segment_are_refused() {
    // 40 bits for In's 24, 16 too many. Under first-bits the last
    // segment, 8 bits, would be cut to no bits and still leave 8 too
    // many; under last-bits the first, 16 bits, is cut to none.
    let text = doc(
        &(p("A") + &p("B") + &p("N")),
        &(seg(16, None) + &seg(16, None) + &seg(8, None)),
    );
    let got = resolved(&text, FIRST_BITS).unwrap_err();
    assert!(
        got.contains("16 bits more than it, more than its last segment has, 8"),
        "{got}"
    );
    resolved(&text, LAST_BITS).unwrap();
    // The other way round: under last-bits the first segment, 8 bits,
    // would be too few; under first-bits the last, 16, is cut to none.
    let text = doc(
        &(p("A") + &p("B") + &p("N")),
        &(seg(8, None) + &seg(16, None) + &seg(16, None)),
    );
    let got = resolved(&text, LAST_BITS).unwrap_err();
    assert!(
        got.contains(
            "16 bits more than it, more than its first segment has, 8"
        ),
        "{got}"
    );
    resolved(&text, FIRST_BITS).unwrap();
}

#[test]
fn segments_that_cannot_be_put_together_are_refused() {
    let both = p("A") + &p("B");
    // An IncludeCondition on one segment and not the other, or different
    // ones on the two: tcs-xtce doesn't yet put such segments together.
    let differ = "their IncludeConditions aren't all the same";
    let text = doc(&both, &(p("X") + &seg(8, None) + &cond_seg(8, "X")));
    assert_unsupported(&text, differ);
    let text = doc(
        &both,
        &(p("X") + &p("N") + &cond_seg(8, "X") + &cond_seg(8, "N")),
    );
    assert_unsupported(&text, differ);
    // A container whose size varies.
    let vary = r#"<ParameterRefEntry parameterRef="A"><RepeatEntry><Count>
        <DynamicValue><ParameterInstanceRef parameterRef="N"/>
        </DynamicValue></Count></RepeatEntry></ParameterRefEntry>"#;
    let text = doc(&(p("N") + vary), &(seg(8, None) + &seg(8, None)));
    assert_unsupported(&text, "whose size is known only when it is decoded");
    // Repeated as a value says.
    let dyn_rep = r#"<ContainerSegmentRefEntry containerRef="In"
        sizeInBits="8"><RepeatEntry><Count><DynamicValue>
        <ParameterInstanceRef parameterRef="X"/></DynamicValue></Count>
        </RepeatEntry></ContainerSegmentRefEntry>"#;
    let text = doc(&both, &(p("X") + dyn_rep));
    assert_unsupported(&text, "repeated as many times as a value says");
    // A parameter of more than 64 bits split between segments.
    let text = doc(&p("Big"), &(seg(36, None) + &seg(36, None)));
    assert_unsupported(&text, "parameter Big of container /Sat/In, 72 bits");
    // An entry placed with LocationInContainerInBits.
    let placed = r#"<ParameterRefEntry parameterRef="B">
        <LocationInContainerInBits referenceLocation="previousEntry">
        <FixedValue>8</FixedValue></LocationInContainerInBits>
        </ParameterRefEntry>"#;
    let text = doc(&(p("A") + placed), &(seg(12, None) + &seg(12, None)));
    assert_unsupported(&text, "LocationInContainerInBits");
}

#[test]
fn a_segment_of_its_own_container_is_a_loop() {
    let text = doc(&p("A"), &(p("B") + &seg(8, None)))
        .replace(r#"containerRef="In""#, r#"containerRef="Out""#);
    xtce::assert_loop(&text, "container includes itself, a loop");
}

#[test]
fn segments_sharing_one_condition_make_up_the_container() {
    // Every segment of In has the same IncludeCondition: In is put back
    // together under it, there when X is 1 and absent otherwise.
    let text = doc(
        &(p("A") + &p("B")),
        &(p("X") + &cond_seg(8, "X") + &p("N") + &cond_seg(8, "X")),
    );
    let m = runtime(&text, "");
    let names = ["X", "A", "N", "B"];
    let got = unpack_some(&m, &[1, 0xa1, 7, 0xb2], &names);
    let want: Vec<Option<String>> =
        ints(&[1, 0xa1, 7, 0xb2]).into_iter().map(Some).collect();
    assert_eq!(got, want);
    let got = unpack_some(&m, &[0, 7], &names);
    let want = [
        Some(ints(&[0])[0].clone()),
        None,
        Some(ints(&[7])[0].clone()),
        None,
    ];
    assert_eq!(got, want);
    for data in [&[1, 0xa1, 7, 0xb2][..], &[0, 7]] {
        let back = round_trip(&m, "/Sat/Out", false, data).unwrap();
        assert_eq!(back, data);
    }
    // The packet holds In's parameters, not raw segments.
    let mm = compile(&text);
    let names = xtce::local_names(&mm, xtce::node(&mm, "Out"));
    assert!(!names.iter().any(|n| n.contains("Segment")), "{names:?}");
}

#[test]
fn one_segment_under_a_condition_is_the_whole_container() {
    // A single 16-bit segment holds all of In, under its condition.
    let text = doc(&(p("A") + &p("B")), &(p("X") + &cond_seg(16, "X")));
    let m = runtime(&text, "");
    let got = unpack_some(&m, &[1, 0xa1, 0xb2], &["A", "B"]);
    let want: Vec<Option<String>> =
        ints(&[0xa1, 0xb2]).into_iter().map(Some).collect();
    assert_eq!(got, want);
    assert_eq!(unpack_some(&m, &[0], &["A", "B"]), [None, None]);
    let back = round_trip(&m, "/Sat/Out", false, &[1, 5, 6]).unwrap();
    assert_eq!(back, [1, 5, 6]);
}

#[test]
fn a_shared_condition_reading_a_value_between_segments_is_refused() {
    // X is read again between the segments, so that the condition they
    // share may hold for one and not the other.
    let text = doc(
        &(p("A") + &p("B")),
        &(p("X") + &cond_seg(8, "X") + &p("X") + &cond_seg(8, "X")),
    );
    let got = resolved(&text, "instance-zero:last").unwrap_err();
    assert!(
        got.contains(
            "the segments of container /Sat/In share an IncludeCondition \
             that reads X, which is read after the first of them"
        ),
        "{got}"
    );
}

#[test]
fn a_command_puts_the_container_together_under_one_condition_too() {
    // Both segments of In have the IncludeCondition that argument N is 1.
    let cond_seg = r#"<ContainerSegmentRefEntry containerRef="/Sat/In"
        sizeInBits="8"><IncludeCondition><Comparison value="1">
        <ArgumentInstanceRef argumentRef="N"/></Comparison>
        </IncludeCondition></ContainerSegmentRefEntry>"#;
    let text = mission(
        &format!(
            r#"{PARAMETERS}<ContainerSet><SequenceContainer name="In">
              <EntryList>{}</EntryList></SequenceContainer></ContainerSet>"#,
            p("A") + &p("B")
        ),
        &format!(
            r#"<ArgumentTypeSet><IntegerArgumentType name="AU8"
              signed="false"><IntegerDataEncoding sizeInBits="8"/>
              </IntegerArgumentType></ArgumentTypeSet>
              <MetaCommandSet>{}</MetaCommandSet>"#,
            command(
                "Cmd",
                r#"<Argument name="N" argumentTypeRef="AU8"/>"#,
                &(r#"<ArgumentRefEntry argumentRef="N"/>"#.to_string()
                    + cond_seg
                    + cond_seg)
            )
        ),
    );
    let m = runtime(&text, "");
    let back = round_trip(&m, "/Sat/Cmd", true, &[1, 5, 6]).unwrap();
    assert_eq!(back, [1, 5, 6]);
    assert_eq!(round_trip(&m, "/Sat/Cmd", true, &[0]).unwrap(), [0]);
}
