//! A local parameter whose type has no data encoding, which no packet
//! lays out, needs none: XTCE 1.3's BaseDataType says an encoding is
//! needed only for a value telemetered in some form, and 660.1-G-2 5.10
//! calls such a parameter a session variable. A meta-command's
//! ParameterToSet, or a verifier's comparison, may name one, and the
//! values the type's own attributes give are its values. Laid out in a
//! packet, or read raw, one is still refused under `--resolve-open
//! no-encoding` (incomplete 3).

use tcsxtce_parse::dynxtce::{numbered, Mission, Options, SetValue};
use tcsxtce_parse::resolve::Resolutions;
use tcsxtce_parse::setting::Spelling;

/// Makes a document: SpaceSystem `Sat`, with local parameters of types
/// without a data encoding, `Count` (an unsigned integer), `Level` (a
/// float), `Ready` (a boolean) and `Mode` (an enumeration), and a
/// meta-command `Cmd` of one 8-bit argument.
///
/// # Arguments
///
/// * `entries` - The entries of a container `Tlm`, or empty for none.
/// * `cmd`     - What `Cmd` gives after its CommandContainer.
///
/// # Returns
///
/// The document's XML.
fn doc(entries: &str, cmd: &str) -> String {
    let container = if entries.is_empty() {
        String::new()
    } else {
        format!(
            r#"<ContainerSet><SequenceContainer name="Tlm">
            <EntryList>{entries}</EntryList></SequenceContainer>
            </ContainerSet>"#
        )
    };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<SpaceSystem name="Sat" xmlns="http://www.omg.org/spec/XTCE/20250214">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="CountType" signed="false"
          sizeInBits="8"/>
      <FloatParameterType name="LevelType"/>
      <BooleanParameterType name="ReadyType"/>
      <EnumeratedParameterType name="ModeType">
        <EnumerationList>
          <Enumeration value="0" label="Off"/>
          <Enumeration value="1" label="On"/>
        </EnumerationList></EnumeratedParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="Count" parameterTypeRef="CountType">
        <ParameterProperties dataSource="local"/></Parameter>
      <Parameter name="Level" parameterTypeRef="LevelType">
        <ParameterProperties dataSource="local"/></Parameter>
      <Parameter name="Ready" parameterTypeRef="ReadyType">
        <ParameterProperties dataSource="local"/></Parameter>
      <Parameter name="Mode" parameterTypeRef="ModeType">
        <ParameterProperties dataSource="local"/></Parameter>
    </ParameterSet>
    {container}
  </TelemetryMetaData>
  <CommandMetaData>
    <ArgumentTypeSet>
      <IntegerArgumentType name="A8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
    </ArgumentTypeSet>
    <MetaCommandSet>
      <MetaCommand name="Cmd">
        <ArgumentList><Argument name="Op" argumentTypeRef="A8"
            initialValue="0"/>
        </ArgumentList>
        <CommandContainer name="CmdC"><EntryList>
          <ArgumentRefEntry argumentRef="Op"/>
        </EntryList></CommandContainer>
        {cmd}
      </MetaCommand>
    </MetaCommandSet>
  </CommandMetaData>
</SpaceSystem>
"#
    )
}

/// Makes a ParameterToSetList of one ParameterToSet with a NewValue.
///
/// # Arguments
///
/// * `parameter` - The parameter's name.
/// * `value`     - The NewValue.
///
/// # Returns
///
/// The XML.
fn to_set(parameter: &str, value: &str) -> String {
    format!(
        r#"<ParameterToSetList><ParameterToSet parameterRef="{parameter}">
        <NewValue>{value}</NewValue></ParameterToSet></ParameterToSetList>"#
    )
}

