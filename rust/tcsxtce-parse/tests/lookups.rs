//! Reads the demo mission with the run-time codec and looks its names
//! up, by the rules XTCE documents use for their own references.

use std::fs::File;
use std::path::PathBuf;
use tcsxtce_parse::dynxtce::numbered;

use tcsxtce_parse::dynxtce::{Datum, Error, Mission, Resolutions};
use tcsxtce_parse::setting::Spelling;

mod demo;

/// Reads the demo mission.
///
/// # Returns
///
/// The mission.
fn demo() -> Mission {
    read_demo(demo::resolutions())
}

/// Reads the demo mission with its readings and
/// `--resolve-open name-scope:upward`, so that a name looked up at run
/// time is looked for in each SpaceSystem enclosing the base too
/// (contradictory 29).
///
/// # Returns
///
/// The mission.
fn demo_upward() -> Mission {
    let r = format!("{},name-scope:upward", demo::readings());
    read_demo(Resolutions::parse([r.as_str()]).unwrap())
}

/// Reads the demo mission.
///
/// # Arguments
///
/// * `r` - The readings to read it with.
///
/// # Returns
///
/// The mission.
fn read_demo(r: Resolutions) -> Mission {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/mission/demo.xtce");
    Mission::read_from_with(numbered([File::open(path).unwrap()]), &r).unwrap()
}

#[test]
fn space_systems_are_found_from_any_base() {
    let m = demo();
    let top = m.top();
    assert_eq!(m.path_of_space_system(top), "/");
    let demo = m.space_system(top, "/Demo").unwrap();
    assert_eq!(m.path_of_space_system(demo), "/Demo");
    // From the top, a relative path means what it means as an absolute
    // one.
    assert_eq!(m.space_system(top, "Demo").unwrap(), demo);
    let power = m.space_system(demo, "Power").unwrap();
    assert_eq!(m.path_of_space_system(power), "/Demo/Power");
    assert_eq!(m.space_system(power, "..").unwrap(), demo);
    assert_eq!(m.space_system(top, "/").unwrap(), top);
}

#[test]
fn containers_and_meta_commands_are_found() {
    // SetMode is in /Demo, looked up from /Demo/Power.
    let m = demo_upward();
    let demo = m.space_system(m.top(), "Demo").unwrap();
    let power = m.space_system(demo, "Power").unwrap();
    let block = m.container(power, "PowerBlock").unwrap();
    assert_eq!(m.path_of_node(block), "/Demo/Power/PowerBlock");
    assert!(!m.is_abstract(block));
    assert!(m.max_bytes(block).unwrap() > 0);
    let set = m.meta_command(power, "SetMode").unwrap();
    assert_eq!(m.path_of_node(set), "/Demo/SetMode");
    let base = m.meta_command(demo, "CCSDSCommand").unwrap();
    assert!(m.is_abstract(base));
    assert_eq!(m.max_bytes(base), None);
    // A meta-command isn't a container.
    let e = m.container(demo, "SetMode").unwrap_err();
    assert_eq!(e.tried, ["/Demo/SetMode"]);
}

#[test]
fn parameters_members_and_elements_are_slots() {
    let m = demo_upward();
    let demo = m.space_system(m.top(), "Demo").unwrap();
    let power = m.space_system(demo, "Power").unwrap();
    let v = m.parameter(power, "BatteryVoltage").unwrap();
    assert_eq!(m.path_of_slot(v), "/Demo/Power/BatteryVoltage");
    // An unqualified name is looked for in the base, then, under
    // name-scope:upward, in each SpaceSystem that encloses it.
    let g = m.parameter(power, "Probes[1].Gain0").unwrap();
    assert_eq!(m.path_of_slot(g), "/Demo/Probes[1].Gain0");
    assert_eq!(m.slot_type(g).kind(), "int");
    let e = m.parameter(demo, "Probes[1]").unwrap_err();
    assert!(
        e.render(Spelling::CommandLine)
            .contains("aggregate or array"),
        "{e}"
    );
    let e = m.parameter(demo, "Probes[2].Id").unwrap_err();
    assert!(
        e.render(Spelling::CommandLine)
            .contains("no member or element"),
        "{e}"
    );
}

#[test]
fn arguments_and_entries_are_slots() {
    let m = demo();
    let demo = m.space_system(m.top(), "Demo").unwrap();
    let set = m.meta_command(demo, "SetMode").unwrap();
    let mode = m.argument(set, "Mode").unwrap();
    assert_eq!(m.path_of_slot(mode), "/Demo/SetMode#Mode");
    // Its base's arguments are its own too.
    let apid = m.argument(set, "APID").unwrap();
    assert_eq!(m.path_of_slot(apid), "/Demo/CCSDSCommand#APID");
    assert_eq!(m.entry(set, "Mode").unwrap(), mode);
    let power = m.space_system(demo, "Power").unwrap();
    let block = m.container(power, "PowerBlock").unwrap();
    let v = m.entry(block, "BatteryVoltage").unwrap();
    assert_eq!(v, m.parameter(power, "BatteryVoltage").unwrap());
    assert!(m.entry(block, "Mode").is_err());
    assert!(m.argument(block, "Mode").is_err());
}

