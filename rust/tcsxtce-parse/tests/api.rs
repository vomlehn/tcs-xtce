//! Packs and unpacks the demo mission's packets through the codec's
//! interface for programs: slots, a store of current values, and a
//! scratch that unpacking fills and committing copies.

use std::fs::File;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use tcsxtce_parse::dynxtce::numbered;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{
    from_le_bytes, Algorithm, CopyFault, Datum, Form, Inputs, Mission, NodeId,
    Place, Resolutions, RunError, SetError, Shown, Source, Store, WIDE_BYTES,
};
use tcsxtce_parse::setting::Spelling;

mod common;
mod demo;
mod xtce;

/// Reads the demo mission.
///
/// # Returns
///
/// The mission.
fn demo() -> Mission {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/mission/demo.xtce");
    Mission::read_from_with(
        numbered([File::open(path).unwrap()]),
        &demo::resolutions(),
    )
    .unwrap()
}

/// Reads hexadecimal.
///
/// # Arguments
///
/// * `h` - The digits.
///
/// # Returns
///
/// The bytes.
fn bytes(h: &str) -> Vec<u8> {
    (0..h.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap())
        .collect()
}

/// Reads a mission from one document, with `--resolve-open` readings.
///
/// # Arguments
///
/// * `doc`      - The document.
/// * `readings` - The readings, as `--resolve-open` takes them.
///
/// # Returns
///
/// The mission.
fn read_with(doc: &str, readings: &str) -> Mission {
    let r = tcsxtce_parse::dynxtce::Resolutions::parse(xtce::given([readings]))
        .unwrap();
    Mission::read_from_with(numbered([doc.as_bytes()]), &r).unwrap()
}

/// The first housekeeping vector, and the bytes the generated codecs
/// encode it again to.
const HK: &str = "0864c02a001201a04e2805dc040302013fc00000fffe8050fc";

#[test]
fn a_packet_unpacks_into_the_store_and_packs_again() {
    let m = demo();
    let top = m.top();
    let root = m.container(top, "/Demo/CCSDSPacket").unwrap();
    let mut scratch = m.scratch();
    let hk = m.unpack(root, &bytes(HK), &mut scratch).unwrap();
    assert_eq!(m.path_of_node(hk), "/Demo/Housekeeping");
    let mut store = m.store();
    let seq = m.parameter(top, "/Demo/SeqCount").unwrap();
    assert_eq!(store.get(seq), None);
    store.commit(&scratch).unwrap();
    assert_eq!(store.get(seq), Some(Datum::Int(42)));
    let mode = m.parameter(top, "/Demo/Mode").unwrap();
    assert_eq!(store.get(mode), Some(Datum::Enum(1)));
    let mut out = Buffer::with_capacity(256);
    let packed = m.pack(hk, &store, &mut out).unwrap();
    assert_eq!(packed, &bytes(HK)[..]);
}

#[test]
fn computed_values_are_kept_when_unpacking() {
    // A packet length field and a CRC: packing computes them, and
    // unpacking keeps what the packet held.
    let m = demo();
    let top = m.top();
    let root = m.container(top, "/Demo/CCSDSPacket").unwrap();
    let mut scratch = m.scratch();
    let mut store = m.store();
    m.unpack(root, &bytes(HK), &mut scratch).unwrap();
    store.commit(&scratch).unwrap();
    let length = m.parameter(top, "/Demo/PacketLength").unwrap();
    assert_eq!(store.get(length), Some(Datum::Int(0x12)));
    let checked = "0990c02a000a071234f180be971b9c9edb";
    let node = m.unpack(root, &bytes(checked), &mut scratch).unwrap();
    store.commit(&scratch).unwrap();
    assert_eq!(m.path_of_node(node), "/Demo/Checked");
    let crc = m.parameter(top, "/Demo/Crc").unwrap();
    assert_eq!(store.get(crc), Some(Datum::Int(7068)));
    assert_eq!(store.get(length), Some(Datum::Int(0x0a)));
    // And packing computes them again.
    let mut out = Buffer::with_capacity(256);
    assert_eq!(m.pack(node, &store, &mut out).unwrap(), &bytes(checked)[..]);
}

#[test]
fn packing_a_value_never_set_says_so() {
    // A field with no include condition and no value in the store.
    let m = demo();
    let hk = m.container(m.top(), "/Demo/Housekeeping").unwrap();
    let store = m.store();
    let mut out = Buffer::with_capacity(256);
    let e = m.pack(hk, &store, &mut out).unwrap_err().to_string();
    assert!(e.contains("has no value: set it before packing"), "{e}");
}

#[test]
fn a_failure_names_its_field() {
    // A bit flipped in the checked data: the CRC doesn't match.
    let m = demo();
    let root = m.container(m.top(), "/Demo/CCSDSPacket").unwrap();
    let mut scratch = m.scratch();
    let e = m
        .unpack(
            root,
            &bytes("0990c02a000a071235f180be971b9c9edb"),
            &mut scratch,
        )
        .unwrap_err();
    let tcsxtce_parse::dynxtce::RunError::Packet(c) = &e else {
        panic!("{e}");
    };
    assert_eq!(c.kind(), "BadChecksum");
    assert_ne!(m.field_name(c), "?");
    let d = m.describe(&e);
    assert!(d.contains(m.field_name(c)), "{d}");
    assert!(d.contains("does not match the data it checks"), "{d}");
}

#[test]
fn checksum_fields_with_an_include_condition() {
    // GatedSum, GatedCheck and GatedCrc are there only when GuardOn is
    // true, and GatedCheck only when GatedData isn't 0 too: an absent one
    // is neither checked nor computed.
    let m = demo();
    let root = m.container(m.top(), "/Demo/CCSDSPacket").unwrap();
    let mut scratch = m.scratch();
    let mut store = m.store();
    let all = "0aa9c02a000801123447051b77a2d0";
    for h in [all, "0aa9c02a000300123477", "0aa9c02a0007011234470077728e"] {
        let node = m.unpack(root, &bytes(h), &mut scratch).unwrap();
        assert_eq!(m.path_of_node(node), "/Demo/Gated");
        store.commit(&scratch).unwrap();
        assert_eq!(pack(&m, node, &store).unwrap(), bytes(h), "{h}");
    }
    // When it is there, a checksum field that doesn't match fails.
    for (at, field) in [(9, "GatedSum"), (11, "GatedCheck"), (14, "GatedCrc")] {
        let mut bad = bytes(all);
        bad[at] ^= 1;
        let e = m.unpack(root, &bad, &mut scratch).unwrap_err();
        let RunError::Packet(c) = &e else {
            panic!("{e}");
        };
        assert_eq!((c.kind(), m.field_name(c)), ("BadChecksum", field));
    }
}

#[test]
fn a_packet_is_measured_from_its_first_bytes() {
    use tcsxtce_parse::dynxtce::Measured;
    let m = demo();
    let root = m.container(m.top(), "/Demo/CCSDSPacket").unwrap();
    let mut scratch = m.scratch();
    let hk = bytes(HK);
    assert_eq!(hk.len(), 25);
    // Too short: decoding runs out of bytes. PacketLength is an ordinary
    // field, so it doesn't say how many more there are.
    for n in [4, 6, 20] {
        assert!(
            matches!(
                m.measure(root, &hk[..n], &mut scratch),
                Ok(Measured::Need(_))
            ),
            "{n}"
        );
    }
    assert_eq!(m.measure(root, &hk, &mut scratch), Ok(Measured::Length(25)));
    let mut more = hk.clone();
    more.extend_from_slice(&[1, 2, 3]);
    assert_eq!(
        m.measure(root, &more, &mut scratch),
        Ok(Measured::Length(25))
    );
    // A container these bytes can't be.
    let thermal = m.container(m.top(), "/Demo/Thermal").unwrap();
    assert_eq!(m.measure(thermal, &hk, &mut scratch), Ok(Measured::Not));
}

/// A TwoRowBlock packet: two rows of three columns, TwoRows[1][2] 9, so
/// TwoRowNote follows.
const TWO_ROWS: &str = "0a4ec02a00070301020304050955";

