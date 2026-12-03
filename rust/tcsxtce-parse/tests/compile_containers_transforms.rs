//! Tests of how the parser compiles transform algorithms on binary values
//! and containers, and what its Yamcs dialect changes. Ported from the
//! TransformTests and YamcsDialectTests of the Python parser's
//! `python/tests/compiler/test_compile.py`.

mod xtce;

use tcsxtce_parse::dump::Shared;
use tcsxtce_parse::model::{
    Encoding, Hook, Item, Mission, PathStep, Transform, XformEnc,
};
use xtce::{
    agg, assert_unsupported, compile, criterion, field, first, int, kind,
    local_names, mission, node,
};

// --- documents ----------------------------------------------------------

/// Builds telemetry with a transformed binary.
///
/// A U8 A, a binary B transformed by F and T, and a container P.
///
/// # Arguments
///
/// * `encoding` - P's BinaryEncoding element, or nothing for none.
/// * `entries`  - The XML of P's entries.
/// * `bits`     - B's size on the wire, in bits.
///
/// # Returns
///
/// The XTCE document.
fn transform_mission(encoding: &str, entries: &str, bits: i64) -> String {
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <BinaryParameterType name="Blob"><BinaryDataEncoding>
            <SizeInBits><FixedValue>{bits}</FixedValue></SizeInBits>
            <FromBinaryTransformAlgorithm name="F"/>
            <ToBinaryTransformAlgorithm name="T"/>
          </BinaryDataEncoding></BinaryParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="A" parameterTypeRef="U8"/>
          <Parameter name="B" parameterTypeRef="Blob"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P">{encoding}<EntryList>{entries}
          </EntryList></SequenceContainer>
        </ContainerSet>"#
        ),
        "",
    )
}

/// Builds transform_mission with P's entries and no encoding of its own.
fn plain_mission(entries: &str) -> String {
    transform_mission("", entries, 32)
}

/// Builds transform_mission with P transformed by Unzip and Zip.
///
/// # Arguments
///
/// * `inner`   - More of P's BinaryEncoding, before the transforms.
/// * `entries` - The XML of P's entries.
///
/// # Returns
///
/// The XTCE document.
fn zipped_mission(inner: &str, entries: &str) -> String {
    transform_mission(
        &format!("<BinaryEncoding>{inner}{TRANSFORMS}</BinaryEncoding>"),
        entries,
        32,
    )
}

/// A container's decoding and encoding transform algorithms.
const TRANSFORMS: &str = "<FromBinaryTransformAlgorithm name='Unzip'/>\
                          <ToBinaryTransformAlgorithm name='Zip'/>";

/// B, then A.
const B_A: &str = concat!(
    r#"<ParameterRefEntry parameterRef="B"/>"#,
    r#"<ParameterRefEntry parameterRef="A"/>"#
);

/// A.
const A: &str = r#"<ParameterRefEntry parameterRef="A"/>"#;

