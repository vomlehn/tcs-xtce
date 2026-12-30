//! Tests of the readings of what XTCE leaves open about when a packet
//! runs an algorithm and what a MathOperation gives: `trigger-none`
//! (undefined 127), `trigger-update` (ambiguous 104),
//! `trigger-abstract-container` (ambiguous 105), `trigger-container`
//! (ambiguous 106), `algorithm-loop` (undefined 130) and `stack-result`
//! (undefined 131), in the model every generated language is made from
//! and in the run-time codec.

mod xtce;

use tcsxtce_parse::model::Error;
use tcsxtce_parse::resolve::Resolutions;
use tcsxtce_parse::setting::Spelling;
use xtce::{
    assert_default_rejects, compile_with, mission, node, runtime,
    try_compile_with, Options,
};

/// Builds a mission for the trigger tests: U8 parameters A and B,
/// double outputs O and Q, abstract container Base holding A, container
/// Kid deriving from it and holding B, container Plain holding A and B,
/// and the algorithms given.
///
/// # Arguments
///
/// * `algorithms` - The AlgorithmSet's content.
///
/// # Returns
///
/// The document.
fn doc(algorithms: &str) -> String {
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <FloatParameterType name="D" sizeInBits="64">
          <FloatDataEncoding sizeInBits="64"/></FloatParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="A" parameterTypeRef="U8"/>
          <Parameter name="B" parameterTypeRef="U8"/>
          <Parameter name="O" parameterTypeRef="D"/>
          <Parameter name="Q" parameterTypeRef="D"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="Base" abstract="true">
            <EntryList><ParameterRefEntry parameterRef="A"/></EntryList>
          </SequenceContainer>
          <SequenceContainer name="Kid">
            <EntryList><ParameterRefEntry parameterRef="B"/></EntryList>
            <BaseContainer containerRef="Base"/>
          </SequenceContainer>
          <SequenceContainer name="Plain">
            <EntryList><ParameterRefEntry parameterRef="A"/>
            <ParameterRefEntry parameterRef="B"/></EntryList>
          </SequenceContainer>
        </ContainerSet>
        <AlgorithmSet>{algorithms}</AlgorithmSet>"#
        ),
        "",
    )
}

/// A MathAlgorithm M computing O as A * 2, with a TriggerSet.
///
/// # Arguments
///
/// * `triggers` - The TriggerSet's content.
///
/// # Returns
///
/// Its XML.
fn math(triggers: &str) -> String {
    format!(
        r#"<MathAlgorithm name="M"><MathOperation outputParameterRef="O">
        <ParameterInstanceRefOperand parameterRef="A"/>
        <ValueOperand>2</ValueOperand><Operator>*</Operator>
        <TriggerSet>{triggers}</TriggerSet></MathOperation>
        </MathAlgorithm>"#
    )
}

/// A CustomAlgorithm C computing O from A.
///
/// # Arguments
///
/// * `attrs`    - Its attributes besides its name, such as a
///                triggerContainer.
/// * `triggers` - Its TriggerSet, or "" for none.
///
/// # Returns
///
/// Its XML.
fn custom(attrs: &str, triggers: &str) -> String {
    format!(
        r#"<CustomAlgorithm name="C" {attrs}>
        <InputSet><InputParameterInstanceRef parameterRef="A"/></InputSet>
        <OutputSet><OutputParameterRef parameterRef="O"/></OutputSet>
        {triggers}</CustomAlgorithm>"#
    )
}

/// Compiles a document under resolutions given on top of this version's
/// defaults, and gives the outputs each container's packet computes.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - The `--resolve-open` value.
///
/// # Returns
///
/// Each container's name with its outputs' keys, for those with any.
///
/// # Panics
///
/// If the document is refused.
fn outputs(text: &str, flags: &'static str) -> Vec<(String, Vec<String>)> {
    let m = compile_with(&[text], &Options::current(flags));
    let mut out = Vec::new();
    for name in ["Kid", "Plain"] {
        let algs: Vec<String> = node(&m, name)
            .algorithms
            .iter()
            .map(|a| a.key.clone())
            .collect();
        if !algs.is_empty() {
            out.push((name.to_string(), algs));
        }
    }
    out
}

