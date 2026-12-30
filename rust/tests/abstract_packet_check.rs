//! Tests of `--resolve-open abstract-packet-check` (undefined 178), which
//! arises only under `--resolve-open abstract-packet:pack` (contradictory
//! 61): an abstract container made a packet of its own entries whose
//! check's field only the containers derived from it hold. `reject`, the
//! default, refuses the container, naming the check, its field and the
//! issue; `runtime-error` makes decoding or encoding a packet that is
//! the container alone fail with Mismatch, naming the check and its
//! field; `ignore` reads and writes such a packet without the check, with
//! a warning when the document is read. A packet of the container derived
//! from it is checked under every reading. Each reading is tried on
//! `tests/mission/abstract-packet-check.xtce` in the generated Rust, which
//! the Makefile generates, and in the generated C and Python and the
//! run-time codec, made here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with `abstract-packet-check:runtime-error`.
#[path = "mission/abstract_check_error.rs"]
mod error;

/// The mission's Rust, generated with `abstract-packet-check:ignore`.
#[path = "mission/abstract_check_ignore.rs"]
mod ignore;

use support::{run_c, run_python, top};
use tcs_xtce::emit::{c, python};
use tcsxtce::packet::{Packet, PacketError};
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{self, Datum, Resolutions};
use tcsxtce_parse::model::Error;
use tcsxtce_parse::setting::Spelling;
use xtce::{compile_with, mission, try_compile_with, Options};

/// The reading that makes an abstract container a packet of its own.
const PACK: &str = "abstract-packet:pack";

/// The reading under which a packet of the container alone fails.
const ERROR: &str = "abstract-packet-check:runtime-error";

/// The reading under which such a packet goes unchecked.
const IGNORE: &str = "abstract-packet-check:ignore";

/// A packet of Reading: Kind 1, Level 0x42, and Sum, the XOR of the two.
const READING: [u8; 3] = [1, 0x42, 0x43];

/// The same, its Sum wrong.
const BAD_SUM: [u8; 3] = [1, 0x42, 0x44];

/// A packet of Frame alone: Kind 2.
const FRAME: [u8; 1] = [2];

/// What a Mismatch of the check names as Frame's criterion.
const CRITERION: &str = "the field /Abs/Sum of its XOR, which only the \
                         containers derived from it hold, so that a \
                         packet that is it alone can't be checked";

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(
        top().join("tests/mission/abstract-packet-check.xtce"),
    )
    .unwrap()
}

/// Gives the options that read the mission with `abstract-packet:pack`
/// and one of the issue's readings, with this version's defaults for
/// every other issue.
///
/// # Arguments
///
/// * `reading` - The issue's reading, as `tag:reading`; empty for its
///               default.
///
/// # Returns
///
/// The options.
fn reading(reading: &'static str) -> Options {
    Options {
        resolve: vec![PACK, reading],
        current: true,
        ..Options::default()
    }
}

#[test]
fn reject_refuses_a_check_whose_field_only_derived_containers_hold() {
    let got = match try_compile_with(&[&doc()], &reading("")) {
        Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("read, but abstract-packet-check:reject refuses it"),
    };
    for part in [
        "container /Abs/Frame: its XOR has its value in parameter \
         /Abs/Sum, which only the containers derived from it may hold",
        "(undefined 178)",
        "abstract-packet-check:reject rejects it",
        "runtime-error, ignore",
    ] {
        assert!(got.contains(part), "{part}: {got}");
    }
    // tcs-xtce 0 refused it too, so its pin gives reject.
    let pinned = Options {
        resolve: vec![PACK, "abstract-packet-check:tcsxtce-0"],
        current: true,
        ..Options::default()
    };
    assert!(try_compile_with(&[&doc()], &pinned).is_err());
}

#[test]
fn reject_takes_a_check_whose_field_the_abstract_container_holds() {
    // Sum in Frame itself: its packet has the field.
    let text = doc()
        .replace(
            r#"<ParameterRefEntry parameterRef="Kind"/>"#,
            r#"<ParameterRefEntry parameterRef="Kind"/>
               <ParameterRefEntry parameterRef="Sum"/>"#,
        )
        .replace(
            r#"<ParameterRefEntry parameterRef="Sum"/>
        </EntryList>
        <BaseContainer"#,
            r#"</EntryList>
        <BaseContainer"#,
        );
    // Level now follows Sum in Reading: the check stops at its field.
    let o = Options {
        resolve: vec![PACK, "check-span:to-field"],
        current: true,
        ..Options::default()
    };
    compile_with(&[&text], &o);
}

#[test]
fn reject_takes_the_check_where_abstract_containers_are_no_packets() {
    // Under abstract-packet:reject Frame is never a packet alone.
    let o = Options {
        resolve: vec!["abstract-packet:reject"],
        current: true,
        ..Options::default()
    };
    compile_with(&[&doc()], &o);
}

