//! Tests of how the parser compiles values of the larger shapes: integers
//! of more than 64 bits, calibrated integers, `tcs-xtce.max-field-bytes`,
//! binary values that take the rest of the packet, arrays and aggregates.
//! Ported from the `WideIntegerTests`, `CalibratedIntegerTests`,
//! `MaxFieldBytesTests`, `RestTests`, `ArrayTests` and `AggregateTests` of
//! the Python parser's `python/tests/compiler/test_compile.py`.

mod xtce;

use tcsxtce_parse::compile::types::{eng_limits, item_bits, value_range};
use tcsxtce_parse::model::{
    BinaryEnc, Count, DynSize, Encoding, Int, Local, Mission, Num, VType,
    MAX_FIELD_BITS,
};
use xtce::{
    aggregate, aggregate_mission, app_doc, array, array_mission,
    assert_invalid_all, assert_loop, assert_refused_as, command, compile, dim,
    dynamic_with, field_vt, first, fixed, header_doc, invalid, last_vt,
    mission, try_compile_with, types_doc, unsupported, Options,
    COUNT_THEN_ARRAY,
};

/// Gives a field of a mission's first node by its name.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `name` - The field's value's name.
///
/// # Returns
///
/// The field's value.
///
/// # Panics
///
/// If the node has no such field.
fn field_named<'m>(m: &'m Mission, name: &str) -> &'m Local {
    first(m)
        .fields
        .iter()
        .map(|(_, l)| l.get(&m.recs))
        .find(|l| l.name == name)
        .unwrap_or_else(|| panic!("no field {name}"))
}

/// Gives a binary type's encoding.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// Its encoding.
///
/// # Panics
///
/// If it is not binary.
fn binary_enc(vt: &VType) -> &BinaryEnc {
    match &vt.enc {
        Encoding::Binary(b) => b,
        e => panic!("not binary: {e:?}"),
    }
}

/// Gives the size that another value gives a count.
///
/// # Arguments
///
/// * `c` - The count.
///
/// # Returns
///
/// The size.
///
/// # Panics
///
/// If the count is a number.
fn dyn_count(c: &Count) -> &DynSize {
    match c {
        Count::Dyn(d) => d,
        Count::Int(i) => panic!("a fixed count, {i}"),
    }
}

/// Checks that a count is a number.
///
/// # Arguments
///
/// * `c`    - The count.
/// * `want` - The number.
///
/// # Panics
///
/// If it is not that number.
fn assert_count(c: &Count, want: i64) {
    match c {
        Count::Int(i) => assert_eq!(*i, want),
        Count::Dyn(d) => panic!("another value gives the count: {d:?}"),
    }
}

// --- integers of more than 64 bits --------------------------------------

/// Builds telemetry with wide integers: a container Status of integers W
/// (72 bits, unsigned), S (130 bits, signed) and N (16 bits), then
/// `entries`.
///
/// # Arguments
///
/// * `types`   - More parameter types' XML.
/// * `entries` - More of Status's entries' XML, after N.
/// * `params`  - More parameters' XML.
///
/// # Returns
///
/// The XTCE document.
fn wide_mission(types: &str, entries: &str, params: &str) -> String {
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="W72" signed="false">
            <IntegerDataEncoding sizeInBits="72"/>
          </IntegerParameterType>
          <IntegerParameterType name="S130">
            <IntegerDataEncoding sizeInBits="130"
              encoding="twosComplement"/>
          </IntegerParameterType>
          <IntegerParameterType name="U16" signed="false">
            <IntegerDataEncoding sizeInBits="16"/>
          </IntegerParameterType>
          {types}
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="W" parameterTypeRef="W72"/>
          <Parameter name="S" parameterTypeRef="S130"/>
          <Parameter name="N" parameterTypeRef="U16"/>
          {params}
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="Status">
            <EntryList>
              <ParameterRefEntry parameterRef="W"/>
              <ParameterRefEntry parameterRef="S"/>
              <ParameterRefEntry parameterRef="N"/>
              {entries}
            </EntryList>
          </SequenceContainer>
        </ContainerSet>"#
        ),
        "",
    )
}

