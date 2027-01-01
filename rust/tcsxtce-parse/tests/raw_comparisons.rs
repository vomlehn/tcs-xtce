//! Tests of comparisons with `useCalibratedValue="false"`, which read a
//! value's raw value: what compiles, what is refused, and what the
//! run-time codec makes of the demo's `RawCompared` and `RawAlarmed`
//! packets.

mod demo;
mod xtce;

mod common;

use std::fs::File;
use std::path::PathBuf;
use tcsxtce_parse::dynxtce::numbered;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce;
use xtce::{compile, invalid, mission, unsupported};

/// The types the tests use: `Cal`, an integer with a calibrator; `Txt`, a
/// boolean held as the text `up` or `dn`; `Flag`, a boolean held as an
/// integer; `Pair`, an aggregate whose member `M` is a `Cal`; and `U8`.
const TYPES: &str = r#"
  <ParameterTypeSet>
    <IntegerParameterType name="Cal" sizeInBits="16">
      <IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
        <PolynomialCalibrator><Term coefficient="1" exponent="0"/>
          <Term coefficient="2" exponent="1"/></PolynomialCalibrator>
      </DefaultCalibrator></IntegerDataEncoding>
    </IntegerParameterType>
    <BooleanParameterType name="Txt" oneStringValue="up"
        zeroStringValue="dn">
      <StringDataEncoding><SizeInBits><Fixed><FixedValue>16</FixedValue>
      </Fixed></SizeInBits></StringDataEncoding>
    </BooleanParameterType>
    <BooleanParameterType name="Flag">
      <IntegerDataEncoding sizeInBits="8"/>
    </BooleanParameterType>
    <AggregateParameterType name="Pair"><MemberList>
      <Member name="M" typeRef="Cal"/>
    </MemberList></AggregateParameterType>
    <IntegerParameterType name="U8">
      <IntegerDataEncoding sizeInBits="8"/>
    </IntegerParameterType>
  </ParameterTypeSet>"#;

/// Builds a mission whose container `P` holds `X` (a `Cal`), `T` (a
/// `Txt`), `F` (a `Flag`), `Ap` (a `Pair`), then `Y`, a `U8` included when
/// `cond` holds.
///
/// # Arguments
///
/// * `cond` - The XML inside `Y`'s IncludeCondition.
/// * `x`    - XML put inside `X`'s type, such as an alarm; usually nothing.
///
/// # Returns
///
/// The document.
fn doc(cond: &str, x: &str) -> String {
    let types = TYPES.replace(
        "</IntegerDataEncoding>\n    </IntegerParameterType>\n    \
         <BooleanParameterType name=\"Txt\"",
        &format!(
            "</IntegerDataEncoding>{x}\n    </IntegerParameterType>\n    \
             <BooleanParameterType name=\"Txt\""
        ),
    );
    mission(
        &format!(
            r#"{types}
            <ParameterSet>
              <Parameter name="X" parameterTypeRef="Cal"/>
              <Parameter name="T" parameterTypeRef="Txt"/>
              <Parameter name="F" parameterTypeRef="Flag"/>
              <Parameter name="Ap" parameterTypeRef="Pair"/>
              <Parameter name="Y" parameterTypeRef="U8"/>
            </ParameterSet>
            <ContainerSet>
              <SequenceContainer name="P"><EntryList>
                <ParameterRefEntry parameterRef="X"/>
                <ParameterRefEntry parameterRef="T"/>
                <ParameterRefEntry parameterRef="F"/>
                <ParameterRefEntry parameterRef="Ap"/>
                <ParameterRefEntry parameterRef="Y">
                  <IncludeCondition>{cond}</IncludeCondition>
                </ParameterRefEntry>
              </EntryList></SequenceContainer>
            </ContainerSet>"#
        ),
        "",
    )
}

