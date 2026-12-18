//! Tests that a container's ErrorDetectCorrect check with no parameterRef,
//! which names no field to hold its value, is refused as unsupported
//! rather than skipped without a word, wherever the container is used.

mod xtce;

use xtce::{assert_unsupported, command, compile, mission};

/// What every refusal says, in part.
const SAYS: &str = "with no parameterRef, so nothing says which field holds";

/// The four checks, each with no parameterRef, and how the refusal names
/// it.
const CHECKS: [(&str, &str); 4] = [
    (
        r#"<CRC width="16"><Polynomial>1021</Polynomial></CRC>"#,
        "a 16-bit CRC with",
    ),
    (r#"<Checksum name="sum8"/>"#, "a Checksum sum8 with"),
    (r#"<XOR/>"#, "a XOR with"),
    (r#"<Parity type="Even"/>"#, "a Parity with"),
];

/// The parameter types and parameters of the tests: 8-bit X and S.
const PARAMS: &str = r#"<ParameterTypeSet>
      <IntegerParameterType name="U8" signed="false">
      <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet><Parameter name="X" parameterTypeRef="U8"/>
      <Parameter name="S" parameterTypeRef="U8"/></ParameterSet>"#;

/// Wraps a check in a BinaryEncoding.
///
/// # Arguments
///
/// * `check` - The XML of the check.
///
/// # Returns
///
/// The BinaryEncoding's XML.
fn encoding(check: &str) -> String {
    format!(
        "<BinaryEncoding><ErrorDetectCorrect>{check}</ErrorDetectCorrect>\
         </BinaryEncoding>"
    )
}

/// Gives a mission whose packet P holds X and S, with the BinaryEncoding
/// given.
///
/// # Arguments
///
/// * `encoding` - P's BinaryEncoding.
///
/// # Returns
///
/// The XTCE document.
fn packet(encoding: &str) -> String {
    mission(
        &format!(
            r#"{PARAMS}<ContainerSet><SequenceContainer name="P">
            {encoding}<EntryList><ParameterRefEntry parameterRef="X"/>
            <ParameterRefEntry parameterRef="S"/></EntryList>
            </SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

#[test]
fn a_packet_check_with_no_parameter_is_refused() {
    for (check, named) in CHECKS {
        let text = packet(&encoding(check));
        assert_unsupported(&text, SAYS);
        assert_unsupported(&text, named);
        assert_unsupported(&text, "container /Sat/P");
        assert_unsupported(&text, "add a parameterRef");
    }
}

#[test]
fn a_packet_check_with_a_parameter_still_compiles() {
    let check = r#"<Checksum name="sum8" parameterRef="S"/>"#;
    let m = compile(&packet(&encoding(check)));
    assert_eq!(m.nodes.len(), 1);
}

#[test]
fn a_check_with_no_parameter_beside_one_with_is_refused() {
    let checks = r#"<Checksum name="sum8" parameterRef="S"/><XOR/>"#;
    assert_unsupported(&packet(&encoding(checks)), "a XOR with");
}

#[test]
fn a_base_container_check_with_no_parameter_is_refused() {
    let text = mission(
        &format!(
            r#"{PARAMS}<ContainerSet>
            <SequenceContainer name="B" abstract="true">{}
              <EntryList><ParameterRefEntry parameterRef="X"/></EntryList>
            </SequenceContainer>
            <SequenceContainer name="P"><EntryList>
              <ParameterRefEntry parameterRef="S"/></EntryList>
              <BaseContainer containerRef="B"/></SequenceContainer>
            </ContainerSet>"#,
            encoding(r#"<Checksum name="sum8"/>"#)
        ),
        "",
    );
    assert_unsupported(&text, SAYS);
    assert_unsupported(&text, "container /Sat/B");
}

#[test]
fn an_included_container_check_with_no_parameter_is_refused() {
    let text = mission(
        &format!(
            r#"{PARAMS}<ContainerSet>
            <SequenceContainer name="I" abstract="true">{}
              <EntryList><ParameterRefEntry parameterRef="X"/></EntryList>
            </SequenceContainer>
            <SequenceContainer name="P"><EntryList>
              <ParameterRefEntry parameterRef="S"/>
              <ContainerRefEntry containerRef="I"/></EntryList>
            </SequenceContainer></ContainerSet>"#,
            encoding(r#"<CRC width="8"><Polynomial>07</Polynomial></CRC>"#)
        ),
        "",
    );
    assert_unsupported(&text, SAYS);
    assert_unsupported(&text, "container /Sat/I");
}

#[test]
fn a_command_container_check_with_no_parameter_is_refused() {
    let args = r#"<ArgumentTypeSet>
        <IntegerArgumentType name="A8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
      </ArgumentTypeSet><MetaCommandSet>"#;
    let cmd = command(
        "Go",
        r#"<Argument name="V" argumentTypeRef="A8"/>"#,
        r#"<ArgumentRefEntry argumentRef="V"/>"#,
    )
    .replace(
        "<EntryList>",
        &(encoding(r#"<Checksum name="sum8"/>"#) + "<EntryList>"),
    );
    let text = mission("", &format!("{args}{cmd}</MetaCommandSet>"));
    assert_unsupported(&text, SAYS);
    assert_unsupported(&text, "command container GoC");
}
