//! What packing's errors say: with the mission, the names the document
//! gives; without it, what each number they hold is and how to name it,
//! never a bare `#N`.

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{numbered, Datum, Mission, Resolutions};

/// An abstract Header and a container derived from it, and an abstract
/// SetMode with Park fixing its mode.
const DOC: &str = r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
    name="Demo">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="Byte" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="Kind" parameterTypeRef="Byte"/>
      <Parameter name="Body" parameterTypeRef="Byte"/>
    </ParameterSet>
    <ContainerSet>
      <SequenceContainer name="Header" abstract="true">
        <EntryList>
          <ParameterRefEntry parameterRef="Kind"/>
        </EntryList>
      </SequenceContainer>
      <SequenceContainer name="Report">
        <EntryList>
          <ParameterRefEntry parameterRef="Body"/>
        </EntryList>
        <BaseContainer containerRef="Header">
          <RestrictionCriteria>
            <Comparison parameterRef="Kind" value="1"/>
          </RestrictionCriteria>
        </BaseContainer>
      </SequenceContainer>
    </ContainerSet>
  </TelemetryMetaData>
  <CommandMetaData>
    <ArgumentTypeSet>
      <IntegerArgumentType name="Mode" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerArgumentType>
    </ArgumentTypeSet>
    <MetaCommandSet>
      <MetaCommand name="SetMode" abstract="true">
        <ArgumentList>
          <Argument name="NewMode" argumentTypeRef="Mode"/>
        </ArgumentList>
        <CommandContainer name="SetModeCommand">
          <EntryList>
            <ArgumentRefEntry argumentRef="NewMode"/>
          </EntryList>
        </CommandContainer>
      </MetaCommand>
      <MetaCommand name="Park">
        <BaseMetaCommand metaCommandRef="SetMode">
          <ArgumentAssignmentList>
            <ArgumentAssignment argumentName="NewMode" argumentValue="0"/>
          </ArgumentAssignmentList>
        </BaseMetaCommand>
      </MetaCommand>
    </MetaCommandSet>
  </CommandMetaData>
</SpaceSystem>"#;

/// Reads the document.
///
/// # Returns
///
/// The mission.
fn mission() -> Mission {
    let r = Resolutions::parse(["all:tcsxtce-0"]).unwrap();
    Mission::read_from_with(numbered([DOC.as_bytes()]), &r).unwrap()
}

/// Says whether a message holds a `#` followed by a digit, a number the
/// mission gives a name, shown bare.
///
/// # Arguments
///
/// * `s` - The message.
///
/// # Returns
///
/// Whether it does.
fn bare_number(s: &str) -> bool {
    s.as_bytes()
        .windows(2)
        .any(|w| w[0] == b'#' && w[1].is_ascii_digit())
}

#[test]
fn packing_an_abstract_container_names_it() {
    let m = mission();
    let node = m.container(m.top(), "/Demo/Header").unwrap();
    let mut store = m.store();
    let slot = m.entry_slots(node, "Kind").unwrap().get(0).unwrap();
    store.set_raw(slot, Datum::Int(1)).unwrap();
    let mut out = Buffer::with_capacity(8);
    let e = m.pack(node, &store, &mut out).unwrap_err();
    let s = m.describe(&e);
    assert!(s.contains("/Demo/Header is abstract"), "{s}");
    assert!(s.contains("pack one derived from it"), "{s}");
    assert!(!bare_number(&s), "{s}");
    let d = e.to_string();
    assert!(!bare_number(&d), "{d}");
    assert!(d.contains("Mission::describe"), "{d}");
}

#[test]
fn a_fixed_value_refused_is_named() {
    let m = mission();
    let node = m.meta_command(m.top(), "/Demo/Park").unwrap();
    let mut store = m.store();
    let slot = m.argument_slots(node, "NewMode").unwrap().get(0).unwrap();
    store.set(slot, Datum::Int(3)).unwrap();
    let mut out = Buffer::with_capacity(8);
    let e = m.pack(node, &store, &mut out).unwrap_err();
    let s = m.describe(&e);
    assert!(
        s.ends_with("NewMode is 3, but /Demo/Park requires NewMode = 0"),
        "{s}"
    );
    let d = e.to_string();
    assert!(!bare_number(&d), "{d}");
    assert!(d.contains("criterion number"), "{d}");
}
