//! `Mission::argument_type`: looking an ArgumentType up by its own path,
//! whether or not an argument has it, apart from the ParameterTypes,
//! whose names are a separate namespace.

use tcsxtce_parse::dynxtce::{numbered, Mission};

/// An ArgumentType and a ParameterType that share the name `Plain` but
/// differ in kind (an integer and an absolute time), and an ArgumentType
/// `When`, a relative time, that no argument has.
const DOC: &str = r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
    name="Demo">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <AbsoluteTimeParameterType name="Plain">
        <Encoding>
          <FloatDataEncoding sizeInBits="64"/>
        </Encoding>
        <ReferenceTime>
          <Epoch>TAI</Epoch>
        </ReferenceTime>
      </AbsoluteTimeParameterType>
    </ParameterTypeSet>
  </TelemetryMetaData>
  <CommandMetaData>
    <ArgumentTypeSet>
      <IntegerArgumentType name="Plain" signed="false" sizeInBits="8">
        <IntegerDataEncoding sizeInBits="8" encoding="unsigned"/>
      </IntegerArgumentType>
      <RelativeTimeArgumentType name="When">
        <Encoding>
          <FloatDataEncoding sizeInBits="64"/>
        </Encoding>
      </RelativeTimeArgumentType>
    </ArgumentTypeSet>
    <MetaCommandSet>
      <MetaCommand name="Set">
        <ArgumentList>
          <Argument name="v" argumentTypeRef="Plain"/>
        </ArgumentList>
      </MetaCommand>
    </MetaCommandSet>
  </CommandMetaData>
</SpaceSystem>
"#;

/// Reads [`DOC`].
///
/// # Returns
///
/// The mission.
fn mission() -> Mission {
    Mission::read_from(numbered([DOC.as_bytes()])).unwrap()
}

#[test]
fn an_argument_type_no_argument_has_is_found() {
    let m = mission();
    let t = m.argument_type(m.top(), "/Demo/When").unwrap();
    assert_eq!(t.time(), Some("relative"));
}

#[test]
fn an_argument_type_is_found_by_a_relative_path() {
    let m = mission();
    let demo = m.space_system(m.top(), "/Demo").unwrap();
    let t = m.argument_type(demo, "When").unwrap();
    assert_eq!(t.time(), Some("relative"));
}

#[test]
fn argument_and_parameter_types_of_one_name_are_kept_apart() {
    let m = mission();
    let a = m.argument_type(m.top(), "/Demo/Plain").unwrap();
    let p = m.parameter_type(m.top(), "/Demo/Plain").unwrap();
    assert_eq!(a.time(), None);
    assert_eq!(p.time(), Some("absolute"));
}

#[test]
fn a_parameter_type_lookup_does_not_find_an_argument_type() {
    let m = mission();
    let e = m.parameter_type(m.top(), "/Demo/When").unwrap_err();
    assert!(e.to_string().contains("parameter type"), "{e}");
}

#[test]
fn a_missing_argument_type_is_a_lookup_error_naming_it() {
    let m = mission();
    let e = m.argument_type(m.top(), "/Demo/Nope").unwrap_err();
    let text = e.to_string();
    assert!(text.contains("argument type"), "{text}");
    assert!(text.contains("Nope"), "{text}");
}
