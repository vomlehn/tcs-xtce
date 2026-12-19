//! Tests of custom algorithms, which the parser makes hooks the
//! application supplies. Ported from the Python parser's
//! `python/tests/compiler/test_hooks.py`.

mod xtce;

use tcsxtce_parse::model::{
    CustomAlarm, Hook, Input, Item, Mission, Spec, Term,
};
use tcsxtce_parse::setting::Spelling;
use xtce::{
    assert_rejected, assert_unsupported, compile, compile_with, mission,
    resolved, try_compile, Options,
};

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
        ("criterion", "Odd", "odd")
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
        matches!(&t.inputs[1], Input::Const(x) if x == "2.5"),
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

/// Finds a mission's hook by its algorithm's name.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `name` - The algorithm's name.
///
/// # Returns
///
/// The hook.
///
/// # Panics
///
/// If the mission has no such hook.
fn hook<'m>(m: &'m Mission, name: &str) -> &'m Hook {
    m.hooks
        .iter()
        .map(|h| h.get(&m.recs))
        .find(|h| h.name.ends_with(name))
        .unwrap_or_else(|| panic!("no hook {name}"))
}

#[test]
fn optional_inputs_are_taken() {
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
    let m = compile(&hook_mission(&optional, "", "", ""));
    let h = hook(&m, "X");
    assert_eq!(h.inputs.len(), 1);
    assert_eq!(h.inputs[0].name, "B");
    assert!(h.inputs[0].optional, "B may be absent: {:?}", h.inputs[0]);
}

#[test]
fn inputs_identifiers_and_c_names_made_of_them_are_distinct() {
    let entries = format!(
        "{A}{}",
        concat!(
            r#"<ParameterRefEntry parameterRef="B"/>"#,
            r#"<ParameterRefEntry parameterRef="O"><IncludeCondition>"#,
            r#"<CustomAlgorithm name="X"><InputSet>"#,
            r#"<InputParameterInstanceRef parameterRef="A" inputName="x"/>"#,
            r#"<InputParameterInstanceRef parameterRef="B" "#,
            r#"inputName="x_len"/>"#,
            r#"<Constant constantName="out" value="1"/>"#,
            r#"<Constant constantName="type" value="2"/>"#,
            r#"</InputSet></CustomAlgorithm></IncludeCondition>"#,
            r#"</ParameterRefEntry>"#,
        )
    );
    let m = compile(&hook_mission(&entries, "", "", ""));
    let idents: Vec<&str> = hook(&m, "X")
        .inputs
        .iter()
        .map(|i| i.ident.as_str())
        .collect();
    // x takes x, has_x and x_len, which C's struct has for it; out is
    // the C caller's parameter; type is reserved.
    assert_eq!(idents, ["x", "x_len2", "out2", "type_"]);
}

/// Entries O and P, each included when a CustomAlgorithm X of A says so:
/// two definitions alike in all but where they are.
const X_TWICE: &str = concat!(
    r#"<ParameterRefEntry parameterRef="A"/>"#,
    r#"<ParameterRefEntry parameterRef="O"><IncludeCondition>"#,
    r#"<CustomAlgorithm name="X"><InputSet>"#,
    r#"<InputParameterInstanceRef parameterRef="A"/>"#,
    r#"</InputSet></CustomAlgorithm></IncludeCondition>"#,
    r#"</ParameterRefEntry>"#,
    r#"<ParameterRefEntry parameterRef="P"><IncludeCondition>"#,
    r#"<CustomAlgorithm name="X"><InputSet>"#,
    r#"<InputParameterInstanceRef parameterRef="A"/>"#,
    r#"</InputSet></CustomAlgorithm></IncludeCondition>"#,
    r#"</ParameterRefEntry>"#,
);

#[test]
fn two_algorithms_of_one_name_share_one_function() {
    let m = compile(&hook_mission(X_TWICE, "", "", ""));
    assert_eq!(m.hooks.len(), 1);
    assert_eq!(hook(&m, "X").name, "X");
}

#[test]
fn two_algorithms_of_one_name_are_refused_on_request() {
    assert_rejected(
        &hook_mission(X_TWICE, "", "", ""),
        "algorithm-names:reject",
    );
}

#[test]
fn two_algorithms_of_one_name_given_other_inputs_are_refused() {
    // The second is given a constant k as well.
    let input = r#"<InputParameterInstanceRef parameterRef="A"/>"#;
    let at = X_TWICE.rfind(input).expect("the second's input") + input.len();
    let other = format!(
        r#"{}<Constant constantName="k" value="1"/>{}"#,
        &X_TWICE[..at],
        &X_TWICE[at..]
    );
    assert_unsupported(
        &hook_mission(&other, "", "", ""),
        "custom algorithm X is given inputs that differ",
    );
}

