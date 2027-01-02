//! A meta-command's verifiers, significances, transmission constraints,
//! Interlock, parameters to set and alarm suspensions, reported as data by
//! the run-time codec.

use tcsxtce_parse::dynxtce::numbered;
use tcsxtce_parse::dynxtce::{
    AlgorithmInput, Condition, Duration, FailedWhen, Mission, NodeId, Operand,
    Options, ParamRef, Percent, Postfix, SetValue, Window,
};
use tcsxtce_parse::resolve::Resolutions;
use tcsxtce_parse::setting::Spelling;

/// Makes a document: SpaceSystem `Sat`, with telemetry parameters `T`
/// (an integer), `F` (a float), `On` (a boolean) and `Mode` (an
/// enumeration), a container `Ack`, and an abstract meta-command `Base`;
/// and SpaceSystem `Sat/Sub`, with a meta-command `Cmd` that extends it.
///
/// # Arguments
///
/// * `base` - What `Base` gives after its CommandContainer: its
///            significances and VerifierSet.
/// * `cmd`  - What `Cmd` gives after its CommandContainer.
///
/// # Returns
///
/// The document's XML.
fn doc(base: &str, cmd: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<SpaceSystem name="Sat" xmlns="http://www.omg.org/spec/XTCE/20250214">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
      <FloatParameterType name="F32">
        <FloatDataEncoding sizeInBits="32"/></FloatParameterType>
      <!-- The values below are written true and false, not the default
           strings True and False. -->
      <BooleanParameterType name="Flag" oneStringValue="true"
          zeroStringValue="false">
        <IntegerDataEncoding sizeInBits="8"/></BooleanParameterType>
      <EnumeratedParameterType name="ModeType">
        <IntegerDataEncoding sizeInBits="8"/>
        <EnumerationList>
          <Enumeration value="0" label="Off"/>
          <Enumeration value="1" label="On"/>
        </EnumerationList></EnumeratedParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="T" parameterTypeRef="U8"/>
      <Parameter name="F" parameterTypeRef="F32"/>
      <Parameter name="On" parameterTypeRef="Flag"/>
      <Parameter name="Mode" parameterTypeRef="ModeType"/>
    </ParameterSet>
    <ContainerSet>
      <SequenceContainer name="Ack"><EntryList>
        <ParameterRefEntry parameterRef="T"/>
      </EntryList></SequenceContainer>
    </ContainerSet>
  </TelemetryMetaData>
  <CommandMetaData>
    <ArgumentTypeSet>
      <IntegerArgumentType name="A8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
    </ArgumentTypeSet>
    <MetaCommandSet>
      <MetaCommand name="Base" abstract="true">
        <ArgumentList><Argument name="Op" argumentTypeRef="A8"/>
        </ArgumentList>
        <CommandContainer name="BaseC"><EntryList>
          <ArgumentRefEntry argumentRef="Op"/>
        </EntryList></CommandContainer>
        {base}
      </MetaCommand>
    </MetaCommandSet>
  </CommandMetaData>
  <SpaceSystem name="Sub">
    <CommandMetaData>
      <MetaCommandSet>
        <MetaCommand name="Cmd">
          <BaseMetaCommand metaCommandRef="/Sat/Base"/>
          <CommandContainer name="CmdC"><EntryList/>
            <BaseContainer containerRef="/Sat/BaseC"/>
          </CommandContainer>
          {cmd}
        </MetaCommand>
      </MetaCommandSet>
    </CommandMetaData>
  </SpaceSystem>
</SpaceSystem>
"#
    )
}

/// Makes a VerifierSet.
///
/// # Arguments
///
/// * `inner` - Its verifiers.
///
/// # Returns
///
/// The XML.
fn set(inner: &str) -> String {
    format!("<VerifierSet>{inner}</VerifierSet>")
}

