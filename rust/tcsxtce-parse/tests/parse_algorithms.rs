//! Tests of the MathAlgorithms that packets evaluate, as the parser binds
//! them. Ported from the Python parser's
//! `python/tests/compiler/test_algorithms.py`.

mod xtce;

use tcsxtce_parse::model::Expr;
use xtce::{
    assert_invalid, assert_unsupported, compile, compile_skipping, first,
    mission, param_refs,
};

/// Builds telemetry for MathAlgorithm tests: U8 A and B, float output O,
/// container P holding `entries`, and MathAlgorithm M computing O from
/// `operands`.
///
/// # Arguments
///
/// * `operands` - The XML of M's MathOperation operands and operators.
/// * `triggers` - The XML inside M's TriggerSet.
/// * `entries`  - The names of the parameters in P, separated by spaces.
///
/// # Returns
///
/// The XTCE document.
fn algorithm_mission(operands: &str, triggers: &str, entries: &str) -> String {
    let refs = param_refs(entries.split_whitespace());
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <FloatParameterType name="F"><FloatDataEncoding sizeInBits="32"/>
          </FloatParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="A" parameterTypeRef="U8"/>
          <Parameter name="B" parameterTypeRef="U8"/>
          <Parameter name="O" parameterTypeRef="F"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P"><EntryList>{refs}</EntryList>
          </SequenceContainer>
        </ContainerSet>
        <AlgorithmSet><MathAlgorithm name="M">
          <MathOperation outputParameterRef="O">{operands}
          <TriggerSet>{triggers}</TriggerSet></MathOperation>
        </MathAlgorithm></AlgorithmSet>"#
        ),
        "",
    )
}

/// The operands and operator of A + B.
const SUM: &str = concat!(
    r#"<ParameterInstanceRefOperand parameterRef="A"/>"#,
    r#"<ParameterInstanceRefOperand parameterRef="B"/>"#,
    "<Operator>+</Operator>",
);

/// A trigger on A's update.
const ON_A: &str = r#"<OnParameterUpdateTrigger parameterRef="A"/>"#;

/// A trigger on P's update.
const ON_P: &str = r#"<OnContainerUpdateTrigger containerRef="P"/>"#;

#[test]
fn triggered_algorithms_are_bound() {
    for trigger in [ON_A, ON_P] {
        let m = compile(&algorithm_mission(SUM, trigger, "A B"));
        let n = first(&m);
        assert_eq!(n.algorithms.len(), 1, "{trigger}");
        let alg = &n.algorithms[0];
        assert_eq!(
            (alg.key.as_str(), alg.name.as_str()),
            ("/Sat/O", "o"),
            "{trigger}"
        );
        let Some(Expr::Op(op, args)) = &alg.expr else {
            panic!("{trigger}: not an operation: {:?}", alg.expr);
        };
        assert_eq!(op, "+", "{trigger}");
        let Expr::Value(v) = &args[0] else {
            panic!("{trigger}: not a value: {:?}", args[0]);
        };
        let local = v.get(&m.recs).local.expect("a bound value");
        assert_eq!(local.get(&m.recs).name, "A", "{trigger}");
    }
}

#[test]
fn untriggered_algorithms_are_left_out() {
    let m = compile(&algorithm_mission(
        SUM,
        concat!(
            r#"<OnParameterUpdateTrigger parameterRef="O"/>"#,
            r#"<OnPeriodicRateTrigger fireRateInSeconds="1"/>"#,
        ),
        "A B",
    ));
    let n = first(&m);
    assert!(n.algorithms.is_empty(), "{:?}", n.algorithms);
    assert!(n.dropped.is_empty(), "{:?}", n.dropped);
}

#[test]
fn dangling_triggers_are_refused() {
    // XTCE's schema says "no dangling name references" in a documentation
    // annotation, which never makes a document invalid: unsupported.
    let cases = [
        (
            r#"<OnParameterUpdateTrigger parameterRef="Nope"/>"#,
            "MathAlgorithm /Sat/M: its OnParameterUpdateTrigger: \
             unresolved parameter reference 'Nope' in /Sat",
        ),
        (
            r#"<OnContainerUpdateTrigger containerRef="Nope"/>"#,
            "MathAlgorithm /Sat/M: its OnContainerUpdateTrigger: \
             unresolved container reference 'Nope' in /Sat",
        ),
    ];
    for (trigger, why) in cases {
        let text = algorithm_mission(SUM, &format!("{ON_A}{trigger}"), "A B");
        assert_unsupported(&text, why);
    }
}

#[test]
fn issues_in_algorithms_are_refused() {
    let cases = [
        (
            "<ValueOperand>two</ValueOperand>",
            "ValueOperand 'two' is not a number",
        ),
        (
            "<ValueOperand>1</ValueOperand><Operator>+</Operator>",
            "has too few operands",
        ),
    ];
    for (operands, why) in cases {
        assert_invalid(&algorithm_mission(operands, ON_A, "A B"), why);
    }
    // Values left over are read as stack-result says (undefined 131).
    let two = "<ValueOperand>1</ValueOperand><ValueOperand>2</ValueOperand>";
    assert_unsupported(
        &algorithm_mission(two, ON_A, "A B"),
        "leaves 2 values on its stack",
    );
    let dangling = algorithm_mission(SUM, ON_A, "A B")
        .replace(r#"outputParameterRef="O""#, r#"outputParameterRef="Nope""#);
    assert_unsupported(&dangling, "unresolved parameter reference 'Nope'");
}

#[test]
fn algorithms_that_cannot_be_evaluated_are_skipped() {
    let cases = [
        (SUM, "A", "/Sat/B, which is not decoded before it"),
        (
            "<ThisParameterOperand/><ValueOperand>1</ValueOperand>\
             <Operator>+</Operator>",
            "A B",
            "ThisParameterOperand, the output's own earlier value",
        ),
    ];
    for (operands, entries, why) in cases {
        // Refused, or under skip_unsupported left out, saying why.
        let text = algorithm_mission(operands, ON_A, entries);
        assert_unsupported(&text, why);
        let m = compile_skipping(&text);
        let n = first(&m);
        assert!(n.algorithms.is_empty(), "{why}: {:?}", n.algorithms);
        assert_eq!(n.dropped.len(), 1, "{why}");
        assert!(
            n.dropped[0].message.contains(why),
            "{:?} does not say {why:?}",
            n.dropped[0]
        );
        assert!(m.skipped.iter().any(|s| s.contains(why)), "{why}");
    }
}
