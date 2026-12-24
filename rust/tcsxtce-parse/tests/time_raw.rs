//! The raw values of times held in integer and float encodings: the count
//! the packet held, before the units, scale and offset that make it
//! seconds, which `get_raw` and the raw form of a field give and
//! `set_raw` takes.

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{
    numbered, Datum, Form, Mission, NodeId, Resolutions, Store,
};

/// A packet of times: one scaled and offset, one in plain seconds, one
/// held as a float, one held in 64 bits, and one inside an aggregate.
const DOC: &str = r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
    name="Demo">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <AbsoluteTimeParameterType name="Stamp">
        <Encoding scale="0.5" offset="10">
          <IntegerDataEncoding sizeInBits="16"/>
        </Encoding>
        <ReferenceTime><Epoch>TAI</Epoch></ReferenceTime>
      </AbsoluteTimeParameterType>
      <RelativeTimeParameterType name="Span">
        <Encoding>
          <IntegerDataEncoding sizeInBits="16"/>
        </Encoding>
      </RelativeTimeParameterType>
      <RelativeTimeParameterType name="Real">
        <Encoding>
          <FloatDataEncoding sizeInBits="32"/>
        </Encoding>
      </RelativeTimeParameterType>
      <RelativeTimeParameterType name="Long">
        <Encoding>
          <IntegerDataEncoding sizeInBits="64"/>
        </Encoding>
      </RelativeTimeParameterType>
      <AggregateParameterType name="Pair">
        <MemberList>
          <Member name="When" typeRef="Span"/>
        </MemberList>
      </AggregateParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="At" parameterTypeRef="Stamp"/>
      <Parameter name="For" parameterTypeRef="Span"/>
      <Parameter name="Frac" parameterTypeRef="Real"/>
      <Parameter name="Big" parameterTypeRef="Long"/>
      <Parameter name="Both" parameterTypeRef="Pair"/>
    </ParameterSet>
    <ContainerSet>
      <SequenceContainer name="P">
        <EntryList>
          <ParameterRefEntry parameterRef="At"/>
          <ParameterRefEntry parameterRef="For"/>
          <ParameterRefEntry parameterRef="Frac"/>
          <ParameterRefEntry parameterRef="Big"/>
          <ParameterRefEntry parameterRef="Both"/>
        </EntryList>
      </SequenceContainer>
    </ContainerSet>
  </TelemetryMetaData>
</SpaceSystem>"#;

/// 2^53 + 1, a count a float can't hold exactly.
const BIG: i128 = (1 << 53) + 1;

/// The packet: At 4, For 7, Frac 1.5, Big 2^53 + 1, Both.When 9.
const PACKET: [u8; 18] = [
    0, 4, 0, 7, 0x3f, 0xc0, 0, 0, 0, 0x20, 0, 0, 0, 0, 0, 1, 0, 9,
];

/// Reads the mission, rounding as tcs-xtce 0 did, which an integer
/// encoding of a time needs.
///
/// # Returns
///
/// The mission and its packet's node.
fn mission() -> (Mission, NodeId) {
    let r = Resolutions::parse(["all:tcsxtce-0"]).unwrap();
    let m = Mission::read_from_with(numbered([DOC.as_bytes()]), &r).unwrap();
    let node = m.container(m.top(), "/Demo/P").unwrap();
    (m, node)
}

/// Unpacks the packet into a store.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `node` - The packet's node.
///
/// # Returns
///
/// The store and the node the packet is.
fn unpacked(m: &Mission, node: NodeId) -> (Store, NodeId) {
    let mut scratch = m.scratch();
    let n = m.unpack(node, &PACKET, &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    (store, n)
}

/// Gives a field's raw value, from its slot, as text.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `store` - The store.
/// * `node`  - The packet's node.
/// * `name`  - The field.
///
/// # Returns
///
/// The raw value, as `Debug` writes it.
fn raw(m: &Mission, store: &Store, node: NodeId, name: &str) -> String {
    let slot = m.entry_slots(node, name).unwrap().get(0).unwrap();
    format!("{:?}", store.get_raw(slot).value())
}

#[test]
fn get_raw_gives_a_times_count() {
    let (m, node) = mission();
    let (store, n) = unpacked(&m, node);
    assert_eq!(raw(&m, &store, n, "At"), "Some(Int(4))");
    assert_eq!(raw(&m, &store, n, "For"), "Some(Int(7))");
    assert_eq!(raw(&m, &store, n, "Frac"), "Some(Float(1.5))");
    assert_eq!(raw(&m, &store, n, "Big"), format!("Some(Int({BIG}))"));
    assert_eq!(raw(&m, &store, n, "Both"), "Some(Int(9))");
    // The engineering values are still seconds.
    let slot = m.entry_slots(n, "At").unwrap().get(0).unwrap();
    assert_eq!(store.get(slot), Some(Datum::Time(12.0)));
    let slot = m.entry_slots(n, "For").unwrap().get(0).unwrap();
    assert_eq!(store.get(slot), Some(Datum::Time(7.0)));
}

#[test]
fn a_raw_field_gives_a_times_count() {
    let (m, node) = mission();
    let (store, n) = unpacked(&m, node);
    let got = m.get_field(&store, n, "For", Form::Raw).unwrap();
    assert_eq!(got, Some(Datum::Int(7)));
    let got = m.get_field(&store, n, "Big", Form::Raw).unwrap();
    assert_eq!(got, Some(Datum::Int(BIG)));
    let mut s = String::new();
    m.get_field_text(&store, n, "For", Form::Raw, &mut s)
        .unwrap();
    assert_eq!(s, "7");
}

#[test]
fn set_raw_packs_a_times_count() {
    let (m, node) = mission();
    let mut store = m.store();
    let values = [
        ("At", Datum::Int(4)),
        ("For", Datum::Int(7)),
        ("Frac", Datum::Float(1.5)),
        ("Big", Datum::Int(BIG)),
        ("Both", Datum::Int(9)),
    ];
    for (name, v) in values {
        let slot = m.entry_slots(node, name).unwrap().get(0).unwrap();
        store.set_raw(slot, v).unwrap();
        assert_eq!(store.get_raw(slot).value(), Some(v), "{name}");
    }
    // A time's seconds are not its raw value.
    let slot = m.entry_slots(node, "For").unwrap().get(0).unwrap();
    assert!(store.set_raw(slot, Datum::Time(7.0)).is_err());
    let mut out = Buffer::with_capacity(32);
    match m.pack(node, &store, &mut out) {
        Ok(b) => assert_eq!(b, PACKET),
        Err(e) => panic!("{}", m.describe(&e)),
    }
}
