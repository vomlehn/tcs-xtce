//! Tests that a function `Mission::set_algorithm` supplies reaches what
//! is asked of values unpacked or set before it was supplied: a scratch
//! or a store takes the mission's functions when it is made and each
//! time it decodes or encodes, and the alarms, validity and derived
//! outputs asked of it afterwards must still call the function in force
//! when they are asked, not the one the scratch or store took.

mod xtce;

use tcsxtce_parse::dynxtce::{
    AlarmLevel, Algorithm, CvtLook, Datum, Derived, Inputs, Mission, Scratch,
    Time, Validity,
};

/// The readings the missions here are read with, on tcs-xtce 0's.
const FLAGS: &str = "custom-alarm-level:hook-level,\
                     trigger-update:every-sample";

/// Gives a mission whose packet P holds A, whose alarm is the custom
/// alarm Level of A, and B, valid when the custom criterion Ok of A
/// holds; the CustomAlgorithm Twice computes O from A whenever A is
/// updated.
///
/// # Returns
///
/// The XTCE document.
fn doc() -> String {
    xtce::mission(
        r#"
        <ParameterTypeSet>
          <IntegerParameterType name="AT" signed="false">
            <IntegerDataEncoding sizeInBits="8"/>
            <DefaultAlarm><CustomAlarm><InputAlgorithm name="Level">
              <InputSet><InputParameterInstanceRef parameterRef="A"/>
              </InputSet></InputAlgorithm></CustomAlarm></DefaultAlarm>
          </IntegerParameterType>
          <IntegerParameterType name="U8" signed="false">
            <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <FloatParameterType name="D" sizeInBits="64">
            <FloatDataEncoding sizeInBits="64"/></FloatParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="A" parameterTypeRef="AT"/>
          <Parameter name="B" parameterTypeRef="U8"><ParameterProperties>
            <ValidityCondition><CustomAlgorithm name="Ok"><InputSet>
              <InputParameterInstanceRef parameterRef="A"/>
            </InputSet></CustomAlgorithm></ValidityCondition>
          </ParameterProperties></Parameter>
          <Parameter name="O" parameterTypeRef="D"/>
        </ParameterSet>
        <ContainerSet><SequenceContainer name="P"><EntryList>
          <ParameterRefEntry parameterRef="A"/>
          <ParameterRefEntry parameterRef="B"/>
        </EntryList></SequenceContainer></ContainerSet>
        <AlgorithmSet>
          <CustomAlgorithm name="Twice">
            <InputSet><InputParameterInstanceRef parameterRef="A"/>
            </InputSet>
            <OutputSet><OutputParameterRef parameterRef="O"/></OutputSet>
            <TriggerSet><OnParameterUpdateTrigger parameterRef="A"/>
            </TriggerSet>
          </CustomAlgorithm>
        </AlgorithmSet>"#,
        "",
    )
}

/// Reads [`doc`] into the run-time codec with each algorithm's first
/// function: Level gives a watch, Ok holds, and Twice gives 2 A.
///
/// # Returns
///
/// The mission.
fn read() -> Mission {
    let mut m = xtce::runtime(&doc(), FLAGS);
    m.set_algorithm("Level", Algorithm::alarm(|_| Some(1)))
        .unwrap();
    m.set_algorithm("Ok", Algorithm::criterion(|_| Some(true)))
        .unwrap();
    m.set_algorithm(
        "Twice",
        Algorithm::outputs(|x: &Inputs<'_>, out: &mut [f64]| {
            let Some(Datum::Int(a)) = x.get(0) else {
                return false;
            };
            out[0] = 2.0 * a as f64;
            true
        }),
    )
    .unwrap();
    m
}

/// Gives each algorithm of [`read`]'s mission its second function:
/// Level gives a distress, Ok fails to hold, and Twice gives 3 A.
///
/// # Arguments
///
/// * `m` - The mission.
fn replace(m: &mut Mission) {
    m.set_algorithm("Level", Algorithm::alarm(|_| Some(3)))
        .unwrap();
    m.set_algorithm("Ok", Algorithm::criterion(|_| Some(false)))
        .unwrap();
    m.set_algorithm(
        "Twice",
        Algorithm::outputs(|x: &Inputs<'_>, out: &mut [f64]| {
            let Some(Datum::Int(a)) = x.get(0) else {
                return false;
            };
            out[0] = 3.0 * a as f64;
            true
        }),
    )
    .unwrap();
}

/// Gives A's level as [`Mission::alarms`] judges it.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `s` - The scratch, unpacked.
///
/// # Returns
///
/// The level.
fn level(m: &Mission, s: &Scratch) -> AlarmLevel {
    let mut got = None;
    m.alarms(s, |name, _, l| {
        if name == "A" {
            got = l;
        }
    })
    .unwrap();
    got.expect("A has a level")
}

