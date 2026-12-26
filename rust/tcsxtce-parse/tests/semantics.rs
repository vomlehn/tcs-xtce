//! Checks what small missions mean, one XTCE rule at a time, through the
//! run-time codec.

mod xtce;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::interp::CodecError;
use tcsxtce_parse::dynxtce::numbered;
use tcsxtce_parse::dynxtce::{Datum, Mission, RunError, SetError};
use tcsxtce_parse::packet::PacketError;
use tcsxtce_parse::setting::Spelling;
use xtce::{mission, typed};

/// The readings these tests start from: those tcs-xtce 0 took by
/// default, which they were written for, before `reject` became every
/// issue's default.
const TCSXTCE_0: &str = "all:tcsxtce-0";

/// Gives the readings these tests start from.
///
/// # Returns
///
/// tcs-xtce 0's defaults.
fn old() -> tcsxtce_parse::dynxtce::Resolutions {
    tcsxtce_parse::dynxtce::Resolutions::parse([TCSXTCE_0]).unwrap()
}

/// Reads a mission from its document.
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Returns
///
/// The mission.
fn read(text: &str) -> Mission {
    let m =
        Mission::read_from_with(numbered([text.as_bytes()]), &old()).unwrap();
    assert_eq!(m.unsupported(), Vec::<String>::new());
    m
}

/// A command Go with one argument X of a calibrated type, engineering
/// 10 * raw, whose ValidRangeSet is 0..10.
///
/// # Arguments
///
/// * `applies` - The ValidRangeSet's attributes, with a space before.
///
/// # Returns
///
/// The mission's document.
fn calibrated_set(applies: &str) -> String {
    mission(
        "",
        &format!(
            r#"<ArgumentTypeSet>
             <IntegerArgumentType name="T">
               <IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
                 <PolynomialCalibrator>
                   <Term coefficient="10" exponent="1"/>
                 </PolynomialCalibrator>
               </DefaultCalibrator></IntegerDataEncoding>
               <ValidRangeSet{applies}>
                 <ValidRange minInclusive="0" maxInclusive="10"/>
               </ValidRangeSet>
             </IntegerArgumentType>
           </ArgumentTypeSet>
           <MetaCommandSet><MetaCommand name="Go">
             <ArgumentList>
               <Argument name="X" argumentTypeRef="T"/>
             </ArgumentList>
             <CommandContainer name="GoC"><EntryList>
               <ArgumentRefEntry argumentRef="X"/>
             </EntryList></CommandContainer>
           </MetaCommand></MetaCommandSet>"#
        ),
    )
}

