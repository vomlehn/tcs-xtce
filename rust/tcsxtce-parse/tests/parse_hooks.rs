//! Tests of custom algorithms, which the parser makes hooks the
//! application supplies. Ported from the Python parser's
//! `python/tests/compiler/test_hooks.py`.

mod xtce;

use tcsxtce_parse::model::{CustomAlarm, Input, Item, Lit, Spec, Term};
use xtce::{assert_unsupported, compile, mission};

/// Builds telemetry for hook tests: U8 A (whose type has `alarm`), U8 B,
/// float O and P, container C, and `algorithms` in the AlgorithmSet.
///
/// # Arguments
///
/// * `entries`    - The XML of C's entries.
/// * `alarm`      - The XML that follows the encoding in A's type.
/// * `algorithms` - The XML inside the AlgorithmSet; nothing for none.
/// * `encoding`   - C's BinaryEncoding element, or nothing for none.
///
/// # Returns
///
/// The XTCE document.
fn hook_mission(
    entries: &str,
    alarm: &str,
    algorithms: &str,
    encoding: &str,
) -> String {
    let algs = if algorithms.is_empty() {
        String::new()
    } else {
        format!("<AlgorithmSet>{algorithms}</AlgorithmSet>")
    };
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="AT" signed="false">
          <IntegerDataEncoding sizeInBits="8"/>{alarm}</IntegerParameterType>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <FloatParameterType name="F"><FloatDataEncoding sizeInBits="32"/>
          </FloatParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="A" parameterTypeRef="AT"/>
          <Parameter name="B" parameterTypeRef="U8"/>
          <Parameter name="O" parameterTypeRef="F"/>
          <Parameter name="P" parameterTypeRef="F"/>
        </ParameterSet>
        <ContainerSet><SequenceContainer name="C">{encoding}
          <EntryList>{entries}</EntryList></SequenceContainer>
        </ContainerSet>{algs}"#
        ),
        "",
    )
}

/// An entry of A.
const A: &str = r#"<ParameterRefEntry parameterRef="A"/>"#;

/// An entry of B, included when the custom algorithm Odd says so.
const B_IF_ODD: &str = concat!(
    r#"<ParameterRefEntry parameterRef="B"><IncludeCondition>"#,
    r#"<CustomAlgorithm name="Odd"><InputSet><InputParameterInstanceRef "#,
    r#"parameterRef="A"/><Constant constantName="k" value="2.5"/>"#,
    r#"</InputSet></CustomAlgorithm>"#,
    r#"</IncludeCondition></ParameterRefEntry>"#,
);

#[test]
fn a_criterion_is_a_hook() {
    let m = compile(&hook_mission(&format!("{A}{B_IF_ODD}"), "", "", ""));
    assert_eq!(m.hooks.len(), 1);
    let h = m.hooks[0];
    let hook = h.get(&m.recs);
    assert_eq!(
        (hook.kind.as_str(), hook.name.as_str(), hook.ident.as_str()),
        ("criterion", "/Sat/Odd", "odd")
    );
    let n = m.nodes[0].get(&m.recs);
    assert_eq!(n.hooks, vec![h]);
    let conds: Vec<_> = n
        .items
        .iter()
        .filter_map(|it| match it {
            Item::Cond(c) => Some(c),
            _ => None,
        })
        .collect();
    assert_eq!(conds.len(), 1);
    assert_eq!(conds[0].criteria.len(), 1);
    let Term::Custom(t) = &conds[0].criteria[0] else {
        panic!("not a custom criterion: {:?}", conds[0].criteria[0]);
    };
    let t = t.get(&m.recs);
    let kinds: Vec<&str> = t
        .inputs
        .iter()
        .map(|i| match i {
            Input::Value(..) => "value",
            Input::Const(_) => "const",
        })
        .collect();
    assert_eq!(kinds, ["value", "const"]);
    assert!(
        matches!(&t.inputs[1], Input::Const(Lit::Float(x)) if *x == 2.5),
        "{:?}",
        t.inputs[1]
    );
}

#[test]
fn an_algorithm_is_a_hook() {
    let alg = concat!(
        r#"<CustomAlgorithm name="Two"><InputSet>"#,
        r#"<InputParameterInstanceRef parameterRef="A"/></InputSet>"#,
        r#"<OutputSet><OutputParameterRef parameterRef="O"/>"#,
        r#"<OutputParameterRef parameterRef="P"/></OutputSet><TriggerSet>"#,
        r#"<OnContainerUpdateTrigger containerRef="C"/></TriggerSet>"#,
        r#"</CustomAlgorithm>"#,
    );
    let m = compile(&hook_mission(A, "", alg, ""));
    assert_eq!(m.hooks.len(), 1);
    let h = m.hooks[0];
    let hook = h.get(&m.recs);
    assert_eq!((hook.kind.as_str(), hook.outputs), ("algorithm", 2));
    let n = m.nodes[0].get(&m.recs);
    let algs: Vec<_> = n
        .algorithms
        .iter()
        .map(|a| (a.name.as_str(), a.hook, a.index))
        .collect();
    assert_eq!(algs, [("o", Some(h), 0), ("p", Some(h), 1)]);
    // Algorithms only run when asked: decoding doesn't need the hook.
    assert!(n.hooks.is_empty(), "{:?}", n.hooks);
}