/// Builds a raw Comparison.
///
/// # Arguments
///
/// * `param` - The parameter compared.
/// * `op`    - The operator, as XML gives it.
/// * `value` - The constant.
///
/// # Returns
///
/// The Comparison's XML.
fn raw(param: &str, op: &str, value: &str) -> String {
    format!(
        r#"<Comparison parameterRef="{param}" value="{value}"
             comparisonOperator="{op}" useCalibratedValue="false"/>"#
    )
}

#[test]
fn raw_values_of_every_kind_compile() {
    for cond in [
        raw("X", "&gt;=", "100"),
        raw("T", "==", "up"),
        raw("T", "!=", "dn"),
        raw("F", "==", "2"),
    ] {
        compile(&doc(&cond, ""));
    }
}

#[test]
fn a_raw_constant_must_fit_the_encoding() {
    let msg = invalid(&doc(&raw("X", "==", "256"), ""));
    assert!(msg.contains("encoding"), "{msg}");
    let msg = invalid(&doc(&raw("X", "==", "2.5"), ""));
    assert!(msg.contains("raw value"), "{msg}");
}

/// A float's value in a comparison, calibrated or raw, is read in XML
/// Schema 1.0's form for a double; the forms only Python's `float()` or
/// XML Schema 1.1 take, which the reader once took, are refused.
#[test]
fn a_float_constant_takes_only_the_xml_schema_double_forms() {
    let float_doc = |raw_cmp: bool, value: &str| {
        let types = r#"<FloatParameterType name="G">
              <FloatDataEncoding sizeInBits="64"/></FloatParameterType>
            <IntegerParameterType name="U8">
              <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>"#;
        mission(
            &format!(
                r#"<ParameterTypeSet>{types}</ParameterTypeSet>
                <ParameterSet>
                  <Parameter name="X" parameterTypeRef="G"/>
                  <Parameter name="Y" parameterTypeRef="U8"/>
                </ParameterSet>
                <ContainerSet>
                  <SequenceContainer name="P"><EntryList>
                    <ParameterRefEntry parameterRef="X"/>
                    <ParameterRefEntry parameterRef="Y">
                      <IncludeCondition><Comparison parameterRef="X"
                        value="{value}" comparisonOperator="&lt;"
                        useCalibratedValue="{}"/></IncludeCondition>
                    </ParameterRefEntry>
                  </EntryList></SequenceContainer>
                </ContainerSet>"#,
                !raw_cmp
            ),
            "",
        )
    };
    for raw_cmp in [false, true] {
        for text in ["1_000.5", "1e", "0x10", "inf", "+INF", "nan", "1\u{a0}"] {
            let msg = invalid(&float_doc(raw_cmp, text));
            assert!(
                msg.contains("is not a number in XML Schema 1.0's form"),
                "{text:?}: {msg}"
            );
        }
        for text in ["INF", "-INF", "NaN", "1e3", "-.5", "+1.", " 2 "] {
            compile(&float_doc(raw_cmp, text));
        }
    }
}

/// An integer's value in a comparison may have XML's white space around
/// it, and no other.
#[test]
fn an_integer_constant_refuses_other_space() {
    let msg = invalid(&doc(&raw("X", "==", "5\u{a0}"), ""));
    assert!(msg.contains("raw value"), "{msg}");
    compile(&doc(&raw("X", "==", " 5\n"), ""));
}

/// Builds the mission of [`doc`] with `X`'s encoding 96 bits wide.
///
/// # Arguments
///
/// * `cond` - The XML inside `Y`'s IncludeCondition.
///
/// # Returns
///
/// The document.
fn wide_doc(cond: &str) -> String {
    doc(cond, "").replacen(
        r#"<IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>"#,
        r#"<IntegerDataEncoding sizeInBits="96"><DefaultCalibrator>"#,
        1,
    )
}

#[test]
fn a_raw_value_of_more_than_64_bits_is_kept() {
    compile(&wide_doc(&raw("X", "&gt;=", "18446744073709551616")));
    let msg =
        invalid(&wide_doc(&raw("X", "==", "79228162514264337593543950336")));
    assert!(msg.contains("encoding"), "{msg}");
}

