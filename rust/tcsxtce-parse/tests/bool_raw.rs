//! The raw value of an uncalibrated value whose raw value differs in kind
//! from its engineering value is its encoded value: a boolean's integer,
//! 0 or 1 (or another one kept under `unlisted-enum:accept`), or its
//! text; an enumeration's integer; and a float's integer, where an integer
//! encoding holds it.

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{numbered, Datum, Mission, Resolutions};

/// A packet of a boolean held in an integer, a boolean held as text, an
/// enumeration, a float held in a 64-bit integer, and a byte that only a
/// true text boolean includes.
const DOC: &str = r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
    name="Demo">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <BooleanParameterType name="Flag">
        <IntegerDataEncoding sizeInBits="8"/>
      </BooleanParameterType>
      <BooleanParameterType name="Word" oneStringValue="ON"
          zeroStringValue="NO">
        <StringDataEncoding>
          <SizeInBits><Fixed><FixedValue>16</FixedValue></Fixed></SizeInBits>
        </StringDataEncoding>
      </BooleanParameterType>
      <EnumeratedParameterType name="Mode">
        <IntegerDataEncoding sizeInBits="8"/>
        <EnumerationList>
          <Enumeration value="3" label="IDLE"/>
          <Enumeration value="7" label="RUN"/>
        </EnumerationList>
      </EnumeratedParameterType>
      <FloatParameterType name="Count">
        <IntegerDataEncoding sizeInBits="64"/>
      </FloatParameterType>
      <IntegerParameterType name="Byte" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="Leak" parameterTypeRef="Flag"/>
      <Parameter name="Pump" parameterTypeRef="Word"/>
      <Parameter name="State" parameterTypeRef="Mode"/>
      <Parameter name="Total" parameterTypeRef="Count"/>
      <Parameter name="Extra" parameterTypeRef="Byte"/>
    </ParameterSet>
    <ContainerSet>
      <SequenceContainer name="P">
        <EntryList>
          <ParameterRefEntry parameterRef="Leak"/>
          <ParameterRefEntry parameterRef="Pump"/>
          <ParameterRefEntry parameterRef="State"/>
          <ParameterRefEntry parameterRef="Total"/>
          <ParameterRefEntry parameterRef="Extra">
            <IncludeCondition>
              <Comparison parameterRef="Pump" value="true"/>
            </IncludeCondition>
          </ParameterRefEntry>
        </EntryList>
      </SequenceContainer>
    </ContainerSet>
  </TelemetryMetaData>
</SpaceSystem>"#;

/// Reads the mission.
///
/// # Arguments
///
/// * `extra` - Further `--resolve-open` settings.
///
/// # Returns
///
/// The mission.
fn mission(extra: &[&str]) -> Mission {
    let mut opts = vec!["all:tcsxtce-0", "boolean-value:boolean"];
    opts.extend_from_slice(extra);
    let r = Resolutions::parse(opts).unwrap();
    Mission::read_from_with(numbered([DOC.as_bytes()]), &r).unwrap()
}

/// Makes a packet.
///
/// # Arguments
///
/// * `leak`  - Leak's byte.
/// * `pump`  - Pump's text, two bytes.
/// * `state` - State's byte.
/// * `total` - Total's integer.
///
/// # Returns
///
/// The packet, with Extra's byte when Pump is `ON`.
fn packet(leak: u8, pump: &str, state: u8, total: u64) -> Vec<u8> {
    let mut p = vec![leak];
    p.extend_from_slice(pump.as_bytes());
    p.push(state);
    p.extend_from_slice(&total.to_be_bytes());
    if pump == "ON" {
        p.push(0xee);
    }
    p
}

/// Unpacks a packet and checks each value's raw value.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `p`    - The packet.
/// * `want` - Leak's, Pump's, State's and Total's raw values.
fn check_raws(m: &Mission, p: &[u8], want: [Datum<'_>; 4]) {
    let top = m.top();
    let root = m.container(top, "/Demo/P").unwrap();
    let mut scratch = m.scratch();
    if let Err(e) = m.unpack(root, p, &mut scratch) {
        panic!("{}", m.describe(&e));
    }
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    // Every value's, so that a failure names each that is wrong.
    let mut wrong = Vec::new();
    for (name, w) in ["Leak", "Pump", "State", "Total"].iter().zip(want) {
        let slot = m.parameter(top, &format!("/Demo/{name}")).unwrap();
        let got = store.get_raw(slot).value();
        if got != Some(w) {
            wrong.push(format!("{name}: {got:?}, not {w:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("; "));
}

#[test]
fn a_booleans_raw_value_is_its_encoded_value() {
    let m = mission(&[]);
    // 2^53 + 1, which no f64 holds.
    let big = (1u64 << 53) + 1;
    check_raws(
        &m,
        &packet(1, "ON", 7, big),
        [
            Datum::Int(1),
            Datum::Str("ON"),
            Datum::Int(7),
            Datum::Int(big as i128),
        ],
    );
    check_raws(
        &m,
        &packet(0, "NO", 3, 5),
        [
            Datum::Int(0),
            Datum::Str("NO"),
            Datum::Int(3),
            Datum::Int(5),
        ],
    );
}

#[test]
fn a_booleans_other_integer_is_its_raw_value() {
    // Kept under unlisted-enum:accept (undefined 13), whose engineering
    // value is the integer too.
    let m = mission(&["unlisted-enum:accept"]);
    check_raws(
        &m,
        &packet(5, "NO", 3, 0),
        [
            Datum::Int(5),
            Datum::Str("NO"),
            Datum::Int(3),
            Datum::Int(0),
        ],
    );
}

#[test]
fn a_value_set_gives_its_encoded_value_as_its_raw_value() {
    let m = mission(&[]);
    let top = m.top();
    let mut store = m.store();
    let slot = |n: &str| m.parameter(top, &format!("/Demo/{n}")).unwrap();
    store.set(slot("Leak"), Datum::Bool(true)).unwrap();
    store.set(slot("Pump"), Datum::Bool(false)).unwrap();
    store.set(slot("State"), Datum::Enum(7)).unwrap();
    assert_eq!(store.get_raw(slot("Leak")).value(), Some(Datum::Int(1)));
    assert_eq!(store.get_raw(slot("Pump")).value(), Some(Datum::Str("NO")));
    assert_eq!(store.get_raw(slot("State")).value(), Some(Datum::Int(7)));
}

#[test]
fn a_boolean_held_as_text_is_set_raw_as_its_text() {
    let m = mission(&[]);
    let top = m.top();
    let node = m.container(top, "/Demo/P").unwrap();
    let mut store = m.store();
    let slot = |n: &str| m.parameter(top, &format!("/Demo/{n}")).unwrap();
    store.set(slot("Leak"), Datum::Bool(false)).unwrap();
    store.set(slot("State"), Datum::Enum(3)).unwrap();
    store.set(slot("Total"), Datum::Float(2.0)).unwrap();
    store.set(slot("Extra"), Datum::Int(0xee)).unwrap();
    // The include condition reads the text as the boolean it encodes.
    store.set_raw(slot("Pump"), Datum::Str("ON")).unwrap();
    assert_eq!(store.get_raw(slot("Pump")).value(), Some(Datum::Str("ON")));
    let mut out = Buffer::with_capacity(32);
    let got = m.pack(node, &store, &mut out).map(|b| b.to_vec());
    assert_eq!(got.unwrap(), packet(0, "ON", 3, 2));
    // Text that is neither string decodes to no boolean.
    store.set_raw(slot("Pump"), Datum::Str("Hm")).unwrap();
    assert!(m.pack(node, &store, &mut out).is_err());
}
