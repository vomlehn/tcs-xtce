//! Tests of what a MathOperation's or MathOperationCalibrator's operand
//! may be, as XTCE defines its operators on numbers only (undefined 56).

mod xtce;

use xtce::{assert_invalid, assert_rejects, compile, mission, resolved};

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
          <FloatParameterType name="F"><IntegerDataEncoding sizeInBits="8">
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
            assert_invalid(
                &doc(ty, X, algo),
                &format!(
                    "operand /Sat/X is a {kind} value, but XTCE defines its \
                     math operators on numbers only (undefined 56)"
                ),
            );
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