/// Puts tcs-xtce.dialect on a document's first SpaceSystem.
///
/// # Arguments
///
/// * `text`  - The XTCE document.
/// * `value` - The dialect.
///
/// # Returns
///
/// `text` with the ancillary data added.
fn dialect(text: &str, value: &str) -> String {
    let at = text.find('>').unwrap() + 1;
    text[..at].to_string()
        + "<AncillaryDataSet><AncillaryData "
        + &format!(r#"name="tcs-xtce.dialect">{value}</AncillaryData>"#)
        + "</AncillaryDataSet>"
        + &text[at..]
}

/// Adds a container Q of A, transformed, before container P.
///
/// # Arguments
///
/// * `text` - The XTCE document, from transform_mission.
/// * `size` - The XML of Q's size, inside its BinaryEncoding.
///
/// # Returns
///
/// `text` with Q added.
fn with_q_sized(text: &str, size: &str) -> String {
    text.replace(
        r#"<SequenceContainer name="P">"#,
        &(format!(r#"<SequenceContainer name="Q"><BinaryEncoding>{size}"#)
            + TRANSFORMS
            + "</BinaryEncoding><EntryList>"
            + A
            + "</EntryList></SequenceContainer>"
            + r#"<SequenceContainer name="P">"#),
    )
}

/// Adds a container Q of A, transformed and 16 bits, before container P.
fn with_q(text: &str) -> String {
    with_q_sized(text, "<SizeInBits><FixedValue>16</FixedValue></SizeInBits>")
}

/// A, then Q repeated A times.
const REPEAT: &str = concat!(
    r#"<ParameterRefEntry parameterRef="A"/>"#,
    r#"<ContainerRefEntry containerRef="Q"><RepeatEntry><Count>"#,
    r#"<DynamicValue><ParameterInstanceRef parameterRef="A"/>"#,
    "</DynamicValue></Count></RepeatEntry></ContainerRefEntry>"
);

/// A sum8 checksum of P in A.
const SUM: &str = concat!(
    r#"<ErrorDetectCorrect><Checksum name="sum8" parameterRef="A"/>"#,
    "</ErrorDetectCorrect>"
);

/// Adds parameter L, a length field of the bytes after it.
///
/// # Arguments
///
/// * `text` - The XTCE document, from transform_mission.
///
/// # Returns
///
/// `text` with L added.
fn with_length(text: &str) -> String {
    let a = r#"<Parameter name="A" parameterTypeRef="U8"/>"#;
    text.replace(
        a,
        &(a.to_string()
            + r#"<Parameter name="L" parameterTypeRef="U8">"#
            + "<AncillaryDataSet><AncillaryData "
            + r#"name="tcs-xtce.length">0</AncillaryData>"#
            + "</AncillaryDataSet></Parameter>"),
    )
}

/// L, then A.
const L_A: &str = concat!(
    r#"<ParameterRefEntry parameterRef="L"/>"#,
    r#"<ParameterRefEntry parameterRef="A"/>"#
);

/// C.
const C: &str = r#"<ParameterRefEntry parameterRef="C"/>"#;

/// Builds P with a check of its own on A, which is in Q, transformed and 2
/// bytes on the wire, after `entries`.
///
/// # Arguments
///
/// * `edc`     - P's ErrorDetectCorrect element.
/// * `entries` - The XML of P's entries before Q.
/// * `after`   - The XML of P's entries after Q.
///
/// # Returns
///
/// The XTCE document, with U8 parameter C and length field L.
fn outside_check(edc: &str, entries: &str, after: &str) -> String {
    let p = transform_mission(
        &format!("<BinaryEncoding>{edc}</BinaryEncoding>"),
        &(entries.to_string()
            + r#"<ContainerRefEntry containerRef="Q"/>"#
            + after),
        32,
    );
    with_length(&with_q(&p)).replace(
        r#"<Parameter name="L""#,
        r#"<Parameter name="C" parameterTypeRef="U8"/><Parameter name="L""#,
    )
}

/// Builds a sum8 checksum of A over P up to some bits before its end.
fn sum_end(bits: i64) -> String {
    r#"<ErrorDetectCorrect><Checksum name="sum8" parameterRef="A" "#.to_string()
        + &format!(r#"reference="end" bitsFromReference="{bits}"/>"#)
        + "</ErrorDetectCorrect>"
}

/// Builds a sum8 checksum of A over P from some bits after its start.
fn sum_from(bits: i64) -> String {
    r#"<ErrorDetectCorrect><Checksum name="sum8" parameterRef="A" "#.to_string()
        + &format!(r#"bitsFromReference="{bits}"/></ErrorDetectCorrect>"#)
}

// --- the model ----------------------------------------------------------

/// Gives the transformed encoding of the type of a value item.
///
/// # Arguments
///
/// * `m`  - The mission.
/// * `it` - The item.
///
/// # Returns
///
/// The encoding.
///
/// # Panics
///
/// If the item isn't a Value of a transformed type.
fn xform<'r>(m: &'r Mission, it: &Item) -> &'r XformEnc {
    let Item::Value(v) = it else {
        panic!("{} is not a Value", kind(it))
    };
    match &v.local.get(&m.recs).vt().enc {
        Encoding::Xform(e) => e,
        e => panic!("{e:?} is not transformed"),
    }
}

/// Gives a transform item's Transform.
///
/// # Arguments
///
/// * `m`  - The mission.
/// * `it` - The item.
///
/// # Returns
///
/// The Transform.
///
/// # Panics
///
/// If it isn't one.
fn transform<'r>(m: &'r Mission, it: &Item) -> &'r Transform {
    match it {
        Item::Transform(t) => t.get(&m.recs),
        it => panic!("{} is not a Transform", kind(it)),
    }
}

/// Gives a hook's name, if there is one.
fn hook_name<'r>(m: &'r Mission, h: &Option<Shared<Hook>>) -> Option<&'r str> {
    h.map(|h| h.get(&m.recs).name.as_str())
}

