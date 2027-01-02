//! Tests of decoding and encoding that read the current value table
//! (CVT), `docs/cvt-design.rst`: a condition that tests a parameter its
//! packet doesn't carry reads the parameter's last recorded value from
//! the table, as the Green Book reads such a reference (CCSDS 660.1-G-2,
//! 3.4.4, p. 3-18; 5.8.3 and 5.8.4, p. 5-29; undefined 168). Each kind of
//! condition is tested once with the table's starting value and once
//! after a packet of another container changed it: a telemetry entry's
//! IncludeCondition, a RestrictionCriteria, a context calibrator's
//! ContextMatch, a DiscreteLookup, an alarm's AlarmConditions and
//! ContextMatch, a ValidityCondition and a command container entry's
//! IncludeCondition. The functions that take no table refuse such a
//! packet, naming those that do. What the table can't give yet is
//! refused, one test each: a parameter with no initialValue, a raw
//! value, a value an algorithm gives, a value its ValidityCondition may
//! withhold, and a commit of a packet that holds such a parameter twice.
//! An earlier instance reads the slot's ring of earlier values, with
//! `initial-in-history` (undefined 37, O4) saying whether an
//! initialValue is one of them. A condition on a value the packet may
//! leave out reads it from the table where the packet leaves it out
//! (undefined 37, O7, settled on 2027-01-01, Q-dp-10), a repeated
//! parameter's copies too, with `instance-zero` (contradictory 28)
//! choosing the copy where the packet holds them.

mod xtce;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{
    numbered, AlarmLevel, Cvt, CvtError, CvtLook, Datum, Mission, Options,
    Origin, Resolutions, RunError, State, Time, Validity,
};
use tcsxtce_parse::setting::Spelling;
use xtce::{command, mission};

/// The parameter types and parameters every document here has: A, B and
/// C, unsigned bytes some packets hold; Z, an unsigned byte with the
/// initialValue 0 that only container Other holds; N, an unsigned byte
/// with no initialValue that only container OtherN holds.
const PARAMS: &str = r#"
    <ParameterSet>
      <Parameter name="A" parameterTypeRef="AT"/>
      <Parameter name="B" parameterTypeRef="U8"/>
      <Parameter name="C" parameterTypeRef="CT"/>
      <Parameter name="Z" parameterTypeRef="U8" initialValue="0"/>
      <Parameter name="N" parameterTypeRef="U8"/>
    </ParameterSet>"#;

/// Builds a document of [`PARAMS`], A of type `at`, C of type `ct`, and
/// containers Other (Z) and OtherN (N) besides those given.
///
/// # Arguments
///
/// * `at`         - A's type's XML, named AT.
/// * `ct`         - C's type's XML, named CT.
/// * `containers` - The other containers' XML.
/// * `tc`         - The CommandMetaData's content.
///
/// # Returns
///
/// The document.
fn doc(at: &str, ct: &str, containers: &str, tc: &str) -> String {
    mission(
        &format!(
            r#"<ParameterTypeSet>
                 <IntegerParameterType name="U8" signed="false">
                   <IntegerDataEncoding sizeInBits="8"/>
                 </IntegerParameterType>
                 {at}{ct}
               </ParameterTypeSet>{PARAMS}
               <ContainerSet>
                 <SequenceContainer name="Other"><EntryList>
                   <ParameterRefEntry parameterRef="Z"/></EntryList>
                 </SequenceContainer>
                 <SequenceContainer name="OtherN"><EntryList>
                   <ParameterRefEntry parameterRef="N"/></EntryList>
                 </SequenceContainer>
                 {containers}
               </ContainerSet>"#
        ),
        tc,
    )
}

/// A's type when nothing of it is tested: an unsigned byte.
const PLAIN_A: &str = r#"<IntegerParameterType name="AT" signed="false">
    <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>"#;

/// C's type when nothing of it is tested: an unsigned byte.
const PLAIN_C: &str = r#"<IntegerParameterType name="CT" signed="false">
    <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>"#;

/// Container P: A, then B only where `cond` holds.
///
/// # Arguments
///
/// * `cond` - The IncludeCondition's content.
///
/// # Returns
///
/// The container's XML.
fn p_with(cond: &str) -> String {
    format!(
        r#"<SequenceContainer name="P"><EntryList>
             <ParameterRefEntry parameterRef="A"/>
             <ParameterRefEntry parameterRef="B"><IncludeCondition>
               {cond}</IncludeCondition></ParameterRefEntry>
           </EntryList></SequenceContainer>"#
    )
}

/// Reads a document for the run-time codec.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - `--resolve-open` values.
///
/// # Returns
///
/// The mission, or the text of why it was refused.
fn try_read(text: &str, flags: &[&str]) -> Result<Mission, String> {
    let r = Resolutions::parse(flags.iter().copied()).unwrap();
    Mission::read_from_with(numbered([text.as_bytes()]), &r)
        .map_err(|e| e.to_string())
}

/// Reads a document for the run-time codec, which must accept it.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - `--resolve-open` values.
///
/// # Returns
///
/// The mission.
fn read(text: &str, flags: &[&str]) -> Mission {
    try_read(text, flags).unwrap_or_else(|e| panic!("refused: {e}"))
}

/// Gives the text of why a document is refused.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - `--resolve-open` values.
///
/// # Returns
///
/// The text.
fn refused(text: &str, flags: &[&str]) -> String {
    match try_read(text, flags) {
        Ok(_) => panic!("read, but should be refused"),
        Err(e) => e,
    }
}

/// Makes a table for a mission.
///
/// # Arguments
///
/// * `m` - The mission.
///
/// # Returns
///
/// The table.
fn table(m: &Mission) -> Cvt {
    m.cvt().unwrap()
}

/// Records a packet of container Other, giving Z a value.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `cvt` - The table.
/// * `z`   - Z's value.
fn set_z(m: &Mission, cvt: &Cvt, z: u8) {
    let other = m.container(m.top(), "/Sat/Other").unwrap();
    let mut s = m.scratch();
    {
        let g = cvt.read().unwrap();
        m.unpack_with(other, &[z], &g, &mut s).unwrap();
    }
    cvt.commit(&s, Time(i64::from(z))).unwrap();
}

/// Unpacks a packet of a container with the table and gives a
/// parameter's value from it.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `cvt`   - The table.
/// * `path`  - The container's path.
/// * `bytes` - The packet.
/// * `name`  - The parameter's name in SpaceSystem Sat.
///
/// # Returns
///
/// The value, `None` where the packet doesn't hold it.
fn unpacked(
    m: &Mission,
    cvt: &Cvt,
    path: &str,
    bytes: &[u8],
    name: &str,
) -> Option<i128> {
    let c = m.container(m.top(), path).unwrap();
    let mut s = m.scratch();
    let g = cvt.read().unwrap();
    m.unpack_with(c, bytes, &g, &mut s).unwrap();
    let mut store = m.store();
    store.commit(&s).unwrap();
    let slot = m.parameter(m.top(), &format!("/Sat/{name}")).unwrap();
    // A fresh store's value is the packet's, or none.
    match store.get(slot) {
        Some(Datum::Int(v)) => Some(v),
        Some(Datum::Float(v)) => Some(v as i128),
        None => None,
        v => panic!("{name}: a number, not {v:?}"),
    }
}

#[test]
fn unpack_refuses_a_packet_that_reads_the_table_naming_unpack_with() {
    let text = doc(PLAIN_A, PLAIN_C, &p_with(ONE), "");
    let m = read(&text, &[]);
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut s = m.scratch();
    let Err(RunError::Unsupported(w)) = m.unpack(p, &[7], &mut s) else {
        panic!("unpack should refuse P");
    };
    let why = m.reason(w).to_string();
    assert!(why.contains("container /Sat/P"), "{why}");
    assert!(why.contains("current value table (CVT)"), "{why}");
    assert!(why.contains("unpack_with"), "{why}");
    let Err(RunError::Unsupported(_)) = m.classify(p, &[7], &mut s) else {
        panic!("classify should refuse P");
    };
    let Err(RunError::Unsupported(_)) = m.measure(p, &[7], &mut s) else {
        panic!("measure should refuse P");
    };
    // A packet whose conditions read nothing from the table unpacks as
    // before.
    let other = m.container(m.top(), "/Sat/Other").unwrap();
    m.unpack(other, &[1], &mut s).unwrap();
}

/// A Comparison of Z with 1.
const ONE: &str = r#"<Comparison parameterRef="Z" value="1"/>"#;

#[test]
fn an_include_condition_reads_the_tables_value() {
    let text = doc(PLAIN_A, PLAIN_C, &p_with(ONE), "");
    let m = read(&text, &[]);
    let cvt = table(&m);
    // Z starts with its initialValue, 0: B is left out.
    assert_eq!(unpacked(&m, &cvt, "/Sat/P", &[7], "B"), None);
    set_z(&m, &cvt, 1);
    assert_eq!(unpacked(&m, &cvt, "/Sat/P", &[7, 8], "B"), Some(8));
    set_z(&m, &cvt, 2);
    assert_eq!(unpacked(&m, &cvt, "/Sat/P", &[7], "B"), None);
}

#[test]
fn measure_with_reads_the_tables_value() {
    let text = doc(PLAIN_A, PLAIN_C, &p_with(ONE), "");
    let m = read(&text, &[]);
    let cvt = table(&m);
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut s = m.scratch();
    use tcsxtce_parse::dynxtce::Measured;
    let got = m.measure_with(p, &[7, 8], &cvt.read().unwrap(), &mut s);
    assert_eq!(got.unwrap(), Measured::Length(1));
    set_z(&m, &cvt, 1);
    let got = m.measure_with(p, &[7, 8], &cvt.read().unwrap(), &mut s);
    assert_eq!(got.unwrap(), Measured::Length(2));
}

#[test]
fn a_restriction_criteria_reads_the_tables_value() {
    let containers = r#"
        <SequenceContainer name="Base" abstract="true"><EntryList>
          <ParameterRefEntry parameterRef="A"/></EntryList>
        </SequenceContainer>
        <SequenceContainer name="One"><EntryList>
          <ParameterRefEntry parameterRef="B"/></EntryList>
          <BaseContainer containerRef="Base"><RestrictionCriteria>
            <Comparison parameterRef="Z" value="1"/></RestrictionCriteria>
          </BaseContainer></SequenceContainer>
        <SequenceContainer name="Zero"><EntryList/>
          <BaseContainer containerRef="Base"><RestrictionCriteria>
            <Comparison parameterRef="Z" value="0"/></RestrictionCriteria>
          </BaseContainer></SequenceContainer>"#;
    let text = doc(PLAIN_A, PLAIN_C, containers, "");
    let m = read(&text, &[]);
    let cvt = table(&m);
    let base = m.container(m.top(), "/Sat/Base").unwrap();
    let zero = m.container(m.top(), "/Sat/Zero").unwrap();
    let one = m.container(m.top(), "/Sat/One").unwrap();
    let mut s = m.scratch();
    let Err(RunError::Unsupported(_)) = m.classify(base, &[7], &mut s) else {
        panic!("classify should refuse Base");
    };
    let got = m.classify_with(base, &[7], &cvt.read().unwrap(), &mut s);
    assert_eq!(got.unwrap(), zero);
    set_z(&m, &cvt, 1);
    let got = m.classify_with(base, &[7, 8], &cvt.read().unwrap(), &mut s);
    assert_eq!(got.unwrap(), one);
}

