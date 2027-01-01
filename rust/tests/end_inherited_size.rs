//! Tests of entries located from the end of a packet whose size its base
//! container's BinaryEncoding gives, on
//! `tests/mission/end-inherited-size.xtce`. A container without a
//! BinaryEncoding has its base's (the Element Description's Table 4-19),
//! which, read with `--resolve-open inherited-size:whole-packet`
//! (ambiguous 9), counts the whole packet, and its entries follow its
//! base's in one entry list (the schema's SequenceContainerType), so the
//! packet's end is that size from its start, and an entry located from
//! the end is a place from the start, which entries may follow. tcs-xtce
//! took such a packet for one whose size varies and refused it ("an
//! entry located from the end of a packet whose size varies is not its
//! last"), under `--resolve-open end-not-last:fit` too. Tail's Mid, a
//! parameter, and Seg's 8 bits of the stream Video, a
//! StreamSegmentEntry, are each located 8 bits before the end, with Ck
//! after them; each packet is tried in the generated Rust, which the
//! Makefile generates, and in the generated C and Python and the
//! run-time codec, made here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with this version's defaults but for
/// `--resolve-open flag-pattern:hdlc`, which the stream Video needs, and
/// `inherited-size:whole-packet`, which has Tail's and Seg's inherited
/// size count the whole packet (ambiguous 9).
#[path = "mission/end_inherited_size.rs"]
mod gen;

use support::{run_c, run_python, top};
use tcs_xtce::emit::{c, python};
use tcsxtce::packet::Packet;
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{self, Datum, Resolutions};
use xtce::{compile_with, Options};

/// A Tail packet: Kind 1, Ver 7, Mid 0xaa, Ck 0x21.
const TAIL: [u8; 4] = [1, 7, 0xaa, 0x21];

/// A Seg packet: Kind 2, Ver 7, Video's segment 0xbb, Ck 0x21.
const SEG: [u8; 4] = [2, 7, 0xbb, 0x21];

/// The readings tried, each with `flag-pattern:hdlc`, which the stream
/// Video needs, and `inherited-size:whole-packet`, which has the size
/// Tail and Seg inherit count the whole packet (ambiguous 9): this
/// version's defaults, and `end-not-last:fit`, which lets entries follow
/// one located from the end of a packet whose size varies, and must
/// change nothing where the size is fixed.
const READINGS: [&str; 2] = [
    "flag-pattern:hdlc,inherited-size:whole-packet",
    "flag-pattern:hdlc,inherited-size:whole-packet,end-not-last:fit",
];

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/end-inherited-size.xtce"))
        .unwrap()
}

#[test]
fn the_document_is_read_under_each_reading() {
    for flags in READINGS {
        let r = Resolutions::parse(flags.split(',')).unwrap();
        if let Err(e) = dynxtce::Mission::read_from_with(
            [("end-inherited-size.xtce", doc().as_bytes())],
            &r,
        ) {
            panic!("refused under {flags:?}: {e}");
        }
    }
}

#[test]
fn the_generated_rust_places_the_entries_from_the_end() {
    let t = gen::Tail::decode(&TAIL).unwrap();
    assert_eq!((t.ver, t.mid, t.ck), (7, 0xaa, 0x21));
    assert_eq!(t.to_bytes().unwrap(), TAIL);
    let s = gen::Seg::decode(&SEG).unwrap();
    assert_eq!((s.ver, s.video_segment0, s.ck), (7, 0xbb, 0x21));
    assert_eq!(s.to_bytes().unwrap(), SEG);
}

#[test]
fn the_generated_python_places_the_entries_from_the_end() {
    let script = r#"import sat
t = sat.Tail.decode(bytes([1, 7, 0xaa, 0x21]))
print(t.ver, t.mid, t.ck, t.to_bytes().hex())
s = sat.Seg.decode(bytes([2, 7, 0xbb, 0x21]))
print(s.ver, s.video_segment0, s.ck, s.to_bytes().hex())
"#;
    for flags in READINGS {
        let m = compile_with(&[&doc()], &Options::current(flags));
        let code = python::emit(&m, "end-inherited-size.xtce").unwrap();
        let Some(out) = run_python(&code, script) else {
            return;
        };
        assert_eq!(
            out.lines().collect::<Vec<_>>(),
            ["7 170 33 0107aa21", "7 187 33 0207bb21"],
            "{flags}"
        );
    }
}

