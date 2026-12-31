//! Tests of alarms that read a checksum field.

mod xtce;

use tcsxtce_parse::dynxtce::numbered;
use tcsxtce_parse::dynxtce::{
    AlarmLevel, Algorithm, Datum, Inputs, Mission, Resolutions,
};
use xtce::compile;

/// Gives a mission whose packet P holds X, then S, the sum8 of X, then A,
/// whose alarm reads S.
///
/// # Arguments
///
/// * `alarm` - The XML of A's type's alarm.
///
/// # Returns
///
/// The XTCE document.
fn sum_alarm_mission(alarm: &str) -> String {
    xtce::mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="AT" signed="false">
          <IntegerDataEncoding sizeInBits="8"/>{alarm}</IntegerParameterType>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="X" parameterTypeRef="U8"/>
          <Parameter name="S" parameterTypeRef="U8"/>
          <Parameter name="A" parameterTypeRef="AT"/>
        </ParameterSet>
        <ContainerSet><SequenceContainer name="P"><BinaryEncoding>
          <ErrorDetectCorrect><Checksum name="sum8" parameterRef="S"/>
          </ErrorDetectCorrect></BinaryEncoding><EntryList>
          <ParameterRefEntry parameterRef="X"/>
          <ParameterRefEntry parameterRef="S"/>
          <ParameterRefEntry parameterRef="A"/>
        </EntryList></SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

/// A watch range to 5 when S is 7.
const CONTEXT: &str = r#"<ContextAlarmList><ContextAlarm><StaticAlarmRanges>
    <WatchRange maxInclusive="5"/></StaticAlarmRanges>
    <ContextMatch><Comparison parameterRef="S" value="7"/></ContextMatch>
    </ContextAlarm></ContextAlarmList>"#;

#[test]
fn a_context_may_read_a_checksum_field() {
    let m = compile(&sum_alarm_mission(CONTEXT));
    let n = m.nodes[0].get(&m.recs);
    assert_eq!(n.alarms.len(), 1);
    assert_eq!(n.alarms[0].alarm.contexts.len(), 1);
}

/// Reads a mission into the run-time codec, its custom alarm Level, if
/// it has one, giving a warning when its input is 7.
///
/// # Arguments
///
/// * `text` - The XTCE document.
///
/// # Returns
///
/// The mission.
fn read(text: &str) -> Mission {
    // The checksum field has values after it, so where its bits stop is
    // read as up to it. A context alarm with no DefaultAlarm is normal
    // where its context doesn't hold (incomplete 42).
    let r = Resolutions::parse([
        "range-form:outside,check-span:to-field,\
         custom-alarm-level:hook-level",
        "checksum-sum:octets",
        "context-none-active:normal",
    ])
    .unwrap();
    let mut m =
        Mission::read_from_with(numbered([text.as_bytes()]), &r).unwrap();
    assert_eq!(m.unsupported(), Vec::<String>::new());
    if m.algorithms().iter().any(|a| a.0 == "Level") {
        let level = |x: &Inputs<'_>| match x.get(0) {
            Some(Datum::Int(7)) => Some(2),
            _ => Some(0),
        };
        m.set_algorithm("Level", Algorithm::alarm(level)).unwrap();
    }
    m
}

/// Gives A's alarm level in a packet P, decoded by the run-time codec.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `bytes` - The packet: X, S and A.
///
/// # Returns
///
/// The level.
fn level(m: &Mission, bytes: &[u8]) -> Option<AlarmLevel> {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, bytes, &mut scratch).unwrap();
    let mut got = None;
    m.alarms(&scratch, |name, _, lv| {
        if name == "A" {
            got = lv;
        }
    })
    .unwrap();
    got
}

#[test]
fn the_run_time_codec_reads_a_checksum_field_as_received() {
    let m = read(&sum_alarm_mission(CONTEXT));
    // S, the sum of X, is 7, so A's context holds: 5 is at its watch
    // range's inclusive bound, which is in alarm, and 4 is normal.
    assert_eq!(level(&m, &[7, 7, 5]), Some(AlarmLevel::Watch));
    assert_eq!(level(&m, &[7, 7, 4]), Some(AlarmLevel::Normal));
    // S is 8: the context doesn't hold.
    assert_eq!(level(&m, &[8, 8, 5]), Some(AlarmLevel::Normal));
}

/// A custom alarm whose input is S.
const CUSTOM: &str = r#"<DefaultAlarm><CustomAlarm>
    <InputAlgorithm name="Level"><InputSet>
    <InputParameterInstanceRef parameterRef="S"/></InputSet>
    </InputAlgorithm></CustomAlarm></DefaultAlarm>"#;

#[test]
fn a_custom_alarm_reads_a_checksum_field_as_received() {
    // Before, the input was refused as a value the packet computes.
    let m = read(&sum_alarm_mission(CUSTOM));
    assert_eq!(level(&m, &[7, 7, 1]), Some(AlarmLevel::Warning));
    assert_eq!(level(&m, &[8, 8, 1]), Some(AlarmLevel::Normal));
}

#[test]
fn a_validity_condition_reads_a_checksum_field_as_received() {
    // Before, it was refused as reading a value the packet computes.
    let text = sum_alarm_mission("").replace(
        r#"<Parameter name="A" parameterTypeRef="AT"/>"#,
        r#"<Parameter name="A" parameterTypeRef="AT"><ParameterProperties>
            <ValidityCondition><Comparison parameterRef="S" value="7"/>
            </ValidityCondition></ParameterProperties></Parameter>"#,
    );
    let m = read(&text);
    let valid = |bytes: &[u8]| {
        let p = m.container(m.top(), "/Sat/P").unwrap();
        let mut scratch = m.scratch();
        m.unpack(p, bytes, &mut scratch).unwrap();
        // A is the only field with a ValidityCondition.
        let mut got = Vec::new();
        m.validity(&scratch, |_, v| got.push(v)).unwrap();
        got
    };
    assert_eq!(valid(&[7, 7, 1]), [Some(true)]);
    assert_eq!(valid(&[8, 8, 1]), [Some(false)]);
}
