//! Packs containers with values set raw that other parts of the packet
//! read: an IncludeCondition, as a Comparison, a ComparisonList and on a
//! ContainerRefEntry, and a size. Each reads the engineering value the
//! raw value gives, as decoding the packet would, so that an entry whose
//! condition holds isn't left out.

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{Datum, Mission, Resolutions};

/// Containers whose entries read a value set before them.
const DOC: &str = r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
    name="Demo">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="Byte" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType>
      <FloatParameterType name="Half">
        <IntegerDataEncoding sizeInBits="8">
          <DefaultCalibrator>
            <PolynomialCalibrator>
              <Term coefficient="0.5" exponent="1"/>
            </PolynomialCalibrator>
          </DefaultCalibrator>
        </IntegerDataEncoding>
      </FloatParameterType>
      <IntegerParameterType name="HalfCount" signed="false">
        <IntegerDataEncoding sizeInBits="8">
          <DefaultCalibrator>
            <PolynomialCalibrator>
              <Term coefficient="0.5" exponent="1"/>
            </PolynomialCalibrator>
          </DefaultCalibrator>
        </IntegerDataEncoding>
      </IntegerParameterType>
      <BinaryParameterType name="Blob">
        <BinaryDataEncoding>
          <SizeInBits>
            <DynamicValue>
              <ParameterInstanceRef parameterRef="Len"/>
              <LinearAdjustment slope="8"/>
            </DynamicValue>
          </SizeInBits>
        </BinaryDataEncoding>
      </BinaryParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="Flag" parameterTypeRef="Byte"/>
      <Parameter name="Other" parameterTypeRef="Byte"/>
      <Parameter name="Scaled" parameterTypeRef="Half"/>
      <Parameter name="Extra" parameterTypeRef="Byte"/>
      <Parameter name="Tail" parameterTypeRef="Byte"/>
      <Parameter name="Len" parameterTypeRef="HalfCount"/>
      <Parameter name="Data" parameterTypeRef="Blob"/>
    </ParameterSet>
    <ContainerSet>
      <SequenceContainer name="One">
        <EntryList>
          <ParameterRefEntry parameterRef="Flag"/>
          <ParameterRefEntry parameterRef="Extra">
            <IncludeCondition>
              <Comparison parameterRef="Flag" value="1"/>
            </IncludeCondition>
          </ParameterRefEntry>
          <ParameterRefEntry parameterRef="Tail"/>
        </EntryList>
      </SequenceContainer>
      <SequenceContainer name="List">
        <EntryList>
          <ParameterRefEntry parameterRef="Flag"/>
          <ParameterRefEntry parameterRef="Other"/>
          <ParameterRefEntry parameterRef="Extra">
            <IncludeCondition>
              <ComparisonList>
                <Comparison parameterRef="Flag" value="1"/>
                <Comparison parameterRef="Other" value="2"/>
              </ComparisonList>
            </IncludeCondition>
          </ParameterRefEntry>
          <ParameterRefEntry parameterRef="Tail"/>
        </EntryList>
      </SequenceContainer>
      <SequenceContainer name="Inner">
        <EntryList>
          <ParameterRefEntry parameterRef="Extra"/>
        </EntryList>
      </SequenceContainer>
      <SequenceContainer name="Ref">
        <EntryList>
          <ParameterRefEntry parameterRef="Flag"/>
          <ContainerRefEntry containerRef="Inner">
            <IncludeCondition>
              <Comparison parameterRef="Flag" value="1"/>
            </IncludeCondition>
          </ContainerRefEntry>
          <ParameterRefEntry parameterRef="Tail"/>
        </EntryList>
      </SequenceContainer>
      <SequenceContainer name="Calibrated">
        <EntryList>
          <ParameterRefEntry parameterRef="Scaled"/>
          <ParameterRefEntry parameterRef="Extra">
            <IncludeCondition>
              <Comparison parameterRef="Scaled" value="1.0"/>
            </IncludeCondition>
          </ParameterRefEntry>
          <ParameterRefEntry parameterRef="Tail"/>
        </EntryList>
      </SequenceContainer>
      <SequenceContainer name="Sized">
        <EntryList>
          <ParameterRefEntry parameterRef="Len"/>
          <ParameterRefEntry parameterRef="Data"/>
        </EntryList>
      </SequenceContainer>
    </ContainerSet>
  </TelemetryMetaData>
</SpaceSystem>"#;

