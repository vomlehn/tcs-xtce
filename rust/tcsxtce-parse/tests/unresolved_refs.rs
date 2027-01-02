//! Tests of how a reference that names nothing is refused, one test for
//! each kind of reference: as invalid where a validation rule of the XTCE
//! schema (an `appinfo`) requires what it names to exist, and as
//! unsupported everywhere else, since the schema has no `keyref` and its
//! `documentation` never makes a document invalid (see "References that
//! name nothing" in the manual). An invalid one is refused with
//! `--skip-unsupported` too; an unsupported one is left out under it,
//! with what holds it.
//!
//! The rules are the appinfos of XTCE 1.3's schema at lines 468
//! (RateInStreamSet), 1570 (Argument), 2944 (CustomStreamType), 3240 and
//! 3284 (baseType) and 5500 (Parameter), the same in XTCE 1.2's.

mod xtce;

use xtce::{
    assert_invalid, command, compile_skipping, mission, unsupported, U8_ARG,
};

/// What every refusal of a reference that names nothing as unsupported
/// says, in part.
const VALID_BUT: &str = "No validation rule of XTCE requires it to exist, \
                         so the document is valid, but tcs-xtce can't use \
                         a reference that names nothing";

/// What every refusal of a reference that names nothing as invalid says,
/// in part.
const RULE: &str = "A validation rule of XTCE requires it to exist";

/// The parameter type U8 and parameter A of it, in a ParameterTypeSet and
/// a ParameterSet, for the documents of the tests.
const TYPES_AND_A: &str = r#"
    <ParameterTypeSet>
      <IntegerParameterType name="U8" signed="false">
      <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet><Parameter name="A" parameterTypeRef="U8"/>
    </ParameterSet>"#;

/// Builds telemetry with U8 and A, and a container C holding `entries`,
/// and a container Ok holding A, which compiles.
///
/// # Arguments
///
/// * `entries` - The XML of C's entries.
///
/// # Returns
///
/// The XTCE document.
fn container_mission(entries: &str) -> String {
    mission(
        &format!(
            r#"{TYPES_AND_A}
            <ContainerSet>
              <SequenceContainer name="C"><EntryList>{entries}</EntryList>
              </SequenceContainer>
              <SequenceContainer name="Ok"><EntryList>
                <ParameterRefEntry parameterRef="A"/></EntryList>
              </SequenceContainer>
            </ContainerSet>"#
        ),
        "",
    )
}

/// Checks that a document is refused as unsupported for a reference that
/// names nothing, and that under `--skip-unsupported` it compiles, the
/// refusal listed with what is left out or among the warnings.
///
/// # Arguments
///
/// * `text` - The document.
/// * `want` - What the refusal must say, in part.
///
/// # Panics
///
/// If it isn't refused as unsupported, saying so, or is refused under
/// `--skip-unsupported`.
fn assert_skipped(text: &str, want: &str) {
    let got = unsupported(text);
    assert!(got.contains(want), "{got:?} does not say {want:?}");
    assert!(
        got.contains(VALID_BUT),
        "{got:?} does not say {VALID_BUT:?}"
    );
    let m = compile_skipping(text);
    assert!(
        m.skipped
            .iter()
            .chain(&m.warnings)
            .any(|s| s.contains(want)),
        "{want:?} is neither skipped nor warned of: {:?} {:?}",
        m.skipped,
        m.warnings
    );
}

/// Checks that a document is refused as invalid for a reference that
/// names nothing, with and without `--skip-unsupported`, naming the
/// rule.
///
/// # Arguments
///
/// * `text` - The document.
/// * `want` - What the refusal must say, in part.
/// * `line` - The XTCE 1.3 schema line the refusal must cite.
///
/// # Panics
///
/// If it isn't refused as invalid either way, saying so.
fn assert_required(text: &str, want: &str, line: &str) {
    assert_invalid(text, want);
    assert_invalid(text, RULE);
    assert_invalid(text, &format!("XTCE 1.3 schema line{line}"));
}

#[test]
fn a_parameter_type_ref_naming_nothing_is_invalid() {
    let text = mission(
        r#"<ParameterSet>
          <Parameter name="P" parameterTypeRef="Nope"/></ParameterSet>"#,
        "",
    );
    assert_required(
        &text,
        "unresolved parameter type reference 'Nope' in /Sat: no parameter \
         type of that name exists",
        " 5500",
    );
}