#[test]
fn an_array_whose_inner_dimension_varies_has_slots() {
    let m = demo();
    let top = m.top();
    let root = m.container(top, "/Demo/CCSDSPacket").unwrap();
    let mut scratch = m.scratch();
    let node = m.unpack(root, &bytes(TWO_ROWS), &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    // A slot for each element of the largest array, two rows of five,
    // named by XTCE's indices whatever the columns.
    let slot = |p: &str| m.parameter(top, p).unwrap();
    assert_eq!(m.parameter_slots(top, "/Demo/TwoRows").unwrap().len(), 10);
    assert_eq!(store.get(slot("/Demo/TwoRows[0][2]")), Some(Datum::Int(3)));
    assert_eq!(store.get(slot("/Demo/TwoRows[1][0]")), Some(Datum::Int(4)));
    assert_eq!(store.get(slot("/Demo/TwoRows[1][2]")), Some(Datum::Int(9)));
    assert_eq!(store.get(slot("/Demo/TwoRows[0][3]")), None);
    assert!(m.parameter(top, "/Demo/TwoRows[2][0]").is_err());
    let mut out = Buffer::with_capacity(256);
    let packed = m.pack(node, &store, &mut out).unwrap();
    assert_eq!(packed, &bytes(TWO_ROWS)[..]);
    // A fourth column in the first row only: no shape the type allows.
    store
        .set(slot("/Demo/TwoRows[0][3]"), Datum::Int(7))
        .unwrap();
    let e = m.pack(node, &store, &mut out).unwrap_err();
    assert!(matches!(&e, RunError::Packet(p) if p.kind() == "BadSize"));
    // And in the second: four columns, TwoRowCols worked out, and the
    // packet's length, which the program sets, two bytes more.
    store
        .set(slot("/Demo/TwoRows[1][3]"), Datum::Int(8))
        .unwrap();
    store
        .set(slot("/Demo/PacketLength"), Datum::Int(9))
        .unwrap();
    let packed = m.pack(node, &store, &mut out).unwrap().to_vec();
    assert_eq!(packed, bytes("0a4ec02a000904010203070405090855"));
    // Two columns: TwoRows[1][2] is gone, and TwoRowNote with it.
    for p in ["[0][2]", "[0][3]", "[1][2]", "[1][3]"] {
        store.clear(slot(&format!("/Demo/TwoRows{p}")));
    }
    let packed = m.pack(node, &store, &mut out).unwrap_err();
    assert!(matches!(&packed, RunError::Packet(p) if p.kind() == "BadSize"));
}

#[test]
fn values_set_are_packed() {
    let m = demo();
    let top = m.top();
    let root = m.container(top, "/Demo/CCSDSPacket").unwrap();
    let mut scratch = m.scratch();
    let hk = m.unpack(root, &bytes(HK), &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let mode = m.parameter(top, "/Demo/Mode").unwrap();
    // Safe, which keeps it a Housekeeping packet: Science would make it
    // a ScienceHousekeeping one.
    store.set(mode, Datum::Enum(0)).unwrap();
    let seq = m.parameter(top, "/Demo/SeqCount").unwrap();
    store.set(seq, Datum::Int(7)).unwrap();
    let mut out = Buffer::with_capacity(256);
    let packed = m.pack(hk, &store, &mut out).unwrap().to_vec();
    let again = m.unpack(root, &packed, &mut scratch).unwrap();
    let mut other = m.store();
    other.commit(&scratch).unwrap();
    assert_eq!(m.path_of_node(again), m.path_of_node(hk));
    assert_eq!(other.get(mode), Some(Datum::Enum(0)));
    assert_eq!(other.get(seq), Some(Datum::Int(7)));
}

#[test]
fn a_packet_that_fails_sets_nothing() {
    let m = demo();
    let top = m.top();
    let root = m.container(top, "/Demo/CCSDSPacket").unwrap();
    let mut scratch = m.scratch();
    let mut store = m.store();
    let truncated = &bytes(HK)[..12];
    let e = m.unpack(root, truncated, &mut scratch).unwrap_err();
    assert!(matches!(e, RunError::Packet(_)), "{e:?}");
    let seq = m.parameter(top, "/Demo/SeqCount").unwrap();
    assert_eq!(store.get(seq), None);
    store.commit(&m.scratch()).unwrap();
    assert_eq!(store.get(seq), None);
}

#[test]
fn values_are_checked_when_set() {
    let m = demo();
    let top = m.top();
    let mut store = m.store();
    let mode = m.parameter(top, "/Demo/Mode").unwrap();
    assert_eq!(
        store.set(mode, Datum::Int(1)),
        Err(SetError::Kind { want: "enum" })
    );
    assert_eq!(store.set(mode, Datum::Enum(99)), Err(SetError::OutOfRange));
    let other = demo();
    let foreign = other.parameter(other.top(), "/Demo/Mode").unwrap();
    assert_eq!(store.set(foreign, Datum::Enum(1)), Err(SetError::Foreign));
}

#[test]
fn a_raw_value_refused_keeps_the_one_set_before() {
    // A refused set_raw once left the slot with no raw value at all.
    let m = demo();
    let mut store = m.store();
    let seq = m.parameter(m.top(), "/Demo/SeqCount").unwrap();
    store.set_raw(seq, Datum::Int(7)).unwrap();
    assert!(matches!(
        store.set_raw(seq, Datum::Float(1.5)),
        Err(SetError::Kind { .. })
    ));
    assert_eq!(store.get_raw(seq).value(), Some(Datum::Int(7)));
}

#[test]
fn a_command_unpacks_into_its_arguments() {
    let m = demo();
    let top = m.top();
    let root = m.meta_command(top, "/Demo/CCSDSCommand").unwrap();
    let mut scratch = m.scratch();
    let cmd = m
        .unpack(root, &bytes("112cc00500010102"), &mut scratch)
        .unwrap();
    assert_eq!(m.path_of_node(cmd), "/Demo/SetMode");
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let mode = m.argument(cmd, "Mode").unwrap();
    assert_eq!(store.get(mode), Some(Datum::Enum(2)));
    let mut out = Buffer::with_capacity(64);
    let packed = m.pack(cmd, &store, &mut out).unwrap();
    assert_eq!(packed, &bytes("112cc00500010102")[..]);
}

/// Unpacks a meta-command's packet into a new store.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The packet, in hexadecimal.
///
/// # Returns
///
/// The meta-command it is and the store.
fn command(m: &Mission, h: &str) -> (NodeId, Store) {
    let root = m.meta_command(m.top(), "/Demo/CCSDSCommand").unwrap();
    let mut scratch = m.scratch();
    let cmd = m.unpack(root, &bytes(h), &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    (cmd, store)
}

/// Gives the values of an entry's slots.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `store` - The store.
/// * `cmd`   - The meta-command.
/// * `name`  - The entry's name.
///
/// # Returns
///
/// Each slot's value, in order.
fn entry_values(
    m: &Mission,
    store: &Store,
    cmd: NodeId,
    name: &str,
) -> Vec<Option<i128>> {
    let mut got = Vec::new();
    store.each(m.entry_slots(cmd, name).unwrap(), |_, v| {
        got.push(v.map(|d| match d {
            Datum::Int(i) => i,
            Datum::Enum(i) => i,
            d => panic!("{d:?} is not an integer"),
        }))
    });
    got
}

#[test]
fn a_value_giving_a_size_is_kept_when_unpacking() {
    let m = demo();
    let (cmd, store) = command(&m, "112ec00600030a03aabb");
    assert_eq!(m.path_of_node(cmd), "/Demo/Fill");
    let last = m.argument(cmd, "Last").unwrap();
    assert_eq!(store.get(last), Some(Datum::Int(3)));
}

#[test]
fn a_subset_of_an_array_has_slots_of_its_own() {
    // Fill's entry holds Slots[2..Last], so it has the slots of
    // elements 2 to 4, the most Last allows.
    let m = demo();
    let (cmd, store) = command(&m, "112ec00600030a03aabb");
    assert_eq!(
        entry_values(&m, &store, cmd, "Slots"),
        [Some(170), Some(187), None]
    );
    let first = m.entry(cmd, "Slots[2]").unwrap();
    assert_eq!(m.path_of_slot(first), "/Demo/Fill#Slots[2]");
    let mut out = Buffer::with_capacity(64);
    let packed = m.pack(cmd, &store, &mut out).unwrap();
    assert_eq!(packed, &bytes("112ec00600030a03aabb")[..]);
}

#[test]
fn a_repeated_entry_has_a_slot_for_each_copy() {
    let m = demo();
    let (cmd, store) = command(&m, "112ec0060006080102000a0014");
    assert_eq!(m.path_of_node(cmd), "/Demo/Plan");
    assert_eq!(
        entry_values(&m, &store, cmd, "Points"),
        [Some(10), Some(20), None, None]
    );
    // The argument itself keeps its one slot.
    assert_eq!(m.argument_slots(cmd, "Points").unwrap().len(), 1);
    let mut out = Buffer::with_capacity(64);
    let packed = m.pack(cmd, &store, &mut out).unwrap();
    assert_eq!(packed, &bytes("112ec0060006080102000a0014")[..]);
}

#[test]
fn entries_of_their_own_shape_pack_values_set() {
    let m = demo();
    let (plan, mut store) = command(&m, "112ec0060006080102000a0014");
    for (i, v) in [30, 40].into_iter().enumerate() {
        let slot = m.entry(plan, &format!("Points[{i}]")).unwrap();
        store.set(slot, Datum::Int(v)).unwrap();
    }
    let mut out = Buffer::with_capacity(64);
    let packed = m.pack(plan, &store, &mut out).unwrap();
    assert_eq!(packed, &bytes("112ec0060006080102001e0028")[..]);
}

/// Gives a store of a meta-command's values, as a program sets them.
///
/// # Arguments
///
/// * `m`      - The mission.
/// * `cmd`    - The meta-command.
/// * `values` - Each entry's name and value.
///
/// # Returns
///
/// The store.
fn set_values(m: &Mission, cmd: NodeId, values: &[(&str, i128)]) -> Store {
    let mut store = m.store();
    for (name, v) in values {
        let slot = m.entry(cmd, name).unwrap();
        let d = match m.slot_type(slot).kind() {
            "enum" => Datum::Enum(*v),
            _ => Datum::Int(*v),
        };
        store.set(slot, d).unwrap();
    }
    store
}

/// Packs a meta-command.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `cmd`   - The meta-command.
/// * `store` - Its values.
///
/// # Returns
///
/// The bytes, or the error.
fn pack(m: &Mission, cmd: NodeId, store: &Store) -> Result<Vec<u8>, RunError> {
    let mut out = Buffer::with_capacity(64);
    m.pack(cmd, store, &mut out).map(|b| b.to_vec())
}

/// Packs a meta-command whose copies can't be packed as set.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `cmd`   - The meta-command.
/// * `store` - Its values.
///
/// # Returns
///
/// What is wrong, the path of the slot it is about and of the other slot
/// it names.
fn copies_fault(
    m: &Mission,
    cmd: NodeId,
    store: &Store,
) -> (CopyFault, String, String) {
    let e = pack(m, cmd, store).unwrap_err();
    let RunError::Copies { fault, slot, other } = e else {
        panic!("{e:?} is not about copies");
    };
    let said = m.describe(&e);
    let (s, o) = (m.path_of_slot(slot), m.path_of_slot(other));
    assert!(said.contains(s) && said.contains(o), "{said}");
    (fault, s.to_string(), o.to_string())
}

/// The Pairs vector: (1, 0x0203) and (4, 0x0506).
const PAIRS: &str = "112ec00500071002010203040506";

/// The SetManyLimits vector: (-1, 1) and (100, 200).
const LIMITS: &str = "112ec003000b130207ffff000107006400c8";

#[test]
fn the_copies_of_a_repeated_container_have_slots() {
    let m = demo();
    let (cmd, store) = command(&m, PAIRS);
    assert_eq!(m.path_of_node(cmd), "/Demo/Pairs");
    let count = m.argument(cmd, "PairCount").unwrap();
    assert_eq!(store.get(count), Some(Datum::Int(2)));
    assert_eq!(
        entry_values(&m, &store, cmd, "Pair"),
        [
            Some(1),
            Some(0x0203),
            Some(4),
            Some(0x0506),
            None,
            None,
            None,
            None
        ]
    );
    let b = m.entry(cmd, "Pair[1].PairB").unwrap();
    assert_eq!(m.path_of_slot(b), "/Demo/Pairs#Pair[1].PairB");
    assert_eq!(store.get(b), Some(Datum::Int(0x0506)));
    assert_eq!(pack(&m, cmd, &store).unwrap(), bytes(PAIRS));
    let (cmd, store) = command(&m, LIMITS);
    assert_eq!(m.path_of_node(cmd), "/Demo/SetManyLimits");
    assert_eq!(
        entry_values(&m, &store, cmd, "LimitsContainer[1]"),
        [Some(7), Some(100), Some(200)]
    );
    assert_eq!(pack(&m, cmd, &store).unwrap(), bytes(LIMITS));
}

#[test]
fn a_repeated_containers_count_comes_from_its_copies() {
    let m = demo();
    let pairs = m.meta_command(m.top(), "/Demo/Pairs").unwrap();
    let copies = [
        ("SeqCount", 5),
        ("PacketLength", 7),
        ("Pair[0].PairA", 1),
        ("Pair[0].PairB", 0x0203),
        ("Pair[1].PairA", 4),
        ("Pair[1].PairB", 0x0506),
    ];
    let store = set_values(&m, pairs, &copies);
    assert_eq!(pack(&m, pairs, &store).unwrap(), bytes(PAIRS));
    // A count the program sets must agree with the copies set.
    let mut store = set_values(&m, pairs, &copies);
    let count = m.entry(pairs, "PairCount").unwrap();
    store.set(count, Datum::Int(2)).unwrap();
    assert_eq!(pack(&m, pairs, &store).unwrap(), bytes(PAIRS));
    store.set(count, Datum::Int(3)).unwrap();
    assert_eq!(
        copies_fault(&m, pairs, &store),
        (
            CopyFault::Count,
            "/Demo/Pairs#PairCount".into(),
            "/Demo/Pairs#Pair[0].PairA".into()
        )
    );
}

#[test]
fn only_a_count_the_program_set_is_checked() {
    // Unpacking keeps PairCount 2; a third copy set after it is packed
    // with the count worked out again.
    let m = demo();
    let (pairs, mut store) = command(&m, PAIRS);
    for (name, v) in [("Pair[2].PairA", 7), ("Pair[2].PairB", 0x0809)] {
        store
            .set(m.entry(pairs, name).unwrap(), Datum::Int(v))
            .unwrap();
    }
    let three = bytes("112ec005000a1003010203040506070809");
    // PacketLength is an ordinary field: the program sets it.
    store
        .set(m.entry(pairs, "PacketLength").unwrap(), Datum::Int(10))
        .unwrap();
    assert_eq!(pack(&m, pairs, &store).unwrap(), three);
    // Set by the program, it must agree.
    let count = m.entry(pairs, "PairCount").unwrap();
    store.set(count, Datum::Int(3)).unwrap();
    assert_eq!(pack(&m, pairs, &store).unwrap(), three);
    store.set_raw(count, Datum::Int(2)).unwrap();
    assert_eq!(copies_fault(&m, pairs, &store).0, CopyFault::Count);
    // Cleared, it is worked out again.
    store.clear(count);
    assert_eq!(pack(&m, pairs, &store).unwrap(), three);
}

#[test]
fn a_copy_is_set_whole_or_not_at_all() {
    let m = demo();
    let pairs = m.meta_command(m.top(), "/Demo/Pairs").unwrap();
    let store = set_values(
        &m,
        pairs,
        &[
            ("SeqCount", 5),
            ("Pair[0].PairA", 1),
            ("Pair[0].PairB", 2),
            ("Pair[1].PairA", 4),
        ],
    );
    assert_eq!(
        copies_fault(&m, pairs, &store),
        (
            CopyFault::Partial,
            "/Demo/Pairs#Pair[1].PairB".into(),
            "/Demo/Pairs#Pair[1].PairA".into()
        )
    );
    // A member the container's criteria check is a member like any other.
    let limits = m.meta_command(m.top(), "/Demo/SetManyLimits").unwrap();
    let store = set_values(
        &m,
        limits,
        &[
            ("SeqCount", 3),
            ("LimitsContainer[0].Lo", -1),
            ("LimitsContainer[0].Hi", 1),
        ],
    );
    assert_eq!(
        copies_fault(&m, limits, &store),
        (
            CopyFault::Partial,
            "/Demo/SetManyLimits#LimitsContainer[0].LimitKind".into(),
            "/Demo/SetManyLimits#LimitsContainer[0].Lo".into()
        )
    );
}

#[test]
fn copies_are_set_from_the_first_with_none_left_out() {
    let m = demo();
    let pairs = m.meta_command(m.top(), "/Demo/Pairs").unwrap();
    let store = set_values(
        &m,
        pairs,
        &[
            ("SeqCount", 5),
            ("Pair[0].PairA", 1),
            ("Pair[0].PairB", 2),
            ("Pair[2].PairA", 3),
            ("Pair[2].PairB", 4),
        ],
    );
    assert_eq!(
        copies_fault(&m, pairs, &store),
        (
            CopyFault::Gap,
            "/Demo/Pairs#Pair[2].PairA".into(),
            "/Demo/Pairs#Pair[1].PairA".into()
        )
    );
    let plan = m.meta_command(m.top(), "/Demo/Plan").unwrap();
    let store = set_values(
        &m,
        plan,
        &[
            ("SeqCount", 6),
            ("Leg.Mode", 1),
            ("Leg.Count", 2),
            ("Points[0]", 10),
            ("Points[2]", 30),
        ],
    );
    assert_eq!(
        copies_fault(&m, plan, &store),
        (
            CopyFault::Gap,
            "/Demo/Plan#Points[2]".into(),
            "/Demo/Plan#Points[1]".into()
        )
    );
    let fill = m.meta_command(m.top(), "/Demo/Fill").unwrap();
    let store = set_values(
        &m,
        fill,
        &[("SeqCount", 6), ("Slots[2]", 1), ("Slots[4]", 3)],
    );
    assert_eq!(
        copies_fault(&m, fill, &store),
        (
            CopyFault::Gap,
            "/Demo/Fill#Slots[4]".into(),
            "/Demo/Fill#Slots[3]".into()
        )
    );
}

#[test]
fn a_subsets_ending_index_comes_from_its_elements() {
    let m = demo();
    let fill = m.meta_command(m.top(), "/Demo/Fill").unwrap();
    let elements = [
        ("SeqCount", 6),
        ("PacketLength", 3),
        ("Slots[2]", 0xaa),
        ("Slots[3]", 0xbb),
    ];
    let store = set_values(&m, fill, &elements);
    assert_eq!(
        pack(&m, fill, &store).unwrap(),
        bytes("112ec00600030a03aabb")
    );
    let mut store = set_values(&m, fill, &elements);
    let last = m.entry(fill, "Last").unwrap();
    store.set(last, Datum::Int(4)).unwrap();
    assert_eq!(
        copies_fault(&m, fill, &store),
        (
            CopyFault::Count,
            "/Demo/Fill#Last".into(),
            "/Demo/Fill#Slots[2]".into()
        )
    );
}

#[test]
fn a_count_in_a_member_must_agree_with_the_copies() {
    // Leg.Count is a value of the packet the program sets, not worked
    // out: copies of another number are refused, naming both.
    let m = demo();
    let plan = m.meta_command(m.top(), "/Demo/Plan").unwrap();
    for (count, points) in [(3, &[10, 20][..]), (2, &[10, 20, 30][..])] {
        let mut values = vec![
            ("SeqCount".to_string(), 6),
            ("Leg.Mode".to_string(), 1),
            ("Leg.Count".to_string(), count),
        ];
        for (i, p) in points.iter().enumerate() {
            values.push((format!("Points[{i}]"), *p));
        }
        let values: Vec<(&str, i128)> =
            values.iter().map(|(n, v)| (n.as_str(), *v)).collect();
        let store = set_values(&m, plan, &values);
        assert_eq!(
            copies_fault(&m, plan, &store),
            (
                CopyFault::Count,
                "/Demo/Plan#Leg.Count".into(),
                "/Demo/Plan#Points[0]".into()
            )
        );
        let e = pack(&m, plan, &store).unwrap_err();
        assert_eq!(
            m.describe(&e),
            "/Demo/Plan#Leg.Count is set, but not to what the copies set \
             from /Demo/Plan#Points[0] on give"
        );
    }
}

#[test]
fn a_container_repeated_in_two_entries_has_no_slots() {
    // Which entry "Pair" means is ambiguous, so neither has slots.
    let doc = r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
        name="Sat"><CommandMetaData>
      <ParameterTypeSet><IntegerParameterType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
      </ParameterTypeSet>
      <ParameterSet><Parameter name="A" parameterTypeRef="U8"/></ParameterSet>
      <ArgumentTypeSet><IntegerArgumentType name="N" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
        <ValidRangeSet><ValidRange minInclusive="0" maxInclusive="3"/>
        </ValidRangeSet></IntegerArgumentType></ArgumentTypeSet>
      <MetaCommandSet><MetaCommand name="Twice">
        <ArgumentList><Argument name="N" argumentTypeRef="N"/>
          <Argument name="M" argumentTypeRef="N"/></ArgumentList>
        <CommandContainer name="TwiceContainer"><EntryList>
          <ArgumentRefEntry argumentRef="N"/>
          <ContainerRefEntry containerRef="Pair"><RepeatEntry><Count>
            <DynamicValue><ArgumentInstanceRef argumentRef="N"/>
            </DynamicValue></Count></RepeatEntry></ContainerRefEntry>
          <ArgumentRefEntry argumentRef="M"/>
          <ContainerRefEntry containerRef="Pair"><RepeatEntry><Count>
            <DynamicValue><ArgumentInstanceRef argumentRef="M"/>
            </DynamicValue></Count></RepeatEntry></ContainerRefEntry>
        </EntryList></CommandContainer></MetaCommand></MetaCommandSet>
      <CommandContainerSet><CommandContainer name="Pair"><EntryList>
        <ParameterRefEntry parameterRef="A"/></EntryList>
      </CommandContainer></CommandContainerSet>
    </CommandMetaData></SpaceSystem>"#;
    let m = read_with(
        doc,
        "valid-range:runtime-error,repeat-count:count-all,\
         repeat-encode:each-copy",
    );
    let cmd = m.meta_command(m.top(), "/Sat/Twice").unwrap();
    for name in ["Pair", "Pair[0].A"] {
        let e = m.entry_slots(cmd, name).unwrap_err();
        assert_eq!(
            e.reason.as_deref(),
            Some(
                "/Sat/Twice refers to Pair in more than one entry, so its \
                 copies have no slots"
            ),
            "{name}"
        );
    }
    // Whole, they still unpack and pack again.
    let data = [1, 5, 2, 6, 7];
    let mut scratch = m.scratch();
    m.unpack(cmd, &data, &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    assert_eq!(pack(&m, cmd, &store).unwrap(), data);
}

/// The Log vector: records (3, 0x1234) and (15, -1).
const LOG: &str = "0918c02a000a023048d000f3fffc008000";

#[test]
fn the_copies_of_a_repeated_telemetry_container_have_slots() {
    let m = demo();
    let root = m.container(m.top(), "/Demo/CCSDSPacket").unwrap();
    let mut scratch = m.scratch();
    let log = m.unpack(root, &bytes(LOG), &mut scratch).unwrap();
    assert_eq!(m.path_of_node(log), "/Demo/Log");
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    assert_eq!(
        entry_values(&m, &store, log, "LogRecord")[..6],
        [Some(3), Some(0x1234), Some(15), Some(-1), None, None]
    );
    let r = m.entry(log, "LogRecord[1].Reading").unwrap();
    assert_eq!(m.path_of_slot(r), "/Demo/Log#LogRecord[1].Reading");
    assert_eq!(pack(&m, log, &store).unwrap(), bytes(LOG));
    // The same packing rules as a command's copies.
    let c = m.entry(log, "LogRecord[3].Channel").unwrap();
    store.set(c, Datum::Int(1)).unwrap();
    assert_eq!(
        copies_fault(&m, log, &store),
        (
            CopyFault::Gap,
            "/Demo/Log#LogRecord[3].Channel".into(),
            "/Demo/Log#LogRecord[2].Channel".into()
        )
    );
    store.clear(c);
    let c = m.entry(log, "LogRecord[2].Channel").unwrap();
    store.set(c, Datum::Int(1)).unwrap();
    assert_eq!(
        copies_fault(&m, log, &store),
        (
            CopyFault::Partial,
            "/Demo/Log#LogRecord[2].Reading".into(),
            "/Demo/Log#LogRecord[2].Channel".into()
        )
    );
}

#[test]
fn a_telemetry_container_repeated_in_two_entries_has_no_slots() {
    let doc = r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
        name="Sat"><TelemetryMetaData>
      <ParameterTypeSet><IntegerParameterType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
        <ValidRange minInclusive="0" maxInclusive="3"/>
        </IntegerParameterType></ParameterTypeSet>
      <ParameterSet><Parameter name="A" parameterTypeRef="U8"/>
        <Parameter name="N" parameterTypeRef="U8"/>
        <Parameter name="M" parameterTypeRef="U8"/></ParameterSet>
      <ContainerSet>
        <SequenceContainer name="P"><EntryList>
          <ParameterRefEntry parameterRef="N"/>
          <ContainerRefEntry containerRef="Pair"><RepeatEntry><Count>
            <DynamicValue><ParameterInstanceRef parameterRef="N"/>
            </DynamicValue></Count></RepeatEntry></ContainerRefEntry>
          <ParameterRefEntry parameterRef="M"/>
          <ContainerRefEntry containerRef="Pair"><RepeatEntry><Count>
            <DynamicValue><ParameterInstanceRef parameterRef="M"/>
            </DynamicValue></Count></RepeatEntry></ContainerRefEntry>
        </EntryList></SequenceContainer>
        <SequenceContainer name="Pair"><EntryList>
          <ParameterRefEntry parameterRef="A"/></EntryList>
        </SequenceContainer>
      </ContainerSet>
    </TelemetryMetaData></SpaceSystem>"#;
    let m = read_with(
        doc,
        "valid-range:runtime-error,repeat-count:count-all,\
         repeat-encode:each-copy",
    );
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let e = m.entry_slots(p, "Pair").unwrap_err();
    assert_eq!(
        e.reason.as_deref(),
        Some(
            "/Sat/P refers to Pair in more than one entry, so its copies \
             have no slots"
        )
    );
    let data = [1, 2, 2, 3, 1];
    let mut scratch = m.scratch();
    m.unpack(p, &data, &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    assert_eq!(pack(&m, p, &store).unwrap(), data);
}

/// The Samples vector, whose label "hi" is followed by its terminator
/// within its size.
const SAMPLES: &str = "08fac02a0013030001fffe7fff1234568a0ad0d200000005bd5a";

#[test]
fn a_size_the_program_sets_must_agree_with_the_packet() {
    let m = demo();
    let root = m.container(m.top(), "/Demo/CCSDSPacket").unwrap();
    let mut scratch = m.scratch();
    let node = m.unpack(root, &bytes(SAMPLES), &mut scratch).unwrap();
    assert_eq!(m.path_of_node(node), "/Demo/Samples");
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    for name in ["PayloadSize", "SampleCount"] {
        let slot = m.entry(node, name).unwrap();
        let Some(Datum::Int(kept)) = store.get(slot) else {
            panic!("{name} wasn't kept");
        };
        // Set to what the packet works out, it packs.
        store.set(slot, Datum::Int(kept)).unwrap();
        assert_eq!(pack(&m, node, &store).unwrap(), bytes(SAMPLES), "{name}");
        store.set(slot, Datum::Int(kept + 1)).unwrap();
        let e = pack(&m, node, &store).unwrap_err();
        assert_eq!(e, RunError::Computed { slot }, "{name}");
        assert_eq!(
            m.describe(&e),
            format!(
                "/Demo/{name} is set, but not to what packing works out \
                 for it from the packet (a size, a count or an error check)"
            )
        );
        // Cleared, it is worked out again.
        store.clear(slot);
        assert_eq!(pack(&m, node, &store).unwrap(), bytes(SAMPLES), "{name}");
    }
}

#[test]
fn a_copy_that_breaks_its_containers_criteria_is_named() {
    // Each copy of Limits' container inherits LimitKind = 7.
    let m = demo();
    let (cmd, mut store) = command(&m, LIMITS);
    let kind = m.entry(cmd, "LimitsContainer[1].LimitKind").unwrap();
    store.set(kind, Datum::Int(3)).unwrap();
    let e = pack(&m, cmd, &store).unwrap_err();
    let RunError::Requires { place, got, .. } = e else {
        panic!("{e:?}");
    };
    assert_eq!((place, got), (Place::Slot(kind), Shown::Int(3)));
    assert_eq!(
        m.describe(&e),
        "/Demo/SetManyLimits#LimitsContainer[1].LimitKind is 3, but \
         /Demo/Limits requires LimitKind = 7"
    );
    // So is a copy a condition includes, as SetLimits' second, with the
    // value the program set.
    let (cmd, mut store) = command(&m, "112ec002000b120107ffff000107fffe0002");
    store
        .set(m.entry(cmd, "LimitKind").unwrap(), Datum::Int(3))
        .unwrap();
    let e = pack(&m, cmd, &store).unwrap_err();
    assert_eq!(
        m.describe(&e),
        "/Demo/LimitsBase#LimitKind is 3, but /Demo/Limits requires \
         LimitKind = 7"
    );
}

#[test]
fn unpacking_a_copy_that_breaks_its_criteria_names_it() {
    let m = demo();
    let root = m.meta_command(m.top(), "/Demo/CCSDSCommand").unwrap();
    let mut scratch = m.scratch();
    for (h, said) in [
        (
            "112ec003000b130207ffff000108006400c8",
            "/Demo/SetManyLimits#LimitsContainer[1].LimitKind is 8, but \
             /Demo/Limits requires LimitKind = 7",
        ),
        (
            "112ec002000b120107ffff000108fffe0002",
            "/Demo/LimitsBase#LimitKind is 8, but /Demo/Limits requires \
             LimitKind = 7",
        ),
    ] {
        let e = m.unpack(root, &bytes(h), &mut scratch).unwrap_err();
        assert!(
            matches!(
                e,
                RunError::Requires {
                    got: Shown::Int(8),
                    ..
                }
            ),
            "{e:?}"
        );
        assert_eq!(m.describe(&e), said);
    }
}

/// A mission whose criteria compare a float, a string and an assignment
/// in a container repeated in two entries, whose copies have no slots.
/// `@T@` stands for [`OK`].
const SHOWN: &str = r#"<SpaceSystem
    xmlns="http://www.omg.org/spec/XTCE/20250214" name="Sat">
  <CommandMetaData>
    <ArgumentTypeSet>
      <IntegerArgumentType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
      <FloatArgumentType name="F32" sizeInBits="32">
        <FloatDataEncoding sizeInBits="32"/></FloatArgumentType>
      <StringArgumentType name="Text">
        <StringDataEncoding><SizeInBits><Fixed>
          <FixedValue>960</FixedValue></Fixed></SizeInBits>
        </StringDataEncoding></StringArgumentType>
    </ArgumentTypeSet>
    <MetaCommandSet>
      <MetaCommand name="Kinds" abstract="true">
        <ArgumentList><Argument name="K" argumentTypeRef="U8"/>
          <Argument name="G" argumentTypeRef="F32"/>
          <Argument name="T" argumentTypeRef="Text"/></ArgumentList>
        <CommandContainer name="KC"><EntryList>
          <ArgumentRefEntry argumentRef="K"/>
          <ArgumentRefEntry argumentRef="G"/>
          <ArgumentRefEntry argumentRef="T"/></EntryList>
        </CommandContainer>
      </MetaCommand>
      <MetaCommand name="Fixed" abstract="true">
        <BaseMetaCommand metaCommandRef="Kinds"><ArgumentAssignmentList>
          <ArgumentAssignment argumentName="K" argumentValue="1"/>
          <ArgumentAssignment argumentName="G" argumentValue="1.5"/>
          <ArgumentAssignment argumentName="T" argumentValue="@T@"/>
        </ArgumentAssignmentList></BaseMetaCommand>
        <CommandContainer name="FC"><EntryList/>
          <BaseContainer containerRef="KC"/></CommandContainer>
      </MetaCommand>
      <MetaCommand name="Many">
        <ArgumentList><Argument name="N" argumentTypeRef="U8"/>
        </ArgumentList>
        <CommandContainer name="ManyC"><EntryList>
          <ArgumentRefEntry argumentRef="N"/>
          <ContainerRefEntry containerRef="FC"><RepeatEntry><Count>
            <DynamicValue><ArgumentInstanceRef argumentRef="N"/>
            </DynamicValue></Count></RepeatEntry></ContainerRefEntry>
        </EntryList></CommandContainer>
      </MetaCommand>
      <MetaCommand name="Twice">
        <ArgumentList><Argument name="N" argumentTypeRef="U8"/>
        </ArgumentList>
        <CommandContainer name="TwiceC"><EntryList>
          <ArgumentRefEntry argumentRef="N"/>
          <ContainerRefEntry containerRef="FC"><RepeatEntry><Count>
            <DynamicValue><ArgumentInstanceRef argumentRef="N"/>
            </DynamicValue></Count></RepeatEntry></ContainerRefEntry>
          <ContainerRefEntry containerRef="FC"><RepeatEntry><Count>
            <DynamicValue><ArgumentInstanceRef argumentRef="N"/>
            </DynamicValue></Count></RepeatEntry></ContainerRefEntry>
        </EntryList></CommandContainer>
      </MetaCommand>
    </MetaCommandSet>
  </CommandMetaData></SpaceSystem>"#;

/// The T each copy of [`SHOWN`]'s FC must have.
const OK: &[u8] = &[b'x'; 120];

/// Gives the bytes of one copy of [`SHOWN`]'s FC.
///
/// # Arguments
///
/// * `k` - Its K.
/// * `g` - Its G.
/// * `t` - Its T, padded to 120 bytes.
///
/// # Returns
///
/// The bytes.
fn shown_copy(k: u8, g: f32, t: &[u8]) -> Vec<u8> {
    let mut out = vec![k];
    out.extend(g.to_be_bytes());
    let mut text = t.to_vec();
    text.resize(120, 0);
    out.extend(text);
    out
}

#[test]
fn requires_messages_show_floats_and_text() {
    let doc = SHOWN.replace("@T@", std::str::from_utf8(OK).unwrap());
    let m = read_with(
        &doc,
        "string-fixed-padding:keep-padding,included-assignment:checked,\
         repeat-count:count-all,repeat-encode:each-copy",
    );
    let many = m.meta_command(m.top(), "/Sat/Many").unwrap();
    let mut scratch = m.scratch();
    // Fifty characters, in the field's 120 bytes, are shown whole; more
    // are cut after fifty, never inside one.
    let fifty = format!("{}{}", "€".repeat(35), "a".repeat(15));
    let sixty = "é".repeat(60);
    for (copy, said) in [
        (shown_copy(1, 2.5, OK), "G is 2.5".to_string()),
        (shown_copy(2, 1.5, OK), "K is 2".to_string()),
        (
            shown_copy(1, 1.5, fifty.as_bytes()),
            format!("T is \"{fifty}\""),
        ),
        (
            shown_copy(1, 1.5, sixty.as_bytes()),
            format!("T is \"{}...\"", "é".repeat(50)),
        ),
    ] {
        let mut packet = vec![1];
        packet.extend(copy);
        let e = m.unpack(many, &packet, &mut scratch).unwrap_err();
        let full = m.describe_in(&e, Source::Scratch(&scratch));
        assert!(
            full.starts_with(&format!("/Sat/Many#FC[0].{said}, but")),
            "{full}"
        );
        if said.starts_with('T') {
            assert!(m.describe(&e).contains("T is a string, but"));
        }
    }
    // Copies with no slots are named as slots would be.
    let twice = m.meta_command(m.top(), "/Sat/Twice").unwrap();
    let mut packet = vec![1];
    packet.extend(shown_copy(1, 1.5, OK));
    packet.extend(shown_copy(3, 1.5, OK));
    let e = m.unpack(twice, &packet, &mut scratch).unwrap_err();
    assert!(
        matches!(
            e,
            RunError::Requires {
                place: Place::Whole { .. },
                ..
            }
        ),
        "{e:?}"
    );
    assert_eq!(
        m.describe(&e),
        "/Sat/Twice#FC[0].K is 3, but /Sat/Fixed requires K = 1"
    );
}

#[test]
fn abstract_nodes_are_refused_for_packing() {
    let m = demo();
    assert_eq!(m.unsupported(), Vec::<String>::new());
    let abstract_ = m.container(m.top(), "/Demo/CCSDSPacket").unwrap();
    let mut out = Buffer::with_capacity(64);
    let e = m.pack(abstract_, &m.store(), &mut out).unwrap_err();
    assert!(matches!(e, RunError::Unsupported(_)), "{e:?}");
    let want = "not supported yet: /Demo/CCSDSPacket is abstract, and by \
                default tcs-xtce packs no abstract container or \
                meta-command, as the XTCE schema says one is never made a \
                packet of its own, though the Green Book's inheritance \
                example makes one (contradictory 61 in tcs-xtce's XTCE \
                issues): pack one derived from it instead, or give \
                Resolutions::parse([\"abstract-packet:pack\"]) to pack it as \
                a packet of its own entries";
    assert_eq!(m.describe(&e), want);
    // Each front end's spelling of the setting that packs it.
    for (spelling, setting) in [
        (Spelling::CommandLine, "--resolve-open abstract-packet:pack"),
        (Spelling::C, "the resolve argument \"abstract-packet:pack\""),
        (Spelling::Python, "resolve_open=[\"abstract-packet:pack\"]"),
    ] {
        let got = m.describe_as(&e, spelling);
        assert!(got.contains(setting), "{got}");
        assert!(!got.contains("Resolutions::parse"), "{got}");
        assert_eq!(
            got,
            want.replace(
                "Resolutions::parse([\"abstract-packet:pack\"])",
                setting
            )
        );
    }
    // Into a buffer, whole or cut short.
    let mut buf = [0u8; 512];
    assert_eq!(m.describe_into(&e, None, &mut buf), (want, want.len()));
    let mut buf = [0u8; 10];
    assert_eq!(
        m.describe_into(&e, None, &mut buf),
        ("not suppor", want.len())
    );
}

/// The vector of a packet with a transform: XorBlock, its data masked.
const XOR: &str = "0a62c02a0004f0e1968777";

#[test]
fn algorithms_are_listed_and_needed_until_supplied() {
    let mut m = demo();
    let left: Vec<_> = m
        .algorithms()
        .into_iter()
        .filter(|a| !a.2)
        .map(|a| a.0.to_string())
        .collect();
    assert!(left.iter().any(|a| a == "Unmask"), "{left:?}");
    let root = m.container(m.top(), "/Demo/CCSDSPacket").unwrap();
    let mut scratch = m.scratch();
    let e = m.unpack(root, &bytes(XOR), &mut scratch).unwrap_err();
    let RunError::Packet(p) = &e else {
        panic!("{e:?}")
    };
    assert_eq!(p.kind(), "NoAlgorithm", "{e:?}");
    // Of another kind, or not of the mission.
    assert!(m
        .set_algorithm("Unmask", Algorithm::criterion(|_| Some(true)))
        .is_err());
    assert!(m
        .set_algorithm("/Demo/Nothing", Algorithm::criterion(|_| Some(true)))
        .is_err());
    common::set_algorithms(&mut m);
    assert!(m.algorithms().iter().all(|a| a.2));
    let got = m.unpack(root, &bytes(XOR), &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let mut out = Buffer::with_capacity(256);
    assert_eq!(m.pack(got, &store, &mut out).unwrap(), &bytes(XOR)[..]);
}

#[test]
fn raw_values_are_read_and_packed_as_they_are() {
    let m = demo();
    let top = m.top();
    let root = m.container(top, "/Demo/CCSDSPacket").unwrap();
    let mut scratch = m.scratch();
    let hk = m.unpack(root, &bytes(HK), &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    // An 8-bit raw value, calibrated by a spline to degrees C.
    let temp = m.parameter(top, "/Demo/Temperature").unwrap();
    assert!(matches!(store.get(temp), Some(Datum::Float(_))));
    let Some(Datum::Int(raw)) = store.get_raw(temp).value() else {
        panic!("no raw value: {:?}", store.get_raw(temp).value());
    };
    // Packing the raw value as it is gives the packet back.
    store.set_raw(temp, Datum::Int(raw)).unwrap();
    assert_eq!(store.get(temp), None);
    let mut out = Buffer::with_capacity(256);
    assert_eq!(m.pack(hk, &store, &mut out).unwrap(), &bytes(HK)[..]);
    // Any value the encoding holds can be sent, whatever it calibrates
    // to; one it doesn't hold can't.
    store.set_raw(temp, Datum::Int(255)).unwrap();
    let packed = m.pack(hk, &store, &mut out).unwrap().to_vec();
    m.unpack(root, &packed, &mut scratch).unwrap();
    let mut other = m.store();
    other.commit(&scratch).unwrap();
    assert_eq!(other.get_raw(temp).value(), Some(Datum::Int(255)));
    // It is refused when it is set, not only when it is packed.
    let e = store.set_raw(temp, Datum::Int(256)).unwrap_err();
    assert!(matches!(e, SetError::Range { .. }), "{e:?}");
    assert_eq!(store.get_raw(temp).value(), Some(Datum::Int(255)));
    assert!(matches!(
        store.set_raw(temp, Datum::Float(1.0)),
        Err(SetError::Kind { .. })
    ));
}

/// The XML of a mission whose packet P holds U, a float calibrated by
/// halving on a 128-bit unsigned encoding, and S, an 8-bit checksum that
/// custom algorithm Peek works out, given U as its input `u`.
const RAW_U128: &str = r#"
    <ParameterTypeSet>
      <FloatParameterType name="UT" sizeInBits="64">
        <IntegerDataEncoding sizeInBits="128"><DefaultCalibrator>
          <PolynomialCalibrator><Term coefficient="0.5" exponent="1"/>
          </PolynomialCalibrator></DefaultCalibrator>
        </IntegerDataEncoding></FloatParameterType>
      <IntegerParameterType name="ST" signed="false">
        <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="U" parameterTypeRef="UT"/>
      <Parameter name="S" parameterTypeRef="ST"/>
    </ParameterSet>
    <ContainerSet><SequenceContainer name="P">
      <BinaryEncoding><ErrorDetectCorrect>
        <Checksum name="custom" parameterRef="S">
          <InputAlgorithm name="Peek"><InputSet>
            <InputParameterInstanceRef parameterRef="U" inputName="u"/>
          </InputSet></InputAlgorithm>
        </Checksum>
      </ErrorDetectCorrect></BinaryEncoding>
      <EntryList>
        <ParameterRefEntry parameterRef="U"/>
        <ParameterRefEntry parameterRef="S"/>
      </EntryList></SequenceContainer></ContainerSet>"#;

#[test]
fn a_raw_value_of_2_127_or_more_is_given_back_whole() {
    // Packed as it is and given back whole; an algorithm's input reads its
    // engineering value, as decoding gives it.
    let text = xtce::mission(RAW_U128, "");
    let r = Resolutions::parse([
        "wide-calibration:double",
        "calibrated-rounding:half-up",
    ])
    .unwrap();
    let mut m =
        Mission::read_from_with(numbered([text.as_bytes()]), &r).unwrap();
    // Peek's checksum is 7; it keeps the input it was given.
    let seen = std::sync::Arc::new(std::sync::Mutex::new(None));
    let keep = seen.clone();
    m.set_algorithm(
        "Peek",
        Algorithm::checksum_in(move |i, _, _, _| {
            *keep.lock().unwrap() = Some(format!("{:?}", i.named("u")));
            Some(7)
        }),
    )
    .unwrap();
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let u = m.entry(p, "U").unwrap();
    let x = (1u128 << 127) + 5;
    let mut le = [0u8; WIDE_BYTES];
    le[..16].copy_from_slice(&x.to_le_bytes());
    let raw = from_le_bytes(&le).unwrap();
    let mut store = m.store();
    store.set_raw(u, Datum::Big(&raw)).unwrap();
    assert_eq!(store.get_raw(u).value(), Some(Datum::Big(&raw)));
    // U's 16 bytes, 80, fourteen zeros, 05, most significant first, then
    // S's 7.
    let mut want = [0u8; 17];
    want[0] = 0x80;
    want[15] = 5;
    want[16] = 7;
    assert_eq!(pack(&m, p, &store).unwrap(), want);
    // Peek, given U while it was packed, saw its engineering value, as
    // decoding would give it: half the raw value, 2^126 as a double.
    let eng = x as f64 * 0.5;
    assert_eq!(eng, 2f64.powi(126));
    assert_eq!(
        seen.lock().unwrap().as_deref(),
        Some(format!("{:?}", Some(Datum::Float(eng))).as_str())
    );
    // Set as a UInt, it is the same raw value.
    store.set_raw(u, Datum::UInt(x)).unwrap();
    assert_eq!(store.get_raw(u).value(), Some(Datum::Big(&raw)));
    assert_eq!(pack(&m, p, &store).unwrap(), want);
    // Unpacked, the raw value is given back as it was set.
    let mut scratch = m.scratch();
    assert_eq!(m.unpack(p, &want, &mut scratch).unwrap(), p);
    let mut back = m.store();
    back.commit(&scratch).unwrap();
    assert_eq!(back.get_raw(u).value(), Some(Datum::Big(&raw)));
}

#[test]
fn a_wide_raw_value_given_as_text_is_checked_in_the_stores_room() {
    // Giving a field's raw value as text checks it before the slot
    // changes; a value of more than 64 bits is checked in the room the
    // store made for one, not in storage made then, which a debug build
    // refuses.
    let text = xtce::mission(RAW_U128, "");
    let r = Resolutions::parse([
        "wide-calibration:double",
        "calibrated-rounding:half-up",
    ])
    .unwrap();
    let m = Mission::read_from_with(numbered([text.as_bytes()]), &r).unwrap();
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let u = m.entry(p, "U").unwrap();
    let x = (1u128 << 127) + 5;
    let mut le = [0u8; WIDE_BYTES];
    le[..16].copy_from_slice(&x.to_le_bytes());
    let raw = from_le_bytes(&le).unwrap();
    let mut store = m.store();
    m.set_field_text(&mut store, p, "U", Form::Raw, &x.to_string())
        .unwrap();
    assert_eq!(store.get_raw(u).value(), Some(Datum::Big(&raw)));
}

/// The XML of a mission whose packet P holds F, a float calibrated by
/// halving on an 8-bit unsigned encoding, and then B, an 8-bit integer
/// included only where F's raw value is 6.
const RAW_COMPARED: &str = r#"
    <ParameterTypeSet>
      <FloatParameterType name="FT" sizeInBits="64">
        <IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
          <PolynomialCalibrator><Term coefficient="0.5" exponent="1"/>
          </PolynomialCalibrator></DefaultCalibrator>
        </IntegerDataEncoding></FloatParameterType>
      <IntegerParameterType name="BT" signed="false">
        <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="F" parameterTypeRef="FT"/>
      <Parameter name="B" parameterTypeRef="BT"/>
    </ParameterSet>
    <ContainerSet><SequenceContainer name="P">
      <EntryList>
        <ParameterRefEntry parameterRef="F"/>
        <ParameterRefEntry parameterRef="B"><IncludeCondition>
          <Comparison parameterRef="F" value="6"
            useCalibratedValue="false"/>
        </IncludeCondition></ParameterRefEntry>
      </EntryList></SequenceContainer></ContainerSet>"#;

#[test]
fn a_raw_value_set_raw_is_compared_as_its_raw_value() {
    // A comparison of F's raw value reads the raw value the program set,
    // as it does the one encoding F's value gives.
    let text = xtce::mission(RAW_COMPARED, "");
    // F is also packed from its engineering value, through its calibrator
    // inverted (undefined 158).
    let r = Resolutions::parse([
        "calibrated-rounding:half-up",
        "calibrator-inverse:invert",
    ])
    .unwrap();
    let m = Mission::read_from_with(numbered([text.as_bytes()]), &r).unwrap();
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let f = m.entry(p, "F").unwrap();
    let b = m.entry(p, "B").unwrap();
    let mut store = m.store();
    store.set(b, Datum::Int(9)).unwrap();
    store.set_raw(f, Datum::Int(6)).unwrap();
    assert_eq!(pack(&m, p, &store).unwrap(), [6, 9]);
    // B, given, would be lost where it is left out: refused, as
    // --resolve-open excluded-value:runtime-error asks (undefined 97).
    store.set_raw(f, Datum::Int(5)).unwrap();
    let e = pack(&m, p, &store).unwrap_err();
    assert!(m.describe(&e).contains("excluded-value:ignore"), "{e:?}");
    store.clear(b);
    assert_eq!(pack(&m, p, &store).unwrap(), [5]);
    store.set(b, Datum::Int(9)).unwrap();
    store.set(f, Datum::Float(3.0)).unwrap();
    assert_eq!(pack(&m, p, &store).unwrap(), [6, 9]);
    // Unpacked, the raw value is compared too.
    let mut scratch = m.scratch();
    m.unpack(p, &[6, 9], &mut scratch).unwrap();
    let mut back = m.store();
    back.commit(&scratch).unwrap();
    assert_eq!(back.get(b), Some(Datum::Int(9)));
}

/// The XML of a mission whose packet P holds U, an 8-bit unsigned
/// integer calibrated by ten times its 8-bit raw value, and S, an 8-bit
/// checksum that custom algorithm Peek works out, given U as its input
/// `u`.
const RAW_TENFOLD: &str = r#"
    <ParameterTypeSet>
      <IntegerParameterType name="UT" signed="false" sizeInBits="8">
        <IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
          <PolynomialCalibrator><Term coefficient="10" exponent="1"/>
          </PolynomialCalibrator></DefaultCalibrator>
        </IntegerDataEncoding></IntegerParameterType>
      <IntegerParameterType name="ST" signed="false">
        <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="U" parameterTypeRef="UT"/>
      <Parameter name="S" parameterTypeRef="ST"/>
    </ParameterSet>
    <ContainerSet><SequenceContainer name="P">
      <BinaryEncoding><ErrorDetectCorrect>
        <Checksum name="custom" parameterRef="S">
          <InputAlgorithm name="Peek"><InputSet>
            <InputParameterInstanceRef parameterRef="U" inputName="u"/>
          </InputSet></InputAlgorithm>
        </Checksum>
      </ErrorDetectCorrect></BinaryEncoding>
      <EntryList>
        <ParameterRefEntry parameterRef="U"/>
        <ParameterRefEntry parameterRef="S"/>
      </EntryList></SequenceContainer></ContainerSet>"#;

#[test]
fn an_input_reading_a_raw_value_with_no_engineering_value_is_refused() {
    // A raw value of 100 calibrates to 1000, which U's 8 bits don't hold:
    // Peek's input reads the engineering value, and so packing fails,
    // naming the value and the input, rather than Peek being given no
    // value for it.
    let text = xtce::mission(RAW_TENFOLD, "");
    let r = Resolutions::parse(["calibrated-rounding:half-up"]).unwrap();
    let mut m =
        Mission::read_from_with(numbered([text.as_bytes()]), &r).unwrap();
    let called = std::sync::Arc::new(AtomicBool::new(false));
    let note = called.clone();
    m.set_algorithm(
        "Peek",
        Algorithm::checksum_in(move |_, _, _, _| {
            note.store(true, Ordering::SeqCst);
            Some(7)
        }),
    )
    .unwrap();
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let u = m.entry(p, "U").unwrap();
    let mut store = m.store();
    // 25 calibrates to 250, which U holds.
    store.set_raw(u, Datum::Int(25)).unwrap();
    assert_eq!(pack(&m, p, &store).unwrap(), [25, 7]);
    assert!(called.swap(false, Ordering::SeqCst));
    store.set_raw(u, Datum::Int(100)).unwrap();
    let mut out = Buffer::with_capacity(8);
    let e = m.pack(p, &store, &mut out).unwrap_err();
    assert!(matches!(e, RunError::RawInput { .. }), "{e:?}");
    assert!(!called.load(Ordering::SeqCst));
    let s = m.describe(&e);
    assert!(
        s.starts_with(
            "/Sat/U is set raw, to 100, which gives no engineering value of \
             its type: the value it calibrates to, or the raw value itself, \
             is outside what the type holds; but input u of the algorithm \
             Peek reads its engineering value. Set it as an engineering \
             value instead"
        ),
        "{s}"
    );
    assert!(
        s.contains(r#"give Resolutions::parse(["valid-range:accept"])"#),
        "{s}"
    );
    // Without the mission, the numbers are named.
    let d = e.to_string();
    assert!(d.contains("input name number"), "{d}");
    // Unpacking and classifying, which share the error path, give their
    // own errors, never the refused input's: decoding reads no raw value
    // set.
    let mut scratch = m.scratch();
    for e in [
        m.unpack(p, &[25], &mut scratch).unwrap_err(),
        m.classify(p, &[25], &mut scratch).unwrap_err(),
    ] {
        assert!(matches!(e, RunError::Packet(_)), "{e:?}");
    }
    assert_eq!(m.unpack(p, &[25, 7], &mut scratch).unwrap(), p);
    assert_eq!(m.classify(p, &[25, 7], &mut scratch).unwrap(), p);
}

#[test]
fn the_digest_is_xtce_digest_s() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/mission/demo.xtce");
    let want = tcsxtce_parse::digest::digest_file_bytes(&path).unwrap();
    assert_eq!(demo().digest(), want);
}

#[test]
fn a_whole_value_is_read_slot_by_slot() {
    let m = demo();
    let root = m.container(m.top(), "/Demo/CCSDSPacket").unwrap();
    let mut scratch = m.scratch();
    m.unpack(root, &bytes("095ec02a0005123520abcd77"), &mut scratch)
        .unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let probes = m.parameter_slots(m.top(), "/Demo/Probes").unwrap();
    let mut got = Vec::new();
    store.each(probes, |s, v| {
        got.push((m.path_of_slot(s).to_string(), v.map(|d| format!("{d:?}"))))
    });
    let want = [
        ("/Demo/Probes[0].Id", "Int(1)"),
        ("/Demo/Probes[0].Gain0", "Int(2)"),
        ("/Demo/Probes[0].Gain1", "Int(3)"),
        ("/Demo/Probes[1].Id", "Int(5)"),
        ("/Demo/Probes[1].Gain0", "Int(2)"),
        ("/Demo/Probes[1].Gain1", "Int(0)"),
    ];
    let want: Vec<_> = want
        .iter()
        .map(|(p, v)| (p.to_string(), Some(v.to_string())))
        .collect();
    assert_eq!(got, want);
}

/// A mission whose one packet is a signed integer of 128 bits, the most
/// tcs-xtce holds, then a byte.
const HUGE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214" name="Huge">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="BigType" signed="true" sizeInBits="128">
        <IntegerDataEncoding sizeInBits="128" encoding="twosComplement"/>
      </IntegerParameterType>
      <IntegerParameterType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="Big" parameterTypeRef="BigType"/>
      <Parameter name="Tail" parameterTypeRef="U8"/>
    </ParameterSet>
    <ContainerSet>
      <SequenceContainer name="Packet">
        <EntryList>
          <ParameterRefEntry parameterRef="Big"/>
          <ParameterRefEntry parameterRef="Tail"/>
        </EntryList>
      </SequenceContainer>
    </ContainerSet>
  </TelemetryMetaData>
</SpaceSystem>
"#;

#[test]
fn integers_of_128_bits_unpack_and_pack() {
    let m = Mission::read_from(numbered([HUGE.as_bytes()])).unwrap();
    assert_eq!(m.unsupported(), Vec::<String>::new());
    let top = m.top();
    let packet = m.container(top, "/Huge/Packet").unwrap();
    // -2, then 7: 16 bytes of all ones but the last bit, then the byte.
    let mut data = vec![0xffu8; 16];
    data[15] = 0xfe;
    data.push(7);
    let mut scratch = m.scratch();
    m.unpack(packet, &data, &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let big = m.parameter(top, "/Huge/Big").unwrap();
    assert_eq!(store.get(big), Some(Datum::Int(-2)));
    let mut out = Buffer::with_capacity(256);
    assert_eq!(m.pack(packet, &store, &mut out).unwrap(), &data[..]);
    // 2^126 fits 128 signed bits; 2^127 doesn't.
    let one = num_bigint::BigInt::from(1);
    let fits = tcsxtce_parse::dynxtce::from_big(&(&one << 126)).unwrap();
    store.set(big, Datum::Big(&fits)).unwrap();
    let packed = m.pack(packet, &store, &mut out).unwrap().to_vec();
    m.unpack(packet, &packed, &mut scratch).unwrap();
    let mut other = m.store();
    other.commit(&scratch).unwrap();
    assert_eq!(other.get(big), Some(Datum::Int(1i128 << 126)));
    // Refused when it is set, not only when it is packed.
    let over = tcsxtce_parse::dynxtce::from_big(&(&one << 127)).unwrap();
    assert!(matches!(
        store.set(big, Datum::Big(&over)),
        Err(SetError::Range { .. })
    ));
}

#[test]
fn integers_of_more_than_128_bits_are_refused() {
    // tcs-xtce's own limitation: an integer encoding, or an integer type,
    // of more than 128 bits is unsupported, naming the limit.
    for (enc, ty) in [(129, 128), (1000, 128), (8, 129)] {
        let text = HUGE
            .replace(
                r#"sizeInBits="128" encoding"#,
                &format!(r#"sizeInBits="{enc}" encoding"#),
            )
            .replace(
                r#"signed="true" sizeInBits="128""#,
                &format!(r#"signed="true" sizeInBits="{ty}""#),
            );
        let Err(e) = Mission::read_from(numbered([text.as_bytes()])) else {
            panic!("{enc}/{ty}: not refused")
        };
        let msg = format!("{e:?}");
        assert!(msg.starts_with("Unsupported("), "{msg}");
        let bits = if enc > 128 { enc } else { ty };
        assert!(
            msg.contains(&format!("{bits} bits"))
                && msg.contains("at most 128 bits"),
            "{msg}"
        );
    }
}

#[test]
fn times_are_times() {
    let m = demo();
    let top = m.top();
    let slot = |p: &str| m.parameter(top, p).unwrap();
    let (milli, days, iso) = (
        slot("/Demo/MilliTime"),
        slot("/Demo/Days"),
        slot("/Demo/IsoTime"),
    );
    assert_eq!(m.slot_type(milli).time(), Some("absolute"));
    assert_eq!(m.slot_type(days).time(), Some("relative"));
    // A time encoded as text keeps its text.
    assert_eq!(m.slot_type(iso).time(), None);
    assert_eq!(m.slot_type(slot("/Demo/Mode")).time(), None);
    let root = m.container(top, "/Demo/CCSDSPacket").unwrap();
    let mut scratch = m.scratch();
    let times = "099ac02a002a0012d68700030200324282309ce5400000323032362d31\
                 302d32355431323a30303a30305a0102030405ff";
    let got = m.unpack(root, &bytes(times), &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    assert_eq!(store.get(milli), Some(Datum::Time(1234.567)));
    assert_eq!(store.get(days), Some(Datum::Time(259200.0)));
    assert_eq!(store.get(iso), Some(Datum::Str("2026-10-25T12:00:00Z")));
    store.set(days, Datum::Time(86400.0)).unwrap();
    let mut out = Buffer::with_capacity(256);
    let packed = m.pack(got, &store, &mut out).unwrap().to_vec();
    m.unpack(root, &packed, &mut scratch).unwrap();
    let mut other = m.store();
    other.commit(&scratch).unwrap();
    assert_eq!(other.get(days), Some(Datum::Time(86400.0)));
}

#[test]
fn algorithms_may_be_closures_with_state() {
    let mut m = demo();
    common::set_algorithms(&mut m);
    // Unmask with a key it carries, counting its calls.
    let calls = std::sync::Arc::new(AtomicUsize::new(0));
    let (key, seen) = (0x5Au8, calls.clone());
    m.set_algorithm(
        "Unmask",
        Algorithm::binary_from(move |b, out| {
            seen.fetch_add(1, Ordering::Relaxed);
            for (o, &x) in out.iter_mut().zip(b) {
                *o = x ^ key;
            }
            Some((b.len(), b.len()))
        }),
    )
    .unwrap();
    let root = m.container(m.top(), "/Demo/CCSDSPacket").unwrap();
    let mut scratch = m.scratch();
    let got = m.unpack(root, &bytes(XOR), &mut scratch).unwrap();
    assert_eq!(calls.load(Ordering::Relaxed), 1);
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let blob = m.parameter(m.top(), "/Demo/XorBlob").unwrap();
    assert_eq!(
        store.get(blob),
        Some(Datum::Binary(&[0xaa, 0xbb, 0xcc, 0xdd]))
    );
    let mut out = Buffer::with_capacity(256);
    assert_eq!(m.pack(got, &store, &mut out).unwrap(), &bytes(XOR)[..]);
}

#[test]
fn slots_give_the_values_their_nodes_require() {
    let m = demo();
    let required = |cmd: &str, slot: &str| {
        let cmd = m.meta_command(m.top(), cmd).unwrap();
        m.required(cmd, m.entry(cmd, slot).unwrap())
    };
    // Each copy of Limits' container inherits LimitKind = 7.
    for i in 0..2 {
        let slot = format!("LimitsContainer[{i}].LimitKind");
        assert_eq!(required("/Demo/SetManyLimits", &slot), Some(Datum::Int(7)));
    }
    assert_eq!(
        required("/Demo/SetManyLimits", "LimitsContainer[0].Lo"),
        None
    );
    // SetLimits' conditional copy is checked, and still reported.
    assert_eq!(
        required("/Demo/SetLimits", "LimitKind"),
        Some(Datum::Int(7))
    );
    assert_eq!(required("/Demo/SetLimits", "Lo"), None);
    // A command's own assignments, though packing writes them.
    assert_eq!(required("/Demo/SetMode", "APID"), Some(Datum::Int(0x12c)));
    assert_eq!(required("/Demo/SetMode", "Mode"), None);
}

#[test]
fn each_copy_of_an_included_container_has_slots_of_its_own() {
    let m = demo();
    let both = "112ec002000b120107ffff000107fffe0002";
    let (cmd, unpacked) = command(&m, both);
    let path = |n: &str| m.path_of_slot(m.entry(cmd, n).unwrap()).to_string();
    // The first copy keeps its argument's slots, by either name.
    assert_eq!(path("Lo"), "/Demo/Limits#Lo");
    assert_eq!(path("LimitsContainer[0].Lo"), "/Demo/Limits#Lo");
    // The second, its own, named through its include.
    assert_eq!(
        path("LimitsContainer[1].Lo"),
        "/Demo/SetLimits#LimitsContainer[1].Lo"
    );
    let get = |n: &str| unpacked.get(m.entry(cmd, n).unwrap());
    assert_eq!(get("Lo"), Some(Datum::Int(-1)));
    assert_eq!(get("LimitsContainer[1].Lo"), Some(Datum::Int(-2)));
    assert_eq!(get("LimitsContainer[1].Hi"), Some(Datum::Int(2)));
    // A store the program fills packs both copies.
    let mut store = m.store();
    for (n, v) in [
        ("SeqCount", 2),
        ("PacketLength", 11),
        ("Lo", -1),
        ("Hi", 1),
        ("LimitKind", 7),
        ("LimitsContainer[1].Lo", -2),
        ("LimitsContainer[1].Hi", 2),
    ] {
        store.set(m.entry(cmd, n).unwrap(), Datum::Int(v)).unwrap();
    }
    store
        .set(m.entry(cmd, "Both").unwrap(), Datum::Bool(true))
        .unwrap();
    assert_eq!(pack(&m, cmd, &store).unwrap(), bytes(both));
}

/// The `--resolve-open` readings [`INCLUDES`] is read with: tcs-xtce 0's
/// for the issues it reaches.
const INCLUDES_READINGS: &str =
    "valid-range:runtime-error,repeat-count:count-all,\
    repeat-encode:each-copy,base-assignments:optional,argument-no-value:zero";

/// A mission whose commands include containers in each way that names
/// their copies: twice, nested, repeated, along with a repeat of the same
/// container, against an argument of the same name, through a base, and
/// two containers holding the same argument.
const INCLUDES: &str = r#"<SpaceSystem
    xmlns="http://www.omg.org/spec/XTCE/20250214" name="Sat">
  <CommandMetaData>
    <ArgumentTypeSet><IntegerArgumentType name="U8" signed="false">
      <IntegerDataEncoding sizeInBits="8"/>
      <ValidRangeSet><ValidRange minInclusive="0" maxInclusive="3"/>
      </ValidRangeSet></IntegerArgumentType></ArgumentTypeSet>
    <MetaCommandSet>
      <MetaCommand name="Inner" abstract="true">
        <ArgumentList><Argument name="Z" argumentTypeRef="U8"/></ArgumentList>
        <CommandContainer name="BC"><EntryList>
          <ArgumentRefEntry argumentRef="Z"/></EntryList></CommandContainer>
      </MetaCommand>
      <MetaCommand name="Inner2" abstract="true">
        <BaseMetaCommand metaCommandRef="Inner"/>
        <CommandContainer name="BC2"><EntryList/>
          <BaseContainer containerRef="BC"/></CommandContainer>
      </MetaCommand>
      <MetaCommand name="Outer" abstract="true">
        <ArgumentList><Argument name="Y" argumentTypeRef="U8"/></ArgumentList>
        <CommandContainer name="AC"><EntryList>
          <ArgumentRefEntry argumentRef="Y"/>
          <ContainerRefEntry containerRef="BC"/></EntryList>
        </CommandContainer>
      </MetaCommand>
      <MetaCommand name="Nest">
        <CommandContainer name="NestC"><EntryList>
          <ContainerRefEntry containerRef="AC"/>
          <ContainerRefEntry containerRef="AC"/></EntryList>
        </CommandContainer>
      </MetaCommand>
      <MetaCommand name="Rep">
        <ArgumentList><Argument name="N" argumentTypeRef="U8"/></ArgumentList>
        <CommandContainer name="RepC"><EntryList>
          <ArgumentRefEntry argumentRef="N"/>
          <ContainerRefEntry containerRef="AC"><RepeatEntry><Count>
            <DynamicValue><ArgumentInstanceRef argumentRef="N"/>
            </DynamicValue></Count></RepeatEntry></ContainerRefEntry>
        </EntryList></CommandContainer>
      </MetaCommand>
      <MetaCommand name="Mixed">
        <ArgumentList><Argument name="N" argumentTypeRef="U8"/></ArgumentList>
        <CommandContainer name="MixedC"><EntryList>
          <ArgumentRefEntry argumentRef="N"/>
          <ContainerRefEntry containerRef="AC"/>
          <ContainerRefEntry containerRef="AC"><RepeatEntry><Count>
            <DynamicValue><ArgumentInstanceRef argumentRef="N"/>
            </DynamicValue></Count></RepeatEntry></ContainerRefEntry>
        </EntryList></CommandContainer>
      </MetaCommand>
      <MetaCommand name="Clash">
        <ArgumentList><Argument name="AC" argumentTypeRef="U8"/></ArgumentList>
        <CommandContainer name="ClashC"><EntryList>
          <ArgumentRefEntry argumentRef="AC"/>
          <ContainerRefEntry containerRef="AC"/>
          <ContainerRefEntry containerRef="AC"/></EntryList>
        </CommandContainer>
      </MetaCommand>
      <MetaCommand name="Base" abstract="true">
        <CommandContainer name="BaseC"><EntryList>
          <ContainerRefEntry containerRef="AC"/></EntryList>
        </CommandContainer>
      </MetaCommand>
      <MetaCommand name="Derived">
        <BaseMetaCommand metaCommandRef="Base"/>
        <CommandContainer name="DerivedC"><EntryList>
          <ContainerRefEntry containerRef="AC"/></EntryList>
          <BaseContainer containerRef="BaseC"/>
        </CommandContainer>
      </MetaCommand>
      <MetaCommand name="Two">
        <CommandContainer name="TwoC"><EntryList>
          <ContainerRefEntry containerRef="BC"/>
          <ContainerRefEntry containerRef="BC2"/></EntryList>
        </CommandContainer>
      </MetaCommand>
    </MetaCommandSet>
  </CommandMetaData></SpaceSystem>"#;

/// Gives the path of the slot a name finds in a command of [`INCLUDES`].
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `cmd`  - The command's name.
/// * `name` - The name.
///
/// # Returns
///
/// The slot's path, or the lookup's error as text.
fn slot_path(m: &Mission, cmd: &str, name: &str) -> String {
    let cmd = m.meta_command(m.top(), &format!("/Sat/{cmd}")).unwrap();
    match m.entry(cmd, name) {
        Ok(s) => m.path_of_slot(s).to_string(),
        Err(e) => e.reason.unwrap_or_default(),
    }
}

#[test]
fn copies_are_named_through_every_include() {
    let m = read_with(INCLUDES, INCLUDES_READINGS);
    let p = |cmd: &str, name: &str| slot_path(&m, cmd, name);
    // The first copy by its own name and its path; later ones by theirs.
    assert_eq!(p("Nest", "Z"), "/Sat/Inner#Z");
    assert_eq!(p("Nest", "AC[0].BC[0].Z"), "/Sat/Inner#Z");
    assert_eq!(p("Nest", "AC[0].Y"), "/Sat/Outer#Y");
    assert_eq!(p("Nest", "AC[1].Y"), "/Sat/Nest#AC[1].Y");
    assert_eq!(p("Nest", "AC[1].BC[0].Z"), "/Sat/Nest#AC[1].BC[0].Z");
    // A repeated copy's members, nested ones through their includes; the
    // first of a name answers to its name alone too.
    assert_eq!(p("Rep", "AC[1].Y"), "/Sat/Rep#AC[1].Y");
    assert_eq!(p("Rep", "AC[1].BC[0].Z"), "/Sat/Rep#AC[1].BC[0].Z");
    assert_eq!(p("Rep", "AC[1].Z"), "/Sat/Rep#AC[1].BC[0].Z");
    // A container both included and repeated: the repeat has no slots.
    assert_eq!(p("Mixed", "AC[0].BC[0].Z"), "/Sat/Inner#Z");
    let cmd = m.meta_command(m.top(), "/Sat/Mixed").unwrap();
    let why = m.entry_slots(cmd, "AC").unwrap_err().reason.unwrap();
    assert!(why.contains("as well as repeating it"), "{why}");
    // An argument named as the include wins; the copies have no slots.
    assert_eq!(p("Clash", "AC"), "/Sat/Clash#AC");
    assert!(p("Clash", "AC[1].Y").contains("has a value named AC"));
    // Inclusions are numbered through the chain, the base's first.
    assert_eq!(p("Derived", "AC[0].Y"), "/Sat/Outer#Y");
    assert_eq!(p("Derived", "AC[1].Y"), "/Sat/Derived#AC[1].Y");
    // Two containers holding one argument: each numbers its own.
    assert_eq!(p("Two", "Z"), "/Sat/Inner#Z");
    assert_eq!(p("Two", "BC[0].Z"), "/Sat/Inner#Z");
    assert_eq!(p("Two", "BC2[0].Z"), "/Sat/Two#BC2[0].Z");
}

#[test]
fn a_store_the_program_fills_packs_each_copy() {
    let m = read_with(INCLUDES, INCLUDES_READINGS);
    let cmd = m.meta_command(m.top(), "/Sat/Nest").unwrap();
    let mut store = m.store();
    for (n, v) in [("Y", 1), ("Z", 2), ("AC[1].Y", 3), ("AC[1].BC[0].Z", 0)] {
        store.set(m.entry(cmd, n).unwrap(), Datum::Int(v)).unwrap();
    }
    let packed = pack(&m, cmd, &store).unwrap();
    assert_eq!(packed, [1, 2, 3, 0]);
    let mut scratch = m.scratch();
    let got = m.unpack(cmd, &packed, &mut scratch).unwrap();
    let mut back = m.store();
    back.commit(&scratch).unwrap();
    let z = m.entry(got, "AC[1].BC[0].Z").unwrap();
    assert_eq!(back.get(z), Some(Datum::Int(0)));
}

#[test]
fn a_value_set_against_what_its_node_fixes_is_refused() {
    let m = demo();
    let cmd = m.meta_command(m.top(), "/Demo/SetMode").unwrap();
    let mode = "112cc00500010102";
    let mut scratch = m.scratch();
    let root = m.meta_command(m.top(), "/Demo/CCSDSCommand").unwrap();
    assert_eq!(m.unpack(root, &bytes(mode), &mut scratch).unwrap(), cmd);
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    // Unpacked, it packs again.
    assert_eq!(pack(&m, cmd, &store).unwrap(), bytes(mode));
    let apid = m.entry(cmd, "APID").unwrap();
    store.set(apid, Datum::Int(0x12c)).unwrap();
    assert_eq!(pack(&m, cmd, &store).unwrap(), bytes(mode));
    store.set(apid, Datum::Int(0x200)).unwrap();
    let e = pack(&m, cmd, &store).unwrap_err();
    assert!(
        matches!(e, RunError::Requires {
            place: Place::Slot(s), got: Shown::Int(0x200), ..
        } if s == apid),
        "{e:?}"
    );
    assert_eq!(
        m.describe(&e),
        "/Demo/CCSDSCommand#APID is 512, but /Demo/SetMode requires APID = 300"
    );
    // Cleared, it is fixed again.
    store.clear(apid);
    assert_eq!(pack(&m, cmd, &store).unwrap(), bytes(mode));
}

#[test]
fn a_length_field_is_ordinary() {
    // PacketLength is packed as it is set, and must be set.
    let m = demo();
    let mode = "112cc00500010102";
    let (cmd, mut store) = command(&m, mode);
    let length = m.entry(cmd, "PacketLength").unwrap();
    assert_eq!(pack(&m, cmd, &store).unwrap(), bytes(mode));
    store.set(length, Datum::Int(9)).unwrap();
    assert_eq!(pack(&m, cmd, &store).unwrap(), bytes("112cc00500090102"));
    store.clear(length);
    let e = pack(&m, cmd, &store).unwrap_err().to_string();
    assert!(e.contains("has no value"), "{e}");
}

#[test]
fn a_checksum_set_must_agree_with_the_packet() {
    let m = demo();
    let checked = "0990c02a000a071234f180be971b9c9edb";
    let root = m.container(m.top(), "/Demo/CCSDSPacket").unwrap();
    let mut scratch = m.scratch();
    let node = m.unpack(root, &bytes(checked), &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let check = m.entry(node, "BlockCheck").unwrap();
    store.set(check, Datum::Int(0xf1)).unwrap();
    assert_eq!(pack(&m, node, &store).unwrap(), bytes(checked));
    store.set(check, Datum::Int(0xf0)).unwrap();
    let e = pack(&m, node, &store).unwrap_err();
    assert!(
        matches!(e, RunError::Computed { slot } if slot == check),
        "{e:?}"
    );
}

/// Reads the demo mission with its readings, but `--resolve-open
/// included-assignment:fixed`.
///
/// # Returns
///
/// The mission.
fn demo_fixed() -> Mission {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/mission/demo.xtce");
    let r = tcsxtce_parse::dynxtce::Resolutions::parse([
        demo::readings().as_str(),
        "included-assignment:fixed",
    ])
    .unwrap();
    Mission::read_from_with(numbered([File::open(path).unwrap()]), &r).unwrap()
}

#[test]
fn with_fixed_a_fixed_member_has_no_alarm() {
    // Only an ArgumentAssignment fixes a copy's member, and no XTCE
    // argument type has an alarm, so a fixed member never has a site.
    let m = demo_fixed();
    let model = m.model();
    let many = model
        .nodes
        .iter()
        .map(|n| n.get(&model.recs))
        .find(|n| n.key == "/Demo/SetManyLimits")
        .expect("SetManyLimits");
    let fixed = many.fields.iter().any(|f| {
        let vt = f.1.get(&model.recs).vt();
        let tcsxtce_parse::model::Encoding::Array(a) = &vt.enc else {
            return false;
        };
        let tcsxtce_parse::model::Encoding::Aggregate(g) = &a.elem.enc else {
            return false;
        };
        g.members.iter().any(|x| x.fixed.is_some())
    });
    assert!(fixed, "LimitKind is fixed in each copy");
    assert!(many.alarms.is_empty(), "{:?}", many.alarms.len());
}

/// A document whose command X holds two copies of C's container, C
/// assigning the one argument, a, its container holds, then X's own d.
const ONLY_FIXED: &str = r#"<SpaceSystem name="Demo"
    xmlns="http://www.omg.org/spec/XTCE/20250214"><CommandMetaData>
  <ArgumentTypeSet><IntegerArgumentType name="U8" signed="false">
    <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
  </ArgumentTypeSet>
  <MetaCommandSet>
    <MetaCommand name="B" abstract="true">
      <ArgumentList><Argument name="a" argumentTypeRef="U8"/></ArgumentList>
      <CommandContainer name="BPacket"><EntryList>
        <ArgumentRefEntry argumentRef="a"/></EntryList></CommandContainer>
    </MetaCommand>
    <MetaCommand name="C">
      <BaseMetaCommand metaCommandRef="B"><ArgumentAssignmentList>
        <ArgumentAssignment argumentName="a" argumentValue="7"/>
      </ArgumentAssignmentList></BaseMetaCommand>
      <CommandContainer name="CPacket"><EntryList/>
        <BaseContainer containerRef="BPacket"/></CommandContainer>
    </MetaCommand>
    <MetaCommand name="X">
      <ArgumentList><Argument name="d" argumentTypeRef="U8"/></ArgumentList>
      <CommandContainer name="XPacket"><EntryList>
        <ContainerRefEntry containerRef="CPacket"><RepeatEntry>
          <Count><FixedValue>COUNT</FixedValue></Count></RepeatEntry>
        </ContainerRefEntry>
        <ArgumentRefEntry argumentRef="d"/></EntryList></CommandContainer>
    </MetaCommand>
  </MetaCommandSet></CommandMetaData></SpaceSystem>"#;

#[test]
fn with_fixed_a_copy_of_fixed_values_alone_is_written() {
    // Each copy holds only what C fixes, so the copies have no fields.
    for (count, reading, packed) in [
        (2, "repeat-count:count-all", "070705"),
        (2, "repeat-count:count-extra", "07070705"),
    ] {
        let text = ONLY_FIXED.replace("COUNT", &count.to_string());
        let r = tcsxtce_parse::dynxtce::Resolutions::parse([
            "all:tcsxtce-0",
            "included-assignment:fixed",
            reading,
        ])
        .unwrap();
        let m =
            Mission::read_from_with(numbered([text.as_bytes()]), &r).unwrap();
        let x = m.meta_command(m.top(), "/Demo/X").unwrap();
        let mut store = m.store();
        store.set(m.entry(x, "d").unwrap(), Datum::Int(5)).unwrap();
        let got = pack(&m, x, &store).map_err(|e| m.describe(&e));
        assert_eq!(got, Ok(bytes(packed)), "{reading}");
        let mut scratch = m.scratch();
        assert_eq!(m.unpack(x, &bytes(packed), &mut scratch).unwrap(), x);
    }
}

#[test]
fn with_fixed_every_copy_is_written_and_has_no_slot() {
    let m = demo_fixed();
    let many = m.meta_command(m.top(), "/Demo/SetManyLimits").unwrap();
    let e = m.entry(many, "LimitsContainer[0].LimitKind").unwrap_err();
    assert_eq!(
        e.render(Spelling::CommandLine),
        "entry LimitsContainer[0].LimitKind: \
         /Demo/SetManyLimits#LimitsContainer[0].LimitKind is fixed at 7 by \
         /Demo/Limits (LimitKind = 7), so it has no slot"
    );
    // Packed with no LimitKind set, each copy's is written.
    let mut store = m.store();
    for (n, v) in [
        ("SeqCount", 3),
        ("PacketLength", 11),
        ("LimitsContainer[0].Lo", 1),
        ("LimitsContainer[0].Hi", 2),
        ("LimitsContainer[1].Lo", 3),
        ("LimitsContainer[1].Hi", 4),
    ] {
        store.set(m.entry(many, n).unwrap(), Datum::Int(v)).unwrap();
    }
    let packed = "112ec003000b130207000100020700030004";
    assert_eq!(pack(&m, many, &store).unwrap(), bytes(packed));
    // Unpacking checks each.
    let root = m.meta_command(m.top(), "/Demo/CCSDSCommand").unwrap();
    let mut scratch = m.scratch();
    assert_eq!(m.unpack(root, &bytes(packed), &mut scratch).unwrap(), many);
    let bad = "112ec003000b130207000100020800030004";
    let e = m.unpack(root, &bytes(bad), &mut scratch).unwrap_err();
    assert!(
        matches!(
            e,
            RunError::Requires {
                place: Place::Whole { .. },
                ..
            }
        ),
        "{e:?}"
    );
    assert_eq!(
        m.describe(&e),
        "/Demo/SetManyLimits#LimitsContainer[1].LimitKind is 8, but \
         /Demo/Limits requires LimitKind = 7"
    );
    // A conditional copy's too, when its condition holds.
    let sl = m.meta_command(m.top(), "/Demo/SetLimits").unwrap();
    let e = m.entry(sl, "LimitsContainer[1].LimitKind").unwrap_err();
    assert!(e.render(Spelling::CommandLine).ends_with(
        "is fixed at 7 by /Demo/Limits \
                                     (LimitKind = 7), so it has no slot"
    ));
    let mut store = m.store();
    for (n, v) in [
        ("SeqCount", 3),
        ("PacketLength", 11),
        ("Lo", 1),
        ("Hi", 2),
        ("LimitsContainer[1].Lo", 3),
        ("LimitsContainer[1].Hi", 4),
    ] {
        store.set(m.entry(sl, n).unwrap(), Datum::Int(v)).unwrap();
    }
    let both = m.entry(sl, "Both").unwrap();
    store.set(both, Datum::Bool(true)).unwrap();
    assert_eq!(
        pack(&m, sl, &store).unwrap(),
        bytes("112ec003000b120107000100020700030004")
    );
    store.set(both, Datum::Bool(false)).unwrap();
    store
        .set(m.entry(sl, "PacketLength").unwrap(), Datum::Int(6))
        .unwrap();
    // The copy's values, set, would be lost: refused, as --resolve-open
    // excluded-value:runtime-error, the default, asks (undefined 97).
    let e = pack(&m, sl, &store).unwrap_err();
    assert!(m.describe(&e).contains("excluded-value:ignore"), "{e:?}");
    for n in ["LimitsContainer[1].Lo", "LimitsContainer[1].Hi"] {
        store.clear(m.entry(sl, n).unwrap());
    }
    assert_eq!(
        pack(&m, sl, &store).unwrap(),
        bytes("112ec003000612000700010002")
    );
}

/// Reads the assigned demo mission, with the options that
/// tests/mission/demo-assigned.options gives, as the Makefile does.
///
/// # Arguments
///
/// * `path` - The mission's document.
///
/// # Returns
///
/// The mission.
fn assigned(path: PathBuf) -> Mission {
    let r = xtce::Options::demo_assigned().resolutions();
    Mission::read_from_with(numbered([File::open(path).unwrap()]), &r).unwrap()
}

#[test]
fn a_string_has_the_characters_its_size_range_allows() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/mission/demo-assigned.xtce");
    let m = assigned(path);
    let cmd = m.meta_command(m.top(), "/Asg/SetCallSign").unwrap();
    let slot = m.entry(cmd, "CallSign").unwrap();
    let packet = |s: &str| {
        let mut b = (s.len() as u32).to_be_bytes().to_vec();
        b.extend_from_slice(s.as_bytes());
        b
    };
    let mut scratch = m.scratch();
    // Its SizeRangeInCharacters restricts the character set
    // (contradictory 8): code points 33 to 126, whatever the length.
    for s in ["a", "W1AW", "K9~X-ABCDEFGHIJ"] {
        let mut store = m.store();
        store.set(slot, Datum::Str(s)).unwrap();
        assert_eq!(pack(&m, cmd, &store).unwrap(), packet(s), "{s}");
        m.unpack(cmd, &packet(s), &mut scratch).unwrap();
    }
    // A space, code point 32, and an e with an acute accent, 233: refused
    // as soon as they are set, as a number outside its valid range is,
    // not only when packed.
    for s in ["W1 AW", "é"] {
        let mut store = m.store();
        let e = store.set(slot, Datum::Str(s)).unwrap_err();
        assert_eq!(e, SetError::OutOfRange, "{s}");
        assert!(e.to_string().contains("SizeRangeInCharacters"), "{e}");
        let e = m.unpack(cmd, &packet(s), &mut scratch).unwrap_err();
        assert!(format!("{e:?}").contains("OutOfRange"), "{s}: {e:?}");
    }
}

#[test]
fn yamcs_member_counts_in_the_run_time_codec() {
    // member-reference:yamcs: Yamcs's ArrayInArrayArgTest, a count left
    // out filled in from its array's length, and a count from a member of
    // an enclosing aggregate.
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/mission/demo-assigned.xtce");
    let m = assigned(path);
    let cmd = m.meta_command(m.top(), "/Asg/SetBatches").unwrap();
    let mut store = m.store();
    let mut set = |name: &str, v: i128| {
        let slot = m.entry(cmd, name).unwrap();
        store.set(slot, Datum::Int(v)).unwrap();
    };
    set("Batch[0].Used", 2);
    set("Batch[0].Words[0]", 0xab);
    set("Batch[0].Words[1]", 0xcd);
    set("Batch[1].Words[0]", 0x88);
    let want = bytes("00020200ab00cd010088");
    let packed = pack(&m, cmd, &store).unwrap();
    assert_eq!(packed, want);
    let mut scratch = m.scratch();
    assert_eq!(m.unpack(cmd, &packed, &mut scratch).unwrap(), cmd);
    // A count given that doesn't match its array.
    let slot = m.entry(cmd, "Batch[0].Used").unwrap();
    store.set(slot, Datum::Int(3)).unwrap();
    let e = pack(&m, cmd, &store).unwrap_err();
    assert!(format!("{e:?}").contains("BadSize"), "{e:?}");

    let cmd = m.meta_command(m.top(), "/Asg/SetGroup").unwrap();
    let mut store = m.store();
    for (name, v) in [
        ("Group.Width", 2),
        ("Group.Row.Tag", 1),
        ("Group.Row.Cells[0]", 0xab),
        ("Group.Row.Cells[1]", 0xcd),
    ] {
        store
            .set(m.entry(cmd, name).unwrap(), Datum::Int(v))
            .unwrap();
    }
    let packed = pack(&m, cmd, &store).unwrap();
    assert_eq!(packed, [2, 1, 0, 0xab, 0, 0xcd]);
    assert_eq!(m.unpack(cmd, &packed, &mut scratch).unwrap(), cmd);
    let slot = m.entry(cmd, "Group.Width").unwrap();
    store.set(slot, Datum::Int(3)).unwrap();
    let e = pack(&m, cmd, &store).unwrap_err();
    assert!(format!("{e:?}").contains("BadSize"), "{e:?}");
}

/// Gives a byte input, the key its transforms and checksum are given.
///
/// # Arguments
///
/// * `i`    - The inputs.
/// * `name` - The input's name.
///
/// # Returns
///
/// The key.
///
/// # Panics
///
/// If the input isn't a whole number that fits a byte.
fn key_of(i: &Inputs<'_>, name: &str) -> u8 {
    match i.named(name) {
        Some(Datum::Int(k)) => u8::try_from(k).unwrap(),
        other => panic!("{name} is {other:?}"),
    }
}

/// Gives a whole-number Constant input.
///
/// # Arguments
///
/// * `i`    - The inputs.
/// * `name` - The Constant's name.
///
/// # Returns
///
/// Its value.
///
/// # Panics
///
/// If it isn't a Constant holding a whole number.
fn constant_of(i: &Inputs<'_>, name: &str) -> u64 {
    match i.named(name) {
        Some(Datum::Str(t)) => t.parse().unwrap(),
        other => panic!("{name} is {other:?}"),
    }
}

/// Sets the assigned demo's algorithms that are given inputs: Unkey and
/// Key XOR with the key, Unclock and Clock hold the key plus the seconds
/// over the step, KeySum adds the key and the bias to the bytes' sum, and
/// Unseal and Seal XOR with SealKey.
///
/// # Arguments
///
/// * `m` - The assigned demo mission.
fn set_keyed(m: &mut Mission) {
    let all = [
        (
            "Unkey",
            Algorithm::binary_from_in(move |i, b, out| {
                let n = common::xor(key_of(i, "key"), b, out);
                Some((n, n))
            }),
        ),
        (
            "Key",
            Algorithm::binary_to_in(move |i, b, out| {
                Some(common::xor(key_of(i, "key"), b, out))
            }),
        ),
        (
            "Unseal",
            Algorithm::binary_from_in(move |i, b, out| {
                let n = common::xor(key_of(i, "SealKey"), b, out);
                Some((n, n))
            }),
        ),
        (
            "Seal",
            Algorithm::binary_to_in(move |i, b, out| {
                Some(common::xor(key_of(i, "SealKey"), b, out))
            }),
        ),
        (
            "Unclock",
            Algorithm::time_from_in(|i, b| {
                let k = b.first()?.wrapping_sub(key_of(i, "key"));
                Some((1, f64::from(k) * constant_of(i, "step") as f64))
            }),
        ),
        (
            "Clock",
            Algorithm::time_to_in(|i, s, out| {
                let k = (s / constant_of(i, "step") as f64) as u8;
                *out.first_mut()? = k.wrapping_add(key_of(i, "key"));
                Some(1)
            }),
        ),
        (
            "KeySum",
            Algorithm::checksum_in(|i, d, start, end| {
                let sum: u64 =
                    d[start / 8..end / 8].iter().map(|&b| u64::from(b)).sum();
                Some(sum + u64::from(key_of(i, "key")) + constant_of(i, "bias"))
            }),
        ),
    ];
    for (name, f) in all {
        m.set_algorithm(name, f).unwrap();
    }
}

#[test]
fn transforms_and_a_checksum_are_given_their_inputs() {
    // KeyK 0x10 is the key: KeyB 01 02 is 11 12 on the wire, KeyT 6 s is
    // 6 / 2 + 0x10, 13, KeyC 05 in KeyBox is 15, and KeyS is the sum of
    // 10 11 12 13 15, 5B, plus the key and the bias 3: 6E.
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/mission/demo-assigned.xtce");
    let mut m = assigned(path);
    // A function not given inputs is refused for an algorithm that has
    // them.
    let e = m
        .set_algorithm("KeySum", Algorithm::checksum(|_, _, _| Some(0)))
        .unwrap_err();
    assert!(
        e.render(Spelling::CommandLine)
            .contains("Algorithm::checksum_in"),
        "{e}"
    );
    set_keyed(&mut m);
    let top = m.top();
    let keyed = m.container(top, "/Asg/Keyed").unwrap();
    let mut store = m.store();
    let mut set = |name: &str, d: Datum<'_>| {
        let slot = m.parameter(top, name).unwrap();
        store.set(slot, d).unwrap();
    };
    set("/Asg/KeyK", Datum::Int(0x10));
    set("/Asg/KeyB", Datum::Binary(&[1, 2]));
    set("/Asg/KeyT", Datum::Time(6.0));
    set("/Asg/KeyC", Datum::Int(5));
    let want = [0x10, 0x11, 0x12, 0x13, 0x15, 0x6E];
    assert_eq!(pack(&m, keyed, &store).unwrap(), want);
    let mut scratch = m.scratch();
    assert_eq!(m.unpack(keyed, &want, &mut scratch).unwrap(), keyed);
    let mut back = m.store();
    back.commit(&scratch).unwrap();
    for (name, d) in [
        ("/Asg/KeyK", Datum::Int(0x10)),
        ("/Asg/KeyB", Datum::Binary(&[1, 2])),
        ("/Asg/KeyT", Datum::Time(6.0)),
        ("/Asg/KeyC", Datum::Int(5)),
    ] {
        assert_eq!(back.get(m.parameter(top, name).unwrap()), Some(d));
    }
    let e = m
        .unpack(keyed, &[0x10, 0x11, 0x12, 0x13, 0x15, 0x6F], &mut scratch)
        .unwrap_err();
    assert!(format!("{e:?}").contains("BadChecksum"), "{e:?}");
    // Key 0x20: 21 22, 23, 25, and 20 + 21 + 22 + 23 + 25 + 20 + 3, CE.
    let slot = m.parameter(top, "/Asg/KeyK").unwrap();
    store.set(slot, Datum::Int(0x20)).unwrap();
    let want = [0x20, 0x21, 0x22, 0x23, 0x25, 0xCE];
    assert_eq!(pack(&m, keyed, &store).unwrap(), want);
    assert_eq!(m.unpack(keyed, &want, &mut scratch).unwrap(), keyed);

    // SealData A0 0B is XORed with SealKey 0F on the wire: AF 04.
    let cmd = m.meta_command(top, "/Asg/SetSealed").unwrap();
    let mut store = m.store();
    store
        .set(m.entry(cmd, "SealKey").unwrap(), Datum::Int(0x0F))
        .unwrap();
    store
        .set(
            m.entry(cmd, "SealData").unwrap(),
            Datum::Binary(&[0xA0, 0x0B]),
        )
        .unwrap();
    let packed = pack(&m, cmd, &store).unwrap();
    assert_eq!(packed, [0x0F, 0xAF, 0x04]);
    assert_eq!(m.unpack(cmd, &packed, &mut scratch).unwrap(), cmd);
}

#[test]
fn each_sized_transformed_copy_is_checked_on_its_own() {
    // Each copy checked (undefined 31), its size from FlLen, read before the
    // copies: each copy's sum8 covers its FlA before Flip XORs its two
    // bytes with 0x5A, so 01 01 is 5B 5B on the wire and 12 12 is 48 48.
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/mission/demo-assigned.xtce");
    let mut m = assigned(path);
    let xor = |b: &[u8], out: &mut [u8]| {
        for (o, &x) in out.iter_mut().zip(b) {
            *o = x ^ 0x5A;
        }
        b.len()
    };
    let unflip = Algorithm::binary_from(move |b, out| {
        let n = xor(b, out);
        Some((n, n))
    });
    m.set_algorithm("Unflip", unflip).unwrap();
    m.set_algorithm(
        "Flip",
        Algorithm::binary_to(move |b, out| Some(xor(b, out))),
    )
    .unwrap();
    let top = m.top();
    let node = m.container(top, "/Asg/FlipSummed").unwrap();
    let want = [2, 2, 0x5B, 0x5B, 0x48, 0x48];
    let mut scratch = m.scratch();
    assert_eq!(m.unpack(node, &want, &mut scratch).unwrap(), node);
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    assert_eq!(pack(&m, node, &store).unwrap(), want);
    let e = m
        .unpack(node, &[2, 2, 0x5B, 0x5B, 0x48, 0x49], &mut scratch)
        .unwrap_err();
    assert!(format!("{e:?}").contains("BadChecksum"), "{e:?}");
    // FlLen is a value the application sets: 3 bytes on the wire, where
    // Flip makes 2, fails.
    let slot = m.parameter(top, "/Asg/FlLen").unwrap();
    store.set(slot, Datum::Int(3)).unwrap();
    let e = pack(&m, node, &store).unwrap_err();
    assert!(format!("{e:?}").contains("BadSize"), "{e:?}");
}

#[test]
fn with_fixed_a_fixed_count_gives_a_fixed_size() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/mission/demo-assigned.xtce");
    let m = assigned(path);
    let cmd = m.meta_command(m.top(), "/Asg/SetSamples").unwrap();
    let e = m.entry(cmd, "SamplesContainer[0].Len").unwrap_err();
    assert!(
        e.render(Spelling::CommandLine).contains("is fixed at 3"),
        "{e}"
    );
    // Values has a slot for each of its 3 elements, Blob one of 3 bytes.
    let mut store = m.store();
    store
        .set(m.entry(cmd, "N").unwrap(), Datum::Int(1))
        .unwrap();
    for i in 0..3 {
        let name = format!("SamplesContainer[0].Values[{i}]");
        let slot = m.entry(cmd, &name).unwrap();
        store.set(slot, Datum::Int(i as i128 + 1)).unwrap();
    }
    assert!(m.entry(cmd, "SamplesContainer[0].Values[3]").is_err());
    let blob = m.entry(cmd, "SamplesContainer[0].Blob").unwrap();
    store.set(blob, Datum::Binary(b"abc")).unwrap();
    let packed = pack(&m, cmd, &store).unwrap();
    assert_eq!(packed, [1, 3, 1, 2, 3, b'a', b'b', b'c']);
    let mut scratch = m.scratch();
    assert_eq!(m.unpack(cmd, &packed, &mut scratch).unwrap(), cmd);
    let mut bad = packed.clone();
    bad[1] = 2;
    let e = m.unpack(cmd, &bad, &mut scratch).unwrap_err();
    assert!(m.describe(&e).contains("Len = 3"), "{}", m.describe(&e));
}

#[test]
fn an_aggregate_and_an_array_start_with_their_json() {
    // XTCE 1.3 gives an aggregate's and an array's initialValue in JSON:
    // a Member's own takes precedence over its type's JSON, and an
    // argument's own over both, for the members it gives.
    let m = demo();
    let cmd = m.meta_command(m.top(), "/Demo/Preset").unwrap();
    let store = m.store();
    let get = |name: &str| store.get(m.entry(cmd, name).unwrap());
    for (name, want) in [
        ("PresetPair.First", 9),
        ("PresetPair.Second", 7),
        ("PresetPairOwn.First", 9),
        ("PresetPairOwn.Second", 4),
        ("PresetList[0]", 1),
        ("PresetList[1]", 2),
        ("PresetList[2]", 3),
    ] {
        assert_eq!(get(name), Some(Datum::Int(want)), "{name}");
    }
}

#[test]
fn an_array_without_json_starts_with_its_element_types_values() {
    // Each element of an array starts with its element type's
    // initialValue, which only an array's own JSON overrides; an element
    // that is a number did not before, though one that is an aggregate
    // started with its members'.
    let doc = r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
        name="Sat"><CommandMetaData>
      <ArgumentTypeSet>
        <IntegerArgumentType name="N" signed="false" initialValue="5">
          <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
        <ArrayArgumentType name="Two" arrayTypeRef="N"><DimensionList>
          <Dimension><StartingIndex><FixedValue>0</FixedValue>
          </StartingIndex><EndingIndex><FixedValue>1</FixedValue>
          </EndingIndex></Dimension></DimensionList></ArrayArgumentType>
        <ArrayArgumentType name="Own" arrayTypeRef="N" initialValue="[1, 2]">
          <DimensionList><Dimension><StartingIndex><FixedValue>0
          </FixedValue></StartingIndex><EndingIndex><FixedValue>1
          </FixedValue></EndingIndex></Dimension></DimensionList>
        </ArrayArgumentType>
      </ArgumentTypeSet>
      <MetaCommandSet><MetaCommand name="Go">
        <ArgumentList><Argument name="A" argumentTypeRef="Two"/>
          <Argument name="B" argumentTypeRef="Own"/></ArgumentList>
        <CommandContainer name="GoContainer"><EntryList>
          <ArgumentRefEntry argumentRef="A"/>
          <ArgumentRefEntry argumentRef="B"/>
        </EntryList></CommandContainer></MetaCommand></MetaCommandSet>
    </CommandMetaData></SpaceSystem>"#;
    let m = Mission::read_from(numbered([doc.as_bytes()])).unwrap();
    let cmd = m.meta_command(m.top(), "/Sat/Go").unwrap();
    let store = m.store();
    assert_eq!(pack(&m, cmd, &store).unwrap(), [5, 5, 1, 2]);
}

/// A mission whose CommandContainerSet holds Header, of the command
/// parameters code and seq; Body, which includes Header; Long, which
/// extends the abstract Prefix; and Framed, which extends the abstract
/// telemetry container Tm, from which no telemetry container derives.
const COMMAND_CONTAINERS: &str = r#"<SpaceSystem
    xmlns="http://www.omg.org/spec/XTCE/20250214" name="Demo">
  <TelemetryMetaData>
    <ParameterTypeSet><IntegerParameterType name="T8" signed="false">
      <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet><Parameter name="t" parameterTypeRef="T8"/></ParameterSet>
    <ContainerSet><SequenceContainer name="Tm" abstract="true"><EntryList>
      <ParameterRefEntry parameterRef="t"/></EntryList></SequenceContainer>
    </ContainerSet>
  </TelemetryMetaData>
  <CommandMetaData>
    <ParameterTypeSet><IntegerParameterType name="P8" signed="false">
      <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet><Parameter name="code" parameterTypeRef="P8"/>
      <Parameter name="seq" parameterTypeRef="P8"/>
      <Parameter name="more" parameterTypeRef="P8"/></ParameterSet>
    <CommandContainerSet>
      <CommandContainer name="Header"><EntryList>
        <ParameterRefEntry parameterRef="code"/>
        <ParameterRefEntry parameterRef="seq"/></EntryList>
      </CommandContainer>
      <CommandContainer name="Body"><EntryList>
        <ContainerRefEntry containerRef="Header"/>
        <ParameterRefEntry parameterRef="more"/></EntryList>
      </CommandContainer>
      <CommandContainer name="Prefix" abstract="true"><EntryList>
        <ParameterRefEntry parameterRef="code"/></EntryList>
      </CommandContainer>
      <CommandContainer name="Long"><EntryList>
        <ParameterRefEntry parameterRef="more"/></EntryList>
        <BaseContainer containerRef="Prefix"><RestrictionCriteria>
          <Comparison parameterRef="code" value="7"/></RestrictionCriteria>
        </BaseContainer>
      </CommandContainer>
      <CommandContainer name="Framed"><EntryList>
        <ParameterRefEntry parameterRef="more"/></EntryList>
        <BaseContainer containerRef="Tm"/>
      </CommandContainer>
    </CommandContainerSet>
  </CommandMetaData>
</SpaceSystem>"#;

/// Unpacks bytes as a container and commits them.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `path` - The container's path.
/// * `data` - The bytes.
///
/// # Returns
///
/// The path of the container the bytes decoded as, and the store.
fn unpack_as(m: &Mission, path: &str, data: &[u8]) -> (String, Store) {
    let c = m.container(m.top(), path).unwrap();
    let mut scratch = m.scratch();
    let got = m.unpack(c, data, &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    (m.path_of_node(got).to_string(), store)
}

#[test]
fn command_containers_decode_as_containers_do() {
    let m = read_with(COMMAND_CONTAINERS, "");
    let int = |store: &Store, name: &str, v| {
        store.get(m.parameter(m.top(), name).unwrap()) == Some(Datum::Int(v))
    };
    // On its own.
    let (got, store) = unpack_as(&m, "/Demo/Header", &[0x1a, 0x05]);
    assert_eq!(got, "/Demo/Header");
    assert!(int(&store, "/Demo/code", 26));
    assert!(int(&store, "/Demo/seq", 5));
    // Included in another container of a CommandContainerSet.
    let (got, store) = unpack_as(&m, "/Demo/Body", &[1, 2, 3]);
    assert_eq!(got, "/Demo/Body");
    assert!(int(&store, "/Demo/more", 3));
    // As an abstract base, decoding picking the container derived from it.
    let (got, store) = unpack_as(&m, "/Demo/Prefix", &[7, 9]);
    assert_eq!(got, "/Demo/Long");
    assert!(int(&store, "/Demo/more", 9));
    // A telemetry base never decodes as a command container.
    let tm = m.container(m.top(), "/Demo/Tm").unwrap();
    let e = m.unpack(tm, &[4, 5], &mut m.scratch()).unwrap_err();
    assert!(e.to_string().contains("match"), "{e}");
    let (got, store) = unpack_as(&m, "/Demo/Framed", &[4, 5]);
    assert_eq!(got, "/Demo/Framed");
    assert!(int(&store, "/Demo/t", 4));
    assert!(int(&store, "/Demo/more", 5));
    // And it packs again.
    let framed = m.container(m.top(), "/Demo/Framed").unwrap();
    assert_eq!(pack(&m, framed, &store).unwrap(), [4, 5]);
}

#[test]
fn an_abstract_command_container_follows_abstract_packet() {
    // Prefix, an abstract container of a CommandContainerSet, is no packet
    // by default, as an abstract telemetry container isn't
    // (contradictory 61).
    let m = read_with(COMMAND_CONTAINERS, "");
    let prefix = m.container(m.top(), "/Demo/Prefix").unwrap();
    let code = m.parameter(m.top(), "/Demo/code").unwrap();
    let mut store = m.store();
    store.set(code, Datum::Int(5)).unwrap();
    let e = pack(&m, prefix, &store).unwrap_err();
    let s = m.describe(&e);
    assert!(s.contains("/Demo/Prefix is abstract"), "{s}");
    assert!(
        s.contains(r#"Resolutions::parse(["abstract-packet:pack"])"#),
        "{s}"
    );
    let e = m.unpack(prefix, &[5], &mut m.scratch()).unwrap_err();
    assert!(e.to_string().contains("match"), "{e}");
    // Under abstract-packet:pack it is a packet of its own entries, and
    // still classifies a packet among those derived from it.
    let m = read_with(COMMAND_CONTAINERS, "abstract-packet:pack");
    let prefix = m.container(m.top(), "/Demo/Prefix").unwrap();
    let code = m.parameter(m.top(), "/Demo/code").unwrap();
    let mut store = m.store();
    store.set(code, Datum::Int(5)).unwrap();
    assert_eq!(pack(&m, prefix, &store).unwrap(), [5]);
    let (got, _) = unpack_as(&m, "/Demo/Prefix", &[5]);
    assert_eq!(got, "/Demo/Prefix");
    let (got, _) = unpack_as(&m, "/Demo/Prefix", &[7, 9]);
    assert_eq!(got, "/Demo/Long");
}