/// Packs a container with values set raw, or as engineering values.
///
/// # Arguments
///
/// * `path`   - The container's path.
/// * `values` - Each entry's name and value.
/// * `raw`    - Whether they are set raw.
///
/// # Returns
///
/// The packet.
fn pack(path: &str, values: &[(&str, Datum<'_>)], raw: bool) -> Vec<u8> {
    let r = Resolutions::default();
    let m = Mission::read_from_with([DOC.as_bytes()], &r).unwrap();
    let node = m.container(m.top(), path).unwrap();
    let mut store = m.store();
    for (name, v) in values {
        let slot = m.entry_slots(node, name).unwrap().get(0).unwrap();
        match raw {
            true => store.set_raw(slot, *v).unwrap(),
            false => store.set(slot, *v).unwrap(),
        }
    }
    let mut out = Buffer::with_capacity(32);
    match m.pack(node, &store, &mut out) {
        Ok(b) => b.to_vec(),
        Err(e) => panic!("{path}: {}", m.describe(&e)),
    }
}

#[test]
fn a_comparison_reads_a_raw_value() {
    let v = [
        ("Flag", Datum::Int(1)),
        ("Extra", Datum::Int(0xaa)),
        ("Tail", Datum::Int(0xbb)),
    ];
    assert_eq!(pack("/Demo/One", &v, true), [1, 0xaa, 0xbb]);
    assert_eq!(pack("/Demo/One", &v, false), [1, 0xaa, 0xbb]);
    let v = [("Flag", Datum::Int(0)), ("Tail", Datum::Int(0xbb))];
    assert_eq!(pack("/Demo/One", &v, true), [0, 0xbb]);
}

#[test]
fn a_comparison_list_reads_raw_values() {
    let v = [
        ("Flag", Datum::Int(1)),
        ("Other", Datum::Int(2)),
        ("Extra", Datum::Int(0xaa)),
        ("Tail", Datum::Int(0xbb)),
    ];
    assert_eq!(pack("/Demo/List", &v, true), [1, 2, 0xaa, 0xbb]);
    let v = [
        ("Flag", Datum::Int(1)),
        ("Other", Datum::Int(3)),
        ("Tail", Datum::Int(0xbb)),
    ];
    assert_eq!(pack("/Demo/List", &v, true), [1, 3, 0xbb]);
}

#[test]
fn a_container_ref_entry_condition_reads_a_raw_value() {
    let v = [
        ("Flag", Datum::Int(1)),
        ("Extra", Datum::Int(0xaa)),
        ("Tail", Datum::Int(0xbb)),
    ];
    assert_eq!(pack("/Demo/Ref", &v, true), [1, 0xaa, 0xbb]);
}

#[test]
fn a_condition_reads_a_raw_value_calibrated() {
    // Raw 2 is 1.0 through the calibrator; raw 1 is 0.5.
    let v = [
        ("Scaled", Datum::Int(2)),
        ("Extra", Datum::Int(0xaa)),
        ("Tail", Datum::Int(0xbb)),
    ];
    assert_eq!(pack("/Demo/Calibrated", &v, true), [2, 0xaa, 0xbb]);
    let v = [("Scaled", Datum::Int(1)), ("Tail", Datum::Int(0xbb))];
    assert_eq!(pack("/Demo/Calibrated", &v, true), [1, 0xbb]);
}

#[test]
fn a_size_reads_a_raw_value() {
    // Raw 4 is 2.0 through the calibrator: two bytes.
    let v = [("Len", Datum::Int(4)), ("Data", Datum::Binary(&[7, 8]))];
    assert_eq!(pack("/Demo/Sized", &v, true), [4, 7, 8]);
}

/// A command whose last argument is sent only when an enumerated argument
/// before it has the label ON.
const CMD: &str = r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
    name="Demo">
  <CommandMetaData>
    <ArgumentTypeSet>
      <EnumeratedArgumentType name="Mode">
        <IntegerDataEncoding sizeInBits="8"/>
        <EnumerationList>
          <Enumeration value="0" label="OFF"/>
          <Enumeration value="1" label="ON"/>
        </EnumerationList>
      </EnumeratedArgumentType>
      <IntegerArgumentType name="Byte" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerArgumentType>
    </ArgumentTypeSet>
    <MetaCommandSet>
      <MetaCommand name="Set">
        <ArgumentList>
          <Argument name="Mode" argumentTypeRef="Mode"/>
          <Argument name="Level" argumentTypeRef="Byte"/>
        </ArgumentList>
        <CommandContainer name="SetContainer">
          <EntryList>
            <FixedValueEntry binaryValue="21" sizeInBits="8"/>
            <ArgumentRefEntry argumentRef="Mode"/>
            <ArgumentRefEntry argumentRef="Level">
              <IncludeCondition>
                <Comparison value="ON">
                  <ArgumentInstanceRef argumentRef="Mode"/>
                </Comparison>
              </IncludeCondition>
            </ArgumentRefEntry>
          </EntryList>
        </CommandContainer>
      </MetaCommand>
    </MetaCommandSet>
  </CommandMetaData>
</SpaceSystem>"#;

#[test]
fn a_raw_enumeration_argument_compares_with_its_label() {
    // Raw 1 is the label ON, so Level is sent: 0.8.0 and 0.8.1 left it out
    // and sent 21 01.
    let m = Mission::read_from([CMD.as_bytes()]).unwrap();
    let cmd = m.meta_command(m.top(), "/Demo/Set").unwrap();
    let mut store = m.store();
    let mode = m.entry_slots(cmd, "Mode").unwrap().get(0).unwrap();
    let level = m.entry_slots(cmd, "Level").unwrap().get(0).unwrap();
    store.set_raw(mode, Datum::Int(1)).unwrap();
    store.set(level, Datum::Int(0xc8)).unwrap();
    let mut out = Buffer::with_capacity(8);
    match m.pack(cmd, &store, &mut out) {
        Ok(b) => assert_eq!(b, [0x21, 0x01, 0xc8]),
        Err(e) => panic!("/Demo/Set: {}", m.describe(&e)),
    }
    // Raw 0 is OFF, so it isn't.
    store.set_raw(mode, Datum::Int(0)).unwrap();
    let mut out = Buffer::with_capacity(8);
    match m.pack(cmd, &store, &mut out) {
        Ok(b) => assert_eq!(b, [0x21, 0x00]),
        Err(e) => panic!("/Demo/Set: {}", m.describe(&e)),
    }
}