#[test]
fn an_argument_type_ref_naming_nothing_is_invalid() {
    let text = mission(
        "",
        &format!(
            "<MetaCommandSet>{}</MetaCommandSet>",
            command(
                "M",
                r#"<Argument name="X" argumentTypeRef="Nope"/>"#,
                r#"<ArgumentRefEntry argumentRef="X"/>"#,
            )
        ),
    );
    assert_required(
        &text,
        "unresolved argument type reference 'Nope' in /Sat: no argument \
         type of that name exists",
        " 1570",
    );
}

#[test]
fn a_base_type_naming_nothing_is_invalid() {
    let text = mission(
        r#"<ParameterTypeSet>
          <IntegerParameterType name="T" baseType="Nope"/>
        </ParameterTypeSet>"#,
        "",
    );
    assert_required(
        &text,
        "unresolved base type reference 'Nope' in /Sat: no base type of \
         that name exists",
        "s 3240",
    );
    // Why the appinfo, which asks for a like type, covers a type that
    // doesn't exist.
    assert_invalid(&text, "no type is like one that doesn't exist");
}

#[test]
fn a_time_type_base_type_naming_nothing_is_unsupported() {
    // The time types' baseType has no appinfo.
    let text = mission(
        r#"<ParameterTypeSet>
          <RelativeTimeParameterType name="T" baseType="Nope"/>
        </ParameterTypeSet>"#,
        "",
    );
    assert_skipped(&text, "unresolved base type reference 'Nope'");
}

/// Builds telemetry whose StreamSet holds `streams`, whose container F
/// holds A.
///
/// # Arguments
///
/// * `streams` - The XML inside the StreamSet.
///
/// # Returns
///
/// The XTCE document.
fn stream_mission(streams: &str) -> String {
    mission(
        &format!(
            r#"{TYPES_AND_A}
            <ContainerSet><SequenceContainer name="F"><EntryList>
              <ParameterRefEntry parameterRef="A"/></EntryList>
            </SequenceContainer></ContainerSet>
            <StreamSet>{streams}</StreamSet>"#
        ),
        "",
    )
}

/// A FixedFrameStream S carrying F, which compiles.
const FIXED_S: &str = r#"<FixedFrameStream name="S" frameLengthInBits="64">
    <ContainerRef containerRef="F"/>
    <SyncStrategy><SyncPattern pattern="1ACF" patternLengthInBits="16"/>
    </SyncStrategy></FixedFrameStream>"#;

#[test]
fn a_custom_stream_decoded_stream_ref_naming_nothing_is_invalid() {
    let custom = concat!(
        r#"<CustomStream name="C" encodedStreamRef="C" "#,
        r#"decodedStreamRef="Nope"><EncodingAlgorithm name="E"/>"#,
        r#"<DecodingAlgorithm name="D"/></CustomStream>"#,
    );
    assert_required(
        &stream_mission(&format!("{FIXED_S}{custom}")),
        "unresolved stream reference 'Nope' in /Sat: no stream of that \
         name exists",
        " 2944",
    );
}

#[test]
fn a_custom_stream_encoded_stream_ref_naming_nothing_is_invalid() {
    let custom = concat!(
        r#"<CustomStream name="C" encodedStreamRef="Nope" "#,
        r#"decodedStreamRef="S"><EncodingAlgorithm name="E"/>"#,
        r#"<DecodingAlgorithm name="D"/></CustomStream>"#,
    );
    assert_required(
        &stream_mission(&format!("{FIXED_S}{custom}")),
        "unresolved stream reference 'Nope' in /Sat: no stream of that \
         name exists",
        " 2944",
    );
}

#[test]
fn a_stream_ref_naming_nothing_is_unsupported() {
    let nested = concat!(
        r#"<VariableFrameStream name="V"><ContainerRef "#,
        r#"containerRef="F"/><StreamRef streamRef="Nope"/><SyncStrategy>"#,
        r#"<Flag/></SyncStrategy></VariableFrameStream>"#,
    );
    assert_skipped(
        &stream_mission(&format!("{FIXED_S}{nested}")),
        "unresolved stream reference 'Nope' in /Sat",
    );
}