/// Compiles a document under resolutions given on top of this version's
/// defaults, which must refuse it as unsupported.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - The `--resolve-open` value.
///
/// # Returns
///
/// Why.
fn refused(text: &str, flags: &'static str) -> String {
    match try_compile_with(&[text], &Options::current(flags)) {
        Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{flags}: {}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("{flags}: compiled, but should be unsupported"),
    }
}

/// Decodes Kid's and Plain's packet, A = 5 and B = 7, with the run-time
/// codec, and gives each one's outputs.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - The `--resolve-open` value, on tcs-xtce 0's defaults.
///
/// # Returns
///
/// Each packet's outputs, as `name=value` joined by commas.
fn decoded(text: &str, flags: &str) -> Vec<String> {
    let m = runtime(text, flags);
    let mut scratch = m.scratch();
    ["/Sat/Kid", "/Sat/Plain"]
        .iter()
        .map(|p| {
            let n = m.container(m.top(), p).unwrap();
            m.unpack(n, &[5, 7], &mut scratch).unwrap();
            let mut got = Vec::new();
            m.derived(&scratch, |n, d| got.push(format!("{n}={d}")))
                .unwrap();
            got.join(", ")
        })
        .collect()
}

#[test]
fn a_custom_algorithm_without_triggers() {
    // Undefined 127: no TriggerSet. Both packets hold its input A.
    let text = doc(&custom("", ""));
    let why = refused(&text, "trigger-update:every-sample");
    assert!(why.contains("trigger-none:reject rejects it"), "{why}");
    assert!(why.contains("(undefined 127)"), "{why}");
    assert!(why.contains("never, any-input"), "{why}");
    assert_default_rejects(&text, "trigger-none");
    assert_eq!(outputs(&text, "trigger-none:never"), []);
    let any = "trigger-none:any-input,trigger-update:every-sample";
    let all = vec!["/Sat/O".to_string()];
    assert_eq!(
        outputs(&text, any),
        [("Kid".to_string(), all.clone()), ("Plain".into(), all)]
    );
    // Under any-input an input is an update: trigger-update applies.
    let why = refused(&text, "trigger-none:any-input");
    assert!(why.contains("trigger-update:reject rejects it"), "{why}");
    // A packet without its inputs runs it under no reading, reject too.
    let none = doc(&custom("", "").replace(
        r#"<InputParameterInstanceRef parameterRef="A"/>"#,
        r#"<Constant constantName="K" value="1"/>"#,
    ));
    assert_eq!(outputs(&none, ""), []);
}

