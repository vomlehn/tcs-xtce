//! Checks the readings of points XTCE leaves open that `--resolve-open`
//! chooses for checksum fields that aren't plain unsigned integers
//! (`check-field`), indirect entries chosen by a boolean
//! (`indirect-boolean`) or choosing a checksum field
//! (`indirect-checksum`), conditions on values decoded after them
//! (`forward-condition`), comparisons with a value that may be absent
//! (`absent-compare`), of a whole array or aggregate (`compare-whole`),
//! ordering booleans, strings and binary data (`order-kinds`), and of
//! values of different kinds (`compare-kinds`), and criteria on checksum
//! fields (`check-criteria`): each default refusal, and each other
//! reading's effect on the run-time codec.

mod xtce;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{Datum, Mission, NodeId};
use tcsxtce_parse::model::Error;
use tcsxtce_parse::setting::Spelling;
use xtce::{
    assert_invalid, assert_rejected, assert_unsupported, mission, resolved,
    runtime, try_compile_with, Options,
};

/// Decodes container P with the run-time codec and gives some of its
/// parameters' values.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `data`  - The packet.
/// * `names` - The parameters' names, in /Sat.
///
/// # Returns
///
/// Each value as Debug text, or `absent`.
///
/// # Errors
///
/// The kind of error decoding gives.
fn decoded(
    m: &Mission,
    data: &[u8],
    names: &[&str],
) -> Result<Vec<String>, &'static str> {
    decoded_as(m, "/Sat/P", data, names).map(|(_, v)| v)
}

/// Decodes a packet of a container with the run-time codec and gives
/// the container it is and some of its parameters' values.
///
/// # Arguments
///
/// * `m`         - The mission.
/// * `container` - The container's path; an abstract one is classified.
/// * `data`      - The packet.
/// * `names`     - The parameters' names, in /Sat.
///
/// # Returns
///
/// The container the packet is, and each value as Debug text, or
/// `absent`.
///
/// # Errors
///
/// The kind of error decoding gives.
fn decoded_as(
    m: &Mission,
    container: &str,
    data: &[u8],
    names: &[&str],
) -> Result<(NodeId, Vec<String>), &'static str> {
    let p = m.container(m.top(), container).unwrap();
    let mut scratch = m.scratch();
    let got = m.unpack(p, data, &mut scratch).map_err(|e| match e {
        tcsxtce_parse::dynxtce::RunError::Packet(p) => p.error.kind(),
        e => panic!("{e}"),
    })?;
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    Ok(names
        .iter()
        .map(|n| {
            let x = m.parameter(m.top(), &format!("/Sat/{n}")).unwrap();
            store
                .get(x)
                .map_or_else(|| "absent".to_string(), |d| format!("{d:?}"))
        })
        .collect::<Vec<String>>())
    .map(|v| (got, v))
}

