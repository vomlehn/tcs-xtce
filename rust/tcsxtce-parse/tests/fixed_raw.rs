//! Packs meta-commands whose base's ArgumentAssignment fixes an
//! argument, with the argument set raw: a raw value that is the fixed
//! one is taken, and one that isn't is refused, naming the argument and
//! what the assignment requires.

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{numbered, Datum, Mission, NodeId, Resolutions};

/// An abstract SetMode, with Park and Drive fixing its enumerated mode,
/// and an abstract SetLevel, with Full fixing its calibrated level.
const DOC: &str = r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
    name="Demo">
  <CommandMetaData>
    <ArgumentTypeSet>
      <EnumeratedArgumentType name="ModeType">
        <IntegerDataEncoding sizeInBits="8"/>
        <EnumerationList>
          <Enumeration value="0" label="PARKED"/>
          <Enumeration value="1" label="DRIVING"/>
          <Enumeration value="2" label="SAFE"/>
        </EnumerationList>
      </EnumeratedArgumentType>
      <FloatArgumentType name="LevelType">
        <IntegerDataEncoding sizeInBits="16">
          <DefaultCalibrator>
            <PolynomialCalibrator>
              <Term coefficient="0.001" exponent="1"/>
            </PolynomialCalibrator>
          </DefaultCalibrator>
        </IntegerDataEncoding>
      </FloatArgumentType>
    </ArgumentTypeSet>
    <MetaCommandSet>
      <MetaCommand name="SetMode" abstract="true">
        <ArgumentList>
          <Argument name="NewMode" argumentTypeRef="ModeType"/>
        </ArgumentList>
        <CommandContainer name="SetModeCommand">
          <EntryList>
            <FixedValueEntry name="Opcode" binaryValue="01"
                sizeInBits="8"/>
            <ArgumentRefEntry argumentRef="NewMode"/>
          </EntryList>
        </CommandContainer>
      </MetaCommand>
      <MetaCommand name="Park">
        <BaseMetaCommand metaCommandRef="SetMode">
          <ArgumentAssignmentList>
            <ArgumentAssignment argumentName="NewMode"
                argumentValue="PARKED"/>
          </ArgumentAssignmentList>
        </BaseMetaCommand>
      </MetaCommand>
      <MetaCommand name="Drive">
        <BaseMetaCommand metaCommandRef="SetMode">
          <ArgumentAssignmentList>
            <ArgumentAssignment argumentName="NewMode"
                argumentValue="DRIVING"/>
          </ArgumentAssignmentList>
        </BaseMetaCommand>
      </MetaCommand>
      <MetaCommand name="SetLevel" abstract="true">
        <ArgumentList>
          <Argument name="Level" argumentTypeRef="LevelType"/>
        </ArgumentList>
        <CommandContainer name="SetLevelCommand">
          <EntryList>
            <FixedValueEntry name="Opcode" binaryValue="02"
                sizeInBits="8"/>
            <ArgumentRefEntry argumentRef="Level"/>
          </EntryList>
        </CommandContainer>
      </MetaCommand>
      <MetaCommand name="Full">
        <BaseMetaCommand metaCommandRef="SetLevel">
          <ArgumentAssignmentList>
            <ArgumentAssignment argumentName="Level"
                argumentValue="28.0"/>
          </ArgumentAssignmentList>
        </BaseMetaCommand>
      </MetaCommand>
    </MetaCommandSet>
  </CommandMetaData>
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

/// Packs a meta-command with one argument set raw.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `cmd`  - The meta-command's path.
/// * `name` - The argument's name.
/// * `raw`  - Its raw value.
///
/// # Returns
///
/// The packet.
///
/// # Errors
///
/// What packing's error says, as [`Mission::describe`] gives it.
fn pack_raw(
    m: &Mission,
    cmd: &str,
    name: &str,
    raw: Datum<'_>,
) -> Result<Vec<u8>, String> {
    let node: NodeId = m.meta_command(m.top(), cmd).unwrap();
    let mut store = m.store();
    let slot = m.argument_slots(node, name).unwrap().get(0).unwrap();
    store.set_raw(slot, raw).unwrap();
    let mut out = Buffer::with_capacity(16);
    m.pack(node, &store, &mut out)
        .map(|b| b.to_vec())
        .map_err(|e| m.describe(&e))
}

#[test]
fn a_raw_value_that_is_the_fixed_one_packs() {
    let m = mission();
    assert_eq!(
        pack_raw(&m, "/Demo/Park", "NewMode", Datum::Int(0)).unwrap(),
        [1, 0]
    );
    assert_eq!(
        pack_raw(&m, "/Demo/Drive", "NewMode", Datum::Int(1)).unwrap(),
        [1, 1]
    );
    // 28.0 is 28000 raw, through the calibrator.
    assert_eq!(
        pack_raw(&m, "/Demo/Full", "Level", Datum::Int(28000)).unwrap(),
        [2, 0x6d, 0x60]
    );
}

#[test]
fn a_raw_value_other_than_the_fixed_one_is_refused() {
    let m = mission();
    let s = pack_raw(&m, "/Demo/Park", "NewMode", Datum::Int(2)).unwrap_err();
    assert!(!s.contains("criterion #"), "{s}");
    assert!(s.contains("NewMode is 2"), "{s}");
    assert!(s.contains("/Demo/Park requires"), "{s}");
    let s = pack_raw(&m, "/Demo/Full", "Level", Datum::Int(27999)).unwrap_err();
    assert!(s.contains("Level is 27999"), "{s}");
}

#[test]
fn an_engineering_value_is_still_checked() {
    let m = mission();
    let node = m.meta_command(m.top(), "/Demo/Park").unwrap();
    let slot = m.argument_slots(node, "NewMode").unwrap().get(0).unwrap();
    let mut out = Buffer::with_capacity(16);
    let mut store = m.store();
    store.set(slot, Datum::Enum(0)).unwrap();
    assert_eq!(m.pack(node, &store, &mut out).unwrap(), [1, 0]);
    store.set(slot, Datum::Enum(1)).unwrap();
    assert!(m.pack(node, &store, &mut out).is_err());
}
