//! Tests of what a MathOperation's or MathOperationCalibrator's operand
//! may be, as XTCE defines its operators on numbers only (undefined 56).

mod xtce;

use tcsxtce_parse::dynxtce::numbered;
use tcsxtce_parse::dynxtce::{Datum, Mission, Resolutions};
use tcsxtce_parse::model::Error;
use tcsxtce_parse::setting::Spelling;
use xtce::{
    assert_invalid, assert_rejects, assert_unsupported, compile, mission,
    resolved, try_compile_with, Options,
};

/// The parameter types the operands are of: an enumeration E, a boolean
/// Bo, a string S, binary data Bin, an array Arr, an aggregate Agg, an
/// absolute time Abs, a relative time Rel, and the integer U8.
const TYPES: &str = r#"
    <EnumeratedParameterType name="E"><IntegerDataEncoding sizeInBits="8"/>
      <EnumerationList><Enumeration value="3" label="Three"/>
      </EnumerationList></EnumeratedParameterType>
    <BooleanParameterType name="Bo"><IntegerDataEncoding sizeInBits="8"/>
      </BooleanParameterType>
    <StringParameterType name="S"><StringDataEncoding><SizeInBits><Fixed>
      <FixedValue>8</FixedValue></Fixed></SizeInBits></StringDataEncoding>
      </StringParameterType>
    <BinaryParameterType name="Bin"><BinaryDataEncoding><SizeInBits>
      <FixedValue>8</FixedValue></SizeInBits></BinaryDataEncoding>
      </BinaryParameterType>
    <IntegerParameterType name="U8" signed="false">
      <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
    <ArrayParameterType name="Arr" arrayTypeRef="U8"><DimensionList>
      <Dimension><StartingIndex><FixedValue>0</FixedValue></StartingIndex>
      <EndingIndex><FixedValue>1</FixedValue></EndingIndex></Dimension>
      </DimensionList></ArrayParameterType>
    <AggregateParameterType name="Agg"><MemberList>
      <Member name="M" typeRef="U8"/></MemberList></AggregateParameterType>
    <AbsoluteTimeParameterType name="Abs"><Encoding>
      <IntegerDataEncoding sizeInBits="32"/></Encoding><ReferenceTime>
      <Epoch>TAI</Epoch></ReferenceTime></AbsoluteTimeParameterType>
    <RelativeTimeParameterType name="Rel"><Encoding>
      <IntegerDataEncoding sizeInBits="32"/></Encoding>
      </RelativeTimeParameterType>"#;

/// Gives a mission whose packet P holds X, of type `ty`, then Y, which a
/// MathOperationCalibrator calibrates by adding `operand` to Y's raw
/// value, and Z, which a MathAlgorithm computes from `operand` plus 1.
///
/// # Arguments
///
/// * `ty`      - X's type.
/// * `operand` - The operand's XML.
/// * `algo`    - Whether the MathAlgorithm is there, else the calibrator.
///
/// # Returns
///
/// The XTCE document.
fn doc(ty: &str, operand: &str, algo: bool) -> String {
    let (cal, alg) = if algo {
        (
            String::new(),
            format!(
                r#"<AlgorithmSet><MathAlgorithm name="M">
                <MathOperation outputParameterRef="Z">{operand}
                <ValueOperand>1</ValueOperand><Operator>+</Operator>
                <TriggerSet><OnParameterUpdateTrigger parameterRef="X"/>
                </TriggerSet></MathOperation></MathAlgorithm>
                </AlgorithmSet>"#
            ),
        )
    } else {
        (
            format!(
                "<DefaultCalibrator><MathOperationCalibrator>\
                 <ThisParameterOperand/>{operand}<Operator>+</Operator>\
                 </MathOperationCalibrator></DefaultCalibrator>"
            ),
            String::new(),
        )
    };
    mission(
        &format!(
            r#"
        <ParameterTypeSet>{TYPES}
          <FloatParameterType name="F" sizeInBits="64">
            <IntegerDataEncoding sizeInBits="8">
            {cal}</IntegerDataEncoding></FloatParameterType>
          <FloatParameterType name="G"><FloatDataEncoding sizeInBits="64"/>
          </FloatParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="X" parameterTypeRef="{ty}"/>
          <Parameter name="Y" parameterTypeRef="F"/>
          <Parameter name="Z" parameterTypeRef="G">
            <ParameterProperties dataSource="derived"/></Parameter>
        </ParameterSet>
        <ContainerSet><SequenceContainer name="P"><EntryList>
          <ParameterRefEntry parameterRef="X"/>
          <ParameterRefEntry parameterRef="Y"/>
        </EntryList></SequenceContainer></ContainerSet>
        {alg}"#
        ),
        "",
    )
}