/// Makes a verifier of a stage that passes when `T` equals a value.
///
/// # Arguments
///
/// * `stage` - The element's name without `Verifier`.
/// * `name`  - Its name; empty for none, which the schema allows, as a
///             verifier's name is optional (an empty one it refuses).
/// * `value` - The value of `T` that passes it.
///
/// # Returns
///
/// The XML.
fn simple(stage: &str, name: &str, value: u8) -> String {
    let name = if name.is_empty() {
        String::new()
    } else {
        format!(r#" name="{name}""#)
    };
    format!(
        r#"<{stage}Verifier{name}>
          <Comparison parameterRef="/Sat/T" value="{value}"/>
          <CheckWindow timeToStopChecking="PT10S"/></{stage}Verifier>"#
    )
}

/// The readings tests/mission/commanding.xtce is read with, one a line,
/// which the documents here, built like it, rely on too.
const COMMANDING: &str =
    include_str!("../../../tests/mission/commanding-resolve-open.txt");

/// Gives the readings tests/mission/commanding-resolve-open.txt names,
/// then those given.
///
/// # Arguments
///
/// * `resolve` - `issue:resolution` entries, as `--resolve-open` takes,
///               which win over the file's.
///
/// # Returns
///
/// The resolutions.
fn resolutions(resolve: &[&str]) -> Resolutions {
    Resolutions::parse(
        COMMANDING
            .lines()
            .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
            .chain(resolve.iter().copied()),
    )
    .unwrap()
}

/// Reads a document, resolving open issues as
/// tests/mission/commanding-resolve-open.txt says, then as given.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `resolve` - `issue:resolution` entries, as `--resolve-open` takes,
///               which win over the file's.
///
/// # Returns
///
/// The mission, and `Cmd`'s handle.
///
/// # Errors
///
/// The error's text, if the document is refused.
fn read(text: &str, resolve: &[&str]) -> Result<(Mission, NodeId), String> {
    let opts = Options {
        resolve: resolutions(resolve),
        ..Options::default()
    };
    let m = Mission::read_from_opts(numbered([text.as_bytes()]), &opts)
        .map_err(|e| e.render(Spelling::CommandLine))?;
    let cmd = m.meta_command(m.top(), "/Sat/Sub/Cmd").unwrap();
    Ok((m, cmd))
}

/// Gives the stage and name of each of `Cmd`'s verifiers.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `cmd` - `Cmd`'s handle.
///
/// # Returns
///
/// `stage:name` of each.
fn names(m: &Mission, cmd: NodeId) -> Vec<String> {
    m.verifiers(cmd)
        .iter()
        .map(|v| format!("{}:{}", v.stage, v.name))
        .collect()
}

/// A reference to a parameter of `Sat`, read calibrated.
///
/// # Arguments
///
/// * `name` - The parameter's name.
///
/// # Returns
///
/// The reference.
fn p(name: &str) -> ParamRef {
    ParamRef {
        parameter: format!("/Sat/{name}"),
        path: String::new(),
        instance: 0,
        calibrated: true,
    }
}

#[test]
fn each_kind_of_verifier_is_reported_as_data() {
    let verifiers = set(r#"
      <AcceptedVerifier>
        <ContainerRef containerRef="/Sat/Ack"/>
        <CheckWindow timeToStartChecking="PT1S" timeToStopChecking="PT5S"
                     timeWindowIsRelativeTo="timeLastVerifierPassed"/>
      </AcceptedVerifier>
      <ExecutionVerifier name="Going">
        <ParameterValueChange><ParameterRef parameterRef="/Sat/F"/>
          <Change value="2.5"/></ParameterValueChange>
        <CheckWindow timeToStopChecking="PT1M"/>
        <PercentComplete><DynamicValue>
          <ParameterInstanceRef parameterRef="/Sat/T"/>
          <LinearAdjustment slope="0.5"/></DynamicValue></PercentComplete>
      </ExecutionVerifier>
      <CompleteVerifier name="Done">
        <BooleanExpression><ORedConditions>
          <Condition><ParameterInstanceRef parameterRef="/Sat/Mode"/>
            <ComparisonOperator>==</ComparisonOperator>
            <Value>On</Value></Condition>
          <ANDedConditions>
            <Condition><ParameterInstanceRef parameterRef="/Sat/T"
                instance="-1" useCalibratedValue="false"/>
              <ComparisonOperator>&lt;</ComparisonOperator>
              <ParameterInstanceRef parameterRef="/Sat/F"/></Condition>
            <Condition><ParameterInstanceRef parameterRef="/Sat/On"/>
              <ComparisonOperator>!=</ComparisonOperator>
              <Value>false</Value></Condition>
          </ANDedConditions>
        </ORedConditions></BooleanExpression>
        <CheckWindowAlgorithms>
          <StartCheck name="StartAt"/>
          <StopTime name="StopAt"><InputSet>
            <Constant constantName="limit" value="10"/>
            <InputParameterInstanceRef parameterRef="/Sat/F"/>
          </InputSet></StopTime>
        </CheckWindowAlgorithms>
        <ArgumentRestrictionList>
          <ArgumentAssignment argumentName="Op" argumentValue="3"/>
        </ArgumentRestrictionList>
        <ReturnParmRef parameterRef="/Sat/T"/>
      </CompleteVerifier>
      <FailedVerifier>
        <ComparisonList>
          <Comparison parameterRef="/Sat/T" value="9"
                      comparisonOperator="&gt;="/>
        </ComparisonList>
        <CheckWindow timeToStopChecking="PT2S"/>
        <ReturnParmRef parameterRef="/Sat/F"/>
      </FailedVerifier>"#);
    let (m, cmd) = read(&doc("", &verifiers), &[]).unwrap();
    let v = m.verifiers(cmd);
    assert_eq!(
        names(&m, cmd),
        ["Accepted:", "Execution:Going", "Complete:Done", "Failed:"]
    );
    assert!(v.iter().all(|v| v.by == "/Sat/Sub/Cmd"));
    assert_eq!(v[0].condition, Condition::Container("/Sat/Ack".into()));
    let Window::Times {
        start,
        stop,
        relative_to,
    } = &v[0].window
    else {
        panic!("{:?}", v[0].window);
    };
    assert_eq!(
        (
            start.as_ref().and_then(Duration::fixed_nanoseconds),
            stop.fixed_nanoseconds(),
            stop.text.as_str(),
            relative_to.as_str()
        ),
        (
            Some(1_000_000_000),
            Some(5_000_000_000),
            "PT5S",
            "timeLastVerifierPassed"
        )
    );
    assert_eq!(
        v[1].condition,
        Condition::Change {
            parameter: p("F"),
            delta: 2.5
        }
    );
    assert_eq!(
        v[1].percent,
        Some(Percent::Parameter {
            parameter: p("T"),
            slope: 0.5,
            intercept: 0.0
        })
    );
    let raw_previous = ParamRef {
        instance: -1,
        calibrated: false,
        ..p("T")
    };
    assert_eq!(
        v[2].condition,
        Condition::Any(vec![
            Condition::Compare {
                left: p("Mode"),
                op: "==".into(),
                right: Operand::Value("On".into()),
            },
            Condition::All(vec![
                Condition::Compare {
                    left: raw_previous,
                    op: "<".into(),
                    right: Operand::Parameter(p("F")),
                },
                Condition::Compare {
                    left: p("On"),
                    op: "!=".into(),
                    right: Operand::Value("false".into()),
                },
            ]),
        ])
    );
    assert_eq!(
        v[2].window,
        Window::Algorithms {
            start: "StartAt".into(),
            stop: "StopAt".into(),
            start_inputs: vec![],
            stop_inputs: vec![
                AlgorithmInput::Constant {
                    name: "limit".into(),
                    value: "10".into()
                },
                AlgorithmInput::Parameter {
                    name: "F".into(),
                    parameter: p("F")
                },
            ],
        }
    );
    assert_eq!(v[2].arguments, [("Op".to_string(), "3".to_string())]);
    assert_eq!(v[2].returns, Some(p("T")));
    // A failed verifier's ReturnParmRef, as a complete verifier's.
    assert_eq!(v[3].returns, Some(p("F")));
    assert_eq!(
        v[3].condition,
        Condition::All(vec![Condition::Compare {
            left: p("T"),
            op: ">=".into(),
            right: Operand::Value("9".into()),
        }])
    );
}

#[test]
fn a_verifiers_past_instance_follows_instance_zero() {
    // Undefined 90: a verifier's condition on instance -1 of T, outside
    // any packet, is reported as written where instance-zero:last puts
    // instance 0 at the latest value, which a negative instance counts
    // back from; else refused, as nothing says where instance 0 is
    // outside a packet.
    let text = doc(
        "",
        &set(r#"
      <CompleteVerifier name="Done"><Comparison parameterRef="/Sat/T"
          instance="-1" value="9"/>
        <CheckWindow timeToStopChecking="PT10S"/></CompleteVerifier>"#),
    );
    let (m, cmd) = read(&text, &["instance-zero:last"]).unwrap();
    assert_eq!(names(&m, cmd), ["Complete:Done"]);
    let got = read(&text, &["instance-zero:reject"]).unwrap_err();
    assert!(got.contains("instance-zero:reject rejects it"), "{got}");
    assert!(got.contains("(contradictory 28)"), "{got}");
    let got = read(&text, &["instance-zero:first-in-packet"]).unwrap_err();
    assert!(got.contains("give instance-zero:last"), "{got}");
}

#[test]
fn a_verifier_of_one_stage_replaces_its_bases() {
    let base = set(&simple("Accepted", "Old", 1));
    let cmd = set(&simple("Accepted", "New", 2));
    let (m, c) = read(&doc(&base, &cmd), &[]).unwrap();
    assert_eq!(names(&m, c), ["Accepted:New"]);
    // Stages only one of them gives are kept, in the schema's order.
    let base = set(&simple("Failed", "F", 1));
    let cmd = set(&simple("Queued", "Q", 2));
    let (m, c) = read(&doc(&base, &cmd), &[]).unwrap();
    assert_eq!(names(&m, c), ["Queued:Q", "Failed:F"]);
    assert_eq!(m.verifiers(c)[1].by, "/Sat/Base");
}

#[test]
fn complete_verifiers_of_both_are_added_to_the_bases() {
    // Contradictory 66: own Complete verifiers are "added to" the base's
    // (XTCE 1.3, 6.1.3.2.8), after them, a same-named one kept beside
    // the base's, with no option.
    let base = set(&format!(
        "{}{}",
        simple("Complete", "A", 1),
        simple("Complete", "Shared", 2)
    ));
    let cmd = set(&format!(
        "{}{}",
        simple("Complete", "Shared", 3),
        simple("Complete", "B", 4)
    ));
    let (m, c) = read(&doc(&base, &cmd), &[]).unwrap();
    assert_eq!(
        names(&m, c),
        [
            "Complete:A",
            "Complete:Shared",
            "Complete:Shared",
            "Complete:B",
        ]
    );
    let e = Resolutions::parse(["verifier-inheritance:base-first-all"])
        .unwrap_err();
    assert!(
        e.to_string()
            .contains("verifier-inheritance is a departure from XTCE"),
        "{e}"
    );
}

#[test]
fn an_execution_verifier_replaces_the_bases() {
    // "All others will override" (XTCE 1.3, 6.1.3.2.8), as the Green
    // Book's Table 4-20 accrues Complete verifiers alone.
    let base = set(&simple("Execution", "A", 1));
    let cmd = set(&simple("Execution", "B", 2));
    let (m, c) = read(&doc(&base, &cmd), &[]).unwrap();
    assert_eq!(names(&m, c), ["Execution:B"]);
}

/// Reads `Cmd`'s verifiers with `--match-implementation
/// verifier-inheritance:yamcs`.
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Returns
///
/// `stage:name` of each verifier kept.
fn yamcs_verifiers(text: &str) -> Vec<String> {
    let mut resolve = resolutions(&[]);
    resolve
        .match_implementations(["verifier-inheritance:yamcs"])
        .unwrap();
    let opts = Options {
        resolve,
        ..Options::default()
    };
    let m =
        Mission::read_from_opts(numbered([text.as_bytes()]), &opts).unwrap();
    let cmd = m.meta_command(m.top(), "/Sat/Sub/Cmd").unwrap();
    names(&m, cmd)
}

/// Makes a verifier with no name, as [`simple`] makes one with a name.
///
/// # Arguments
///
/// * `stage` - The stage, such as `Complete`.
/// * `value` - The value of `T` it waits for.
///
/// # Returns
///
/// The verifier's XML.
fn unnamed(stage: &str, value: u8) -> String {
    simple(stage, "X", value).replace(r#" name="X""#, "")
}

#[test]
fn yamcs_keeps_the_first_verifier_of_each_stage_from_the_root_down() {
    // Yamcs's stage is a verifier's name, or its element's stage when it
    // has none. A base's verifier wins over the derived command's, and
    // only the first of several unnamed Complete verifiers is kept.
    let base = set(&format!(
        "{}{}{}",
        unnamed("Accepted", 1),
        unnamed("Complete", 2),
        unnamed("Complete", 3)
    ));
    let cmd = set(&format!(
        "{}{}{}",
        unnamed("Accepted", 4),
        unnamed("Queued", 5),
        unnamed("Complete", 6)
    ));
    let (m, c) = {
        let mut resolve = resolutions(&[]);
        resolve
            .match_implementations(["verifier-inheritance:yamcs"])
            .unwrap();
        let opts = Options {
            resolve,
            ..Options::default()
        };
        let text = doc(&base, &cmd);
        let m = Mission::read_from_opts(numbered([text.as_bytes()]), &opts)
            .unwrap();
        let c = m.meta_command(m.top(), "/Sat/Sub/Cmd").unwrap();
        (m, c)
    };
    let kept: Vec<(String, String)> = m
        .verifiers(c)
        .iter()
        .map(|v| (v.stage.clone(), v.by.clone()))
        .collect();
    let base_ = "/Sat/Base".to_string();
    assert_eq!(
        kept,
        [
            ("Accepted".to_string(), base_.clone()),
            ("Queued".to_string(), "/Sat/Sub/Cmd".to_string()),
            ("Complete".to_string(), base_),
        ]
    );
    // Named verifiers are kept by name: Complete verifiers of different
    // names all stay, and a name already kept drops the later one, of
    // whatever stage.
    let base = set(&format!(
        "{}{}",
        simple("Accepted", "Shared", 1),
        simple("Complete", "C1", 2)
    ));
    let cmd = set(&format!(
        "{}{}",
        simple("Complete", "C2", 3),
        simple("Complete", "Shared", 4)
    ));
    assert_eq!(
        yamcs_verifiers(&doc(&base, &cmd)),
        ["Accepted:Shared", "Complete:C1", "Complete:C2"]
    );
    // With no base, a command's own second unnamed Complete verifier
    // goes too.
    let own = set(&format!(
        "{}{}",
        unnamed("Complete", 1),
        unnamed("Complete", 2)
    ));
    assert_eq!(yamcs_verifiers(&doc("", &own)), ["Complete:"]);
}

/// Only the significances the Element Description's Table 4-20 puts in
/// force are listed: the nearest DefaultSignificance, which overrides
/// every base's, then each ContextSignificance along the chain of base
/// meta-commands, its own first, as the table "prefixes" a derived
/// meta-command's ContextSignificanceList to its parent's.
#[test]
fn significances_in_force_are_listed_the_default_then_contexts() {
    let base = r#"<DefaultSignificance consequenceLevel="vital"
        reasonForWarning="base" spaceSystemAtRisk="/Sat"/>
      <ContextSignificanceList><ContextSignificance>
        <ContextMatch><Comparison parameterRef="/Sat/T" value="5"/>
        </ContextMatch>
        <Significance consequenceLevel="forbidden"
          spaceSystemAtRisk="/Sat"/>
      </ContextSignificance></ContextSignificanceList>"#;
    let cmd = r#"<DefaultSignificance reasonForWarning="own"/>
      <ContextSignificanceList><ContextSignificance>
        <ContextMatch><Comparison parameterRef="/Sat/T" value="4"/>
        </ContextMatch>
        <Significance consequenceLevel="critical"/>
      </ContextSignificance></ContextSignificanceList>"#;
    let (m, c) = read(&doc(base, cmd), &[]).unwrap();
    let s = m.significance(c);
    let seen: Vec<(&str, &str, Option<&str>, &str, bool)> = s
        .iter()
        .map(|s| {
            (
                s.by.as_str(),
                s.level.as_str(),
                s.reason.as_deref(),
                s.at_risk.as_str(),
                s.context.is_some(),
            )
        })
        .collect();
    // Base's DefaultSignificance is overridden by Cmd's, and so isn't
    // listed.
    assert_eq!(
        seen,
        [
            ("/Sat/Sub/Cmd", "normal", Some("own"), "/Sat/Sub", false),
            ("/Sat/Sub/Cmd", "critical", None, "/Sat/Sub", true),
            ("/Sat/Base", "forbidden", None, "/Sat", true),
        ]
    );
    assert_eq!(
        s[1].context,
        Some(Condition::Compare {
            left: p("T"),
            op: "==".into(),
            right: Operand::Value("4".into()),
        })
    );
    assert_eq!(
        m.default_significance(c).unwrap().reason.as_deref(),
        Some("own")
    );
    // Without its own, the nearest base's is the default, listed first,
    // ahead of every context's.
    let cmd = r#"<ContextSignificanceList><ContextSignificance>
        <ContextMatch><Comparison parameterRef="/Sat/T" value="4"/>
        </ContextMatch>
        <Significance consequenceLevel="critical"/>
      </ContextSignificance></ContextSignificanceList>"#;
    let (m, c) = read(&doc(base, cmd), &[]).unwrap();
    let seen: Vec<(&str, &str)> = m
        .significance(c)
        .iter()
        .map(|s| (s.by.as_str(), s.level.as_str()))
        .collect();
    assert_eq!(
        seen,
        [
            ("/Sat/Base", "vital"),
            ("/Sat/Sub/Cmd", "critical"),
            ("/Sat/Base", "forbidden"),
        ]
    );
    assert_eq!(
        m.default_significance(c).unwrap().reason.as_deref(),
        Some("base")
    );
}

/// A reasonForWarning left out, which the schemas give no default, is
/// reported as not given, and one given empty as given and empty, so a
/// program can tell the two apart.
#[test]
fn a_reason_left_out_is_told_from_one_given_empty() {
    let absent = r#"<DefaultSignificance consequenceLevel="vital"/>"#;
    let empty = r#"<DefaultSignificance reasonForWarning=""/>"#;
    let (m, c) = read(&doc("", absent), &[]).unwrap();
    assert_eq!(m.default_significance(c).unwrap().reason, None);
    let (m, c) = read(&doc("", empty), &[]).unwrap();
    assert_eq!(
        m.default_significance(c).unwrap().reason.as_deref(),
        Some("")
    );
}

/// Gives the reasons of the significances a meta-command has when no
/// context's holds, as `Mission::default_significances` gives them.
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Returns
///
/// Each one's reasonForWarning, `None` where it isn't given.
fn defaults(text: &str) -> Vec<Option<String>> {
    let (m, c) = read(text, &[]).unwrap();
    m.default_significances(c)
        .map(|s| s.reason.clone())
        .collect()
}

/// Gives a reasonForWarning that is given, as `defaults` reports it.
///
/// # Arguments
///
/// * `reason` - The reason.
///
/// # Returns
///
/// The reason, given.
fn given(reason: &str) -> Option<String> {
    Some(reason.to_string())
}

#[test]
fn the_nearest_default_significance_overrides_the_others() {
    // Incomplete 27: the specification and schema don't say what a
    // derived meta-command's own DefaultSignificance does to its base's,
    // and the Element Description's Table 4-20 settles it: the child's
    // overrides the parent's. So no reading refuses a meta-command with
    // both.
    let base = r#"<DefaultSignificance consequenceLevel="vital"
        reasonForWarning="base" spaceSystemAtRisk="/Sat"/>"#;
    let own = r#"<DefaultSignificance reasonForWarning="own"/>"#;
    let both = doc(base, own);
    assert_eq!(defaults(&both), [given("own")]);
    assert_eq!(defaults(&doc(base, "")), [given("base")]);
    assert_eq!(defaults(&doc("", own)), [given("own")]);
    assert!(defaults(&doc("", "")).is_empty());
    // The overridden default isn't in force, and so isn't reported.
    let (m, c) = read(&both, &[]).unwrap();
    assert_eq!(m.significance(c).len(), 1);
    assert_eq!(
        m.default_significance(c).unwrap().reason.as_deref(),
        Some("own")
    );
    // significance-inheritance is no issue of --resolve-open's now.
    for gone in [
        "significance-inheritance:reject",
        "significance-inheritance:additive",
        "significance-inheritance:override",
    ] {
        assert!(Resolutions::parse([gone]).is_err(), "{gone}");
    }
}

/// A significance level the schema doesn't allow is refused, naming the
/// attribute, its element and the values the schema allows; one that an
/// XTCE document other than the schema gives says where it comes from.
#[test]
fn a_significance_level_the_schema_refuses_lists_the_allowed() {
    let allowed = "which are \"normal\", \"vital\", \"critical\", \
                   \"forbidden\", \"user1\" and \"user2\"; use one of them";
    for (level, from) in [
        ("watch", Some("the Green Book's example (CCSDS 660.1-G-2")),
        ("severe", Some("the XTCE specification's text (6.1.3.2.5)")),
        ("bad", None),
    ] {
        let base =
            format!(r#"<DefaultSignificance consequenceLevel="{level}"/>"#);
        let e = read(&doc(&base, ""), &[]).unwrap_err();
        let found = format!(
            "attribute consequenceLevel on <DefaultSignificance>: \
             \"{level}\" is not one of the values the XTCE 1.3 schema \
             allows for ConsequenceLevelType"
        );
        assert!(e.contains(&found), "{e}");
        assert!(e.contains(allowed), "{e}");
        match from {
            Some(f) => {
                assert!(e.contains(f), "{e}");
                assert!(e.contains("(contradictory 63 in xtce-issues)"), "{e}");
            }
            None => assert!(!e.contains("contradictory"), "{e}"),
        }
    }
}

#[test]
fn an_inherited_space_system_at_risk_is_read_on_request() {
    // Base is in /Sat, Cmd in /Sat/Sub: which is "the current
    // SpaceSystem" for Base's Significance, as Cmd inherits it?
    let base = r#"<DefaultSignificance consequenceLevel="vital"/>"#;
    let text = doc(base, "");
    let e = read(&text, &[]).err().unwrap();
    assert!(e.contains("undefined 54"), "{e}");
    assert!(e.contains("space-system-at-risk"), "{e}");
    let at = |r: &str| {
        let (m, c) = read(&text, &[r]).unwrap();
        m.significance(c)[0].at_risk.clone()
    };
    assert_eq!(at("space-system-at-risk:defining"), "/Sat");
    assert_eq!(at("space-system-at-risk:issuing"), "/Sat/Sub");
    // An inherited ContextSignificance raises it too, though Cmd gives a
    // DefaultSignificance of its own.
    let base = r#"<ContextSignificanceList><ContextSignificance>
        <ContextMatch><Comparison parameterRef="/Sat/T" value="5"/>
        </ContextMatch>
        <Significance consequenceLevel="critical"/>
      </ContextSignificance></ContextSignificanceList>"#;
    let own = r#"<DefaultSignificance spaceSystemAtRisk="/Sat/Sub"/>"#;
    let e = read(&doc(base, own), &[]).err().unwrap();
    assert!(e.contains("undefined 54"), "{e}");
    assert!(e.contains("space-system-at-risk"), "{e}");
}

/// A base's DefaultSignificance that a derived meta-command's own
/// overrides is never in force (Table 4-20 of the Element Description),
/// so it puts no SpaceSystem at risk: it is accepted under
/// `space-system-at-risk:reject` though it has no spaceSystemAtRisk and
/// its base is in another SpaceSystem.
#[test]
fn an_overridden_base_default_puts_nothing_at_risk() {
    let base = r#"<DefaultSignificance consequenceLevel="vital"/>"#;
    let own = r#"<DefaultSignificance reasonForWarning="own"/>"#;
    let (m, c) =
        read(&doc(base, own), &["space-system-at-risk:reject"]).unwrap();
    let s = m.significance(c);
    assert_eq!(s.len(), 1);
    assert_eq!(s[0].by, "/Sat/Sub/Cmd");
    assert_eq!(s[0].at_risk, "/Sat/Sub");
    // An error in it is still found, though it isn't in force.
    let base = r#"<DefaultSignificance spaceSystemAtRisk="/Nowhere"/>"#;
    assert!(read(&doc(base, own), &[]).is_err());
}

#[test]
fn a_space_system_naming_itself_by_its_name_alone_is_unresolved() {
    // Undefined 86, settled by the Element Description: a SpaceSystem's
    // name is an item of the SpaceSystem above it, not of itself, so
    // Cmd, in /Sat/Sub, naming /Sat by its name alone names nothing, with
    // no option: no SpaceSystem the search looks in has a SpaceSystem Sat
    // in it. includes-self, the reading the settling text rules out,
    // found /Sat.
    let cmd = r#"<DefaultSignificance spaceSystemAtRisk="Sat"/>"#;
    let text = doc("", cmd);
    let upward = "name-scope:upward";
    for flags in [&[upward][..], &["all:tcsxtce-0", upward]] {
        let e = read(&text, flags).unwrap_err();
        assert!(e.contains("unresolved SpaceSystem reference 'Sat'"), "{e}");
        assert!(!e.contains("self-name"), "{e}");
    }
    // The root naming itself, under any name-scope reading.
    let root = doc(r#"<DefaultSignificance spaceSystemAtRisk="Sat"/>"#, "");
    for scope in ["name-scope:reject", upward, "name-scope:local"] {
        let e = read(&root, &[scope]).unwrap_err();
        assert!(
            e.contains("unresolved SpaceSystem reference 'Sat'"),
            "{scope}: {e}"
        );
    }
    // A child named from the SpaceSystem above it is found, as before.
    let own = doc("", r#"<DefaultSignificance spaceSystemAtRisk="Sub"/>"#);
    let (m, c) = read(&own, &[upward]).unwrap();
    assert_eq!(m.significance(c)[0].at_risk, "/Sat/Sub");
}

#[test]
fn values_and_names_are_checked() {
    let bad = |verifier: &str, says: &str| {
        let e = read(&doc("", &set(verifier)), &[]).err().unwrap();
        assert!(e.contains(says), "{e}");
    };
    bad(
        &simple("Accepted", "A", 1).replace("/Sat/T", "/Sat/Nope"),
        "Nope",
    );
    bad(
        &simple("Accepted", "A", 1).replace("value=\"1\"", "value=\"256\""),
        "256",
    );
    bad(
        &simple("Accepted", "A", 1).replace("PT10S", "10 seconds"),
        "which isn't a duration, such as PT1S",
    );
    bad(
        &simple("Accepted", "A", 1).replace(
            "parameterRef=\"/Sat/T\"",
            "parameterRef=\"/Sat/T\" instance=\"1\"",
        ),
        "yet to come",
    );
    bad(
        r#"<AcceptedVerifier><ContainerRef containerRef="Nope"/>
          <CheckWindow timeToStopChecking="PT1S"/></AcceptedVerifier>"#,
        "Nope",
    );
    bad(
        &simple("Complete", "A", 1).replace(
            "</CompleteVerifier>",
            r#"<ArgumentRestrictionList><ArgumentAssignment
               argumentName="Nope" argumentValue="1"/>
               </ArgumentRestrictionList></CompleteVerifier>"#,
        ),
        "Nope",
    );
    bad(
        r#"<ExecutionVerifier><ParameterValueChange>
          <ParameterRef parameterRef="/Sat/On"/><Change value="1"/>
          </ParameterValueChange><CheckWindow timeToStopChecking="PT1S"/>
          </ExecutionVerifier>"#,
        "a number is needed",
    );
    let e = read(
        &doc("", r#"<DefaultSignificance spaceSystemAtRisk="Nope"/>"#),
        &[],
    )
    .err()
    .unwrap();
    assert!(e.contains("Nope"), "{e}");
}

#[test]
fn the_bridges_fixture_reads_as_they_expect() {
    // tests/mission/commanding.xtce, which the C, C++ and Python tests of
    // the bridges read.
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/mission/commanding.xtce"
    );
    let text = std::fs::read_to_string(path).unwrap();
    let (m, cmd) = read(&text, &[]).unwrap();
    assert_eq!(
        names(&m, cmd),
        [
            "Accepted:",
            "Execution:Going",
            "Execution:Half",
            "Complete:Done",
            "Failed:"
        ]
    );
    let v = m.verifiers(cmd);
    assert_eq!(
        v[2].condition,
        Condition::Algorithm {
            name: "Halfway".into(),
            inputs: vec![
                AlgorithmInput::Parameter {
                    name: "t".into(),
                    parameter: ParamRef {
                        instance: -1,
                        ..p("T")
                    }
                },
                AlgorithmInput::Constant {
                    name: "k".into(),
                    value: "2".into()
                },
            ]
        }
    );
    let Window::Algorithms { start_inputs, .. } = &v[3].window else {
        panic!("{:?}", v[3].window);
    };
    assert_eq!(
        start_inputs,
        &[AlgorithmInput::Parameter {
            name: "F".into(),
            parameter: ParamRef {
                calibrated: false,
                ..p("F")
            }
        }]
    );
    assert_eq!(v[4].returns, Some(p("F")));
    assert_eq!(v[2].percent, Some(Percent::Fixed(50.0)));
    // Its own default and its ContextSignificance; its base's default,
    // which its own overrides, isn't in force.
    assert_eq!(m.significance(cmd).len(), 2);
    assert_eq!(
        m.default_significance(cmd).unwrap().reason.as_deref(),
        Some("own")
    );
    // Its ContextSignificance gives no reasonForWarning; Ping's
    // DefaultSignificance gives one empty.
    assert_eq!(m.significance(cmd)[1].reason, None);
    let ping = m.meta_command(m.top(), "/Sat/Ping").unwrap();
    assert_eq!(
        m.default_significance(ping).unwrap().reason.as_deref(),
        Some("")
    );
    // Its base's constraint, then its own.
    let c = m.constraints(cmd);
    assert_eq!(c.len(), 2);
    assert_eq!(
        (
            c[1].by.as_str(),
            c[1].time_out.as_ref().map(|d| d.text.as_str()),
            c[1].suspendable,
            c[1].send_when_true
        ),
        ("/Sat/Sub/Cmd", Some("PT3S"), true, false)
    );
    assert_eq!(c[1].arguments, [("Op".to_string(), "7".to_string())]);
    let Condition::All(both) = &c[1].condition else {
        panic!("{:?}", c[1].condition);
    };
    assert_eq!(both.len(), 2);
    assert_eq!(
        (
            c[0].by.as_str(),
            c[0].time_out.as_ref().map(|d| d.text.as_str()),
            c[0].suspendable
        ),
        ("/Sat/Base", None, false)
    );
    let il = m.interlock(cmd).unwrap();
    assert_eq!(
        (il.scope.as_str(), il.wait_for.as_str(), il.percent),
        ("/Sat", "executing", Some(75.0))
    );
    assert!(il.suspendable);
    let s = m.parameters_to_set(cmd);
    assert_eq!(s.len(), 2);
    assert_eq!(
        (&s[0].parameter, &s[0].value, s[0].set_on.as_str()),
        (&p("Mode"), &SetValue::Value("On".into()), "accepted")
    );
    let f = ParamRef {
        instance: -1,
        calibrated: false,
        ..p("F")
    };
    assert_eq!(
        s[1].value,
        SetValue::Derivation(vec![
            Postfix::This,
            Postfix::Parameter(f),
            Postfix::Operator("+".into()),
            Postfix::Argument("Op".into()),
            Postfix::Operator("*".into()),
            Postfix::Value("2".into()),
            Postfix::Operator("-".into()),
        ])
    );
    assert_eq!(s[1].set_on, "executing");
    let got: Vec<_> = m
        .alarm_suspensions(cmd)
        .iter()
        .map(|a| {
            (
                a.parameter.clone(),
                a.time.text.as_str(),
                a.trigger_on.as_str(),
            )
        })
        .collect();
    assert_eq!(
        got,
        [(p("T"), "PT10S", "executing"), (p("F"), "PT1S", "release")]
    );
    // Sat/Sub imports Sat/Ping with a MetaCommandRef, and its block Seq
    // sends Cmd, Ping by that name, and Cmd again.
    let ping = m.meta_command(m.top(), "/Sat/Ping").unwrap();
    assert_eq!(m.meta_command(m.top(), "/Sat/Sub/Ping").unwrap(), ping);
    let seq = m.block(m.top(), "/Sat/Sub/Seq").unwrap();
    assert_eq!(m.block_path(seq), "/Sat/Sub/Seq");
    let steps = m.block_steps(seq);
    assert_eq!(steps.len(), 3);
    let op = |v: &str| vec![("Op".to_string(), v.to_string())];
    assert_eq!(steps[0].arguments, op("5"));
    assert!(steps[1].arguments.is_empty());
    assert_eq!(steps[2].arguments, op("6"));
    let sent: Vec<_> = (0..3).map(|i| m.block_step_command(seq, i)).collect();
    assert_eq!(sent, [cmd, ping, cmd]);
}

#[test]
fn yamcs_system_parameters_are_names_on_request() {
    // `/yamcs/cmd/arg/Op` is how Yamcs publishes a command's argument as
    // a parameter; XTCE defines no such parameter.
    let verifier = simple("Accepted", "A", 1).replace(
        r#"parameterRef="/Sat/T" value="1""#,
        r#"parameterRef="/yamcs/cmd/arg/Op" value="anything""#,
    );
    let text = doc("", &set(&verifier));
    let e = read(&text, &[]).err().unwrap();
    assert!(e.contains("/yamcs/cmd/arg/Op"), "{e}");
    let mut resolve = resolutions(&[]);
    resolve
        .match_implementations(["system-parameters:yamcs"])
        .unwrap();
    let opts = Options {
        resolve,
        ..Options::default()
    };
    let m =
        Mission::read_from_opts(numbered([text.as_bytes()]), &opts).unwrap();
    let cmd = m.meta_command(m.top(), "/Sat/Sub/Cmd").unwrap();
    assert_eq!(
        m.verifiers(cmd)[0].condition,
        Condition::Compare {
            left: ParamRef {
                parameter: "/yamcs/cmd/arg/Op".into(),
                ..p("T")
            },
            op: "==".into(),
            right: Operand::Value("anything".into()),
        }
    );
    // A name outside /yamcs/ is still unresolved.
    let other = simple("Accepted", "A", 1).replace("/Sat/T", "/Sat/Nope");
    let e = Mission::read_from_opts(
        numbered([doc("", &set(&other)).as_bytes()]),
        &opts,
    )
    .err()
    .unwrap()
    .to_string();
    assert!(e.contains("Nope"), "{e}");
}

#[test]
fn transmission_constraints_are_listed_the_bases_first() {
    let base = r#"<TransmissionConstraintList>
        <TransmissionConstraint timeOut="PT5S">
          <Comparison parameterRef="/Sat/T" value="1"/>
        </TransmissionConstraint></TransmissionConstraintList>"#;
    let cmd = r#"<TransmissionConstraintList>
        <TransmissionConstraint suspendable="true">
          <Comparison parameterRef="/Sat/On" value="true"/>
          <ArgumentRestrictionList>
            <ArgumentAssignment argumentName="Op" argumentValue="3"/>
          </ArgumentRestrictionList>
        </TransmissionConstraint></TransmissionConstraintList>"#;
    let (m, c) = read(&doc(base, cmd), &[]).unwrap();
    let got: Vec<_> = m
        .constraints(c)
        .iter()
        .map(|k| {
            (
                k.by.as_str(),
                k.time_out.as_ref().map(|d| d.text.as_str()),
                k.suspendable,
                k.arguments.clone(),
            )
        })
        .collect();
    assert_eq!(
        got,
        [
            ("/Sat/Base", Some("PT5S"), false, vec![]),
            ("/Sat/Sub/Cmd", None, true, vec![("Op".into(), "3".into())]),
        ]
    );
    // A value that doesn't fit, and a timeOut that isn't a duration.
    let bad = cmd.replace(r#"value="true""#, r#"value="maybe""#);
    assert!(read(&doc(base, &bad), &[]).is_err());
    let bad = base.replace("PT5S", "5 seconds");
    let e = read(&doc(&bad, ""), &[]).err().unwrap();
    assert!(e.contains("5 seconds"), "{e}");
}

#[test]
fn a_constraint_holds_its_command_while_it_is_true() {
    // Contradictory 64: the specification and the schema hold the
    // command while the condition is true, own constraint or inherited,
    // with no option; Yamcs holds it until the condition is true.
    let base = r#"<TransmissionConstraintList>
        <TransmissionConstraint>
          <Comparison parameterRef="/Sat/T" value="1"/>
        </TransmissionConstraint></TransmissionConstraintList>"#;
    let (m, c) = read(&doc(base, base), &[]).unwrap();
    let got: Vec<_> =
        m.constraints(c).iter().map(|k| k.send_when_true).collect();
    assert_eq!(got, [false, false]);
    let mut opts = Options {
        resolve: resolutions(&[]),
        ..Options::default()
    };
    opts.resolve
        .match_implementations(["constraint-sense:yamcs"])
        .unwrap();
    let m =
        Mission::read_from_opts(numbered([doc(base, base).as_bytes()]), &opts)
            .unwrap();
    let c = m.meta_command(m.top(), "/Sat/Sub/Cmd").unwrap();
    let got: Vec<_> =
        m.constraints(c).iter().map(|k| k.send_when_true).collect();
    assert_eq!(got, [true, true]);
    let e =
        Resolutions::parse(["constraint-sense:send-when-true"]).unwrap_err();
    assert!(
        e.to_string()
            .contains("constraint-sense is a departure from XTCE"),
        "{e}"
    );
}

#[test]
fn an_inherited_interlock_scope_is_read_on_request() {
    let base = r#"<Interlock verificationToWaitFor="executing"
        verificationProgressPercentage="50"/>"#;
    let e = read(&doc(base, ""), &[]).err().unwrap();
    assert!(e.contains("interlock-scope:reject rejects it"), "{e}");
    for (how, scope) in [("defining", "/Sat"), ("issuing", "/Sat/Sub")] {
        let opt = format!("interlock-scope:{how}");
        let (m, c) = read(&doc(base, ""), &[&opt]).unwrap();
        let il = m.interlock(c).unwrap();
        assert_eq!(
            (il.by.as_str(), il.scope.as_str(), il.wait_for.as_str()),
            ("/Sat/Base", scope, "executing")
        );
        assert_eq!(il.percent, Some(50.0));
    }
    // Its own replaces the base's, in its own SpaceSystem by default.
    let (m, c) = read(&doc(base, "<Interlock/>"), &[]).unwrap();
    let il = m.interlock(c).unwrap();
    assert_eq!(
        (il.by.as_str(), il.scope.as_str(), il.wait_for.as_str()),
        ("/Sat/Sub/Cmd", "/Sat/Sub", "complete")
    );
    assert!(m.warnings().is_empty(), "{:?}", m.warnings());
}

#[test]
fn a_percentage_for_another_stage_has_no_effect() {
    // Contradictory 67: the schema says it applies only to queued or
    // executing, so at complete it is left out, with a warning.
    let cmd = r#"<Interlock scopeToSpaceSystem="/Sat"
        verificationProgressPercentage="100"/>"#;
    let (m, c) = read(&doc("", cmd), &[]).unwrap();
    assert_eq!(m.interlock(c).unwrap().percent, None);
    let w = m.warnings().join("\n");
    assert!(w.contains("applies only to queued or executing"), "{w}");
    assert!(w.contains("it has no effect"), "{w}");
    // The option has gone.
    let e = Resolutions::parse(["progress-stage:as-given"]).unwrap_err();
    assert!(e.to_string().contains("no issue 'progress-stage'"), "{e}");
}

#[test]
fn a_percentage_while_queued_is_refused() {
    // Contradictory 93, interlock-progress-queued, whose only resolution
    // is reject (the user, 2026-12-22, suite Q98): a queued command has
    // no progress to measure, own or inherited, as the suite's
    // named-interlock-progress-queued has it.
    let il = r#"<Interlock scopeToSpaceSystem="/Sat"
        verificationToWaitFor="queued" verificationProgressPercentage="50"/>"#;
    for (base, cmd) in [("", il), (il, "")] {
        let e = read(&doc(base, cmd), &[]).err().unwrap();
        assert!(
            e.contains("--resolve-open interlock-progress-queued:reject"),
            "{e}"
        );
        assert!(e.contains("tcs-xtce has no reading of it"), "{e}");
        assert!(e.contains("(contradictory 93)"), "{e}");
        // tcs-xtce 0 took it as given, which no reading gives.
        let pin = "interlock-progress-queued:tcsxtce-0";
        assert!(read(&doc(base, cmd), &[pin]).is_err());
    }
    // Without the percentage, or at executing, it is read.
    let plain = r#"<Interlock scopeToSpaceSystem="/Sat"
        verificationToWaitFor="queued"/>"#;
    assert!(read(&doc("", plain), &[]).is_ok());
    let executing = il.replace("queued", "executing");
    let (m, c) = read(&doc("", &executing), &[]).unwrap();
    assert_eq!(m.interlock(c).unwrap().percent, Some(50.0));
}

#[test]
fn a_negative_time_out_or_suspense_time_is_refused() {
    // Incomplete 37, negative-duration, whose only resolution is reject
    // (the user, 2026-12-22, suite Q160), as the suite's
    // named-negative-timeout and named-negative-suspense have it.
    let constraint = |d: &str| {
        format!(
            r#"<TransmissionConstraintList>
            <TransmissionConstraint timeOut="{d}">
              <Comparison parameterRef="/Sat/T" value="1"/>
            </TransmissionConstraint></TransmissionConstraintList>"#
        )
    };
    let suspend = |d: &str| {
        format!(
            r#"<ParametersToSuspendAlarmsOnSet>
            <ParameterToSuspendAlarmsOn parameterRef="/Sat/T"
              suspenseTime="{d}"/>
            </ParametersToSuspendAlarmsOnSet>"#
        )
    };
    for (cmd, attr) in [
        (constraint("-PT5S"), "timeOut"),
        (suspend("-PT5S"), "suspenseTime"),
        (suspend("-P1D"), "suspenseTime"),
    ] {
        let e = read(&doc("", &cmd), &[]).err().unwrap();
        assert!(e.contains(&format!("its {attr} ")), "{e}");
        assert!(e.contains("--resolve-open negative-duration:reject"), "{e}");
        assert!(e.contains("tcs-xtce has no reading of it"), "{e}");
        assert!(e.contains("(incomplete 37)"), "{e}");
        // tcs-xtce 0 took it as given, which no reading gives.
        let pin = "negative-duration:tcsxtce-0";
        assert!(read(&doc("", &cmd), &[pin]).is_err());
    }
    // An inherited one too.
    assert!(read(&doc(&constraint("-PT5S"), ""), &[]).is_err());
    // Zero, a negative zero among them, and a positive one are read.
    for d in ["PT0S", "-PT0S", "-PT0.000S", "PT5S"] {
        let (m, c) = read(&doc("", &constraint(d)), &[]).unwrap();
        assert_eq!(m.constraints(c)[0].time_out.as_ref().unwrap().text, d);
        let (m, c) = read(&doc("", &suspend(d)), &[]).unwrap();
        assert_eq!(m.alarm_suspensions(c)[0].time.text, d);
    }
}

#[test]
fn a_stage_without_a_verifier_is_read_as_incomplete_12_says() {
    let reject = "stage-without-verifier:reject";
    let assumed = "stage-without-verifier:assumed";
    // A parameter to set at a stage no verifier checks, on a meta-command
    // with no verifiers at all: the Element Description takes such a
    // command to complete (4.4.5.3.7), so no setting refuses it. One on a
    // meta-command with verifiers is tested in
    // a_parameter_to_set_at_a_stage_without_a_verifier_is_incomplete_12s.
    let to_set = r#"<ParameterToSetList>
        <ParameterToSet parameterRef="/Sat/T" setOnVerification="queued">
          <NewValue>5</NewValue></ParameterToSet>
        <ParameterToSet parameterRef="/Sat/F"><NewValue>1.5</NewValue>
        </ParameterToSet></ParameterToSetList>"#;
    let (m, c) = read(&doc("", to_set), &[reject]).unwrap();
    let stages: Vec<_> = m
        .parameters_to_set(c)
        .iter()
        .map(|s| s.set_on.as_str())
        .collect();
    assert_eq!(stages, ["queued", "complete"]);
    // An Interlock waiting for a stage no verifier checks, by default
    // complete, in a meta-command with a verifier of another stage, is
    // refused, naming the stage, the missing verifier and the setting
    // that relaxes it.
    let other = set(&simple("Accepted", "", 1));
    for (il, stage, element) in [
        ("<Interlock/>", "complete", "CompleteVerifier"),
        (
            r#"<Interlock verificationToWaitFor="executing"/>"#,
            "executing",
            "ExecutionVerifier",
        ),
    ] {
        let e = read(&doc(&other, il), &[reject]).err().unwrap();
        for says in [
            "stage-without-verifier:reject rejects it",
            "or give --resolve-open stage-without-verifier:assumed",
            &format!("verificationToWaitFor=\"{stage}\""),
            element,
            "incomplete 12",
        ] {
            assert!(e.contains(says), "{il}: {says}: {e}");
        }
        let (m, c) = read(&doc(&other, il), &[assumed]).unwrap();
        assert_eq!(m.interlock(c).unwrap().wait_for, stage);
        assert!(m.warnings().is_empty(), "{:?}", m.warnings());
    }
    // A verifier of the stage, here the base's, lets it be read.
    let base = set(&simple("Queued", "", 1));
    let il = r#"<Interlock verificationToWaitFor="queued"/>"#;
    let (m, c) = read(&doc(&base, il), &[reject]).unwrap();
    assert_eq!(m.interlock(c).unwrap().wait_for, "queued");
    // A verifier of another stage doesn't.
    let e = read(&doc(&other, il), &[reject]).err().unwrap();
    assert!(e.contains("QueuedVerifier"), "{e}");
    // An alarm suspension starting at a stage no verifier checks, in a
    // meta-command with some verifiers, is refused; one at release, the
    // default, which no verifier checks, is not, and nor is one at
    // failed or an Interlock waiting for it.
    let suspend = |at: &str| {
        format!(
            r#"<ParametersToSuspendAlarmsOnSet>
            <ParameterToSuspendAlarmsOn parameterRef="/Sat/T"
              suspenseTime="PT1S" {at}/>
            </ParametersToSuspendAlarmsOnSet>"#
        )
    };
    let received = suspend(r#"verifierToTriggerOn="received""#);
    let e = read(&doc(&other, &received), &[reject]).err().unwrap();
    assert!(e.contains("ReceivedVerifier"), "{e}");
    assert!(e.contains("ParameterToSuspendAlarmsOn /Sat/T"), "{e}");
    let (m, c) = read(&doc(&other, &received), &[assumed]).unwrap();
    assert_eq!(m.alarm_suspensions(c)[0].trigger_on, "received");
    for at in ["", r#"verifierToTriggerOn="failed""#] {
        assert!(read(&doc(&other, &suspend(at)), &[reject]).is_ok(), "{at}");
    }
    // A meta-command with no verifiers at all starts its suspensions at
    // release, as 660.1-G-2 4.4.5.3.8 settles, so none is refused.
    let (m, c) = read(&doc("", &received), &[reject]).unwrap();
    assert_eq!(m.alarm_suspensions(c)[0].trigger_on, "received");
    let failed = r#"<Interlock verificationToWaitFor="failed"/>"#;
    assert!(read(&doc(&other, failed), &[reject]).is_ok());
}

#[test]
fn a_parameter_to_set_at_a_stage_without_a_verifier_is_incomplete_12s() {
    // Incomplete 12 for a parameter to set (the user, 2026-12-27,
    // Q-180-1): on a meta-command with some verifiers, a ParameterToSet
    // whose setOnVerification names a stage before complete that none of
    // them checks is refused under stage-without-verifier:reject, the
    // default, naming the parameter, the stage, the missing verifier and
    // the setting that relaxes it; assumed reads it, the stage reached
    // when the one before it is. One at complete is set once all the
    // command's verifiers have passed, as the schema says, under both
    // (the user, 2026-12-31, Q-dp-3; see
    // a_parameter_to_set_at_complete_waits_for_every_verifier).
    let reject = "stage-without-verifier:reject";
    let assumed = "stage-without-verifier:assumed";
    let to_set = |at: &str| {
        format!(
            r#"<ParameterToSetList>
            <ParameterToSet parameterRef="/Sat/T" {at}>
              <NewValue>5</NewValue></ParameterToSet>
            </ParameterToSetList>"#
        )
    };
    let accepted = set(&simple("Accepted", "", 1));
    for (at, stage, element) in [
        (r#"setOnVerification="queued""#, "queued", "QueuedVerifier"),
        (
            r#"setOnVerification="received""#,
            "received",
            "ReceivedVerifier",
        ),
    ] {
        let text = doc(&accepted, &to_set(at));
        let e = read(&text, &[reject]).err().unwrap();
        for says in [
            "stage-without-verifier:reject rejects it",
            "or give --resolve-open stage-without-verifier:assumed",
            "meta-command /Sat/Sub/Cmd",
            "its ParameterToSet /Sat/T (given by /Sat/Sub/Cmd)",
            &format!("setOnVerification=\"{stage}\""),
            &format!("Give the meta-command a {element}"),
            "doesn't say when",
            "incomplete 12",
            "stage-without-verifier:tcsxtce-0",
        ] {
            assert!(e.contains(says), "{at}: {says}: {e}");
        }
        let (m, c) = read(&text, &[assumed]).unwrap();
        let got: Vec<_> = m
            .parameters_to_set(c)
            .iter()
            .map(|s| s.set_on.as_str())
            .collect();
        assert_eq!(got, [stage], "{at}");
        assert!(m.warnings().is_empty(), "{:?}", m.warnings());
        let pin = "stage-without-verifier:tcsxtce-0";
        assert!(read(&text, &[pin]).is_ok(), "{at}");
    }
    // A verifier of the stage, the base's here, lets it be read; so does
    // release, which no verifier checks.
    let text = doc(&accepted, &to_set(r#"setOnVerification="accepted""#));
    assert!(read(&text, &[reject]).is_ok());
    let text = doc(&accepted, &to_set(r#"setOnVerification="release""#));
    assert!(read(&text, &[reject]).is_ok());
    // A meta-command whose only verifier is a FailedVerifier has no
    // verifier of a stage in the order for the parameter to wait for, so
    // its parameter to set at complete is left to the setting.
    let failed = set(&simple("Failed", "", 1));
    let e = read(&doc(&failed, &to_set("")), &[reject]).err().unwrap();
    assert!(e.contains("CompleteVerifier"), "{e}");
    assert!(read(&doc(&failed, &to_set("")), &[assumed]).is_ok());
    // A stage whose verifiers all have an ArgumentRestrictionList is
    // undefined 156's and 157's (see
    // a_parameter_to_set_at_a_restricted_stage_is_undefined_156s_and_157s).
}

#[test]
fn failed_windows_close_sets_a_failed_only_commands_parameter_at_complete() {
    // Incomplete 12, for a parameter to set at complete on a meta-command
    // whose only verifiers, its bases' included, are FailedVerifiers
    // (the user, 2027-01-01, Q-dp-15): under
    // stage-without-verifier:failed-windows-close it is read, to be set
    // once every FailedVerifier's check window has closed without its
    // condition holding, and reported as given. reject, the default,
    // refuses it, offering both other readings.
    let windows = "stage-without-verifier:failed-windows-close";
    let to_set = |at: &str| {
        format!(
            r#"<ParameterToSetList>
            <ParameterToSet parameterRef="/Sat/T" {at}>
              <NewValue>5</NewValue></ParameterToSet>
            </ParameterToSetList>"#
        )
    };
    let failed = set(&simple("Failed", "", 1));
    // The base's FailedVerifier, and one of the command's own.
    for (base, own) in [(&failed[..], ""), ("", &failed[..])] {
        let cmd = format!("{own}{}", to_set(""));
        let (m, c) = read(&doc(base, &cmd), &[windows]).unwrap();
        assert_eq!(m.parameters_to_set(c)[0].set_on, "complete");
        assert!(m.warnings().is_empty(), "{:?}", m.warnings());
    }
    let text = doc(&failed, &to_set(r#"setOnVerification="complete""#));
    assert!(read(&text, &[windows]).is_ok());
    let e = read(&text, &["stage-without-verifier:reject"])
        .err()
        .unwrap();
    for says in [
        "stage-without-verifier:reject rejects it",
        "one of its other resolutions, assumed, failed-windows-close",
        "its ParameterToSet /Sat/T",
        "CompleteVerifier",
        "incomplete 12",
    ] {
        assert!(e.contains(says), "{says}: {e}");
    }
}

#[test]
fn failed_windows_close_reads_every_wait_at_complete() {
    // Under stage-without-verifier:failed-windows-close, complete on a
    // meta-command whose only verifiers, its bases' included, are
    // FailedVerifiers is reached once every FailedVerifier's window has
    // closed without its condition holding, for an Interlock and an
    // alarm suspension as for a parameter to set (the user, 2027-01-01,
    // Q-dp-24): each is read and reported as given. reject, the default,
    // refuses each, offering both other readings.
    let windows = "stage-without-verifier:failed-windows-close";
    let failed = set(&simple("Failed", "", 1));
    let suspend = r#"<ParametersToSuspendAlarmsOnSet>
        <ParameterToSuspendAlarmsOn parameterRef="/Sat/T"
          suspenseTime="PT5S" verifierToTriggerOn="complete"/>
        </ParametersToSuspendAlarmsOnSet>"#;
    let interlock = r#"<Interlock verificationToWaitFor="complete"/>"#;
    // The base's FailedVerifier, and one of the command's own.
    for (base, own) in [(&failed[..], ""), ("", &failed[..])] {
        let text = doc(base, &format!("{interlock}{own}"));
        let (m, c) = read(&text, &[windows]).unwrap();
        assert_eq!(m.interlock(c).unwrap().wait_for, "complete");
        assert!(m.warnings().is_empty(), "{:?}", m.warnings());
        let text = doc(base, &format!("{own}{suspend}"));
        let (m, c) = read(&text, &[windows]).unwrap();
        let s = &m.alarm_suspensions(c)[0];
        assert_eq!(s.trigger_on, "complete");
        assert!(m.warnings().is_empty(), "{:?}", m.warnings());
    }
    for (what, cmd) in [("interlock", interlock), ("suspension", suspend)] {
        let e = read(&doc(&failed, cmd), &["stage-without-verifier:reject"])
            .err()
            .unwrap();
        for says in [
            "stage-without-verifier:reject rejects it",
            "one of its other resolutions, assumed, failed-windows-close",
            "=\"complete\"",
            "CompleteVerifier",
            "incomplete 12",
        ] {
            assert!(e.contains(says), "{what}: {says}: {e}");
        }
    }
}

#[test]
fn failed_windows_close_refuses_what_it_does_not_read() {
    // Under stage-without-verifier:failed-windows-close everything but a
    // wait at complete on a meta-command whose only verifiers are
    // FailedVerifiers is refused as under reject (Q-dp-15, Q-dp-24), the
    // message naming failed-windows-close as what refuses it and
    // offering assumed: a parameter to set, an Interlock and an alarm
    // suspension at another stage, and an Interlock on a command with no
    // verifiers at all.
    let windows = "stage-without-verifier:failed-windows-close";
    let failed = set(&simple("Failed", "", 1));
    let executing = r#"<ParameterToSetList>
        <ParameterToSet parameterRef="/Sat/T"
          setOnVerification="executing"><NewValue>5</NewValue>
        </ParameterToSet></ParameterToSetList>"#;
    let suspend = r#"<ParametersToSuspendAlarmsOnSet>
        <ParameterToSuspendAlarmsOn parameterRef="/Sat/T"
          suspenseTime="PT5S" verifierToTriggerOn="executing"/>
        </ParametersToSuspendAlarmsOnSet>"#;
    let interlock = r#"<Interlock verificationToWaitFor="executing"/>"#;
    for (what, base, cmd) in [
        ("executing", &failed[..], executing),
        ("interlock", &failed[..], interlock),
        ("interlock, no verifiers", "", "<Interlock/>"),
        ("suspension", &failed[..], suspend),
    ] {
        let e = read(&doc(base, cmd), &[windows]).err().unwrap();
        for says in [
            "stage-without-verifier:failed-windows-close rejects it",
            "or give --resolve-open stage-without-verifier:assumed",
            "incomplete 12",
        ] {
            assert!(e.contains(says), "{what}: {says}: {e}");
        }
        // It isn't offered for what it doesn't read.
        assert!(!e.contains(":failed-windows-close,"), "{what}: {e}");
        assert!(!e.contains("assumed or"), "{what}: {e}");
        assert!(
            read(&doc(base, cmd), &["stage-without-verifier:assumed"]).is_ok(),
            "{what}"
        );
    }
}

#[test]
fn failed_windows_close_with_a_restricted_failed_verifier_is_undefined_156s() {
    // Which windows are waited for depends on whether a FailedVerifier
    // with an ArgumentRestrictionList is present (undefined 156): refused
    // under verifier-restricted:reject, naming the verifier, and read
    // under present-always, which counts it.
    let windows = "stage-without-verifier:failed-windows-close";
    let failed = set(&restricted("Failed", 2));
    let cmd = r#"<ParameterToSetList>
        <ParameterToSet parameterRef="/Sat/T"><NewValue>5</NewValue>
        </ParameterToSet></ParameterToSetList>"#;
    let text = doc(&failed, cmd);
    let e = read(&text, &[windows, "verifier-restricted:reject"])
        .err()
        .unwrap();
    for says in [
        "verifier-restricted:reject rejects it",
        "failed-windows-close",
        "its FailedVerifier (given by /Sat/Base)",
        "undefined 156",
    ] {
        assert!(e.contains(says), "{says}: {e}");
    }
    let present = "verifier-restricted:present-always";
    assert!(read(&text, &[windows, present]).is_ok());
    // An Interlock waiting for complete reaches it too.
    let text = doc(&failed, r#"<Interlock/>"#);
    let e = read(&text, &[windows, "verifier-restricted:reject"])
        .err()
        .unwrap();
    for says in [
        "verifier-restricted:reject rejects it",
        "its Interlock (given by /Sat/Sub/Cmd) waits for the stage",
        "undefined 156",
    ] {
        assert!(e.contains(says), "{says}: {e}");
    }
    assert!(read(&text, &[windows, present]).is_ok());
}

#[test]
fn a_parameter_to_set_at_complete_waits_for_every_verifier() {
    // Incomplete 12, settled for a parameter to set at complete (the
    // user, 2026-12-31, Q-dp-3): on a meta-command with verifiers but no
    // CompleteVerifier, it is set once all the command's verifications
    // have passed (XTCE 1.3 schema, ParameterToSetType, lines 2255 and
    // 2274; 660.1-G-2 4.4.5.3.7, p. 4-178), under either resolution and
    // with the point left at its default.
    let to_set = |at: &str| {
        format!(
            r#"<ParameterToSetList>
            <ParameterToSet parameterRef="/Sat/T" {at}>
              <NewValue>5</NewValue></ParameterToSet>
            </ParameterToSetList>"#
        )
    };
    let accepted = set(&simple("Accepted", "", 1));
    let both = set(&format!(
        "{}{}",
        simple("Accepted", "", 1),
        simple("Failed", "", 2)
    ));
    for verifiers in [&accepted, &both] {
        for at in ["", r#"setOnVerification="complete""#] {
            let text = doc(verifiers, &to_set(at));
            for flags in [
                &["stage-without-verifier:reject"][..],
                &["stage-without-verifier:assumed"][..],
            ] {
                let (m, c) = read(&text, flags).unwrap();
                let got: Vec<_> = m
                    .parameters_to_set(c)
                    .iter()
                    .map(|s| s.set_on.as_str())
                    .collect();
                assert_eq!(got, ["complete"], "{at} {flags:?}");
                assert!(m.warnings().is_empty(), "{:?}", m.warnings());
            }
        }
    }
    // With the point at its default, reject: the readings file's setting
    // left out.
    let resolve = Resolutions::parse(COMMANDING.lines().filter(|l| {
        !l.starts_with('#')
            && !l.trim().is_empty()
            && !l.starts_with("stage-without-verifier:")
    }))
    .unwrap();
    let opts = Options {
        resolve,
        ..Options::default()
    };
    let text = doc(&accepted, &to_set(""));
    let got = Mission::read_from_opts(numbered([text.as_bytes()]), &opts);
    assert!(got.is_ok());
    // An Interlock waiting for complete on the same command is still the
    // point's, and refused by default.
    let e = read(
        &doc(&accepted, "<Interlock/>"),
        &["stage-without-verifier:reject"],
    )
    .err()
    .unwrap();
    assert!(
        e.contains("stage-without-verifier:reject rejects it"),
        "{e}"
    );
}

/// Makes a ParameterToSetList that sets `T` to 5.
///
/// # Arguments
///
/// * `at` - The ParameterToSet's setOnVerification attribute, or empty for
///          none, which leaves it `complete`.
///
/// # Returns
///
/// The XML.
fn set_t(at: &str) -> String {
    format!(
        r#"<ParameterToSetList>
        <ParameterToSet parameterRef="/Sat/T" {at}>
          <NewValue>5</NewValue></ParameterToSet>
        </ParameterToSetList>"#
    )
}

#[test]
fn a_parameter_to_set_at_a_restricted_stage_is_undefined_156s_and_157s() {
    // Undefined 156 and 157 for a parameter to set (the user, 2026-12-30
    // and 31, Q-asv-1 and Q-asv-2): a ParameterToSet made at a stage
    // whose every verifier has an ArgumentRestrictionList is refused
    // under verifier-restricted:reject, the default, and under
    // present-always reaches restricted-stage-empty, whose reject, the
    // only reading built, refuses it too. Each message names the
    // parameter, the stage, the verifier, the setting and the issue.
    let reject = "verifier-restricted:reject";
    let present = "verifier-restricted:present-always";
    let complete = set(&restricted("Complete", 1));
    let text = doc(&complete, &set_t(""));
    let e = read(&text, &[reject]).err().unwrap();
    for says in [
        "verifier-restricted:reject rejects it",
        "other resolution, present-always",
        "meta-command /Sat/Sub/Cmd",
        "its ParameterToSet /Sat/T (given by /Sat/Sub/Cmd) is made at the \
         stage setOnVerification=\"complete\"",
        "its CompleteVerifier (given by /Sat/Base)",
        "ArgumentRestrictionList",
        "undefined 156",
    ] {
        assert!(e.contains(says), "{says}: {e}");
    }
    let e = read(&text, &[present]).err().unwrap();
    for says in [
        "restricted-stage-empty:reject rejects it",
        "its ParameterToSet /Sat/T (given by /Sat/Sub/Cmd) is made at the \
         stage setOnVerification=\"complete\"",
        "its CompleteVerifier (given by /Sat/Base)",
        "whether or when the parameter is set",
        "undefined 157",
        "never-reached and released-at-timeout aren't built yet",
    ] {
        assert!(e.contains(says), "{says}: {e}");
    }
    // tcs-xtce 0.8.1 read such a document, but both points came after
    // tcs-xtce 0, so each one's pin refuses it as its reject does.
    let e = read(&text, &["verifier-restricted:tcsxtce-0"])
        .err()
        .unwrap();
    assert!(e.contains("verifier-restricted:reject rejects it"), "{e}");
    let pinned = [present, "restricted-stage-empty:tcsxtce-0"];
    let e = read(&text, &pinned).err().unwrap();
    assert!(
        e.contains("restricted-stage-empty:reject rejects it"),
        "{e}"
    );
    // So does all:tcsxtce-0, given with the reading of undefined 144 the
    // document needs, which the pin leaves at reject.
    let all = ["all:tcsxtce-0", "check-window-start:window-origin"];
    let e = read(&text, &all).err().unwrap();
    assert!(e.contains("verifier-restricted:reject rejects it"), "{e}");
    // So at a stage named by setOnVerification.
    let queued = set(&restricted("Queued", 1));
    let text = doc(&queued, &set_t(r#"setOnVerification="queued""#));
    let e = read(&text, &[reject]).err().unwrap();
    assert!(e.contains("setOnVerification=\"queued\""), "{e}");
    assert!(e.contains("its QueuedVerifier"), "{e}");
    // A stage with an unrestricted verifier as well is read, under either
    // reading.
    let both = set(&format!(
        "{}{}",
        restricted("Complete", 2),
        simple("Complete", "", 1)
    ));
    for r in [reject, present] {
        let (m, c) = read(&doc(&both, &set_t("")), &[r]).unwrap();
        assert_eq!(m.parameters_to_set(c)[0].set_on, "complete", "{r}");
    }
}

#[test]
fn a_parameter_to_set_reached_from_a_restricted_stage_is_refused() {
    // Under stage-without-verifier:assumed a parameter to set at a stage
    // with no verifier is made when the stage before it is reached, so
    // the restricted verifiers of the first earlier stage with any decide
    // it, as for an Interlock (undefined 156 and 157); under
    // stage-without-verifier:reject the missing verifier is refused
    // first, naming that setting.
    let reject = "verifier-restricted:reject";
    let present = "verifier-restricted:present-always";
    let assumed = "stage-without-verifier:assumed";
    let queued = set(&restricted("Queued", 1));
    let text = doc(&queued, &set_t(r#"setOnVerification="executing""#));
    let e = read(&text, &[assumed, reject]).err().unwrap();
    assert!(e.contains("verifier-restricted:reject rejects it"), "{e}");
    assert!(e.contains("setOnVerification=\"executing\""), "{e}");
    assert!(e.contains("its QueuedVerifier"), "{e}");
    let e = read(&text, &[assumed, present]).err().unwrap();
    assert!(
        e.contains("restricted-stage-empty:reject rejects it"),
        "{e}"
    );
    let e = read(&text, &["stage-without-verifier:reject"])
        .err()
        .unwrap();
    assert!(
        e.contains("stage-without-verifier:reject rejects it"),
        "{e}"
    );
    // A stage with no verifier, and none before it, is reached at
    // release, which no restriction decides; so is release itself.
    let complete = set(&restricted("Complete", 1));
    for at in ["received", "release"] {
        let attr = format!(r#"setOnVerification="{at}""#);
        let text = doc(&complete, &set_t(&attr));
        let (m, c) = read(&text, &[assumed, reject]).unwrap();
        assert_eq!(m.parameters_to_set(c)[0].set_on, at);
    }
}

#[test]
fn an_interlock_of_a_command_without_verifiers_is_refused_by_default() {
    // Incomplete 12, for an Interlock of a meta-command with no verifiers
    // at all, its bases' included (the user, 2026-12-25, Q478): the
    // Element Description takes such a command to have been released
    // (660.1-G-2 4.4.5.3.8) but says nothing of its Interlock, so one
    // waiting for a stage after release is refused under
    // stage-without-verifier:reject. The message says what was found,
    // where, and what would let the document be read.
    let reject = "stage-without-verifier:reject";
    let assumed = "stage-without-verifier:assumed";
    for (il, stage, element) in [
        ("<Interlock/>", "complete", "CompleteVerifier"),
        (
            r#"<Interlock verificationToWaitFor="received"/>"#,
            "received",
            "ReceivedVerifier",
        ),
    ] {
        let e = read(&doc("", il), &[reject]).err().unwrap();
        for says in [
            "stage-without-verifier:reject rejects it",
            "or give --resolve-open stage-without-verifier:assumed",
            "meta-command /Sat/Sub/Cmd",
            "its Interlock (given by /Sat/Sub/Cmd)",
            &format!("verificationToWaitFor=\"{stage}\""),
            "VerifierSet with any verifier",
            &format!("Give the meta-command a {element}"),
            "wait for release",
            "incomplete 12",
        ] {
            assert!(e.contains(says), "no verifiers: {il}: {says}: {e}");
        }
        // Under assumed it is released when the command is, and is
        // reported as given.
        let (m, c) = read(&doc("", il), &[assumed]).unwrap();
        assert_eq!(m.interlock(c).unwrap().wait_for, stage);
        assert!(m.warnings().is_empty(), "{:?}", m.warnings());
    }
    // reject is the default: with the readings file's setting of the
    // point left out, the document is refused.
    let resolve = Resolutions::parse(COMMANDING.lines().filter(|l| {
        !l.starts_with('#')
            && !l.trim().is_empty()
            && !l.starts_with("stage-without-verifier:")
    }))
    .unwrap();
    let opts = Options {
        resolve,
        ..Options::default()
    };
    let text = doc("", "<Interlock/>");
    let e = Mission::read_from_opts(numbered([text.as_bytes()]), &opts)
        .err()
        .unwrap()
        .render(Spelling::CommandLine);
    assert!(
        e.contains("stage-without-verifier:reject rejects it"),
        "{e}"
    );
    // An Interlock of such a meta-command waiting for release, or for
    // failed, waits for no verifier's stage, and is read.
    for at in ["release", "failed"] {
        let il = format!(r#"<Interlock verificationToWaitFor="{at}"/>"#);
        let (m, c) = read(&doc("", &il), &[reject]).unwrap();
        assert_eq!(m.interlock(c).unwrap().wait_for, at);
    }
}

#[test]
fn an_inherited_interlock_of_a_command_without_verifiers_is_refused() {
    // As above, for an Interlock a meta-command with no verifiers takes
    // from its base, the message naming the base that gives it.
    let reject = "stage-without-verifier:reject";
    let assumed = "stage-without-verifier:assumed";
    let scope = "interlock-scope:defining";
    let e = read(&doc("<Interlock/>", ""), &[reject, scope])
        .err()
        .unwrap();
    assert!(e.contains("its Interlock (given by /Sat/Base)"), "{e}");
    assert!(read(&doc("<Interlock/>", ""), &[assumed, scope]).is_ok());
}

/// Gives when each of `Cmd`'s parameters to set is made, for one at
/// `failed`.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `cmd` - `Cmd`'s handle.
///
/// # Returns
///
/// Each one's `failed_when`, in order.
fn failed_whens(m: &Mission, cmd: NodeId) -> Vec<Option<FailedWhen>> {
    m.parameters_to_set(cmd)
        .iter()
        .map(|s| s.failed_when)
        .collect()
}

#[test]
fn set_on_failed_says_when_a_failed_parameter_to_set_is_made() {
    // Undefined 153: reject, the default, refuses any parameter to set at
    // failed, own or inherited, with or without a FailedVerifier; under
    // failed-verifier one on a command with a FailedVerifier, its own or
    // a base's, is made when that verifier passes. A parameter to set at
    // another stage has no failed_when.
    let at_failed = r#"<ParameterToSetList>
        <ParameterToSet parameterRef="/Sat/T" setOnVerification="failed">
          <NewValue>4</NewValue></ParameterToSet>
        <ParameterToSet parameterRef="/Sat/F"><NewValue>1.5</NewValue>
        </ParameterToSet></ParameterToSetList>"#;
    let failed = set(&simple("Failed", "", 9));
    let both = format!("{failed}{at_failed}");
    // (Base's, Cmd's): the FailedVerifier Cmd's own, then the base's, then
    // the base's with the parameter to set inherited too, then none.
    let cases = [
        ("", both.as_str()),
        (failed.as_str(), at_failed),
        (both.as_str(), ""),
        ("", at_failed),
    ];
    for (base, cmd) in cases {
        let e = read(&doc(base, cmd), &[]).err().unwrap();
        for says in [
            "set-on-failed:reject rejects it",
            "other resolution, failed-verifier",
            "ParameterToSet /Sat/T",
            "setOnVerification=\"failed\"",
            "undefined 154",
        ] {
            assert!(e.contains(says), "{base}{cmd}: {says}: {e}");
        }
    }
    let reading = "set-on-failed:failed-verifier";
    for (base, cmd) in &cases[..3] {
        let (m, c) = read(&doc(base, cmd), &[reading]).unwrap();
        assert_eq!(
            failed_whens(&m, c),
            [Some(FailedWhen::FailedVerifier), None],
            "{base}{cmd}"
        );
    }
    // Without a parameter to set at failed, no reading is needed, and
    // none has a failed_when.
    let complete = at_failed.replace(r#" setOnVerification="failed""#, "");
    let (m, c) = read(&doc("", &complete), &[]).unwrap();
    assert_eq!(failed_whens(&m, c), [None, None]);
}

#[test]
fn set_on_failed_unverified_reads_a_command_without_a_failed_verifier() {
    // Undefined 154: a parameter to set at failed on a command with no
    // FailedVerifier, its bases' included, under
    // set-on-failed:failed-verifier: refused under reject, the default;
    // never made under never; made at release under assumed. A command
    // with a FailedVerifier, or a parameter to set at another stage,
    // doesn't reach it.
    let at_failed = r#"<ParameterToSetList>
        <ParameterToSet parameterRef="/Sat/T" setOnVerification="failed">
          <NewValue>4</NewValue></ParameterToSet>
        <ParameterToSet parameterRef="/Sat/F"><NewValue>1.5</NewValue>
        </ParameterToSet></ParameterToSetList>"#;
    let on = "set-on-failed:failed-verifier";
    let other = set(&simple("Complete", "", 1));
    for base in ["", other.as_str()] {
        let e = read(&doc(base, at_failed), &[on]).err().unwrap();
        for says in [
            "set-on-failed-unverified:reject rejects it",
            "other resolutions, never, assumed",
            "ParameterToSet /Sat/T",
            "FailedVerifier",
            "undefined 155",
        ] {
            assert!(e.contains(says), "{base}: {says}: {e}");
        }
        for (reading, when) in [
            ("set-on-failed-unverified:never", FailedWhen::Never),
            ("set-on-failed-unverified:assumed", FailedWhen::AtRelease),
        ] {
            let (m, c) = read(&doc(base, at_failed), &[on, reading]).unwrap();
            assert_eq!(
                failed_whens(&m, c),
                [Some(when), None],
                "{base}: {reading}"
            );
        }
    }
    // set-on-failed:reject refuses first, naming set-on-failed.
    let e = read(&doc("", at_failed), &["set-on-failed-unverified:assumed"])
        .err()
        .unwrap();
    assert!(e.contains("set-on-failed:reject rejects it"), "{e}");
    // A FailedVerifier, here the base's, keeps the point from being
    // reached.
    let failed = set(&simple("Failed", "", 9));
    let (m, c) = read(&doc(&failed, at_failed), &[on]).unwrap();
    assert_eq!(
        failed_whens(&m, c),
        [Some(FailedWhen::FailedVerifier), None]
    );
}

/// Makes a verifier of a stage, as [`simple`] does, that applies only
/// when `Op` is 3: it has an ArgumentRestrictionList.
///
/// # Arguments
///
/// * `stage` - The element's name without `Verifier`.
/// * `value` - The value of `T` that passes it.
///
/// # Returns
///
/// The XML.
fn restricted(stage: &str, value: u8) -> String {
    simple(stage, "", value).replace(
        &format!("</{stage}Verifier>"),
        &format!(
            r#"<ArgumentRestrictionList>
              <ArgumentAssignment argumentName="Op" argumentValue="3"/>
              </ArgumentRestrictionList></{stage}Verifier>"#
        ),
    )
}

#[test]
fn a_restricted_verifier_of_a_waited_stage_is_read_as_undefined_156_says() {
    // Undefined 156 for stage-without-verifier: an Interlock or alarm
    // suspension waiting for a stage whose only verifier has an
    // ArgumentRestrictionList is refused under verifier-restricted:reject,
    // the default, naming the verifier, the setting and the issue; under
    // present-always the verifier counts, and the wait reaches undefined
    // 157, refused by restricted-stage-empty:reject (see
    // a_wait_for_a_restricted_only_stage_is_read_as_undefined_157_says).
    let reject = "verifier-restricted:reject";
    let present = "verifier-restricted:present-always";
    let complete = set(&restricted("Complete", 1));
    for missing in [
        "stage-without-verifier:reject",
        "stage-without-verifier:assumed",
    ] {
        let e = read(&doc(&complete, "<Interlock/>"), &[missing, reject])
            .err()
            .unwrap();
        for says in [
            "verifier-restricted:reject rejects it",
            "other resolution, present-always",
            "verificationToWaitFor=\"complete\"",
            "its CompleteVerifier (given by /Sat/Base)",
            "ArgumentRestrictionList",
            "undefined 156",
        ] {
            assert!(e.contains(says), "{missing}: {says}: {e}");
        }
        let e = read(&doc(&complete, "<Interlock/>"), &[missing, present])
            .err()
            .unwrap();
        assert!(e.contains("restricted-stage-empty:reject"), "{e}");
    }
    // So for an alarm suspension.
    let suspend = r#"<ParametersToSuspendAlarmsOnSet>
        <ParameterToSuspendAlarmsOn parameterRef="/Sat/T"
          suspenseTime="PT1S" verifierToTriggerOn="complete"/>
        </ParametersToSuspendAlarmsOnSet>"#;
    let e = read(&doc(&complete, suspend), &[reject]).err().unwrap();
    assert!(e.contains("ParameterToSuspendAlarmsOn /Sat/T"), "{e}");
    assert!(e.contains("verifier-restricted:reject rejects it"), "{e}");
    let e = read(&doc(&complete, suspend), &[present]).err().unwrap();
    assert!(e.contains("restricted-stage-empty:reject"), "{e}");
    // An unrestricted verifier of the stage beside the restricted one, or
    // a restricted verifier only of another stage, decides nothing.
    let mixed = set(&format!(
        "{}{}",
        restricted("Accepted", 2),
        simple("Complete", "", 1)
    ));
    assert!(read(&doc(&mixed, "<Interlock/>"), &[reject]).is_ok());
    // Under stage-without-verifier:assumed a stage with no verifier is
    // reached when the one before it is, so a restricted verifier of an
    // earlier stage decides it too; under stage-without-verifier:reject
    // the missing verifier is refused first, naming that setting.
    let queued = set(&restricted("Queued", 1));
    let il = r#"<Interlock verificationToWaitFor="executing"/>"#;
    let assumed = "stage-without-verifier:assumed";
    let e = read(&doc(&queued, il), &[assumed, reject]).err().unwrap();
    assert!(e.contains("its QueuedVerifier"), "{e}");
    assert!(e.contains("verifier-restricted:reject rejects it"), "{e}");
    let e = read(&doc(&queued, il), &[assumed, present]).err().unwrap();
    assert!(e.contains("restricted-stage-empty:reject"), "{e}");
    let e = read(&doc(&queued, il), &["stage-without-verifier:reject"])
        .err()
        .unwrap();
    assert!(
        e.contains("stage-without-verifier:reject rejects it"),
        "{e}"
    );
    // A stage with no verifier, and none before it, is reached at
    // release, which no restriction decides.
    let later = set(&restricted("Complete", 1));
    let il = r#"<Interlock verificationToWaitFor="received"/>"#;
    assert!(read(&doc(&later, il), &[assumed, reject]).is_ok());
}

#[test]
fn a_wait_for_a_restricted_only_stage_is_read_as_undefined_157_says() {
    // Undefined 157: under verifier-restricted:present-always, an
    // Interlock or alarm suspension waiting for a stage whose every
    // verifier has an ArgumentRestrictionList is refused under
    // restricted-stage-empty:reject, the default and the only reading
    // built, naming the wait, the verifier, the setting and the issue.
    let present = "verifier-restricted:present-always";
    let complete = set(&restricted("Complete", 1));
    let e = read(&doc(&complete, "<Interlock/>"), &[present])
        .err()
        .unwrap();
    for says in [
        "restricted-stage-empty:reject rejects it",
        "its Interlock",
        "verificationToWaitFor=\"complete\"",
        "its CompleteVerifier (given by /Sat/Base)",
        "undefined 157",
        "never-reached and released-at-timeout aren't built yet",
    ] {
        assert!(e.contains(says), "{says}: {e}");
    }
    let suspend = r#"<ParametersToSuspendAlarmsOnSet>
        <ParameterToSuspendAlarmsOn parameterRef="/Sat/T"
          suspenseTime="PT1S" verifierToTriggerOn="complete"/>
        </ParametersToSuspendAlarmsOnSet>"#;
    let e = read(&doc(&complete, suspend), &[present]).err().unwrap();
    assert!(e.contains("ParameterToSuspendAlarmsOn /Sat/T"), "{e}");
    assert!(
        e.contains("restricted-stage-empty:reject rejects it"),
        "{e}"
    );
    // A stage with an unrestricted verifier as well is still read.
    let both = set(&format!(
        "{}{}",
        restricted("Complete", 2),
        simple("Complete", "", 1)
    ));
    let (m, c) = read(&doc(&both, "<Interlock/>"), &[present]).unwrap();
    assert_eq!(m.interlock(c).unwrap().wait_for, "complete");
    // Its other readings aren't built yet.
    for r in ["never-reached", "released-at-timeout"] {
        let e =
            Resolutions::parse(
                [format!("restricted-stage-empty:{r}").as_str()],
            )
            .err()
            .unwrap()
            .to_string();
        assert!(e.contains("is not implemented yet"), "{e}");
    }
}

#[test]
fn a_restricted_failed_verifier_is_read_as_undefined_156_says() {
    // Undefined 156 for set-on-failed: a parameter to set at failed on a
    // command whose only FailedVerifier has an ArgumentRestrictionList,
    // under set-on-failed:failed-verifier, is refused under
    // verifier-restricted:reject, the default, and made when that
    // verifier passes under present-always.
    let at_failed = r#"<ParameterToSetList>
        <ParameterToSet parameterRef="/Sat/T" setOnVerification="failed">
          <NewValue>4</NewValue></ParameterToSet></ParameterToSetList>"#;
    let on = "set-on-failed:failed-verifier";
    let reject = "verifier-restricted:reject";
    let failed = set(&restricted("Failed", 9));
    for unverified in ["never", "assumed"] {
        let unverified = format!("set-on-failed-unverified:{unverified}");
        let given = [on, unverified.as_str(), reject];
        let e = read(&doc(&failed, at_failed), &given).err().unwrap();
        for says in [
            "verifier-restricted:reject rejects it",
            "other resolution, present-always",
            "ParameterToSet /Sat/T",
            "its FailedVerifier (given by /Sat/Base)",
            "undefined 156",
        ] {
            assert!(e.contains(says), "{unverified}: {says}: {e}");
        }
        let given = [
            on,
            unverified.as_str(),
            "verifier-restricted:present-always",
        ];
        let (m, c) = read(&doc(&failed, at_failed), &given).unwrap();
        assert_eq!(failed_whens(&m, c), [Some(FailedWhen::FailedVerifier)]);
    }
    // set-on-failed:reject refuses first, naming set-on-failed.
    let e = read(&doc(&failed, at_failed), &[reject]).err().unwrap();
    assert!(e.contains("set-on-failed:reject rejects it"), "{e}");
    // An unrestricted FailedVerifier decides nothing, and nor does a
    // restricted one where no parameter to set is at failed.
    let plain = set(&simple("Failed", "", 9));
    let (m, c) = read(&doc(&plain, at_failed), &[on, reject]).unwrap();
    assert_eq!(failed_whens(&m, c), [Some(FailedWhen::FailedVerifier)]);
    let complete = at_failed.replace(r#" setOnVerification="failed""#, "");
    assert!(read(&doc(&failed, &complete), &[reject]).is_ok());
}

#[test]
fn parameters_to_set_are_appended_to_the_bases() {
    let base = r#"<ParameterToSetList>
        <ParameterToSet parameterRef="/Sat/T"><NewValue>5</NewValue>
        </ParameterToSet></ParameterToSetList>"#;
    let cmd = r#"<ParameterToSetList>
        <ParameterToSet parameterRef="/Sat/T" setOnVerification="release">
          <Derivation>
            <ThisParameterOperand/>
            <ArgumentInstanceRefOperand argumentRef="Op"/>
            <Operator>+</Operator>
          </Derivation></ParameterToSet>
        <ParameterToSet parameterRef="/Sat/F"><NewValue>1.5</NewValue>
        </ParameterToSet></ParameterToSetList>"#;
    // Cmd's T overrides Base's (Table 4-20), with no option.
    let (m, c) = read(&doc(base, cmd), &[]).unwrap();
    let order: Vec<_> = m
        .parameters_to_set(c)
        .iter()
        .map(|s| format!("{}:{}", s.by, s.parameter.parameter))
        .collect();
    assert_eq!(order, ["/Sat/Sub/Cmd:/Sat/T", "/Sat/Sub/Cmd:/Sat/F"]);
    let e =
        Resolutions::parse(["parameter-to-set-inheritance:base-first-moved"])
            .unwrap_err();
    assert!(
        e.to_string()
            .contains("no issue 'parameter-to-set-inheritance'"),
        "{e}"
    );
    // One alone.
    let (m, c) = read(&doc("", cmd), &[]).unwrap();
    let set = &m.parameters_to_set(c)[0];
    assert_eq!(set.set_on, "release");
    assert_eq!(
        set.value,
        SetValue::Derivation(vec![
            Postfix::This,
            Postfix::Argument("Op".into()),
            Postfix::Operator("+".into()),
        ])
    );
    assert_eq!(m.parameters_to_set(c)[1].set_on, "complete");
}

#[test]
fn parameters_to_set_are_checked() {
    let one = |inner: &str| {
        format!(
            r#"<ParameterToSetList><ParameterToSet parameterRef="/Sat/T">
            {inner}</ParameterToSet></ParameterToSetList>"#
        )
    };
    for (inner, says) in [
        ("<NewValue>x</NewValue>", "NewValue"),
        (
            r#"<Derivation><ArgumentInstanceRefOperand argumentRef="No"/>
            </Derivation>"#,
            "'No'",
        ),
        (
            "<Derivation><ValueOperand>1</ValueOperand>\
             <ValueOperand>2</ValueOperand></Derivation>",
            "leaves 2 values on its stack",
        ),
    ] {
        let e = read(&doc("", &one(inner)), &[]).err().unwrap();
        assert!(e.contains(says), "{inner}: {e}");
    }
}

#[test]
fn alarm_suspensions_replace_the_bases_for_a_parameter() {
    let base = r#"<ParametersToSuspendAlarmsOnSet>
        <ParameterToSuspendAlarmsOn parameterRef="/Sat/T" suspenseTime="PT30S"/>
        </ParametersToSuspendAlarmsOnSet>"#;
    let cmd = r#"<ParametersToSuspendAlarmsOnSet>
        <ParameterToSuspendAlarmsOn parameterRef="/Sat/T" suspenseTime="PT10S"
          verifierToTriggerOn="complete"/>
        <ParameterToSuspendAlarmsOn parameterRef="/Sat/F" suspenseTime="PT1S"/>
        </ParametersToSuspendAlarmsOnSet>"#;
    let (m, c) = read(&doc(base, cmd), &[]).unwrap();
    let got: Vec<_> = m
        .alarm_suspensions(c)
        .iter()
        .map(|a| {
            (
                a.parameter.clone(),
                a.time.text.as_str(),
                a.trigger_on.as_str(),
            )
        })
        .collect();
    assert_eq!(
        got,
        [(p("T"), "PT10S", "complete"), (p("F"), "PT1S", "release")]
    );
    let bad = cmd.replace("PT1S", "soon");
    assert!(read(&doc(base, &bad), &[]).is_err());
}

/// Makes an ExternalAlgorithmSet of one external algorithm.
///
/// # Arguments
///
/// * `name` - Its implementationName.
///
/// # Returns
///
/// The XML.
fn external(name: &str) -> String {
    format!(
        r#"<ExternalAlgorithmSet><ExternalAlgorithm
          implementationName="{name}" algorithmLocation="lib"/>
          </ExternalAlgorithmSet>"#
    )
}

#[test]
fn verifier_algorithms_external_sets_must_agree() {
    // The same name with differing ExternalAlgorithmSets: a verifier's
    // CustomAlgorithm and another, StartCheck and StopTime, each read
    // both ways (ambiguous 17).
    let custom = |stage: &str, ext: &str| {
        format!(
            r#"<{stage}Verifier><CustomAlgorithm name="Ext">{ext}
              </CustomAlgorithm><CheckWindow timeToStopChecking="PT1S"/>
              </{stage}Verifier>"#
        )
    };
    let differing = doc(
        &set(&custom("Accepted", &external("a"))),
        &set(&custom("Queued", &external("b"))),
    );
    let e = read(&differing, &[]).err().unwrap();
    assert!(e.contains("external-algorithms:reject rejects it"), "{e}");
    assert!(e.contains("algorithm Ext has external algorithms"), "{e}");
    read(&differing, &["external-algorithms:name"]).unwrap();
    let same = doc(
        &set(&custom("Accepted", &external("a"))),
        &set(&custom("Queued", &external("a"))),
    );
    read(&same, &[]).unwrap();
    let window = format!(
        r#"<CompleteVerifier><Comparison parameterRef="/Sat/T" value="1"/>
          <CheckWindowAlgorithms>
            <StartCheck name="When">{}</StartCheck>
            <StopTime name="When">{}</StopTime>
          </CheckWindowAlgorithms></CompleteVerifier>"#,
        external("a"),
        external("b")
    );
    let e = read(&doc("", &set(&window)), &[]).err().unwrap();
    assert!(e.contains("StopTime"), "{e}");
    assert!(e.contains("external-algorithms:reject rejects it"), "{e}");
}

#[test]
fn verifier_algorithm_inputs_are_checked() {
    let custom = |input: &str| {
        set(&format!(
            r#"<AcceptedVerifier><CustomAlgorithm name="C"><InputSet>
              {input}</InputSet></CustomAlgorithm>
              <CheckWindow timeToStopChecking="PT1S"/></AcceptedVerifier>"#
        ))
    };
    let e = read(
        &doc(
            "",
            &custom(r#"<InputParameterInstanceRef parameterRef="/Sat/No"/>"#),
        ),
        &[],
    )
    .err()
    .unwrap();
    assert!(e.contains("CustomAlgorithm C"), "{e}");
    assert!(e.contains("/Sat/No"), "{e}");
    let e = read(
        &doc(
            "",
            &custom(
                r#"<InputParameterInstanceRef parameterRef="/Sat/T"
                   instance="1"/>"#,
            ),
        ),
        &[],
    )
    .err()
    .unwrap();
    assert!(e.contains("a value yet to come"), "{e}");
}

#[test]
fn verifier_algorithm_inputs_have_names_of_their_own() {
    // Parameter T, and a Constant named T.
    let same = r#"<InputSet><InputParameterInstanceRef parameterRef="/Sat/T"/>
        <Constant constantName="T" value="1"/></InputSet>"#;
    let named = r#"<InputSet><InputParameterInstanceRef parameterRef="/Sat/T"
        inputName="t"/><Constant constantName="T" value="1"/></InputSet>"#;
    let said = "has two inputs named T: input 1 of its InputSet, \
                InputParameterInstanceRef /Sat/T, and input 2, Constant T \
                (value 1)";
    let condition = |inputs: &str| {
        set(&format!(
            r#"<AcceptedVerifier><CustomAlgorithm name="C">{inputs}
              </CustomAlgorithm>
              <CheckWindow timeToStopChecking="PT1S"/></AcceptedVerifier>"#
        ))
    };
    let window = |inputs: &str| {
        set(&format!(
            r#"<CompleteVerifier><Comparison parameterRef="/Sat/T"
              value="1"/><CheckWindowAlgorithms>
              <StartCheck name="When">{inputs}</StartCheck>
              <StopTime name="Until"/></CheckWindowAlgorithms>
              </CompleteVerifier>"#
        ))
    };
    for (build, what) in [
        (&condition as &dyn Fn(&str) -> String, "CustomAlgorithm C"),
        (&window, "CustomAlgorithm When"),
    ] {
        let e = read(&doc("", &build(same)), &[]).err().unwrap();
        assert!(e.contains(&format!("{what} {said}")), "{e}");
        assert!(e.contains("Give one of them a name of its own"), "{e}");
        read(&doc("", &build(named)), &[]).unwrap();
    }
}

/// Reads a document whose `Cmd` gives a verifier's CheckWindow, a
/// transmission constraint's timeOut and an alarm suspension's
/// suspenseTime, each as given.
///
/// # Arguments
///
/// * `start`    - The CheckWindow's timeToStartChecking.
/// * `stop`     - Its timeToStopChecking.
/// * `time_out` - The constraint's timeOut.
/// * `suspend`  - The suspension's suspenseTime.
///
/// # Returns
///
/// The CheckWindow's start and stop, the timeOut and the suspenseTime.
///
/// # Errors
///
/// The error's text, if the document is refused.
fn durations(
    start: &str,
    stop: &str,
    time_out: &str,
    suspend: &str,
) -> Result<[Duration; 4], String> {
    let cmd = format!(
        r#"<TransmissionConstraintList>
          <TransmissionConstraint timeOut="{time_out}">
            <Comparison parameterRef="/Sat/On" value="true"/>
          </TransmissionConstraint></TransmissionConstraintList>
        <VerifierSet><AcceptedVerifier>
          <Comparison parameterRef="/Sat/T" value="1"/>
          <CheckWindow timeToStartChecking="{start}"
              timeToStopChecking="{stop}"/>
        </AcceptedVerifier></VerifierSet>
        <ParametersToSuspendAlarmsOnSet>
          <ParameterToSuspendAlarmsOn parameterRef="/Sat/T"
              suspenseTime="{suspend}"/>
        </ParametersToSuspendAlarmsOnSet>"#
    );
    let (m, c) = read(&doc("", &cmd), &[])?;
    let Window::Times { start, stop, .. } = &m.verifiers(c)[0].window else {
        panic!("not a CheckWindow");
    };
    Ok([
        start.clone().unwrap(),
        stop.clone(),
        m.constraints(c)[0].time_out.clone().unwrap(),
        m.alarm_suspensions(c)[0].time.clone(),
    ])
}

/// A CheckWindow's times, a timeOut and a suspenseTime are read into
/// their parts, exactly, and give their length where it is fixed.
#[test]
fn durations_are_read() {
    let [start, stop, time_out, suspend] =
        durations("PT1.5S", "-PT2H3M4.000000005S", "P1Y2M3DT4S", "PT10S")
            .unwrap();
    assert_eq!(start.fixed_nanoseconds(), Some(1_500_000_000));
    assert_eq!(
        (stop.negative, stop.hours, stop.minutes, stop.seconds),
        (true, 2, 3, 4)
    );
    assert_eq!(stop.nanoseconds, 5);
    assert_eq!(
        stop.fixed_nanoseconds(),
        Some(-((2 * 3600 + 3 * 60 + 4) * 1_000_000_000 + 5))
    );
    assert_eq!(
        (
            time_out.years,
            time_out.months,
            time_out.days,
            time_out.seconds
        ),
        (1, 2, 3, 4)
    );
    // Years, months and days have no fixed length (incomplete 4).
    assert_eq!(time_out.fixed_nanoseconds(), None);
    assert_eq!(time_out.text, "P1Y2M3DT4S");
    assert_eq!(suspend.fixed_nanoseconds(), Some(10_000_000_000));
    // Zeros past the ninth decimal place lose nothing.
    let [start, ..] =
        durations("PT0.1000000000S", "PT1S", "PT1S", "PT1S").unwrap();
    assert_eq!(start.nanoseconds, 100_000_000);
}

/// A duration not in xs:duration's form is refused, naming the attribute
/// that gives it: a timeOut and a suspenseTime were once called a
/// CheckWindow time.
#[test]
fn durations_not_in_form_are_refused() {
    for (args, attr) in [
        (["1S", "PT1S", "PT1S", "PT1S"], "timeToStartChecking"),
        (["PT1S", "PT", "PT1S", "PT1S"], "timeToStopChecking"),
        (["PT1S", "PT1S", "PT1H2D", "PT1S"], "timeOut"),
        (["PT1S", "PT1S", "PT1S", "P1S"], "suspenseTime"),
    ] {
        let e = durations(args[0], args[1], args[2], args[3]).unwrap_err();
        // The check against the schema refuses it, which comes first.
        assert!(e.contains(&format!("attribute {attr} of <")), "{e}");
        assert!(e.contains("which isn't a duration, such as PT1S"), "{e}");
    }
}

/// A duration beyond what tcs-xtce counts is refused, not rounded.
#[test]
fn durations_beyond_limits_are_refused() {
    let e = durations("PT0.0000000001S", "PT1S", "PT1S", "PT1S").unwrap_err();
    assert!(e.contains("more than nine decimal places"), "{e}");
    // Days beyond a long, which libxml2 holds them in, are refused as the
    // document is checked against the schema.
    let e = durations("PT1S", "P18446744073709551616D", "PT1S", "PT1S")
        .unwrap_err();
    assert!(e.contains("a duration too long for libxml2"), "{e}");
    let e =
        durations("PT1S", "PT1S", "PT2562047788015216H", "PT1S").unwrap_err();
    assert!(e.contains("below 2^63 seconds"), "{e}");
}

/// Makes a ParameterToSetList that sets each parameter of `Sat` named to
/// a NewValue: `On` for `Mode`, 1 for the others.
///
/// # Arguments
///
/// * `names` - The parameters, in order.
///
/// # Returns
///
/// The XML.
fn to_set(names: &[&str]) -> String {
    let each: String = names
        .iter()
        .map(|n| {
            let v = if *n == "Mode" { "On" } else { "1" };
            format!(
                r#"<ParameterToSet parameterRef="/Sat/{n}">
                <NewValue>{v}</NewValue></ParameterToSet>"#
            )
        })
        .collect();
    format!("<ParameterToSetList>{each}</ParameterToSetList>")
}

/// Gives who sets each of `Cmd`'s parameters to set, and which, in order.
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Returns
///
/// `by:parameter` of each.
fn to_set_order(text: &str) -> Vec<String> {
    let (m, c) = read(text, &[]).unwrap();
    m.parameters_to_set(c)
        .iter()
        .map(|s| format!("{}:{}", s.by, s.parameter.parameter))
        .collect()
}

#[test]
fn an_overriding_parameter_to_set_goes_among_the_derived_commands() {
    // Contradictory 75: Base sets T, then F; Cmd sets F, then Mode. Cmd's
    // F overrides Base's, and, as Cmd's, is appended after the base's.
    let text = doc(&to_set(&["T", "F"]), &to_set(&["F", "Mode"]));
    assert_eq!(
        to_set_order(&text),
        [
            "/Sat/Base:/Sat/T",
            "/Sat/Sub/Cmd:/Sat/F",
            "/Sat/Sub/Cmd:/Sat/Mode"
        ]
    );
    // Where the base's overridden entry isn't its last, it doesn't keep
    // its place: Base sets F, then T; Cmd sets F.
    let text = doc(&to_set(&["F", "T"]), &to_set(&["F"]));
    assert_eq!(
        to_set_order(&text),
        ["/Sat/Base:/Sat/T", "/Sat/Sub/Cmd:/Sat/F"]
    );
}

#[test]
fn a_read_only_parameter_to_set_is_refused() {
    // Incomplete 28: T made readOnly.
    let text = doc("", &to_set(&["T"])).replace(
        r#"<Parameter name="T" parameterTypeRef="U8"/>"#,
        r#"<Parameter name="T" parameterTypeRef="U8">
          <ParameterProperties readOnly="true"/></Parameter>"#,
    );
    let e = read(&text, &[]).err().unwrap();
    assert!(e.contains("readOnly is true"), "{e}");
    assert!(e.contains("read-only-set:reject"), "{e}");
    // A base's is refused too.
    let base = doc(&to_set(&["T"]), "").replace(
        r#"<Parameter name="T" parameterTypeRef="U8"/>"#,
        r#"<Parameter name="T" parameterTypeRef="U8">
          <ParameterProperties readOnly="true"/></Parameter>"#,
    );
    assert!(read(&base, &[]).is_err());
    // readOnly="false", or another parameter, is taken.
    let text_false = text.replace(r#"readOnly="true""#, r#"readOnly="false""#);
    let (m, c) = read(&text_false, &[]).unwrap();
    assert_eq!(m.parameters_to_set(c).len(), 1);
    read(&doc("", &to_set(&["F"])), &[]).unwrap();
    // reject, the only reading, may be named; the readings once listed
    // and dropped (the user, 2026-12-25, Q473) are refused, the message
    // saying what was given and naming the reading there is.
    Resolutions::parse(["read-only-set:reject"]).unwrap();
    let e = read(&text, &["read-only-set:reject"]).err().unwrap();
    assert!(e.contains("readOnly is true"), "{e}");
    for r in ["refuse-set", "before-reception-only"] {
        let e = Resolutions::parse([format!("read-only-set:{r}").as_str()])
            .err()
            .unwrap()
            .to_string();
        assert!(
            e.contains(&format!("read-only-set has no resolution '{r}'")),
            "{e}"
        );
        assert!(e.contains("its resolutions are reject,"), "{e}");
    }
}

#[test]
fn a_check_window_without_a_start_follows_the_reading() {
    // Undefined 144.
    let cmd = set(r#"<CompleteVerifier name="Done">
          <ContainerRef containerRef="/Sat/Ack"/>
          <CheckWindow timeToStopChecking="PT10S"/></CompleteVerifier>"#);
    let text = doc("", &cmd);
    let e = read(&text, &["check-window-start:reject"]).err().unwrap();
    assert!(e.contains("no timeToStartChecking"), "{e}");
    assert!(e.contains("check-window-start:reject"), "{e}");
    let (m, c) = read(&text, &["check-window-start:window-origin"]).unwrap();
    let Window::Times { start, .. } = &m.verifiers(c)[0].window else {
        panic!("not a CheckWindow");
    };
    let start = start.as_ref().unwrap();
    assert_eq!(start.text, "PT0S");
    assert_eq!(start.fixed_nanoseconds(), Some(0));
    // A written start is kept, under either reading.
    let given = text.replace(
        r#"<CheckWindow timeToStopChecking"#,
        r#"<CheckWindow timeToStartChecking="PT1S" timeToStopChecking"#,
    );
    let (m, c) = read(&given, &["check-window-start:reject"]).unwrap();
    let Window::Times { start, .. } = &m.verifiers(c)[0].window else {
        panic!("not a CheckWindow");
    };
    assert_eq!(start.as_ref().unwrap().text, "PT1S");
}

#[test]
fn a_significance_leaves_confirming_to_the_commanding_system() {
    // Contradictory 91: a default significance, of the base's, and a
    // context's of Cmd's own, are both taken with no option, as the
    // specification leaves confirming to the commanding system.
    let base = r#"<DefaultSignificance consequenceLevel="normal"
        spaceSystemAtRisk="/Sat"/>"#;
    let cmd = r#"<ContextSignificanceList><ContextSignificance>
        <ContextMatch><Comparison parameterRef="/Sat/T" value="1"/>
        </ContextMatch><Significance consequenceLevel="critical"/>
        </ContextSignificance></ContextSignificanceList>"#;
    let (m, c) = read(&doc(base, cmd), &[]).unwrap();
    let levels: Vec<_> =
        m.significance(c).iter().map(|s| s.level.clone()).collect();
    assert_eq!(levels, ["normal", "critical"]);
    let e = Resolutions::parse(["significance-confirm:confirm-optional"])
        .unwrap_err();
    assert!(
        e.to_string().contains("no issue 'significance-confirm'"),
        "{e}"
    );
}
