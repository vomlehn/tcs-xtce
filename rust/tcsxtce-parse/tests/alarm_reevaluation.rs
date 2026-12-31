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
/// context alarm meets (contradictory 33, ambiguous 13, and incomplete 42,
/// as it has no DefaultAlarm), and more.
///
/// # Arguments
///
/// * `flags` - More `--resolve-open` values, or "".
///
/// # Returns
///
/// The options.
fn current(flags: &str) -> Options {
    let mut all = "range-form:outside,context-none-active:normal".to_string();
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

/// Builds the documents of the other-packet cases: unsigned bytes V,
/// whose type is `t`, and M, with no initialValue; container Both holds
/// M then V, Mode holds M alone and Value V alone, so that M comes in a
/// packet without V.
///
/// # Arguments
///
/// * `t`     - V's type's XML, named T.
/// * `props` - V's ParameterProperties' content, or "" for none.
///
/// # Returns
///
/// The document.
fn apart_doc(t: &str, props: &str) -> String {
    let v = if props.is_empty() {
        r#"<Parameter name="V" parameterTypeRef="T"/>"#.to_string()
    } else {
        format!(
            r#"<Parameter name="V" parameterTypeRef="T">
               <ParameterProperties>{props}</ParameterProperties>
               </Parameter>"#
        )
    };
    mission(
        &format!(
            r#"
        <ParameterTypeSet>{t}
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
        </ParameterTypeSet>
        <ParameterSet>{v}
          <Parameter name="M" parameterTypeRef="U8"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="Both"><EntryList>
            <ParameterRefEntry parameterRef="M"/>
            <ParameterRefEntry parameterRef="V"/></EntryList>
          </SequenceContainer>
          <SequenceContainer name="Mode"><EntryList>
            <ParameterRefEntry parameterRef="M"/></EntryList>
          </SequenceContainer>
          <SequenceContainer name="Value"><EntryList>
            <ParameterRefEntry parameterRef="V"/></EntryList>
          </SequenceContainer>
        </ContainerSet>"#
        ),
        "",
    )
}

/// V's type with a ContextAlarm raising warning, when M is 1, for V
/// above 10.
const CONTEXT_M: &str = r#"<IntegerParameterType name="T" signed="false">
    <IntegerDataEncoding sizeInBits="8"/>
    <ContextAlarmList><ContextAlarm>
    <StaticAlarmRanges rangeForm="outside">
    <WarningRange maxInclusive="10"/>
    </StaticAlarmRanges>
    <ContextMatch><Comparison parameterRef="M" value="1"/></ContextMatch>
    </ContextAlarm></ContextAlarmList></IntegerParameterType>"#;

/// V's type with no alarm.
const PLAIN_T: &str = r#"<IntegerParameterType name="T" signed="false">
    <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>"#;

/// V's ValidityCondition: M is 0.
const VALID_M: &str = r#"<ValidityCondition>
    <Comparison parameterRef="M" value="0"/></ValidityCondition>"#;

/// Reads a document for the run-time codec on this version's defaults.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - `--resolve-open` values.
///
/// # Returns
///
/// The mission.
///
/// # Errors
///
/// The text of why the document was refused.
fn read_current(
    text: &str,
    flags: &[&str],
) -> Result<tcsxtce_parse::dynxtce::Mission, String> {
    let r = Resolutions::parse(flags.iter().copied()).unwrap();
    tcsxtce_parse::dynxtce::Mission::read_from_with(
        tcsxtce_parse::dynxtce::numbered([text.as_bytes()]),
        &r,
    )
    .map_err(|e| e.to_string())
}

/// What one packet of a timeline gave V: its alarm level, and its
/// validity as committed to the current value table.
type Seen = (
    Option<tcsxtce_parse::dynxtce::AlarmLevel>,
    tcsxtce_parse::dynxtce::Validity,
);

/// Decodes packets in order with the current value table, judging each
/// packet's ValidityConditions and committing it, as a processor does.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `flags`   - `--resolve-open` values.
/// * `packets` - Each packet's container, in SpaceSystem Sat, and bytes.
///
/// # Returns
///
/// What each packet that holds V gave it, in order: every packet but
/// those of Mode.
fn timeline(
    text: &str,
    flags: &[&str],
    packets: &[(&str, &[u8])],
) -> Vec<Seen> {
    use tcsxtce_parse::dynxtce::{CvtLook, Time, Validity};
    let m = read_current(text, flags).unwrap_or_else(|e| panic!("{e}"));
    let cvt = m.cvt().unwrap();
    let v = m.parameter(m.top(), "/Sat/V").unwrap();
    let mut out = Vec::new();
    for (i, (name, bytes)) in packets.iter().enumerate() {
        let c = m.container(m.top(), &format!("/Sat/{name}")).unwrap();
        let mut s = m.scratch();
        m.unpack_with(c, bytes, &cvt.read().unwrap(), &mut s)
            .unwrap();
        m.judge(&mut s).unwrap();
        let mut level = None;
        m.alarms(&s, |n, _, l| {
            if n == "V" {
                level = l;
            }
        })
        .unwrap();
        let at = Time(i64::try_from(i).unwrap());
        cvt.commit(&s, at).unwrap();
        // Only Mode holds no V.
        if *name != "Mode" {
            let g = cvt.read().unwrap();
            let validity =
                g.entry(v).map_or(Validity::Unjudged, |e| e.validity);
            out.push((level, validity));
        }
    }
    out
}

/// The timeline of the suite's other-packet cases: M and V together,
/// then M alone, V alone, M alone and V alone; V is 15 each time.
const MODE_CHANGES: [(&str, &[u8]); 5] = [
    ("Both", &[1, 15]),
    ("Mode", &[2]),
    ("Value", &[15]),
    ("Mode", &[1]),
    ("Value", &[15]),
];

/// The other-packet timeline, M being 0 where [`MODE_CHANGES`] has 1 and
/// 1 where it has 2, for the ValidityCondition, which holds when M is 0.
const FLAG_CHANGES: [(&str, &[u8]); 5] = [
    ("Both", &[1, 5]),
    ("Mode", &[0]),
    ("Value", &[5]),
    ("Mode", &[1]),
    ("Value", &[5]),
];

#[test]
fn same_packet_judges_a_context_with_its_own_packets_values_alone() {
    use tcsxtce_parse::dynxtce::AlarmLevel::{Normal, Warning};
    let text = apart_doc(CONTEXT_M, "");
    let levels = |reading: &str| -> Vec<_> {
        let flags = [
            "alarm-reevaluation:same-packet",
            "range-form:outside",
            "context-none-active:normal",
            reading,
        ];
        timeline(&text, &flags, &MODE_CHANGES)
            .into_iter()
            .map(|s| s.0)
            .collect()
    };
    // V's alarm has no DefaultAlarm: where its context doesn't hold, its
    // level is normal (context-none-active:normal, incomplete 42).
    // Value holds no M, so V's samples there read M as having no value,
    // whatever the table holds: no-value-yet-context decides.
    assert_eq!(
        levels("no-value-yet-context:false"),
        [Some(Warning), Some(Normal), Some(Normal)]
    );
    assert_eq!(
        levels("no-value-yet-context:true"),
        [Some(Warning), Some(Warning), Some(Warning)]
    );
    assert_eq!(
        levels("no-value-yet-context:not-evaluated"),
        [Some(Warning), None, None]
    );
    // Under own-update the table's M is read.
    let flags = [
        "alarm-reevaluation:own-update",
        "range-form:outside",
        "context-none-active:normal",
        "no-value-yet-context:false",
    ];
    let got: Vec<_> = timeline(&text, &flags, &MODE_CHANGES)
        .into_iter()
        .map(|s| s.0)
        .collect();
    assert_eq!(got, [Some(Warning), Some(Normal), Some(Warning)]);
    // no-value-yet-context:reject, the default, refuses it under both.
    for reading in ["same-packet", "own-update"] {
        let flag = format!("alarm-reevaluation:{reading}");
        let why =
            read_current(&text, &[&flag, "range-form:outside"]).unwrap_err();
        assert!(why.contains("no-value-yet-context"), "{why}");
    }
}

#[test]
fn same_packet_judges_validity_with_its_own_packets_values_alone() {
    use tcsxtce_parse::dynxtce::Validity::{Invalid, Unjudged, Valid};
    let text = apart_doc(PLAIN_T, VALID_M);
    let validity = |flags: &[&str]| -> Vec<_> {
        timeline(&text, flags, &FLAG_CHANGES)
            .into_iter()
            .map(|s| s.1)
            .collect()
    };
    let same = "alarm-reevaluation:same-packet";
    assert_eq!(
        validity(&[same, "no-value-yet-validity:false"]),
        [Invalid, Invalid, Invalid]
    );
    assert_eq!(
        validity(&[same, "no-value-yet-validity:true"]),
        [Invalid, Valid, Valid]
    );
    assert_eq!(
        validity(&[same, "no-value-yet-validity:not-evaluated"]),
        [Invalid, Unjudged, Unjudged]
    );
    // Under own-update the table's M is read.
    assert_eq!(
        validity(&[
            "alarm-reevaluation:own-update",
            "no-value-yet-validity:false"
        ]),
        [Invalid, Valid, Invalid]
    );
    let why = read_current(&text, &[same]).unwrap_err();
    assert!(why.contains("no-value-yet-validity"), "{why}");
}

#[test]
fn reject_refuses_a_validity_condition_reading_another_packet() {
    let text = apart_doc(PLAIN_T, VALID_M);
    for nvy in ["reject", "not-evaluated", "false", "true"] {
        let flag = format!("no-value-yet-validity:{nvy}");
        let why = read_current(&text, &[&flag]).unwrap_err();
        assert!(why.contains("alarm-reevaluation:reject"), "{why}");
        assert!(
            why.contains("they read M, which comes in a packet"),
            "{why}"
        );
        assert!(why.contains("(incomplete 17)"), "{why}");
        assert!(why.contains("ValidityCondition"), "{why}");
    }
    // Where every packet holding M holds V too, it isn't refused.
    let together = text.replace(
        r#"<SequenceContainer name="Mode"><EntryList>
            <ParameterRefEntry parameterRef="M"/></EntryList>
          </SequenceContainer>"#,
        "",
    );
    assert_ne!(together, text);
    read_current(&together, &["no-value-yet-validity:false"]).unwrap();
}

#[test]
fn a_parameter_in_no_packet_never_reaches_alarm_reevaluation() {
    // V in no packet: its value is one set, or its initialValue, and its
    // ValidityCondition reads M, which packets Both and Mode hold. Both
    // keeps M alone, and Value is left with no entry. Being judged again
    // concerns a sample of V arriving in its packet, and V never comes in
    // one, so alarm-reevaluation is reached under no reading of
    // validity-without-packet, and none of its own readings refuses V's
    // condition (the user, 2026-12-27, Q-174-A, and 2026-12-31, Q-vwp-3).
    // Under validity-without-packet:reject, the default, V is refused
    // first (undefined 192); on-set and on-set-and-initial aren't built,
    // and so can't be given: never is the reading that reads the
    // document. M has no initialValue, which no-value-yet-validity
    // doesn't reach under never either (suite #202).
    let never = "validity-without-packet:never";
    let text = apart_doc(PLAIN_T, VALID_M)
        .replace(r#"<ParameterRefEntry parameterRef="V"/>"#, "");
    assert!(!text.contains(r#"Entry parameterRef="V""#), "{text}");
    for reading in ["reject", "own-update", "same-packet", "tcsxtce-0"] {
        let flag = format!("alarm-reevaluation:{reading}");
        for nvy in ["reject", "not-evaluated", "false", "true"] {
            let nvy = format!("no-value-yet-validity:{nvy}");
            read_current(&text, &[&flag, &nvy, never]).unwrap();
        }
        // --skip-unsupported has nothing to leave out.
        let mut opts = current(&format!("{flag},{never}"));
        opts.skip = true;
        try_compile_with(&[&text], &opts).unwrap();
    }
    let why = read_current(&text, &[]).unwrap_err();
    assert!(why.contains("validity-without-packet:reject"), "{why}");
}

#[test]
fn reject_still_refuses_a_held_condition_reading_another_packet() {
    // V back in packet Value, M in Mode without it: the condition of a
    // parameter a packet holds that reads a parameter of another packet
    // is still refused under alarm-reevaluation:reject, the default,
    // whatever the reading of validity-without-packet, which concerns
    // only parameters no container holds.
    let held = apart_doc(PLAIN_T, VALID_M);
    for vwp in ["reject", "never"] {
        let vwp = format!("validity-without-packet:{vwp}");
        let why = read_current(&held, &["no-value-yet-validity:false", &vwp])
            .unwrap_err();
        assert!(why.contains("alarm-reevaluation:reject"), "{why}");
        assert!(why.contains("(incomplete 17)"), "{why}");
    }
}
