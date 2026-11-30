//! Checks the points where tcs-xtce follows the XTCE Element Description
//! (CCSDS 660.1-G-2), and the `--resolve-open` resolutions that read them
//! as the schema or Yamcs does, through the run-time codec.

use tcs_dynxtce::{Datum, Mission, Resolutions};

/// Reads a mission from its document, with resolutions.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - A `--resolve-open` value.
///
/// # Returns
///
/// The mission.
fn read(text: &str, flags: &str) -> Mission {
    let r = Resolutions::parse([flags]).unwrap();
    let m = Mission::read_from_with([text.as_bytes()], &r).unwrap();
    assert_eq!(m.unsupported(), Vec::<String>::new());
    m
}

/// Gives why a mission can't be read, with resolutions.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - A `--resolve-open` value.
///
/// # Returns
///
/// The error's message, or "" if it can be read.
fn refusal(text: &str, flags: &str) -> String {
    let r = Resolutions::parse([flags]).unwrap();
    match Mission::read_from_with([text.as_bytes()], &r) {
        Ok(m) => m.unsupported().join("\n"),
        Err(e) => e.to_string(),
    }
}

/// Builds a document with one telemetry container, P.
///
/// # Arguments
///
/// * `types`   - The ParameterTypeSet's content.
/// * `params`  - The ParameterSet's content.
/// * `entries` - P's EntryList content.
///
/// # Returns
///
/// The document.
fn container(types: &str, params: &str, entries: &str) -> String {
    format!(
        r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
             name="Sat"><TelemetryMetaData>
           <ParameterTypeSet>{types}</ParameterTypeSet>
           <ParameterSet>{params}</ParameterSet>
           <ContainerSet><SequenceContainer name="P"><EntryList>
             {entries}
           </EntryList></SequenceContainer></ContainerSet>
         </TelemetryMetaData></SpaceSystem>"#
    )
}

/// Decodes a packet of P and gives the values of some parameters.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `data`  - The packet.
/// * `names` - The parameters' names, in /Sat.
///
/// # Returns
///
/// Their values, as text.
fn decoded(m: &Mission, data: &[u8], names: &[&str]) -> Vec<String> {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, data, &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    names
        .iter()
        .map(|n| {
            let x = m.parameter(m.top(), &format!("/Sat/{n}")).unwrap();
            format!("{:?}", store.get(x).unwrap())
        })
        .collect()
}

/// The types of `base_type_inheritance`: I, 16 bits; C, from I, giving
/// signed and an 8-bit encoding; E, with label A; F, from E, adding B.
const BASE_TYPES: &str = r#"
    <IntegerParameterType name="I" signed="false">
      <IntegerDataEncoding sizeInBits="16"/></IntegerParameterType>
    <IntegerParameterType name="C" baseType="I" signed="true">
      <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
    <EnumeratedParameterType name="E">
      <IntegerDataEncoding sizeInBits="8"/>
      <EnumerationList><Enumeration value="1" label="A"/></EnumerationList>
    </EnumeratedParameterType>
    <EnumeratedParameterType name="F" baseType="E">
      <EnumerationList><Enumeration value="2" label="B"/></EnumerationList>
    </EnumeratedParameterType>"#;

#[test]
fn base_type_inheritance() {
    let doc = container(
        BASE_TYPES,
        r#"<Parameter name="X" parameterTypeRef="C"/>
           <Parameter name="Y" parameterTypeRef="F"/>"#,
        r#"<ParameterRefEntry parameterRef="X"/>
           <ParameterRefEntry parameterRef="Y"/>"#,
    );
    // The Element Description: C keeps I's encoding and signed, with a
    // warning for each, and F has both labels.
    let m = read(&doc, "");
    assert_eq!(
        decoded(&m, &[0xff, 0xff, 0x01], &["X", "Y"]),
        [
            format!("{:?}", Datum::Int(0xffff)),
            format!("{:?}", Datum::Enum(1)),
        ]
    );
    assert_eq!(m.warnings().len(), 2, "{:?}", m.warnings());
    // As Yamcs reads it: C's own 8 bits, and F only B.
    let m = read(&doc, "base-type:yamcs");
    assert_eq!(
        decoded(&m, &[0xff, 0x02], &["X", "Y"]),
        [
            format!("{:?}", Datum::Int(0xff)),
            format!("{:?}", Datum::Enum(2)),
        ]
    );
    assert!(m.warnings().is_empty());
}

#[test]
fn base_type_calibrators_and_missing_encodings() {
    let doc = container(
        r#"<IntegerParameterType name="I" signed="false">
             <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
           <IntegerParameterType name="C" baseType="I">
             <IntegerDataEncoding sizeInBits="16"><DefaultCalibrator>
               <PolynomialCalibrator><Term coefficient="2" exponent="1"/>
               </PolynomialCalibrator></DefaultCalibrator>
             </IntegerDataEncoding></IntegerParameterType>"#,
        r#"<Parameter name="X" parameterTypeRef="C"/>"#,
        r#"<ParameterRefEntry parameterRef="X"/>"#,
    );
    // The calibrator is C's, the 8 bits I's.
    let m = read(&doc, "");
    assert_eq!(
        decoded(&m, &[0x03], &["X"]),
        [format!("{:?}", Datum::Int(6))]
    );
    let m = read(&doc, "base-type:yamcs");
    assert_eq!(
        decoded(&m, &[0x00, 0x03], &["X"]),
        [format!("{:?}", Datum::Int(6))]
    );
    // A type may not give an encoding its base type hasn't got.
    let bare = container(
        r#"<IntegerParameterType name="I"/>
           <IntegerParameterType name="C" baseType="I">
             <IntegerDataEncoding/></IntegerParameterType>"#,
        r#"<Parameter name="X" parameterTypeRef="C"/>"#,
        r#"<ParameterRefEntry parameterRef="X"/>"#,
    );
    assert!(
        refusal(&bare, "").contains("its base type has none"),
        "{}",
        refusal(&bare, "")
    );
    assert_eq!(refusal(&bare, "base-type:yamcs"), "");
}