/// X as an operand, its calibrated value.
const X: &str = r#"<ParameterInstanceRefOperand parameterRef="X"/>"#;

/// X as an operand, its raw value.
const RAW_X: &str = r#"<ParameterInstanceRefOperand parameterRef="X"
    useCalibratedValue="false"/>"#;

#[test]
fn numbers_enumerations_booleans_and_durations_are_taken() {
    for algo in [false, true] {
        for ty in ["U8", "E", "Bo", "Rel"] {
            compile(&doc(ty, X, algo));
        }
    }
}

#[test]
fn values_with_no_number_are_issues() {
    for algo in [false, true] {
        for (ty, kind) in [
            ("S", "string"),
            ("Bin", "binary"),
            ("Arr", "array"),
            ("Agg", "aggregate"),
        ] {
            let text = doc(ty, X, algo);
            assert_unsupported(
                &text,
                &format!(
                    "operand /Sat/X is a {kind} value, but XTCE defines its \
                     math operators on numbers only (undefined 56)"
                ),
            );
            assert_unsupported(&text, "operand-kind:reject rejects it");
        }
    }
}

#[test]
fn an_absolute_time_is_read_on_request() {
    for algo in [false, true] {
        assert_rejects(
            &doc("Abs", X, algo),
            &doc("Rel", X, algo),
            "time-operand:reject",
        );
        assert_eq!(
            resolved(&doc("Abs", X, algo), "time-operand:type-epoch"),
            Ok(())
        );
        // Its raw value is the number encoded.
        assert_eq!(
            resolved(&doc("Abs", RAW_X, algo), "time-operand:reject"),
            Ok(())
        );
    }
}

#[test]
fn a_constant_must_be_a_decimal_number() {
    for algo in [false, true] {
        for text in ["0x10", "true", "two"] {
            let operand = format!("<ValueOperand>{text}</ValueOperand>");
            assert_invalid(
                &doc("U8", &operand, algo),
                &format!("'{text}' is not a number"),
            );
        }
    }
}

/// A constant is read in XML Schema 1.0's form for a double, as XTCE 1.1
/// typed it; the forms only Python's `float()` or XML Schema 1.1 take,
/// which the reader once took, are refused.
#[test]
fn a_constant_takes_only_the_xml_schema_double_forms() {
    for algo in [false, true] {
        for text in ["1_000.5", "1e", "inf", "Infinity", "+INF", "nan"] {
            let operand = format!("<ValueOperand>{text}</ValueOperand>");
            assert_invalid(
                &doc("U8", &operand, algo),
                &format!("'{text}' is not a number in XML Schema 1.0's form"),
            );
        }
        for text in ["INF", "-INF", "NaN", "1e3", "+1.", "-.5", " 2 "] {
            let operand = format!("<ValueOperand>{text}</ValueOperand>");
            compile(&doc("U8", &operand, algo));
        }
    }
}