#[test]
fn an_alarm_is_a_hook() {
    let alarm = concat!(
        r#"<DefaultAlarm><CustomAlarm><InputAlgorithm name="Level">"#,
        r#"<InputSet><InputParameterInstanceRef parameterRef="A"/>"#,
        r#"</InputSet></InputAlgorithm></CustomAlarm></DefaultAlarm>"#,
    );
    let m = compile(&hook_mission(A, alarm, "", ""));
    let n = m.nodes[0].get(&m.recs);
    assert_eq!(n.alarms.len(), 1);
    let d = n.alarms[0].alarm.default.as_ref().expect("a default alarm");
    let Some(CustomAlarm::Bound(h, inputs)) = &d.custom else {
        panic!("no bound custom alarm: {:?}", d.custom);
    };
    let hook = h.get(&m.recs);
    assert_eq!(
        (hook.kind.as_str(), hook.ident.as_str()),
        ("alarm", "level")
    );
    let Input::Value(local, ..) = &inputs[0] else {
        panic!("not a value: {:?}", inputs[0]);
    };
    assert_eq!(local.get(&m.recs).name, "A");
}

#[test]
fn a_checksum_is_a_hook() {
    let enc = concat!(
        r#"<BinaryEncoding><ErrorDetectCorrect><Checksum name="custom" "#,
        r#"parameterRef="B"><InputAlgorithm name="Sum"/></Checksum>"#,
        r#"</ErrorDetectCorrect></BinaryEncoding>"#,
    );
    let entries = format!(r#"{A}<ParameterRefEntry parameterRef="B"/>"#);
    let m = compile(&hook_mission(&entries, "", "", enc));
    let n = m.nodes[0].get(&m.recs);
    assert_eq!(n.checks.len(), 1);
    let Spec::Custom(h) = &n.checks[0].get(&m.recs).spec else {
        panic!("not custom: {:?}", n.checks[0].get(&m.recs).spec);
    };
    assert_eq!(n.hooks, vec![*h]);
}

#[test]
fn optional_inputs_are_refused() {
    let optional = format!(
        "{A}{}",
        concat!(
            r#"<ParameterRefEntry parameterRef="B"><IncludeCondition>"#,
            r#"<Comparison parameterRef="A" value="1"/></IncludeCondition>"#,
            r#"</ParameterRefEntry><ParameterRefEntry parameterRef="O">"#,
            r#"<IncludeCondition><CustomAlgorithm name="X"><InputSet>"#,
            r#"<InputParameterInstanceRef parameterRef="B"/></InputSet>"#,
            r#"</CustomAlgorithm></IncludeCondition></ParameterRefEntry>"#,
        )
    );
    assert_unsupported(
        &hook_mission(&optional, "", "", ""),
        "custom algorithm input /Sat/B has an IncludeCondition",
    );
}

/// What refusing each alarm of tests/custom-alarm/inputs.xtce says, by
/// packet.
const REFUSED_INPUTS: [(&str, &str); 4] = [
    (
        "PAbsent",
        "alarm of A: custom algorithm input /Sat/Other has an \
         IncludeCondition",
    ),
    (
        "PText",
        "alarm of B: custom algorithm input /Sat/S is a string",
    ),
    ("PConstant", "alarm of C: constant k 'high' is not a number"),
    (
        "PMany",
        "alarm of D: a custom algorithm with more than 32 inputs",
    ),
];

#[test]
fn custom_alarm_inputs_that_cannot_be_taken_are_refused() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/custom-alarm/inputs.xtce");
    let text = std::fs::read_to_string(path).expect("the test document");
    let e = xtce::unsupported(&text);
    for (_, why) in REFUSED_INPUTS {
        assert!(e.contains(why), "{why}: {e}");
    }
    // Skipping drops each alarm alone, and keeps each packet and value.
    let m = xtce::compile_skipping(&text);
    assert_eq!(m.skipped.len(), REFUSED_INPUTS.len(), "{:?}", m.skipped);
    for (packet, why) in REFUSED_INPUTS {
        let n = xtce::node(&m, packet);
        assert!(n.alarms.is_empty(), "{packet}: {:?}", n.alarms);
        assert!(!n.fields.is_empty(), "{packet}: its values are kept");
        assert!(
            m.skipped.iter().any(|s| s.contains(why)),
            "{why}: {:?}",
            m.skipped
        );
    }
}