/// Gives a hook's kind.
///
/// # Panics
///
/// If there is no hook.
fn hook_kind<'r>(m: &'r Mission, h: &Option<Shared<Hook>>) -> &'r str {
    h.expect("a hook").get(&m.recs).kind.as_str()
}

/// Gives, as Python's tuple, a transform's raw size, capacity and hooks.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `x` - The transformed encoding.
///
/// # Returns
///
/// Its raw bytes, capacity, decoding and encoding hooks' names.
fn summary<'r>(
    m: &'r Mission,
    x: &XformEnc,
) -> (Option<i64>, i64, Option<&'r str>, Option<&'r str>) {
    (
        x.raw,
        x.cap,
        hook_name(m, &x.decode),
        hook_name(m, &x.encode),
    )
}

/// Gives the element type of the array value that is P's last item.
///
/// # Arguments
///
/// * `m` - The mission.
///
/// # Returns
///
/// The element type.
///
/// # Panics
///
/// If its last item isn't a Value of an array.
fn last_copy(m: &Mission) -> &tcsxtce_parse::model::VType {
    let p = node(m, "P");
    let Some(Item::Value(v)) = p.items.last() else {
        panic!("P doesn't end with a Value")
    };
    v.local.get(&m.recs).vt().elem()
}

// --- TransformTests -----------------------------------------------------

#[test]
fn binary_value() {
    let m = compile(&plain_mission(B_A));
    let n = first(&m);
    let e = xform(&m, &n.items[0]);
    assert_eq!(
        (
            e.raw,
            hook_name(&m, &e.decode),
            hook_name(&m, &e.encode),
            e.time
        ),
        (Some(4), Some("F"), Some("T"), false)
    );
    assert_eq!(
        (hook_kind(&m, &e.decode), hook_kind(&m, &e.encode)),
        ("binary_from", "binary_to")
    );
    assert_eq!(local_names(&m, n), ["B", "A"]);
}

#[test]
fn rest_of_packet() {
    // A size of -1 offers the decoding transform the rest of the packet:
    // in the standard reading, nothing may follow.
    assert_unsupported(
        &transform_mission("", B_A, -1),
        "B takes the rest of the packet but is not last",
    );
    let m = compile(&transform_mission(
        "",
        r#"<ParameterRefEntry parameterRef="B"/>"#,
        -1,
    ));
    let e = xform(&m, &first(&m).items[0]);
    assert_eq!((e.raw, e.sized), (None, false));
}

#[test]
fn yamcs_sized() {
    // In the Yamcs dialect the decoding transform says how much of the
    // rest it takes, so entries may follow.
    let m = compile(&dialect(&transform_mission("", B_A, -1), "yamcs"));
    let n = first(&m);
    let e = xform(&m, &n.items[0]);
    assert_eq!((e.raw, e.sized), (None, true));
    assert_eq!(local_names(&m, n), ["B", "A"]);
}

