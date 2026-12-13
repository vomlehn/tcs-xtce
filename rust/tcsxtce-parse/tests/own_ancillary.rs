//! Tests that AncillaryData kept for tcs-xtce, any whose name starts
//! `tcs-xtce.`, is refused on every kind of element that may hold an
//! AncillaryDataSet, not only on the items compiled on their own: one of
//! each group (array and aggregate types, a member, an entry, an alarm, a
//! calibrator, a verifier, an algorithm, a stream and a BlockMetaCommand),
//! each refused as unsupported, naming the elements that hold it.

mod xtce;

use xtce::{
    aggregate_mission, array_mission, assert_unsupported, command,
    compile_skipping, dim, fixed, mission, param_refs, try_compile_with,
    Options,
};

/// What every refusal of AncillaryData kept for tcs-xtce says after its
/// name.
const OWN: &str = "is not supported (names starting tcs-xtce. are kept for \
                   tcs-xtce, which defines none)";

/// An AncillaryDataSet with one AncillaryData kept for tcs-xtce,
/// `tcs-xtce.x`.
const ADS: &str = r#"<AncillaryDataSet><AncillaryData name="tcs-xtce.x"/>
    </AncillaryDataSet>"#;

/// An AncillaryDataSet with AncillaryData of another name, which is
/// ignored.
const OTHER: &str = r#"<AncillaryDataSet><AncillaryData name="mine.x"/>
    </AncillaryDataSet>"#;

/// Builds telemetry of two containers: P, of parameters L and X, and Q,
/// of X alone, whose type U8 and entries are given.
///
/// # Arguments
///
/// * `u8_body` - The XML inside type U8, after its encoding.
/// * `enc`     - The XML inside U8's IntegerDataEncoding.
/// * `l_entry` - The XML inside P's entry for L.
/// * `more`    - More of the TelemetryMetaData, after the ContainerSet.
///
/// # Returns
///
/// The XTCE document.
fn telemetry(u8_body: &str, enc: &str, l_entry: &str, more: &str) -> String {
    mission(
        &format!(
            r#"<ParameterTypeSet>
              <IntegerParameterType name="U8" signed="false">
                <IntegerDataEncoding sizeInBits="8">{enc}
                </IntegerDataEncoding>{u8_body}
              </IntegerParameterType>
              <IntegerParameterType name="V8" signed="false">
                <IntegerDataEncoding sizeInBits="8"/>
              </IntegerParameterType>
            </ParameterTypeSet>
            <ParameterSet>
              <Parameter name="L" parameterTypeRef="U8"/>
              <Parameter name="X" parameterTypeRef="V8"/>
            </ParameterSet>
            <ContainerSet>
              <SequenceContainer name="P"><EntryList>
                <ParameterRefEntry parameterRef="L">{l_entry}
                </ParameterRefEntry>
                <ParameterRefEntry parameterRef="X"/>
              </EntryList></SequenceContainer>
              <SequenceContainer name="Q"><EntryList>
                <ParameterRefEntry parameterRef="X"/>
              </EntryList></SequenceContainer>
            </ContainerSet>{more}"#
        ),
        "",
    )
}

/// Gives the names of the packets a mission compiled.
///
/// # Arguments
///
/// * `text` - The XTCE document, compiled skipping what isn't supported.
///
/// # Returns
///
/// The names, in order.
fn packets_skipping(text: &str) -> Vec<String> {
    let m = compile_skipping(text);
    m.nodes
        .iter()
        .map(|n| n.get(&m.recs).name.clone())
        .collect()
}