/// Encodes container P with the run-time codec, some parameters set.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `vals` - Each parameter's name, in /Sat, and value.
///
/// # Returns
///
/// The packet's bytes.
///
/// # Errors
///
/// Why encoding failed, as text, with the error's kind.
fn encoded(m: &Mission, vals: &[(&str, Datum<'_>)]) -> Result<Vec<u8>, String> {
    encoded_as(m, "/Sat/P", vals)
}

/// Encodes a packet of a container with the run-time codec, some
/// parameters set.
///
/// # Arguments
///
/// * `m`         - The mission.
/// * `container` - The container's path.
/// * `vals`      - Each parameter's name, in /Sat, and value.
///
/// # Returns
///
/// The packet's bytes.
///
/// # Errors
///
/// Why encoding failed, as text, with the error's kind.
fn encoded_as(
    m: &Mission,
    container: &str,
    vals: &[(&str, Datum<'_>)],
) -> Result<Vec<u8>, String> {
    let p = m.container(m.top(), container).unwrap();
    let mut store = m.store();
    for (n, v) in vals {
        let x = m.parameter(m.top(), &format!("/Sat/{n}")).unwrap();
        store.set(x, *v).map_err(|e| format!("set {n}: {e:?}"))?;
    }
    let mut out = Buffer::with_capacity(64);
    m.pack(p, &store, &mut out)
        .map(|b| b.to_vec())
        .map_err(|e| match e {
            tcsxtce_parse::dynxtce::RunError::Packet(ref p) => {
                format!("pack: {}: {e}", p.error.kind())
            }
            e => format!("pack: {e}"),
        })
}

/// The types the documents here share: unsigned integers of 8 and 16
/// bits, a two's complement one of 8, and a 1-byte string.
const TYPES: &str = r#"
  <IntegerParameterType name="U8" signed="false">
    <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
  <IntegerParameterType name="U16" signed="false">
    <IntegerDataEncoding sizeInBits="16"/></IntegerParameterType>
  <IntegerParameterType name="S8" signed="true">
    <IntegerDataEncoding sizeInBits="8" encoding="twosComplement"/>
  </IntegerParameterType>
  <StringParameterType name="C1"><StringDataEncoding><SizeInBits>
    <Fixed><FixedValue>8</FixedValue></Fixed></SizeInBits>
  </StringDataEncoding></StringParameterType>"#;

/// A document with container P.
///
/// # Arguments
///
/// * `types`   - More of the ParameterTypeSet than [`TYPES`].
/// * `params`  - The ParameterSet's content.
/// * `binary`  - P's BinaryEncoding, or nothing.
/// * `entries` - P's EntryList content.
///
/// # Returns
///
/// The document.
fn packet(types: &str, params: &str, binary: &str, entries: &str) -> String {
    mission(
        &format!(
            "<ParameterTypeSet>{TYPES}{types}</ParameterTypeSet>\
             <ParameterSet>{params}</ParameterSet><ContainerSet>\
             <SequenceContainer name=\"P\">{binary}\
             <EntryList>{entries}</EntryList></SequenceContainer>\
             </ContainerSet>"
        ),
        "",
    )
}

/// A document whose P holds A, an unsigned byte, then K, of type `ktype`,
/// which holds the XOR of A.
///
/// # Arguments
///
/// * `types` - More of the ParameterTypeSet, such as K's type.
/// * `ktype` - K's type.
///
/// # Returns
///
/// The document.
fn xored(types: &str, ktype: &str) -> String {
    packet(
        types,
        &format!(
            r#"<Parameter name="A" parameterTypeRef="U8"/>
            <Parameter name="K" parameterTypeRef="{ktype}"/>"#
        ),
        r#"<BinaryEncoding><ErrorDetectCorrect><XOR parameterRef="K"/>
           </ErrorDetectCorrect></BinaryEncoding>"#,
        r#"<ParameterRefEntry parameterRef="A"/>
           <ParameterRefEntry parameterRef="K"/>"#,
    )
}

#[test]
fn a_signed_checksum_field_is_rejected_by_default() {
    let text = xored("", "S8");
    let got = resolved(&text, "").unwrap_err();
    assert!(got.contains("(undefined 75)"), "{got}");
    assert!(got.contains("check-field:reject rejects it"), "{got}");
    assert!(got.contains("its other resolution, raw-bits"), "{got}");
}

#[test]
fn a_signed_checksum_field_holds_the_check_in_its_raw_bits() {
    // A is F0, so K's raw bits are F0, which as two's complement is -16.
    let m = runtime(&xored("", "S8"), "check-field:raw-bits");
    assert_eq!(
        decoded(&m, &[0xf0, 0xf0], &["A", "K"]),
        Ok(vec!["Int(240)".into(), "Int(240)".into()])
    );
    assert_eq!(decoded(&m, &[0xf0, 0x0f], &["A"]), Err("BadChecksum"));
    assert_eq!(
        encoded(&m, &[("A", Datum::Int(0xf0))]),
        Ok(vec![0xf0, 0xf0])
    );
}

#[test]
fn a_calibrated_checksum_field_holds_the_check_in_its_raw_bits() {
    // K is 2x + 1, so its calibrated value 0x25 would be 0x12's; the raw
    // bits are the check.
    let cal = r#"<FloatParameterType name="Cal"><IntegerDataEncoding
          sizeInBits="8"><DefaultCalibrator><PolynomialCalibrator>
          <Term coefficient="1" exponent="0"/>
          <Term coefficient="2" exponent="1"/></PolynomialCalibrator>
          </DefaultCalibrator></IntegerDataEncoding></FloatParameterType>"#;
    let m = runtime(&xored(cal, "Cal"), "check-field:raw-bits");
    assert_eq!(
        decoded(&m, &[0x12, 0x12], &["A"]),
        Ok(vec!["Int(18)".into()])
    );
    assert_eq!(decoded(&m, &[0x12, 0x25], &["A"]), Err("BadChecksum"));
    assert_eq!(
        encoded(&m, &[("A", Datum::Int(0x12))]),
        Ok(vec![0x12, 0x12])
    );
}

#[test]
fn a_raw_checksum_field_must_be_most_significant_bit_first() {
    let lsb = r#"<IntegerParameterType name="L8" signed="false">
          <IntegerDataEncoding sizeInBits="8"
          bitOrder="leastSignificantBitFirst"/></IntegerParameterType>"#;
    let got = resolved(&xored(lsb, "L8"), "check-field:raw-bits").unwrap_err();
    assert!(got.contains("see Limitations"), "{got}");
    let float = r#"<FloatParameterType name="F32"><FloatDataEncoding
          sizeInBits="32"/></FloatParameterType>"#;
    let got =
        resolved(&xored(float, "F32"), "check-field:raw-bits").unwrap_err();
    assert!(got.contains("no IntegerDataEncoding"), "{got}");
}

/// A document whose P holds Sel, of type `stype`, then the parameter its
/// value names: Temp, a byte, or Volt, two.
///
/// # Arguments
///
/// * `types` - More of the ParameterTypeSet, such as Sel's type.
/// * `stype` - Sel's type.
///
/// # Returns
///
/// The document.
fn indirect(types: &str, stype: &str) -> String {
    packet(
        types,
        &format!(
            r#"<Parameter name="Sel" parameterTypeRef="{stype}"/>
            <Parameter name="Temp" parameterTypeRef="U8"/>
            <Parameter name="Volt" parameterTypeRef="U16"/>"#
        ),
        "",
        r#"<ParameterRefEntry parameterRef="Sel"/>
           <IndirectParameterRefEntry>
             <ParameterInstance parameterRef="Sel"/>
           </IndirectParameterRefEntry>"#,
    )
}

/// A boolean type whose strings are Temp and Volt.
const NAMING: &str = r#"<BooleanParameterType name="B" oneStringValue="Temp"
      zeroStringValue="Volt"><IntegerDataEncoding sizeInBits="8"/>
      </BooleanParameterType>"#;

#[test]
fn a_boolean_choosing_an_indirect_entry_is_rejected_by_default() {
    let got = resolved(&indirect(NAMING, "B"), "").unwrap_err();
    assert!(got.contains("(undefined 33)"), "{got}");
    assert!(got.contains("indirect-boolean:reject rejects it"), "{got}");
}

#[test]
fn a_boolean_names_a_parameter_by_its_strings() {
    let m = runtime(&indirect(NAMING, "B"), "indirect-boolean:string");
    assert_eq!(
        decoded(&m, &[1, 0x42], &["Temp", "Volt"]),
        Ok(vec!["Int(66)".into(), "absent".into()])
    );
    assert_eq!(
        decoded(&m, &[0, 0x12, 0x34], &["Temp", "Volt"]),
        Ok(vec!["absent".into(), "Int(4660)".into()])
    );
    assert_eq!(
        encoded(&m, &[("Sel", Datum::Bool(true)), ("Temp", Datum::Int(7))]),
        Ok(vec![1, 7])
    );
    // A string that names no parameter is unsupported: no validation
    // rule requires a parameter it names to exist.
    let odd = NAMING.replace("Volt\"", "Nothing\"");
    let text = indirect(&odd, "B");
    let opts = Options::resolving("indirect-boolean:string");
    match try_compile_with(&[&text], &opts) {
        Err(Error::Unsupported(m)) => {
            let m = m.render(Spelling::CommandLine);
            assert!(
                m.contains("reference 'Nothing'")
                    && m.contains("it is a string of /Sat/Sel"),
                "{m}"
            )
        }
        other => panic!("not refused as unsupported: {other:?}"),
    }
}

#[test]
fn values_that_cant_be_names_choose_no_indirect_entry() {
    let kinds = [
        (
            r#"<FloatParameterType name="T"><FloatDataEncoding
              sizeInBits="32"/></FloatParameterType>"#,
            "chosen by float value",
        ),
        (
            r#"<BinaryParameterType name="T"><BinaryDataEncoding><SizeInBits>
              <FixedValue>8</FixedValue></SizeInBits></BinaryDataEncoding>
              </BinaryParameterType>"#,
            "chosen by binary value",
        ),
        (
            r#"<RelativeTimeParameterType name="T"><Encoding>
              <IntegerDataEncoding sizeInBits="8"/></Encoding>
              </RelativeTimeParameterType>"#,
            "chosen by time value",
        ),
        (
            r#"<AggregateParameterType name="T"><MemberList>
              <Member name="M" typeRef="U8"/></MemberList>
              </AggregateParameterType>"#,
            "chosen by aggregate value",
        ),
        (
            r#"<ArrayParameterType name="T" arrayTypeRef="U8"><DimensionList>
              <Dimension><StartingIndex><FixedValue>0</FixedValue>
              </StartingIndex><EndingIndex><FixedValue>1</FixedValue>
              </EndingIndex></Dimension></DimensionList>
              </ArrayParameterType>"#,
            "chosen by array value",
        ),
    ];
    for (t, want) in kinds {
        assert_invalid(&indirect(t, "T"), want);
    }
}

#[test]
fn an_indirect_entry_may_not_choose_a_checksum_field() {
    // Sel names K, which holds the XOR of Sel.
    let text = packet(
        r#"<EnumeratedParameterType name="E"><IntegerDataEncoding
              sizeInBits="8"/><EnumerationList>
              <Enumeration value="1" label="K"/></EnumerationList>
              </EnumeratedParameterType>"#,
        r#"<Parameter name="Sel" parameterTypeRef="E"/>
           <Parameter name="K" parameterTypeRef="U8"/>"#,
        r#"<BinaryEncoding><ErrorDetectCorrect><XOR parameterRef="K"/>
           </ErrorDetectCorrect></BinaryEncoding>"#,
        r#"<ParameterRefEntry parameterRef="Sel"/>
           <IndirectParameterRefEntry>
             <ParameterInstance parameterRef="Sel"/>
           </IndirectParameterRefEntry>"#,
    );
    let got = resolved(&text, "").unwrap_err();
    assert!(got.contains("(undefined 76)"), "{got}");
    assert!(got.contains("indirect-checksum:reject rejects it"), "{got}");
}

#[test]
fn a_condition_on_a_value_decoded_after_it_is_an_issue() {
    // A is there when B, after it, is 1 (contradictory 79).
    let text = packet(
        "",
        r#"<Parameter name="A" parameterTypeRef="U8"/>
           <Parameter name="B" parameterTypeRef="U8"/>
           <Parameter name="Z" parameterTypeRef="U8"/>"#,
        "",
        r#"<ParameterRefEntry parameterRef="A"><IncludeCondition>
             <Comparison parameterRef="B" value="1"/></IncludeCondition>
           </ParameterRefEntry>
           <ParameterRefEntry parameterRef="B"/>"#,
    );
    assert_unsupported(&text, "(contradictory 79)");
    assert_unsupported(&text, "Green Book (5.8.4)");
    assert_rejected(&text, "forward-condition:reject");
    // One on a value the packet doesn't hold at all is undefined 168,
    // which the Green Book settles, not yet supported.
    let other = text.replace(
        r#"<Comparison parameterRef="B" value="1"/>"#,
        r#"<Comparison parameterRef="Z" value="1"/>"#,
    );
    let got = resolved(&other, "").unwrap_err();
    assert!(got.contains("which this packet doesn't carry"), "{got}");
    assert!(got.contains("(undefined 168;"), "{got}");
    assert!(got.contains("not yet supported"), "{got}");
    assert!(!got.contains("--resolve-open"), "{got}");
}

#[test]
fn restriction_criteria_on_the_derived_containers_own_entry_are_read_after_it()
{
    // D's criteria compare its own entry, ID, which follows its base's.
    let text = mission(
        &format!(
            r#"<ParameterTypeSet>{TYPES}</ParameterTypeSet><ParameterSet>
             <Parameter name="H" parameterTypeRef="U8"/>
             <Parameter name="ID" parameterTypeRef="U8"/></ParameterSet>
             <ContainerSet><SequenceContainer name="B" abstract="true">
             <EntryList><ParameterRefEntry parameterRef="H"/></EntryList>
             </SequenceContainer><SequenceContainer name="D"><EntryList>
             <ParameterRefEntry parameterRef="ID"/></EntryList>
             <BaseContainer containerRef="B"><RestrictionCriteria>
             <Comparison parameterRef="ID" value="3"/></RestrictionCriteria>
             </BaseContainer></SequenceContainer></ContainerSet>"#
        ),
        "",
    );
    // Decoding ID first and then testing it reads them as the Green Book
    // does, with no option (contradictory 17).
    assert_eq!(resolved(&text, ""), Ok(()));
    let e = tcsxtce_parse::resolve::Resolutions::parse([
        "forward-condition:decode-then-test",
    ])
    .unwrap_err();
    assert!(
        e.to_string().contains("no resolution 'decode-then-test'"),
        "{e}"
    );
}

/// A document whose P holds F, then B when F is 1, then A, then C when the
/// comparison `B <op> A` holds.
///
/// # Arguments
///
/// * `op` - The operator, as XML writes it.
///
/// # Returns
///
/// The document.
fn absent_pair(op: &str) -> String {
    packet(
        "",
        r#"<Parameter name="F" parameterTypeRef="U8"/>
           <Parameter name="B" parameterTypeRef="U8"/>
           <Parameter name="A" parameterTypeRef="U8"/>
           <Parameter name="C" parameterTypeRef="U8"/>"#,
        "",
        &format!(
            r#"<ParameterRefEntry parameterRef="F"/>
           <ParameterRefEntry parameterRef="B"><IncludeCondition>
             <Comparison parameterRef="F" value="1"/></IncludeCondition>
           </ParameterRefEntry>
           <ParameterRefEntry parameterRef="A"/>
           <ParameterRefEntry parameterRef="C"><IncludeCondition>
             <BooleanExpression><Condition>
               <ParameterInstanceRef parameterRef="B"/>
               <ComparisonOperator>{op}</ComparisonOperator>
               <ParameterInstanceRef parameterRef="A"/>
             </Condition></BooleanExpression></IncludeCondition>
           </ParameterRefEntry>"#
        ),
    )
}

#[test]
fn comparing_a_value_that_may_be_absent_is_rejected_by_default() {
    let got = resolved(&absent_pair("&lt;"), "").unwrap_err();
    assert!(got.contains("(undefined 34)"), "{got}");
    assert!(got.contains("absent-lowest, false"), "{got}");
}

#[test]
fn an_absent_value_is_below_any_or_compares_false() {
    let names = ["B", "A", "C"];
    let some = |v: &[&str]| Ok(v.iter().map(|s| s.to_string()).collect());
    for (op, reading, data, want) in [
        // B absent: below A, so B < A holds; with false, it doesn't.
        (
            "&lt;",
            "absent-lowest",
            &[0u8, 5, 7][..],
            ["absent", "Int(5)", "Int(7)"],
        ),
        ("&lt;", "false", &[0, 5, 7], ["absent", "Int(5)", "absent"]),
        // B != A holds with absent-lowest, and is false with false.
        (
            "!=",
            "absent-lowest",
            &[0, 5, 7],
            ["absent", "Int(5)", "Int(7)"],
        ),
        ("!=", "false", &[0, 5, 7], ["absent", "Int(5)", "absent"]),
        // B there: compared as any value is.
        (
            "&lt;",
            "false",
            &[1, 4, 5, 7],
            ["Int(4)", "Int(5)", "Int(7)"],
        ),
        (
            "&lt;",
            "absent-lowest",
            &[1, 9, 5],
            ["Int(9)", "Int(5)", "absent"],
        ),
    ] {
        let flag = format!("absent-compare:{reading}");
        let m = runtime(&absent_pair(op), &flag);
        assert_eq!(decoded(&m, data, &names), some(&want), "{op} {flag}");
    }
}

/// A document whose P holds F, then B when F is 1, then C when the
/// comparison `B <op> 5` holds.
///
/// # Arguments
///
/// * `op` - The operator, as XML writes it.
///
/// # Returns
///
/// The document.
fn absent_constant(op: &str) -> String {
    packet(
        "",
        r#"<Parameter name="F" parameterTypeRef="U8"/>
           <Parameter name="B" parameterTypeRef="U8"/>
           <Parameter name="C" parameterTypeRef="U8"/>"#,
        "",
        &format!(
            r#"<ParameterRefEntry parameterRef="F"/>
           <ParameterRefEntry parameterRef="B"><IncludeCondition>
             <Comparison parameterRef="F" value="1"/></IncludeCondition>
           </ParameterRefEntry>
           <ParameterRefEntry parameterRef="C"><IncludeCondition>
             <Comparison parameterRef="B" value="5"
                 comparisonOperator="{op}"/></IncludeCondition>
           </ParameterRefEntry>"#
        ),
    )
}

#[test]
fn comparing_a_value_that_may_be_absent_with_a_constant_is_rejected() {
    // Undefined 34: by default; tcs-xtce 0 read it as absent-lowest does.
    let text = absent_constant("&lt;");
    xtce::assert_rejected(&text, "absent-compare:reject");
    let got = resolved(&text, "absent-compare:reject").unwrap_err();
    assert!(got.contains("with a constant"), "{got}");
    assert!(got.contains("(undefined 34)"), "{got}");
    // A value that is always there is compared as before.
    let there = text.replace(
        r#"<IncludeCondition>
             <Comparison parameterRef="F" value="1"/></IncludeCondition>"#,
        "",
    );
    assert_eq!(resolved(&there, "absent-compare:reject"), Ok(()));
}

#[test]
fn an_absent_value_compared_with_a_constant_is_below_it_or_false() {
    let names = ["B", "C"];
    let some = |v: &[&str]| Ok(v.iter().map(|s| s.to_string()).collect());
    for (op, reading, data, want) in [
        // B absent: below 5 under absent-lowest and the tcs-xtce 0 pin, and
        // != it; false under false, != too.
        ("&lt;", "absent-lowest", &[0u8, 7][..], ["absent", "Int(7)"]),
        ("&lt;", "tcsxtce-0", &[0, 7], ["absent", "Int(7)"]),
        ("&lt;", "false", &[0], ["absent", "absent"]),
        ("!=", "absent-lowest", &[0, 7], ["absent", "Int(7)"]),
        ("!=", "false", &[0], ["absent", "absent"]),
        ("==", "absent-lowest", &[0], ["absent", "absent"]),
        ("&gt;", "false", &[0], ["absent", "absent"]),
        // B there: compared as any value is.
        ("&lt;", "false", &[1, 4, 7], ["Int(4)", "Int(7)"]),
        ("!=", "false", &[1, 5], ["Int(5)", "absent"]),
    ] {
        let flag = format!("absent-compare:{reading}");
        let m = runtime(&absent_constant(op), &flag);
        assert_eq!(decoded(&m, data, &names), some(&want), "{op} {flag}");
    }
}

#[test]
fn the_version_0_pin_refuses_a_comparison_of_two_values_as_it_did() {
    // tcs-xtce 0 read a comparison with a constant as absent-lowest does, but
    // refused a value that may be absent compared with another value. The
    // fixed-size string type C1, which these packets don't use, is read
    // as tcs-xtce 0 read it, as unused types are checked too; B, which
    // the packet may leave out, is read as absent, as tcs-xtce 0 read it.
    for pin in [
        "absent-compare:tcsxtce-0,string-fixed-padding:keep-padding,\
         left-out-read:tcsxtce-0",
        "all:tcsxtce-0",
    ] {
        let got =
            try_compile_with(&[&absent_pair("&lt;")], &Options::current(pin))
                .unwrap_err()
                .render(Spelling::CommandLine);
        assert!(got.contains("absent-compare:tcsxtce-0 rejects it"), "{got}");
        assert!(got.contains("absent-lowest, false"), "{got}");
        assert_eq!(
            try_compile_with(
                &[&absent_constant("&lt;")],
                &Options::current(pin)
            )
            .map(|_| ())
            .map_err(|e| e.render(Spelling::CommandLine)),
            Ok(()),
            "{pin}"
        );
    }
}

/// A document whose P holds Arr, two bytes, then X when Arr compares so
/// with a value.
///
/// # Arguments
///
/// * `op`    - The operator, as XML writes it.
/// * `value` - The value, as JSON.
///
/// # Returns
///
/// The document.
fn whole(op: &str, value: &str) -> String {
    packet(
        r#"<ArrayParameterType name="Pair" arrayTypeRef="U8"><DimensionList>
          <Dimension><StartingIndex><FixedValue>0</FixedValue>
          </StartingIndex><EndingIndex><FixedValue>1</FixedValue>
          </EndingIndex></Dimension></DimensionList></ArrayParameterType>
          <AggregateParameterType name="Two"><MemberList>
          <Member name="Lo" typeRef="U8"/><Member name="Hi" typeRef="U8"/>
          </MemberList></AggregateParameterType>"#,
        r#"<Parameter name="Arr" parameterTypeRef="Pair"/>
           <Parameter name="Agg" parameterTypeRef="Two"/>
           <Parameter name="X" parameterTypeRef="U8"/>"#,
        "",
        &format!(
            r#"<ParameterRefEntry parameterRef="Arr"/>
           <ParameterRefEntry parameterRef="Agg"/>
           <ParameterRefEntry parameterRef="X"><IncludeCondition>
             <Comparison comparisonOperator="{op}" value='{value}'/>
             </IncludeCondition></ParameterRefEntry>"#
        ),
    )
}

#[test]
fn comparing_a_whole_array_is_rejected_by_default() {
    let text = whole("==", "[1, 2]")
        .replace("<Comparison ", "<Comparison parameterRef=\"Arr\" ");
    let got = resolved(&text, "").unwrap_err();
    assert!(got.contains("(undefined 77)"), "{got}");
    assert!(got.contains("its other resolution, json-equal"), "{got}");
}

#[test]
fn a_whole_array_or_aggregate_equals_a_json_value() {
    let at = |name: &str, op: &str, v: &str| {
        whole(op, v).replace(
            "<Comparison ",
            &format!("<Comparison parameterRef=\"{name}\" "),
        )
    };
    let flag = "compare-whole:json-equal";
    for (name, op, v, data, there) in [
        ("Arr", "==", "[1, 2]", [1u8, 2, 0, 0, 9], true),
        ("Arr", "==", "[1, 2]", [1, 3, 0, 0, 9], false),
        ("Arr", "!=", "[1, 2]", [1, 3, 0, 0, 9], true),
        ("Arr", "!=", "[1, 2]", [1, 2, 0, 0, 9], false),
        ("Agg", "==", r#"{"Lo": 3, "Hi": 4}"#, [0, 0, 3, 4, 9], true),
        ("Agg", "==", r#"{"Lo": 3, "Hi": 4}"#, [0, 0, 3, 5, 9], false),
    ] {
        let m = runtime(&at(name, op, v), flag);
        let want = if there { "Int(9)" } else { "absent" };
        assert_eq!(
            decoded(&m, &data, &["X"]),
            Ok(vec![want.to_string()]),
            "{name} {op} {v}"
        );
    }
    // Ordered, or with a member left out, it is refused.
    let got = resolved(&at("Arr", "&lt;", "[1, 2]"), flag).unwrap_err();
    assert!(got.contains("only with == and !="), "{got}");
    let got = resolved(&at("Agg", "==", r#"{"Lo": 3}"#), flag).unwrap_err();
    assert!(got.contains("leaves out member 'Hi'"), "{got}");
}

/// A document whose P holds S, a 1-byte string, Bo, a boolean byte, Bin,
/// two bytes of binary data, and T, a boolean held as a 1-byte string,
/// then X when a comparison holds.
///
/// # Arguments
///
/// * `cmp` - The comparison, a Comparison element.
///
/// # Returns
///
/// The document.
fn ordered(cmp: &str) -> String {
    packet(
        r#"<BooleanParameterType name="Bo"><IntegerDataEncoding
          sizeInBits="8"/></BooleanParameterType>
          <BinaryParameterType name="Bin"><BinaryDataEncoding><SizeInBits>
          <FixedValue>16</FixedValue></SizeInBits></BinaryDataEncoding>
          </BinaryParameterType>
          <BooleanParameterType name="T" oneStringValue="Y"
          zeroStringValue="N"><StringDataEncoding><SizeInBits><Fixed>
          <FixedValue>8</FixedValue></Fixed></SizeInBits>
          </StringDataEncoding></BooleanParameterType>"#,
        r#"<Parameter name="S" parameterTypeRef="C1"/>
           <Parameter name="Bo" parameterTypeRef="Bo"/>
           <Parameter name="Bin" parameterTypeRef="Bin"/>
           <Parameter name="T" parameterTypeRef="T"/>
           <Parameter name="X" parameterTypeRef="U8"/>"#,
        "",
        &format!(
            r#"<ParameterRefEntry parameterRef="S"/>
           <ParameterRefEntry parameterRef="Bo"/>
           <ParameterRefEntry parameterRef="Bin"/>
           <ParameterRefEntry parameterRef="T"/>
           <ParameterRefEntry parameterRef="X"><IncludeCondition>
             {cmp}</IncludeCondition></ParameterRefEntry>"#
        ),
    )
}

#[test]
fn ordering_a_string_is_rejected_by_default() {
    let text = ordered(
        r#"<Comparison parameterRef="S" comparisonOperator="&lt;"
           value="M"/>"#,
    );
    let got = resolved(&text, "").unwrap_err();
    assert!(got.contains("(undefined 78)"), "{got}");
    assert!(got.contains("its other resolution, natural"), "{got}");
}

#[test]
fn booleans_strings_and_binary_data_have_a_natural_order() {
    let flag = "order-kinds:natural";
    // Packets: S, Bo, Bin (2 bytes), T, then X, 9.
    let a = [b'A', 0, 1, 2, b'N', 9];
    let z = [b'Z', 1, 1, 3, b'Y', 9];
    for (cmp, data, there) in [
        // A is before M by code point; Z isn't.
        (
            r#"parameterRef="S" comparisonOperator="&lt;" value="M""#,
            a,
            true,
        ),
        (
            r#"parameterRef="S" comparisonOperator="&lt;" value="M""#,
            z,
            false,
        ),
        // False is before true.
        (
            r#"parameterRef="Bo" comparisonOperator=">" value="false""#,
            z,
            true,
        ),
        (
            r#"parameterRef="Bo" comparisonOperator=">" value="false""#,
            a,
            false,
        ),
        // 0103 is after 0102, by its last byte; 0102 isn't.
        (
            r#"parameterRef="Bin" comparisonOperator=">" value="0102""#,
            z,
            true,
        ),
        (
            r#"parameterRef="Bin" comparisonOperator=">" value="0102""#,
            a,
            false,
        ),
        // 01 is the start of 0102, so before it.
        (
            r#"parameterRef="Bin" comparisonOperator=">" value="01""#,
            a,
            true,
        ),
        // The raw text N is before O; Y isn't.
        (
            r#"parameterRef="T" useCalibratedValue="false"
               comparisonOperator="&lt;" value="O""#,
            a,
            true,
        ),
        (
            r#"parameterRef="T" useCalibratedValue="false"
               comparisonOperator="&lt;" value="O""#,
            z,
            false,
        ),
    ] {
        let m = runtime(&ordered(&format!("<Comparison {cmp}/>")), flag);
        let want = if there { "Int(9)" } else { "absent" };
        assert_eq!(decoded(&m, &data, &["X"]), Ok(vec![want.into()]), "{cmp}");
    }
    // Two strings are ordered alike.
    let two = |op: &str| {
        ordered(&format!(
            r#"<BooleanExpression><Condition>
             <ParameterInstanceRef parameterRef="S"/>
             <ComparisonOperator>{op}</ComparisonOperator>
             <ParameterInstanceRef parameterRef="S" instance="0"/>
             </Condition></BooleanExpression>"#
        ))
    };
    let m = runtime(&two("&lt;="), flag);
    assert_eq!(decoded(&m, &a, &["X"]), Ok(vec!["Int(9)".into()]));
    let m = runtime(&two("&lt;"), flag);
    assert_eq!(decoded(&m, &a, &["X"]), Ok(vec!["absent".into()]));
}

#[test]
fn values_of_different_kinds_are_not_compared() {
    let text = ordered(
        r#"<BooleanExpression><Condition>
             <ParameterInstanceRef parameterRef="S"/>
             <ComparisonOperator>==</ComparisonOperator>
             <ParameterInstanceRef parameterRef="Bo"/>
             </Condition></BooleanExpression>"#,
    );
    // Undefined 79: a string with a boolean has no reading; each reading
    // refuses it, and none is offered.
    for reading in ["reject", "numeric", "same-kind"] {
        let flag: &'static str =
            Box::leak(format!("compare-kinds:{reading}").into());
        let got = resolved(&text, flag).unwrap_err();
        assert!(got.contains("(undefined 79)"), "{got}");
        assert!(got.contains("tcs-xtce has no reading of it"), "{got}");
        assert!(got.contains(&format!("{flag} rejects it")), "{got}");
        assert!(got.ends_with("change the document"), "{got}");
    }
    // The tcsxtce-0 pins refuse it, as tcs-xtce 0 did.
    let got = resolved(&text, "").unwrap_err();
    assert!(got.contains("compare-kinds:tcsxtce-0 rejects it"), "{got}");
}

/// A document whose P holds I, a signed byte, G, a float whose raw
/// value is a signed byte halved, and U, an unsigned byte of another
/// type than I's, then X when a comparison of two of them holds.
///
/// # Arguments
///
/// * `a`  - The first parameter compared.
/// * `op` - The operator, escaped for XML.
/// * `b`  - The second.
///
/// # Returns
///
/// The document.
fn numbers(a: &str, op: &str, b: &str) -> String {
    packet(
        r#"<FloatParameterType name="Half"><IntegerDataEncoding
          sizeInBits="8" encoding="twosComplement"><DefaultCalibrator>
          <PolynomialCalibrator><Term coefficient="0.5" exponent="1"/>
          </PolynomialCalibrator></DefaultCalibrator>
          </IntegerDataEncoding></FloatParameterType>"#,
        r#"<Parameter name="I" parameterTypeRef="S8"/>
           <Parameter name="G" parameterTypeRef="Half"/>
           <Parameter name="U" parameterTypeRef="U8"/>
           <Parameter name="X" parameterTypeRef="U8"/>"#,
        "",
        &format!(
            r#"<ParameterRefEntry parameterRef="I"/>
           <ParameterRefEntry parameterRef="G"/>
           <ParameterRefEntry parameterRef="U"/>
           <ParameterRefEntry parameterRef="X"><IncludeCondition>
             <BooleanExpression><Condition>
             <ParameterInstanceRef parameterRef="{a}"/>
             <ComparisonOperator>{op}</ComparisonOperator>
             <ParameterInstanceRef parameterRef="{b}"/>
             </Condition></BooleanExpression>
             </IncludeCondition></ParameterRefEntry>"#
        ),
    )
}

#[test]
fn an_integer_and_a_float_compare_exactly_under_numeric() {
    // Undefined 79: refused by default; compare-kinds:numeric compares
    // them as their values do. G is its raw byte halved: raw 5 is 2.5.
    let text = numbers("I", "&lt;", "G");
    let got = resolved(&text, "compare-kinds:reject").unwrap_err();
    assert!(got.contains("(undefined 79)"), "{got}");
    assert!(got.contains("an integer and a float"), "{got}");
    assert!(got.contains("compare-kinds:reject rejects it"), "{got}");
    // Only numeric reads it, so only numeric is offered: not same-kind,
    // nor the tcsxtce-0 pin, which gives same-kind.
    assert!(
        got.contains("--resolve-open compare-kinds:numeric"),
        "{got}"
    );
    assert!(!got.contains("same-kind"), "{got}");
    assert!(!got.contains("tcsxtce-0"), "{got}");
    let flag = "compare-kinds:numeric";
    for (a, op, b, i, g, there) in [
        ("I", "&lt;", "G", 2, 5, true),
        ("I", "&lt;", "G", 3, 5, false),
        ("I", "&gt;", "G", 3, 5, true),
        ("I", "==", "G", 2, 4, true),
        ("I", "!=", "G", 2, 5, true),
        ("I", "&gt;=", "G", -3, -5, false),
        ("I", "&lt;=", "G", -3, -5, true),
        // The float first.
        ("G", "&gt;", "I", 2, 5, true),
        ("G", "&lt;=", "I", 2, 5, false),
        ("G", "==", "I", 2, 4, true),
    ] {
        let m = runtime(&numbers(a, op, b), flag);
        let data = [i as u8, g as u8, 0, 9];
        let want = if there { "Int(9)" } else { "absent" };
        assert_eq!(
            decoded(&m, &data, &["X"]),
            Ok(vec![want.into()]),
            "{a} {op} {b} with I {i}, G's raw {g}"
        );
    }
}

#[test]
fn same_kind_refuses_an_integer_and_a_float() {
    // Undefined 79: compare-kinds:same-kind refuses an integer with a
    // float, as reject does and tcs-xtce did before 1.0, whichever side
    // the float is on, and names numeric, the reading that compares them.
    for (a, b) in [("I", "G"), ("G", "I")] {
        let text = numbers(a, "&lt;", b);
        let got = resolved(&text, "compare-kinds:same-kind").unwrap_err();
        assert!(got.contains("(undefined 79)"), "{got}");
        assert!(got.contains("an integer and a float"), "{got}");
        assert!(got.contains("compare-kinds:same-kind rejects it"), "{got}");
        assert!(
            got.contains("--resolve-open compare-kinds:numeric"),
            "{got}"
        );
        // The tcsxtce-0 pins give same-kind, and so refuse it too, as
        // tcs-xtce 0 did.
        for pin in ["compare-kinds:tcsxtce-0", "all:tcsxtce-0"] {
            let got = resolved(&text, pin).unwrap_err();
            assert!(got.contains("(undefined 79)"), "{pin}: {got}");
            assert!(
                got.contains(
                    "compare-kinds:tcsxtce-0 rejects it, as tcs-xtce \
                              0 did"
                ),
                "{pin}: {got}"
            );
            assert!(
                got.contains("--resolve-open compare-kinds:numeric"),
                "{pin}: {got}"
            );
        }
    }
}

/// Checks that two integers of different types, I, a signed byte, and
/// U, an unsigned byte, compare by value under a reading: decodes X
/// where I < U holds for several values, including those where the two
/// bytes' bits would compare the other way.
///
/// # Arguments
///
/// * `text`  - The document, whose X is present when I < U.
/// * `flags` - The `--resolve-open` readings.
fn integers_compare_by_value(text: &str, flags: &str) {
    let m = runtime(text, flags);
    for (i, u, there) in [
        // -1 < 1, though -1's byte, 0xFF, is above 1's.
        (0xFF, 1, true),
        // 1 < 255, though 255's byte read as signed is -1.
        (1, 0xFF, true),
        (2, 1, false),
        // -128 < 0, and 127 < 128.
        (0x80, 0, true),
        (0x7F, 0x80, true),
        (0x7F, 0x7F, false),
    ] {
        let want = if there { "Int(9)" } else { "absent" };
        assert_eq!(
            decoded(&m, &[i, 0, u, 9], &["X"]),
            Ok(vec![want.into()]),
            "{flags}: I {i:#x} < U {u:#x}"
        );
    }
}

#[test]
fn integers_of_different_types_compare_under_numeric_and_same_kind() {
    // Undefined 79: the schema assumes the value compared with is "of the
    // same type"; two integers of different ParameterTypes are refused by
    // default, and compared as numbers under compare-kinds:numeric and
    // compare-kinds:same-kind.
    let text = numbers("I", "&lt;", "U");
    let got = resolved(&text, "compare-kinds:reject").unwrap_err();
    assert!(got.contains("(undefined 79)"), "{got}");
    assert!(got.contains("integers of different types"), "{got}");
    assert!(got.contains("numeric, same-kind"), "{got}");
    // tcs-xtce 0 compared them, as the tcsxtce-0 pin, same-kind, does.
    assert!(got.contains("took by default, same-kind"), "{got}");
    assert_rejected(&text, "compare-kinds:reject");
    // Two values of one type are compared as before.
    let same = numbers("I", "&lt;", "I");
    assert_eq!(resolved(&same, "compare-kinds:reject"), Ok(()));
    for flags in [
        "compare-kinds:numeric",
        "compare-kinds:same-kind",
        "compare-kinds:tcsxtce-0",
    ] {
        assert_eq!(resolved(&text, flags), Ok(()), "{flags}");
        integers_compare_by_value(&text, flags);
    }
    // all:tcsxtce-0 alone, which runtime() always gives first.
    assert_eq!(resolved(&text, "all:tcsxtce-0"), Ok(()));
    integers_compare_by_value(&text, "");
}

/// A document whose abstract container P holds A, then K, the XOR of A;
/// D, derived from P, is a packet whose K is 5, and E, also derived from
/// P, one whose A is 9. Inc, included by Q after Q's own A and K, holds
/// B, then C, and requires Q's K to be 5.
///
/// # Arguments
///
/// * `d_entries` - D's entries.
///
/// # Returns
///
/// The document.
fn identified(d_entries: &str) -> String {
    mission(
        &format!(
            r#"<ParameterTypeSet>{TYPES}</ParameterTypeSet><ParameterSet>
             <Parameter name="A" parameterTypeRef="U8"/>
             <Parameter name="K" parameterTypeRef="U8"/>
             <Parameter name="B" parameterTypeRef="U8"/>
             <Parameter name="C" parameterTypeRef="U8"/></ParameterSet>
             <ContainerSet><SequenceContainer name="P" abstract="true">
             <BinaryEncoding><ErrorDetectCorrect><XOR parameterRef="K"/>
             </ErrorDetectCorrect></BinaryEncoding><EntryList>
             <ParameterRefEntry parameterRef="A"/>
             <ParameterRefEntry parameterRef="K"/></EntryList>
             </SequenceContainer>
             <SequenceContainer name="D"><EntryList>{d_entries}</EntryList>
             <BaseContainer containerRef="P"><RestrictionCriteria>
             <Comparison parameterRef="K" value="5"/></RestrictionCriteria>
             </BaseContainer></SequenceContainer>
             <SequenceContainer name="E"><EntryList/>
             <BaseContainer containerRef="P"><RestrictionCriteria>
             <Comparison parameterRef="A" value="9"/></RestrictionCriteria>
             </BaseContainer></SequenceContainer>
             <SequenceContainer name="Ib" abstract="true"><EntryList>
             <ParameterRefEntry parameterRef="B"/></EntryList>
             </SequenceContainer>
             <SequenceContainer name="Inc" abstract="true"><EntryList>
             <ParameterRefEntry parameterRef="C"/></EntryList>
             <BaseContainer containerRef="Ib"><RestrictionCriteria>
             <Comparison parameterRef="K" value="5"/></RestrictionCriteria>
             </BaseContainer></SequenceContainer>
             <SequenceContainer name="Q"><BinaryEncoding>
             <ErrorDetectCorrect><XOR parameterRef="K"/>
             </ErrorDetectCorrect></BinaryEncoding><EntryList>
             <ParameterRefEntry parameterRef="A"/>
             <ParameterRefEntry parameterRef="K"/>
             <ContainerRefEntry containerRef="Inc"/></EntryList>
             </SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

#[test]
fn a_criterion_on_a_checksum_field_is_rejected_by_default() {
    let got = resolved(&identified(""), "").unwrap_err();
    assert!(got.contains("(undefined 31)"), "{got}");
    assert!(got.contains("check-criteria:reject rejects it"), "{got}");
    assert!(got.contains("its other resolution, computed"), "{got}");
}

#[test]
fn a_criterion_on_a_checksum_field_reads_the_value_computed() {
    let m = runtime(&identified(""), "check-criteria:computed");
    let d = m.container(m.top(), "/Sat/D").unwrap();
    let e = m.container(m.top(), "/Sat/E").unwrap();
    // A is 5, so K, its XOR, is 5: a D.
    assert_eq!(
        decoded_as(&m, "/Sat/P", &[5, 5], &["A"]),
        Ok((d, vec!["Int(5)".into()]))
    );
    assert_eq!(
        decoded_as(&m, "/Sat/P", &[9, 9], &["A"]).map(|g| g.0),
        Ok(e)
    );
    // K is 4, and matches no packet; K isn't A's XOR, which the check
    // finds first.
    assert_eq!(decoded_as(&m, "/Sat/P", &[4, 4], &[]), Err("NoMatch"));
    assert_eq!(decoded_as(&m, "/Sat/P", &[5, 6], &[]), Err("BadChecksum"));
    assert_eq!(decoded_as(&m, "/Sat/D", &[4, 4], &[]), Err("Mismatch"));
    assert_eq!(decoded_as(&m, "/Sat/D", &[5, 6], &[]), Err("BadChecksum"));
    // Encoding computes K, then checks it.
    assert_eq!(
        encoded_as(&m, "/Sat/D", &[("A", Datum::Int(5))]),
        Ok(vec![5, 5])
    );
    let got = encoded_as(&m, "/Sat/D", &[("A", Datum::Int(4))]).unwrap_err();
    assert!(got.contains("Mismatch"), "{got}");
    // An included container's RestrictionCriteria likewise.
    let q = |a: i128| {
        encoded_as(
            &m,
            "/Sat/Q",
            &[
                ("A", Datum::Int(a)),
                ("B", Datum::Int(1)),
                ("C", Datum::Int(2)),
            ],
        )
    };
    assert_eq!(q(5), Ok(vec![5, 5, 1, 2]));
    assert!(q(4).unwrap_err().contains("Mismatch"));
    let names = ["B", "C"];
    assert_eq!(
        decoded_as(&m, "/Sat/Q", &[5, 5, 1, 2], &names).map(|g| g.1),
        Ok(vec!["Int(1)".into(), "Int(2)".into()])
    );
    assert_eq!(
        decoded_as(&m, "/Sat/Q", &[4, 4, 1, 2], &[]),
        Err("Mismatch")
    );
    assert_eq!(
        decoded_as(&m, "/Sat/Q", &[5, 6, 1, 2], &[]),
        Err("BadChecksum")
    );
}

#[test]
fn a_criterion_on_a_checksum_field_may_not_decide_the_layout() {
    // D's criterion on K decides whether D's B follows: a cycle, under
    // both readings.
    let text = identified(r#"<ParameterRefEntry parameterRef="B"/>"#);
    for flag in ["", "check-criteria:computed"] {
        let got = resolved(&text, flag).unwrap_err();
        assert!(got.contains("decides which entries"), "{flag}: {got}");
    }
    // As does an IncludeCondition on it.
    let text = packet(
        "",
        r#"<Parameter name="A" parameterTypeRef="U8"/>
           <Parameter name="K" parameterTypeRef="U8"/>
           <Parameter name="B" parameterTypeRef="U8"/>"#,
        r#"<BinaryEncoding><ErrorDetectCorrect><XOR parameterRef="K"/>
           </ErrorDetectCorrect></BinaryEncoding>"#,
        r#"<ParameterRefEntry parameterRef="A"/>
           <ParameterRefEntry parameterRef="K"/>
           <ParameterRefEntry parameterRef="B"><IncludeCondition>
             <Comparison parameterRef="K" value="5"/></IncludeCondition>
           </ParameterRefEntry>"#,
    );
    for flag in ["", "check-criteria:computed"] {
        let got = resolved(&text, flag).unwrap_err();
        assert!(got.contains("an IncludeCondition on checksum"), "{got}");
    }
}