/// Builds the wide integers' telemetry with a parameter X of type T last.
///
/// # Arguments
///
/// * `types` - More parameter types' XML, which must define T.
///
/// # Returns
///
/// The XTCE document.
fn wide_with_x(types: &str) -> String {
    wide_mission(
        types,
        r#"<ParameterRefEntry parameterRef="X"/>"#,
        r#"<Parameter name="X" parameterTypeRef="T"/>"#,
    )
}

#[test]
fn wide_fields() {
    let m = compile(&wide_mission("", "", ""));
    let w = field_named(&m, "W").vt();
    let s = field_named(&m, "S").vt();
    assert_eq!((w.width(), w.signed(), w.wide()), (128, false, true));
    assert_eq!((s.width(), s.signed()), (136, true));
    assert!(!field_named(&m, "N").vt().wide());
    assert_eq!(item_bits(s), 130);
}

#[test]
fn wide_compared() {
    let cond = r#"<ParameterRefEntry parameterRef="Opt"><IncludeCondition>
        <Comparison parameterRef="W" comparisonOperator="&gt;"
          value="1000000000000000000000"/></IncludeCondition>
        </ParameterRefEntry>"#;
    let m = compile(&wide_mission(
        "",
        cond,
        r#"<Parameter name="Opt" parameterTypeRef="U16"/>"#,
    ));
    assert!(field_named(&m, "Opt").optional);
}

#[test]
fn wide_length_field() {
    // A packet length field may have more than 64 bits: it holds the
    // length with zeros above it.
    let params = r#"<Parameter name="L" parameterTypeRef="W72">
        <AncillaryDataSet><AncillaryData name="tcs-xtce.length">0
        </AncillaryData></AncillaryDataSet></Parameter>"#;
    let m = compile(&wide_mission(
        "",
        r#"<ParameterRefEntry parameterRef="L"/>"#,
        params,
    ));
    let l = m.nodes[0].length_field(&m.recs).expect("a length field");
    let vt = l.get(&m.recs).vt();
    assert_eq!((vt.enc.bits(), vt.wide()), (72, true));
}