#[test]
fn reject_refuses_a_check_of_an_abstract_meta_command() {
    let text = mission(
        "",
        &format!(
            r#"{}<MetaCommandSet>
                 <MetaCommand name="Base" abstract="true"><ArgumentList>
                   <Argument name="K" argumentTypeRef="U8"/>
                   <Argument name="S" argumentTypeRef="U8"/></ArgumentList>
                   <CommandContainer name="BaseC"><BinaryEncoding>
                     <ErrorDetectCorrect><XOR parameterRef="Sum"/>
                     </ErrorDetectCorrect></BinaryEncoding><EntryList>
                     <ArgumentRefEntry argumentRef="K"/></EntryList>
                   </CommandContainer></MetaCommand>
               </MetaCommandSet>"#,
            xtce::U8_ARG
        ),
    )
    .replace(
        "<CommandMetaData>",
        r#"<TelemetryMetaData><ParameterTypeSet>
             <IntegerParameterType name="P8" signed="false">
             <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
           </ParameterTypeSet><ParameterSet>
             <Parameter name="Sum" parameterTypeRef="P8"/></ParameterSet>
           </TelemetryMetaData><CommandMetaData>"#,
    );
    let got = match try_compile_with(&[&text], &reading("")) {
        Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("read, but abstract-packet-check:reject refuses it"),
    };
    assert!(got.contains("its XOR has its value in parameter"), "{got}");
    assert!(got.contains("(undefined 178)"), "{got}");
}

/// Says whether an error is the Mismatch of Frame alone.
///
/// # Arguments
///
/// * `e` - The error.
///
/// # Returns
///
/// Whether it is.
fn frame_mismatch(e: &PacketError) -> bool {
    matches!(e, PacketError::Mismatch { container, criterion }
        if *container == "/Abs/Frame" && criterion.starts_with(CRITERION))
}

#[test]
fn the_generated_rust_fails_a_packet_of_the_abstract_container_alone() {
    let got = error::FrameKind::decode(&READING).unwrap();
    let error::FrameKind::Reading(r) = &got else {
        panic!("{got:?}, not a Reading");
    };
    assert_eq!(r.level, 0x42);
    assert_eq!(got.to_bytes().unwrap(), READING);
    let e = error::FrameKind::decode(&BAD_SUM).unwrap_err();
    assert!(matches!(e, PacketError::BadChecksum { .. }), "{e:?}");
    let e = error::FrameKind::decode(&FRAME).unwrap_err();
    assert!(frame_mismatch(&e), "{e:?}");
    let e = error::Frame::decode(&FRAME).unwrap_err();
    assert!(frame_mismatch(&e), "{e:?}");
    let e = error::Frame { kind: 2 }.to_bytes().unwrap_err();
    assert!(frame_mismatch(&e), "{e:?}");
}

#[test]
fn the_generated_rust_reads_a_packet_of_the_abstract_container_unchecked() {
    let got = ignore::FrameKind::decode(&READING).unwrap();
    assert!(matches!(got, ignore::FrameKind::Reading(_)), "{got:?}");
    let e = ignore::FrameKind::decode(&BAD_SUM).unwrap_err();
    assert!(matches!(e, PacketError::BadChecksum { .. }), "{e:?}");
    let got = ignore::FrameKind::decode(&FRAME).unwrap();
    let ignore::FrameKind::Frame(f) = &got else {
        panic!("{got:?}, not a Frame");
    };
    assert_eq!(f.kind, 2);
    assert_eq!(got.to_bytes().unwrap(), FRAME);
}

#[test]
fn ignore_warns_of_each_check_left_out() {
    let m = compile_with(&[&doc()], &reading(IGNORE));
    assert_eq!(
        m.warnings,
        ["container /Abs/Frame: its XOR has its value in parameter \
             /Abs/Sum, which only the containers derived from it may hold; \
             under \u{2}--resolve-open abstract-packet-check:ignore a packet \
             that is this container alone is read and written without the \
             check, which is neither computed nor verified"]
    );
}

/// The Python that decodes each packet and prints what it gives, or the
/// error's kind and its first two words of detail, then encodes Frame
/// alone.
const SCRIPT: &str = r#"import sat
from tcsxtce import packet as pk
for hex in ("014243", "014244", "02"):
    try:
        p = sat.FrameKind.decode(bytes.fromhex(hex))
        print(type(p).__name__, p.to_bytes().hex())
    except pk.PacketError as e:
        print(e.kind, " ".join(str(e).split()[:4]))
try:
    print(sat.Frame(kind=2).to_bytes().hex())
except pk.PacketError as e:
    print(e.kind, " ".join(str(e).split()[:4]))
"#;

#[test]
fn the_generated_python_follows_each_reading() {
    for (flags, want) in [
        (
            ERROR,
            [
                "Reading 014243",
                "BadChecksum Sum does not match",
                "Mismatch /Abs/Frame requires the field",
                "Mismatch /Abs/Frame requires the field",
            ],
        ),
        (
            IGNORE,
            [
                "Reading 014243",
                "BadChecksum Sum does not match",
                "Frame 02",
                "02",
            ],
        ),
    ] {
        let m = compile_with(&[&doc()], &reading(flags));
        let code = python::emit(&m, "abstract-packet-check.xtce").unwrap();
        let Some(out) = run_python(&code, SCRIPT) else {
            return;
        };
        assert_eq!(out.lines().collect::<Vec<_>>(), want, "{flags}");
    }
}