#[test]
fn a_context_calibrator_reads_the_tables_value() {
    let ct = r#"<FloatParameterType name="CT" sizeInBits="64">
        <IntegerDataEncoding sizeInBits="8">
          <ContextCalibratorList><ContextCalibrator><ContextMatch>
            <Comparison parameterRef="Z" value="1"/></ContextMatch>
            <Calibrator><PolynomialCalibrator>
              <Term coefficient="2" exponent="1"/>
            </PolynomialCalibrator></Calibrator>
          </ContextCalibrator></ContextCalibratorList>
        </IntegerDataEncoding></FloatParameterType>"#;
    let containers = r#"<SequenceContainer name="P"><EntryList>
        <ParameterRefEntry parameterRef="C"/></EntryList>
        </SequenceContainer>"#;
    let text = doc(PLAIN_A, ct, containers, "");
    // Where no context holds, the raw value is the value (undefined 94).
    let m = read(&text, &["calibrated-rounding:half-even"]);
    let cvt = table(&m);
    // No context holds: the raw value, uncalibrated.
    assert_eq!(unpacked(&m, &cvt, "/Sat/P", &[7], "C"), Some(7));
    set_z(&m, &cvt, 1);
    assert_eq!(unpacked(&m, &cvt, "/Sat/P", &[7], "C"), Some(14));
}

#[test]
fn a_discrete_lookup_reads_the_tables_value() {
    // Binary data whose size in bits a DiscreteLookupList gives: 16
    // where Z is 1, else 8.
    let ct = r#"<BinaryParameterType name="CT"><BinaryDataEncoding>
        <SizeInBits><DiscreteLookupList defaultValue="8">
          <DiscreteLookup value="16">
            <Comparison parameterRef="Z" value="1"/></DiscreteLookup>
        </DiscreteLookupList></SizeInBits></BinaryDataEncoding>
        </BinaryParameterType>"#;
    let containers = r#"<SequenceContainer name="P"><EntryList>
        <ParameterRefEntry parameterRef="C"/></EntryList>
        </SequenceContainer>"#;
    let text = doc(PLAIN_A, ct, containers, "");
    let m = read(&text, &[]);
    let cvt = table(&m);
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let c = m.parameter(m.top(), "/Sat/C").unwrap();
    let bytes_of = |bytes: &[u8]| {
        let mut s = m.scratch();
        m.unpack_with(p, bytes, &cvt.read().unwrap(), &mut s)
            .unwrap();
        let mut store = m.store();
        store.commit(&s).unwrap();
        match store.get(c) {
            Some(Datum::Binary(b)) => b.to_vec(),
            v => panic!("binary data, not {v:?}"),
        }
    };
    assert_eq!(bytes_of(&[1]), [1]);
    set_z(&m, &cvt, 1);
    assert_eq!(bytes_of(&[1, 2]), [1, 2]);
}

/// A's type with an alarm whose AlarmConditions are `cond`.
///
/// # Arguments
///
/// * `cond` - The WarningAlarm's content.
///
/// # Returns
///
/// The type's XML.
fn alarmed(cond: &str) -> String {
    format!(
        r#"<IntegerParameterType name="AT" signed="false">
             <IntegerDataEncoding sizeInBits="8"/>
             <DefaultAlarm><AlarmConditions><WarningAlarm>{cond}
             </WarningAlarm></AlarmConditions></DefaultAlarm>
           </IntegerParameterType>"#
    )
}

/// A container holding A alone.
const A_ONLY: &str = r#"<SequenceContainer name="P"><EntryList>
    <ParameterRefEntry parameterRef="A"/></EntryList></SequenceContainer>"#;

/// Unpacks a packet of P with the table and gives A's alarm level.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `cvt`   - The table.
/// * `bytes` - The packet.
///
/// # Returns
///
/// The level, `None` where none is given.
fn level(m: &Mission, cvt: &Cvt, bytes: &[u8]) -> Option<AlarmLevel> {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut s = m.scratch();
    m.unpack_with(p, bytes, &cvt.read().unwrap(), &mut s)
        .unwrap();
    let mut got = None;
    m.alarms(&s, |name, _, l| {
        if name == "A" {
            got = l;
        }
    })
    .unwrap();
    got
}

#[test]
fn an_alarm_condition_reads_the_tables_value() {
    let text = doc(&alarmed(ONE), PLAIN_C, A_ONLY, "");
    // Whether such an alarm is evaluated again when Z changes is
    // incomplete 17's point; own-update evaluates it with its own value.
    let m = read(&text, &["alarm-reevaluation:own-update"]);
    let cvt = table(&m);
    assert_eq!(level(&m, &cvt, &[7]), Some(AlarmLevel::Normal));
    set_z(&m, &cvt, 1);
    assert_eq!(level(&m, &cvt, &[7]), Some(AlarmLevel::Warning));
    // Under alarm-reevaluation:reject, the default, it is refused.
    let got = refused(&text, &[]);
    assert!(got.contains("alarm-reevaluation"), "{got}");
}

#[test]
fn an_alarm_context_reads_the_tables_value() {
    let at = r#"<IntegerParameterType name="AT" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
        <ContextAlarmList><ContextAlarm>
          <StaticAlarmRanges rangeForm="outside">
          <WatchRange maxInclusive="5"/>
          </StaticAlarmRanges>
          <ContextMatch><Comparison parameterRef="Z" value="1"/>
          </ContextMatch></ContextAlarm></ContextAlarmList>
        </IntegerParameterType>"#;
    let text = doc(at, PLAIN_C, A_ONLY, "");
    // No context holds and there is no default alarm: the level normal,
    // or none, as context-none-active reads it (incomplete 42).
    for (reading, none) in
        [("normal", Some(AlarmLevel::Normal)), ("no-level", None)]
    {
        let flag = format!("context-none-active:{reading}");
        let m = read(&text, &["alarm-reevaluation:own-update", &flag]);
        let cvt = table(&m);
        assert_eq!(level(&m, &cvt, &[7]), none, "{reading}");
        set_z(&m, &cvt, 1);
        assert_eq!(level(&m, &cvt, &[7]), Some(AlarmLevel::Watch));
    }
}

#[test]
fn a_validity_condition_reads_the_tables_value() {
    let text = doc(PLAIN_A, PLAIN_C, A_ONLY, "").replace(
        r#"<Parameter name="A" parameterTypeRef="AT"/>"#,
        r#"<Parameter name="A" parameterTypeRef="AT"><ParameterProperties>
             <ValidityCondition><Comparison parameterRef="Z" value="1"/>
             </ValidityCondition></ParameterProperties></Parameter>"#,
    );
    // Whether A's validity is judged again when Z changes is incomplete
    // 17's point; own-update judges it on A's own values. Under
    // alarm-reevaluation:reject, the default, it is refused.
    let got = refused(&text, &[]);
    assert!(got.contains("alarm-reevaluation"), "{got}");
    let m = read(&text, &["alarm-reevaluation:own-update"]);
    let cvt = table(&m);
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let a = m.parameter(m.top(), "/Sat/A").unwrap();
    let judged = |byte: u8| {
        let mut s = m.scratch();
        {
            let g = cvt.read().unwrap();
            m.unpack_with(p, &[byte], &g, &mut s).unwrap();
        }
        m.judge(&mut s).unwrap();
        cvt.commit(&s, Time(0)).unwrap();
        cvt.read().unwrap().entry(a).unwrap().validity
    };
    assert_eq!(judged(7), Validity::Invalid);
    set_z(&m, &cvt, 1);
    assert_eq!(judged(7), Validity::Valid);
}

/// A meta-command, Cmd, with argument X, an unsigned byte, which its
/// container holds only where Z is 1.
///
/// # Returns
///
/// The CommandMetaData's content.
fn cmd() -> String {
    format!(
        r#"<ArgumentTypeSet><IntegerArgumentType name="UA" signed="false">
             <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
           </ArgumentTypeSet><MetaCommandSet>{}</MetaCommandSet>"#,
        command(
            "Cmd",
            r#"<Argument name="X" argumentTypeRef="UA" initialValue="3"/>"#,
            r#"<FixedValueEntry binaryValue="AA" sizeInBits="8"/>
               <ArgumentRefEntry argumentRef="X"><IncludeCondition>
                 <Comparison value="1">
                   <ParameterInstanceRef parameterRef="Z"/></Comparison>
               </IncludeCondition></ArgumentRefEntry>"#,
        )
    )
}

#[test]
fn a_command_entrys_include_condition_reads_the_tables_value() {
    let text = doc(PLAIN_A, PLAIN_C, "", &cmd());
    let m = read(&text, &["excluded-value:ignore", "fixed-value-check:check"]);
    let cvt = table(&m);
    let node = m.meta_command(m.top(), "/Sat/Cmd").unwrap();
    let x = m.argument(node, "X").unwrap();
    let mut store = m.store();
    store.set(x, Datum::Int(9)).unwrap();
    let mut out = Buffer::with_capacity(16);
    let Err(RunError::Unsupported(_)) = m.pack(node, &store, &mut out) else {
        panic!("pack should refuse Cmd");
    };
    let got = m.pack_with(node, &store, &cvt.read().unwrap(), &mut out);
    assert_eq!(got.unwrap(), [0xAA]);
    set_z(&m, &cvt, 1);
    let got = m.pack_with(node, &store, &cvt.read().unwrap(), &mut out);
    assert_eq!(got.unwrap(), [0xAA, 9]);
    // And decoding it reads the table the same way.
    let mut s = m.scratch();
    let g = cvt.read().unwrap();
    assert_eq!(m.unpack_with(node, &[0xAA, 9], &g, &mut s).unwrap(), node);
}

#[test]
fn a_table_of_another_mission_is_refused() {
    let text = doc(PLAIN_A, PLAIN_C, &p_with(ONE), "");
    let m = read(&text, &[]);
    let other = read(&text, &[]);
    let cvt = table(&other);
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut s = m.scratch();
    let got = m.unpack_with(p, &[7], &cvt.read().unwrap(), &mut s);
    assert_eq!(got, Err(RunError::Foreign));
}

