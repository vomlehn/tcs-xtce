//! Tests that the reader refuses each value the patterns and bounds of
//! its type in the XTCE 1.3 schema refuse, naming the attribute or the
//! element, the value and the type, and that in an element of XTCE 1.1's
//! namespace, whose references are plain strings, it checks every type
//! but the references.

mod xtce;

use tcsxtce_parse::resolve::Resolutions;
use tcsxtce_parse::Document;
use xtce::{in_1_1, mission, unreadable};

/// A parameter type U8 and a parameter P of it, for the documents below.
const U8_P: &str = r#"<ParameterTypeSet>
      <IntegerParameterType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet><Parameter name="P" parameterTypeRef="U8"/></ParameterSet>"#;

/// Makes a document whose telemetry holds U8 and P and then more.
///
/// # Arguments
///
/// * `more` - What its TelemetryMetaData holds after them.
///
/// # Returns
///
/// The document.
fn with_p(more: &str) -> String {
    mission(&format!("{U8_P}{more}"), "")
}

/// Makes a document with a meta-command C, whose container is CC.
///
/// # Arguments
///
/// * `args`  - What C's ArgumentList holds; nothing for no list.
/// * `entry` - The entries of CC.
/// * `rest`  - What C holds after CC.
///
/// # Returns
///
/// The document.
fn with_command(args: &str, entry: &str, rest: &str) -> String {
    let args = if args.is_empty() {
        String::new()
    } else {
        format!("<ArgumentList>{args}</ArgumentList>")
    };
    mission(
        U8_P,
        &format!(
            r#"<ArgumentTypeSet><IntegerArgumentType name="A8">
                 <IntegerDataEncoding sizeInBits="8"/>
               </IntegerArgumentType></ArgumentTypeSet>
               <MetaCommandSet><MetaCommand name="C">{args}
                 <CommandContainer name="CC"><EntryList>{entry}</EntryList>
                 </CommandContainer>{rest}</MetaCommand></MetaCommandSet>"#
        ),
    )
}