/// The C that decodes each packet, printing its kind and Level or the
/// error's code and field, then encodes Frame alone.
const C_MAIN: &str = r#"
static void show(const uint8_t *data, size_t len)
{
	sat_FrameKind p;
	xtce_pk_error e;
	if (sat_FrameKind_decode(&p, data, len, &e) != 0)
		printf("error %d %s\n", e.code == XTCE_PK_MISMATCH,
			e.field ? e.field : "-");
	else if (p.tag == sat_FrameKind_Reading_tag)
		printf("Reading %u\n", (unsigned)p.u.Reading.level);
	else
		printf("Frame %u\n", (unsigned)p.u.Frame.kind);
}

int main(void)
{
	static const uint8_t reading[3] = {1, 0x42, 0x43};
	static const uint8_t frame[1] = {2};
	sat_Frame f;
	uint8_t buf[4];
	size_t len = 0;
	xtce_pk_error e;
	show(reading, sizeof reading);
	show(frame, sizeof frame);
	sat_Frame_init(&f);
	f.kind = 2;
	if (sat_Frame_encode(&f, buf, sizeof buf, &len, &e) != 0)
		printf("error %d %s\n", e.code == XTCE_PK_MISMATCH, e.field);
	else
		printf("%zu %u\n", len, (unsigned)buf[0]);
	return 0;
}
"#;

#[test]
fn the_generated_c_follows_each_reading() {
    for (flags, want) in [
        (
            ERROR,
            ["Reading 66", "error 1 /Abs/Frame", "error 1 /Abs/Frame"],
        ),
        (IGNORE, ["Reading 66", "Frame 2", "1 2"]),
    ] {
        let m = compile_with(&[&doc()], &reading(flags));
        let code =
            c::emit(&m, "abstract-packet-check.xtce", Some("sat_")).unwrap();
        let Some(out) = run_c(&code, C_MAIN) else {
            return;
        };
        assert_eq!(out.lines().collect::<Vec<_>>(), want, "{flags}");
    }
}

/// Reads the mission into the run-time codec.
///
/// # Arguments
///
/// * `flags` - The issue's reading.
///
/// # Returns
///
/// The mission.
fn runtime(flags: &str) -> dynxtce::Mission {
    let r = Resolutions::parse([PACK, flags]).unwrap();
    dynxtce::Mission::read_from_with(
        [("abstract-packet-check.xtce", doc().as_bytes())],
        &r,
    )
    .unwrap()
}

/// Unpacks a packet as Frame with the run-time codec.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `data` - The packet.
///
/// # Returns
///
/// Kind's value.
///
/// # Errors
///
/// The run-time codec's description of the error, when it refuses the
/// packet.
fn unpacked(m: &dynxtce::Mission, data: &[u8]) -> Result<String, String> {
    let node = m.container(m.top(), "/Abs/Frame").unwrap();
    let mut scratch = m.scratch();
    m.unpack(node, data, &mut scratch)
        .map_err(|e| m.describe(&e).to_string())?;
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let kind = m.parameter(m.top(), "/Abs/Kind").unwrap();
    Ok(format!("{:?}", store.get(kind).unwrap()))
}

/// Packs Frame alone, Kind 2, with the run-time codec.
///
/// # Arguments
///
/// * `m` - The mission.
///
/// # Returns
///
/// The packet.
///
/// # Errors
///
/// The run-time codec's description of the error, when it refuses to
/// pack Frame.
fn packed(m: &dynxtce::Mission) -> Result<Vec<u8>, String> {
    let node = m.container(m.top(), "/Abs/Frame").unwrap();
    let mut store = m.store();
    store
        .set(m.entry(node, "Kind").unwrap(), Datum::Int(2))
        .unwrap();
    let mut buf = Buffer::with_capacity(8);
    m.pack(node, &store, &mut buf)
        .map(|b| b.to_vec())
        .map_err(|e| m.describe(&e).to_string())
}

#[test]
fn the_run_time_codec_fails_a_packet_of_the_abstract_container_alone() {
    let m = runtime(ERROR);
    assert_eq!(unpacked(&m, &READING).unwrap(), "Int(1)");
    let got = unpacked(&m, &FRAME).unwrap_err();
    assert!(
        got.contains(&format!("/Abs/Frame requires {CRITERION}")),
        "{got}"
    );
    assert!(
        got.contains("--resolve-open abstract-packet-check:runtime-error"),
        "{got}"
    );
    let got = packed(&m).unwrap_err();
    assert!(got.contains(CRITERION), "{got}");
}

#[test]
fn the_run_time_codec_reads_a_packet_of_the_abstract_container_unchecked() {
    let m = runtime(IGNORE);
    assert_eq!(m.warnings().len(), 1, "{:?}", m.warnings());
    assert_eq!(unpacked(&m, &READING).unwrap(), "Int(1)");
    assert!(unpacked(&m, &BAD_SUM).is_err());
    assert_eq!(unpacked(&m, &FRAME).unwrap(), "Int(2)");
    assert_eq!(packed(&m).unwrap(), FRAME);
}