/// Gives a mission whose packet P holds X, then S, the sum8 of the bytes
/// before it, then Y, which a MathOperationCalibrator calibrates by adding S
/// to Y's raw value.
///
/// # Returns
///
/// The XTCE document.
fn checksum_operand_doc() -> String {
    mission(
        r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
            <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <FloatParameterType name="F" sizeInBits="64">
            <IntegerDataEncoding sizeInBits="8">
            <DefaultCalibrator><MathOperationCalibrator>
            <ThisParameterOperand/>
            <ParameterInstanceRefOperand parameterRef="S"/>
            <Operator>+</Operator></MathOperationCalibrator>
            </DefaultCalibrator></IntegerDataEncoding></FloatParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="X" parameterTypeRef="U8"/>
          <Parameter name="S" parameterTypeRef="U8"/>
          <Parameter name="Y" parameterTypeRef="F"/>
        </ParameterSet>
        <ContainerSet><SequenceContainer name="P"><BinaryEncoding>
          <ErrorDetectCorrect><Checksum name="sum8" parameterRef="S"/>
          </ErrorDetectCorrect></BinaryEncoding><EntryList>
          <ParameterRefEntry parameterRef="X"/>
          <ParameterRefEntry parameterRef="S"/>
          <ParameterRefEntry parameterRef="Y"/>
        </EntryList></SequenceContainer></ContainerSet>"#,
        "",
    )
}

