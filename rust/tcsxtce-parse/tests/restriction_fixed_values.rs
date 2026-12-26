//! Unpacks packets of containers derived from an abstract header whose
//! RestrictionCriteria fix some of the header's entries with `==`: once
//! the scratch is committed, each fixed entry keeps the raw and
//! engineering values the packet held, as any other entry does.

use tcsxtce_parse::dynxtce::{numbered, Datum, Mission, Resolutions};

/// An abstract Header of an Apid, a Kind and a calibrated Level, and
/// containers derived from it: Sub1 by a ComparisonList on Apid and Kind,
/// Sub2 by a BooleanExpression on Kind alone, and Full by Level's
/// engineering value.
const DOC: &str = r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
    name="Demo">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="U8" signed="false" sizeInBits="8">
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType>
      <FloatParameterType name="LevelType">
        <IntegerDataEncoding sizeInBits="16">
          <DefaultCalibrator>
            <PolynomialCalibrator>
              <Term coefficient="0.001" exponent="1"/>
            </PolynomialCalibrator>
          </DefaultCalibrator>
        </IntegerDataEncoding>
      </FloatParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="Apid" parameterTypeRef="U8"/>
      <Parameter name="Kind" parameterTypeRef="U8"/>
      <Parameter name="Level" parameterTypeRef="LevelType"/>
      <Parameter name="Z" parameterTypeRef="U8"/>
    </ParameterSet>
    <ContainerSet>
      <SequenceContainer name="Header" abstract="true">
        <EntryList>
          <ParameterRefEntry parameterRef="Apid"/>
          <ParameterRefEntry parameterRef="Kind"/>
          <ParameterRefEntry parameterRef="Level"/>
        </EntryList>
      </SequenceContainer>
      <SequenceContainer name="Sub1">
        <EntryList>
          <ParameterRefEntry parameterRef="Z"/>
        </EntryList>
        <BaseContainer containerRef="Header">
          <RestrictionCriteria>
            <ComparisonList>
              <Comparison parameterRef="Apid" value="5"/>
              <Comparison parameterRef="Kind" value="1"/>
            </ComparisonList>
          </RestrictionCriteria>
        </BaseContainer>
      </SequenceContainer>
      <SequenceContainer name="Sub2">
        <EntryList/>
        <BaseContainer containerRef="Header">
          <RestrictionCriteria>
            <BooleanExpression>
              <Condition>
                <ParameterInstanceRef parameterRef="Kind"/>
                <ComparisonOperator>==</ComparisonOperator>
                <Value>2</Value>
              </Condition>
            </BooleanExpression>
          </RestrictionCriteria>
        </BaseContainer>
      </SequenceContainer>
      <SequenceContainer name="Full">
        <EntryList/>
        <BaseContainer containerRef="Header">
          <RestrictionCriteria>
            <Comparison parameterRef="Level" value="28.0"/>
          </RestrictionCriteria>
        </BaseContainer>
      </SequenceContainer>
    </ContainerSet>
  </TelemetryMetaData>
</SpaceSystem>"#;

/// Reads the document, with every open point read as tcs-xtce 0 read it,
/// as the conformance suite's adapter reads documents.
///
/// # Returns
///
/// The mission.
fn mission() -> Mission {
    let r = Resolutions::parse(["all:tcsxtce-0"]).unwrap();
    Mission::read_from_with(numbered([DOC.as_bytes()]), &r).unwrap()
}

/// An entry's raw and engineering values, as `Debug` shows them, `None`
/// where the store has none.
type Shown = (Option<String>, Option<String>);

/// Unpacks a packet of Header, commits it to a store, and gives the raw
/// and engineering values of each of some entries of the container the
/// packet is.
///
/// # Arguments
///
/// * `m`      - The mission.
/// * `packet` - The packet.
/// * `names`  - The entries' names.
///
/// # Returns
///
/// The path of the container the packet is, and each entry's raw and
/// engineering values, as `Debug` shows them, `None` where the store has
/// none.
fn unpack(m: &Mission, packet: &[u8], names: &[&str]) -> (String, Vec<Shown>) {
    let root = m.container(m.top(), "/Demo/Header").unwrap();
    let mut scratch = m.scratch();
    let node = m.unpack(root, packet, &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let show = |d: Option<Datum<'_>>| d.map(|d| format!("{d:?}"));
    let values = names
        .iter()
        .map(|name| {
            let slot = m.entry_slots(node, name).unwrap().get(0).unwrap();
            (show(store.get_raw(slot).value()), show(store.get(slot)))
        })
        .collect();
    (m.path_of_node(node).to_string(), values)
}

/// Gives the raw and engineering values an uncalibrated integer entry
/// has.
///
/// # Arguments
///
/// * `i` - The integer.
///
/// # Returns
///
/// Both, as `Debug` shows them.
fn int(i: i64) -> Shown {
    let s = Some(format!("Int({i})"));
    (s.clone(), s)
}

#[test]
fn entries_a_comparison_list_fixes_keep_their_values() {
    let m = mission();
    let (path, got) =
        unpack(&m, &[5, 1, 0, 0, 0xaa], &["Apid", "Kind", "Level", "Z"]);
    assert_eq!(path, "/Demo/Sub1");
    let level = (Some("Int(0)".into()), Some("Float(0.0)".into()));
    assert_eq!(got, [int(5), int(1), level, int(0xaa)]);
}

#[test]
fn an_entry_a_boolean_expression_fixes_keeps_its_value() {
    let m = mission();
    let (path, got) = unpack(&m, &[9, 2, 0, 0], &["Apid", "Kind"]);
    assert_eq!(path, "/Demo/Sub2");
    assert_eq!(got, [int(9), int(2)]);
}

#[test]
fn a_calibrated_fixed_entry_keeps_its_raw_value() {
    let m = mission();
    // 28000 raw is 28.0 through the calibrator.
    let (path, got) = unpack(&m, &[0, 0, 0x6d, 0x60], &["Level"]);
    assert_eq!(path, "/Demo/Full");
    let level = (Some("Int(28000)".into()), Some("Float(28.0)".into()));
    assert_eq!(got, [level]);
}