#[test]
fn a_rate_in_stream_naming_nothing_is_invalid() {
    let text = mission(
        &format!(
            r#"{TYPES_AND_A}
            <ContainerSet><SequenceContainer name="F">
              <RateInStreamSet>
                <RateInStream streamRef="Nope" minimumValue="1"/>
              </RateInStreamSet>
              <EntryList><ParameterRefEntry parameterRef="A"/></EntryList>
            </SequenceContainer></ContainerSet>
            <StreamSet>{FIXED_S}</StreamSet>"#
        ),
        "",
    );
    assert_required(
        &text,
        "unresolved stream reference 'Nope' in /Sat: no stream of that \
         name exists",
        " 468",
    );
}

#[test]
fn a_rate_in_stream_naming_a_stream_compiles() {
    let text = mission(
        &format!(
            r#"{TYPES_AND_A}
            <ContainerSet><SequenceContainer name="F">
              <RateInStreamSet>
                <RateInStream streamRef="S" minimumValue="1"/>
              </RateInStreamSet>
              <EntryList><ParameterRefEntry parameterRef="A"/></EntryList>
            </SequenceContainer></ContainerSet>
            <StreamSet>{FIXED_S}</StreamSet>"#
        ),
        "",
    );
    xtce::compile(&text);
}

#[test]
fn a_parameter_ref_entry_naming_nothing_is_unsupported() {
    let text = container_mission(r#"<ParameterRefEntry parameterRef="Nope"/>"#);
    assert_skipped(
        &text,
        "unresolved parameter reference 'Nope' in /Sat: no parameter of \
         that name exists",
    );
    let m = compile_skipping(&text);
    assert!(m.nodes.iter().any(|n| n.get(&m.recs).name == "Ok"));
    assert!(!m.nodes.iter().any(|n| n.get(&m.recs).name == "C"));
}

#[test]
fn a_container_ref_entry_naming_nothing_is_unsupported() {
    assert_skipped(
        &container_mission(r#"<ContainerRefEntry containerRef="Nope"/>"#),
        "unresolved container reference 'Nope' in /Sat",
    );
}

#[test]
fn a_base_container_naming_nothing_is_unsupported() {
    let text = mission(
        &format!(
            r#"{TYPES_AND_A}
            <ContainerSet><SequenceContainer name="C"><EntryList>
              <ParameterRefEntry parameterRef="A"/></EntryList>
              <BaseContainer containerRef="Nope"/>
            </SequenceContainer></ContainerSet>"#
        ),
        "",
    );
    assert_skipped(&text, "unresolved container reference 'Nope' in /Sat");
}

#[test]
fn a_member_type_ref_naming_nothing_is_unsupported() {
    let text = mission(
        r#"<ParameterTypeSet>
          <AggregateParameterType name="T"><MemberList>
            <Member name="m" typeRef="Nope"/>
          </MemberList></AggregateParameterType>
        </ParameterTypeSet>"#,
        "",
    );
    assert_skipped(&text, "unresolved member type reference 'Nope' in /Sat");
}

#[test]
fn an_array_type_ref_naming_nothing_is_unsupported() {
    let text = mission(
        r#"<ParameterTypeSet>
          <ArrayParameterType name="T" arrayTypeRef="Nope">
            <DimensionList><Dimension>
              <StartingIndex><FixedValue>0</FixedValue></StartingIndex>
              <EndingIndex><FixedValue>1</FixedValue></EndingIndex>
            </Dimension></DimensionList>
          </ArrayParameterType>
        </ParameterTypeSet>"#,
        "",
    );
    assert_skipped(
        &text,
        "unresolved array element type reference 'Nope' in /Sat",
    );
}

#[test]
fn a_member_step_naming_nothing_is_unsupported() {
    let text = mission(
        r#"<ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <AggregateParameterType name="T"><MemberList>
            <Member name="m" typeRef="U8"/>
          </MemberList></AggregateParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="G" parameterTypeRef="T"/>
          <Parameter name="B" parameterTypeRef="U8"/>
        </ParameterSet>
        <ContainerSet><SequenceContainer name="C"><EntryList>
          <ParameterRefEntry parameterRef="G"/>
          <ParameterRefEntry parameterRef="B">
            <IncludeCondition><Comparison parameterRef="G.nope" value="1"/>
            </IncludeCondition>
          </ParameterRefEntry>
        </EntryList></SequenceContainer></ContainerSet>"#,
        "",
    );
    assert_skipped(
        &text,
        "it names member 'nope' of aggregate type /Sat/T, which has no \
         member of that name",
    );
}

#[test]
fn a_parameter_ref_in_a_parameter_set_naming_nothing_is_unsupported() {
    let text = mission(
        r#"<ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
        </ParameterTypeSet>
        <ParameterSet><Parameter name="A" parameterTypeRef="U8"/>
          <ParameterRef parameterRef="/Sat/Gone/Nope"/>
        </ParameterSet>"#,
        "",
    );
    // Not "/Sat/Nope": a ParameterRef in /Sat gives the name it finds
    // there, so that one would name the name it gives.
    assert_skipped(&text, "unresolved parameter reference '/Sat/Gone/Nope'");
}

#[test]
fn a_meta_command_ref_naming_nothing_is_unsupported() {
    let text = mission(
        "",
        r#"<MetaCommandSet><MetaCommandRef>/Sat/Gone/Nope</MetaCommandRef>
        </MetaCommandSet>"#,
    );
    assert_skipped(&text, "unresolved meta-command reference '/Sat/Gone/Nope'");
}

#[test]
fn a_base_meta_command_naming_nothing_is_unsupported() {
    let text = mission(
        "",
        &format!(
            r#"{U8_ARG}<MetaCommandSet><MetaCommand name="M">
            <BaseMetaCommand metaCommandRef="Nope"/>
            </MetaCommand></MetaCommandSet>"#
        ),
    );
    assert_skipped(&text, "unresolved meta-command reference 'Nope' in /Sat");
}

#[test]
fn an_argument_ref_entry_naming_nothing_is_unsupported() {
    let text = mission(
        "",
        &format!(
            "{U8_ARG}<MetaCommandSet>{}</MetaCommandSet>",
            command(
                "M",
                r#"<Argument name="X" argumentTypeRef="U8"/>"#,
                r#"<ArgumentRefEntry argumentRef="Nope"/>"#,
            )
        ),
    );
    assert_skipped(
        &text,
        "unresolved argument reference 'Nope' in meta-command /Sat/M",
    );
}

#[test]
fn an_argument_assignment_naming_nothing_is_unsupported() {
    let text = mission(
        "",
        &format!(
            r#"{U8_ARG}<MetaCommandSet>{}
            <MetaCommand name="D">
              <BaseMetaCommand metaCommandRef="M"><ArgumentAssignmentList>
                <ArgumentAssignment argumentName="Nope" argumentValue="1"/>
              </ArgumentAssignmentList></BaseMetaCommand>
              <CommandContainer name="DC"><EntryList/>
                <BaseContainer containerRef="MC"/></CommandContainer>
            </MetaCommand></MetaCommandSet>"#,
            command(
                "M",
                r#"<Argument name="X" argumentTypeRef="U8"/>"#,
                r#"<ArgumentRefEntry argumentRef="X"/>"#,
            )
        ),
    );
    assert_skipped(&text, "unresolved argument reference 'Nope'");
}

#[test]
fn an_algorithm_input_naming_nothing_is_unsupported() {
    let text = mission(
        // The output is a float, which every reading of
        // algorithm-output takes.
        r#"<ParameterTypeSet>
              <FloatParameterType name="F32">
              <FloatDataEncoding sizeInBits="32"/></FloatParameterType>
              <IntegerParameterType name="U8" signed="false">
              <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
            </ParameterTypeSet>
            <ParameterSet><Parameter name="A" parameterTypeRef="U8"/>
              <Parameter name="Out" parameterTypeRef="F32"/>
            </ParameterSet>
            <ContainerSet><SequenceContainer name="C"><EntryList>
              <ParameterRefEntry parameterRef="A"/></EntryList>
            </SequenceContainer></ContainerSet>
            <AlgorithmSet><MathAlgorithm name="M">
              <MathOperation outputParameterRef="Out">
                <ParameterInstanceRefOperand parameterRef="Nope"/>
                <TriggerSet><OnContainerUpdateTrigger containerRef="C"/>
                </TriggerSet>
              </MathOperation>
            </MathAlgorithm></AlgorithmSet>"#,
        "",
    );
    assert_skipped(&text, "unresolved parameter reference 'Nope' in /Sat");
}
