//! Tests of `--resolve-open alarm-reevaluation` (incomplete 17): when an
//! alarm whose AlarmConditions or ContextMatch reads another parameter
//! is evaluated again, in the model every generated language is made
//! from and in the run-time codec.

mod xtce;

use tcsxtce_parse::model::Error;
use tcsxtce_parse::resolve::Resolutions;
use tcsxtce_parse::setting::Spelling;
use xtce::{
    assert_default_rejects, compile_with, mission, runtime, try_compile_with,
    Options,
};

/// Builds a mission whose U8 V has an alarm reading U8 W: container P
/// holds V and W, and, if `apart`, container Q holds W alone.
///
/// # Arguments
///
/// * `alarm` - V's type's alarm: its DefaultAlarm or ContextAlarmList.
/// * `apart` - Whether Q is there.
///
/// # Returns
///
/// The document.
fn doc(alarm: &str, apart: bool) -> String {
    let q = if apart {
        r#"<SequenceContainer name="Q"><EntryList>
        <ParameterRefEntry parameterRef="W"/></EntryList>
        </SequenceContainer>"#
    } else {
        ""
    };
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="T" signed="false">
          <IntegerDataEncoding sizeInBits="8"/>{alarm}
          </IntegerParameterType>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="V" parameterTypeRef="T"/>
          <Parameter name="W" parameterTypeRef="U8"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P"><EntryList>
            <ParameterRefEntry parameterRef="V"/>
            <ParameterRefEntry parameterRef="W"/></EntryList>
          </SequenceContainer>{q}
        </ContainerSet>"#
        ),
        "",
    )
}

/// A DefaultAlarm whose AlarmConditions raise warning when W is 1.
const CONDITIONS: &str = r#"<DefaultAlarm><AlarmConditions><WarningAlarm>
    <Comparison parameterRef="W" value="1"/></WarningAlarm>
    </AlarmConditions></DefaultAlarm>"#;

/// A ContextAlarm, when W is 1, raising critical for V above 10.
const CONTEXT: &str = r#"<ContextAlarmList><ContextAlarm>
    <StaticAlarmRanges rangeForm="outside">
    <CriticalRange maxInclusive="10"/>
    </StaticAlarmRanges>
    <ContextMatch><Comparison parameterRef="W" value="1"/></ContextMatch>
    </ContextAlarm></ContextAlarmList>"#;

/// This version's defaults, with the readings of the other issues the
/// context alarm meets (contradictory 33, ambiguous 13), and more.
///
/// # Arguments
///
/// * `flags` - More `--resolve-open` values, or "".
///
/// # Returns
///
/// The options.
fn current(flags: &str) -> Options {
    let mut all = "range-form:outside,alarm-bounds:bound-in-alarm".to_string();
    // An empty item is refused, so "" adds none.
    if !flags.is_empty() {
        all = format!("{all},{flags}");
    }
    Options::current(Box::leak(all.into_boxed_str()))
}

/// Decodes P with the run-time codec and gives V's alarm level.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - The `--resolve-open` value, on tcs-xtce 0's defaults.
/// * `data`  - P's packet: V, then W.
///
/// # Returns
///
/// The levels, as Debug text.
fn levels(text: &str, flags: &str, data: [u8; 2]) -> Vec<String> {
    let m = runtime(text, flags);
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, &data, &mut scratch).unwrap();
    let mut out = Vec::new();
    m.alarms(&scratch, |_, _, l| out.push(format!("{l:?}")))
        .unwrap();
    out
}

#[test]
fn an_alarm_reading_a_parameter_from_another_packet() {
    for (alarm, what) in [(CONDITIONS, "AlarmConditions"), (CONTEXT, "context")]
    {
        let text = doc(alarm, true);
        let why = match try_compile_with(&[&text], &current("")) {
            Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
            other => panic!("{what}: {:?}", other.err()),
        };
        assert!(
            why.contains("alarm-reevaluation:reject rejects it"),
            "{why}"
        );
        assert!(why.contains("they read W, which comes in a packet"));
        assert!(why.contains("(incomplete 17)"), "{why}");
        // Only the readings implemented are offered.
        assert!(why.contains("alarm-reevaluation:own-update"), "{why}");
        assert!(why.contains("alarm-reevaluation:same-packet"), "{why}");
        assert!(!why.contains("any-named"), "{why}");
        assert_default_rejects(&text, "alarm-reevaluation");
        for flags in [
            "alarm-reevaluation:own-update",
            "alarm-reevaluation:same-packet",
        ] {
            compile_with(&[&text], &current(flags));
        }
        // Where every packet holding W holds V too, every reading agrees.
        compile_with(&[&doc(alarm, false)], &current(""));
    }
    // The levels with P's own values, under both readings.
    let text = doc(CONDITIONS, true);
    for flags in ["", "alarm-reevaluation:own-update"] {
        assert_eq!(levels(&text, flags, [0, 1]), ["Some(Warning)"]);
        assert_eq!(levels(&text, flags, [0, 2]), ["Some(Normal)"]);
    }
    let text = doc(CONTEXT, true);
    assert_eq!(levels(&text, "", [20, 1]), ["Some(Critical)"]);
    assert_eq!(levels(&text, "", [20, 2]), ["Some(Normal)"]);
}

#[test]
fn any_named_is_not_implemented() {
    let e = Resolutions::parse(["alarm-reevaluation:any-named"]).unwrap_err();
    let m = e.render(Spelling::CommandLine);
    assert!(m.contains("is not implemented"), "{m}");
    assert!(m.contains("give alarm-reevaluation reject or own-update"));
}