#[test]
fn dialects() {
    assert_unsupported(
        &dialect(&plain_mission(B_A), "xtce"),
        "tcs-xtce.dialect 'xtce' is not one of yamcs",
    );
    let sub = dialect(r#"<SpaceSystem name="Sub"></SpaceSystem>"#, "yamcs");
    assert_unsupported(
        &mission("", "").replace("</SpaceSystem>", &(sub + "</SpaceSystem>")),
        "is only read on a document's root SpaceSystem",
    );
}

#[test]
fn transformed_time() {
    let text = mission(
        r#"
            <ParameterTypeSet>
              <AbsoluteTimeParameterType name="Stamp"><Encoding>
                <BinaryDataEncoding>
                  <SizeInBits><FixedValue>32</FixedValue></SizeInBits>
                  <FromBinaryTransformAlgorithm name="MsFrom"/>
                  <ToBinaryTransformAlgorithm name="MsTo"/>
                </BinaryDataEncoding></Encoding>
                <ReferenceTime><Epoch>TAI</Epoch></ReferenceTime>
              </AbsoluteTimeParameterType>
            </ParameterTypeSet>
            <ParameterSet>
              <Parameter name="T" parameterTypeRef="Stamp"/>
            </ParameterSet>
            <ContainerSet>
              <SequenceContainer name="P"><EntryList>
                <ParameterRefEntry parameterRef="T"/>
              </EntryList></SequenceContainer>
            </ContainerSet>"#,
        "",
    );
    let m = compile(&text);
    let it = &first(&m).items[0];
    let e = xform(&m, it);
    let Item::Value(v) = it else { unreachable!() };
    assert_eq!(v.local.get(&m.recs).vt().kind, "float");
    assert_eq!((e.raw, e.time), (Some(4), true));
    assert_eq!(
        (hook_kind(&m, &e.decode), hook_kind(&m, &e.encode)),
        ("time_from", "time_to")
    );
}

#[test]
fn transformed_container() {
    let m = compile(&zipped_mission("", A));
    let n = first(&m);
    assert_eq!(n.items.len(), 1);
    let t = transform(&m, &n.items[0]);
    assert_eq!(
        (t.raw, t.cap, hook_name(&m, &t.decode)),
        (None, 1, Some("Unzip"))
    );
    assert_eq!(local_names(&m, n), ["A"]);
}

#[test]
fn one_way() {
    // Decoding works, and encoding fails with NotInvertible.
    let one_way = TRANSFORMS.split("<To").next().unwrap();
    let m = compile(&transform_mission(
        &format!("<BinaryEncoding>{one_way}</BinaryEncoding>"),
        A,
        32,
    ));
    let t = transform(&m, &first(&m).items[0]);
    assert_eq!(
        (hook_name(&m, &t.decode), hook_name(&m, &t.encode)),
        (Some("Unzip"), None)
    );
}

#[test]
fn conditional_transformed_value() {
    // A transformed value may be optional.
    let m = compile(&plain_mission(
        &(A.to_string()
            + r#"<ParameterRefEntry parameterRef="B"><IncludeCondition>"#
            + r#"<Comparison parameterRef="A" value="1"/>"#
            + "</IncludeCondition></ParameterRefEntry>"),
    ));
    assert!(field(&m, 1).optional);
}

#[test]
fn conditional_transformed_container() {
    // So may a transformed container.
    let text = with_q(&plain_mission(
        &(A.to_string()
            + r#"<ContainerRefEntry containerRef="Q"><IncludeCondition>"#
            + r#"<Comparison parameterRef="A" value="1"/>"#
            + "</IncludeCondition></ContainerRefEntry>"),
    ));
    let m = compile(&text);
    let p = node(&m, "P");
    match p.items.last() {
        Some(Item::Cond(c)) => {
            assert_eq!(kind(c.items.last().unwrap()), "Transform")
        }
        it => panic!("{it:?} is not a Cond"),
    }
    assert!(p.fields[1].1.get(&m.recs).optional);
}

#[test]
fn transformed_repeated_container() {
    // Each copy is transformed: 2 bytes on the wire, from which A is read.
    let m = compile(&with_q(&plain_mission(REPEAT)));
    let copy = last_copy(&m);
    let x = agg(copy).transform.as_ref().expect("a transform");
    assert_eq!(summary(&m, x), (Some(2), 1, Some("Unzip"), Some("Zip")));
    let names: Vec<_> = agg(copy).members.iter().map(|x| &x.name).collect();
    assert_eq!(names, ["A"]);
}

#[test]
fn included_in_a_repeated_container() {
    // R, repeated, holds B and then Q: each copy has Q as a member,
    // transformed as a repeated Q would be.
    let text = with_q(&plain_mission(&REPEAT.replace(r#""Q""#, r#""R""#)))
        .replace(
            r#"<SequenceContainer name="P">"#,
            &(r#"<SequenceContainer name="R"><EntryList>"#.to_string()
                + r#"<ParameterRefEntry parameterRef="B"/>"#
                + r#"<ContainerRefEntry containerRef="Q"/>"#
                + "</EntryList></SequenceContainer>"
                + r#"<SequenceContainer name="P">"#),
        );
    let m = compile(&text);
    let copy = last_copy(&m);
    let names: Vec<_> = agg(copy).members.iter().map(|x| &x.name).collect();
    assert_eq!(names, ["B", "Q"]);
    let q = &agg(copy).members[1].vtype;
    let x = agg(q).transform.as_ref().expect("a transform");
    assert_eq!(summary(&m, x), (Some(2), 1, Some("Unzip"), Some("Zip")));
    let names: Vec<_> = agg(q).members.iter().map(|x| &x.name).collect();
    assert_eq!(names, ["A"]);
}

#[test]
fn check_covers_the_bytes_before_the_transform() {
    // The check is verified at the end of the transformed items, which
    // are the bytes before the transform, not with the packet's.
    let m = compile(&zipped_mission(SUM, A));
    let n = first(&m);
    let t = transform(&m, &n.items[0]);
    assert_eq!(kind(t.items.last().unwrap()), "Verify");
    assert!(n.checks.is_empty());
}

#[test]
fn entry_from_the_end_of_its_bytes() {
    let at_end = r#"<ParameterRefEntry parameterRef="A">"#.to_string()
        + r#"<LocationInContainerInBits referenceLocation="containerEnd">"#
        + "<FixedValue>8</FixedValue></LocationInContainerInBits>"
        + "</ParameterRefEntry>";
    let m = compile(&zipped_mission("", &at_end));
    let t = transform(&m, &first(&m).items[0]);
    let kinds: Vec<_> = t.items.iter().map(kind).collect();
    assert_eq!(kinds, ["Mark", "TailSeek", "Value", "TailPad"]);
}

#[test]
fn length_field_counts_the_bytes_before_the_transform() {
    // L, in a transformed packet, is its Transform's, not the packet's.
    let m = compile(&with_length(&zipped_mission("", L_A)));
    let n = first(&m);
    assert_eq!(n.items.len(), 1);
    let t = transform(&m, &n.items[0]);
    assert_eq!(t.length.expect("a length").get(&m.recs).name, "L");
    assert!(m.nodes[0].length_field(&m.recs).is_none());
}

#[test]
fn included_length_field_measures_the_bytes_before() {
    // L, in included container Q, measures Q inside its Transform.
    let text = with_length(&with_q(&plain_mission(
        r#"<ContainerRefEntry containerRef="Q"/>"#,
    )))
    .replacen(
        &format!("<EntryList>{A}"),
        &format!("<EntryList>{L_A}"),
        1,
    );
    let m = compile(&text);
    let p = node(&m, "P");
    let t = p
        .items
        .iter()
        .find(|it| matches!(it, Item::Transform(_)))
        .map(|it| transform(&m, it))
        .expect("a Transform");
    assert!(t.length.is_none());
    match t.items.last() {
        Some(Item::LengthEnd(e)) => {
            assert_eq!(e.local.get(&m.recs).name, "L")
        }
        it => panic!("{it:?} is not a LengthEnd"),
    }
    let p = m.nodes.iter().find(|n| n.get(&m.recs).name == "P").unwrap();
    assert!(p.length_field(&m.recs).is_none());
}

#[test]
fn two_length_fields_in_transformed_data() {
    let text = with_length(&zipped_mission(
        "",
        &(L_A.to_string() + r#"<ParameterRefEntry parameterRef="L"/>"#),
    ));
    assert_unsupported(
        &text,
        "more than one packet length field in a container with transform \
         algorithms",
    );
}

#[test]
fn outside_check_of_a_field_inside() {
    // P's check covers its bytes up to Q, which holds A: Q's transform
    // computes it first, from a Mark where Q starts on the wire.
    for edc in [SUM.to_string(), sum_end(16), sum_end(24)] {
        let m = compile(&outside_check(&edc, C, ""));
        let p = node(&m, "P");
        assert_eq!(p.checks.len(), 1, "{edc}");
        let c = p.checks[0];
        let check = c.get(&m.recs);
        let [.., Item::Mark(mark), t] = p.items.as_slice() else {
            panic!("{edc}: P doesn't end with a Mark and an item")
        };
        let t = transform(&m, t);
        assert_eq!(Some(mark.id), check.stop, "{edc}");
        assert_eq!(t.patches.len(), 1, "{edc}");
        assert!(t.patches[0].same(&c), "{edc}");
        let back = if edc.contains("24") { 8 } else { 0 };
        assert_eq!(check.stop_back, back, "{edc}");
    }
}

#[test]
fn check_of_bits_after_transformed_data() {
    // P's check skips C and Q, which holds A, and covers the C after them:
    // Q keeps its bytes before the transform, and the check puts A in them
    // once P is written. Room for them, and for what the transform makes
    // of them, comes after the packet.
    let m = compile(&outside_check(&sum_from(24), C, C));
    let p = node(&m, "P");
    assert_eq!(p.checks.len(), 1);
    let c = p.checks[0].get(&m.recs);
    let t = c.late.expect("a late transform").get(&m.recs);
    assert!(t.keeps);
    assert_eq!(c.stop, None);
    assert!(t.patches.is_empty());
    assert_eq!(p.max_bytes, 4 + t.cap + t.out_cap);
}

#[test]
fn outside_check_rejected() {
    let l = r#"<ParameterRefEntry parameterRef="L"/>"#;
    for (edc, entries, why) in [
        (sum_end(8), C, "which run into it"),
        (
            SUM.to_string(),
            l,
            "among them L, which encoding fills in after the transform",
        ),
        // Past C and into Q.
        (sum_from(16), C, "which run into it"),
    ] {
        assert_unsupported(
            &outside_check(&edc, entries, ""),
            &format!(
                "checksum field A is in transformed data, but its check \
                 covers bytes outside it, {why}"
            ),
        );
    }
}

#[test]
fn transformed_repeated_container_needs_a_size() {
    assert_unsupported(
        &with_q_sized(&plain_mission(REPEAT), ""),
        "repeated container /Sat/Q has transform algorithms and no \
         SizeInBits of whole bytes",
    );
}

// --- YamcsDialectTests --------------------------------------------------

/// P, of N copies of E, each a length L and that many bytes of data D.
const REPEATED: &str = r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <BinaryParameterType name="Data"><BinaryDataEncoding><SizeInBits>
            <DynamicValue><ParameterInstanceRef parameterRef="L"/>
            <LinearAdjustment slope="8"/></DynamicValue>
          </SizeInBits></BinaryDataEncoding></BinaryParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="N" parameterTypeRef="U8"/>
          <Parameter name="L" parameterTypeRef="U8"/>
          <Parameter name="D" parameterTypeRef="Data"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="E"><EntryList>
            <ParameterRefEntry parameterRef="L"/>
            <ParameterRefEntry parameterRef="D"/>
          </EntryList></SequenceContainer>
          <SequenceContainer name="P"><EntryList>
            <ParameterRefEntry parameterRef="N"/>
            <ContainerRefEntry containerRef="E"><RepeatEntry><Count>
              <DynamicValue><ParameterInstanceRef parameterRef="N"/>
              </DynamicValue></Count></RepeatEntry></ContainerRefEntry>
          </EntryList></SequenceContainer>
        </ContainerSet>"#;

#[test]
fn size_from_an_entry_of_each_copy() {
    let m = compile(&mission(REPEATED, ""));
    let p = node(&m, "P");
    let copy = p.fields.last().unwrap().1.get(&m.recs).vt().elem();
    let d = agg(copy).members[1]
        .vtype
        .dyn_size()
        .expect("a dynamic size");
    assert_eq!((d.member.as_deref(), d.max), (Some("l"), 255));
}

/// P, of a string S whose size Yamcs is told to ignore.
const LABEL: &str = r#"
        <ParameterTypeSet>
          <StringParameterType name="Label"><StringDataEncoding>
            <Variable maxSizeInBits="64"><DynamicValue>
              <ParameterInstanceRef parameterRef="_yamcs_ignore"/>
            </DynamicValue><LeadingSize sizeInBitsOfSizeTag="8"/>
            </Variable></StringDataEncoding></StringParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="S" parameterTypeRef="Label"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P"><EntryList>
            <ParameterRefEntry parameterRef="S"/>
          </EntryList></SequenceContainer>
        </ContainerSet>"#;

#[test]
fn yamcs_ignore() {
    let text = mission(LABEL, "");
    assert_unsupported(&text, "unresolved parameter reference '_yamcs_ignore'");
    let m = compile(&dialect(&text, "yamcs"));
    match &field(&m, 0).vt().enc {
        Encoding::String(e) => {
            assert!(e.dyn_.is_none());
            assert_eq!(e.size_tag_bits, Some(8));
        }
        e => panic!("{e:?} is not a string"),
    }
}

/// P, derived from Base, chosen by a member of Base's aggregate Hdr
/// written after a slash.
const SLASH: &str = r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <AggregateParameterType name="H"><MemberList>
            <Member name="V" typeRef="U8"/><Member name="A" typeRef="U8"/>
          </MemberList></AggregateParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="Hdr" parameterTypeRef="H"/>
          <Parameter name="X" parameterTypeRef="U8"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="Base" abstract="true"><EntryList>
            <ParameterRefEntry parameterRef="Hdr"/>
          </EntryList></SequenceContainer>
          <SequenceContainer name="P"><EntryList>
            <ParameterRefEntry parameterRef="X"/></EntryList>
            <BaseContainer containerRef="Base"><RestrictionCriteria>
              <Comparison parameterRef="Hdr/A" value="5"/>
            </RestrictionCriteria></BaseContainer></SequenceContainer>
        </ContainerSet>"#;

#[test]
fn member_after_slash() {
    let text = mission(SLASH, "");
    assert_unsupported(&text, "unresolved parameter reference 'Hdr/A'");
    let m = compile(&dialect(&text, "yamcs"));
    let c = criterion(&node(&m, "P").criteria[0], &m);
    assert_eq!(c.text, "/Sat/Hdr.A == 5");
    assert_eq!(c.path, [PathStep::Field("a".to_string())]);
    assert_eq!(c.value, Some(int(5)));
}

/// Builds commanding with command C of an embedded command T, then Y.
///
/// # Returns
///
/// The XTCE document.
fn embedded() -> String {
    mission(
        "",
        &(r#"
        <ArgumentTypeSet>
          <BinaryArgumentType name="Tc"><AncillaryDataSet>
            <AncillaryData name="Yamcs:EmbeddedTc"/></AncillaryDataSet>
            <BinaryDataEncoding><SizeInBits><FixedValue>-1</FixedValue>
            </SizeInBits></BinaryDataEncoding></BinaryArgumentType>
          <IntegerArgumentType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
        </ArgumentTypeSet>
        <MetaCommandSet>"#
            .to_string()
            + &xtce::command(
                "C",
                concat!(
                    r#"<Argument name="T" argumentTypeRef="Tc"/>"#,
                    r#"<Argument name="Y" argumentTypeRef="U8"/>"#
                ),
                concat!(
                    r#"<ArgumentRefEntry argumentRef="T"/>"#,
                    r#"<ArgumentRefEntry argumentRef="Y"/>"#
                ),
            )
            + "</MetaCommandSet>"),
    )
}

#[test]
fn embedded_tc() {
    // Standard XTCE: T takes the rest of the packet but Y.
    let m = compile(&embedded());
    match &field(&m, 0).vt().enc {
        Encoding::Binary(e) => {
            assert_eq!((e.embedded, e.rest, e.tail), (false, true, 8))
        }
        e => panic!("{e:?} is not binary"),
    }
    let m = compile(&dialect(&embedded(), "yamcs"));
    match &field(&m, 0).vt().enc {
        Encoding::Binary(e) => {
            assert_eq!((e.embedded, e.rest, e.bits), (true, false, 8 * 65536))
        }
        e => panic!("{e:?} is not binary"),
    }
}
