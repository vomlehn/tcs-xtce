//! Checks the readings of points XTCE leaves open about alarms that
//! `--resolve-open` chooses: how kinds of alarm combine (`alarm-kinds`),
//! minViolations and minConformance when the level changes
//! (`alarm-level-change`), the sign of a change alarm's change
//! (`change-sign`), which sample its percentage is of (`change-percent`)
//! and whether a string alarm's pattern matches the whole string
//! (`alarm-match`): each default refusal, and each other reading's effect
//! on the run-time codec.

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
fn change_alarms_follow_change_sign() {
    // Contradictory 27: the schema takes the change's absolute value, the
    // Element Description's examples the signed change.
    let rise = alarmed("", &change(r#"minInclusive="5""#));
    let both = r#"minInclusive="-5" maxInclusive="5""#;
    let symmetric = alarmed("", &change(both));
    assert_rejects(&rise, &symmetric, "change-sign:reject");
    let got = resolved(&rise, "change-sign:reject").unwrap_err();
    assert!(got.contains("isn't symmetric about zero"), "{got}");
    assert!(got.contains("(contradictory 27)"), "{got}");
    assert!(got.contains("signed, absolute"), "{got}");
    // A fall of 7 is in the range only as an absolute value.
    let signed = runtime(&rise, "change-sign:signed");
    let want = ["Some(Normal)", "Some(Normal)", "Some(Warning)"];
    assert_eq!(levels(&signed, &[10, 3, 20]), want);
    let absolute = runtime(&rise, "change-sign:absolute");
    let want = ["Some(Normal)", "Some(Warning)", "Some(Warning)"];
    assert_eq!(levels(&absolute, &[10, 3, 20]), want);
    // A symmetric range gives the same either way.
    for reading in ["change-sign:signed", "change-sign:absolute"] {
        let m = runtime(&symmetric, reading);
        let want = ["Some(Normal)", "Some(Normal)", "Some(Warning)"];
        assert_eq!(levels(&m, &[10, 30, 27]), want, "{reading}");
    }
    // Nothing says what the absolute value of a range with a negative
    // bound is, unless the range is symmetric about zero.
    let fall = alarmed("", &change(r#"maxInclusive="-5""#));
    let got = resolved(&fall, "change-sign:absolute").unwrap_err();
    assert!(got.contains("give change-sign:signed"), "{got}");
    assert!(got.contains("(contradictory 27)"), "{got}");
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
fn percentage_change_alarms_follow_change_percent() {
    // Ambiguous 28: nothing says which sample the percentage is of.
    let text = alarmed("", PERCENT_WARNING);
    let absolute = alarmed("", &change(r#"minInclusive="5""#));
    assert_rejects(&text, &absolute, "change-percent:reject");
    let got = resolved(&text, "change-percent:reject").unwrap_err();
    assert!(got.contains("percentageChange"), "{got}");
    assert!(got.contains("(ambiguous 28)"), "{got}");
    assert!(got.contains("of-earlier, of-later"), "{got}");
    // A rise from 10 to 14 is 40% of the earlier sample and 28.6% of the
    // later one; from 14 to 20, 42.9% and 30%.
    let earlier = runtime(&text, "change-percent:of-earlier");
    let want = ["Some(Normal)", "Some(Warning)", "Some(Warning)"];
    assert_eq!(levels(&earlier, &[10, 14, 20]), want);
    let later = runtime(&text, "change-percent:of-later");
    let want = ["Some(Normal)", "Some(Normal)", "Some(Normal)"];
    assert_eq!(levels(&later, &[10, 14, 20]), want);
    // A rise from 10 to 17 is 70% and 41%: in alarm under both.
    for m in [&earlier, &later] {
        let want = ["Some(Normal)", "Some(Warning)"];
        assert_eq!(levels(m, &[10, 17]), want);
    }
}

#[test]
fn a_percentage_of_a_sample_of_0_fails_the_monitor() {
    // Ambiguous 28: a change from 0 has no percentage under either
    // reading, and one to 0 none of the later sample; tcs-xtce 0 let it
    // raise nothing.
    let text = alarmed("", PERCENT_WARNING);
    for reading in ["change-percent:of-earlier", "change-percent:of-later"] {
        let m = runtime(&text, reading);
        let got = levels_or_error(&m, &[0, 5]);
        assert_eq!(got[0], "Some(Normal)", "{reading}");
        assert!(got[1].contains("the alarm of X can't be judged"), "{got:?}");
        assert!(got[1].contains("a sample it takes"), "{got:?}");
        assert!(got[1].contains("absoluteChange"), "{got:?}");
    }
    // A fall to 0 is -100% of the earlier sample, and nothing of the
    // later.
    let earlier = runtime(&text, "change-percent:of-earlier");
    let want = ["Some(Normal)", "Some(Normal)"];
    assert_eq!(levels_or_error(&earlier, &[5, 0]), want);
    let later = runtime(&text, "change-percent:of-later");
    let got = levels_or_error(&later, &[5, 0]);
    assert!(got[1].contains("can't be judged"), "{got:?}");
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
fn change_spans_above_1_follow_change_span() {
    // Contradictory 88: the schema compares each sample with the one
    // spanOfInterestInSamples before it, the Element Description judges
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
    assert_rejects(&two, &alarmed("", &span(1)), "change-span:reject");
    let got = resolved(&two, "change-span:reject").unwrap_err();
    assert!(got.contains("spanOfInterestInSamples of 2"), "{got}");
    assert!(got.contains("(contradictory 88)"), "{got}");
    assert!(got.contains("each-sample, alternate-samples"), "{got}");
    // The fourth sample, 21, is 1 from the second, 20: judged under
    // each-sample, but between the samples judged under alternate-samples.
    let samples = [10, 20, 10, 21, 40];
    let each = runtime(&two, "change-span:each-sample");
    let n = "Some(Normal)";
    let w = "Some(Warning)";
    assert_eq!(levels(&each, &samples), [n, n, w, w, n]);
    let alternate =
        runtime(&two, "change-span:alternate-samples,change-unjudged:normal");
    assert_eq!(levels(&alternate, &samples), [n, n, w, n, n]);
    let no_level = runtime(
        &two,
        "change-span:alternate-samples,change-too-few:no-level,\
         change-unjudged:no-level",
    );
    let got = levels(&no_level, &samples);
    assert_eq!(got, ["None", "None", w, "None", n]);
}

#[test]
fn samples_between_those_judged_follow_change_unjudged() {
    // Incomplete 19: under change-span:alternate-samples, XTCE doesn't say
    // what level a sample between those judged has. A change of 1 or less
    // either way is a warning, over a span of 2.
    let two = alarmed(
        "",
        r#"<ChangeAlarmRanges changeType="changePerSample"
             spanOfInterestInSamples="2" rangeForm="inside">
             <WarningRange minInclusive="-1" maxInclusive="1"/>
             </ChangeAlarmRanges>"#,
    );
    let alternate = "change-span:alternate-samples";
    // Only alternate-samples meets such a sample, so only it is refused.
    let each = "change-span:each-sample,change-too-few:normal,\
                change-unjudged:reject";
    assert_eq!(resolved(&two, each), Ok(()));
    let got = resolved(
        &two,
        "change-span:alternate-samples,change-too-few:normal,\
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
fn string_patterns_follow_alarm_match() {
    // Undefined 40: nothing says whether a matchPattern matches the whole
    // string or a part of it. They agree where the two automata take the
    // same strings, as [\s\S]* does, and differ on an anchored pattern:
    // a searched $ also matches before a newline that ends the string.
    let reject = "alarm-match:reject";
    assert_rejects(&patterned("ERR"), &patterned(r"[\s\S]*"), reject);
    for bad in ["^ERR", "ERR$", "^ERR.$", "(?i)ok"] {
        let got = resolved(&patterned(bad), reject).unwrap_err();
        assert!(got.contains("(undefined 40)"), "{bad}: {got}");
    }
    // whole: " ERR" and "ERR " don't match "ERR"; search: both do.
    let packets: [&[u8]; 3] = [b"ERR ", b" ERR", b"OK  "];
    let m = runtime(&patterned("ERR"), "alarm-match:whole");
    let want = ["Some(Normal)", "Some(Normal)", "Some(Normal)"];
    assert_eq!(string_levels(&m, &packets), want);
    let m = runtime(&patterned("ERR"), "alarm-match:search");
    let want = ["Some(Critical)", "Some(Critical)", "Some(Normal)"];
    assert_eq!(string_levels(&m, &packets), want);
}