#[test]
fn a_checksum_field_is_an_operand_as_received() {
    // Before, it was refused as unsupported. Decoding uses the value
    // received, which a check that fails doesn't let through. The
    // ThisParameterOperand is Y's raw value (calibrator-this:raw).
    let m = Mission::read_from_with(
        numbered([checksum_operand_doc().as_bytes()]),
        &Resolutions::parse(["calibrator-this:raw,check-span:to-field,\
             calibrated-rounding:half-up,checksum-sum:octets"])
        .unwrap(),
    )
    .unwrap();
    assert_eq!(m.unsupported(), Vec::<String>::new());
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let y = m.parameter(m.top(), "/Sat/Y").unwrap();
    // S is the sum of X, 5; Y is its raw 10 + 5.
    let mut scratch = m.scratch();
    m.unpack(p, &[5, 5, 10], &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    assert!(matches!(store.get(y), Some(Datum::Float(v)) if v == 15.0));
    let mut scratch = m.scratch();
    assert!(m.unpack(p, &[5, 6, 10], &mut scratch).is_err());
}

/// Gives a mission whose packet P holds X, Y and Z, each an 8-bit
/// unsigned integer, where Y is calibrated by a MathOperationCalibrator
/// computing 4 `operand` * 1 +.
///
/// # Arguments
///
/// * `operand` - The operand's XML.
///
/// # Returns
///
/// The XTCE document.
fn calibrated_y(operand: &str) -> String {
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
            <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <FloatParameterType name="F" sizeInBits="64">
            <IntegerDataEncoding sizeInBits="8">
            <DefaultCalibrator><MathOperationCalibrator>{operand}
            <ValueOperand>4</ValueOperand><Operator>*</Operator>
            <ValueOperand>1</ValueOperand><Operator>+</Operator>
            </MathOperationCalibrator></DefaultCalibrator>
            </IntegerDataEncoding></FloatParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="X" parameterTypeRef="U8"/>
          <Parameter name="Y" parameterTypeRef="F"/>
          <Parameter name="Z" parameterTypeRef="U8"/>
        </ParameterSet>
        <ContainerSet><SequenceContainer name="P"><EntryList>
          <ParameterRefEntry parameterRef="X"/>
          <ParameterRefEntry parameterRef="Y"/>
          <ParameterRefEntry parameterRef="Z"/>
        </EntryList></SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

/// The readings the tests that pack Y read it with: a float held as an
/// integer needs one for how it is rounded, and the calibrators are
/// inverted where they can be (undefined 158), so that only the
/// MathOperationCalibrator, which never is, refuses.
const INVERTING: &str = "calibrated-rounding:half-up,calibrator-inverse:invert";

/// Y's own raw value as an operand.
const RAW_Y: &str = r#"<ParameterInstanceRefOperand parameterRef="Y"
    useCalibratedValue="false"/>"#;

#[test]
fn an_operand_naming_its_own_raw_value_is_the_value_calibrated() {
    // Before, it was refused as a criterion or IncludeCondition referring
    // forward; the schema's MathOperationCalibratorType says this is how
    // the raw value is named.
    let m = Mission::read_from_with(
        numbered([calibrated_y(RAW_Y).as_bytes()]),
        &Resolutions::parse([INVERTING]).unwrap(),
    )
    .unwrap();
    assert_eq!(m.unsupported(), Vec::<String>::new());
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let y = m.parameter(m.top(), "/Sat/Y").unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, &[9, 3, 7], &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    assert!(matches!(store.get(y), Some(Datum::Float(v)) if v == 13.0));
    // A MathOperationCalibrator isn't inverted for encoding, whichever
    // operand names the raw value.
    let this = Mission::read_from_with(
        numbered([calibrated_y("<ThisParameterOperand/>").as_bytes()]),
        &Resolutions::parse([INVERTING, "calibrator-this:raw"]).unwrap(),
    )
    .unwrap();
    let got = xtce::round_trip(&m, "/Sat/P", false, &[9, 3, 7]);
    assert_eq!(got, xtce::round_trip(&this, "/Sat/P", false, &[9, 3, 7]));
    let why = got.unwrap_err();
    assert!(why.contains("never a MathOperationCalibrator"), "{why}");
}

#[test]
fn an_operand_naming_its_own_calibrated_value_is_an_issue() {
    // useCalibratedValue is true when it isn't given. It may be the value
    // the calibrator computes or the one it computed before (ambiguous
    // 23).
    for attr in ["", r#" useCalibratedValue="true""#] {
        let operand =
            format!(r#"<ParameterInstanceRefOperand parameterRef="Y"{attr}/>"#);
        let text = calibrated_y(&operand);
        assert_unsupported(
            &text,
            "the MathOperationCalibrator of type /Sat/F calibrates /Sat/Y, \
             and its ParameterInstanceRefOperand names the calibrated value \
             of /Sat/Y",
        );
        assert_unsupported(&text, "calibrated-self:reject rejects it");
        match try_compile_with(
            &[&text],
            &Options::resolving("calibrated-self:circular"),
        ) {
            Err(Error::Cycle(m)) => {
                let m = m.render(Spelling::CommandLine);
                let m: String = m.to_string();
                assert!(
                    m.contains(
                        "a loop: the MathOperationCalibrator of type /Sat/F \
                         calibrates /Sat/Y"
                    ),
                    "{m}"
                );
                assert!(m.contains("useCalibratedValue=\"false\""), "{m}");
            }
            Err(e) => panic!("{}, not Cycle: {e}", e.class()),
            Ok(_) => panic!("compiled, but has a loop"),
        }
    }
}

#[test]
fn an_operand_decoded_after_the_value_is_an_input_with_no_value_yet() {
    // Before, it was called a criterion or IncludeCondition, and refused
    // as contradictory 79, which is about conditions.
    let text = calibrated_y(
        r#"<ParameterInstanceRefOperand parameterRef="Z"
            useCalibratedValue="false"/>"#,
    );
    assert_unsupported(
        &text,
        "a MathOperationCalibrator's ParameterInstanceRefOperand names \
         /Sat/Z, which the packet decodes after the value the calibrator \
         calibrates, so it has no value yet when the calibrator runs \
         (undefined 85)",
    );
    assert_unsupported(&text, "hook-input-order:reject rejects it");
    let m = xtce::unsupported(&text);
    assert!(!m.contains("IncludeCondition") && !m.contains("79"), "{m}");
    // previous-value, the schema's "last received/assigned value", is
    // offered but not built yet: giving it says so.
    let e = tcsxtce_parse::dynxtce::Resolutions::parse([
        "hook-input-order:previous-value",
    ])
    .err()
    .expect("previous-value isn't built yet")
    .to_string();
    assert!(e.contains("is not implemented yet"), "{e}");
    assert!(e.contains("current value table"), "{e}");
}
