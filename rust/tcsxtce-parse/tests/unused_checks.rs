//! Tests that what nothing uses is checked as what a packet uses is: a
//! parameter type, parameter, container or meta-command that no packet
//! reaches is refused for content that would be refused in one, as a
//! language processor refuses an invalid definition it never uses.

mod xtce;

use tcsxtce_parse::model::Error;
use tcsxtce_parse::setting::Spelling;
use xtce::{
    command, compile_with, invalid, mission, try_compile_with, Options,
};

/// The XML of a container P, holding a parameter X of a type U8, that
/// every mission here has, so that each has a packet beside what nothing
/// uses.
const USED: &str = r#"
    <IntegerParameterType name="U8" signed="false">
      <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>"#;

/// A parameter K of type U8, which nothing but what is unused holds.
const K: &str = r#"<Parameter name="K" parameterTypeRef="U8"/>"#;

/// Builds a mission with the container P, holding X, and what nothing
/// uses.
///
/// # Arguments
///
/// * `types`      - The XML of more parameter types.
/// * `params`     - The XML of more parameters.
/// * `containers` - The XML of more containers.
/// * `tc`         - What its CommandMetaData holds; nothing for none.
///
/// # Returns
///
/// The document's XML.
fn with_unused(
    types: &str,
    params: &str,
    containers: &str,
    tc: &str,
) -> String {
    mission(
        &format!(
            r#"
            <ParameterTypeSet>{USED}{types}</ParameterTypeSet>
            <ParameterSet><Parameter name="X" parameterTypeRef="U8"/>
              {params}</ParameterSet>
            <ContainerSet><SequenceContainer name="P"><EntryList>
              <ParameterRefEntry parameterRef="X"/>
            </EntryList></SequenceContainer>{containers}</ContainerSet>"#
        ),
        tc,
    )
}

