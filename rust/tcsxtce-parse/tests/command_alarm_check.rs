//! `--resolve-open command-alarm-check` (undefined 153): whether the alarm
//! of a value of a parameter type a CommandMetaData defines is checked
//! when the value is set, by a ParameterToSet or by the program in a store
//! to pack it, rather than decoded. Refused by default; checked each time
//! it is set under `on-set`, which `set_alarms` and each ParameterToSet's
//! `check_alarm` report; checked only on decoding under `decode-only`,
//! the reading of tcs-xtce 0, but for a CustomAlarm, which decode-only
//! refuses.

mod xtce;

use tcsxtce_parse::dynxtce::numbered;
use tcsxtce_parse::dynxtce::{AlarmLevel, Datum, Mission, Options, RunError};
use tcsxtce_parse::resolve::Resolutions;
use tcsxtce_parse::setting::Spelling;

/// Makes a document: SpaceSystem `Sat`, whose CommandMetaData defines
/// the parameter type `Level`, an 8-bit integer with a warning outside 0
/// to 10, and `Plain`, one with no alarm, with parameters `Lvl` and `P`
/// of them; whose TelemetryMetaData defines `TLevel`, a telemetry type
/// with the same alarm, and the parameter `TL` of it; and whose
/// meta-command `Cmd` holds the argument `Op` and what is given.
///
/// # Arguments
///
/// * `entries` - More entries of `Cmd`'s CommandContainer, after `Op`.
/// * `to_set`  - The parameters `Cmd` sets: ParameterToSet elements.
///
/// # Returns
///
/// The document's XML.
fn doc(entries: &str, to_set: &str) -> String {
    let list = if to_set.is_empty() {
        String::new()
    } else {
        format!("<ParameterToSetList>{to_set}</ParameterToSetList>")
    };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<SpaceSystem name="Sat" xmlns="http://www.omg.org/spec/XTCE/20250214">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="TLevel" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
        <DefaultAlarm><StaticAlarmRanges rangeForm="outside">
          <WarningRange minInclusive="0" maxInclusive="10"/>
        </StaticAlarmRanges></DefaultAlarm></IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="TL" parameterTypeRef="TLevel"/>
    </ParameterSet>
  </TelemetryMetaData>
  <CommandMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="Level" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
        <DefaultAlarm><StaticAlarmRanges rangeForm="outside">
          <WarningRange minInclusive="0" maxInclusive="10"/>
        </StaticAlarmRanges></DefaultAlarm></IntegerParameterType>
      <IntegerParameterType name="Plain" signed="false">
        <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="Lvl" parameterTypeRef="Level"/>
      <Parameter name="P" parameterTypeRef="Plain"/>
    </ParameterSet>
    <ArgumentTypeSet>
      <IntegerArgumentType name="A8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
    </ArgumentTypeSet>
    <MetaCommandSet>
      <MetaCommand name="Cmd">
        <ArgumentList><Argument name="Op" argumentTypeRef="A8"
          initialValue="0"/>
        </ArgumentList>
        <CommandContainer name="CmdC"><EntryList>
          <ArgumentRefEntry argumentRef="Op"/>
          {entries}
        </EntryList></CommandContainer>
        {list}
      </MetaCommand>
    </MetaCommandSet>
  </CommandMetaData>
</SpaceSystem>
"#
    )
}

/// Reads a document with a reading of the issue.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `reading` - `command-alarm-check:<resolution>`, or empty for the
///               default.
///
/// # Returns
///
/// The mission.
///
/// # Errors
///
/// The error's text, if the document is refused.
fn read(text: &str, reading: &str) -> Result<Mission, String> {
    let given: Vec<&str> =
        [reading].into_iter().filter(|r| !r.is_empty()).collect();
    let opts = Options {
        resolve: Resolutions::parse(given).unwrap(),
        ..Options::default()
    };
    Mission::read_from_opts(numbered([text.as_bytes()]), &opts)
        .map_err(|e| e.render(Spelling::CommandLine))
}

/// A ParameterToSet giving `Lvl` the value 5.
const SET_LVL: &str = r#"<ParameterToSet parameterRef="Lvl">
    <NewValue>5</NewValue></ParameterToSet>"#;

