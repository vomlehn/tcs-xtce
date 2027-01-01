//! Checks the readings of points XTCE leaves open about alarms that
//! `--resolve-open` chooses: how kinds of alarm combine (`alarm-kinds`),
//! minViolations and minConformance when the level changes
//! (`alarm-level-change`), the sign of a change alarm's change
//! (`change-sign`), what a change alarm gives its first samples
//! (`change-too-few`), how it uses a span above 1
//! (`change-sample-span`) and what level the samples between those it
//! judges have (`change-unjudged`), what its percentage of an earlier
//! sample of 0 or below is (`percent-change-baseline-zero` and
//! `percent-change-baseline-negative`): each default refusal, and each
//! other reading's effect on the run-time codec; and that a string
//! alarm's pattern matches a part of the string, which the Element
//! Description settles.

mod xtce;

use tcsxtce_parse::dynxtce::Mission;
use tcsxtce_parse::setting::Spelling;
use xtce::{
    assert_rejected, assert_rejects, mission, resolved, runtime, try_compile,
    typed,
};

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

#[test]
fn ranges_that_dont_nest_take_the_most_severe_level() {
    // Undefined 45: a value in two levels' ranges is at the more severe,
    // as the Element Description says of nested ranges (4.3.2.3.7.2.1,
    // p. 4-58). Outside, warning below 20 or from 200, critical from 100:
    // the warning range isn't within the critical one.
    let text = alarmed(
        "",
        r#"<StaticAlarmRanges><WarningRange minExclusive="20"
             maxExclusive="200"/><CriticalRange minExclusive="0"
             maxExclusive="100"/></StaticAlarmRanges>"#,
    );
    let m = runtime(&text, "");
    let want = [
        "Some(Normal)",
        "Some(Warning)",
        "Some(Critical)",
        "Some(Critical)",
    ];
    assert_eq!(levels(&m, &[50, 10, 150, 250]), want);
}

/// ChangeAlarmRanges that raise critical on a rise of 5 or more from the
/// sample before.
const CHANGE_CRITICAL: &str = r#"<ChangeAlarmRanges
    changeType="changePerSample" spanOfInterestInSamples="1"
    rangeForm="inside"><CriticalRange minInclusive="5"/>
    </ChangeAlarmRanges>"#;

#[test]
fn ranges_of_two_kinds_follow_alarm_kinds() {
    // Undefined 41 covers ranges of different kinds on one alarm too.
    let text = alarmed("", &format!("{WARNING}{CHANGE_CRITICAL}"));
    let alone = alarmed("", CHANGE_CRITICAL);
    assert_rejects(&text, &alone, "alarm-kinds:reject");
    assert_eq!(
        resolved(&alarmed("", WARNING), "alarm-kinds:reject"),
        Ok(())
    );
    let got = resolved(&text, "alarm-kinds:reject").unwrap_err();
    assert!(
        got.contains("StaticAlarmRanges and ChangeAlarmRanges"),
        "{got}"
    );
    assert!(got.contains("(undefined 41)"), "{got}");
    // most-severe: the static warning, and the change's critical on the
    // rise from 5 to 12.
    let m = runtime(&text, "alarm-kinds:most-severe");
    let want = ["Some(Normal)", "Some(Critical)", "Some(Warning)"];
    assert_eq!(levels(&m, &[5, 12, 13]), want);
}

/// A warning range from 10 to 20 and a critical one from 15 to 20, inside.
const TWO_LEVELS: &str = r#"<StaticAlarmRanges rangeForm="inside">
    <WarningRange minInclusive="10" maxInclusive="20"/>
    <CriticalRange minInclusive="15" maxInclusive="20"/>
    </StaticAlarmRanges>"#;