/// Reads a document with every open point at its default but those
/// given.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `resolve` - `issue:resolution` entries, as `--resolve-open` takes.
///
/// # Returns
///
/// The mission.
///
/// # Errors
///
/// The error's text, if the document is refused.
fn read(text: &str, resolve: &[&str]) -> Result<Mission, String> {
    let opts = Options {
        resolve: Resolutions::parse(resolve.iter().copied()).unwrap(),
        ..Options::default()
    };
    Mission::read_from_opts(numbered([text.as_bytes()]), &opts)
        .map_err(|e| e.render(Spelling::CommandLine))
}

/// Says whether a refusal is the one `--resolve-open no-encoding` makes
/// of a type without a data encoding laid out in a packet.
///
/// # Arguments
///
/// * `e` - The refusal's text.
///
/// # Returns
///
/// Whether it is.
fn laid_out_refusal(e: &str) -> bool {
    e.contains("a type without a data encoding, laid out in a packet")
        && e.contains("(incomplete 3)")
}

#[test]
fn a_parameter_to_set_may_set_a_local_parameter_without_an_encoding() {
    // A boolean's engineering value is open (ambiguous 22) whether it has
    // an encoding or not: boolean-value:boolean reads it as true or false.
    for (parameter, value, resolve) in [
        ("Count", "4", None),
        ("Level", "2.5", None),
        ("Ready", "true", Some("boolean-value:boolean")),
        ("Mode", "On", None),
    ] {
        let given: Vec<&str> = resolve.into_iter().collect();
        let m = read(&doc("", &to_set(parameter, value)), &given)
            .unwrap_or_else(|e| panic!("{parameter}: {e}"));
        let c = m.meta_command(m.top(), "/Sat/Cmd").unwrap();
        let set = &m.parameters_to_set(c)[0];
        assert_eq!(set.parameter.parameter, format!("/Sat/{parameter}"));
        assert_eq!(set.value, SetValue::Value(value.into()));
    }
}

#[test]
fn a_new_value_outside_the_types_own_values_is_refused() {
    // CountType is 8 bits, unsigned: its own attributes bound it, with no
    // encoding to.
    for value in ["256", "-1"] {
        let e = read(&doc("", &to_set("Count", value)), &[]).unwrap_err();
        assert!(e.contains("NewValue"), "{value}: {e}");
        assert!(!laid_out_refusal(&e), "{value}: {e}");
    }
    let e = read(&doc("", &to_set("Mode", "Standby")), &[]).unwrap_err();
    assert!(e.contains("NewValue"), "{e}");
}

#[test]
fn a_verifier_may_compare_a_local_parameter_without_an_encoding() {
    let cmd = r#"<VerifierSet><CompleteVerifier name="Done">
        <Comparison parameterRef="Count" value="6"/>
        <CheckWindow timeToStartChecking="PT0S"
        timeToStopChecking="PT10S"/></CompleteVerifier>
        </VerifierSet>"#;
    let m = read(&doc("", cmd), &[]).unwrap();
    let c = m.meta_command(m.top(), "/Sat/Cmd").unwrap();
    assert_eq!(m.verifiers(c).len(), 1);
}

#[test]
fn a_local_parameter_without_an_encoding_laid_out_is_still_refused() {
    // Set by a command and laid out in a packet as well: the packet's
    // entry needs an encoding, whichever is compiled first.
    let entry = r#"<ParameterRefEntry parameterRef="Count"/>"#;
    let e = read(&doc(entry, &to_set("Count", "4")), &[]).unwrap_err();
    assert!(laid_out_refusal(&e), "{e}");
    assert!(e.contains("no-encoding"), "{e}");
}

#[test]
fn a_raw_comparison_of_one_without_an_encoding_is_still_refused() {
    // Its raw value would be what an encoding holds, and it has none.
    let cmd = r#"<VerifierSet><CompleteVerifier name="Done">
        <Comparison parameterRef="Count" value="6"
            useCalibratedValue="false"/>
        <CheckWindow timeToStartChecking="PT0S"
        timeToStopChecking="PT10S"/></CompleteVerifier>
        </VerifierSet>"#;
    let e = read(&doc("", cmd), &[]).unwrap_err();
    assert!(e.contains("no-encoding"), "{e}");
}