/// Checks that a document is refused as unsupported under a reading,
/// saying something, and that `--skip-unsupported` leaves out only what
/// is refused, listing it, as it does what a packet uses.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `reading` - The `--resolve-open` value.
/// * `want`    - What the refusal must say, in part.
///
/// # Panics
///
/// If the document compiles, fails otherwise, or says something else.
fn refused(text: &str, reading: &'static str, want: &[&str]) {
    let opts = Options::resolving(reading);
    match try_compile_with(&[text], &opts) {
        Err(Error::Unsupported(m)) => {
            let m = m.render(Spelling::CommandLine);
            for w in want {
                assert!(m.contains(w), "{m:?} does not say {w:?}");
            }
        }
        Err(e) => panic!("{}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("compiled, but {reading} should refuse it"),
    }
    let skipping = Options {
        skip: true,
        ..Options::resolving(reading)
    };
    let m = compile_with(&[text], &skipping);
    assert!(
        m.skipped.iter().any(|s| want.iter().all(|w| s.contains(w))),
        "{:?} does not list {want:?}",
        m.skipped
    );
}

#[test]
fn an_unused_type_is_refused() {
    // A calibrator and a ValidRange, which contradictory 35 reads two
    // ways, in a type no parameter has.
    let t = r#"
        <FloatParameterType name="T"><IntegerDataEncoding sizeInBits="8">
          <DefaultCalibrator><PolynomialCalibrator>
            <Term coefficient="10" exponent="1"/>
          </PolynomialCalibrator></DefaultCalibrator></IntegerDataEncoding>
          <ValidRange minInclusive="1" maxInclusive="5"/>
        </FloatParameterType>"#;
    refused(
        &with_unused(t, "", "", ""),
        "valid-range-domain:reject",
        &["/Sat/T", "valid-range-domain:reject rejects it"],
    );
}

#[test]
fn an_unused_argument_type_is_refused() {
    let t = r#"<ArgumentTypeSet>
        <FloatArgumentType name="T"><IntegerDataEncoding sizeInBits="8">
          <DefaultCalibrator><PolynomialCalibrator>
            <Term coefficient="10" exponent="1"/>
          </PolynomialCalibrator></DefaultCalibrator></IntegerDataEncoding>
          <ValidRangeSet><ValidRange minInclusive="1" maxInclusive="5"/>
          </ValidRangeSet></FloatArgumentType></ArgumentTypeSet>"#;
    refused(
        &with_unused("", "", "", t),
        "valid-range-domain:reject",
        &["/Sat/T", "valid-range-domain:reject rejects it"],
    );
}

#[test]
fn an_unused_parameter_is_refused() {
    // An initialValue that is a value only as the schema's default
    // strings have it (contradictory 39), of a parameter no container
    // holds.
    let t = r#"
        <BooleanParameterType name="B" oneStringValue="ON"
          zeroStringValue="OFF"><IntegerDataEncoding sizeInBits="8"/>
        </BooleanParameterType>"#;
    let p = r#"<Parameter name="Y" parameterTypeRef="B"
        initialValue="True"/>"#;
    refused(
        &with_unused(t, p, "", ""),
        "boolean-strings:reject",
        &["/Sat/Y", "boolean-strings:reject rejects it"],
    );
}

#[test]
fn an_unused_container_is_refused() {
    // An abstract container that nothing derives from or includes, whose
    // second entry is placed over its first (undefined 8).
    let c = r#"
        <SequenceContainer name="Q" abstract="true"><EntryList>
          <ParameterRefEntry parameterRef="X"/>
          <ParameterRefEntry parameterRef="K">
            <LocationInContainerInBits referenceLocation="previousEntry">
              <FixedValue>-8</FixedValue></LocationInContainerInBits>
          </ParameterRefEntry>
        </EntryList></SequenceContainer>"#;
    refused(
        &with_unused("", K, c, ""),
        "overlap:reject",
        &["/Sat/Q", "overlap:reject rejects it"],
    );
}

#[test]
fn an_unused_command_container_is_refused() {
    // A container of a CommandContainerSet that no meta-command
    // includes, its second entry placed over its first.
    let tc = r#"<CommandContainerSet>
        <CommandContainer name="Q"><EntryList>
          <ParameterRefEntry parameterRef="X"/>
          <ParameterRefEntry parameterRef="K">
            <LocationInContainerInBits referenceLocation="previousEntry">
              <FixedValue>-8</FixedValue></LocationInContainerInBits>
          </ParameterRefEntry>
        </EntryList></CommandContainer></CommandContainerSet>"#;
    refused(
        &with_unused("", K, "", tc),
        "overlap:reject",
        &["/Sat/Q", "overlap:reject rejects it"],
    );
}

#[test]
fn an_unused_command_is_refused() {
    // An abstract meta-command that nothing derives from, its second
    // entry placed over its first.
    let mc = command(
        "C",
        "",
        r#"<ParameterRefEntry parameterRef="X"/>
           <ParameterRefEntry parameterRef="K">
             <LocationInContainerInBits referenceLocation="previousEntry">
               <FixedValue>-8</FixedValue></LocationInContainerInBits>
           </ParameterRefEntry>"#,
    )
    .replace(
        r#"<MetaCommand name="C">"#,
        r#"<MetaCommand name="C" abstract="true">"#,
    );
    refused(
        &with_unused(
            "",
            K,
            "",
            &format!("<MetaCommandSet>{mc}</MetaCommandSet>"),
        ),
        "overlap:reject",
        &["/Sat/C", "overlap:reject rejects it"],
    );
}

#[test]
fn an_unused_service_is_checked() {
    // A service that no stream names, whose container names nothing.
    let text = with_unused("", "", "", "").replace(
        "</TelemetryMetaData>",
        r#"</TelemetryMetaData><ServiceSet><Service name="S">
             <ContainerRefSet><ContainerRef containerRef="Nope"/>
             </ContainerRefSet></Service></ServiceSet>"#,
    );
    let got = invalid(&text);
    assert!(got.contains("'Nope'"), "{got}");
}