/// A CustomAlgorithm `name` in `/Sat` that sets `outputs` of O and P
/// from A.
///
/// # Arguments
///
/// * `name`    - The algorithm's name.
/// * `outputs` - How many outputs it has, 1 or 2.
///
/// # Returns
///
/// Its XML, for the AlgorithmSet.
fn custom_algorithm(name: &str, outputs: usize) -> String {
    let outs = ["O", "P"][..outputs]
        .iter()
        .map(|p| format!(r#"<OutputParameterRef parameterRef="{p}"/>"#))
        .collect::<String>();
    format!(
        r#"<CustomAlgorithm name="{name}"><InputSet>
        <InputParameterInstanceRef parameterRef="A"/></InputSet>
        <OutputSet>{outs}</OutputSet><TriggerSet>
        <OnContainerUpdateTrigger containerRef="C"/></TriggerSet>
        </CustomAlgorithm>"#
    )
}

#[test]
fn a_criterion_and_a_custom_algorithm_of_one_name_are_refused() {
    let text = hook_mission(X_TWICE, "", &custom_algorithm("X", 1), "");
    assert_unsupported(&text, "algorithm X is used as");
}

#[test]
fn algorithms_of_one_name_with_other_outputs_are_refused() {
    // Y in /Sat with one output, and in /Sat/Sub with two.
    let sub = format!(
        r#"<SpaceSystem name="Sub"><TelemetryMetaData><AlgorithmSet>{}
        </AlgorithmSet></TelemetryMetaData></SpaceSystem></SpaceSystem>"#,
        custom_algorithm("Y", 2)
            .replace(r#"Ref="O""#, r#"Ref="/Sat/O""#)
            .replace(r#"Ref="P""#, r#"Ref="/Sat/P""#)
            .replace(r#"Ref="A""#, r#"Ref="/Sat/A""#)
            .replace(r#"Ref="C""#, r#"Ref="/Sat/C""#)
    );
    let text = hook_mission(A, "", &custom_algorithm("Y", 1), "");
    let end = text.rfind("</SpaceSystem>").expect("a SpaceSystem");
    let text = format!("{}{sub}{}", &text[..end], &text[end + 14..]);
    let got = resolved(&text, "algorithm-scope:mission").unwrap_err();
    assert!(
        got.contains("algorithm Y gives 2 outputs here, and 1 where it is"),
        "{got}"
    );
}

/// Puts a SpaceSystem Sub in `/Sat` whose container D holds B when a
/// CustomAlgorithm `name` of A says so.
///
/// # Arguments
///
/// * `text` - A document from [`hook_mission`].
/// * `name` - The algorithm's name.
/// * `ext`  - The algorithm's ExternalAlgorithmSet, or nothing for none.
///
/// # Returns
///
/// The document.
fn with_sub(text: &str, name: &str, ext: &str) -> String {
    let sub = format!(
        r#"<SpaceSystem name="Sub"><TelemetryMetaData><ContainerSet>
        <SequenceContainer name="D"><EntryList>
        <ParameterRefEntry parameterRef="/Sat/A"/>
        <ParameterRefEntry parameterRef="/Sat/B"><IncludeCondition>
        <CustomAlgorithm name="{name}">{ext}<InputSet>
        <InputParameterInstanceRef parameterRef="/Sat/A"/></InputSet>
        </CustomAlgorithm></IncludeCondition></ParameterRefEntry>
        </EntryList></SequenceContainer></ContainerSet>
        </TelemetryMetaData></SpaceSystem></SpaceSystem>"#
    );
    let end = text.rfind("</SpaceSystem>").expect("a SpaceSystem");
    format!("{}{sub}{}", &text[..end], &text[end + 14..])
}

/// A document with a CustomAlgorithm X in `/Sat` and one in `/Sat/Sub`.
///
/// # Returns
///
/// The document.
fn x_in_two_space_systems() -> String {
    externals("X", "", "X", "")
}

#[test]
fn one_name_in_two_space_systems_is_refused_by_default() {
    // The default, and named.
    let got = try_compile(&x_in_two_space_systems())
        .expect_err("refused")
        .render(Spelling::CommandLine);
    assert!(got.contains("algorithm-scope:reject rejects it"), "{got}");
    assert!(got.contains("(ambiguous 16)"), "{got}");
    assert_rejected(&x_in_two_space_systems(), "algorithm-scope:reject");
}

#[test]
fn one_name_in_two_space_systems_is_one_algorithm_across_the_mission() {
    let m = compile_with(
        &[&x_in_two_space_systems()],
        &Options::resolving("algorithm-scope:mission"),
    );
    let names: Vec<&str> = m
        .hooks
        .iter()
        .map(|h| h.get(&m.recs).name.as_str())
        .collect();
    assert_eq!(names, ["X"]);
}

#[test]
fn one_name_in_two_space_systems_is_two_algorithms_on_request() {
    let m = compile_with(
        &[&x_in_two_space_systems()],
        &Options::resolving("algorithm-scope:space-system"),
    );
    let mut names: Vec<&str> = m
        .hooks
        .iter()
        .map(|h| h.get(&m.recs).name.as_str())
        .collect();
    names.sort();
    assert_eq!(names, ["/Sat/Sub/X", "/Sat/X"]);
}

/// An ExternalAlgorithmSet naming one implementation.
///
/// # Arguments
///
/// * `implementation` - Its implementationName.
///
/// # Returns
///
/// Its XML.
fn external(implementation: &str) -> String {
    format!(
        r#"<ExternalAlgorithmSet><ExternalAlgorithm
        implementationName="{implementation}" algorithmLocation="lib"/>
        </ExternalAlgorithmSet>"#
    )
}

/// A document with a CustomAlgorithm `first` in `/Sat` and `second` in
/// `/Sat/Sub`, with external algorithms `e1` and `e2`.
///
/// # Arguments
///
/// * `first`  - The first algorithm's name.
/// * `e1`     - Its ExternalAlgorithmSet, or nothing for none.
/// * `second` - The second's name.
/// * `e2`     - Its ExternalAlgorithmSet, or nothing for none.
///
/// # Returns
///
/// The document.
fn externals(first: &str, e1: &str, second: &str, e2: &str) -> String {
    let entries = format!(
        r#"{A}<ParameterRefEntry parameterRef="O"><IncludeCondition>
        <CustomAlgorithm name="{first}">{e1}<InputSet>
        <InputParameterInstanceRef parameterRef="A"/></InputSet>
        </CustomAlgorithm></IncludeCondition></ParameterRefEntry>"#
    );
    with_sub(&hook_mission(&entries, "", "", ""), second, e2)
}

#[test]
fn one_algorithm_with_other_external_algorithms_is_refused_by_default() {
    let text = externals("X", &external("a"), "X", &external("b"));
    let got = resolved(&text, "algorithm-scope:mission").unwrap_err();
    assert!(
        got.contains("external-algorithms:reject rejects it"),
        "{got}"
    );
    resolved(&text, "algorithm-scope:mission,external-algorithms:name")
        .expect("taken by name");
}

#[test]
fn one_external_algorithm_for_two_names_is_refused_by_default() {
    let text = externals("X", &external("a"), "Y", &external("a"));
    let got = resolved(&text, "algorithm-scope:mission").unwrap_err();
    assert!(
        got.contains("external-algorithms:reject rejects it"),
        "{got}"
    );
    let m = compile_with(
        &[&text],
        &Options::resolving("algorithm-scope:mission,external-algorithms:name"),
    );
    assert_eq!(m.hooks.len(), 2);
}

#[test]
fn external_algorithms_that_agree_are_taken() {
    let text = externals("X", &external("a"), "X", &external("a"));
    resolved(&text, "algorithm-scope:mission").expect("taken");
}

/// Builds telemetry whose parameter B is of type BT, which `bt` defines
/// after the type's name, A's type AT having `alarm`.
///
/// # Arguments
///
/// * `alarm` - The XML after AT's encoding.
/// * `bt`    - The XML of BT's attributes after its name, and contents.
///
/// # Returns
///
/// The XTCE document, with A and B in container C.
fn two_types(alarm: &str, bt: &str) -> String {
    let entries = format!("{A}{}", r#"<ParameterRefEntry parameterRef="B"/>"#);
    hook_mission(&entries, alarm, "", "")
        .replace(
            r#"<Parameter name="B" parameterTypeRef="U8"/>"#,
            r#"<Parameter name="B" parameterTypeRef="BT"/>"#,
        )
        .replace(
            "</ParameterTypeSet>",
            &format!(
                r#"<IntegerParameterType name="BT" {bt}</IntegerParameterType>
        </ParameterTypeSet>"#
            ),
        )
}

/// A DefaultAlarm whose CustomAlarm is algorithm L of A.
const ALARM_L: &str = concat!(
    r#"<DefaultAlarm><CustomAlarm><InputAlgorithm name="L">"#,
    r#"<InputSet><InputParameterInstanceRef parameterRef="A"/>"#,
    r#"</InputSet></InputAlgorithm></CustomAlarm></DefaultAlarm>"#,
);

#[test]
fn an_inherited_alarm_is_its_base_types_definition() {
    let text = two_types(ALARM_L, r#"baseType="AT">"#);
    let m = compile(&text);
    assert_eq!(hook(&m, "L").inputs.len(), 1);
}

/// Two types each with alarm L, which they don't inherit.
///
/// # Returns
///
/// The document.
fn alarm_in_two_types() -> String {
    let bt = format!(
        r#"signed="false"><IntegerDataEncoding sizeInBits="8"/>{ALARM_L}"#
    );
    two_types(ALARM_L, &bt)
}

#[test]
fn one_alarm_name_in_two_types_is_one_algorithm() {
    let m = compile(&alarm_in_two_types());
    assert_eq!(m.hooks.len(), 1);
    assert_eq!(hook(&m, "L").name, "L");
}

#[test]
fn one_alarm_name_in_two_types_is_refused_on_request() {
    let got =
        resolved(&alarm_in_two_types(), "algorithm-names:reject").unwrap_err();
    assert!(
        got.contains("algorithm L is defined again, as it is at type /Sat/"),
        "{got}"
    );
}

#[test]
fn one_algorithm_reached_twice_is_one_definition() {
    // A's type's alarm, for A and for B, a second parameter of the type.
    let alarm = concat!(
        r#"<DefaultAlarm><CustomAlarm><InputAlgorithm name="L">"#,
        r#"<InputSet><InputParameterInstanceRef parameterRef="A"/>"#,
        r#"</InputSet></InputAlgorithm></CustomAlarm></DefaultAlarm>"#,
    );
    let text = hook_mission(A, alarm, "", "").replace(
        r#"<Parameter name="B" parameterTypeRef="U8"/>"#,
        r#"<Parameter name="B" parameterTypeRef="AT"/>"#,
    );
    let entries = format!("{A}{}", r#"<ParameterRefEntry parameterRef="B"/>"#);
    let text = text.replace(A, &entries);
    let m = compile(&text);
    assert_eq!(hook(&m, "L").inputs.len(), 1);
}

#[test]
fn custom_alarm_inputs_of_every_kind_are_taken() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/custom-alarm/inputs.xtce");
    let text = std::fs::read_to_string(path).expect("the test document");
    let m = compile(&text);
    let absent = &hook(&m, "LevelAbsent").inputs;
    assert!(absent[0].optional, "{absent:?}");
    let text_in = &hook(&m, "LevelText").inputs;
    let kind = text_in[0].vtype.as_ref().map(|t| t.kind.as_str());
    assert_eq!(kind, Some("string"), "{text_in:?}");
    let constant = &hook(&m, "LevelConstant").inputs;
    assert_eq!(constant[0].name, "k");
    assert!(constant[0].vtype.is_none(), "{constant:?}");
    let many = &hook(&m, "LevelMany").inputs;
    assert_eq!(many.len(), 33);
    let idents: std::collections::HashSet<&str> =
        many.iter().map(|i| i.ident.as_str()).collect();
    assert_eq!(idents.len(), 33, "each input has its own name: {many:?}");
}

#[test]
fn a_checksum_and_a_criterion_of_one_name_are_refused() {
    // One name, two definitions: a criterion's CustomAlgorithm and a
    // checksum's InputAlgorithm (ambiguous 15).
    let enc = concat!(
        r#"<BinaryEncoding><ErrorDetectCorrect><Checksum name="custom" "#,
        r#"parameterRef="B"><InputAlgorithm name="Sum"/></Checksum>"#,
        r#"</ErrorDetectCorrect></BinaryEncoding>"#,
    );
    let entries = concat!(
        r#"<ParameterRefEntry parameterRef="A"/>"#,
        r#"<ParameterRefEntry parameterRef="B"><IncludeCondition>"#,
        r#"<CustomAlgorithm name="Sum"><InputSet>"#,
        r#"<InputParameterInstanceRef parameterRef="A"/>"#,
        r#"</InputSet></CustomAlgorithm></IncludeCondition>"#,
        r#"</ParameterRefEntry>"#,
    );
    assert_unsupported(
        &hook_mission(entries, "", "", enc),
        "algorithm Sum is used as a checksum, and also as a criterion",
    );
}
