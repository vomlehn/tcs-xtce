//! Tests of the MathAlgorithms that packets evaluate, as the parser binds
//! them. Ported from the Python parser's
//! `python/tests/compiler/test_algorithms.py`.

mod xtce;

use tcsxtce_parse::model::{Error, Expr};
use xtce::{
    compile, compile_skipping, first, mission, param_refs, try_compile,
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
    assert!(n.algorithm_notes.is_empty(), "{:?}", n.algorithm_notes);
}

#[test]
fn dangling_triggers_are_refused() {
    // XTCE: "no dangling name references".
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
        match try_compile(&text) {
            Err(Error::Unsupported(e)) => {
                assert!(e.contains(why), "{e:?} does not say {why:?}")
            }
            Err(e) => panic!("{trigger}: {}: {e}", e.class()),
            Ok(_) => panic!("{trigger}: compiled"),
        }
        // Skipping leaves the algorithm out, and says why.
        let m = compile_skipping(&text);
        assert!(first(&m).algorithms.is_empty(), "{trigger}");
        assert!(
            m.skipped.iter().any(|s| s == why),
            "{:?} does not hold {why:?}",
            m.skipped
        );
    }
}

#[test]
fn algorithms_that_cannot_be_evaluated_are_noted() {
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
        let m = compile(&algorithm_mission(operands, ON_A, entries));
        let n = first(&m);
        assert!(n.algorithms.is_empty(), "{why}: {:?}", n.algorithms);
        assert_eq!(n.algorithm_notes.len(), 1, "{why}");
        assert!(
            n.algorithm_notes[0].contains(why),
            "{:?} does not say {why:?}",
            n.algorithm_notes[0]
        );
    }
}
