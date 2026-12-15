//! Checks the readings of points XTCE leaves open about alarms that
//! `--resolve-open` chooses: how kinds of alarm combine (`alarm-kinds`):
//! each default refusal, and each other reading's effect on the run-time
//! codec.

mod xtce;

use tcsxtce_parse::dynxtce::Mission;
use xtce::{assert_rejects, resolved, runtime, typed};

/// A mission whose parameter X is an 8-bit unsigned integer with a
/// DefaultAlarm.
///
/// # Arguments
///
/// * `attrs` - The DefaultAlarm's attributes.
/// * `alarm` - Its content.
///
/// # Returns
///
/// The document.
fn alarmed(attrs: &str, alarm: &str) -> String {
    typed(
        &format!(
            r#"<IntegerParameterType name="A" signed="false">
                 <IntegerDataEncoding sizeInBits="8"/>
                 <DefaultAlarm {attrs}>{alarm}</DefaultAlarm>
               </IntegerParameterType>"#
        ),
        "A",
    )
}

/// AlarmConditions that raise critical when X is 15.
const CONDITIONS: &str = r#"<AlarmConditions><CriticalAlarm>
    <Comparison parameterRef="X" value="15"/></CriticalAlarm>
    </AlarmConditions>"#;

/// A warning range from 10 to 20, inside.
const WARNING: &str = r#"<StaticAlarmRanges rangeForm="inside">
    <WarningRange minInclusive="10" maxInclusive="20"/>
    </StaticAlarmRanges>"#;

/// Gives X's alarm level in each of a run of packets, as a monitor that
/// counts the earlier samples sees it.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `samples` - X's value in each packet, one a second.
///
/// # Returns
///
/// Each level, as text.
fn levels(m: &Mission, samples: &[u8]) -> Vec<String> {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut monitor = m.monitor();
    let mut out = Vec::new();
    for (t, x) in samples.iter().enumerate() {
        let mut scratch = m.scratch();
        m.unpack(p, &[*x], &mut scratch).unwrap();
        m.monitor_alarms(&scratch, &mut monitor, t as f64, |_, _, l| {
            out.push(format!("{l:?}"))
        })
        .unwrap();
    }
    out
}

#[test]
fn ranges_with_alarm_conditions_follow_alarm_kinds() {
    // Undefined 41: nothing says how the kinds of an alarm combine.
    let text = alarmed("", &format!("{CONDITIONS}{WARNING}"));
    let alone = alarmed("", CONDITIONS);
    assert_rejects(&text, &alone, "alarm-kinds:reject");
    assert_eq!(
        resolved(&alarmed("", WARNING), "alarm-kinds:reject"),
        Ok(())
    );
    let got = resolved(&text, "alarm-kinds:reject").unwrap_err();
    assert!(got.contains("also AlarmConditions"), "{got}");
    assert!(got.contains("(undefined 41)"), "{got}");
    // most-severe: the conditions' critical outranks the range's warning,
    // which still raises what the conditions don't.
    let m = runtime(&text, "alarm-kinds:most-severe");
    let want = ["Some(Normal)", "Some(Warning)", "Some(Critical)"];
    assert_eq!(levels(&m, &[5, 12, 15]), want);
}