/// Gives what [`Mission::derived`] gives of O.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `s` - The scratch, unpacked.
///
/// # Returns
///
/// O's value.
fn output(m: &Mission, s: &Scratch) -> Option<f64> {
    let mut got = None;
    m.derived(s, |name, d| {
        assert_eq!(name, "O");
        got = match d {
            Derived::Float(f) => Some(f),
            Derived::Absent => None,
            other => panic!("O is {other:?}"),
        };
    })
    .unwrap();
    got
}

/// Gives B's validity as [`Mission::validity`] evaluates it.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `s` - The scratch, unpacked.
///
/// # Returns
///
/// Whether B's condition holds.
fn valid(m: &Mission, s: &Scratch) -> Option<bool> {
    let mut got = Vec::new();
    m.validity(s, |name, v| got.push((name.to_string(), v)))
        .unwrap();
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "B");
    got[0].1
}

#[test]
fn a_function_set_after_unpacking_judges_the_alarms() {
    let mut m = read();
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut s = m.scratch();
    m.unpack(p, &[4, 5], &mut s).unwrap();
    assert_eq!(level(&m, &s), AlarmLevel::Watch);
    replace(&mut m);
    // Before, the scratch kept the function it took when it unpacked.
    assert_eq!(level(&m, &s), AlarmLevel::Distress);
    let mut monitor = m.monitor();
    let mut got = None;
    m.monitor_alarms(&s, &mut monitor, 0.0, |name, _, l| {
        if name == "A" {
            got = l;
        }
    })
    .unwrap();
    assert_eq!(got, Some(AlarmLevel::Distress));
}

#[test]
fn a_function_set_after_unpacking_judges_the_validity() {
    let mut m = read();
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut s = m.scratch();
    m.unpack(p, &[4, 5], &mut s).unwrap();
    assert_eq!(valid(&m, &s), Some(true));
    replace(&mut m);
    // Before, the scratch kept the function it took when it unpacked.
    assert_eq!(valid(&m, &s), Some(false));
    // Mission::judge, which a current value table's commit records.
    let cvt = m.cvt().unwrap();
    m.judge(&mut s).unwrap();
    cvt.commit(&s, Time(0)).unwrap();
    let b = m.parameter(m.top(), "/Sat/B").unwrap();
    let g = cvt.read().unwrap();
    assert_eq!(g.entry(b).unwrap().validity, Validity::Invalid);
}

#[test]
fn a_function_set_after_unpacking_computes_the_outputs() {
    let mut m = read();
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut s = m.scratch();
    m.unpack(p, &[4, 5], &mut s).unwrap();
    assert_eq!(output(&m, &s), Some(8.0));
    replace(&mut m);
    // Before, the scratch kept the function it took when it unpacked.
    assert_eq!(output(&m, &s), Some(12.0));
}

/// Gives a mission whose CommandMetaData's parameter Lvl has the custom
/// alarm Level of Lvl, and whose meta-command Cmd packs Lvl, which the
/// program sets in a store; read under `command-alarm-check:on-set`, so
/// that [`Mission::set_alarms`] judges it.
///
/// # Returns
///
/// The XTCE document.
fn command_doc() -> String {
    r#"<?xml version="1.0" encoding="UTF-8"?>
<SpaceSystem name="Sat" xmlns="http://www.omg.org/spec/XTCE/20250214">
  <CommandMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="Lv" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
        <DefaultAlarm><CustomAlarm><InputAlgorithm name="Level">
          <InputSet><InputParameterInstanceRef parameterRef="Lvl"/>
          </InputSet></InputAlgorithm></CustomAlarm></DefaultAlarm>
      </IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet><Parameter name="Lvl" parameterTypeRef="Lv"/>
    </ParameterSet>
    <MetaCommandSet><MetaCommand name="Cmd">
      <CommandContainer name="CmdC"><EntryList>
        <ParameterRefEntry parameterRef="Lvl"/>
      </EntryList></CommandContainer>
    </MetaCommand></MetaCommandSet>
  </CommandMetaData>
</SpaceSystem>
"#
    .to_string()
}

#[test]
fn a_function_set_after_a_store_is_made_judges_its_alarms() {
    let flags = format!("{FLAGS},command-alarm-check:on-set");
    let mut m = xtce::runtime(&command_doc(), &flags);
    m.set_algorithm("Level", Algorithm::alarm(|_| Some(1)))
        .unwrap();
    let cmd = m.meta_command(m.top(), "/Sat/Cmd").unwrap();
    let mut store = m.store();
    store
        .set(m.parameter(m.top(), "/Sat/Lvl").unwrap(), Datum::Int(5))
        .unwrap();
    let levels = |m: &Mission, store| {
        let mut out = Vec::new();
        m.set_alarms(cmd, store, |_, _, l| out.push(l)).unwrap();
        out
    };
    assert_eq!(levels(&m, &store), [Some(AlarmLevel::Watch)]);
    m.set_algorithm("Level", Algorithm::alarm(|_| Some(3)))
        .unwrap();
    // Before, the store kept the function it took when it was made.
    assert_eq!(levels(&m, &store), [Some(AlarmLevel::Distress)]);
}