#[test]
fn a_text_boolean_compares_its_strings_exactly() {
    let msg = invalid(&doc(&raw("T", "==", "true"), ""));
    assert!(msg.contains("raw value"), "{msg}");
    let msg = unsupported(&doc(&raw("T", "&lt;", "up"), ""));
    assert!(msg.contains("<"), "{msg}");
}

#[test]
fn a_kept_raw_value_of_a_member_compiles() {
    compile(&doc(&raw("Ap.M", "==", "3"), ""));
}

#[test]
fn an_alarm_on_a_raw_value_keeps_it_in_the_record() {
    let alarm = r#"<ContextAlarmList><ContextAlarm>
        <StaticAlarmRanges><WarningRange minInclusive="5"/>
        </StaticAlarmRanges>
        <ContextMatch><Comparison parameterRef="F" value="2"
          useCalibratedValue="false"/></ContextMatch>
      </ContextAlarm></ContextAlarmList>"#;
    let m = compile(&doc(&raw("X", "==", "3"), alarm));
    let kept =
        m.nodes.iter().map(|n| n.get(&m.recs)).any(|n| {
            !n.alarms.is_empty() && !n.record_raws(&m.recs).is_empty()
        });
    assert!(kept, "no record keeps the raw value its alarm compares");
}

#[test]
fn the_run_time_codec_alarms_on_raw_values() {
    let mut m = demo();
    common::set_algorithms(&mut m);
    let top = m.top();
    let root = m.container(top, "/Demo/CCSDSPacket").unwrap();
    for (hex, level, valid) in [
        (
            "0a51c02a000865010203040705c832",
            dynxtce::AlarmLevel::Critical,
            Some(true),
        ),
        (
            "0a51c02a0008650000000007059632",
            dynxtce::AlarmLevel::Warning,
            Some(true),
        ),
        (
            "0a51c02a00083c0102030408053232",
            dynxtce::AlarmLevel::Normal,
            Some(false),
        ),
    ] {
        let mut scratch = m.scratch();
        let n = m.unpack(root, &bytes(hex), &mut scratch).unwrap();
        assert_eq!(m.path_of_node(n), "/Demo/RawAlarmed");
        let mut got = None;
        m.alarms(&scratch, |name, _, lv| {
            if name == "RawAlLevel" {
                got = lv;
            }
        })
        .unwrap();
        assert_eq!(got, Some(level), "{hex}");
        let mut holds = None;
        m.validity(&scratch, |name, v| {
            if name == "RawAlValid" {
                holds = v;
            }
        })
        .unwrap();
        assert_eq!(holds, valid, "{hex}");
    }
}

/// Reads the demo mission into the run-time codec.
///
/// # Returns
///
/// The mission.
fn demo() -> dynxtce::Mission {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/mission/demo.xtce");
    dynxtce::Mission::read_from_with(
        numbered([File::open(path).unwrap()]),
        &demo::resolutions(),
    )
    .unwrap()
}

/// Reads hexadecimal.
///
/// # Arguments
///
/// * `h` - The digits.
///
/// # Returns
///
/// The bytes.
fn bytes(h: &str) -> Vec<u8> {
    (0..h.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap())
        .collect()
}

#[test]
fn the_run_time_codec_compares_raw_values() {
    let m = demo();
    let top = m.top();
    let root = m.container(top, "/Demo/CCSDSPacket").unwrap();
    for (hex, want) in [
        (
            "0ab2c02a0014074040000000757075700105140102030405060708",
            "/Demo/RawChosen",
        ),
        (
            "0ab2c02a000d960a3f800000646e757000090101",
            "/Demo/RawCompared",
        ),
    ] {
        let mut scratch = m.scratch();
        let n = m.unpack(root, &bytes(hex), &mut scratch).unwrap();
        assert_eq!(m.path_of_node(n), want);
        let mut store = m.store();
        store.commit(&scratch).unwrap();
        let mut out = Buffer::with_capacity(64);
        let packed = m.pack(n, &store, &mut out).unwrap();
        assert_eq!(packed, &bytes(hex)[..], "{want}");
    }
}