#[test]
fn a_lookup_that_fails_says_where_it_looked() {
    let m = demo();
    let demo = m.space_system(m.top(), "Demo").unwrap();
    let power = m.space_system(demo, "Power").unwrap();
    let e = m.parameter(power, "Nothing").unwrap_err();
    assert_eq!(e.tried, ["/Demo/Power/Nothing", "/Demo/Nothing"]);
    assert_eq!(
        e.render(Spelling::CommandLine),
        "no parameter Nothing: looked for /Demo/Power/Nothing, /Demo/Nothing"
    );
    let e = m.container(power, "../Nothing").unwrap_err();
    assert_eq!(e.tried, ["/Demo/Nothing"]);
}

#[test]
fn handles_belong_to_their_mission() {
    let a = demo();
    let b = demo();
    let e = b.space_system(a.top(), "Demo").unwrap_err();
    assert!(
        e.render(Spelling::CommandLine).contains("another mission"),
        "{e}"
    );
}

#[test]
fn a_document_that_is_not_xtce_is_refused() {
    let e = Mission::read_from(numbered([&b"<NotXtce/>"[..]])).unwrap_err();
    assert!(matches!(e, Error::Read(_)), "{e:?}");
    let at = e.issues()[0].location.as_ref().expect("a document");
    assert_eq!(at.document, 0, "{e:?}");
}

#[test]
fn whole_values_are_runs_of_slots() {
    let m = demo();
    let demo = m.space_system(m.top(), "Demo").unwrap();
    let all = m.parameter_slots(demo, "Probes").unwrap();
    let paths: Vec<&str> = all.iter().map(|s| m.path_of_slot(s)).collect();
    assert_eq!(
        paths,
        [
            "/Demo/Probes[0].Id",
            "/Demo/Probes[0].Gain0",
            "/Demo/Probes[0].Gain1",
            "/Demo/Probes[1].Id",
            "/Demo/Probes[1].Gain0",
            "/Demo/Probes[1].Gain1",
        ]
    );
    let one = m.parameter_slots(demo, "Probes[1]").unwrap();
    assert_eq!(one.len(), 3);
    assert_eq!(one.get(0), Some(m.parameter(demo, "Probes[1].Id").unwrap()));
    // A scalar is a run of one.
    let id = m.parameter_slots(demo, "Probes[1].Id").unwrap();
    assert_eq!(id.len(), 1);
    let e = m.parameter_slots(demo, "Probes[2]").unwrap_err();
    assert!(
        e.render(Spelling::CommandLine)
            .contains("no member or element"),
        "{e}"
    );
    let probe = m.container(demo, "ProbeOne").unwrap();
    assert_eq!(m.entry_slots(probe, "Probes").unwrap(), all);
}

#[test]
fn slots_of_no_maximum_size_are_listed() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/mission/unbounded.xtce");
    let m = Mission::read_from(numbered([File::open(path).unwrap()])).unwrap();
    let left: Vec<&str> =
        m.unbounded().iter().map(|&s| m.path_of_slot(s)).collect();
    // Binary data sized by a value with no ValidRange.
    assert_eq!(left, ["/Unbounded/Blob"]);
    // A string or binary value, each with the room the maximum field
    // size gives.
    let d = demo();
    let left: Vec<&str> =
        d.unbounded().iter().map(|&s| d.path_of_slot(s)).collect();
    // A value sized by one with a ValidRange has the room that gives, as
    // do values in repeated containers' copies; members of an aggregate
    // sized by a lookup on values outside it have the maximum field size
    // in packets too.
    assert_eq!(left, ["/Demo/OuterSized.Body", "/Demo/OuterSized.Pick"]);
    for &s in d.unbounded() {
        let k = d.slot_type(s).kind().to_string();
        assert!(k == "string" || k == "binary", "{k}");
    }
}

#[test]
fn types_have_handles_that_slots_of_one_type_share() {
    let m = demo();
    let probes = m.parameter_slots(m.top(), "/Demo/Probes").unwrap();
    let a = m.slot_type(probes.get(4).unwrap());
    let b = m.slot_type(probes.get(5).unwrap());
    assert_eq!(
        m.path_of_slot(probes.get(5).unwrap()),
        "/Demo/Probes[1].Gain1"
    );
    // Members of one type have one handle.
    assert_eq!(a.id(), b.id());
    assert_eq!(m.type_of(a.id()).kind(), a.kind());
    let seq = m.slot_type(m.parameter(m.top(), "/Demo/SeqCount").unwrap());
    let mode = m.slot_type(m.parameter(m.top(), "/Demo/Mode").unwrap());
    assert_ne!(seq.id(), mode.id());
    assert_eq!(mode.kind(), "enum");
    assert_eq!(m.type_of(mode.id()).labels(), mode.labels());
    // A handle goes to numbers and back, for this mission only.
    let (mission, index) = Mission::type_raw(mode.id());
    assert_eq!(m.type_from_raw(mission, index), Some(mode.id()));
    assert_eq!(demo().type_from_raw(mission, index), None);
    assert_eq!(m.type_from_raw(mission, usize::MAX), None);
}

#[test]
fn a_slot_has_the_room_its_packets_give() {
    // WideBlob's size, WideLen's value, is at most 4096 bytes by WideLen's
    // ValidRange: its slot holds that much, not the maximum field size.
    let m = demo();
    let slot = m.parameter(m.top(), "/Demo/WideBlob").unwrap();
    let mut store = m.store();
    let fits = vec![0x5au8; 4096];
    store.set(slot, Datum::Binary(&fits)).unwrap();
    let more = vec![0x5au8; 4097];
    assert!(store.set(slot, Datum::Binary(&more)).is_err());
}
