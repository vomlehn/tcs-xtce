//! Tests of how the parser compiles transform algorithms on binary values
//! and containers. Ported from the TransformTests of the Python parser's
//! `python/tests/compiler/test_compile.py`.

mod xtce;

use tcsxtce_parse::dump::Shared;
use tcsxtce_parse::model::{
    Encoding, Hook, Item, Mission, Transform, VType, XformEnc,
};
use xtce::{
    agg, assert_default_rejects, assert_invalid, assert_reject_only,
    assert_rejected, assert_rejects, assert_unsupported, compile, field, first,
    kind, local_names, mission, node, resolved, unsupported,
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

/// Adds parameter L, an ordinary U8.
///
/// # Arguments
///
/// * `text` - The XTCE document, from transform_mission.
///
/// # Returns
///
/// `text` with L added.
fn with_l(text: &str) -> String {
    let a = r#"<Parameter name="A" parameterTypeRef="U8"/>"#;
    text.replace(
        a,
        &(a.to_string() + r#"<Parameter name="L" parameterTypeRef="U8"/>"#),
    )
}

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
/// The XTCE document, with U8 parameters C and L.
fn outside_check(edc: &str, entries: &str, after: &str) -> String {
    let p = transform_mission(
        &format!("<BinaryEncoding>{edc}</BinaryEncoding>"),
        &(entries.to_string()
            + r#"<ContainerRefEntry containerRef="Q"/>"#
            + after),
        32,
    );
    with_l(&with_q(&p)).replace(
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

/// Gives the transform of a repeated container's copy, which wraps the
/// copy's entries, as its size on the wire, the room it decodes into and
/// its hooks' names.
///
/// # Arguments
///
/// * `m`  - The mission.
/// * `vt` - The copy's type, an aggregate.
///
/// # Returns
///
/// The bytes on the wire, if fixed, the room, and the hooks' names.
///
/// # Panics
///
/// If the copy's entries aren't one Transform.
fn copy_transform<'r>(
    m: &'r Mission,
    vt: &VType,
) -> (Option<i64>, i64, Option<&'r str>, Option<&'r str>) {
    let body = agg(vt).body.as_deref().expect("a copy's entries");
    let [it] = &body.items[..] else {
        panic!("{} items, not one Transform", body.items.len())
    };
    let t = transform(m, it);
    (
        t.raw,
        t.cap,
        hook_name(m, &t.decode),
        hook_name(m, &t.encode),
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
        (4, Some("F"), Some("T"), false)
    );
    assert_eq!(
        (hook_kind(&m, &e.decode), hook_kind(&m, &e.encode)),
        ("binary_from", "binary_to")
    );
    assert_eq!(local_names(&m, n), ["B", "A"]);
}

#[test]
fn transformed_binary_in_whole_bytes() {
    // A transform algorithm works on bytes, so binary data that isn't
    // whole bytes isn't transformed (undefined 30).
    assert_unsupported(
        &transform_mission("", B_A, 12),
        "transformed binary data of 12 bits, not whole bytes",
    );
    assert_reject_only(
        &unsupported(&transform_mission("", B_A, 12)),
        "transform-bits",
    );
}

#[test]
fn transformed_binary_least_significant_bit_first() {
    // Nothing says whether a transform algorithm takes each byte as sent
    // or with its bits reversed (undefined 30).
    let doc = transform_mission("", B_A, 16).replace(
        "<BinaryDataEncoding>",
        r#"<BinaryDataEncoding bitOrder="leastSignificantBitFirst">"#,
    );
    let got = unsupported(&doc);
    assert!(got.contains("(undefined 30)"), "{got}");
    assert_reject_only(&got, "transform-bit-order");
}

#[test]
fn rest_of_packet() {
    // A size of -1 is undefined 52, invalid, which --match-implementation
    // negative-size:yamcs reads as Yamcs does (tests/negative_size.rs).
    assert_invalid(
        &transform_mission("", r#"<ParameterRefEntry parameterRef="B"/>"#, -1),
        "binary size -1 is negative, and SizeInBits is the number of bits \
         the value occupies (undefined 52): give it a size, or give \
         --match-implementation negative-size:yamcs",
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
    assert_eq!((e.raw, e.time), (4, true));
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

// --- sizes another value gives -----------------------------------------

/// A length L, a value A, and container P: L, then container Q of A,
/// transformed, whose bytes on the wire `size` gives.
///
/// # Arguments
///
/// * `size` - The XML of Q's SizeInBits.
///
/// # Returns
///
/// The XTCE document.
fn sized_q(size: &str) -> String {
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="L" parameterTypeRef="U8"/>
          <Parameter name="A" parameterTypeRef="U8"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="Q" abstract="true"><BinaryEncoding>
            <SizeInBits>{size}</SizeInBits>{TRANSFORMS}</BinaryEncoding>
            <EntryList>{A}</EntryList></SequenceContainer>
          <SequenceContainer name="P"><EntryList>
            <ParameterRefEntry parameterRef="L"/>
            <ContainerRefEntry containerRef="Q"/>
          </EntryList></SequenceContainer>
        </ContainerSet>"#
        ),
        "",
    )
}

/// L's value in bits, as a SizeInBits DynamicValue.
const L_BITS: &str = r#"<DynamicValue><ParameterInstanceRef parameterRef="L"/>
    <LinearAdjustment slope="8"/></DynamicValue>"#;

#[test]
fn binary_value_sized_by_another_value() {
    let text = transform_mission("", B_A, 32).replace(
        "<FixedValue>32</FixedValue>",
        &L_BITS.replace("\"L\"", "\"A\""),
    );
    let text = text.replace(
        concat!(
            r#"<ParameterRefEntry parameterRef="B"/>"#,
            r#"<ParameterRefEntry parameterRef="A"/>"#
        ),
        concat!(
            r#"<ParameterRefEntry parameterRef="A"/>"#,
            r#"<ParameterRefEntry parameterRef="B"/>"#
        ),
    );
    let m = compile(&text);
    let n = first(&m);
    let e = xform(&m, &n.items[1]);
    let d = e.dyn_.as_ref().expect("a size from A");
    let from = d.local.as_ref().expect("bound").get(&m.recs);
    // A stays a field: the transformed bytes' length is only known on
    // the wire.
    assert_eq!((e.raw, d.max, from.name.as_str()), (255, 255, "A"));
    assert!(!from.computed());
}

#[test]
fn included_transformed_container_sized_by_another_value() {
    let m = compile(&sized_q(L_BITS));
    let p = node(&m, "P");
    let t = transform(&m, &p.items[1]);
    let d = t.dyn_.as_ref().expect("a size from L");
    let from = d.local.as_ref().expect("bound").get(&m.recs);
    assert_eq!(
        (t.raw, t.out_cap, d.unit, from.name.as_str()),
        (None, 255, 8, "L")
    );
    assert!(!t.rest());
}

#[test]
fn transformed_container_sized_from_inside_it() {
    // The bytes must be read before the transform makes its entries.
    assert_unsupported(
        &sized_q(&L_BITS.replace("\"L\"", "\"A\"")),
        "container /Sat/P: size or count from /Sat/A, which is not decoded \
         before it",
    );
}

#[test]
fn transformed_packet_sized_by_another_value() {
    assert_unsupported(
        &sized_q(L_BITS).replace(r#" abstract="true""#, ""),
        "container /Sat/Q: a transformed container whose size another \
         value gives, compiled as a packet of its own",
    );
}

/// Repeats sized_q's Q in P L times, rather than including it once.
///
/// # Arguments
///
/// * `size` - The XML of Q's SizeInBits.
///
/// # Returns
///
/// The XTCE document.
fn repeated_sized_q(size: &str) -> String {
    sized_q(size).replace(
        r#"<ContainerRefEntry containerRef="Q"/>"#,
        concat!(
            r#"<ContainerRefEntry containerRef="Q"><RepeatEntry><Count>"#,
            r#"<DynamicValue><ParameterInstanceRef parameterRef="L"/>"#,
            "</DynamicValue></Count></RepeatEntry></ContainerRefEntry>"
        ),
    )
}

#[test]
fn repeated_transformed_container_sized_by_a_value_before_it() {
    // Each copy's bytes on the wire are L's, read before the copies.
    let m = compile(&repeated_sized_q(L_BITS));
    let copy = last_copy(&m);
    let body = agg(copy).body.as_deref().expect("a copy's entries");
    let [it] = &body.items[..] else {
        panic!("{} items, not one Transform", body.items.len())
    };
    let t = transform(&m, it);
    let d = t.dyn_.as_ref().expect("a size from L");
    let from = d.local.as_ref().expect("bound").get(&m.recs);
    assert_eq!(
        (t.raw, t.out_cap, d.unit, d.max, from.name.as_str()),
        (None, 255, 8, 255, "L")
    );
    // L stays a field: the transformed bytes' length is only known on
    // the wire.
    assert!(!from.computed());
    assert_eq!(
        (hook_name(&m, &t.decode), hook_name(&m, &t.encode)),
        (Some("Unzip"), Some("Zip"))
    );
}

#[test]
fn repeated_transformed_container_sized_from_inside_a_copy() {
    // A, inside each copy's transformed bytes, can't give their size.
    let text = repeated_sized_q(&L_BITS.replace("\"L\"", "\"A\""));
    assert_unsupported(&text, "a SizeInBits that A gives, a value of each");
    // Nor can K, a base's entry before them in each copy: XTCE doesn't
    // say which copy's K applies, or how a container's own value sizes
    // it.
    let text = repeated_sized_q(&L_BITS.replace("\"L\"", "\"K\""))
        .replace(
            r#"<Parameter name="A""#,
            r#"<Parameter name="K" parameterTypeRef="U8"/>
          <Parameter name="A""#,
        )
        .replace(
            r#"<SequenceContainer name="Q" abstract="true">"#,
            concat!(
                r#"<SequenceContainer name="KB" abstract="true"><EntryList>"#,
                r#"<ParameterRefEntry parameterRef="K"/></EntryList>"#,
                r#"</SequenceContainer>"#,
                r#"<SequenceContainer name="Q" abstract="true">"#
            ),
        )
        .replace(
            &format!("<EntryList>{A}</EntryList></SequenceContainer>"),
            &format!(
                "<EntryList>{A}</EntryList>\
                 <BaseContainer containerRef=\"KB\"/></SequenceContainer>"
            ),
        );
    assert_unsupported(&text, "a SizeInBits that K gives, a value of each");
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
    assert_eq!(
        copy_transform(&m, copy),
        (Some(2), 1, Some("Unzip"), Some("Zip"))
    );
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
    assert_eq!(
        copy_transform(&m, q),
        (Some(2), 1, Some("Unzip"), Some("Zip"))
    );
    let names: Vec<_> = agg(q).members.iter().map(|x| &x.name).collect();
    assert_eq!(names, ["A"]);
}

#[test]
fn included_in_a_repeated_container_under_a_condition() {
    // As above, with Q only when B is 01: each copy's member for Q may be
    // absent, transformed as before when it is there.
    let text = with_q(&plain_mission(&REPEAT.replace(r#""Q""#, r#""R""#)))
        .replace(
            r#"<SequenceContainer name="P">"#,
            &(r#"<SequenceContainer name="R"><EntryList>"#.to_string()
                + r#"<ParameterRefEntry parameterRef="B"/>"#
                + r#"<ContainerRefEntry containerRef="Q">"#
                + "<IncludeCondition>"
                + r#"<Comparison parameterRef="B" value="01"/>"#
                + "</IncludeCondition></ContainerRefEntry>"
                + "</EntryList></SequenceContainer>"
                + r#"<SequenceContainer name="P">"#),
        );
    let m = compile(&text);
    let copy = last_copy(&m);
    let optional: Vec<_> = agg(copy)
        .members
        .iter()
        .map(|x| (x.name.as_str(), x.optional))
        .collect();
    assert_eq!(optional, [("B", false), ("Q", true)]);
    let q = &agg(copy).members[1].vtype;
    assert_eq!(
        copy_transform(&m, q),
        (Some(2), 1, Some("Unzip"), Some("Zip"))
    );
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
    // XTCE doesn't say whether such a check covers the container's
    // bytes on the wire or before the transform (undefined 74).
    for (edc, entries, why) in [
        (sum_end(8), C, "they may run into it"),
        // Past C and into Q.
        (sum_from(16), C, "they run into it"),
    ] {
        let text = outside_check(&edc, entries, "");
        assert_unsupported(
            &text,
            &format!(
                "checksum field A is in transformed data, but its check \
                 covers bytes outside it: {why}"
            ),
        );
        assert_unsupported(&text, "(undefined 74)");
        assert_unsupported(
            &text,
            "--resolve-open check-into-transform:reject rejects it",
        );
    }
}

#[test]
fn outside_check_of_a_conditional_field() {
    // A, in Q, is there only when C is 1: its check is still computed
    // before Q's transform, and patched in only when A is there; what it
    // covers doesn't depend on A.
    let gated = concat!(
        r#"<ParameterRefEntry parameterRef="A"><IncludeCondition>"#,
        r#"<Comparison parameterRef="C" value="1"/>"#,
        "</IncludeCondition></ParameterRefEntry>"
    );
    let m = compile(
        &outside_check(SUM, C, "")
            .replace(A, gated)
            .replace(r#"name="Q">"#, r#"name="Q" abstract="true">"#),
    );
    let p = node(&m, "P");
    assert_eq!(p.checks.len(), 1);
    let c = p.checks[0];
    let [.., Item::Mark(mark), t] = p.items.as_slice() else {
        panic!("P doesn't end with a Mark and an item")
    };
    let t = transform(&m, t);
    assert_eq!(Some(mark.id), c.get(&m.recs).stop);
    assert_eq!(t.patches.len(), 1);
    assert!(t.patches[0].same(&c));
}

#[test]
fn transformed_repeated_container_needs_a_size() {
    assert_unsupported(
        &with_q_sized(&plain_mission(REPEAT), ""),
        "repeated container /Sat/Q: it has transform algorithms and no \
         SizeInBits of whole bytes",
    );
    assert_unsupported(
        &with_q_sized(&plain_mission(REPEAT), ""),
        "(undefined 30). XTCE leaves how to read this open; tcs-xtce \
         has no reading of it, and --resolve-open transform-size:reject \
         rejects it",
    );
}

// --- sizes from an entry of each copy -----------------------------------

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

// --- one definition of each name (ambiguous 15) ---------------------------

/// Builds transform_mission with a second binary type, Blob2, whose
/// parameter B2 follows B in P, and P's own `encoding`.
///
/// # Arguments
///
/// * `blob2`    - Blob2's attributes after its name, and its contents.
/// * `encoding` - P's BinaryEncoding element, or nothing for none.
///
/// # Returns
///
/// The XTCE document.
fn two_blobs(blob2: &str, encoding: &str) -> String {
    let entries = concat!(
        r#"<ParameterRefEntry parameterRef="B"/>"#,
        r#"<ParameterRefEntry parameterRef="B2"/>"#,
    );
    transform_mission(encoding, entries, 32)
        .replace(
            "</ParameterTypeSet>",
            &format!(
                r#"<BinaryParameterType name="Blob2" {blob2}
                </BinaryParameterType></ParameterTypeSet>"#
            ),
        )
        .replace(
            "</ParameterSet>",
            r#"<Parameter name="B2" parameterTypeRef="Blob2"/>
            </ParameterSet>"#,
        )
}

/// Blob's binary data encoding, with its transforms F and T, as a second
/// type writes it again.
const BLOB_AGAIN: &str = concat!(
    r#"><BinaryDataEncoding><SizeInBits><FixedValue>32</FixedValue>"#,
    r#"</SizeInBits><FromBinaryTransformAlgorithm name="F"/>"#,
    r#"<ToBinaryTransformAlgorithm name="T"/></BinaryDataEncoding>"#,
);

#[test]
fn a_transform_written_again_by_a_second_type_is_refused_on_request() {
    // One name, two definitions alike in all but where they are.
    assert_rejected(&two_blobs(BLOB_AGAIN, ""), "algorithm-names:reject");
}

#[test]
fn a_transform_written_again_shares_its_function() {
    // By default, as algorithms of one name are one algorithm.
    let m = compile(&two_blobs(BLOB_AGAIN, ""));
    let n = node(&m, "P");
    let hooks: Vec<_> = n.items.iter().map(|it| xform(&m, it).decode).collect();
    assert_eq!(hook_name(&m, &hooks[0]), Some("F"));
    assert_eq!(hook_name(&m, &hooks[1]), Some("F"));
}

#[test]
fn an_inherited_transform_is_its_base_types_definition() {
    // Blob2 inherits Blob's encoding, and with it F and T: one
    // definition each, however many types inherit it.
    let m = compile(&two_blobs(r#"baseType="Blob">"#, ""));
    assert_eq!(node(&m, "P").items.len(), 2);
}

#[test]
fn a_types_transform_named_again_by_a_container_is_refused_on_request() {
    let encoding = concat!(
        "<BinaryEncoding><FromBinaryTransformAlgorithm name='F'/>",
        "<ToBinaryTransformAlgorithm name='Zip'/></BinaryEncoding>",
    );
    let doc = transform_mission(encoding, B_A, 32);
    assert_rejected(&doc, "algorithm-names:reject");
}

// --- readings of XTCE that a transform needs ------------------------------

#[test]
fn a_check_of_a_transformed_container_under_transform_check() {
    // Undefined 27: before the transform by default (see
    // check_covers_the_bytes_before_the_transform), or rejected.
    assert_rejects(
        &zipped_mission(SUM, A),
        &zipped_mission("", A),
        "transform-check:reject",
    );
    assert_eq!(
        resolved(&zipped_mission(SUM, A), "transform-check:before"),
        Ok(())
    );
    assert_default_rejects(&zipped_mission(SUM, A), "transform-check");
}

#[test]
fn transformed_data_off_a_byte_boundary_is_rejected() {
    // Undefined 30: Q starts 4 bits after A ends.
    let late = concat!(
        r#"<ContainerRefEntry containerRef="Q"><LocationInContainerInBits "#,
        r#"referenceLocation="previousEntry"><FixedValue>4</FixedValue>"#,
        "</LocationInContainerInBits></ContainerRefEntry>"
    );
    let on = with_q(&plain_mission(
        &(A.to_string() + r#"<ContainerRefEntry containerRef="Q"/>"#),
    ));
    let off = with_q(&plain_mission(&(A.to_string() + late)));
    assert_rejects(&off, &on, "transform-start:reject");
    let got = unsupported(&off);
    assert!(got.contains("may not start on a byte boundary"), "{got}");
    assert!(got.contains("(undefined 30)"), "{got}");
}

#[test]
fn a_check_after_a_transformed_container_whose_size_varies_is_rejected() {
    // Undefined 32: P's check of A, in Q, starts 16 bits in, past L and
    // into or after Q, whose size on the wire L gives.
    let p = r#"<SequenceContainer name="P">"#;
    let after = sized_q(L_BITS).replace(
        p,
        &format!("{p}<BinaryEncoding>{}</BinaryEncoding>", sum_from(16)),
    );
    assert_rejected(&after, "check-after-transform:reject");
    let got = unsupported(&after);
    assert!(got.contains("(undefined 32)"), "{got}");
    // From the start, it covers L alone, before Q, and is taken.
    let p0 = sized_q(L_BITS).replace(
        p,
        &format!("{p}<BinaryEncoding>{}</BinaryEncoding>", sum_from(0)),
    );
    assert_eq!(resolved(&p0, "check-after-transform:reject"), Ok(()));
}