/// A ParameterToSet giving `P`, whose type has no alarm, the value 5.
const SET_P: &str = r#"<ParameterToSet parameterRef="P">
    <NewValue>5</NewValue></ParameterToSet>"#;

/// A ParameterToSet giving the telemetry parameter `TL` the value 5.
const SET_TL: &str = r#"<ParameterToSet parameterRef="TL">
    <NewValue>5</NewValue></ParameterToSet>"#;

/// An entry packing `Lvl`, which the program sets in a store.
const PACK_LVL: &str = r#"<ParameterRefEntry parameterRef="Lvl"/>"#;

/// An entry packing `P`, whose type has no alarm.
const PACK_P: &str = r#"<ParameterRefEntry parameterRef="P"/>"#;

#[test]
fn reject_refuses_a_parameter_to_set_of_an_alarmed_command_type() {
    for reading in ["", "command-alarm-check:reject"] {
        let e = read(&doc("", SET_LVL), reading).unwrap_err();
        assert!(e.contains("ParameterToSet Lvl"), "{e}");
        assert!(e.contains("(undefined 153)"), "{e}");
        assert!(
            e.contains("--resolve-open command-alarm-check:reject rejects it"),
            "{e}"
        );
        assert!(e.contains("on-set, decode-only"), "{e}");
    }
}

#[test]
fn reject_refuses_packing_an_alarmed_command_value() {
    let text = doc(PACK_LVL, "");
    xtce::assert_rejected(&text, "command-alarm-check:reject");
    let e = read(&text, "").unwrap_err();
    assert!(e.contains("meta-command /Sat/Cmd"), "{e}");
    assert!(e.contains("the application sets Lvl"), "{e}");
    assert!(e.contains("(undefined 153)"), "{e}");
}

#[test]
fn reject_leaves_what_the_issue_does_not_reach() {
    // A ParameterToSet of a type with no alarm, or of a telemetry type,
    // and a packed value with no alarm: no reading is needed.
    for (entries, to_set) in [("", SET_P), ("", SET_TL), (PACK_P, ""), ("", "")]
    {
        let m = read(&doc(entries, to_set), "").unwrap();
        let cmd = m.meta_command(m.top(), "/Sat/Cmd").unwrap();
        for s in m.parameters_to_set(cmd) {
            assert!(!s.check_alarm, "{to_set}");
        }
    }
}

#[test]
fn each_parameter_to_set_says_whether_its_alarm_is_checked() {
    for (reading, checked) in [
        ("command-alarm-check:on-set", true),
        ("command-alarm-check:decode-only", false),
        ("command-alarm-check:tcsxtce-0", false),
    ] {
        let both = format!("{SET_LVL}{SET_P}");
        let m = read(&doc("", &both), reading).unwrap();
        let cmd = m.meta_command(m.top(), "/Sat/Cmd").unwrap();
        let got: Vec<bool> = m
            .parameters_to_set(cmd)
            .iter()
            .map(|s| s.check_alarm)
            .collect();
        // P's type has no alarm, so its own is never checked.
        assert_eq!(got, [checked, false], "{reading}");
    }
}

/// Sets `Op` and `Lvl` in a store and gives `Lvl`'s alarm as `set_alarms`
/// gives it.
///
/// # Arguments
///
/// * `m`     - The mission, read from `doc(PACK_LVL, "")`.
/// * `level` - The value `Lvl` is set to.
///
/// # Returns
///
/// Each value and level `set_alarms` gives.
///
/// # Errors
///
/// The RunError `set_alarms` gives, as the readings may refuse it.
fn set_levels(
    m: &Mission,
    level: i128,
) -> Result<Vec<(String, Option<AlarmLevel>)>, RunError> {
    let top = m.top();
    let cmd = m.meta_command(top, "/Sat/Cmd").unwrap();
    let mut store = m.store();
    store
        .set(m.argument(cmd, "Op").unwrap(), Datum::Int(1))
        .unwrap();
    store
        .set(m.parameter(top, "/Sat/Lvl").unwrap(), Datum::Int(level))
        .unwrap();
    let mut out = Vec::new();
    m.set_alarms(cmd, &store, |name, _, l| out.push((name.to_string(), l)))?;
    Ok(out)
}