/// Each document with a value its type's facets refuse, with what the
/// refusal must name: where the value is and the type.
///
/// # Returns
///
/// The cases, as (document, where, type).
fn cases() -> Vec<(String, &'static str, &'static str)> {
    vec![
        (
            mission(
                r#"<ParameterTypeSet><IntegerParameterType name="a:b">
                   <IntegerDataEncoding sizeInBits="8"/>
                   </IntegerParameterType></ParameterTypeSet>"#,
                "",
            ),
            "attribute name on <IntegerParameterType>: 'a:b'",
            "NameType",
        ),
        (
            mission(
                &U8_P.replace(
                    r#"parameterTypeRef="U8""#,
                    r#"parameterTypeRef="ops:U8""#,
                ),
                "",
            ),
            "attribute parameterTypeRef on <Parameter>: 'ops:U8'",
            "NameReferenceWithPathType",
        ),
        (
            with_p(
                r#"<ContainerSet><SequenceContainer name="S"><EntryList>
                   <ParameterRefEntry parameterRef="ops:P"/>
                   </EntryList></SequenceContainer></ContainerSet>"#,
            ),
            "attribute parameterRef on <ParameterRefEntry>: 'ops:P'",
            "ExpandedNameReferenceWithPathType",
        ),
        (
            with_command(
                r#"<Argument name="A" argumentTypeRef="A8"/>"#,
                r#"<ArgumentRefEntry argumentRef="ops:A"/>"#,
                "",
            ),
            "attribute argumentRef on <ArgumentRefEntry>: 'ops:A'",
            "ExpandedNameReferenceNoPathType",
        ),
        (
            mission(
                U8_P,
                "<MetaCommandSet><MetaCommandRef>ops:C</MetaCommandRef>\
                 </MetaCommandSet>",
            ),
            "content of <MetaCommandRef>: 'ops:C'",
            "NameReferenceWithPathType",
        ),
        (
            mission(
                r#"<ParameterTypeSet><IntegerParameterType name="U8">
                   <IntegerDataEncoding sizeInBits="0"/>
                   </IntegerParameterType></ParameterTypeSet>"#,
                "",
            ),
            "attribute sizeInBits on <IntegerDataEncoding>: '0'",
            "PositiveLongType",
        ),
        (
            mission(
                r#"<ParameterTypeSet><IntegerParameterType name="U8">
                   <IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
                   <PolynomialCalibrator>
                   <Term coefficient="2" exponent="-1"/>
                   </PolynomialCalibrator></DefaultCalibrator>
                   </IntegerDataEncoding></IntegerParameterType>
                   </ParameterTypeSet>"#,
                "",
            ),
            "attribute exponent on <Term>: '-1'",
            "NonNegativeLongType",
        ),
        (
            mission(
                r#"<ParameterTypeSet><IntegerParameterType name="U16">
                   <IntegerDataEncoding sizeInBits="16" byteOrder="0,16"/>
                   </IntegerParameterType></ParameterTypeSet>"#,
                "",
            ),
            "attribute byteOrder on <IntegerDataEncoding>: '0,16'",
            "ByteOrderType",
        ),
        (
            with_p(
                r#"<ContainerSet><SequenceContainer name="S"
                     idlePattern="0xZZ"><EntryList/>
                   </SequenceContainer></ContainerSet>"#,
            ),
            "attribute idlePattern on <SequenceContainer>: '0xZZ'",
            "FixedIntegerValueType",
        ),
        (
            with_command(
                "",
                "",
                r#"<VerifierSet><ExecutionVerifier name="E">
                     <Comparison parameterRef="P" value="1"/>
                     <CheckWindow timeToStopChecking="PT1S"/>
                     <PercentComplete><FixedValue>101</FixedValue>
                     </PercentComplete></ExecutionVerifier></VerifierSet>"#,
            ),
            "content of <FixedValue>: '101'",
            "PercentCompleteFixedValueType",
        ),
    ]
}

#[test]
fn each_value_the_facets_refuse_is_refused_as_read() {
    for (text, at, ty) in cases() {
        let got = unreadable(&text);
        assert!(got.contains(at), "{at}: {got}");
        assert!(got.contains(&format!("its type {ty}")), "{at}: {got}");
        assert!(got.contains("correct the value"), "{at}: {got}");
    }
}

#[test]
fn each_value_the_facets_allow_is_read() {
    // The same places, with values the facets allow.
    for (text, at, _) in cases() {
        let fixed = text
            .replace(r#"name="a:b""#, r#"name="ab""#)
            .replace("ops:", "")
            .replace(r#"sizeInBits="0""#, r#"sizeInBits="8""#)
            .replace(r#"exponent="-1""#, r#"exponent="1""#)
            .replace(r#"byteOrder="0,16""#, r#"byteOrder="1,0""#)
            .replace("0xZZ", "0x7F")
            .replace(">101<", ">100<");
        let read =
            Document::read_at(fixed.as_bytes(), None, &Resolutions::default());
        assert!(read.is_ok(), "{at}: {:?}", read.err());
    }
}

#[test]
fn xtce_1_1_references_are_plain_strings() {
    // The reader checks no reference in an element of XTCE 1.1's
    // namespace, whose schema has them as plain strings; contradictory
    // 70's readings decide what one with ':' names. Every other type is
    // checked as in 1.3.
    let mut yamcs = Resolutions::default();
    yamcs
        .match_implementations(["element-namespace:yamcs"])
        .expect("a known departure");
    for (text, at, ty) in cases() {
        let read = Document::read_at(in_1_1(&text).as_bytes(), None, &yamcs);
        if ty.contains("NameReference") {
            assert!(read.is_ok(), "{at}: {:?}", read.err());
        } else {
            let got = read.expect_err(at).to_string();
            assert!(got.contains(&format!("its type {ty}")), "{at}: {got}");
        }
    }
}