#[test]
fn on_an_array_type() {
    let dims = dim(&fixed(0), &fixed(3));
    let text = array_mission(&dims, &param_refs(["Arr"]), "U8", "U8").replacen(
        r#"<ArrayParameterType name="A" arrayTypeRef="U8">"#,
        &format!(r#"<ArrayParameterType name="A" arrayTypeRef="U8">{ADS}"#),
        1,
    );
    assert_unsupported(
        &text,
        &format!("type /Sat/A: AncillaryData tcs-xtce.x {OWN}"),
    );
}

#[test]
fn on_an_aggregate_type_and_a_member() {
    let types = |own: &str, member: &str| {
        format!(
            r#"<AggregateParameterType name="A">{own}<MemberList>
              <Member name="M" typeRef="U8">{member}</Member>
            </MemberList></AggregateParameterType>"#
        )
    };
    let entries = param_refs(["Agg"]);
    assert_unsupported(
        &aggregate_mission(&types(ADS, ""), &entries),
        &format!("type /Sat/A: AncillaryData tcs-xtce.x {OWN}"),
    );
    assert_unsupported(
        &aggregate_mission(&types("", ADS), &entries),
        &format!(
            "type /Sat/A: in its MemberList/Member: AncillaryData \
             tcs-xtce.x {OWN}"
        ),
    );
    // AncillaryData of another name is ignored.
    compile_skipping(&aggregate_mission(&types(OTHER, OTHER), &entries));
}

#[test]
fn on_an_entry_skips_its_container() {
    let text = telemetry("", "", ADS, "");
    assert_unsupported(
        &text,
        &format!(
            "container /Sat/P: in its EntryList/ParameterRefEntry: \
             AncillaryData tcs-xtce.x {OWN}"
        ),
    );
    assert_eq!(packets_skipping(&text), ["Q"]);
    assert_eq!(packets_skipping(&telemetry("", "", OTHER, "")), ["P", "Q"]);
}

#[test]
fn on_an_alarm() {
    let alarm = format!(
        r#"<DefaultAlarm>{ADS}<StaticAlarmRanges>
          <WarningRange maxInclusive="200"/></StaticAlarmRanges>
        </DefaultAlarm>"#
    );
    let text = telemetry(&alarm, "", "", "");
    assert_unsupported(
        &text,
        &format!(
            "type /Sat/U8: in its DefaultAlarm: AncillaryData tcs-xtce.x {OWN}"
        ),
    );
    // The type is skipped, and P, which holds a value of it, with it.
    assert_eq!(packets_skipping(&text), ["Q"]);
}

#[test]
fn on_a_calibrator() {
    let cal = format!(
        r#"<DefaultCalibrator>{ADS}<PolynomialCalibrator>
          <Term coefficient="1" exponent="1"/></PolynomialCalibrator>
        </DefaultCalibrator>"#
    );
    assert_unsupported(
        &telemetry("", &cal, "", ""),
        &format!(
            "type /Sat/U8: in its IntegerDataEncoding/DefaultCalibrator: \
             AncillaryData tcs-xtce.x {OWN}"
        ),
    );
}

#[test]
fn on_a_verifier() {
    let verifiers = format!(
        r#"<VerifierSet><CompleteVerifier>{ADS}
          <ContainerRef containerRef="CC"/>
          <CheckWindow timeToStopChecking="PT1S"/>
        </CompleteVerifier></VerifierSet>"#
    );
    let mc = command(
        "C",
        "",
        r#"<FixedValueEntry binaryValue="00" sizeInBits="8"/>"#,
    )
    .replace(
        "</CommandContainer></MetaCommand>",
        &format!("</CommandContainer>{verifiers}</MetaCommand>"),
    );
    assert_unsupported(
        &mission("", &format!("<MetaCommandSet>{mc}</MetaCommandSet>")),
        &format!(
            "meta-command /Sat/C: in its VerifierSet/CompleteVerifier: \
             AncillaryData tcs-xtce.x {OWN}"
        ),
    );
}

#[test]
fn on_an_algorithm_is_never_skipped() {
    let alg = |ads: &str| {
        format!(
            r#"<AlgorithmSet><MathAlgorithm name="M">{ads}
              <MathOperation outputParameterRef="X">
                <ParameterInstanceRefOperand parameterRef="L"/>
                <TriggerSet><OnParameterUpdateTrigger parameterRef="L"/>
                </TriggerSet>
              </MathOperation>
            </MathAlgorithm></AlgorithmSet>"#
        )
    };
    let text = telemetry("", "", "", &alg(ADS));
    let want = format!(
        "SpaceSystem /Sat: in its TelemetryMetaData/AlgorithmSet/\
         MathAlgorithm: AncillaryData tcs-xtce.x {OWN}"
    );
    assert_unsupported(&text, &want);
    let skipping = try_compile_with(&[&text], &Options::skipping())
        .map(|_| ())
        .unwrap_err()
        .to_string();
    assert!(skipping.contains(&want), "{skipping}");
    compile_skipping(&telemetry("", "", "", &alg(OTHER)));
}

#[test]
fn on_a_stream() {
    let stream = format!(
        r#"<StreamSet><VariableFrameStream name="S">{ADS}
          <ContainerRef containerRef="Q"/>
          <SyncStrategy><Flag flagSizeInBits="7" flagBitType="zeros"/>
          </SyncStrategy>
        </VariableFrameStream></StreamSet>"#
    );
    assert_unsupported(
        &telemetry("", "", "", &stream),
        &format!("stream /Sat/S: AncillaryData tcs-xtce.x {OWN}"),
    );
}

#[test]
fn on_a_block_meta_command() {
    let block = |ads: &str| {
        format!(
            r#"<BlockMetaCommand name="B">{ads}<MetaCommandStepList>
              <MetaCommandStep metaCommandRef="C"/>
            </MetaCommandStepList></BlockMetaCommand>"#
        )
    };
    let doc = |ads: &str| {
        mission(
            "",
            &format!(
                "<MetaCommandSet>{}{}</MetaCommandSet>",
                command(
                    "C",
                    "",
                    r#"<FixedValueEntry binaryValue="00" sizeInBits="8"/>"#
                ),
                block(ads)
            ),
        )
    };
    assert_unsupported(
        &doc(ADS),
        &format!("BlockMetaCommand /Sat/B: AncillaryData tcs-xtce.x {OWN}"),
    );
    compile_skipping(&doc(OTHER));
}