#[test]
fn what_counts_as_a_parameter_update() {
    // Ambiguous 104: a packet triggers M only by holding A.
    let text = doc(&math(r#"<OnParameterUpdateTrigger parameterRef="A"/>"#));
    let why = refused(&text, "");
    assert!(why.contains("trigger-update:reject rejects it"), "{why}");
    assert!(why.contains("(ambiguous 104)"), "{why}");
    // Only the reading implemented is offered.
    assert!(why.contains("trigger-update:every-sample"), "{why}");
    assert!(!why.contains("changed-value"), "{why}");
    assert_default_rejects(&text, "trigger-update");
    let o = vec!["/Sat/O".to_string()];
    assert_eq!(
        outputs(&text, "trigger-update:every-sample"),
        [("Kid".to_string(), o.clone()), ("Plain".into(), o)]
    );
    let e = Resolutions::parse(["trigger-update:changed-value"]).unwrap_err();
    let m = e.render(Spelling::CommandLine);
    assert!(m.contains("is not implemented"), "{m}");
    // Also triggered by Plain itself: every reading runs it there.
    let both = doc(&math(
        r#"<OnParameterUpdateTrigger parameterRef="A"/>
        <OnContainerUpdateTrigger containerRef="Plain"/>"#,
    ));
    let why = refused(&both, "");
    assert!(why.contains("Kid"), "{why}");
    assert!(!why.contains("Plain"), "{why}");
    // The run-time codec under tcs-xtce 0's every-sample: 2 * A.
    assert_eq!(decoded(&text, ""), ["O=10.0", "O=10.0"]);
}

#[test]
fn a_container_trigger_on_a_base() {
    // Ambiguous 105: M is triggered by Base, which Kid derives from.
    let text = doc(&math(r#"<OnContainerUpdateTrigger containerRef="Base"/>"#));
    let why = refused(&text, "");
    assert!(
        why.contains("trigger-abstract-container:reject rejects it"),
        "{why}"
    );
    assert!(why.contains("container /Sat/Base"), "{why}");
    assert!(why.contains("(ambiguous 105)"), "{why}");
    assert_default_rejects(&text, "trigger-abstract-container");
    let o = vec!["/Sat/O".to_string()];
    assert_eq!(
        outputs(&text, "trigger-abstract-container:derived-too"),
        [("Kid".to_string(), o)]
    );
    assert_eq!(outputs(&text, "trigger-abstract-container:exact"), []);
    // A trigger on the packet's own container: every reading agrees.
    let own = doc(&math(r#"<OnContainerUpdateTrigger containerRef="Kid"/>"#));
    let o = vec!["/Sat/O".to_string()];
    assert_eq!(outputs(&own, ""), [("Kid".to_string(), o)]);
    assert_eq!(decoded(&text, ""), ["O=10.0", ""]);
    let exact = "trigger-abstract-container:exact";
    assert_eq!(decoded(&text, exact), ["", ""]);
}

#[test]
fn a_trigger_container_is_refused() {
    // Ambiguous 106: refused where a packet triggers the algorithm, the
    // only reading.
    let on = r#"<TriggerSet>
        <OnContainerUpdateTrigger containerRef="Plain"/></TriggerSet>"#;
    let text = doc(&custom(r#"triggerContainer="Plain""#, on));
    let why = refused(&text, "");
    xtce::assert_reject_only(&why, "trigger-container");
    assert!(why.contains("(ambiguous 106)"), "{why}");
    // tcs-xtce 0's pins refuse it too: it has no other reading.
    let pinned = try_compile_with(&[&text], &Options::default());
    assert!(matches!(pinned, Err(Error::Unsupported(_))), "{pinned:?}");
    // Without the attribute, it is run.
    let o = vec!["/Sat/O".to_string()];
    assert_eq!(
        outputs(&doc(&custom("", on)), ""),
        [("Plain".to_string(), o)]
    );
}

/// Two MathAlgorithms, M computing O from A on Plain and on Q's update,
/// and N computing Q from O on O's update: a loop through both.
const LOOP: &str = r#"
    <MathAlgorithm name="M"><MathOperation outputParameterRef="O">
      <ParameterInstanceRefOperand parameterRef="A"/>
      <ValueOperand>2</ValueOperand><Operator>*</Operator>
      <TriggerSet><OnContainerUpdateTrigger containerRef="Plain"/>
      <OnParameterUpdateTrigger parameterRef="Q"/></TriggerSet>
    </MathOperation></MathAlgorithm>
    <MathAlgorithm name="N"><MathOperation outputParameterRef="Q">
      <ParameterInstanceRefOperand parameterRef="B"/>
      <ValueOperand>1</ValueOperand><Operator>+</Operator>
      <TriggerSet><OnParameterUpdateTrigger parameterRef="O"/></TriggerSet>
    </MathOperation></MathAlgorithm>"#;

#[test]
fn a_loop_of_algorithms() {
    // Undefined 130.
    let text = doc(LOOP);
    let why = refused(&text, "");
    assert!(why.contains("algorithm-loop:reject rejects it"), "{why}");
    assert!(
        why.contains(
            "/Sat/M's output /Sat/O triggers /Sat/N, /Sat/N's output \
             /Sat/Q triggers /Sat/M"
        ),
        "{why}"
    );
    assert!(why.contains("(undefined 130)"), "{why}");
    assert_default_rejects(&text, "algorithm-loop");
    // Under once-per-update the packet runs M once; N, triggered only
    // by an output, runs in no packet.
    let o = vec!["/Sat/O".to_string()];
    assert_eq!(
        outputs(&text, "algorithm-loop:once-per-update"),
        [("Plain".to_string(), o)]
    );
    assert_eq!(decoded(&text, ""), ["", "O=10.0"]);
    // Without the link back, no loop.
    let open =
        doc(&LOOP
            .replace(r#"<OnParameterUpdateTrigger parameterRef="Q"/>"#, ""));
    let o = vec!["/Sat/O".to_string()];
    assert_eq!(outputs(&open, ""), [("Plain".to_string(), o)]);
}

#[test]
fn a_loop_through_an_algorithm_without_triggers() {
    // Under trigger-none:any-input an input of a CustomAlgorithm without
    // a TriggerSet is a link: C's output O is its own input here.
    let c = custom("", "").replace(
        r#"parameterRef="A"/></InputSet>"#,
        r#"parameterRef="O"/>
        <InputParameterInstanceRef parameterRef="A"/></InputSet>"#,
    );
    let text = doc(&c);
    let any = "trigger-none:any-input,trigger-update:every-sample";
    let why = refused(&text, any);
    assert!(
        why.contains("/Sat/C's output /Sat/O triggers /Sat/C"),
        "{why}"
    );
    // Under once-per-update the loop is taken; the packet still can't
    // run C, whose input O it computes.
    let flags = "trigger-none:any-input,trigger-update:every-sample,\
                 algorithm-loop:once-per-update";
    let why = refused(&text, flags);
    assert!(!why.contains("algorithm-loop"), "{why}");
    assert!(why.contains("computed by the packet"), "{why}");
}

#[test]
fn an_algorithm_whose_input_is_its_own_output() {
    // A container trigger makes no loop of the input, but the packet
    // still can't give C its own output before C runs: refused as an
    // input the packet computes, not as a criterion not yet decoded.
    let c = custom(
        "",
        r#"<TriggerSet><OnContainerUpdateTrigger containerRef="Plain"/>
        </TriggerSet>"#,
    )
    .replace(
        r#"parameterRef="A"/></InputSet>"#,
        r#"parameterRef="O"/>
        <InputParameterInstanceRef parameterRef="A"/></InputSet>"#,
    );
    let why = refused(&doc(&c), "");
    assert!(
        why.contains(
            "input /Sat/O is computed by the packet, as the algorithm's \
             own output"
        ),
        "{why}"
    );
    assert!(!why.contains("criterion"), "{why}");
}

/// A container P of U8 A whose MathAlgorithm M leaves A, 1 and 2 on its
/// stack.
///
/// # Returns
///
/// The document.
fn three_left() -> String {
    doc(
        &math(r#"<OnContainerUpdateTrigger containerRef="Plain"/>"#).replace(
            "<Operator>*</Operator>",
            "<ValueOperand>1</ValueOperand><ValueOperand>3</ValueOperand>\
             <Operator>+</Operator><ValueOperand>4</ValueOperand>",
        ),
    )
}

#[test]
fn a_stack_with_values_left_over() {
    // Undefined 131: A 2 (1 + 3) 4 leaves A, 2, 4 and 4.
    let text = three_left();
    let why = refused(&text, "");
    assert!(why.contains("stack-result:reject rejects it"), "{why}");
    assert!(why.contains("leaves 4 values on its stack"), "{why}");
    assert!(why.contains("(undefined 131)"), "{why}");
    assert!(why.contains("its other resolution, top"), "{why}");
    // tcs-xtce 0 refused it as an issue in the document.
    assert!(!xtce::was_other("stack-result"));
    let o = vec!["/Sat/O".to_string()];
    assert_eq!(
        outputs(&text, "stack-result:top"),
        [("Plain".to_string(), o)]
    );
    assert_eq!(decoded(&text, "stack-result:top"), ["", "O=4.0"]);
    // A calibrator is read alike.
    let cal = mission(
        r#"<ParameterTypeSet><FloatParameterType name="T">
        <IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
        <MathOperationCalibrator><ThisParameterOperand/>
        <ValueOperand>9</ValueOperand></MathOperationCalibrator>
        </DefaultCalibrator></IntegerDataEncoding></FloatParameterType>
        </ParameterTypeSet><ParameterSet>
        <Parameter name="V" parameterTypeRef="T"/></ParameterSet>
        <ContainerSet><SequenceContainer name="P"><EntryList>
        <ParameterRefEntry parameterRef="V"/></EntryList>
        </SequenceContainer></ContainerSet>"#,
        "",
    );
    let why = refused(&cal, "calibrator-this:raw");
    assert!(why.contains("stack-result:reject rejects it"), "{why}");
    compile_with(&[&cal], &Options::resolving("stack-result:top"));
    // None left, or too few operands: an issue whatever the reading.
    for bad in ["<Operator>drop</Operator>", "<Operator>+</Operator>"] {
        let text =
            doc(&math(r#"<OnContainerUpdateTrigger containerRef="Plain"/>"#)
                .replace("<Operator>*</Operator>", &format!("*{bad}"))
                .replace("*", "<Operator>*</Operator>"));
        for flags in ["", "stack-result:top"] {
            match try_compile_with(&[&text], &Options::current(flags)) {
                Err(Error::Invalid(_)) => {}
                other => panic!("{bad} {flags}: {:?}", other.err()),
            }
        }
    }
}

#[test]
fn a_periodic_rate_that_is_no_period_is_refused() {
    // Undefined 191, periodic-rate-value, whose only resolution is reject
    // (the user, 2026-12-22, suite Q141), as the suite's
    // named-periodic-rate-zero, -negative, -nan and -infinite have it: a
    // fireRateInSeconds that isn't a finite number above 0.
    let periodic = |rate: &str| {
        doc(&math(&format!(
            r#"<OnPeriodicRateTrigger fireRateInSeconds="{rate}"/>"#
        )))
    };
    for (rate, shown) in [
        ("0", "0.0"),
        ("-1.5", "-1.5"),
        ("NaN", "NaN"),
        ("INF", "INF"),
        ("-INF", "-INF"),
    ] {
        let text = periodic(rate);
        let why = refused(&text, "");
        xtce::assert_reject_only(&why, "periodic-rate-value");
        assert!(why.contains("(undefined 191)"), "{why}");
        assert!(why.contains("MathAlgorithm /Sat/M"), "{why}");
        assert!(
            why.contains(&format!("fireRateInSeconds {shown},")),
            "{rate}: {why}"
        );
        // tcs-xtce 0's pins refuse it too: it has no other reading.
        let pinned = try_compile_with(&[&text], &Options::default());
        assert!(matches!(pinned, Err(Error::Unsupported(_))), "{pinned:?}");
        // With --skip-unsupported the algorithm is left out.
        let m = compile_with(&[&text], &Options::skipping());
        assert!(node(&m, "Plain").algorithms.is_empty(), "{rate}");
    }
    // A finite period above 0 is read; a codec doesn't run it.
    compile_with(&[&periodic("0.5")], &Options::current(""));
    // A CustomAlgorithm's too.
    let text = doc(&custom(
        "",
        r#"<TriggerSet><OnPeriodicRateTrigger fireRateInSeconds="0"/>
        </TriggerSet>"#,
    ));
    let why = refused(&text, "");
    xtce::assert_reject_only(&why, "periodic-rate-value");
    assert!(why.contains("CustomAlgorithm /Sat/C"), "{why}");
}