#[test]
fn min_violations_with_two_levels_follow_alarm_level_change() {
    // Undefined 44: nothing says whether minViolations counts again when
    // the level changes.
    let text = alarmed(r#"minViolations="2""#, TWO_LEVELS);
    let one = alarmed(r#"minViolations="2""#, WARNING);
    assert_rejects(&text, &one, "alarm-level-change:reject");
    let each = alarmed(r#"minViolations="1""#, TWO_LEVELS);
    assert_eq!(resolved(&each, "alarm-level-change:reject"), Ok(()));
    let got = resolved(&text, "alarm-level-change:reject").unwrap_err();
    assert!(got.contains("minViolations 2"), "{got}");
    assert!(got.contains("(undefined 44)"), "{got}");
    // immediate: two samples raise warning; the next, at critical, raises
    // critical at once, and the next, at warning, sets warning again.
    let m = runtime(&text, "alarm-level-change:immediate");
    let want = [
        "Some(Normal)",
        "Some(Warning)",
        "Some(Critical)",
        "Some(Warning)",
    ];
    assert_eq!(levels(&m, &[12, 12, 17, 12]), want);
}

#[test]
fn min_conformance_with_two_levels_follows_alarm_level_change() {
    // Undefined 44: nor whether minConformance counts when the level goes
    // down to another level that isn't normal.
    let text = alarmed(r#"minConformance="2""#, TWO_LEVELS);
    let one = alarmed(r#"minConformance="2""#, WARNING);
    assert_rejects(&text, &one, "alarm-level-change:reject");
    let got = resolved(&text, "alarm-level-change:reject").unwrap_err();
    assert!(got.contains("minConformance 2"), "{got}");
    assert!(got.contains("to lower it"), "{got}");
    assert!(got.contains("(undefined 44)"), "{got}");
    // immediate: the sample at warning after critical lowers the level at
    // once; minConformance counts only on the way back to normal.
    let m = runtime(&text, "alarm-level-change:immediate");
    let want = [
        "Some(Critical)",
        "Some(Warning)",
        "Some(Warning)",
        "Some(Normal)",
    ];
    assert_eq!(levels(&m, &[17, 12, 5, 5]), want);
}

/// ChangeAlarmRanges on the change from the sample before, with a
/// warning range, inside.
///
/// # Arguments
///
/// * `bounds` - The WarningRange's attributes.
///
/// # Returns
///
/// The ranges.
fn change(bounds: &str) -> String {
    format!(
        r#"<ChangeAlarmRanges changeType="changePerSample"
             spanOfInterestInSamples="1" rangeForm="inside">
             <WarningRange {bounds}/></ChangeAlarmRanges>"#
    )
}

#[test]
fn change_alarms_compare_the_absolute_value() {
    // Contradictory 27: the schema takes the change's absolute value,
    // and the Element Description's examples use only ranges symmetric
    // about zero, so a ChangeAlarmRanges compares the absolute value
    // under every reading of change-sign, which reads only a time's
    // ChangePerSecondAlarmRanges.
    let rise = alarmed("", &change(r#"minInclusive="5""#));
    let both = r#"minInclusive="-5" maxInclusive="5""#;
    let symmetric = alarmed("", &change(both));
    // A fall of 7 is in the range as an absolute value.
    let want = ["Some(Normal)", "Some(Warning)", "Some(Warning)"];
    for reading in [
        "change-sign:reject",
        "change-sign:signed",
        "change-sign:absolute",
        "change-sign:tcsxtce-0",
    ] {
        let m = runtime(&rise, reading);
        assert_eq!(levels(&m, &[10, 3, 20]), want, "{reading}");
        let m = runtime(&symmetric, reading);
        let want = ["Some(Normal)", "Some(Normal)", "Some(Warning)"];
        assert_eq!(levels(&m, &[10, 30, 27]), want, "{reading}");
    }
    // Nothing says what the absolute value of a range with a negative
    // bound is, unless the range is symmetric about zero: refused under
    // every reading, with no reading offered.
    let fall = alarmed("", &change(r#"maxInclusive="-5""#));
    for reading in ["change-sign:signed", "change-sign:absolute"] {
        let got = resolved(&fall, reading).unwrap_err();
        assert!(got.contains("(contradictory 27)"), "{got}");
        assert!(got.contains("as the schema compares"), "{got}");
        assert!(!got.contains("change-sign:signed"), "{got}");
    }
}

/// A mission whose parameter X is a relative time, held as an 8-bit
/// unsigned integer of seconds, with a ChangePerSecondAlarmRanges of one
/// warning range, inside.
///
/// # Arguments
///
/// * `bounds` - The WarningRange's attributes.
///
/// # Returns
///
/// The document.
fn time_change(bounds: &str) -> String {
    typed(
        &format!(
            r#"<RelativeTimeParameterType name="T"><Encoding>
                 <IntegerDataEncoding sizeInBits="8"/></Encoding>
                 <DefaultAlarm><ChangePerSecondAlarmRanges
                 rangeForm="inside"><WarningRange {bounds}/>
                 </ChangePerSecondAlarmRanges></DefaultAlarm>
               </RelativeTimeParameterType>"#
        ),
        "T",
    )
}

#[test]
fn time_change_alarms_follow_change_sign() {
    // Contradictory 27, widened to a time's ChangePerSecondAlarmRanges
    // (the user, 2026-12-23, suite Q388), as the suite's
    // named-time-percent-change-baseline-negative has it: change-sign
    // reads them as it reads ChangeAlarmRanges.
    let rise = time_change(r#"minInclusive="5""#);
    let symmetric = time_change(r#"minInclusive="-5" maxInclusive="5""#);
    assert_rejects(&rise, &symmetric, "change-sign:reject");
    let got = resolved(&rise, "change-sign:reject").unwrap_err();
    assert!(got.contains("a ChangePerSecondAlarmRanges range"), "{got}");
    assert!(got.contains("(contradictory 27)"), "{got}");
    // A fall of 7 seconds a second is in the range only as an absolute
    // value.
    let signed = runtime(&rise, "change-sign:signed");
    let want = ["Some(Normal)", "Some(Normal)", "Some(Warning)"];
    assert_eq!(levels(&signed, &[10, 3, 20]), want);
    let absolute = runtime(&rise, "change-sign:absolute");
    let want = ["Some(Normal)", "Some(Warning)", "Some(Warning)"];
    assert_eq!(levels(&absolute, &[10, 3, 20]), want);
    // Nothing says what the absolute value of a range with a negative
    // bound is, unless the range is symmetric about zero.
    let asymmetric = time_change(r#"minInclusive="-200" maxInclusive="100""#);
    let got = resolved(&asymmetric, "change-sign:absolute").unwrap_err();
    assert!(got.contains("give change-sign:signed"), "{got}");
    resolved(&asymmetric, "change-sign:signed").unwrap();
}

/// ChangeAlarmRanges on the percentage change from the sample before,
/// with a warning range of a rise of 40% or more, inside.
const PERCENT_WARNING: &str = r#"<ChangeAlarmRanges
    changeType="changePerSample" changeBasis="percentageChange"
    spanOfInterestInSamples="1" rangeForm="inside">
    <WarningRange minInclusive="40"/></ChangeAlarmRanges>"#;

/// Gives X's alarm level in each of a run of packets, as
/// [`levels`] does, or the error the monitor gives for one.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `samples` - X's value in each packet, one a second.
///
/// # Returns
///
/// Each level, as text, or the error's kind and message.
fn levels_or_error(m: &Mission, samples: &[u8]) -> Vec<String> {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut monitor = m.monitor();
    let mut out = Vec::new();
    for (t, x) in samples.iter().enumerate() {
        let mut scratch = m.scratch();
        m.unpack(p, &[*x], &mut scratch).unwrap();
        let mut got = None;
        let r =
            m.monitor_alarms(&scratch, &mut monitor, t as f64, |_, _, l| {
                got = Some(format!("{l:?}"))
            });
        out.push(match r {
            Ok(()) => got.unwrap_or_default(),
            Err(e) => m.describe(&e),
        });
    }
    out
}

#[test]
fn a_percentage_change_is_of_the_earlier_sample() {
    // The change from Q to the later R is (R - Q) / Q: a rise from 10 to
    // 14 is 40%, from 14 to 20 42.9%; from 20 to 28, 40%.
    let m = runtime(&alarmed("", PERCENT_WARNING), "");
    let want = ["Some(Normal)", "Some(Warning)", "Some(Warning)"];
    assert_eq!(levels(&m, &[10, 14, 20]), want);
    let want = ["Some(Normal)", "Some(Warning)"];
    assert_eq!(levels(&m, &[20, 28]), want);
    // A rise from 20 to 27 is 35%: no warning.
    let want = ["Some(Normal)", "Some(Normal)"];
    assert_eq!(levels(&m, &[20, 27]), want);
}

#[test]
fn a_percentage_of_an_earlier_sample_of_0_fails_the_monitor() {
    // A change from 0 has no percentage; tcs-xtce 0 let it raise nothing.
    let m = runtime(&alarmed("", PERCENT_WARNING), "");
    let got = levels_or_error(&m, &[0, 5]);
    assert_eq!(got[0], "Some(Normal)");
    assert!(got[1].contains("the alarm of X can't be judged"), "{got:?}");
    assert!(got[1].contains("of the earlier sample"), "{got:?}");
    assert!(got[1].contains("absoluteChange"), "{got:?}");
    // A fall to 0 is -100% of the earlier sample, a warning as an
    // absolute value (contradictory 27).
    let want = ["Some(Normal)", "Some(Warning)"];
    assert_eq!(levels_or_error(&m, &[5, 0]), want);
}

#[test]
fn a_run_time_error_names_settings_as_its_caller_writes_them() {
    // The same error, described for each front end: the one setting in
    // force and the ones that relax it are spelled as that caller spells
    // them.
    let m = runtime(&alarmed("", PERCENT_WARNING), "");
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut monitor = m.monitor();
    let mut failure = None;
    for (t, x) in [0u8, 5].iter().enumerate() {
        let mut scratch = m.scratch();
        m.unpack(p, &[*x], &mut scratch).unwrap();
        if let Err(e) =
            m.monitor_alarms(&scratch, &mut monitor, t as f64, |_, _, _| {})
        {
            failure = Some(e);
        }
    }
    let e = failure.expect("a rise from 0 fails");
    let zero = "percent-change-baseline-zero:";
    for (spelling, want) in [
        (Spelling::Library, format!("Resolutions::parse([\"{zero}")),
        (Spelling::CommandLine, format!("--resolve-open {zero}")),
        (Spelling::C, format!("the resolve argument \"{zero}")),
        (Spelling::Python, format!("resolve_open=[\"{zero}")),
    ] {
        let got = m.describe_as(&e, spelling);
        assert!(got.contains(&format!("{want}error")), "{got}");
        assert!(got.contains(&format!("{want}no-alarm")), "{got}");
        for (other, mark) in [
            (Spelling::Library, "Resolutions::parse"),
            (Spelling::CommandLine, "--resolve-open"),
            (Spelling::C, "the resolve argument"),
            (Spelling::Python, "resolve_open="),
        ] {
            assert_eq!(
                got.contains(mark),
                other == spelling,
                "{spelling:?}: {got}"
            );
        }
    }
    assert_eq!(m.describe(&e), m.describe_as(&e, Spelling::Library));
}

/// A mission whose container P holds V and then W, 8-bit unsigned
/// integers: V's type has the alarm given, and W's [`WARNING`].
///
/// # Arguments
///
/// * `alarm` - V's type's alarm: its DefaultAlarm, then any
///             ContextAlarmList.
///
/// # Returns
///
/// The document.
fn v_then_w(alarm: &str) -> String {
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="T" signed="false">
          <IntegerDataEncoding sizeInBits="8"/>{alarm}
          </IntegerParameterType>
          <IntegerParameterType name="U" signed="false">
          <IntegerDataEncoding sizeInBits="8"/>
          <DefaultAlarm>{WARNING}</DefaultAlarm>
          </IntegerParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="V" parameterTypeRef="T"/>
          <Parameter name="W" parameterTypeRef="U"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P"><EntryList>
            <ParameterRefEntry parameterRef="V"/>
            <ParameterRefEntry parameterRef="W"/></EntryList>
          </SequenceContainer>
        </ContainerSet>"#
        ),
        "",
    )
}

/// What the monitor gives for one packet of [`v_then_w`]'s mission: each
/// value's name and level, and the error, if any, described.
type Judged = (Vec<String>, Option<String>);

/// Gives the alarm levels of V and W in each of a run of packets of
/// [`v_then_w`]'s mission, as a monitor that counts the earlier samples
/// sees them, and the error the monitor gives for each packet.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `packets` - V's and W's values in each packet, one a second.
///
/// # Returns
///
/// For each packet, each value's name and level, as text, and the
/// error's description, if any.
fn judged(m: &Mission, packets: &[[u8; 2]]) -> Vec<Judged> {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut monitor = m.monitor();
    let mut out = Vec::new();
    for (t, data) in packets.iter().enumerate() {
        let mut scratch = m.scratch();
        m.unpack(p, data, &mut scratch).unwrap();
        let mut got = Vec::new();
        let r =
            m.monitor_alarms(&scratch, &mut monitor, t as f64, |n, _, l| {
                got.push(format!("{n} {l:?}"))
            });
        out.push((got, r.err().map(|e| m.describe(&e))));
    }
    out
}

#[test]
fn a_value_that_cant_be_judged_leaves_the_others_judged() {
    // Q394: V's rise from 0 has no percentage. The monitor names V in
    // its error and gives V no level, but still judges W after it: 15 is
    // in W's warning range.
    let alarm = format!("<DefaultAlarm>{PERCENT_WARNING}</DefaultAlarm>");
    let m = runtime(&v_then_w(&alarm), "percent-change-baseline-zero:error");
    let got = judged(&m, &[[0, 15], [5, 15]]);
    assert_eq!(
        got[0],
        (
            vec!["V Some(Normal)".into(), "W Some(Warning)".into()],
            None
        )
    );
    assert_eq!(got[1].0, ["V None", "W Some(Warning)"]);
    let e = got[1].1.as_deref().expect("V's rise from 0 fails");
    assert!(e.contains("the alarm of V can't be judged"), "{e}");
}

#[test]
fn a_sample_that_cant_be_judged_is_recorded() {
    // Q404: V's sample of 5 can't be judged, but is recorded: the change
    // of the next, 7, is taken from it, a rise of 40%, a warning.
    let alarm = format!("<DefaultAlarm>{PERCENT_WARNING}</DefaultAlarm>");
    let m = runtime(&v_then_w(&alarm), "percent-change-baseline-zero:error");
    let got = judged(&m, &[[0, 0], [5, 0], [7, 0]]);
    let levels: Vec<&[String]> = got.iter().map(|g| &g.0[..]).collect();
    assert_eq!(
        levels,
        [
            ["V Some(Normal)", "W Some(Normal)"],
            ["V None", "W Some(Normal)"],
            ["V Some(Warning)", "W Some(Normal)"],
        ]
    );
    let errors: Vec<bool> = got.iter().map(|g| g.1.is_some()).collect();
    assert_eq!(errors, [false, true, false]);
}

#[test]
fn a_value_is_judged_again_once_the_0_leaves_the_window() {
    // Over a span of 2 samples, 6's change is taken from the 0 two
    // before it and can't be judged; 8's is taken from 5, the 0 having
    // left the window, as 6 was recorded: a rise of 60%, a warning.
    let span2 = PERCENT_WARNING.replace(
        r#"spanOfInterestInSamples="1""#,
        r#"spanOfInterestInSamples="2""#,
    );
    assert_ne!(span2, PERCENT_WARNING);
    let alarm = format!("<DefaultAlarm>{span2}</DefaultAlarm>");
    let m = runtime(
        &v_then_w(&alarm),
        "percent-change-baseline-zero:error,change-sample-span:total,\
         change-too-few:normal",
    );
    let got = judged(&m, &[[0, 0], [5, 0], [6, 0], [8, 0]]);
    let levels: Vec<&str> = got.iter().map(|g| g.0[0].as_str()).collect();
    assert_eq!(
        levels,
        [
            "V Some(Normal)",
            "V Some(Normal)",
            "V None",
            "V Some(Warning)"
        ]
    );
    let errors: Vec<bool> = got.iter().map(|g| g.1.is_some()).collect();
    assert_eq!(errors, [false, false, true, false]);
}

#[test]
fn a_sample_that_cant_be_judged_isnt_counted() {
    // Q404: V's warning range, 10 to 20, needs two samples in a row in
    // it.
    // When W is 1, V's change from the sample before is judged too, as a
    // percentage of it. V's 15 after a 0, when W is 1, is in the warning
    // range but can't be judged, so isn't counted: the next 15, when W is
    // 0, is the first sample in alarm counted, and raises nothing. Had
    // the first 15 been counted, it would raise the warning.
    let alarm = format!(
        r#"<DefaultAlarm minViolations="2">{WARNING}</DefaultAlarm>
        <ContextAlarmList><ContextAlarm minViolations="2">
        {WARNING}{PERCENT_WARNING}
        <ContextMatch><Comparison parameterRef="W" value="1"/>
        </ContextMatch></ContextAlarm></ContextAlarmList>"#
    );
    let m = runtime(&v_then_w(&alarm), "percent-change-baseline-zero:error");
    let got = judged(&m, &[[5, 0], [0, 0], [15, 1], [15, 0]]);
    let levels: Vec<&str> = got.iter().map(|g| g.0[0].as_str()).collect();
    assert_eq!(
        levels,
        [
            "V Some(Normal)",
            "V Some(Normal)",
            "V None",
            "V Some(Normal)"
        ]
    );
    let errors: Vec<bool> = got.iter().map(|g| g.1.is_some()).collect();
    assert_eq!(errors, [false, false, true, false]);
    // Without the sample that can't be judged, the second 15 in a row is
    // counted and raises the warning.
    let got = judged(&m, &[[5, 0], [0, 0], [15, 0], [15, 0]]);
    assert_eq!(got[3].0[0], "V Some(Warning)");
}

/// A mission whose parameter X is an 8-bit signed integer whose change,
/// as a percentage of the earlier sample, is a warning on a rise of 40% or
/// more.
///
/// # Returns
///
/// The document.
fn signed_percent() -> String {
    typed(
        &format!(
            r#"<IntegerParameterType name="A" signed="true">
                 <IntegerDataEncoding sizeInBits="8"
                     encoding="twosComplement"/>
                 <DefaultAlarm>{PERCENT_WARNING}</DefaultAlarm>
               </IntegerParameterType>"#
        ),
        "A",
    )
}

/// Bytes of signed values, as a packet holds them.
///
/// # Arguments
///
/// * `values` - The values.
///
/// # Returns
///
/// Their bytes, in two's complement.
fn bytes(values: &[i8]) -> Vec<u8> {
    values.iter().map(|v| *v as u8).collect()
}

#[test]
fn a_percentage_of_an_earlier_sample_of_0_or_below_follows_its_settings() {
    // Incomplete 22: XTCE doesn't say what a percentage of 0 is, nor
    // whether a negative sample's sign is kept. The default of the first
    // refuses any percentage change, and tcsxtce-0 takes error and
    // absolute. The second is never reached: the ranges compare the
    // percentage's absolute value (contradictory 27), which the sign
    // doesn't change, so its reject refuses nothing.
    let text = signed_percent();
    // The same change, absolute, relies on neither.
    let absolute = alarmed(
        "",
        &PERCENT_WARNING.replace(r#" changeBasis="percentageChange""#, ""),
    );
    assert_ne!(absolute, alarmed("", PERCENT_WARNING));
    let reject = "percent-change-baseline-zero:reject";
    assert_rejects(&text, &absolute, reject);
    let got = resolved(&text, reject).unwrap_err();
    assert!(got.contains("(incomplete 22)"), "{got}");
    let negative = "percent-change-baseline-zero:error,\
                    percent-change-baseline-negative:reject";
    assert_eq!(resolved(&text, negative), Ok(()));
    let read = |zero: &str, negative: &str| {
        format!(
            "percent-change-baseline-zero:{zero},\
             percent-change-baseline-negative:{negative}"
        )
    };
    // error: a rise from 0 fails; absolute: -10 to -5 is a rise of 50%.
    let m = runtime(&text, &read("error", "absolute"));
    let got = levels_or_error(&m, &bytes(&[0, 5]));
    assert!(got[1].contains("the alarm of X can't be judged"), "{got:?}");
    let want = ["Some(Normal)", "Some(Warning)"];
    assert_eq!(levels_or_error(&m, &bytes(&[-10, -5])), want);
    // no-alarm: nothing from 0; signed: -10 to -5 is -50%, a warning as
    // an absolute value, as 5 to 0, -100%, is.
    let (n, w) = ("Some(Normal)", "Some(Warning)");
    let m = runtime(&text, &read("no-alarm", "signed"));
    let got = levels_or_error(&m, &bytes(&[0, 5, 0, 0, -10, -5]));
    assert_eq!(got, [n, n, w, n, n, w]);
    // infinite: 0 to 5 is an infinite rise, and 0 to -10 an infinite
    // fall, a warning as an absolute value; 0 to 0 no change.
    let m = runtime(&text, &read("infinite", "absolute"));
    let got = levels_or_error(&m, &bytes(&[0, 5, 0, 0, -10, -5]));
    assert_eq!(got, [n, w, w, n, w, w]);
}

#[test]
fn change_alarms_before_enough_samples_follow_change_too_few() {
    // Incomplete 18: the schema waits for the samples a change is taken
    // over, but doesn't say what the level is until then. A change of 5
    // or less either way is a warning.
    let both = r#"minInclusive="-5" maxInclusive="5""#;
    let text = alarmed("", &change(both));
    assert_rejects(&text, &alarmed("", WARNING), "change-too-few:reject");
    let got = resolved(&text, "change-too-few:reject").unwrap_err();
    assert!(got.contains("its ChangeAlarmRanges can't judge"), "{got}");
    assert!(got.contains("(incomplete 18)"), "{got}");
    assert!(got.contains("normal, no-level"), "{got}");
    let normal = runtime(&text, "change-too-few:normal");
    let want = ["Some(Normal)", "Some(Warning)", "Some(Normal)"];
    assert_eq!(levels(&normal, &[10, 12, 30]), want);
    // The first sample has no level, but is recorded: the second's change
    // is taken from it.
    let no_level = runtime(&text, "change-too-few:no-level");
    let want = ["None", "Some(Warning)", "Some(Normal)"];
    assert_eq!(levels(&no_level, &[10, 12, 30]), want);
    // Nor is it counted: under minViolations="2", a first sample of 10,
    // in the static warning range, and a second of 12 raise the warning
    // under normal, as both are in alarm, but not under no-level.
    let static_too = format!("{WARNING}{}", change(r#"minInclusive="100""#));
    let counted = alarmed(r#"minViolations="2""#, &static_too);
    let normal = runtime(&counted, "change-too-few:normal");
    let want = ["Some(Normal)", "Some(Warning)"];
    assert_eq!(levels(&normal, &[10, 12]), want);
    let no_level = runtime(&counted, "change-too-few:no-level");
    let want = ["None", "Some(Normal)"];
    assert_eq!(levels(&no_level, &[10, 12]), want);
}

#[test]
fn change_spans_above_1_follow_change_sample_span() {
    // Contradictory 88: the schema takes the change over
    // spanOfInterestInSamples samples, the Element Description judges
    // only one sample in every that many. A change of 1 or less either
    // way is a warning.
    let span = |n: u32| {
        format!(
            r#"<ChangeAlarmRanges changeType="changePerSample"
                 spanOfInterestInSamples="{n}" rangeForm="inside">
                 <WarningRange minInclusive="-1" maxInclusive="1"/>
                 </ChangeAlarmRanges>"#
        )
    };
    let two = alarmed("", &span(2));
    let one = alarmed("", &span(1));
    assert_rejects(&two, &one, "change-sample-span:reject");
    let got = resolved(&two, "change-sample-span:reject").unwrap_err();
    assert!(got.contains("spanOfInterestInSamples of 2"), "{got}");
    assert!(got.contains("(contradictory 88)"), "{got}");
    assert!(got.contains("total, per-sample, decimate"), "{got}");
    // The fourth sample, 21, is 1 from the second, 20: judged under
    // total, but between the samples judged under decimate. The fifth,
    // 12, is 2 from the third, 10: 1 a sample under per-sample.
    let samples = [10, 20, 10, 21, 12];
    let total = runtime(&two, "change-sample-span:total");
    let n = "Some(Normal)";
    let w = "Some(Warning)";
    assert_eq!(levels(&total, &samples), [n, n, w, w, n]);
    let per_sample = runtime(&two, "change-sample-span:per-sample");
    assert_eq!(levels(&per_sample, &samples), [n, n, w, w, w]);
    // tcs-xtce 0 took the whole change.
    let old = runtime(&two, "");
    assert_eq!(levels(&old, &samples), [n, n, w, w, n]);
    let decimate =
        runtime(&two, "change-sample-span:decimate,change-unjudged:normal");
    assert_eq!(levels(&decimate, &samples), [n, n, w, n, n]);
    let no_level = runtime(
        &two,
        "change-sample-span:decimate,change-too-few:no-level,\
         change-unjudged:no-level",
    );
    let got = levels(&no_level, &samples);
    assert_eq!(got, ["None", "None", w, "None", n]);
}

#[test]
fn samples_between_those_judged_follow_change_unjudged() {
    // Incomplete 19: under change-sample-span:decimate, XTCE doesn't say
    // what level a sample between those judged has. A change of 1 or less
    // either way is a warning, over a span of 2.
    let two = alarmed(
        "",
        r#"<ChangeAlarmRanges changeType="changePerSample"
             spanOfInterestInSamples="2" rangeForm="inside">
             <WarningRange minInclusive="-1" maxInclusive="1"/>
             </ChangeAlarmRanges>"#,
    );
    let alternate = "change-sample-span:decimate";
    // Only decimate meets such a sample, so only it is refused.
    for flags in [
        "change-sample-span:total,change-too-few:normal,\
         change-unjudged:reject",
        "change-sample-span:per-sample,change-too-few:normal,\
         change-unjudged:reject",
    ] {
        assert_eq!(resolved(&two, flags), Ok(()), "{flags}");
    }
    let got = resolved(
        &two,
        "change-sample-span:decimate,change-too-few:normal,\
         change-unjudged:reject",
    )
    .unwrap_err();
    assert!(got.contains("change-unjudged:reject rejects it"), "{got}");
    assert!(got.contains("only one sample in every 2"), "{got}");
    assert!(got.contains("(incomplete 19)"), "{got}");
    assert!(got.contains("normal, no-level, carry-previous"), "{got}");
    // The third sample, 10, is judged against the first, 10: a warning.
    // The fourth, 30, falls between those judged; the fifth, 40, is
    // judged against the third.
    let samples = [10, 20, 10, 30, 40];
    let (n, w) = ("Some(Normal)", "Some(Warning)");
    let with = |reading: &str| {
        runtime(&two, &format!("{alternate},change-unjudged:{reading}"))
    };
    assert_eq!(levels(&with("normal"), &samples), [n, n, w, n, n]);
    assert_eq!(levels(&with("no-level"), &samples), [n, n, w, "None", n]);
    // The fourth keeps the third's warning, though it isn't judged.
    let carry = with("carry-previous");
    assert_eq!(levels(&carry, &samples), [n, n, w, w, n]);
    // Nor is it counted: under minConformance="2", the fifth sample is
    // the first in a run of normal samples, so the warning stays when the
    // fourth wasn't counted, as it would go had the fourth been normal.
    let counted = alarmed(
        r#"minConformance="2""#,
        r#"<ChangeAlarmRanges changeType="changePerSample"
             spanOfInterestInSamples="2" rangeForm="inside">
             <WarningRange minInclusive="-1" maxInclusive="1"/>
             </ChangeAlarmRanges>"#,
    );
    let flags = format!("{alternate},change-unjudged:carry-previous");
    let carry = runtime(&counted, &flags);
    assert_eq!(levels(&carry, &samples), [n, n, w, w, w]);
    let flags = format!("{alternate},change-unjudged:normal");
    let normal = runtime(&counted, &flags);
    assert_eq!(levels(&normal, &samples), [n, n, w, w, n]);
}

/// A mission whose parameter X is a string of 4 bytes with a critical
/// string alarm.
///
/// # Arguments
///
/// * `pattern` - The alarm's matchPattern.
///
/// # Returns
///
/// The document.
fn patterned(pattern: &str) -> String {
    typed(
        &format!(
            r#"<StringParameterType name="ST"><StringDataEncoding>
                 <SizeInBits><Fixed><FixedValue>32</FixedValue></Fixed>
                 </SizeInBits></StringDataEncoding>
               <DefaultAlarm><StringAlarmList><StringAlarm
                 alarmLevel="critical" matchPattern="{pattern}"/>
               </StringAlarmList></DefaultAlarm></StringParameterType>"#
        ),
        "ST",
    )
}

/// Gives X's alarm level in each of some packets.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `packets` - The packets.
///
/// # Returns
///
/// Each level, as text.
fn string_levels(m: &Mission, packets: &[&[u8]]) -> Vec<String> {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut out = Vec::new();
    for data in packets {
        let mut scratch = m.scratch();
        m.unpack(p, data, &mut scratch).unwrap();
        m.alarms(&scratch, |_, _, l| out.push(format!("{l:?}")))
            .unwrap();
    }
    out
}

#[test]
fn string_patterns_match_a_part_of_the_string() {
    // Undefined 40: the Element Description's example (4.3.2.4.2.9.4,
    // p. 4-74) raises a critical alarm on "SHIELDS DOWN TO" in a string
    // that starts with "REDALERT", so a pattern may match a part of the
    // string, with no option: " ERR" and "ERR " match "ERR", and a
    // pattern that matches in part and not as a whole isn't refused.
    let packets: [&[u8]; 3] = [b"ERR ", b" ERR", b"OK  "];
    let m = runtime(&patterned("ERR"), "");
    let want = ["Some(Critical)", "Some(Critical)", "Some(Normal)"];
    assert_eq!(string_levels(&m, &packets), want);
    // ^ and $ anchor it, $ also before a newline that ends the string.
    let packets: [&[u8]; 4] = [b"ERR ", b" ERR", b"XERR", b"ER\n "];
    let m = runtime(&patterned("^ERR"), "");
    let want = [
        "Some(Critical)",
        "Some(Normal)",
        "Some(Normal)",
        "Some(Normal)",
    ];
    assert_eq!(string_levels(&m, &packets), want);
    let m = runtime(&patterned("ERR$"), "");
    let want = [
        "Some(Normal)",
        "Some(Critical)",
        "Some(Critical)",
        "Some(Normal)",
    ];
    assert_eq!(string_levels(&m, &packets), want);
    // By default, too, and the old option is gone.
    try_compile(&patterned("^ERR")).unwrap();
    // The issue is gone, and its readings with it.
    let got = tcsxtce_parse::resolve::Resolutions::parse(["alarm-match:whole"])
        .unwrap_err()
        .render(tcsxtce_parse::setting::Spelling::CommandLine);
    assert!(got.contains("no issue 'alarm-match'"), "{got}");
}

/// ChangeAlarmRanges of a change per sample of the inside form: a warning
/// for a change from -5 to 5 and a critical one for a change from -1 to 1,
/// so that each more severe range lies within the less severe one.
const CHANGE_INSIDE: &str = r#"<ChangeAlarmRanges
    changeType="changePerSample" rangeForm="inside">
    <WarningRange minInclusive="-5" maxInclusive="5"/>
    <CriticalRange minInclusive="-1" maxInclusive="1"/>
    </ChangeAlarmRanges>"#;

#[test]
fn inside_change_ranges_nest_as_static_ones_do() {
    // Incomplete 29: the schema's order of a change alarm's ranges is the
    // outside form's; inside ranges nest as AlarmRangesType says, with no
    // option. A change of 0 is critical, 3 a warning, 10 normal.
    let two = alarmed("", CHANGE_INSIDE);
    let m = runtime(&two, "");
    let want = ["Some(Normal)", "Some(Critical)", "Some(Warning)", n()];
    assert_eq!(levels(&m, &[10, 10, 13, 23]), want);
    let e = tcsxtce_parse::resolve::Resolutions::parse([
        "change-inside-order:outside-only",
    ])
    .unwrap_err();
    assert!(
        e.to_string().contains("no issue 'change-inside-order'"),
        "{e}"
    );
}

/// The level text of a normal sample.
///
/// # Returns
///
/// `Some(Normal)`.
fn n() -> &'static str {
    "Some(Normal)"
}

#[test]
fn a_change_per_second_over_seconds_follows_change_seconds_span() {
    // Incomplete 30: which earlier sample, and whether the change is
    // divided by the span, are open.
    let span = |s: &str| {
        format!(
            r#"<ChangeAlarmRanges changeType="changePerSecond"
                 spanOfInterestInSeconds="{s}" rangeForm="inside">
                 <WarningRange minInclusive="-1" maxInclusive="1"/>
                 </ChangeAlarmRanges>"#
        )
    };
    let given = alarmed("", &span("2"));
    let zero = alarmed("", &span("0"));
    // Its 1 is refused too: which earlier sample is open for every span.
    assert_rejected(&alarmed("", &span("1")), "change-seconds-span:reject");
    let got = resolved(&given, "change-seconds-span:reject").unwrap_err();
    assert!(
        got.contains("spanOfInterestInSeconds other than 0"),
        "{got}"
    );
    assert!(got.contains("(incomplete 30)"), "{got}");
    assert!(
        got.contains("change-seconds-span:reject rejects it"),
        "{got}"
    );
    // A span of 0, the default, is read as before.
    assert_eq!(resolved(&zero, "change-seconds-span:reject"), Ok(()));
    // per-second isn't built.
    let e = tcsxtce_parse::resolve::Resolutions::parse([
        "change-seconds-span:per-second",
    ])
    .err()
    .unwrap()
    .to_string();
    assert!(e.contains("is not implemented"), "{e}");
    // A change per sample with a span in seconds stays unsupported.
    let per_sample =
        alarmed("", &span("2").replace("changePerSecond", "changePerSample"));
    let got = resolved(&per_sample, "change-seconds-span:reject").unwrap_err();
    assert!(got.contains("change per sample with a spanOf"), "{got}");
}