#[test]
fn wide_computed_through_doubles() {
    // A float, a calibrated integer and a time may have an integer
    // encoding of more than 64 bits: their fields are doubles, or the
    // calibrated integer's own size, not wide integers.
    let e65 = r#"<IntegerDataEncoding sizeInBits="65"/>"#;
    for (types, kind) in [
        (
            format!(r#"<FloatParameterType name="T">{e65}"#)
                + "</FloatParameterType>",
            "float",
        ),
        (
            r#"<IntegerParameterType name="T"><IntegerDataEncoding
                 sizeInBits="65"><DefaultCalibrator><PolynomialCalibrator>
                 <Term coefficient="2" exponent="1"/></PolynomialCalibrator>
                 </DefaultCalibrator></IntegerDataEncoding>
               </IntegerParameterType>"#
                .to_string(),
            "int",
        ),
        (
            format!(r#"<AbsoluteTimeParameterType name="T"><Encoding>{e65}"#)
                + "</Encoding><ReferenceTime><Epoch>TAI</Epoch>"
                + "</ReferenceTime></AbsoluteTimeParameterType>",
            "float",
        ),
    ] {
        let m = compile(&wide_with_x(&types));
        let vt = last_vt(&m);
        assert_eq!(
            (vt.kind.as_str(), vt.enc.bits(), vt.wide()),
            (kind, 65, false),
            "{kind}"
        );
    }
}

#[test]
fn wide_size_and_choices() {
    // A size from a wide integer stays a field the application sets; an
    // enumeration and a boolean may have wide encodings.
    let e65 = r#"<IntegerDataEncoding sizeInBits="65"/>"#;
    let sized = r#"<BinaryParameterType name="T"><BinaryDataEncoding>
        <SizeInBits><DynamicValue><ParameterInstanceRef parameterRef="W"/>
        </DynamicValue></SizeInBits></BinaryDataEncoding>
        </BinaryParameterType>"#;
    let m = compile(&wide_mission(
        sized,
        r#"<ParameterRefEntry parameterRef="W"/>
           <ParameterRefEntry parameterRef="X"/>"#,
        r#"<Parameter name="X" parameterTypeRef="T"/>"#,
    ));
    let d = last_vt(&m).dyn_size().expect("a size another value gives");
    assert_eq!(d.wide_type.as_ref().expect("a wide type").enc.bits(), 72);
    assert!(first(&m).derived.0.is_empty());
    for (types, kind) in [
        (
            format!(r#"<EnumeratedParameterType name="T">{e65}"#)
                + r#"<EnumerationList><Enumeration value="0" label="A"/>"#
                + "</EnumerationList></EnumeratedParameterType>",
            "enum",
        ),
        (
            format!(r#"<BooleanParameterType name="T">{e65}"#)
                + "</BooleanParameterType>",
            "bool",
        ),
    ] {
        let m = compile(&wide_with_x(&types));
        assert_eq!(last_vt(&m).kind, kind);
    }
}

/// Builds the wide integers' telemetry with a 72-bit enumeration X.
///
/// # Arguments
///
/// * `enc`   - Its integer encoding.
/// * `value` - Its one label's value.
///
/// # Returns
///
/// The XTCE document.
fn wide_enum(enc: &str, value: &str) -> String {
    wide_with_x(&format!(
        r#"<EnumeratedParameterType name="T">
             <IntegerDataEncoding sizeInBits="72" encoding="{enc}"/>
             <EnumerationList><Enumeration value="{value}" label="A"/>
             </EnumerationList></EnumeratedParameterType>"#
    ))
}

#[test]
fn wide_enumerations() {
    // An enumeration on a wide encoding holds its value as a wide integer
    // of that encoding would; one on an unsigned encoding can't have a
    // negative label. (Labels are xs:long, which the reader checks.)
    for (enc, signed) in [("unsigned", false), ("twosComplement", true)] {
        let m = compile(&wide_enum(enc, if signed { "-1" } else { "5" }));
        let vt = last_vt(&m);
        assert_eq!(
            (vt.wide(), vt.width(), vt.signed()),
            (true, 128, signed),
            "{enc}"
        );
    }
    let msg = invalid(&wide_enum("unsigned", "-1"));
    assert!(msg.contains("unsigned encoding can't hold"), "{msg}");
}

#[test]
fn wide_alarm() {
    // Its range's bounds are whole numbers, compared exactly; the
    // inclusive maximum is in alarm, so the normal values end below it.
    let alarm = r#"<IntegerParameterType name="T" signed="false">
        <IntegerDataEncoding sizeInBits="72"/><DefaultAlarm>
        <StaticAlarmRanges><WarningRange maxInclusive="1e20"/>
        </StaticAlarmRanges></DefaultAlarm></IntegerParameterType>"#;
    let m = compile(&wide_with_x(alarm));
    let n = first(&m);
    let a = n.alarms[0].alarm.default.as_ref().expect("a default alarm");
    assert_eq!(a.bands[0].hi, Some(Num::Int(Int::from(10u128.pow(20) - 1))));
}

// --- calibrated integers ------------------------------------------------

/// The entries of container Status that `calibrated_mission` gives by
/// default: X alone.
const X_ONLY: &str = r#"<ParameterRefEntry parameterRef="X"/>"#;

/// The entry of container Status that is Rest alone.
const REST_ONLY: &str = r#"<ParameterRefEntry parameterRef="Rest"/>"#;

/// Builds telemetry with parameter X of type T and a binary Rest that
/// takes the rest of the packet.
///
/// # Arguments
///
/// * `itype`   - The XML of X's type, named T.
/// * `entries` - The XML of container Status's entries.
///
/// # Returns
///
/// The XTCE document.
fn calibrated_mission(itype: &str, entries: &str) -> String {
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          {itype}
          <BinaryParameterType name="R"><BinaryDataEncoding><SizeInBits>
            <FixedValue>-1</FixedValue></SizeInBits></BinaryDataEncoding>
            </BinaryParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="X" parameterTypeRef="T"/>
          <Parameter name="Rest" parameterTypeRef="R"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="Status"><EntryList>{entries}</EntryList>
          </SequenceContainer>
        </ContainerSet>"#
        ),
        "",
    )
}

/// The default terms of [`calibrated`]'s polynomial: -4 + 0.5 x.
const TERMS: &str = r#"<Term coefficient="-4" exponent="0"/>
    <Term coefficient="0.5" exponent="1"/>"#;

/// Builds an 8-bit integer type T with a default polynomial calibrator.
///
/// # Arguments
///
/// * `attrs` - More attributes of the IntegerParameterType.
/// * `terms` - The polynomial's Term elements.
///
/// # Returns
///
/// The type's XML.
fn calibrated(attrs: &str, terms: &str) -> String {
    format!(
        r#"<IntegerParameterType name="T" {attrs}><IntegerDataEncoding
             sizeInBits="8"><DefaultCalibrator><PolynomialCalibrator>{terms}
             </PolynomialCalibrator></DefaultCalibrator></IntegerDataEncoding>
           </IntegerParameterType>"#
    )
}

/// Builds the calibrated type T of [`calibrated`]'s default terms, with
/// XML after its encoding.
///
/// # Arguments
///
/// * `after` - The XML after the encoding, such as a ValidRange.
///
/// # Returns
///
/// The type's XML.
fn calibrated_then(after: &str) -> String {
    calibrated("", TERMS).replace(
        "</IntegerDataEncoding>",
        &format!("</IntegerDataEncoding>{after}"),
    )
}

#[test]
fn calibrated_type_size_gives_the_field() {
    let m = compile(&calibrated_mission(&calibrated("", TERMS), X_ONLY));
    let vt = field_vt(&m, 0);
    assert_eq!(
        (vt.kind.as_str(), vt.width(), vt.signed()),
        ("int", 32, true)
    );
    assert_eq!(
        eng_limits(vt),
        (Int::from(-(1i64 << 31)), Int::from(1i64 << 31))
    );
    let m = compile(&calibrated_mission(
        &calibrated(r#"sizeInBits="16" signed="false""#, TERMS),
        X_ONLY,
    ));
    let vt = field_vt(&m, 0);
    assert_eq!((vt.width(), vt.signed()), (16, false));
    assert_eq!(eng_limits(vt), (Int::from(0), Int::from(1i64 << 16)));
}

#[test]
fn calibrated_range_through_the_calibrator() {
    // Raw 0..255 calibrates to -4..123.5, which rounds to at most 124.
    let m = compile(&calibrated_mission(&calibrated("", TERMS), X_ONLY));
    assert_eq!(
        value_range(field_vt(&m, 0)),
        (Int::from(-4), Int::from(124))
    );
    // A ValidRange on the calibrated value takes precedence.
    let m = compile(&calibrated_mission(
        &calibrated_then(r#"<ValidRange minInclusive="0" maxInclusive="9"/>"#),
        X_ONLY,
    ));
    assert_eq!(field_vt(&m, 0).valid_range, Some((0, 9)));
    let m = compile(&calibrated_mission(
        &calibrated_then(
            r#"<ValidRange minInclusive="0" maxInclusive="9"
                 validRangeAppliesToCalibrated="false"/>"#,
        ),
        X_ONLY,
    ));
    assert_eq!(field_vt(&m, 0).valid_range, None);
}

#[test]
fn a_raw_valid_range_set_is_not_applied_calibrated() {
    // validRangeAppliesToCalibrated is on an argument type's
    // ValidRangeSet, not on its ranges.
    for (applies, want) in [
        ("", Some((0, 10))),
        (r#" validRangeAppliesToCalibrated="true""#, Some((0, 10))),
        (r#" validRangeAppliesToCalibrated="false""#, None),
    ] {
        let atype = calibrated_then(&format!(
            r#"<ValidRangeSet{applies}><ValidRange minInclusive="0"
                 maxInclusive="10"/></ValidRangeSet>"#
        ))
        .replace("IntegerParameterType", "IntegerArgumentType");
        let text = mission(
            "",
            &(format!("<ArgumentTypeSet>{atype}</ArgumentTypeSet>")
                + "<MetaCommandSet>"
                + &command(
                    "Go",
                    r#"<Argument name="X" argumentTypeRef="T"/>"#,
                    r#"<ArgumentRefEntry argumentRef="X"/>"#,
                )
                + "</MetaCommandSet>"),
        );
        let m = compile(&text);
        let vt = field_vt(&m, 0);
        assert_eq!(vt.valid_range, want, "{applies}");
        assert_eq!(!vt.valid.is_empty(), want.is_some(), "{applies}");
    }
}

#[test]
fn calibrated_raw_comparison_rejected() {
    let text = mission(
        &format!(
            r#"
            <ParameterTypeSet>{}</ParameterTypeSet>
            <ParameterSet><Parameter name="X" parameterTypeRef="T"/>
            </ParameterSet>
            <ContainerSet>
              <SequenceContainer name="Base" abstract="true">
                <EntryList><ParameterRefEntry parameterRef="X"/></EntryList>
              </SequenceContainer>
              <SequenceContainer name="Derived"><EntryList/>
                <BaseContainer containerRef="Base"><RestrictionCriteria>
                  <Comparison parameterRef="X" value="3"
                    useCalibratedValue="false"/>
                </RestrictionCriteria></BaseContainer>
              </SequenceContainer>
            </ContainerSet>"#,
            calibrated("", TERMS)
        ),
        "",
    );
    let msg = unsupported(&text);
    assert!(msg.contains("raw comparison on int parameter"), "{msg}");
}

// --- tcs-xtce.max-field-bytes -------------------------------------------

/// Puts tcs-xtce.max-field-bytes on a document's first SpaceSystem.
///
/// # Arguments
///
/// * `text`  - The XTCE document.
/// * `value` - The ancillary data's value.
///
/// # Returns
///
/// `text` with the ancillary data added.
fn max_field(text: &str, value: &str) -> String {
    let at = text.find('>').expect("an element") + 1;
    let data = r#"<AncillaryData name="tcs-xtce.max-field-bytes">"#;
    format!("{}<AncillaryDataSet>{data}{value}", &text[..at])
        + &format!("</AncillaryData></AncillaryDataSet>{}", &text[at..])
}

#[test]
fn max_field_bytes_caps_a_count_without_range() {
    let text = array_mission(
        &dim(&fixed(0), &dynamic_with("N", "1", "0")),
        COUNT_THEN_ARRAY,
        "U32",
        "U16",
    );
    let m = compile(&max_field(&text, "1024"));
    let vt = field_named(&m, "Arr").vt();
    assert_eq!(array(vt).max_count(), 512);
    assert_eq!(item_bits(vt), 1024 * 8);
}

#[test]
fn max_field_bytes_caps_the_rest_of_the_packet() {
    let text = calibrated_mission(&calibrated("", TERMS), REST_ONLY);
    let m = compile(&max_field(&text, " 4294967295 "));
    assert_eq!(field_vt(&m, 0).enc.bits(), 4294967295 * 8);
}

#[test]
fn max_field_bytes_documents_that_agree() {
    let (t, h, a) = (types_doc(), header_doc(), app_doc());
    let m = try_compile_with(
        &[&max_field(&t, "100"), &h, &max_field(&a, "100")],
        &Options::default(),
    )
    .unwrap_or_else(|e| panic!("{}: {e}", e.class()));
    assert!(!m.nodes.is_empty());
}

#[test]
fn max_field_bytes_rejected() {
    let nested = mission("", "").replace(
        "</SpaceSystem>",
        &(max_field(r#"<SpaceSystem name="Sub">"#, "100")
            + "</SpaceSystem></SpaceSystem>"),
    );
    let (t, h, a) = (types_doc(), header_doc(), app_doc());
    let plain = mission("", "");
    let cases: [(&str, Vec<String>); 6] = [
        (
            "max-field-bytes 0 is not from 1 to 4294967295",
            vec![max_field(&plain, "0")],
        ),
        (
            "max-field-bytes 4294967296 is not from 1",
            vec![max_field(&plain, "4294967296")],
        ),
        (
            "max-field-bytes '1K' is not an integer",
            vec![max_field(&plain, "1K")],
        ),
        (
            "more than one tcs-xtce.max-field-bytes",
            vec![max_field(
                &plain,
                r#"1</AncillaryData><AncillaryData
                     name="tcs-xtce.max-field-bytes">2"#,
            )],
        ),
        (
            "max-field-bytes differ: dt (100), app (200)",
            vec![max_field(&t, "100"), h, max_field(&a, "200")],
        ),
        ("only read on a document's root SpaceSystem", vec![nested]),
    ];
    for (message, texts) in &cases {
        let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
        assert_invalid_all(&texts, message);
    }
}

// --- values that take the rest of the packet ----------------------------

#[test]
fn rest_last_value_takes_the_rest() {
    let m = compile(&calibrated_mission(&calibrated("", TERMS), REST_ONLY));
    let e = binary_enc(field_vt(&m, 0));
    assert!(e.rest);
    assert_eq!(e.bits, MAX_FIELD_BITS);
}

#[test]
fn rest_fixed_entries_may_follow() {
    let m = compile(&calibrated_mission(
        &calibrated("", TERMS),
        &(REST_ONLY.to_string() + X_ONLY + X_ONLY),
    ));
    let e = binary_enc(field_vt(&m, 0));
    assert_eq!((e.rest, e.tail), (true, 16));
}

#[test]
fn rest_must_be_last_before_a_varying_size() {
    let text = calibrated_mission(
        &calibrated("", TERMS),
        &(REST_ONLY.to_string() + REST_ONLY),
    );
    let msg = invalid(&text);
    assert!(
        msg.contains("Rest takes the rest of the packet but is not last"),
        "{msg}"
    );
}

#[test]
fn rest_same_entries_after_in_every_packet() {
    // Base is a packet itself, with nothing after Rest; Child adds X.
    let text = calibrated_mission(&calibrated("", TERMS), X_ONLY).replace(
        &(format!(r#"<SequenceContainer name="Status"><EntryList>{X_ONLY}"#)
            + "</EntryList>"),
        r#"<SequenceContainer name="Base"><EntryList><ParameterRefEntry
             parameterRef="X"/><ParameterRefEntry parameterRef="Rest"/>
           </EntryList></SequenceContainer><SequenceContainer name="Child">
           <EntryList><ParameterRefEntry parameterRef="X"/></EntryList>
           <BaseContainer containerRef="Base"><RestrictionCriteria>
           <Comparison parameterRef="X" value="1"/></RestrictionCriteria>
           </BaseContainer>"#,
    );
    let msg = unsupported(&text);
    assert!(
        msg.contains(
            "Rest takes the rest of the packet, with a different size of \
             entries after it in another packet"
        ),
        "{msg}"
    );
}

#[test]
fn rest_not_repeated() {
    let text = calibrated_mission(
        &calibrated("", TERMS),
        r#"<ParameterRefEntry parameterRef="Rest"><RepeatEntry><Count>
             <FixedValue>2</FixedValue></Count></RepeatEntry>
           </ParameterRefEntry>"#,
    );
    let msg = unsupported(&text);
    assert!(
        msg.contains(
            "RepeatEntry on a value that takes the rest of the packet"
        ),
        "{msg}"
    );
}

// --- arrays -------------------------------------------------------------

/// Container P's entry for the array Arr alone.
const ARRAY_ONLY: &str = r#"<ArrayParameterRefEntry parameterRef="Arr"/>"#;

#[test]
fn array_fixed_dimensions_multiply() {
    let dims = dim(&fixed(0), &fixed(1)) + &dim(&fixed(2), &fixed(4));
    let m = compile(&array_mission(&dims, ARRAY_ONLY, "U8", "U16"));
    assert_count(&array(field_named(&m, "Arr").vt()).count, 6);
    assert_eq!(first(&m).max_bytes, 12);
}

#[test]
fn array_count_bounded_by_valid_range() {
    let m = compile(&array_mission(
        &dim(&fixed(0), &dynamic_with("N", "1", "-1")),
        COUNT_THEN_ARRAY,
        "Small",
        "U16",
    ));
    let d = dyn_count(&array(field_named(&m, "Arr").vt()).count);
    let local = d.local.expect("a local count").get(&m.recs);
    assert_eq!(
        (d.slope, d.intercept, d.max, local.name.as_str()),
        (1.0, 0.0, 5, "N")
    );
    assert_eq!(first(&m).max_bytes, 1 + 5 * 2);
}

#[test]
fn array_dynamic_dimension_times_fixed_ones() {
    let dims = dim(&fixed(0), &dynamic_with("N", "1", "0"))
        + &dim(&fixed(0), &fixed(2));
    let m = compile(&array_mission(&dims, COUNT_THEN_ARRAY, "Small", "U16"));
    let d = dyn_count(&array(field_named(&m, "Arr").vt()).count);
    // N + 1 rows of 3, with N at most 5: the intercept holds the + 1.
    assert_eq!(
        (d.intercept, d.factor, d.max, d.max_total()),
        (1.0, 3, 6, 18)
    );
}

#[test]
fn array_count_without_range_is_capped() {
    let m = compile(&array_mission(
        &dim(&fixed(0), &dynamic_with("N", "1", "0")),
        COUNT_THEN_ARRAY,
        "U32",
        "U16",
    ));
    let vt = field_named(&m, "Arr").vt();
    assert_eq!(array(vt).max_count(), MAX_FIELD_BITS / 16);
    assert_eq!(item_bits(vt), MAX_FIELD_BITS);
}

#[test]
fn array_rejected() {
    let by_n = dynamic_with("N", "1", "0");
    let cases = [
        (
            dim(&fixed(0), &by_n),
            r#"<ArrayParameterRefEntry parameterRef="Arr"/>
               <ParameterRefEntry parameterRef="N"/>"#,
            "which is not decoded before it",
        ),
        (
            dim(&fixed(0), &dynamic_with("F", "1", "0")),
            r#"<ParameterRefEntry parameterRef="F"/>
               <ArrayParameterRefEntry parameterRef="Arr"/>"#,
            "size or count from float value",
        ),
        (
            dim(&by_n, &fixed(3)),
            COUNT_THEN_ARRAY,
            "StartingIndex from DynamicValue",
        ),
        (
            dim(&fixed(0), &by_n).repeat(2),
            COUNT_THEN_ARRAY,
            "more than one dimension from DynamicValue",
        ),
        (
            dim(&fixed(3), &fixed(1)),
            COUNT_THEN_ARRAY,
            "EndingIndex 1 is before StartingIndex 3",
        ),
    ];
    for (dims, entries, message) in cases {
        let wrong = message.starts_with("EndingIndex");
        let text = array_mission(&dims, entries, "U8", "U16");
        assert_refused_as(&text, message, wrong);
    }
}

#[test]
fn array_repeat_entry() {
    let entries = format!(
        r#"<ParameterRefEntry parameterRef="N"/><ParameterRefEntry
             parameterRef="N"><RepeatEntry><Count>{}</Count>
             <Offset>{}</Offset></RepeatEntry></ParameterRefEntry>"#,
        dynamic_with("N", "1", "0"),
        fixed(2)
    );
    let one = dim(&fixed(0), &fixed(0));
    let m = compile(&array_mission(&one, &entries, "Small", "U16"));
    let rep = field_vt(&m, 0);
    let enc = array(rep);
    assert_eq!(rep.kind, "array");
    assert_count(&enc.gap, 2);
    assert_eq!(dyn_count(&enc.count).max, 5);
    assert_eq!(first(&m).max_bytes, (8 + 5 * 8 + 4 * 2 + 7) / 8);
    let once = r#"<ParameterRefEntry parameterRef="N"><RepeatEntry><Count>
        <FixedValue>1</FixedValue></Count></RepeatEntry>
        </ParameterRefEntry>"#;
    let m = compile(&array_mission(&one, once, "U8", "U16"));
    assert_eq!(field_vt(&m, 0).kind, "int");
    // A repeated array is an array of arrays.
    let on_array = r#"<ArrayParameterRefEntry parameterRef="Arr">
        <RepeatEntry><Count><FixedValue>2</FixedValue></Count>
        </RepeatEntry></ArrayParameterRefEntry>"#;
    let m = compile(&array_mission(&one, on_array, "U8", "U16"));
    let vt = field_vt(&m, 0);
    assert_eq!(vt.kind, "array");
    assert_count(&array(vt).count, 2);
    assert_eq!(vt.elem().kind, "array");
}

#[test]
fn array_arrays_of_arrays() {
    let m = compile(&array_mission(
        &dim(&fixed(0), &fixed(1)),
        r#"<ArrayParameterRefEntry parameterRef="Nested"/>"#,
        "U8",
        "U16",
    ));
    let vt = field_vt(&m, 0);
    assert_eq!(
        (vt.kind.as_str(), vt.elem().kind.as_str()),
        ("array", "array")
    );
}

/// Moves container P's entries into an abstract base B, which P extends
/// with a comparison on a value.
///
/// # Arguments
///
/// * `text`  - The document, whose P has `entry` alone.
/// * `entry` - P's one entry.
/// * `value` - The name of the value P's restriction compares.
///
/// # Returns
///
/// The document with the base.
fn compared_in_base(text: &str, entry: &str, value: &str) -> String {
    let p = format!(r#"<SequenceContainer name="P"><EntryList>{entry}"#)
        + "</EntryList>";
    let b = r#"<SequenceContainer name="B" abstract="true">"#.to_string()
        + &format!("<EntryList>{entry}</EntryList></SequenceContainer>")
        + r#"<SequenceContainer name="P"><EntryList/>"#
        + r#"<BaseContainer containerRef="B"><RestrictionCriteria>"#
        + &format!(r#"<Comparison parameterRef="{value}" value="1"/>"#)
        + "</RestrictionCriteria></BaseContainer>";
    // P's own closing tag, which follows, closes the new P.
    text.replace(&p, &b)
}

#[test]
fn array_criterion_on_array() {
    let text =
        array_mission(&dim(&fixed(0), &fixed(0)), ARRAY_ONLY, "U8", "U16");
    let text = compared_in_base(&text, ARRAY_ONLY, "Arr");
    let msg = unsupported(&text);
    assert!(msg.contains("which is an array"), "{msg}");
}

// --- aggregates ---------------------------------------------------------

/// Container P's entry for the aggregate Agg alone.
const AGG_ONLY: &str = r#"<ParameterRefEntry parameterRef="Agg"/>"#;

/// Builds a binary type Blob whose size is given by a member or
/// parameter N.
///
/// # Arguments
///
/// * `slope` - The slope from N to the size in bits.
///
/// # Returns
///
/// The type's XML.
fn blob(slope: &str) -> String {
    r#"<BinaryParameterType name="Blob"><BinaryDataEncoding>"#.to_string()
        + "<SizeInBits>"
        + &dynamic_with("N", slope, "0")
        + "</SizeInBits></BinaryDataEncoding></BinaryParameterType>"
}

#[test]
fn aggregate_nested_members() {
    let types =
        aggregate("A", &[("Count", "U8"), ("type", "U8"), ("Inner", "B")])
            + &aggregate("B", &[("X", "U8")]);
    let m = compile(&aggregate_mission(&types, AGG_ONLY));
    let Encoding::Aggregate(a) = &field_vt(&m, 0).enc else {
        panic!("not an aggregate");
    };
    let idents: Vec<&str> =
        a.members.iter().map(|x| x.ident.as_str()).collect();
    assert_eq!(idents, ["count", "type_", "inner"]);
    // Inner aggregates come first, so that each is declared before use.
    let order: Vec<&str> = m
        .aggregates
        .iter()
        .map(|a| a.ident.get().map(String::as_str).unwrap_or(""))
        .collect();
    assert_eq!(order, ["B", "A"]);
    assert_eq!(first(&m).max_bytes, 3);
}

#[test]
fn aggregate_rejected() {
    let cases = [(
        aggregate("A", &[("Bytes", "Blob")]) + &blob("1"),
        "member Bytes has a size that another value gives",
    )];
    for (types, message) in cases {
        let msg = unsupported(&aggregate_mission(
            &types,
            &(r#"<ParameterRefEntry parameterRef="N"/>"#.to_string()
                + AGG_ONLY),
        ));
        assert!(msg.contains(message), "{msg:?} does not say {message:?}");
    }
}

#[test]
fn aggregate_loop() {
    let types = aggregate("A", &[("X", "B")]) + &aggregate("B", &[("Y", "A")]);
    assert_loop(
        &aggregate_mission(&types, AGG_ONLY),
        "aggregate contains itself, a loop",
    );
}

#[test]
fn aggregate_size_from_an_earlier_member() {
    let types = aggregate("A", &[("N", "U8"), ("Data", "Blob")]) + &blob("8");
    let m = compile(&aggregate_mission(&types, AGG_ONLY));
    let Encoding::Aggregate(a) = &m.aggregates[0].enc else {
        panic!("not an aggregate");
    };
    let d = a.members[1].vtype.dyn_size().expect("a size from N");
    assert_eq!(
        (d.member.as_deref(), d.local.is_none(), d.max),
        (Some("n"), true, 255)
    );
    // Only earlier members count.
    let types = aggregate("A", &[("Data", "Blob"), ("N", "U8")]) + &blob("8");
    let msg = unsupported(&aggregate_mission(&types, AGG_ONLY));
    assert!(msg.contains("N is not an earlier member"), "{msg}");
}

#[test]
fn aggregate_criterion_on_aggregate() {
    let text = aggregate_mission(&aggregate("A", &[("X", "U8")]), AGG_ONLY);
    let text = compared_in_base(&text, AGG_ONLY, "Agg");
    let msg = unsupported(&text);
    assert!(msg.contains("which is an aggregate"), "{msg}");
}