#[test]
fn on_set_checks_the_alarm_of_a_value_set() {
    let m = read(&doc(PACK_LVL, ""), "command-alarm-check:on-set").unwrap();
    assert_eq!(
        set_levels(&m, 5).unwrap(),
        [("Lvl".to_string(), Some(AlarmLevel::Normal))]
    );
    assert_eq!(
        set_levels(&m, 11).unwrap(),
        [("Lvl".to_string(), Some(AlarmLevel::Warning))]
    );
    // Nothing set: the value has no level.
    let cmd = m.meta_command(m.top(), "/Sat/Cmd").unwrap();
    let mut out = Vec::new();
    m.set_alarms(cmd, &m.store(), |n, _, l| out.push((n.to_string(), l)))
        .unwrap();
    assert_eq!(out, [("Lvl".to_string(), None)]);
}

#[test]
fn decode_only_refuses_to_check_a_value_set() {
    for reading in [
        "command-alarm-check:decode-only",
        "command-alarm-check:tcsxtce-0",
    ] {
        let m = read(&doc(PACK_LVL, ""), reading).unwrap();
        let Err(RunError::Unsupported(w)) = set_levels(&m, 11) else {
            panic!("{reading}: set_alarms wasn't refused");
        };
        let why = m.reason(w).to_string();
        assert!(why.contains("command-alarm-check:on-set"), "{why}");
        assert!(why.contains("command-alarm-check:decode-only"), "{why}");
        assert!(why.contains("undefined 153"), "{why}");
    }
}

#[test]
fn a_decoded_value_is_checked_under_every_reading() {
    // decode-only and on-set alike judge the alarm of a value decoded.
    for reading in [
        "command-alarm-check:on-set",
        "command-alarm-check:decode-only",
    ] {
        let m = read(&doc(PACK_LVL, ""), reading).unwrap();
        let cmd = m.meta_command(m.top(), "/Sat/Cmd").unwrap();
        let mut scratch = m.scratch();
        m.unpack(cmd, &[1, 11], &mut scratch).unwrap();
        let mut out = Vec::new();
        m.alarms(&scratch, |n, _, l| out.push((n.to_string(), l)))
            .unwrap();
        assert_eq!(
            out,
            [("Lvl".to_string(), Some(AlarmLevel::Warning))],
            "{reading}"
        );
    }
}

#[test]
fn decode_only_refuses_a_custom_alarm_on_a_value_set() {
    // Undefined 153: a CustomAlarm "Will trigger on changes to the
    // containing Parameter" (XTCE 1.3 schema, line 5813), and a value set
    // by a ParameterToSet or packed by the program changes it, so
    // decode-only, which checks it only on a value decoded, is ruled out
    // for it, tcs-xtce 0's pin too; on-set reads it.
    let custom = |text: String| {
        text.replace(
            r#"<IntegerParameterType name="Level" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
        <DefaultAlarm><StaticAlarmRanges rangeForm="outside">
          <WarningRange minInclusive="0" maxInclusive="10"/>
        </StaticAlarmRanges></DefaultAlarm></IntegerParameterType>"#,
            r#"<IntegerParameterType name="Level" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
        <DefaultAlarm><CustomAlarm><InputAlgorithm name="Judge">
          <InputSet><InputParameterInstanceRef parameterRef="Lvl"/>
          </InputSet></InputAlgorithm></CustomAlarm></DefaultAlarm>
        </IntegerParameterType>"#,
        )
    };
    for (text, what) in [
        (custom(doc("", SET_LVL)), "ParameterToSet Lvl"),
        (custom(doc(PACK_LVL, "")), "the application sets Lvl"),
    ] {
        assert!(text.contains("CustomAlarm"));
        // The hook gives the CustomAlarm's level (undefined 42).
        for reading in [
            "command-alarm-check:decode-only,custom-alarm-level:hook-level",
            "command-alarm-check:tcsxtce-0,custom-alarm-level:hook-level",
        ] {
            let e = read(&text, reading).unwrap_err();
            assert!(e.contains(what), "{reading}: {e}");
            assert!(e.contains("CustomAlarm"), "{reading}: {e}");
            assert!(e.contains("command-alarm-check:on-set"), "{e}");
        }
        read(
            &text,
            "command-alarm-check:on-set,custom-alarm-level:hook-level",
        )
        .unwrap();
    }
}
