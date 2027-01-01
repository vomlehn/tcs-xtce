//! Tests that two inputs of one InputSet can't share a name.  An input is
//! named by its inputName, else by the last part of what it reads, and an
//! application is given the inputs by name, so two inputs of one name
//! can't be told apart: such an InputSet is refused as invalid.  Where
//! inputNames tell them apart, it is taken.  The algorithms whose function
//! is given bytes, streams' algorithms and commands' are tested in
//! `hook_inputs.rs`, verifiers' in `commanding.rs`.

mod xtce;

use xtce::{assert_invalid, compile, NS};

/// Two inputs named Temp, which read parameters Temp of SpaceSystems Sat
/// and Sat/Sub.
const SAME: &str = r#"<InputSet>
    <InputParameterInstanceRef parameterRef="/Sat/Temp"/>
    <InputParameterInstanceRef parameterRef="/Sat/Sub/Temp"/></InputSet>"#;

/// The inputs of [`SAME`], each given an inputName of its own.
const NAMED: &str = r#"<InputSet>
    <InputParameterInstanceRef parameterRef="/Sat/Temp" inputName="outer"/>
    <InputParameterInstanceRef parameterRef="/Sat/Sub/Temp"
        inputName="inner"/></InputSet>"#;

/// The input Temp of /Sat/Temp, and a Constant named Temp.
const CONSTANT: &str = r#"<InputSet>
    <InputParameterInstanceRef parameterRef="/Sat/Temp"/>
    <Constant constantName="Temp" value="3"/></InputSet>"#;

/// What the refusal of [`SAME`] says, in part.
const SAID: &str = "has two inputs named Temp: input 1 of its InputSet, \
                    InputParameterInstanceRef /Sat/Temp, and input 2, \
                    InputParameterInstanceRef /Sat/Sub/Temp";

/// What every refusal says of how to fix it.
const FIX: &str = "Give one of them a name of its own: an inputName on an \
                   InputParameterInstanceRef, or another constantName on a \
                   Constant";

/// Builds SpaceSystem Sat, with parameters Temp, W, whose type has
/// `alarm`, and O, and container P holding Temp, Sub/Temp, W and then
/// `entries`; and SpaceSystem Sat/Sub, with parameter Temp.
///
/// # Arguments
///
/// * `alarm`   - What goes in W's type after its encoding.
/// * `entries` - More entries of P.
/// * `tail`    - What follows the ContainerSet, such as an AlgorithmSet.
///
/// # Returns
///
/// The XTCE document.
fn doc(alarm: &str, entries: &str, tail: &str) -> String {
    format!(
        r#"<SpaceSystem xmlns="{NS}" name="Sat"><TelemetryMetaData>
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
            <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <IntegerParameterType name="Watched" signed="false">
            <IntegerDataEncoding sizeInBits="8"/>{alarm}
          </IntegerParameterType>
          <FloatParameterType name="F8">
            <IntegerDataEncoding sizeInBits="8"/></FloatParameterType>
          </ParameterTypeSet>
        <ParameterSet><Parameter name="Temp" parameterTypeRef="U8"/>
          <Parameter name="W" parameterTypeRef="Watched"/>
          <Parameter name="O" parameterTypeRef="F8"/></ParameterSet>
        <ContainerSet><SequenceContainer name="P"><EntryList>
          <ParameterRefEntry parameterRef="Temp"/>
          <ParameterRefEntry parameterRef="/Sat/Sub/Temp"/>
          <ParameterRefEntry parameterRef="W"/>{entries}
        </EntryList></SequenceContainer></ContainerSet>{tail}
        </TelemetryMetaData>
        <SpaceSystem name="Sub"><TelemetryMetaData><ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
            <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          </ParameterTypeSet><ParameterSet>
          <Parameter name="Temp" parameterTypeRef="U8"/></ParameterSet>
        </TelemetryMetaData></SpaceSystem></SpaceSystem>"#
    )
}

/// Builds [`doc`] with an entry O included when CustomAlgorithm X, given
/// `inputs`, says so.
///
/// # Arguments
///
/// * `inputs` - X's InputSet.
///
/// # Returns
///
/// The XTCE document.
fn criterion(inputs: &str) -> String {
    doc(
        "",
        &format!(
            r#"<ParameterRefEntry parameterRef="O"><IncludeCondition>
            <CustomAlgorithm name="X">{inputs}</CustomAlgorithm>
            </IncludeCondition></ParameterRefEntry>"#
        ),
        "",
    )
}

/// Builds [`doc`] with CustomAlgorithm Look of the AlgorithmSet, given
/// `inputs`, giving O when P is updated.
///
/// # Arguments
///
/// * `inputs` - Look's InputSet.
///
/// # Returns
///
/// The XTCE document.
fn algorithm(inputs: &str) -> String {
    doc(
        "",
        "",
        &format!(
            r#"<AlgorithmSet><CustomAlgorithm name="Look">{inputs}
            <OutputSet><OutputParameterRef parameterRef="O"
              outputName="o"/></OutputSet>
            <TriggerSet><OnContainerUpdateTrigger containerRef="P"/>
            </TriggerSet></CustomAlgorithm></AlgorithmSet>"#
        ),
    )
}

/// Builds [`doc`] with W's type checked by CustomAlarm Check, given
/// `inputs`.
///
/// # Arguments
///
/// * `inputs` - Check's InputSet.
///
/// # Returns
///
/// The XTCE document.
fn alarm(inputs: &str) -> String {
    doc(
        &format!(
            r#"<DefaultAlarm><CustomAlarm><InputAlgorithm name="Check">
            {inputs}</InputAlgorithm></CustomAlarm></DefaultAlarm>"#
        ),
        "",
        "",
    )
}

/// Checks a document builder: two inputs named Temp are refused, by
/// the same last part of what they read or by a Constant's name, and
/// taken once inputNames tell them apart.
///
/// # Arguments
///
/// * `build` - Builds the document from the InputSet.
/// * `what`  - What the refusal says has the inputs.
///
/// # Panics
///
/// If a refusal is missing or says something else, or the inputs with
/// names of their own aren't taken.
fn check(build: &dyn Fn(&str) -> String, what: &str) {
    compile(&build(NAMED));
    assert_invalid(&build(SAME), &format!("{what} {SAID}"));
    assert_invalid(&build(SAME), FIX);
    assert_invalid(
        &build(CONSTANT),
        "has two inputs named Temp: input 1 of its InputSet, \
         InputParameterInstanceRef /Sat/Temp, and input 2, Constant Temp \
         (value 3)",
    );
}

#[test]
fn a_criterions_inputs_have_names_of_their_own() {
    check(&criterion, "custom algorithm X");
}

#[test]
fn an_algorithms_inputs_have_names_of_their_own() {
    check(&algorithm, "custom algorithm Look");
}

#[test]
fn a_custom_alarms_inputs_have_names_of_their_own() {
    check(&alarm, "custom algorithm Check");
}

#[test]
fn an_input_name_like_another_inputs_parameter_is_refused() {
    // An inputName that is the last part of what another input reads.
    let inputs = r#"<InputSet>
        <InputParameterInstanceRef parameterRef="/Sat/Temp"/>
        <InputParameterInstanceRef parameterRef="/Sat/Sub/Temp"
            inputName="Temp"/></InputSet>"#;
    assert_invalid(
        &criterion(inputs),
        "input 2, InputParameterInstanceRef /Sat/Sub/Temp (inputName Temp)",
    );
}