#[test]
fn a_parameter_with_no_initial_value_is_refused() {
    let text = doc(
        PLAIN_A,
        PLAIN_C,
        &p_with(r#"<Comparison parameterRef="N" value="1"/>"#),
        "",
    );
    let got = refused(&text, &[]);
    assert!(got.contains("it reads parameter N (/Sat/N)"), "{got}");
    assert!(got.contains("current value table (CVT)"), "{got}");
    assert!(got.contains("has no initialValue"), "{got}");
    assert!(got.contains("undefined 129"), "{got}");
    assert!(got.contains("no-value-yet-decode:reject"), "{got}");
    assert!(got.contains("false, true, packet-error"), "{got}");
}

#[test]
fn an_alarm_condition_on_a_parameter_with_no_initial_value_is_refused() {
    let cond = r#"<Comparison parameterRef="N" value="1"/>"#;
    let text = doc(&alarmed(cond), PLAIN_C, A_ONLY, "");
    let got = refused(&text, &["alarm-reevaluation:own-update"]);
    assert!(got.contains("has no initialValue"), "{got}");
    assert!(got.contains("no-value-yet-alarm"), "{got}");
}

/// Builds a document whose parameter X, which no container holds, has a
/// ValidityCondition comparing `reads` with 1; H, an unsigned byte with
/// no initialValue, is in no container either.
///
/// # Arguments
///
/// * `reads` - The parameter the condition reads.
///
/// # Returns
///
/// The document.
fn unheld_validity(reads: &str) -> String {
    unheld_validity_of(reads, "0")
}

/// Builds the document of [`unheld_validity`], whose condition reads
/// the given instance of `reads`.
///
/// # Arguments
///
/// * `reads`    - The parameter the condition reads.
/// * `instance` - The instance read: 0 for the latest, -1 for the one
///                before it.
///
/// # Returns
///
/// The document.
fn unheld_validity_of(reads: &str, instance: &str) -> String {
    doc(PLAIN_A, PLAIN_C, A_ONLY, "").replace(
        "</ParameterSet>",
        &format!(
            r#"<Parameter name="H" parameterTypeRef="U8"/>
               <Parameter name="X" parameterTypeRef="U8">
                 <ParameterProperties><ValidityCondition>
                   <Comparison parameterRef="{reads}"
                     instance="{instance}" value="1"/>
                 </ValidityCondition></ParameterProperties></Parameter>
               </ParameterSet>"#
        ),
    )
}

#[test]
fn never_leaves_no_value_yet_validity_unreached() {
    // X's value comes from no packet: one set, or its initialValue. Its
    // condition reads H, with no initialValue, which may have no value
    // yet (undefined 129); but under validity-without-packet:never the
    // condition is never judged (undefined 192), so whether H has a value
    // never arises, and no-value-yet-validity:reject, the default,
    // refuses nothing (the user, 2026-12-30, suite #202). It used to
    // refuse it.
    let never = "validity-without-packet:never";
    let text = unheld_validity("H");
    read(&text, &[never]);
    for reading in ["reject", "not-evaluated", "false", "true"] {
        read(&text, &[never, &format!("no-value-yet-validity:{reading}")]);
    }
    // An earlier value of one with an initialValue is no more reached.
    read(&unheld_validity_of("Z", "-1"), &[never]);
    // X itself, which has no initialValue either.
    read(&unheld_validity("X"), &[never]);
}

#[test]
fn a_parameter_no_packet_holds_never_reaches_alarm_reevaluation() {
    // Z has an initialValue, so it always has a value, and packet Other
    // holds it without X, whose condition reads it. Being judged again
    // concerns a sample of X arriving in its packet, and X never comes in
    // one, so alarm-reevaluation is reached under no reading of
    // validity-without-packet, and none of its own readings refuses X's
    // condition (the user, 2026-12-27, Q-174-A, and 2026-12-31, Q-vwp-3).
    // never is the reading of validity-without-packet that reads the
    // document: reject refuses X first, and on-set and on-set-and-initial
    // aren't built.
    let never = "validity-without-packet:never";
    for reading in ["reject", "own-update", "tcsxtce-0"] {
        let flag = format!("alarm-reevaluation:{reading}");
        read(&unheld_validity("Z"), &[never, &flag]);
    }
}

#[test]
fn validity_without_packet_refuses_by_default() {
    // Z has an initialValue, so no-value-yet-validity isn't reached:
    // only X's being in no container is refused (undefined 192).
    let text = unheld_validity("Z");
    for flags in [&[][..], &["no-value-yet-validity:false"][..]] {
        let got = refused(&text, flags);
        assert!(got.contains("parameter X (/Sat/X)"), "{got}");
        assert!(got.contains("no container holds it"), "{got}");
        assert!(got.contains("undefined 192"), "{got}");
        assert!(got.contains("validity-without-packet:reject"), "{got}");
        // Only the reading built is offered.
        assert!(got.contains("never"), "{got}");
        assert!(!got.contains("on-set"), "{got}");
    }
    // Under no-value-yet-validity's reject too, X's being in no container
    // is what is refused first, as the suite's map orders the points.
    let got = refused(&unheld_validity("H"), &[]);
    assert!(got.contains("validity-without-packet:reject"), "{got}");
    // --skip-unsupported doesn't drop it: no packet has it to leave out.
    let mut opts = xtce::Options::current("no-value-yet-validity:false");
    opts.skip = true;
    let got = xtce::try_compile_with(&[&text], &opts).err().unwrap();
    let got = got.to_string();
    assert!(got.contains("validity-without-packet:reject"), "{got}");
}

#[test]
fn validity_without_packet_leaves_a_held_parameter_alone() {
    // A, which container P holds, has a ValidityCondition reading Z,
    // which has an initialValue: the point isn't reached.
    let text = doc(PLAIN_A, PLAIN_C, A_ONLY, "").replace(
        r#"<Parameter name="A" parameterTypeRef="AT"/>"#,
        r#"<Parameter name="A" parameterTypeRef="AT"><ParameterProperties>
             <ValidityCondition><Comparison parameterRef="Z" value="1"/>
             </ValidityCondition></ParameterProperties></Parameter>"#,
    );
    assert!(text.contains("<ValidityCondition>"), "{text}");
    // Z comes in another packet, which alarm-reevaluation's reject, the
    // default, refuses (incomplete 17) whatever validity-without-packet
    // says, as A comes in a packet; own-update reads it.
    for vwp in ["reject", "never"] {
        let vwp = format!("validity-without-packet:{vwp}");
        let got = refused(&text, &[&vwp]);
        assert!(got.contains("alarm-reevaluation:reject"), "{got}");
        read(&text, &[&vwp, "alarm-reevaluation:own-update"]);
    }
}

#[test]
fn validity_without_packet_never_judges_nothing() {
    let text = unheld_validity("Z");
    // Packet Other holds Z without X, which never reaches
    // alarm-reevaluation, as X comes in no packet (Q-vwp-3).
    for flags in [
        &["validity-without-packet:never"][..],
        &["validity-without-packet:tcsxtce-0"][..],
    ] {
        let m = read(&text, flags);
        let cvt = table(&m);
        let x = m.parameter(m.top(), "/Sat/X").unwrap();
        cvt.set(x, Datum::Int(1), Time(5), Origin::Operator)
            .unwrap();
        let g = cvt.read().unwrap();
        // Z is 0, so the condition doesn't hold, but it isn't judged.
        assert_eq!(g.entry(x).unwrap().validity, Validity::Unjudged);
    }
}

#[test]
fn validity_without_packet_on_set_readings_are_not_implemented() {
    for reading in ["on-set", "on-set-and-initial"] {
        let flag = format!("validity-without-packet:{reading}");
        let e = Resolutions::parse([flag.as_str()]).unwrap_err();
        let m = e.render(Spelling::CommandLine);
        assert!(m.contains("is not implemented"), "{reading}: {m}");
        assert!(m.contains("processor"), "{reading}: {m}");
    }
}

/// Adds to a document an enumerated parameter S, a byte whose labels
/// for 0 and 1 are `labels`, and a container I holding S and then the
/// parameter S's value names, by an IndirectParameterRefEntry.
///
/// # Arguments
///
/// * `text`   - The document.
/// * `labels` - S's labels, for 0 and 1, each a parameter's name.
///
/// # Returns
///
/// The document.
fn with_indirect(text: &str, labels: [&str; 2]) -> String {
    let enums: String = labels
        .iter()
        .enumerate()
        .map(|(i, l)| format!(r#"<Enumeration value="{i}" label="{l}"/>"#))
        .collect();
    text.replacen(
        "</ParameterTypeSet>",
        &format!(
            r#"<EnumeratedParameterType name="ST">
                 <IntegerDataEncoding sizeInBits="8"/>
                 <EnumerationList>{enums}</EnumerationList>
               </EnumeratedParameterType></ParameterTypeSet>"#
        ),
        1,
    )
    .replacen(
        "</ParameterSet>",
        r#"<Parameter name="S" parameterTypeRef="ST"/></ParameterSet>"#,
        1,
    )
    .replacen(
        "</ContainerSet>",
        r#"<SequenceContainer name="I"><EntryList>
             <ParameterRefEntry parameterRef="S"/>
             <IndirectParameterRefEntry>
               <ParameterInstance parameterRef="S"/>
             </IndirectParameterRefEntry></EntryList>
           </SequenceContainer></ContainerSet>"#,
        1,
    )
}

#[test]
fn never_leaves_an_indirect_entrys_unheld_parameter_unrefused() {
    // I's IndirectParameterRefEntry can name A or B alone: X is still in
    // no packet. Under validity-without-packet:never its condition, which
    // reads H with no initialValue, is never judged, so
    // no-value-yet-validity:reject, the default, refuses nothing (suite
    // #202). S's other values are a run-time error (undefined 13).
    let flags = [
        "unlisted-enum:runtime-error",
        "validity-without-packet:never",
    ];
    read(&with_indirect(&unheld_validity("H"), ["A", "B"]), &flags);
    // Where it can name X, a packet may hold X, and the packet's own
    // check refuses X's condition, which a packet's value is judged by.
    let text = with_indirect(&unheld_validity("H"), ["A", "X"]);
    let got = refused(&text, &flags);
    assert!(!got.contains("no packet holds the parameter"), "{got}");
    assert!(got.contains("no-value-yet-validity:reject"), "{got}");
}

#[test]
fn validity_without_packet_counts_what_an_indirect_entry_can_name() {
    // validity-without-packet:reject, the default, holds a parameter in
    // a container where an IndirectParameterRefEntry can name it, as the
    // no-value-yet-validity check does: one naming only A or B leaves X
    // in no container (undefined 192).
    let flags = ["unlisted-enum:runtime-error"];
    let text = with_indirect(&unheld_validity("H"), ["A", "B"]);
    let got = refused(&text, &flags);
    assert!(got.contains("parameter X (/Sat/X)"), "{got}");
    assert!(got.contains("validity-without-packet:reject"), "{got}");
    // One that can name X holds it, and the point isn't reached.
    let text = with_indirect(&unheld_validity("H"), ["A", "X"]);
    let got = refused(&text, &flags);
    assert!(!got.contains("validity-without-packet"), "{got}");
}

#[test]
fn an_earlier_instance_of_one_with_an_initial_value_is_refused() {
    // initial-in-history:reject, the default (undefined 37, O4).
    let cond = r#"<Comparison parameterRef="Z" instance="-1" value="1"/>"#;
    let text = doc(PLAIN_A, PLAIN_C, &p_with(cond), "");
    let got = refused(&text, &["no-value-yet-decode:false"]);
    assert!(got.contains("initial-in-history:reject"), "{got}");
    assert!(got.contains("counts, not-counted"), "{got}");
    assert!(got.contains("undefined 37"), "{got}");
    assert!(got.contains("value before the latest"), "{got}");
}

#[test]
fn an_earlier_instance_needs_a_no_value_yet_reading() {
    // Even with an initialValue, an earlier value may not have come yet
    // (undefined 129); and the message names how far back.
    let cond = r#"<Comparison parameterRef="Z" instance="-2" value="1"/>"#;
    let text = doc(PLAIN_A, PLAIN_C, &p_with(cond), "");
    let got = refused(&text, &["initial-in-history:counts"]);
    assert!(got.contains("no-value-yet-decode:reject"), "{got}");
    assert!(got.contains("value 2 values before the latest"), "{got}");
    assert!(!got.contains("initialValue relaxes"), "{got}");
}

#[test]
fn a_later_instance_from_the_table_is_refused() {
    let cond = r#"<Comparison parameterRef="Z" instance="1" value="1"/>"#;
    let text = doc(PLAIN_A, PLAIN_C, &p_with(cond), "");
    let got = refused(&text, &["no-value-yet-decode:false"]);
    assert!(got.contains("instance 1"), "{got}");
}

/// Gives whether a packet of P holds B: P is decoded with the table from
/// a packet of A alone and, where that is too short, from one with B.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `cvt` - The table.
///
/// # Returns
///
/// Whether B is there.
fn has_b(m: &Mission, cvt: &Cvt) -> bool {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut s = m.scratch();
    let g = cvt.read().unwrap();
    if m.unpack_with(p, &[7], &g, &mut s).is_ok() {
        return false;
    }
    m.unpack_with(p, &[7, 9], &g, &mut s).unwrap();
    true
}

#[test]
fn an_earlier_instance_reads_the_ring() {
    // B is there when the value of N before the latest is 1.
    let cond = r#"<Comparison parameterRef="N" instance="-1" value="1"/>"#;
    let text = doc(PLAIN_A, PLAIN_C, &p_with(cond), "");
    let m = read(&text, &["no-value-yet-decode:false"]);
    let cvt = table(&m);
    // No value yet before the latest: false.
    assert!(!has_b(&m, &cvt));
    set_n(&m, &cvt, 1);
    assert!(!has_b(&m, &cvt), "only the latest has come");
    set_n(&m, &cvt, 2);
    assert!(has_b(&m, &cvt), "the one before the latest is 1");
    set_n(&m, &cvt, 3);
    assert!(!has_b(&m, &cvt), "the one before the latest is 2");
}

#[test]
fn a_ring_counts_values_any_origin_records() {
    // The user's ruling under instance-past: every recorded value counts,
    // a set's as a packet's.
    let cond = r#"<Comparison parameterRef="N" instance="-2" value="1"/>"#;
    let text = doc(PLAIN_A, PLAIN_C, &p_with(cond), "");
    let m = read(&text, &["no-value-yet-decode:false"]);
    let cvt = table(&m);
    let n = m.parameter(m.top(), "/Sat/N").unwrap();
    set_n(&m, &cvt, 1);
    cvt.set(n, Datum::Int(2), Time(50), Origin::Operator)
        .unwrap();
    set_n(&m, &cvt, 3);
    assert!(has_b(&m, &cvt));
    let g = cvt.read().unwrap();
    let e = g.earlier(n, 1).unwrap();
    assert_eq!(e.value, Some(Datum::Int(2)));
    assert_eq!(e.origin, Some(Origin::Operator));
    assert_eq!(e.time, Some(Time(50)));
    assert_eq!(e.sequence, 2);
    // set_n commits with time 0.
    assert_eq!(g.earlier(n, 2).unwrap().time, Some(Time(0)));
    assert_eq!(e.state, State::Recorded);
    let e = g.earlier(n, 2).unwrap();
    assert_eq!(e.value, Some(Datum::Int(1)));
    assert_eq!(e.sequence, 1);
    assert!(matches!(e.origin, Some(Origin::Packet(_))));
    // The ring is as deep as the furthest reference: 2.
    assert_eq!(g.earlier(n, 3), Err(CvtError::NotKept { slot: n, back: 3 }));
    assert_eq!(g.earlier(n, 0), Err(CvtError::NotKept { slot: n, back: 0 }));
    // A slot no reference reads an earlier value of keeps none.
    let z = m.parameter(m.top(), "/Sat/Z").unwrap();
    assert_eq!(g.earlier(z, 1), Err(CvtError::NotKept { slot: z, back: 1 }));
    let mut buf = [0u8; 512];
    let (text, _) =
        m.describe_cvt_into(&CvtError::NotKept { slot: z, back: 1 }, &mut buf);
    assert!(text.starts_with("/Sat/Z: "), "{text}");
    assert!(text.contains("fewer than 1 earlier values"), "{text}");
}

#[test]
fn a_ring_drops_the_oldest_value() {
    let cond = r#"<Comparison parameterRef="N" instance="-1" value="1"/>"#;
    let text = doc(PLAIN_A, PLAIN_C, &p_with(cond), "");
    let m = read(&text, &["no-value-yet-decode:false"]);
    let cvt = table(&m);
    let n = m.parameter(m.top(), "/Sat/N").unwrap();
    for v in 1..=5 {
        set_n(&m, &cvt, v);
    }
    let g = cvt.read().unwrap();
    assert_eq!(g.earlier(n, 1).unwrap().value, Some(Datum::Int(4)));
    assert_eq!(g.entry(n).unwrap().value, Some(Datum::Int(5)));
}

#[test]
fn a_refused_set_leaves_the_ring_as_it_was() {
    let cond = r#"<Comparison parameterRef="N" instance="-2" value="1"/>"#;
    let text = doc(PLAIN_A, PLAIN_C, &p_with(cond), "");
    let m = read(&text, &["no-value-yet-decode:false"]);
    let cvt = table(&m);
    let n = m.parameter(m.top(), "/Sat/N").unwrap();
    for v in 1..=3 {
        set_n(&m, &cvt, v);
    }
    let got = cvt.set(n, Datum::Str("x"), Time(9), Origin::Operator);
    assert!(matches!(got, Err(CvtError::Set { .. })), "{got:?}");
    let g = cvt.read().unwrap();
    assert_eq!(g.entry(n).unwrap().value, Some(Datum::Int(3)));
    assert_eq!(g.earlier(n, 1).unwrap().value, Some(Datum::Int(2)));
    assert_eq!(g.earlier(n, 2).unwrap().value, Some(Datum::Int(1)));
}

/// Gives whether B is in a packet of P whose condition is that Z, which
/// starts at 0, was 0 one value before the latest, before any value of
/// Z, after one, and after two, under an initial-in-history reading.
///
/// # Arguments
///
/// * `reading` - The initial-in-history reading.
///
/// # Returns
///
/// Whether B was there, each time.
fn initial_counted(reading: &str) -> [bool; 3] {
    let cond = r#"<Comparison parameterRef="Z" instance="-1" value="0"/>"#;
    let text = doc(PLAIN_A, PLAIN_C, &p_with(cond), "");
    let flag = format!("initial-in-history:{reading}");
    let m = read(&text, &[&flag, "no-value-yet-decode:false"]);
    let cvt = table(&m);
    let b = |cvt: &Cvt| has_b(&m, cvt);
    let before = b(&cvt);
    set_z(&m, &cvt, 5);
    let one = b(&cvt);
    set_z(&m, &cvt, 0);
    set_z(&m, &cvt, 6);
    [before, one, b(&cvt)]
}

#[test]
fn initial_in_history_counts_makes_the_initial_value_the_first() {
    // Before any value, nothing is before the initialValue; after one,
    // the initialValue 0 is.
    assert_eq!(initial_counted("counts"), [false, true, true]);
}

#[test]
fn initial_in_history_not_counted_counts_only_values_recorded() {
    assert_eq!(initial_counted("not-counted"), [false, false, true]);
}

#[test]
fn an_initial_value_in_the_ring_is_marked_initial() {
    let cond = r#"<Comparison parameterRef="Z" instance="-1" value="0"/>"#;
    let text = doc(PLAIN_A, PLAIN_C, &p_with(cond), "");
    let m = read(
        &text,
        &["initial-in-history:counts", "no-value-yet-decode:false"],
    );
    let cvt = table(&m);
    let z = m.parameter(m.top(), "/Sat/Z").unwrap();
    assert_eq!(
        cvt.read().unwrap().earlier(z, 1).unwrap().state,
        State::Unset
    );
    set_z(&m, &cvt, 5);
    let g = cvt.read().unwrap();
    let e = g.earlier(z, 1).unwrap();
    assert_eq!((e.state, e.value), (State::Initial, Some(Datum::Int(0))));
    assert_eq!((e.origin, e.time, e.sequence), (None, None, 0));
}

#[test]
fn a_raw_value_that_is_the_value_reads_the_tables_value() {
    // An uncalibrated integer's raw value is its value, which every
    // value has: raw-of-unencoded doesn't apply.
    let cond = r#"<Comparison parameterRef="Z" value="1"
        useCalibratedValue="false"/>"#;
    let text = doc(PLAIN_A, PLAIN_C, &p_with(cond), "");
    let m = read(&text, &[]);
    let cvt = table(&m);
    assert!(!has_b(&m, &cvt));
    set_z(&m, &cvt, 1);
    assert!(has_b(&m, &cvt));
}

/// Z's parameter as a calibrated float: its value is twice its raw
/// value, an unsigned byte, and its initialValue is 0.
const CALIBRATED_Z: &str = r#"<Parameter name="Z" parameterTypeRef="Twice"
    initialValue="0"/>"#;

/// The type of [`CALIBRATED_Z`].
const TWICE: &str = r#"<FloatParameterType name="Twice" sizeInBits="64">
    <IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
      <PolynomialCalibrator><Term coefficient="2" exponent="1"/>
      </PolynomialCalibrator></DefaultCalibrator></IntegerDataEncoding>
    </FloatParameterType>"#;

/// A document whose P holds B where Z's raw value is 3, Z being
/// [`CALIBRATED_Z`].
///
/// # Returns
///
/// The document.
fn raw_of_calibrated() -> String {
    let cond = r#"<Comparison parameterRef="Z" value="3"
        useCalibratedValue="false"/>"#;
    doc(PLAIN_A, PLAIN_C, &p_with(cond), "")
        .replace(
            r#"<Parameter name="Z" parameterTypeRef="U8" initialValue="0"/>"#,
            CALIBRATED_Z,
        )
        .replace(
            "</ParameterTypeSet>",
            &format!("{TWICE}</ParameterTypeSet>"),
        )
}

#[test]
fn a_raw_value_kept_apart_is_refused_by_default() {
    // raw-of-unencoded:reject, the default (incomplete 35, O5).
    let got = refused(
        &raw_of_calibrated(),
        &["calibrated-rounding:half-up", "no-value-yet-decode:false"],
    );
    assert!(got.contains("useCalibratedValue false"), "{got}");
    assert!(got.contains("raw-of-unencoded:reject"), "{got}");
    assert!(got.contains("incomplete 35"), "{got}");
}

#[test]
fn raw_of_unencoded_encode_is_not_built() {
    let r = Resolutions::parse(["raw-of-unencoded:encode"]);
    let got = r
        .map(|_| ())
        .expect_err("encode should be refused")
        .to_string();
    assert!(got.contains("raw-of-unencoded"), "{got}");
}

#[test]
fn raw_of_unencoded_no_value_reads_a_value_no_packet_gave_as_none() {
    let m = read(
        &raw_of_calibrated(),
        &[
            "calibrated-rounding:half-up",
            "raw-of-unencoded:no-value",
            "no-value-yet-decode:false",
        ],
    );
    let cvt = table(&m);
    // The initialValue has no raw value: no value yet, so false.
    assert!(!has_b(&m, &cvt));
    set_z(&m, &cvt, 3);
    assert!(has_b(&m, &cvt), "a packet's raw value 3");
    set_z(&m, &cvt, 4);
    assert!(!has_b(&m, &cvt), "a packet's raw value 4");
    set_z(&m, &cvt, 3);
    // A value the operator set has no raw value either.
    let z = m.parameter(m.top(), "/Sat/Z").unwrap();
    cvt.set(z, Datum::Float(6.0), Time(9), Origin::Operator)
        .unwrap();
    assert!(!has_b(&m, &cvt), "a set value's raw value is none");
}

#[test]
fn an_algorithms_output_is_refused() {
    let text = doc(PLAIN_A, PLAIN_C, &p_with(ONE), "").replace(
        "</ContainerSet>",
        r#"</ContainerSet><AlgorithmSet><MathAlgorithm name="Twice">
             <MathOperation outputParameterRef="Z">
               <ParameterInstanceRefOperand parameterRef="B"/>
               <ValueOperand>2</ValueOperand><Operator>*</Operator>
               <TriggerSet><OnParameterUpdateTrigger parameterRef="B"/>
               </TriggerSet></MathOperation></MathAlgorithm>
           </AlgorithmSet>"#,
    );
    let got = refused(&text, &[]);
    assert!(got.contains("an algorithm gives it values"), "{got}");
}

#[test]
fn an_alarm_reading_an_algorithms_output_is_refused_naming_its_order() {
    // derivation-order:reject, the only reading built (undefined 185, O6).
    let text = doc(&alarmed(ONE), PLAIN_C, A_ONLY, "").replace(
        "</ContainerSet>",
        r#"</ContainerSet><AlgorithmSet><MathAlgorithm name="Twice">
             <MathOperation outputParameterRef="Z">
               <ParameterInstanceRefOperand parameterRef="A"/>
               <ValueOperand>2</ValueOperand><Operator>*</Operator>
               <TriggerSet><OnParameterUpdateTrigger parameterRef="A"/>
               </TriggerSet></MathOperation></MathAlgorithm>
           </AlgorithmSet>"#,
    );
    let got = refused(
        &text,
        &[
            "alarm-reevaluation:own-update",
            "algorithm-output:typed",
            "calibrated-rounding:half-away",
        ],
    );
    assert!(got.contains("derivation-order:reject"), "{got}");
    assert!(got.contains("undefined 185"), "{got}");
}

#[test]
fn an_alarm_reading_an_output_no_packet_holds_does_not_reach_reevaluation() {
    // Q-do-1 (the user, 2026-12-31): an algorithm's output that comes in
    // no packet is never updated by a packet without A, so
    // alarm-reevaluation isn't reached, even under its reject; the alarm
    // meets derivation-order alone (undefined 185).
    let other = r#"<SequenceContainer name="Other"><EntryList>
                   <ParameterRefEntry parameterRef="Z"/></EntryList>
                 </SequenceContainer>"#;
    let text = doc(&alarmed(ONE), PLAIN_C, A_ONLY, "")
        .replace(other, "")
        .replace(
            "</ContainerSet>",
            r#"</ContainerSet><AlgorithmSet><MathAlgorithm name="Twice">
             <MathOperation outputParameterRef="Z">
               <ParameterInstanceRefOperand parameterRef="A"/>
               <ValueOperand>2</ValueOperand><Operator>*</Operator>
               <TriggerSet><OnParameterUpdateTrigger parameterRef="A"/>
               </TriggerSet></MathOperation></MathAlgorithm>
           </AlgorithmSet>"#,
        );
    assert!(!text.contains(r#"name="Other""#), "{text}");
    let got = refused(
        &text,
        &[
            "alarm-reevaluation:reject",
            "algorithm-output:typed",
            "calibrated-rounding:half-away",
        ],
    );
    assert!(got.contains("derivation-order:reject"), "{got}");
    assert!(!got.contains("alarm-reevaluation"), "{got}");
}

#[test]
fn derivation_order_readings_are_not_implemented() {
    for r in ["after-derivation", "before-derivation"] {
        let flag = format!("derivation-order:{r}");
        let got = Resolutions::parse([flag.as_str()]);
        assert!(got.is_err(), "{flag} should be refused");
    }
}

#[test]
fn a_value_its_validity_condition_may_withhold_is_refused() {
    let text = doc(PLAIN_A, PLAIN_C, &p_with(ONE), "").replace(
        r#"<Parameter name="Z" parameterTypeRef="U8" initialValue="0"/>"#,
        r#"<Parameter name="Z" parameterTypeRef="U8" initialValue="0">
             <ParameterProperties><ValidityCondition>
               <Comparison parameterRef="Z" value="5"
                 comparisonOperator="!="/></ValidityCondition>
             </ParameterProperties></Parameter>"#,
    );
    let got = refused(&text, &["validity-effect:withhold"]);
    assert!(got.contains("validity-effect:withhold"), "{got}");
    assert!(got.contains("has a ValidityCondition"), "{got}");
    // withheld-across-packets:reject, the default (undefined 119, O3).
    assert!(got.contains("withheld-across-packets:reject"), "{got}");
    assert!(got.contains("undefined 119"), "{got}");
    // Under mark-only nothing is withheld, and it is read.
    read(&text, &["validity-effect:mark-only"]);
}

#[test]
fn withheld_across_packets_no_value_reads_an_invalid_value_as_none() {
    let text = doc(PLAIN_A, PLAIN_C, &p_with(ONE), "").replace(
        r#"<Parameter name="Z" parameterTypeRef="U8" initialValue="0"/>"#,
        r#"<Parameter name="Z" parameterTypeRef="U8" initialValue="0">
             <ParameterProperties><ValidityCondition>
               <Comparison parameterRef="A" value="9"
                 comparisonOperator="!="/></ValidityCondition>
             </ParameterProperties></Parameter>"#,
    );
    let text = text.replace(
        r#"<SequenceContainer name="Other"><EntryList>"#,
        r#"<SequenceContainer name="Other"><EntryList>
             <ParameterRefEntry parameterRef="A"/>"#,
    );
    let m = read(
        &text,
        &[
            "validity-effect:withhold",
            "withheld-across-packets:no-value",
            "no-value-yet-decode:false",
            // Z's condition reads A, which P holds without Z.
            "alarm-reevaluation:own-update",
        ],
    );
    let cvt = table(&m);
    let other = |a: u8, z: u8| {
        let c = m.container(m.top(), "/Sat/Other").unwrap();
        let mut s = m.scratch();
        {
            let g = cvt.read().unwrap();
            m.unpack_with(c, &[a, z], &g, &mut s).unwrap();
        }
        m.judge(&mut s).unwrap();
        cvt.commit(&s, Time(i64::from(z))).unwrap();
    };
    // A is 0: Z's condition holds, and Z is 1.
    other(0, 1);
    assert!(has_b(&m, &cvt), "a valid 1");
    // A is 9: Z's condition doesn't hold, so its 1 is withheld.
    other(9, 1);
    assert!(!has_b(&m, &cvt), "an invalid 1 reads as no value");
}

#[test]
fn a_packet_holding_the_parameter_twice_is_not_committed_by_default() {
    let containers = p_with(ONE)
        + r#"<SequenceContainer name="Twice"><EntryList>
               <ParameterRefEntry parameterRef="Z"/>
               <ParameterRefEntry parameterRef="Z"/></EntryList>
             </SequenceContainer>"#;
    let text = doc(PLAIN_A, PLAIN_C, &containers, "");
    let m = read(&text, &[]);
    let cvt = table(&m);
    let twice = m.container(m.top(), "/Sat/Twice").unwrap();
    let mut s = m.scratch();
    m.unpack_with(twice, &[1, 2], &cvt.read().unwrap(), &mut s)
        .unwrap();
    let got = cvt.commit(&s, Time(0));
    let Err(e @ CvtError::HeldTwice { unbuilt: false, .. }) = got else {
        panic!("the commit should be refused: {got:?}");
    };
    let mut buf = [0u8; 1024];
    let (text, _) = m.describe_cvt_into(&e, &mut buf);
    assert!(text.starts_with("/Sat/Z: "), "{text}");
    assert!(text.contains("more than once"), "{text}");
    assert!(text.contains("instance-zero:reject"), "{text}");
    assert!(text.contains("instance-zero:last"), "{text}");
    // Nothing of the packet was recorded.
    let z = m.parameter(m.top(), "/Sat/Z").unwrap();
    assert_eq!(cvt.read().unwrap().entry(z).unwrap().sequence, 0);
}

#[test]
fn the_generators_still_refuse_such_a_condition() {
    // The generated codecs keep no table (docs/cvt-design.rst, D9): the
    // model they are made from refuses the condition as before.
    let text = doc(PLAIN_A, PLAIN_C, &p_with(ONE), "");
    let got = xtce::try_compile_with(&[&text], &xtce::Options::default());
    let Err(e) = got else {
        panic!("the generators' model should refuse P");
    };
    let got = e.to_string();
    assert!(got.contains("not yet supported"), "{got}");
    assert!(got.contains("undefined 168"), "{got}");
}

/// A Comparison of N, which has no initialValue, with 1.
const N_ONE: &str = r#"<Comparison parameterRef="N" value="1"/>"#;

/// Records a packet of container OtherN, giving N a value.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `cvt` - The table.
/// * `n`   - N's value.
fn set_n(m: &Mission, cvt: &Cvt, n: u8) {
    let other = m.container(m.top(), "/Sat/OtherN").unwrap();
    let mut s = m.scratch();
    {
        let g = cvt.read().unwrap();
        m.unpack_with(other, &[n], &g, &mut s).unwrap();
    }
    cvt.commit(&s, Time(0)).unwrap();
}

#[test]
fn no_value_yet_decode_false_leaves_the_entry_out() {
    let text = doc(PLAIN_A, PLAIN_C, &p_with(N_ONE), "");
    let m = read(&text, &["no-value-yet-decode:false"]);
    let cvt = table(&m);
    assert_eq!(unpacked(&m, &cvt, "/Sat/P", &[7], "B"), None);
    // Once a packet gives N a value, it is compared.
    set_n(&m, &cvt, 1);
    assert_eq!(unpacked(&m, &cvt, "/Sat/P", &[7, 8], "B"), Some(8));
}

#[test]
fn no_value_yet_decode_true_takes_the_entry_in() {
    let text = doc(PLAIN_A, PLAIN_C, &p_with(N_ONE), "");
    let m = read(&text, &["no-value-yet-decode:true"]);
    let cvt = table(&m);
    assert_eq!(unpacked(&m, &cvt, "/Sat/P", &[7, 8], "B"), Some(8));
    set_n(&m, &cvt, 2);
    assert_eq!(unpacked(&m, &cvt, "/Sat/P", &[7], "B"), None);
}

#[test]
fn no_value_yet_decode_true_holds_whatever_the_operator() {
    // "The comparison holds": != 1 holds as == 1 does.
    let cond = r#"<Comparison parameterRef="N" value="1"
        comparisonOperator="!="/>"#;
    let text = doc(PLAIN_A, PLAIN_C, &p_with(cond), "");
    let m = read(&text, &["no-value-yet-decode:true"]);
    let cvt = table(&m);
    assert_eq!(unpacked(&m, &cvt, "/Sat/P", &[7, 8], "B"), Some(8));
}

#[test]
fn no_value_yet_decode_packet_error_fails_naming_the_parameter() {
    let text = doc(PLAIN_A, PLAIN_C, &p_with(N_ONE), "");
    let m = read(&text, &["no-value-yet-decode:packet-error"]);
    let cvt = table(&m);
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut s = m.scratch();
    let got = m.unpack_with(p, &[7], &cvt.read().unwrap(), &mut s);
    let Err(e @ RunError::Packet(_)) = got else {
        panic!("the packet should fail: {got:?}");
    };
    let RunError::Packet(c) = &e else {
        unreachable!()
    };
    assert_eq!(c.kind(), "NoValueYet");
    let text = m.describe(&e);
    assert!(
        text.contains("reads /Sat/N from the current value table"),
        "{text}"
    );
    assert!(text.contains("no-value-yet-decode:packet-error"), "{text}");
    // Measuring it fails the same way.
    let got = m.measure_with(p, &[7], &cvt.read().unwrap(), &mut s);
    assert!(
        matches!(got, Err(RunError::Packet(ref c)) if c.kind() == "NoValueYet")
    );
    // Once N has a value, the packet decodes.
    set_n(&m, &cvt, 1);
    assert_eq!(unpacked(&m, &cvt, "/Sat/P", &[7, 8], "B"), Some(8));
}

#[test]
fn no_value_yet_decode_true_makes_derived_containers_overlap() {
    // Under true, N == 1 and N == 2 both hold while N has no value: the
    // two derived containers may both match a packet (undefined 24).
    let containers = r#"
        <SequenceContainer name="Base" abstract="true"><EntryList>
          <ParameterRefEntry parameterRef="A"/></EntryList>
        </SequenceContainer>
        <SequenceContainer name="One"><EntryList/>
          <BaseContainer containerRef="Base"><RestrictionCriteria>
            <Comparison parameterRef="N" value="1"/></RestrictionCriteria>
          </BaseContainer></SequenceContainer>
        <SequenceContainer name="Two"><EntryList/>
          <BaseContainer containerRef="Base"><RestrictionCriteria>
            <Comparison parameterRef="N" value="2"/></RestrictionCriteria>
          </BaseContainer></SequenceContainer>"#;
    let text = doc(PLAIN_A, PLAIN_C, containers, "");
    let got = refused(&text, &["no-value-yet-decode:true"]);
    assert!(got.contains("derived-match"), "{got}");
    // Under false, they still never both hold.
    read(&text, &["no-value-yet-decode:false"]);
}

/// A's type with a WatchRange that applies where N is 1, and none
/// otherwise.
const N_CONTEXT: &str = r#"<IntegerParameterType name="AT" signed="false">
    <IntegerDataEncoding sizeInBits="8"/>
    <ContextAlarmList><ContextAlarm>
      <StaticAlarmRanges rangeForm="outside">
      <WatchRange maxInclusive="5"/></StaticAlarmRanges>
      <ContextMatch><Comparison parameterRef="N" value="1"/>
      </ContextMatch></ContextAlarm></ContextAlarmList>
    </IntegerParameterType>"#;

#[test]
fn no_value_yet_context_is_refused_by_default() {
    let text = doc(N_CONTEXT, PLAIN_C, A_ONLY, "");
    let got = refused(&text, &["alarm-reevaluation:own-update"]);
    assert!(got.contains("no-value-yet-context:reject"), "{got}");
    assert!(got.contains("not-evaluated, false, true"), "{got}");
}

#[test]
fn no_value_yet_context_readings() {
    let text = doc(N_CONTEXT, PLAIN_C, A_ONLY, "");
    for (reading, want) in [
        ("not-evaluated", None),
        ("false", Some(AlarmLevel::Normal)),
        ("true", Some(AlarmLevel::Watch)),
    ] {
        let flag = format!("no-value-yet-context:{reading}");
        // Where the context doesn't hold, there being no DefaultAlarm, the
        // level is normal (incomplete 42).
        let m = read(
            &text,
            &[
                "alarm-reevaluation:own-update",
                "context-none-active:normal",
                &flag,
            ],
        );
        let cvt = table(&m);
        assert_eq!(level(&m, &cvt, &[7]), want, "{reading}");
        // Once N has a value, the context is judged.
        set_n(&m, &cvt, 1);
        assert_eq!(level(&m, &cvt, &[7]), Some(AlarmLevel::Watch), "{reading}");
    }
}

/// The document of [`A_ONLY`] in which A's ValidityCondition is that N is
/// 1.
///
/// # Returns
///
/// The document.
fn n_validity() -> String {
    doc(PLAIN_A, PLAIN_C, A_ONLY, "").replace(
        r#"<Parameter name="A" parameterTypeRef="AT"/>"#,
        r#"<Parameter name="A" parameterTypeRef="AT"><ParameterProperties>
             <ValidityCondition><Comparison parameterRef="N" value="1"/>
             </ValidityCondition></ParameterProperties></Parameter>"#,
    )
}

#[test]
fn no_value_yet_validity_is_refused_by_default() {
    let got = refused(&n_validity(), &[]);
    assert!(got.contains("no-value-yet-validity:reject"), "{got}");
    assert!(got.contains("not-evaluated, false, true"), "{got}");
}

#[test]
fn no_value_yet_validity_readings() {
    let text = n_validity();
    for (reading, want) in [
        ("not-evaluated", Validity::Unjudged),
        ("false", Validity::Invalid),
        ("true", Validity::Valid),
    ] {
        // Whether A's validity is judged again when N changes is
        // incomplete 17's point; own-update judges it on A's own values.
        let m = read(
            &text,
            &[
                &format!("no-value-yet-validity:{reading}"),
                "alarm-reevaluation:own-update",
            ],
        );
        let cvt = table(&m);
        let p = m.container(m.top(), "/Sat/P").unwrap();
        let a = m.parameter(m.top(), "/Sat/A").unwrap();
        let mut s = m.scratch();
        {
            let g = cvt.read().unwrap();
            m.unpack_with(p, &[7], &g, &mut s).unwrap();
        }
        m.judge(&mut s).unwrap();
        cvt.commit(&s, Time(0)).unwrap();
        let got = cvt.read().unwrap().entry(a).unwrap().validity;
        assert_eq!(got, want, "{reading}");
    }
}

/// Container Twice, which holds Z twice, and P, whose condition reads Z
/// from the table.
///
/// # Returns
///
/// The document.
fn twice() -> String {
    let containers = p_with(ONE)
        + r#"<SequenceContainer name="Twice"><EntryList>
               <ParameterRefEntry parameterRef="Z"/>
               <ParameterRefEntry parameterRef="Z"/></EntryList>
             </SequenceContainer>"#;
    doc(PLAIN_A, PLAIN_C, &containers, "")
}

/// Commits a packet of container Twice and gives Z's entry's value and
/// sequence.
///
/// # Arguments
///
/// * `flag` - The instance-zero reading.
///
/// # Returns
///
/// Z's value and sequence.
fn twice_committed(flag: &str) -> (Option<i128>, u64) {
    let m = read(&twice(), &[flag]);
    let cvt = table(&m);
    let t = m.container(m.top(), "/Sat/Twice").unwrap();
    let mut s = m.scratch();
    m.unpack_with(t, &[1, 2], &cvt.read().unwrap(), &mut s)
        .unwrap();
    cvt.commit(&s, Time(0)).unwrap();
    let z = m.parameter(m.top(), "/Sat/Z").unwrap();
    let g = cvt.read().unwrap();
    let e = g.entry(z).unwrap();
    let v = match e.value {
        Some(Datum::Int(v)) => Some(v),
        v => panic!("an integer, not {v:?}"),
    };
    (v, e.sequence)
}

#[test]
fn instance_zero_last_records_every_copy() {
    assert_eq!(twice_committed("instance-zero:last"), (Some(2), 2));
}

#[test]
fn instance_zero_first_in_packet_records_the_first_copy() {
    assert_eq!(
        twice_committed("instance-zero:first-in-packet"),
        (Some(1), 1)
    );
}

/// Commits a packet of a container that holds N, which no condition
/// reads from the table, twice.
///
/// # Arguments
///
/// * `flags` - `--resolve-open` values.
///
/// # Returns
///
/// What the commit gave, and N's entry's value and sequence after it.
fn n_twice_committed(
    flags: &[&str],
) -> (Result<(), CvtError>, Option<i128>, u64) {
    let containers = p_with(ONE)
        + r#"<SequenceContainer name="TwiceN"><EntryList>
               <ParameterRefEntry parameterRef="N"/>
               <ParameterRefEntry parameterRef="N"/></EntryList>
             </SequenceContainer>"#;
    let m = read(&doc(PLAIN_A, PLAIN_C, &containers, ""), flags);
    let cvt = table(&m);
    let t = m.container(m.top(), "/Sat/TwiceN").unwrap();
    let mut s = m.scratch();
    m.unpack_with(t, &[1, 2], &cvt.read().unwrap(), &mut s)
        .unwrap();
    let got = cvt.commit(&s, Time(0));
    let n = m.parameter(m.top(), "/Sat/N").unwrap();
    let g = cvt.read().unwrap();
    let e = g.entry(n).unwrap();
    let v = match e.value {
        Some(Datum::Int(v)) => Some(v),
        None => None,
        v => panic!("an integer, not {v:?}"),
    };
    (got, v, e.sequence)
}

#[test]
fn a_parameter_no_condition_reads_held_twice_is_refused_by_default() {
    // As Store::commit refuses it under instance-zero:reject.
    let (got, v, seq) = n_twice_committed(&[]);
    assert!(
        matches!(got, Err(CvtError::HeldTwice { unbuilt: false, .. })),
        "{got:?}"
    );
    assert_eq!((v, seq), (None, 0));
}

#[test]
fn a_parameter_no_condition_reads_follows_instance_zero() {
    // The table records the copy the store keeps.
    let (got, v, seq) = n_twice_committed(&["instance-zero:last"]);
    assert!(got.is_ok(), "{got:?}");
    assert_eq!((v, seq), (Some(2), 1));
    let flag = "instance-zero:first-in-packet";
    let (got, v, seq) = n_twice_committed(&[flag]);
    assert!(got.is_ok(), "{got:?}");
    assert_eq!((v, seq), (Some(1), 1));
}

#[test]
fn a_repeated_entry_of_a_table_read_parameter_is_not_committed() {
    let containers = p_with(ONE)
        + r#"<SequenceContainer name="Twice"><EntryList>
               <ParameterRefEntry parameterRef="Z">
                 <RepeatEntry><Count><FixedValue>2</FixedValue></Count>
                 </RepeatEntry></ParameterRefEntry></EntryList>
             </SequenceContainer>"#;
    let text = doc(PLAIN_A, PLAIN_C, &containers, "");
    // Under every reading of instance-zero.
    for zero in ["reject", "first-in-packet", "last"] {
        let zero = format!("instance-zero:{zero}");
        let m = read(
            &text,
            &[&zero, "repeat-encode:each-copy", "repeat-initial:each"],
        );
        let cvt = table(&m);
        let t = m.container(m.top(), "/Sat/Twice").unwrap();
        let mut s = m.scratch();
        m.unpack_with(t, &[1, 2], &cvt.read().unwrap(), &mut s)
            .unwrap();
        let got = cvt.commit(&s, Time(0));
        let Err(e @ CvtError::HeldTwice { unbuilt: true, .. }) = got else {
            panic!("{zero}: the commit should be refused: {got:?}");
        };
        let mut buf = [0u8; 1024];
        let (text, _) = m.describe_cvt_into(&e, &mut buf);
        assert!(text.contains("not yet supported"), "{zero}: {text}");
    }
}

/// Container P: A; B where A is 1; and C where B is 5, a condition on a
/// parameter an entry before it holds that the packet may leave out
/// (undefined 37).
const LEFT_OUT: &str = r#"<SequenceContainer name="P"><EntryList>
    <ParameterRefEntry parameterRef="A"/>
    <ParameterRefEntry parameterRef="B"><IncludeCondition>
      <Comparison parameterRef="A" value="1"/></IncludeCondition>
    </ParameterRefEntry>
    <ParameterRefEntry parameterRef="C"><IncludeCondition>
      <Comparison parameterRef="B" value="5"/></IncludeCondition>
    </ParameterRefEntry></EntryList></SequenceContainer>"#;

#[test]
fn a_left_out_value_with_no_value_yet_follows_no_value_yet_decode() {
    // B, which P may leave out, has no initialValue, so the table may have
    // no value of it yet: no-value-yet-decode's reject, the default,
    // refuses P (undefined 129), naming the fix.
    let text = doc(PLAIN_A, PLAIN_C, LEFT_OUT, "");
    let got = refused(&text, &[]);
    assert!(got.contains("no-value-yet-decode:reject"), "{got}");
    assert!(got.contains("initialValue"), "{got}");
    assert!(got.contains("leave that entry out"), "{got}");
}

#[test]
fn left_out_read_is_settled_and_named_nowhere() {
    // The point is settled (undefined 37; the user, 2027-01-01, Q-dp-10):
    // naming it, or its readings, is an unknown point.
    for reading in ["reject", "absent", "last-value"] {
        let flag = format!("left-out-read:{reading}");
        let got = Resolutions::parse([flag.as_str()])
            .unwrap_err()
            .render(Spelling::CommandLine);
        assert!(got.contains("no issue 'left-out-read'"), "{got}");
    }
}

#[test]
fn a_left_out_value_is_read_from_the_table() {
    let text = doc(PLAIN_A, PLAIN_C, LEFT_OUT, "");
    let flags = ["no-value-yet-decode:false"];
    let m = read(&text, &flags);
    let cvt = table(&m);
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let commit = |bytes: &[u8]| {
        let mut s = m.scratch();
        m.unpack_with(p, bytes, &cvt.read().unwrap(), &mut s)
            .unwrap();
        cvt.commit(&s, Time(0)).unwrap();
    };
    // B has no value yet: C is left out.
    assert_eq!(unpacked(&m, &cvt, "/Sat/P", &[0], "C"), None);
    // A packet holding B as 5 records it; the next, leaving B out, reads
    // that 5 from the table, so holds C.
    commit(&[1, 5, 9]);
    assert_eq!(unpacked(&m, &cvt, "/Sat/P", &[0, 7], "C"), Some(7));
    // The packet's own B comes first.
    assert_eq!(unpacked(&m, &cvt, "/Sat/P", &[1, 4], "C"), None);
    commit(&[1, 4]);
    assert_eq!(unpacked(&m, &cvt, "/Sat/P", &[0], "C"), None);
    // The functions that take no table refuse P, naming those that do.
    let mut s = m.scratch();
    let e = m.unpack(p, &[0], &mut s).unwrap_err();
    assert!(m.describe(&e).contains("unpack_with"), "{}", m.describe(&e));
}

/// Container P: A; two copies of B, a RepeatEntry, where A is 1; and C
/// where B is 5, a condition on a repeated parameter that the packet may
/// leave out, which `instance-zero` (contradictory 28) decides, and
/// which is read from the table where the packet leaves it out
/// (undefined 37); and container OtherB, B once,
/// which gives the table B's value.
const LEFT_OUT_COPIES: &str = r#"<SequenceContainer name="P"><EntryList>
    <ParameterRefEntry parameterRef="A"/>
    <ParameterRefEntry parameterRef="B">
      <RepeatEntry><Count><FixedValue>2</FixedValue></Count></RepeatEntry>
      <IncludeCondition><Comparison parameterRef="A" value="1"/>
      </IncludeCondition></ParameterRefEntry>
    <ParameterRefEntry parameterRef="C"><IncludeCondition>
      <Comparison parameterRef="B" value="5"/></IncludeCondition>
    </ParameterRefEntry></EntryList></SequenceContainer>
    <SequenceContainer name="OtherB"><EntryList>
      <ParameterRefEntry parameterRef="B"/></EntryList>
    </SequenceContainer>"#;

/// The readings [`LEFT_OUT_COPIES`] needs besides `instance-zero`'s:
/// B read from the table where the packet leaves its copies out, C left
/// out while the table has no value of B (undefined 129), a RepeatEntry's
/// Count as the number of copies (contradictory 15), and a value for each
/// copy when encoding (ambiguous 107).
const COPIES_FLAGS: &[&str] =
    &["no-value-yet-decode:false", "repeat-encode:each-copy"];

/// Reads [`LEFT_OUT_COPIES`] under an `instance-zero` reading, and checks
/// the criterion on B that C's IncludeCondition makes: it reads the copy
/// the reading names, and, in its place where the packet leaves the
/// copies out, B's value from the table, which [`Criterion::copy_paths`]
/// gives a path of its own, the whole value, as the table holds one value
/// of B, not its copies.
///
/// [`Criterion::copy_paths`]: tcsxtce_parse::model::Criterion::copy_paths
///
/// # Arguments
///
/// * `zero` - The instance-zero reading.
/// * `copy` - The copy it names, counted from 0.
///
/// # Returns
///
/// The mission.
fn left_out_copies(zero: &str, copy: i64) -> Mission {
    use tcsxtce_parse::model::PathStep;
    let text = doc(PLAIN_A, PLAIN_C, LEFT_OUT_COPIES, "");
    let flag = format!("instance-zero:{zero}");
    let mut flags = COPIES_FLAGS.to_vec();
    flags.push(flag.as_str());
    let m = read(&text, &flags);
    let recs = &m.model().recs;
    let on_b: Vec<_> = recs
        .criteria
        .iter()
        .filter(|c| !c.fallback.is_empty())
        .collect();
    assert_eq!(on_b.len(), 1, "{zero}: one criterion reads the table");
    let c = on_b[0];
    let [PathStep::Index(ix)] = c.path.as_slice() else {
        panic!("{zero}: the criterion reads one copy: {:?}", c.path);
    };
    assert_eq!(ix.i, copy, "{zero}: the copy read");
    let [t] = c.fallback.as_slice() else {
        panic!("{zero}: one value in the copies' place: {:?}", c.fallback);
    };
    assert!(t.get(recs).table.is_some(), "{zero}: read from the table");
    let [(l, path)] = c.copy_paths.as_slice() else {
        panic!("{zero}: one path of its own: {:?}", c.copy_paths);
    };
    assert!(l.same(t), "{zero}: the path is the table value's");
    assert!(path.is_empty(), "{zero}: the whole value: {path:?}");
    m
}

/// Records a packet of container OtherB, giving B a value.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `cvt` - The table.
/// * `b`   - B's value.
fn set_b(m: &Mission, cvt: &Cvt, b: u8) {
    let other = m.container(m.top(), "/Sat/OtherB").unwrap();
    let mut s = m.scratch();
    {
        let g = cvt.read().unwrap();
        m.unpack_with(other, &[b], &g, &mut s).unwrap();
    }
    cvt.commit(&s, Time(i64::from(b))).unwrap();
}

#[test]
fn a_left_out_value_is_read_from_the_table_for_left_out_copies() {
    // The copy instance 0 names, and packets of P whose B copies are
    // 5 then 4 and 4 then 5, each followed by C.
    for (zero, copy, c54, c45) in [
        ("first-in-packet", 0, Some(9), None),
        ("last", 1, None, Some(9)),
    ] {
        let m = left_out_copies(zero, copy);
        let cvt = table(&m);
        // B has no value yet: C is left out.
        assert_eq!(unpacked(&m, &cvt, "/Sat/P", &[0], "C"), None, "{zero}");
        // Where the packet leaves the copies out, B is the table's.
        set_b(&m, &cvt, 5);
        let got = unpacked(&m, &cvt, "/Sat/P", &[0, 9], "C");
        assert_eq!(got, Some(9), "{zero}");
        // Where it holds them, the copy the reading names, whatever the
        // table holds.
        let bytes: &[u8] = if c54.is_some() {
            &[1, 5, 4, 9]
        } else {
            &[1, 5, 4]
        };
        let got = unpacked(&m, &cvt, "/Sat/P", bytes, "C");
        assert_eq!(got, c54, "{zero}: 5 then 4");
        let bytes: &[u8] = if c45.is_some() {
            &[1, 4, 5, 9]
        } else {
            &[1, 4, 5]
        };
        let got = unpacked(&m, &cvt, "/Sat/P", bytes, "C");
        assert_eq!(got, c45, "{zero}: 4 then 5");
        set_b(&m, &cvt, 4);
        assert_eq!(unpacked(&m, &cvt, "/Sat/P", &[0], "C"), None, "{zero}");
    }
}

#[test]
fn left_out_copies_under_instance_zero_reject_are_refused() {
    let text = doc(PLAIN_A, PLAIN_C, LEFT_OUT_COPIES, "");
    let got = refused(&text, COPIES_FLAGS);
    assert!(got.contains("instance-zero"), "{got}");
    assert!(got.contains("contradictory 28"), "{got}");
}

#[test]
fn the_generators_keep_a_left_out_value() {
    // The generated codecs keep B in a table of their own (the user,
    // 2027-01-01, Q-dp-10), which the model lists.
    let text = doc(PLAIN_A, PLAIN_C, LEFT_OUT, "");
    let opts = xtce::Options {
        resolve: vec!["no-value-yet-decode:false"],
        ..Default::default()
    };
    let m = xtce::try_compile_with(&[&text], &opts)
        .unwrap_or_else(|e| panic!("{e}"));
    let kept: Vec<(&str, &str)> = m
        .kept
        .iter()
        .map(|k| (k.key.as_str(), k.ident.as_str()))
        .collect();
    assert_eq!(kept, [("/Sat/B", "b")]);
    assert!(m.kept[0].initial.is_none());
    // Its repeated copies they don't keep yet.
    let text = doc(PLAIN_A, PLAIN_C, LEFT_OUT_COPIES, "");
    let opts = xtce::Options {
        resolve: vec![
            "no-value-yet-decode:false",
            "repeat-encode:each-copy",
            "instance-zero:last",
        ],
        ..Default::default()
    };
    let Err(e) = xtce::try_compile_with(&[&text], &opts) else {
        panic!("the generators' model should refuse P");
    };
    let got = e.to_string();
    assert!(got.contains("more than once"), "{got}");
    assert!(got.contains("Mission::unpack_with"), "{got}");
}

#[test]
fn the_generators_refuse_a_left_out_value_an_alarm_reads() {
    // C's alarm is judged apart from decoding, in functions of the
    // generated code that take no table, so a context reading B, which P
    // may leave out, is refused for them, naming the run-time codec.
    let ct = r#"<IntegerParameterType name="CT" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
        <ContextAlarmList><ContextAlarm>
          <StaticAlarmRanges>
            <WarningRange minInclusive="1" maxInclusive="2"/>
          </StaticAlarmRanges>
          <ContextMatch><Comparison parameterRef="B" value="1"/>
          </ContextMatch>
        </ContextAlarm></ContextAlarmList>
      </IntegerParameterType>"#;
    let text = doc(PLAIN_A, ct, LEFT_OUT, "");
    let opts = xtce::Options {
        resolve: vec![
            "no-value-yet-decode:false",
            "no-value-yet-context:false",
        ],
        ..Default::default()
    };
    let Err(e) = xtce::try_compile_with(&[&text], &opts) else {
        panic!("the generators' model should refuse C's alarm");
    };
    let got = e.to_string();
    assert!(got.contains("not yet in an alarm"), "{got}");
    assert!(got.contains("Mission::unpack_with"), "{got}");
}

/// Commits a packet of a container that holds Z `copies` times, where
/// P's condition reads the value of Z before the latest, and gives the
/// commit's outcome and Z's latest and earlier values.
///
/// # Arguments
///
/// * `zero`   - The instance-zero reading.
/// * `copies` - How many times the container holds Z.
///
/// # Returns
///
/// The commit's outcome, and Z's latest value and the one before it.
fn ringed_copies(
    zero: &str,
    copies: u8,
) -> (
    Result<(), CvtError>,
    Option<Datum<'static>>,
    Option<Datum<'static>>,
) {
    let entries: String = (0..copies)
        .map(|_| r#"<ParameterRefEntry parameterRef="Z"/>"#)
        .collect();
    let cond = r#"<Comparison parameterRef="Z" instance="-1" value="1"/>"#;
    let containers = p_with(cond)
        + &format!(
            r#"<SequenceContainer name="Many"><EntryList>{entries}
               </EntryList></SequenceContainer>"#
        );
    let text = doc(PLAIN_A, PLAIN_C, &containers, "");
    let flag = format!("instance-zero:{zero}");
    let m = read(
        &text,
        &[
            &flag,
            "initial-in-history:counts",
            "no-value-yet-decode:false",
        ],
    );
    let cvt = table(&m);
    let many = m.container(m.top(), "/Sat/Many").unwrap();
    let mut s = m.scratch();
    let bytes: Vec<u8> = (1..=copies).collect();
    m.unpack_with(many, &bytes, &cvt.read().unwrap(), &mut s)
        .unwrap();
    let got = cvt.commit(&s, Time(0));
    let z = m.parameter(m.top(), "/Sat/Z").unwrap();
    let g = cvt.read().unwrap();
    let own = |d: Option<Datum<'_>>| match d {
        Some(Datum::Int(v)) => Some(Datum::Int(v)),
        None => None,
        d => panic!("an integer, not {d:?}"),
    };
    let latest = own(g.entry(z).unwrap().value);
    let before = own(g.earlier(z, 1).unwrap().value);
    (got, latest, before)
}

#[test]
fn instance_zero_last_puts_the_first_copy_in_the_ring() {
    let (got, latest, before) = ringed_copies("last", 2);
    assert_eq!(got, Ok(()));
    assert_eq!((latest, before), (Some(Datum::Int(2)), Some(Datum::Int(1))));
}

#[test]
fn instance_zero_first_in_packet_rings_only_the_value_before() {
    // Only the first copy is recorded; before it, the initialValue 0,
    // under initial-in-history:counts.
    let (got, latest, before) = ringed_copies("first-in-packet", 2);
    assert_eq!(got, Ok(()));
    assert_eq!((latest, before), (Some(Datum::Int(1)), Some(Datum::Int(0))));
}

#[test]
fn three_copies_of_a_ringed_parameter_are_not_yet_committed() {
    // The scratch keeps the first and last copies only, so the ring
    // can't take the one between them.
    let (got, latest, before) = ringed_copies("last", 3);
    let Err(CvtError::HeldTwice { unbuilt: true, .. }) = got else {
        panic!("the commit should be refused: {got:?}");
    };
    // Nothing was recorded.
    assert_eq!((latest, before), (Some(Datum::Int(0)), None));
}

#[test]
fn an_earlier_instance_is_refused_by_the_generators() {
    // The generated codecs keep no table (D9).
    let cond = r#"<Comparison parameterRef="N" instance="-1" value="1"/>"#;
    let text = doc(PLAIN_A, PLAIN_C, &p_with(cond), "");
    let opts = xtce::Options {
        resolve: vec!["no-value-yet-decode:false"],
        ..Default::default()
    };
    let Err(e) = xtce::try_compile_with(&[&text], &opts) else {
        panic!("the generators' model should refuse P");
    };
    let got = e.to_string();
    assert!(got.contains("/Sat/N"), "{got}");
}

/// Reads P's document whose B is there where N, `back` values before the
/// latest, is 1, with the history depth given.
///
/// # Arguments
///
/// * `back`  - How many values before the latest the condition reads.
/// * `depth` - `Options::history_depth`, or `None` for its default.
///
/// # Returns
///
/// The mission.
///
/// # Errors
///
/// The text of why it was refused.
fn read_back(back: u32, depth: Option<u32>) -> Result<Mission, String> {
    let cond = format!(
        r#"<Comparison parameterRef="N" instance="-{back}" value="1"/>"#
    );
    let text = doc(PLAIN_A, PLAIN_C, &p_with(&cond), "");
    let mut opts = Options {
        resolve: Resolutions::parse(["no-value-yet-decode:false"]).unwrap(),
        ..Options::default()
    };
    if let Some(d) = depth {
        opts.history_depth = d;
    }
    Mission::read_from_opts(numbered([text.as_bytes()]), &opts)
        .map_err(|e| e.render(Spelling::CommandLine))
}

#[test]
fn the_history_depth_is_1024_by_default() {
    assert_eq!(Options::default().history_depth, 1024);
    read_back(1024, None).unwrap();
    let got = read_back(1025, None)
        .map(|_| ())
        .expect_err("1025 should be refused");
    assert!(got.contains("at most 1024 earlier values"), "{got}");
    assert!(got.contains("history_depth"), "{got}");
}

#[test]
fn a_history_depth_raised_takes_a_deeper_instance() {
    let m = read_back(1025, Some(2000)).unwrap();
    let cvt = table(&m);
    let n = m.parameter(m.top(), "/Sat/N").unwrap();
    assert!(cvt.read().unwrap().earlier(n, 1025).is_ok());
}

#[test]
fn a_history_depth_lowered_refuses_a_shallower_instance() {
    read_back(1, Some(1)).unwrap();
    let got = read_back(2, Some(1))
        .map(|_| ())
        .expect_err("2 should be refused");
    assert!(got.contains("instance -2"), "{got}");
    assert!(got.contains("at most 1 earlier value of"), "{got}");
}