/// The C program: decodes Tail's and Seg's packets, prints their values,
/// and encodes them again, printing the bytes.
const C_MAIN: &str = r#"
static void bytes(const uint8_t *buf, size_t len)
{
	size_t i;
	for (i = 0; i < len; i++)
		printf("%02x", (unsigned)buf[i]);
	printf("\n");
}

int main(void)
{
	static const uint8_t tail[4] = {1, 7, 0xaa, 0x21};
	static const uint8_t seg[4] = {2, 7, 0xbb, 0x21};
	sat_Tail t;
	sat_Seg s;
	uint8_t buf[8];
	size_t len = 0;
	xtce_pk_error e;
	if (sat_Tail_decode(&t, tail, sizeof tail, &e) != 0)
		printf("error %d\n", (int)e.code);
	printf("%u %u %u\n", (unsigned)t.ver, (unsigned)t.mid,
		(unsigned)t.ck);
	if (sat_Tail_encode(&t, buf, sizeof buf, &len, &e) != 0)
		printf("error %d\n", (int)e.code);
	bytes(buf, len);
	if (sat_Seg_decode(&s, seg, sizeof seg, &e) != 0)
		printf("error %d\n", (int)e.code);
	printf("%u %u %u\n", (unsigned)s.ver, (unsigned)s.video_segment0,
		(unsigned)s.ck);
	if (sat_Seg_encode(&s, buf, sizeof buf, &len, &e) != 0)
		printf("error %d\n", (int)e.code);
	bytes(buf, len);
	return 0;
}
"#;

#[test]
fn the_generated_c_places_the_entries_from_the_end() {
    for flags in READINGS {
        let m = compile_with(&[&doc()], &Options::current(flags));
        let code =
            c::emit(&m, "end-inherited-size.xtce", Some("sat_")).unwrap();
        let Some(out) = run_c(&code, C_MAIN) else {
            return;
        };
        assert_eq!(
            out.lines().collect::<Vec<_>>(),
            ["7 170 33", "0107aa21", "7 187 33", "0207bb21"],
            "{flags}"
        );
    }
}

/// Decodes a packet with the run-time codec, gives the values of some of
/// its entries, and encodes the packet again from the store it was
/// decoded into. A segment of a stream is a raw field with no slot of its
/// own; the store keeps it whole, so it is checked only through the
/// packet encoded again (docs/runtime-codec-design.rst, a field with no
/// slots).
///
/// # Arguments
///
/// * `m`      - The mission.
/// * `path`   - The container's path.
/// * `packet` - The packet.
/// * `names`  - The entries whose values to give, as `Mission::entry`
///              names them.
///
/// # Returns
///
/// The values, in the order of `names`, and the packet encoded again.
fn round_trip(
    m: &dynxtce::Mission,
    path: &str,
    packet: &[u8],
    names: &[&str],
) -> (Vec<i128>, Vec<u8>) {
    let node = m.container(m.top(), path).unwrap();
    let mut scratch = m.scratch();
    m.unpack(node, packet, &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let mut values = Vec::new();
    for name in names {
        let slot = m.entry(node, name).unwrap();
        let Some(Datum::Int(v)) = store.get(slot) else {
            panic!("{path}: {name} has no integer value");
        };
        values.push(v);
    }
    let mut out = Buffer::with_capacity(8);
    let bytes = m.pack(node, &store, &mut out).unwrap().to_vec();
    (values, bytes)
}

#[test]
fn the_run_time_codec_places_the_entries_from_the_end() {
    for flags in READINGS {
        let r = Resolutions::parse(flags.split(',')).unwrap();
        let m = dynxtce::Mission::read_from_with(
            [("end-inherited-size.xtce", doc().as_bytes())],
            &r,
        )
        .unwrap();
        let (v, b) =
            round_trip(&m, "/End/Tail", &TAIL, &["Kind", "Ver", "Mid", "Ck"]);
        assert_eq!((v, b), (vec![1, 7, 0xaa, 0x21], TAIL.to_vec()), "{flags}");
        let (v, b) = round_trip(&m, "/End/Seg", &SEG, &["Kind", "Ver", "Ck"]);
        assert_eq!((v, b), (vec![2, 7, 0x21], SEG.to_vec()), "{flags}");
    }
}