#[test]
fn a_raw_valid_range_set_is_not_applied_calibrated() {
    // On the calibrated value by default.
    let m = read(&calibrated_set(""));
    let go = m.meta_command(m.top(), "/Sat/Go").unwrap();
    let x = m.argument(go, "X").unwrap();
    let mut store = m.store();
    assert_eq!(store.set(x, Datum::Int(50)), Err(SetError::OutOfRange));
    assert_eq!(store.set(x, Datum::Int(10)), Ok(()));
    // On the raw value, set on the set: engineering 50 is raw 5.
    let m = read(&calibrated_set(r#" validRangeAppliesToCalibrated="false""#));
    let go = m.meta_command(m.top(), "/Sat/Go").unwrap();
    let x = m.argument(go, "X").unwrap();
    let mut store = m.store();
    assert_eq!(store.set(x, Datum::Int(50)), Ok(()));
}

/// A container P holding an enumeration M, whose label ON is raw 1 to 5
/// and OFF raw 0 and 9, with OFF a warning; then X when M is ON.
const LABELLED: &str = r#"<SpaceSystem
    xmlns="http://www.omg.org/spec/XTCE/20250214" name="Sat">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <EnumeratedParameterType name="E">
        <IntegerDataEncoding sizeInBits="8"/>
        <EnumerationList>
          <Enumeration value="0" label="OFF"/>
          <Enumeration value="1" maxValue="5" label="ON"/>
          <Enumeration value="9" label="OFF"/>
        </EnumerationList>
        <DefaultAlarm><EnumerationAlarmList>
          <EnumerationAlarm alarmLevel="warning" enumerationLabel="OFF"/>
        </EnumerationAlarmList></DefaultAlarm>
      </EnumeratedParameterType>
      <IntegerParameterType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="M" parameterTypeRef="E"/>
      <Parameter name="X" parameterTypeRef="U8"/>
    </ParameterSet>
    <ContainerSet><SequenceContainer name="P"><EntryList>
      <ParameterRefEntry parameterRef="M"/>
      <ParameterRefEntry parameterRef="X"><IncludeCondition>
        <Comparison parameterRef="M" value="ON"/>
      </IncludeCondition></ParameterRefEntry>
    </EntryList></SequenceContainer></ContainerSet>
  </TelemetryMetaData>
</SpaceSystem>"#;

#[test]
fn a_label_stands_for_all_its_raw_values() {
    let m = read(LABELLED);
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let x = m.parameter(m.top(), "/Sat/X").unwrap();
    let mut scratch = m.scratch();
    let mut store = m.store();
    // Raw 3 is ON, so X is there.
    m.unpack(p, &[3, 7], &mut scratch).unwrap();
    store.commit(&scratch).unwrap();
    assert_eq!(store.get(x), Some(Datum::Int(7)));
    // Raw 9 is OFF, which is a warning, as raw 0 is; the codec names M
    // by its XTCE name.
    for raw in [0, 9] {
        m.unpack(p, &[raw], &mut scratch).unwrap();
        let mut levels = Vec::new();
        m.alarms(&scratch, |n, _, l| levels.push(format!("{n}={l:?}")))
            .unwrap();
        assert_eq!(levels, ["M=Some(Warning)"], "raw {raw}");
    }
}

/// A container P holding a 32-bit fixed-size string X.
///
/// # Arguments
///
/// * `term` - X's TerminationChar element, or "" for none.
///
/// # Returns
///
/// The mission's document.
fn fixed_string(term: &str) -> String {
    format!(
        r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
             name="Sat"><TelemetryMetaData>
           <ParameterTypeSet><StringParameterType name="T">
             <StringDataEncoding><SizeInBits>
               <Fixed><FixedValue>32</FixedValue></Fixed>{term}
             </SizeInBits></StringDataEncoding>
           </StringParameterType></ParameterTypeSet>
           <ParameterSet><Parameter name="X" parameterTypeRef="T"/>
           </ParameterSet>
           <ContainerSet><SequenceContainer name="P"><EntryList>
             <ParameterRefEntry parameterRef="X"/>
           </EntryList></SequenceContainer></ContainerSet>
         </TelemetryMetaData></SpaceSystem>"#
    )
}

#[test]
fn a_fixed_string_without_a_terminator_is_its_whole_field() {
    let data = [0x41, 0x42, 0x00, 0x43];
    let m = read(&fixed_string(""));
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let x = m.parameter(m.top(), "/Sat/X").unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, &data, &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    assert_eq!(store.get(x), Some(Datum::Str("AB\0C")));
    let mut out = Buffer::with_capacity(16);
    assert_eq!(m.pack(p, &store, &mut out).unwrap(), &data);
    // The whole field is the value, so a shorter string is refused, as
    // it would decode as another (string-fixed-padding:keep-padding,
    // which the tcsxtce-0 pins give).
    store.set(x, Datum::Str("AB")).unwrap();
    assert!(m.pack(p, &store, &mut out).is_err());
    // A TerminationChar of 00 ends it at the first zero.
    let m = read(&fixed_string("<TerminationChar>00</TerminationChar>"));
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let x = m.parameter(m.top(), "/Sat/X").unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, &data, &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    assert_eq!(store.get(x), Some(Datum::Str("AB")));
}

/// Gives why a mission can't be read, or what of it isn't supported.
///
/// # Arguments
///
/// * `text` - The mission's document.
///
/// # Returns
///
/// The messages, one a line.
fn refusal(text: &str) -> String {
    match Mission::read_from_with(numbered([text.as_bytes()]), &old()) {
        Ok(m) => m.unsupported().join("\n"),
        Err(e) => e.render(Spelling::CommandLine),
    }
}

/// A mission whose parameter X is of a float type.
///
/// # Arguments
///
/// * `inner` - The XML in the type after its encoding.
///
/// # Returns
///
/// The mission's document.
fn float_type(inner: &str) -> String {
    typed(
        &format!(
            r#"<FloatParameterType name="F">
             <FloatDataEncoding sizeInBits="32"/>{inner}
           </FloatParameterType>"#
        ),
        "F",
    )
}

#[test]
fn two_minimums_or_maximums_are_refused() {
    let msg = refusal(&float_type(
        r#"<ValidRange minInclusive="10" minExclusive="12"/>"#,
    ));
    assert!(
        msg.contains(
            "type /Sat/F: its ValidRange has both minInclusive and \
             minExclusive"
        ),
        "{msg}"
    );
    let msg = refusal(&float_type(
        r#"<DefaultAlarm><StaticAlarmRanges><WarningRange maxInclusive="5"
             maxExclusive="6"/></StaticAlarmRanges></DefaultAlarm>"#,
    ));
    assert!(
        msg.contains(
            "the WarningRange of its DefaultAlarm's StaticAlarmRanges has \
             both maxInclusive and maxExclusive"
        ),
        "{msg}"
    );
    read(&float_type(
        r#"<ValidRange minExclusive="10" maxInclusive="12"/>"#,
    ));
}

/// Containers GB, from B; Root, abstract, placing Id; and A and B, from
/// Root, both with Id 5 and placing X.
const ORDERED: &str = r#"<SpaceSystem
    xmlns="http://www.omg.org/spec/XTCE/20250214" name="Sat">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="Id" parameterTypeRef="U8"/>
      <Parameter name="X" parameterTypeRef="U8"/>
    </ParameterSet>
    <ContainerSet>
      <SequenceContainer name="GB"><EntryList/>
        <BaseContainer containerRef="B"><RestrictionCriteria>
          <Comparison parameterRef="X" value="1"/>
        </RestrictionCriteria></BaseContainer>
      </SequenceContainer>
      <SequenceContainer name="Root" abstract="true"><EntryList>
        <ParameterRefEntry parameterRef="Id"/>
      </EntryList></SequenceContainer>
      <SequenceContainer name="A"><EntryList>
        <ParameterRefEntry parameterRef="X"/></EntryList>
        <BaseContainer containerRef="Root"><RestrictionCriteria>
          <Comparison parameterRef="Id" value="5"/>
        </RestrictionCriteria></BaseContainer>
      </SequenceContainer>
      <SequenceContainer name="B"><EntryList>
        <ParameterRefEntry parameterRef="X"/></EntryList>
        <BaseContainer containerRef="Root"><RestrictionCriteria>
          <Comparison parameterRef="Id" value="5"/>
        </RestrictionCriteria></BaseContainer>
      </SequenceContainer>
    </ContainerSet>
  </TelemetryMetaData>
</SpaceSystem>"#;

#[test]
fn children_are_tried_in_document_order() {
    let m = read(ORDERED);
    let root = m.container(m.top(), "/Sat/Root").unwrap();
    let mut scratch = m.scratch();
    // A comes before B, though B is compiled first, with GB.
    let got = m.unpack(root, &[5, 2], &mut scratch).unwrap();
    assert_eq!(m.path_of_node(got), "/Sat/A");
}

/// Meta-commands Cmd (abstract), placing Op; Mid, from Cmd, assigning Op
/// 3; and Again, from Mid, assigning Op 4 and Late 9, and placing Late.
const ASSIGNED: &str = r#"<ArgumentTypeSet>
      <IntegerArgumentType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerArgumentType>
    </ArgumentTypeSet>
    <MetaCommandSet>
      <MetaCommand name="Cmd" abstract="true">
        <ArgumentList>
          <Argument name="Op" argumentTypeRef="U8"/>
          <Argument name="Late" argumentTypeRef="U8"/>
        </ArgumentList>
        <CommandContainer name="CmdC"><EntryList>
          <ArgumentRefEntry argumentRef="Op"/>
        </EntryList></CommandContainer>
      </MetaCommand>
      <MetaCommand name="Mid">
        <BaseMetaCommand metaCommandRef="Cmd"><ArgumentAssignmentList>
          <ArgumentAssignment argumentName="Op" argumentValue="3"/>
        </ArgumentAssignmentList></BaseMetaCommand>
      </MetaCommand>
      <MetaCommand name="Again">
        <BaseMetaCommand metaCommandRef="Mid"><ArgumentAssignmentList>
          <ArgumentAssignment argumentName="Op" argumentValue="4"/>
          <ArgumentAssignment argumentName="Late" argumentValue="9"/>
        </ArgumentAssignmentList></BaseMetaCommand>
        <CommandContainer name="AgainC"><EntryList>
          <ArgumentRefEntry argumentRef="Late"/>
        </EntryList><BaseContainer containerRef="CmdC"/></CommandContainer>
      </MetaCommand>
    </MetaCommandSet>"#;

/// A container Pkt and a meta-command Pkt, placing Op, with Go, derived
/// from the meta-command, assigning Op 7.
const SAME_NAME: &str = r#"<SpaceSystem
    xmlns="http://www.omg.org/spec/XTCE/20250214" name="Sat">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="P8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet><Parameter name="H" parameterTypeRef="P8"/></ParameterSet>
    <ContainerSet><SequenceContainer name="Pkt"><EntryList>
      <ParameterRefEntry parameterRef="H"/>
    </EntryList></SequenceContainer></ContainerSet>
  </TelemetryMetaData>
  <CommandMetaData>
    <ArgumentTypeSet>
      <IntegerArgumentType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerArgumentType>
    </ArgumentTypeSet>
    <MetaCommandSet>
      <MetaCommand name="Pkt" abstract="true">
        <ArgumentList><Argument name="Op" argumentTypeRef="U8"/></ArgumentList>
        <CommandContainer name="PktC"><EntryList>
          <ArgumentRefEntry argumentRef="Op"/>
        </EntryList></CommandContainer>
      </MetaCommand>
      <MetaCommand name="Go">
        <BaseMetaCommand metaCommandRef="Pkt"><ArgumentAssignmentList>
          <ArgumentAssignment argumentName="Op" argumentValue="7"/>
        </ArgumentAssignmentList></BaseMetaCommand>
      </MetaCommand>
    </MetaCommandSet>
  </CommandMetaData>
</SpaceSystem>"#;

#[test]
fn a_command_may_share_a_containers_name() {
    let m = read(SAME_NAME);
    let root = m.meta_command(m.top(), "/Sat/Pkt").unwrap();
    let mut scratch = m.scratch();
    let got = m.unpack(root, &[7], &mut scratch).unwrap();
    assert_eq!(m.path_of_node(got), "/Sat/Go");
    let go = m.meta_command(m.top(), "/Sat/Go").unwrap();
    let mut out = Buffer::with_capacity(16);
    assert_eq!(m.pack(go, &m.store(), &mut out).unwrap(), &[7]);
}

#[test]
fn a_derived_commands_assignment_replaces_its_bases() {
    let m = read(&mission("", ASSIGNED));
    let top = m.top();
    let root = m.meta_command(top, "/Sat/Cmd").unwrap();
    let mut scratch = m.scratch();
    let got = m.unpack(root, &[4, 9], &mut scratch).unwrap();
    assert_eq!(m.path_of_node(got), "/Sat/Again");
    let got = m.unpack(root, &[3], &mut scratch).unwrap();
    assert_eq!(m.path_of_node(got), "/Sat/Mid");
    // Late is fixed where Again places it.
    assert!(m.unpack(root, &[4, 8], &mut scratch).is_err());
    let again = m.meta_command(top, "/Sat/Again").unwrap();
    let mut out = Buffer::with_capacity(16);
    assert_eq!(m.pack(again, &m.store(), &mut out).unwrap(), &[4, 9]);
    let mid = m.meta_command(top, "/Sat/Mid").unwrap();
    assert_eq!(m.pack(mid, &m.store(), &mut out).unwrap(), &[3]);
}

#[test]
fn duplicate_enumeration_values_are_refused() {
    let enum_type = |labels: &str| {
        format!(
            r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
                 name="Sat"><TelemetryMetaData>
               <ParameterTypeSet><EnumeratedParameterType name="E">
                 <IntegerDataEncoding sizeInBits="8"/>
                 <EnumerationList>{labels}</EnumerationList>
               </EnumeratedParameterType></ParameterTypeSet>
               <ParameterSet><Parameter name="X" parameterTypeRef="E"/>
               </ParameterSet>
               <ContainerSet><SequenceContainer name="P"><EntryList>
                 <ParameterRefEntry parameterRef="X"/>
               </EntryList></SequenceContainer></ContainerSet>
             </TelemetryMetaData></SpaceSystem>"#
        )
    };
    let msg = refusal(&enum_type(
        r#"<Enumeration value="1" label="A"/>
           <Enumeration value="1" label="B"/>"#,
    ));
    assert!(
        msg.contains("type /Sat/E: labels 'A' and 'B' both have value 1"),
        "{msg}"
    );
    let msg = refusal(&enum_type(
        r#"<Enumeration value="7" label="A"/>
           <Enumeration value="0" maxValue="9" label="C"/>"#,
    ));
    assert!(
        msg.contains("labels 'C' and 'A' both have value 7"),
        "{msg}"
    );
    read(&enum_type(
        r#"<Enumeration value="0" maxValue="4" label="C"/>
           <Enumeration value="5" maxValue="6" label="D"/>"#,
    ));
}

#[test]
fn dangling_triggers_are_refused() {
    let msg = refusal(
        r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
             name="Sat"><TelemetryMetaData>
           <ParameterTypeSet><IntegerParameterType name="T">
             <IntegerDataEncoding sizeInBits="8"/>
           </IntegerParameterType></ParameterTypeSet>
           <ParameterSet><Parameter name="X" parameterTypeRef="T"/>
             <Parameter name="O" parameterTypeRef="T"/></ParameterSet>
           <ContainerSet><SequenceContainer name="P"><EntryList>
             <ParameterRefEntry parameterRef="X"/>
           </EntryList></SequenceContainer></ContainerSet>
           <AlgorithmSet><MathAlgorithm name="M">
             <MathOperation outputParameterRef="O">
               <ParameterInstanceRefOperand parameterRef="X"/>
               <TriggerSet>
                 <OnParameterUpdateTrigger parameterRef="X"/>
                 <OnContainerUpdateTrigger containerRef="Nope"/>
               </TriggerSet>
             </MathOperation>
           </MathAlgorithm></AlgorithmSet>
         </TelemetryMetaData></SpaceSystem>"#,
    );
    assert!(
        msg.contains(
            "MathAlgorithm /Sat/M: its OnContainerUpdateTrigger: unresolved \
             container reference 'Nope' in /Sat"
        ),
        "{msg}"
    );
}

#[test]
fn an_alarm_on_an_unknown_label_is_refused() {
    let alarmed = |label: &str| {
        format!(
            r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
                 name="Sat"><TelemetryMetaData>
               <ParameterTypeSet><EnumeratedParameterType name="E">
                 <IntegerDataEncoding sizeInBits="8"/>
                 <EnumerationList><Enumeration value="0" label="A"/>
                 </EnumerationList>
                 <DefaultAlarm><EnumerationAlarmList>
                   <EnumerationAlarm alarmLevel="warning"
                     enumerationLabel="{label}"/>
                 </EnumerationAlarmList></DefaultAlarm>
               </EnumeratedParameterType></ParameterTypeSet>
               <ParameterSet><Parameter name="X" parameterTypeRef="E"/>
               </ParameterSet>
               <ContainerSet><SequenceContainer name="P"><EntryList>
                 <ParameterRefEntry parameterRef="X"/>
               </EntryList></SequenceContainer></ContainerSet>
             </TelemetryMetaData></SpaceSystem>"#
        )
    };
    let msg = refusal(&alarmed("NOPE"));
    assert!(
        msg.contains(
            "type /Sat/E: its DefaultAlarm has an alarm on 'NOPE', which is \
             not one of its labels"
        ),
        "{msg}"
    );
    read(&alarmed("A"));
}

#[test]
fn string_constraints_are_refused_by_default() {
    let msg = refusal(
        r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
             name="Sat"><TelemetryMetaData>
           <ParameterTypeSet>
             <StringParameterType name="S" restrictionPattern="^A">
               <StringDataEncoding><SizeInBits><Fixed>
                 <FixedValue>32</FixedValue></Fixed>
                 <TerminationChar>00</TerminationChar></SizeInBits>
               </StringDataEncoding>
             </StringParameterType>
           </ParameterTypeSet>
           <ParameterSet><Parameter name="X" parameterTypeRef="S"/>
           </ParameterSet>
           <ContainerSet><SequenceContainer name="P"><EntryList>
             <ParameterRefEntry parameterRef="X"/>
           </EntryList></SequenceContainer></ContainerSet>
         </TelemetryMetaData></SpaceSystem>"#,
    );
    assert!(
        msg.contains(
            "type /Sat/S: a restrictionPattern, '^A', which XTCE gives no \
             syntax for"
        ),
        "{msg}"
    );
}

#[test]
fn commanding_behaviour_is_reported_without_a_warning() {
    let m = Mission::read_from_with(
        numbered([mission(
            "",
            r#"<MetaCommandSet><MetaCommand name="Go">
             <CommandContainer name="GoC"><EntryList/></CommandContainer>
             <DefaultSignificance consequenceLevel="vital"/>
             <Interlock/>
           </MetaCommand>
           <BlockMetaCommand name="Twice"><MetaCommandStepList>
             <MetaCommandStep metaCommandRef="Go"/>
             <MetaCommandStep metaCommandRef="Go"/>
           </MetaCommandStepList></BlockMetaCommand></MetaCommandSet>"#,
        )
        .as_bytes()]),
        // A significance is refused unless significance-confirm is given
        // a reading (contradictory 91), which tcsxtce-0 doesn't give: the
        // issue came after it. confirm-optional is the closest to what
        // tcs-xtce 0 did, which left confirming to the commanding system.
        &tcsxtce_parse::dynxtce::Resolutions::parse([
            TCSXTCE_0,
            "significance-confirm:confirm-optional",
        ])
        .unwrap(),
    )
    .unwrap();
    assert_eq!(m.unsupported(), Vec::<String>::new());
    // A significance, an Interlock and a block are reported as data, not
    // ignored.
    assert_eq!(m.warnings(), Vec::<String>::new());
}

/// A mission whose container P has a relative time R and an 8-bit
/// unsigned X of ValidRange 0 to 100, then Y, included when a comparison
/// holds.
///
/// # Arguments
///
/// * `cmp` - The Comparison's attributes.
///
/// # Returns
///
/// The mission's document.
fn compared(cmp: &str) -> String {
    format!(
        r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
             name="Sat"><TelemetryMetaData>
           <ParameterTypeSet>
             <IntegerParameterType name="U8" signed="false">
               <IntegerDataEncoding sizeInBits="8"/>
               <ValidRange minInclusive="0" maxInclusive="100"/>
             </IntegerParameterType>
             <RelativeTimeParameterType name="T"><Encoding>
               <FloatDataEncoding sizeInBits="32"/>
             </Encoding></RelativeTimeParameterType>
           </ParameterTypeSet>
           <ParameterSet><Parameter name="R" parameterTypeRef="T"/>
             <Parameter name="X" parameterTypeRef="U8"/>
             <Parameter name="Y" parameterTypeRef="U8"/></ParameterSet>
           <ContainerSet><SequenceContainer name="P"><EntryList>
             <ParameterRefEntry parameterRef="R"/>
             <ParameterRefEntry parameterRef="X"/>
             <ParameterRefEntry parameterRef="Y"><IncludeCondition>
               <Comparison {cmp}/></IncludeCondition></ParameterRefEntry>
           </EntryList></SequenceContainer></ContainerSet>
         </TelemetryMetaData></SpaceSystem>"#
    )
}

#[test]
fn values_in_xtces_forms() {
    // A relative time is an xs:duration.
    let m = read(&compared(r#"parameterRef="R" value="PT1M30.5S""#));
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    // 90.5 as a binary32 is 42B5 0000.
    m.unpack(p, &[0x42, 0xB5, 0, 0, 1, 2], &mut scratch)
        .unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let y = m.parameter(m.top(), "/Sat/Y").unwrap();
    assert_eq!(store.get(y), Some(Datum::Int(2)));
    for (cmp, why) in [
        // A time is an xs:duration or an xs:dateTime, never a number.
        (
            r#"parameterRef="R" value="5""#,
            "value '5' does not fit float type /Sat/T",
        ),
        (
            r#"parameterRef="X" value="0x7G""#,
            "value '0x7G' does not fit int type /Sat/U8",
        ),
        (
            r#"parameterRef="X" value="200""#,
            "value '200' is outside the ValidRange of type /Sat/U8",
        ),
        (
            r#"parameterRef="X" value="300""#,
            "value '300' is outside what the encoding of type /Sat/U8 holds",
        ),
        (
            r#"parameterRef="R" value="PT""#,
            "value 'PT' does not fit float type /Sat/T",
        ),
    ] {
        let msg = refusal(&compared(cmp));
        assert!(msg.contains(why), "{msg}");
    }
}

#[test]
fn a_repeat_count_of_zero_is_refused() {
    // XTCE: a RepeatEntry Count "must be positive".
    let m = read(
        r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
             name="Sat"><TelemetryMetaData>
           <ParameterTypeSet><IntegerParameterType name="U8" signed="false">
             <IntegerDataEncoding sizeInBits="8"/>
           </IntegerParameterType></ParameterTypeSet>
           <ParameterSet><Parameter name="N" parameterTypeRef="U8"/>
             <Parameter name="X" parameterTypeRef="U8"/></ParameterSet>
           <ContainerSet><SequenceContainer name="P"><EntryList>
             <ParameterRefEntry parameterRef="N"/>
             <ParameterRefEntry parameterRef="X"><RepeatEntry><Count>
               <DynamicValue><ParameterInstanceRef parameterRef="N"/>
               </DynamicValue></Count></RepeatEntry></ParameterRefEntry>
           </EntryList></SequenceContainer></ContainerSet>
         </TelemetryMetaData></SpaceSystem>"#,
    );
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    assert!(m.unpack(p, &[2, 7, 8], &mut scratch).is_ok());
    assert!(matches!(
        m.unpack(p, &[0], &mut scratch),
        Err(RunError::Packet(CodecError {
            error: PacketError::BadSize { .. },
            ..
        }))
    ));
}

#[test]
fn a_check_wider_than_its_field_is_refused_on_request() {
    // Undefined 26: check-size:reject refuses it, and tcsxtce-0 too, as
    // tcs-xtce 0 did; low-bits cuts it to the field.
    let text = r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
             name="Sat"><TelemetryMetaData>
           <ParameterTypeSet><IntegerParameterType name="U8" signed="false">
             <IntegerDataEncoding sizeInBits="8"/>
           </IntegerParameterType></ParameterTypeSet>
           <ParameterSet><Parameter name="A" parameterTypeRef="U8"/>
             <Parameter name="K" parameterTypeRef="U8"/></ParameterSet>
           <ContainerSet><SequenceContainer name="P">
             <BinaryEncoding><ErrorDetectCorrect>
               <CRC width="16" parameterRef="K">
                 <Polynomial>1021</Polynomial></CRC>
             </ErrorDetectCorrect></BinaryEncoding>
             <EntryList><ParameterRefEntry parameterRef="A"/>
               <ParameterRefEntry parameterRef="K"/></EntryList>
           </SequenceContainer></ContainerSet>
         </TelemetryMetaData></SpaceSystem>"#;
    let reject = tcsxtce_parse::dynxtce::Resolutions::parse([
        "all:tcsxtce-0",
        "check-size:reject",
    ])
    .unwrap();
    let msg =
        match Mission::read_from_with(numbered([text.as_bytes()]), &reject) {
            Ok(m) => m.unsupported().join("\n"),
            Err(e) => e.render(Spelling::CommandLine),
        };
    assert!(
        msg.contains(
            "the 16-bit value of its CRC is larger than its 8-bit field K"
        ),
        "{msg}"
    );
    let pinned = refusal(text);
    assert!(
        pinned.contains("check-size:tcsxtce-0 rejects it"),
        "{pinned}"
    );
    let low = tcsxtce_parse::dynxtce::Resolutions::parse([
        "all:tcsxtce-0",
        "check-size:low-bits",
    ])
    .unwrap();
    let m = Mission::read_from_with(numbered([text.as_bytes()]), &low).unwrap();
    assert_eq!(m.unsupported().join("\n"), "");
}

#[test]
fn negative_locations_draw_a_warning() {
    let m = read(
        r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
             name="Sat"><TelemetryMetaData>
           <ParameterTypeSet><IntegerParameterType name="U8" signed="false">
             <IntegerDataEncoding sizeInBits="8"/>
           </IntegerParameterType></ParameterTypeSet>
           <ParameterSet><Parameter name="A" parameterTypeRef="U8"/>
             <Parameter name="B" parameterTypeRef="U8"/></ParameterSet>
           <ContainerSet><SequenceContainer name="P"><EntryList>
             <ParameterRefEntry parameterRef="A"/>
             <ParameterRefEntry parameterRef="B">
               <LocationInContainerInBits referenceLocation="containerStart">
                 <FixedValue>-8</FixedValue>
               </LocationInContainerInBits></ParameterRefEntry>
           </EntryList></SequenceContainer></ContainerSet>
         </TelemetryMetaData></SpaceSystem>"#,
    );
    assert_eq!(
        m.warnings(),
        ["container /Sat/P: an entry located -8 bits from its \
             containerStart, before the container, which XTCE says is \
             likely an error"]
    );
}

#[test]
fn a_store_starts_with_the_initial_values() {
    // As in Yamcs's PUS document, where ackflags has initialValue="7".
    let m = read(&mission(
        "",
        r#"<ArgumentTypeSet>
             <IntegerArgumentType name="uint4" signed="false"
                                  initialValue="3">
               <IntegerDataEncoding sizeInBits="4"/>
             </IntegerArgumentType>
           </ArgumentTypeSet>
           <MetaCommandSet><MetaCommand name="Go"><ArgumentList>
             <Argument name="ackflags" argumentTypeRef="uint4"
                       initialValue="7"/>
             <Argument name="spare" argumentTypeRef="uint4"/>
           </ArgumentList><CommandContainer name="GoC"><EntryList>
             <ArgumentRefEntry argumentRef="ackflags"/>
             <ArgumentRefEntry argumentRef="spare"/>
           </EntryList></CommandContainer></MetaCommand></MetaCommandSet>"#,
    ));
    let go = m.meta_command(m.top(), "/Sat/Go").unwrap();
    let ack = m.argument(go, "ackflags").unwrap();
    let spare = m.argument(go, "spare").unwrap();
    let mut store = m.store();
    // The argument's own, then its type's.
    assert_eq!(store.get(ack), Some(Datum::Int(7)));
    assert_eq!(store.get(spare), Some(Datum::Int(3)));
    let mut out = Buffer::with_capacity(16);
    assert_eq!(m.pack(go, &store, &mut out).unwrap(), &[0x73]);
    store.set(ack, Datum::Int(1)).unwrap();
    assert_eq!(m.pack(go, &store, &mut out).unwrap(), &[0x13]);
    let msg = refusal(&mission(
        "",
        r#"<ArgumentTypeSet>
             <IntegerArgumentType name="uint4" signed="false">
               <IntegerDataEncoding sizeInBits="4"/>
             </IntegerArgumentType>
           </ArgumentTypeSet>
           <MetaCommandSet><MetaCommand name="Go"><ArgumentList>
             <Argument name="ackflags" argumentTypeRef="uint4"
                       initialValue="16"/>
           </ArgumentList><CommandContainer name="GoC"><EntryList>
             <ArgumentRefEntry argumentRef="ackflags"/>
           </EntryList></CommandContainer></MetaCommand></MetaCommandSet>"#,
    ));
    assert!(
        msg.contains(
            "argument /Sat/Go#ackflags's initialValue: value '16' is outside \
             what the encoding of type /Sat/uint4 holds"
        ),
        "{msg}"
    );
}

#[test]
fn duplicate_names_are_refused() {
    let types = r#"<ParameterTypeSet><IntegerParameterType name="T">
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType></ParameterTypeSet>"#;
    let msg = refusal(&format!(
        r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
             name="Sat"><TelemetryMetaData>{types}</TelemetryMetaData>
           <CommandMetaData>{types}</CommandMetaData></SpaceSystem>"#
    ));
    assert!(
        msg.contains("is identified by 'T', as an earlier one is"),
        "{msg}"
    );
    let msg = refusal(&mission(
        "",
        r#"<ArgumentTypeSet><IntegerArgumentType name="T">
             <IntegerDataEncoding sizeInBits="8"/>
           </IntegerArgumentType></ArgumentTypeSet>
           <MetaCommandSet><MetaCommand name="Go"><ArgumentList>
             <Argument name="A" argumentTypeRef="T"/>
             <Argument name="A" argumentTypeRef="T"/>
           </ArgumentList></MetaCommand></MetaCommandSet>"#,
    ));
    assert!(
        msg.contains("is identified by 'A', as an earlier one is"),
        "{msg}"
    );
    let msg = refusal(&mission(
        "",
        r#"<MetaCommandSet><MetaCommand name="Go"/><MetaCommand name="Go"/>
           </MetaCommandSet>"#,
    ));
    assert!(
        msg.contains("is identified by 'Go', as an earlier one is"),
        "{msg}"
    );
}

#[test]
fn names_follow_the_schemas_name_type() {
    // The schema's NameType: no '.', '[', ']', ':', '/' or white space.
    for name in ["a.b", "a b", "a:b", "a[0]", ""] {
        let msg = refusal(&mission(
            &format!(
                r#"<ParameterTypeSet><IntegerParameterType name="T">
                     <IntegerDataEncoding sizeInBits="8"/>
                   </IntegerParameterType></ParameterTypeSet>
                   <ParameterSet><Parameter name="{name}"
                     parameterTypeRef="T"/></ParameterSet>"#
            ),
            "",
        ));
        // The check against the schema refuses it, first.
        assert!(msg.contains("which isn't a name"), "{name}: {msg}");
    }
}

/// Reads a mission with one Parameter of the given name.
///
/// # Arguments
///
/// * `name` - The name, as it goes between the quotes of the attribute.
///
/// # Returns
///
/// Nothing if the document was read.
///
/// # Errors
///
/// The refusal's text, if it was refused.
fn read_named_parameter(name: &str) -> Result<(), String> {
    let text = mission(
        &format!(
            r#"<ParameterTypeSet><IntegerParameterType name="T">
                 <IntegerDataEncoding sizeInBits="8"/>
               </IntegerParameterType></ParameterTypeSet>
               <ParameterSet><Parameter name="{name}"
                 parameterTypeRef="T"/></ParameterSet>"#
        ),
        "",
    );
    match Mission::read_from_with(numbered([text.as_bytes()]), &old()) {
        Ok(_) => Ok(()),
        Err(e) => Err(e.render(Spelling::CommandLine)),
    }
}

#[test]
fn names_may_hold_white_space_the_schema_does_not_refuse() {
    // NameType's pattern `[^.\[\]:/ \t]+` refuses a space and a tab, and
    // the normalizedString it restricts turns a carriage return and a
    // line feed into spaces before the pattern applies; it allows every
    // other character, Unicode white space such as a no-break space
    // (U+00A0) and an em space (U+2003) among them.
    for name in ["a&#xA0;b", "a&#x2003;b", "a&#x85;b", "&#xA0;"] {
        if let Err(msg) = read_named_parameter(name) {
            panic!("{name}: refused: {msg}");
        }
    }
}

#[test]
fn names_refuse_the_white_space_the_schema_refuses() {
    // A space, a tab, and a carriage return and a line feed, which
    // normalizedString makes spaces: written as character references,
    // which XML leaves as they are.
    for name in ["a b", "a&#9;b", "a&#xD;b", "a&#xA;b"] {
        match read_named_parameter(name) {
            Err(msg) => {
                assert!(msg.contains("which isn't a name"), "{name}: {msg}")
            }
            Ok(()) => panic!("{name}: read, and should be refused"),
        }
    }
}

#[test]
fn name_characters_rejects_what_only_the_schema_allows() {
    // The schema's NameType allows every character but those above; the
    // specification's "Note on Names" only letters, digits, '_', '-' and
    // '\' (contradictory 32).
    let param = |name: &str| {
        mission(
            &format!(
                r#"<ParameterTypeSet><IntegerParameterType name="T">
                     <IntegerDataEncoding sizeInBits="8"/>
                   </IntegerParameterType></ParameterTypeSet>
                   <ParameterSet><Parameter name="{name}"
                     parameterTypeRef="T"/></ParameterSet>"#
            ),
            "",
        )
    };
    let fine = param(r"Az_09-\x");
    for name in ["a%b", "caf\u{e9}", "a$b", "#1"] {
        xtce::assert_rejects(&param(name), &fine, "name-characters:reject");
        let got =
            xtce::resolved(&param(name), "name-characters:reject").unwrap_err();
        assert!(got.contains("(contradictory 32)"), "{got}");
        assert!(got.contains("its other resolution, permissive"), "{got}");
        let ok = xtce::resolved(&param(name), "name-characters:permissive");
        assert_eq!(ok, Ok(()), "{name}");
    }
    // A SpaceSystem's, an argument's and a member's name alike.
    let system = mission("", "").replace(r#"name="Sat""#, r#"name="S@t""#);
    xtce::assert_rejected(&system, "name-characters:reject");
    let argument = mission(
        "",
        r#"<ArgumentTypeSet><IntegerArgumentType name="A">
             <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
           </ArgumentTypeSet><MetaCommandSet><MetaCommand name="Go">
             <ArgumentList><Argument name="a+b" argumentTypeRef="A"/>
             </ArgumentList></MetaCommand></MetaCommandSet>"#,
    );
    xtce::assert_rejected(&argument, "name-characters:reject");
    let member = mission(
        r#"<ParameterTypeSet><IntegerParameterType name="T">
             <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
           <AggregateParameterType name="G"><MemberList>
             <Member name="m!" typeRef="T"/></MemberList>
           </AggregateParameterType></ParameterTypeSet>
           <ParameterSet><Parameter name="P" parameterTypeRef="G"/>
           </ParameterSet><ContainerSet><SequenceContainer name="C">
             <EntryList><ParameterRefEntry parameterRef="P"/></EntryList>
           </SequenceContainer></ContainerSet>"#,
        "",
    );
    xtce::assert_rejected(&member, "name-characters:reject");
}

#[test]
fn containers_share_one_namespace() {
    // The Element Description (3.3.2) puts a ContainerSet's, a
    // CommandContainerSet's and each MetaCommand's containers in one
    // namespace, so a name given twice among them is an issue.
    let tm = r#"<ContainerSet><SequenceContainer name="C">
        <EntryList/></SequenceContainer></ContainerSet>"#;
    let msg = refusal(&mission(
        tm,
        r#"<MetaCommandSet><MetaCommand name="Go">
             <CommandContainer name="C"><EntryList/></CommandContainer>
           </MetaCommand></MetaCommandSet>"#,
    ));
    assert!(
        msg.contains("SpaceSystem /Sat: two containers are named 'C'"),
        "{msg}"
    );
    let msg = refusal(&mission(
        "",
        r#"<MetaCommandSet><MetaCommand name="Go">
             <CommandContainer name="C"><EntryList/></CommandContainer>
           </MetaCommand></MetaCommandSet>
           <CommandContainerSet><CommandContainer name="C"><EntryList/>
           </CommandContainer></CommandContainerSet>"#,
    ));
    assert!(
        msg.contains("SpaceSystem /Sat: two containers are named 'C'"),
        "{msg}"
    );
}

#[test]
fn a_value_too_large_is_cut_on_request() {
    // Two annotations refuse a value outside the field; a third cuts it
    // to the field's bits (contradictory 11): 300 in 8 bits is 44.
    let text = compared(r#"parameterRef="X" value="300""#);
    let resolve = tcsxtce_parse::dynxtce::Resolutions::parse([
        TCSXTCE_0,
        "compare-range:truncate",
    ])
    .unwrap();
    let m =
        Mission::read_from_with(numbered([text.as_bytes()]), &resolve).unwrap();
    assert_eq!(m.unsupported(), Vec::<String>::new());
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let y = m.parameter(m.top(), "/Sat/Y").unwrap();
    for (x, want) in [(44, Some(Datum::Int(7))), (45, None)] {
        let mut scratch = m.scratch();
        m.unpack(p, &[0, 0, 0, 0, x, 7], &mut scratch).unwrap();
        let mut store = m.store();
        store.commit(&scratch).unwrap();
        assert_eq!(store.get(y), want, "X = {x}");
    }
}

#[test]
fn an_argument_compares_raw_by_default_on_request() {
    // The schema reads useCalibratedValue alike for parameters and
    // arguments; the Element Description reverses it for command
    // arguments (contradictory 38). X is engineering 10 * raw; Y is
    // sent when X equals 50.
    let text = mission(
        "",
        r#"<ArgumentTypeSet>
             <IntegerArgumentType name="T" signed="false">
               <IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
                 <PolynomialCalibrator>
                   <Term coefficient="10" exponent="1"/>
                 </PolynomialCalibrator>
               </DefaultCalibrator></IntegerDataEncoding>
             </IntegerArgumentType>
             <IntegerArgumentType name="U" signed="false">
               <IntegerDataEncoding sizeInBits="8"/>
             </IntegerArgumentType>
           </ArgumentTypeSet>
           <MetaCommandSet><MetaCommand name="Go">
             <ArgumentList>
               <Argument name="X" argumentTypeRef="T"/>
               <Argument name="Y" argumentTypeRef="U"/>
             </ArgumentList>
             <CommandContainer name="GoC"><EntryList>
               <ArgumentRefEntry argumentRef="X"/>
               <ArgumentRefEntry argumentRef="Y"><IncludeCondition>
                 <Comparison value="50">
                   <ArgumentInstanceRef argumentRef="X"/>
                 </Comparison></IncludeCondition></ArgumentRefEntry>
             </EntryList></CommandContainer>
           </MetaCommand></MetaCommandSet>"#,
    );
    let sent = |rule: &str, x: i128| {
        // Y, given, is dropped where it is left out (undefined 97).
        let resolve = tcsxtce_parse::dynxtce::Resolutions::parse([
            TCSXTCE_0,
            rule,
            "excluded-value:ignore",
        ])
        .unwrap();
        let m = Mission::read_from_with(numbered([text.as_bytes()]), &resolve)
            .unwrap();
        assert_eq!(m.unsupported(), Vec::<String>::new());
        let go = m.meta_command(m.top(), "/Sat/Go").unwrap();
        let mut store = m.store();
        store
            .set(m.argument(go, "X").unwrap(), Datum::Int(x))
            .unwrap();
        store
            .set(m.argument(go, "Y").unwrap(), Datum::Int(7))
            .unwrap();
        let mut out = Buffer::with_capacity(4);
        m.pack(go, &store, &mut out).unwrap().to_vec()
    };
    // Calibrated by default: engineering 50 is raw 5.
    assert_eq!(sent("argument-calibrated:as-telemetry", 50), [5, 7]);
    assert_eq!(sent("argument-calibrated:as-telemetry", 500), [50]);
    // Raw by default: raw 50 is engineering 500.
    let reversed = "argument-calibrated:reversed-for-commands";
    assert_eq!(sent(reversed, 500), [50, 7]);
    assert_eq!(sent(reversed, 50), [5]);
}

#[test]
fn a_label_compared_raw_under_reversed_for_commands_is_refused() {
    // Under argument-calibrated:reversed-for-commands a comparison on an
    // argument without useCalibratedValue="false" reads the raw value,
    // which for an enumeration is an integer, so a label such as ON is
    // refused when the document is read; the raw 1 is taken.
    let doc = |value: &str| {
        mission(
            "",
            &format!(
                r#"<ArgumentTypeSet>
             <EnumeratedArgumentType name="E">
               <IntegerDataEncoding sizeInBits="8"/>
               <EnumerationList>
                 <Enumeration value="0" label="OFF"/>
                 <Enumeration value="1" label="ON"/>
               </EnumerationList>
             </EnumeratedArgumentType>
             <IntegerArgumentType name="U" signed="false">
               <IntegerDataEncoding sizeInBits="8"/>
             </IntegerArgumentType>
           </ArgumentTypeSet>
           <MetaCommandSet><MetaCommand name="Go">
             <ArgumentList>
               <Argument name="X" argumentTypeRef="E"/>
               <Argument name="Y" argumentTypeRef="U"/>
             </ArgumentList>
             <CommandContainer name="GoC"><EntryList>
               <ArgumentRefEntry argumentRef="X"/>
               <ArgumentRefEntry argumentRef="Y"><IncludeCondition>
                 <Comparison value="{value}">
                   <ArgumentInstanceRef argumentRef="X"/>
                 </Comparison></IncludeCondition></ArgumentRefEntry>
             </EntryList></CommandContainer>
           </MetaCommand></MetaCommandSet>"#
            ),
        )
    };
    let read_as = |rule: &str, value: &str| {
        let resolve =
            tcsxtce_parse::dynxtce::Resolutions::parse([TCSXTCE_0, rule])
                .unwrap();
        Mission::read_from_with(numbered([doc(value).as_bytes()]), &resolve)
            .map(|m| m.unsupported())
            .map_err(|e| e.to_string())
    };
    let reversed = "argument-calibrated:reversed-for-commands";
    let e = read_as(reversed, "ON").unwrap_err();
    assert!(e.contains("value 'ON' does not fit the raw value"), "{e}");
    assert_eq!(read_as(reversed, "1"), Ok(Vec::new()));
    let as_telemetry = "argument-calibrated:as-telemetry";
    assert_eq!(read_as(as_telemetry, "ON"), Ok(Vec::new()));
}

#[test]
fn a_float_is_compared_at_its_fields_precision_on_request() {
    // Nothing says at what precision a float is compared (undefined 49).
    // 0.1 as a binary32 is 3DCC CCCD, which isn't 0.1 as a double.
    let text = r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
             name="Sat"><TelemetryMetaData>
           <ParameterTypeSet>
             <FloatParameterType name="F">
               <FloatDataEncoding sizeInBits="32"/></FloatParameterType>
             <IntegerParameterType name="U8" signed="false">
               <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
           </ParameterTypeSet>
           <ParameterSet><Parameter name="X" parameterTypeRef="F"/>
             <Parameter name="Y" parameterTypeRef="U8"/></ParameterSet>
           <ContainerSet><SequenceContainer name="P"><EntryList>
             <ParameterRefEntry parameterRef="X"/>
             <ParameterRefEntry parameterRef="Y"><IncludeCondition>
               <Comparison parameterRef="X" value="0.1"/></IncludeCondition>
             </ParameterRefEntry>
           </EntryList></SequenceContainer></ContainerSet>
         </TelemetryMetaData></SpaceSystem>"#;
    let y_of = |rule: &str| {
        let resolve =
            tcsxtce_parse::dynxtce::Resolutions::parse([TCSXTCE_0, rule])
                .unwrap();
        let m = Mission::read_from_with(numbered([text.as_bytes()]), &resolve)
            .unwrap();
        assert_eq!(m.unsupported(), Vec::<String>::new());
        let p = m.container(m.top(), "/Sat/P").unwrap();
        let mut scratch = m.scratch();
        m.unpack(p, &[0x3D, 0xCC, 0xCC, 0xCD, 7], &mut scratch)
            .unwrap();
        let mut store = m.store();
        store.commit(&scratch).unwrap();
        let y = store.get(m.parameter(m.top(), "/Sat/Y").unwrap());
        y == Some(Datum::Int(7))
    };
    assert!(!y_of("float-compare:double"));
    assert!(y_of("float-compare:encoded"));
}

#[test]
fn a_label_of_several_values_orders_by_its_first_on_request() {
    // Nothing says how such a label orders (undefined 50). OFF is raw 0
    // and 9, its first Enumeration 0, so M > OFF is M > 0.
    let text = LABELLED.replace(
        r#"<Comparison parameterRef="M" value="ON"/>"#,
        r#"<Comparison parameterRef="M" comparisonOperator="&gt;"
          value="OFF"/>"#,
    );
    let why = refusal(&text);
    assert!(why.contains("enum-order:first-value"), "{why}");
    let resolve = tcsxtce_parse::dynxtce::Resolutions::parse([
        TCSXTCE_0,
        "enum-order:first-value",
    ])
    .unwrap();
    let m =
        Mission::read_from_with(numbered([text.as_bytes()]), &resolve).unwrap();
    assert_eq!(m.unsupported(), Vec::<String>::new());
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let x = m.parameter(m.top(), "/Sat/X").unwrap();
    for (raw, want) in [(0, None), (3, Some(Datum::Int(7)))] {
        let mut scratch = m.scratch();
        let data: &[u8] = if raw == 0 { &[0] } else { &[3, 7] };
        m.unpack(p, data, &mut scratch).unwrap();
        let mut store = m.store();
        store.commit(&scratch).unwrap();
        assert_eq!(store.get(x), want, "raw {raw}");
    }
}

#[test]
fn a_one_bit_twos_complement_integer_holds_0_and_minus_1_on_request() {
    // Nothing says what a 1-bit signed integer is (undefined 21).
    let text = r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
             name="Sat"><TelemetryMetaData>
           <ParameterTypeSet><IntegerParameterType name="S1">
             <IntegerDataEncoding sizeInBits="1" encoding="twosComplement"/>
           </IntegerParameterType>
           <IntegerParameterType name="U7" signed="false">
             <IntegerDataEncoding sizeInBits="7"/></IntegerParameterType>
           </ParameterTypeSet>
           <ParameterSet><Parameter name="X" parameterTypeRef="S1"/>
             <Parameter name="Y" parameterTypeRef="U7"/></ParameterSet>
           <ContainerSet><SequenceContainer name="P"><EntryList>
             <ParameterRefEntry parameterRef="X"/>
             <ParameterRefEntry parameterRef="Y"/>
           </EntryList></SequenceContainer></ContainerSet>
         </TelemetryMetaData></SpaceSystem>"#;
    let why = refusal(text);
    assert!(why.contains("signed-one-bit:twos"), "{why}");
    let resolve = tcsxtce_parse::dynxtce::Resolutions::parse([
        TCSXTCE_0,
        "signed-one-bit:twos",
    ])
    .unwrap();
    let m =
        Mission::read_from_with(numbered([text.as_bytes()]), &resolve).unwrap();
    assert_eq!(m.unsupported(), Vec::<String>::new());
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let x = m.parameter(m.top(), "/Sat/X").unwrap();
    for (byte, want) in [(0x85u8, -1), (0x05, 0)] {
        let mut scratch = m.scratch();
        m.unpack(p, &[byte], &mut scratch).unwrap();
        let mut store = m.store();
        store.commit(&scratch).unwrap();
        assert_eq!(store.get(x), Some(Datum::Int(want)), "{byte:#x}");
        let mut out = Buffer::with_capacity(1);
        assert_eq!(m.pack(p, &store, &mut out).unwrap(), &[byte]);
    }
    // 1 is outside what the field holds: refused when it is set.
    let mut store = m.store();
    assert!(matches!(
        store.set(x, Datum::Int(1)),
        Err(tcsxtce_parse::dynxtce::SetError::Range { .. })
    ));
}

/// A container P holding an enumeration M whose labels' ranges overlap,
/// LOW 0 to 10 and HIGH 5 to 20; then X when M is HIGH.
const OVERLAPPING: &str = r#"<SpaceSystem
    xmlns="http://www.omg.org/spec/XTCE/20250214" name="Sat">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <EnumeratedParameterType name="E">
        <IntegerDataEncoding sizeInBits="8"/>
        <EnumerationList>
          <Enumeration value="0" maxValue="10" label="LOW"/>
          <Enumeration value="5" maxValue="20" label="HIGH"/>
        </EnumerationList>
      </EnumeratedParameterType>
      <IntegerParameterType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="M" parameterTypeRef="E"/>
      <Parameter name="X" parameterTypeRef="U8"/>
    </ParameterSet>
    <ContainerSet><SequenceContainer name="P"><EntryList>
      <ParameterRefEntry parameterRef="M"/>
      <ParameterRefEntry parameterRef="X"><IncludeCondition>
        <Comparison parameterRef="M" value="HIGH"/>
      </IncludeCondition></ParameterRefEntry>
    </EntryList></SequenceContainer></ContainerSet>
  </TelemetryMetaData>
</SpaceSystem>"#;

#[test]
fn overlapping_labels_take_the_first_on_request() {
    // Nothing says which label a raw value in two ranges has
    // (undefined 20).
    let why = refusal(OVERLAPPING);
    assert!(why.contains("cannot be duplicated"), "{why}");
    let resolve = tcsxtce_parse::dynxtce::Resolutions::parse([
        TCSXTCE_0,
        "enum-overlap:first",
    ])
    .unwrap();
    let m =
        Mission::read_from_with(numbered([OVERLAPPING.as_bytes()]), &resolve)
            .unwrap();
    assert_eq!(m.unsupported(), Vec::<String>::new());
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let x = m.parameter(m.top(), "/Sat/X").unwrap();
    // 7 is in both, so LOW; 15 is HIGH alone.
    for (data, want) in [(&[7u8][..], None), (&[15, 3], Some(Datum::Int(3)))] {
        let mut scratch = m.scratch();
        m.unpack(p, data, &mut scratch).unwrap();
        let mut store = m.store();
        store.commit(&scratch).unwrap();
        assert_eq!(store.get(x), want, "{data:?}");
    }
    // A value attribute given twice is still refused.
    let twice =
        OVERLAPPING.replace(r#"value="5" maxValue="20""#, r#"value="0""#);
    let why = Mission::read_from_with(numbered([twice.as_bytes()]), &resolve)
        .map(|m| m.unsupported().join("\n"))
        .unwrap_or_else(|e| e.render(Spelling::CommandLine));
    assert!(why.contains("cannot be duplicated"), "{why}");
}
