//! Tests of `--resolve-open repeat-encode` (ambiguous 107), what encoding
//! takes for the copies of an entry with a RepeatEntry, on
//! `tests/mission/repeat-encode.xtce`: `each-copy`, a value for each copy,
//! with a count another value gives worked out from their number;
//! `same-value`, one value written into every copy, with such a count
//! given by the program; and `reject`, which refuses an entry whose count
//! can be above 1, though not one whose fixed count is 1. Each reading is
//! tried in the generated Rust and Python and in the run-time codec, on
//! a parameter repeated a fixed number of times, one repeated as many
//! times as another parameter says, a repeated container and a repeated
//! argument; decoding gives every copy under each.
//! cpp/tests/repeat_encode_test.c runs the generated C. The Makefile
//! generates the Rust; the Python is generated here. A repeated segment
//! entry is no copies of a value, but successive segments of one, and
//! `reject` takes it: that is tried in the run-time codec and in the
//! generated Python and C made here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with `repeat-encode:each-copy`.
#[path = "mission/repeat_encode_each.rs"]
mod each;

/// The mission's Rust, generated with `repeat-encode:same-value`.
#[path = "mission/repeat_encode_same.rs"]
mod same;

use support::top;
use tcs_xtce::emit::{c, python};
use tcsxtce::packet::Packet;
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{self, Datum, Resolutions};
use xtce::{assert_rejects, compile_with, mission, Options};

/// The readings of the mission, but for `repeat-encode`: the Count is
/// the number of entries (contradictory 15), and Set's V, which has no
/// initialValue, is sent as zero until set (undefined 37).
const COUNT: &str = "repeat-count:count-all,argument-no-value:zero";

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/repeat-encode.xtce"))
        .unwrap()
}

/// Reads the mission into the run-time codec.
///
/// # Arguments
///
/// * `reading` - The reading of `repeat-encode`.
///
/// # Returns
///
/// The mission.
fn runtime(reading: &str) -> dynxtce::Mission {
    let r = Resolutions::parse([COUNT, reading]).unwrap();
    dynxtce::Mission::read_from_with(
        [("repeat-encode.xtce", doc().as_bytes())],
        &r,
    )
    .unwrap()
}

/// Packs a container or meta-command of the mission with the run-time
/// codec, some of its entries' slots set.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `path`    - The container's or meta-command's path.
/// * `command` - Whether it is a meta-command.
/// * `values`  - Each entry's name, as `Mission::entry` takes it, and
///               its value.
///
/// # Returns
///
/// The packet.
///
/// # Errors
///
/// What packing says, as text.
fn packed(
    m: &dynxtce::Mission,
    path: &str,
    command: bool,
    values: &[(&str, i64)],
) -> Result<Vec<u8>, String> {
    let node = if command {
        m.meta_command(m.top(), path).unwrap()
    } else {
        m.container(m.top(), path).unwrap()
    };
    let mut store = m.store();
    for (name, v) in values {
        let slot = m.entry(node, name).unwrap();
        store.set(slot, Datum::Int(i128::from(*v))).unwrap();
    }
    let mut out = Buffer::with_capacity(64);
    m.pack(node, &store, &mut out)
        .map(|b| b.to_vec())
        .map_err(|e| e.to_string())
}

/// Generates the mission's Python with a reading and runs a script on it.
///
/// # Arguments
///
/// * `reading` - The reading of `repeat-encode`.
/// * `script`  - The Python, after `sat` is imported.
///
/// # Returns
///
/// The lines the script printed, or `None` if there is no `python3`.
fn in_python(reading: &str, script: &str) -> Option<Vec<String>> {
    let flags: &'static str = Box::leak(format!("{COUNT},{reading}").into());
    let m = compile_with(&[&doc()], &Options::current(flags));
    let code = python::emit(&m, "repeat-encode.xtce").unwrap();
    let prelude = r#"import sat
pk = sat.pk


def attempt(p):
    try:
        return p.to_bytes().hex()
    except pk.PacketError as e:
        return "error " + e.kind
"#;
    let out = support::run_python(&code, &format!("{prelude}{script}"))?;
    Some(out.lines().map(String::from).collect())
}

#[test]
fn reject_refuses_a_count_above_1_and_takes_a_count_of_1() {
    let once = |count: &str| {
        mission(
            &format!(
                r#"<ParameterTypeSet><IntegerParameterType name="U8"
                  signed="false"><IntegerDataEncoding sizeInBits="8"/>
                  </IntegerParameterType></ParameterTypeSet>
                <ParameterSet><Parameter name="X" parameterTypeRef="U8"/>
                  </ParameterSet>
                <ContainerSet><SequenceContainer name="P"><EntryList>
                  <ParameterRefEntry parameterRef="X"><RepeatEntry><Count>
                  <FixedValue>{count}</FixedValue></Count></RepeatEntry>
                  </ParameterRefEntry></EntryList></SequenceContainer>
                </ContainerSet>"#
            ),
            "",
        )
    };
    assert_rejects(&once("2"), &once("1"), "repeat-encode:reject");
    // Every kind of repeated entry in the mission, each named.
    let flags = "repeat-count:count-all,repeat-encode:reject";
    let got = match xtce::try_compile_with(&[&doc()], &Options::current(flags))
    {
        Err(e) => e.to_string(),
        Ok(_) => panic!("the mission compiled under {flags}"),
    };
    for want in [
        "parameter /Rep/X 3 times",
        "parameter /Rep/X as many times as 'N' gives",
        "container /Rep/Rec as many times as 'N' gives",
        "argument /Rep/Set#V 2 times",
        "encoding takes a value for each copy or one value written into \
         every copy (ambiguous 107)",
        "give repeat-encode one of its other resolutions, each-copy, \
         same-value",
    ] {
        assert!(got.contains(want), "{want:?} not in {got}");
    }
}

#[test]
fn the_generated_rust_takes_a_value_for_each_copy() {
    let f = each::Fixed {
        x: vec![1, 2, 3],
        y: 9,
    };
    assert_eq!(f.to_bytes().unwrap(), [1, 0, 2, 0, 3, 9]);
    let f = each::Fixed { x: vec![7], y: 9 };
    assert_eq!(f.to_bytes().unwrap_err().kind(), "BadSize");
    // N is worked out from the list's length.
    let c = each::Counted { x: vec![4, 5] };
    assert_eq!(c.to_bytes().unwrap(), [2, 4, 5]);
    let r = each::Records {
        rec: vec![each::Rec { a: 1, b: 2 }, each::Rec { a: 3, b: 4 }],
    };
    assert_eq!(r.to_bytes().unwrap(), [2, 1, 2, 3, 4]);
    assert_eq!(each::Set { v: vec![1, 2] }.to_bytes().unwrap(), [1, 2]);
    let c = each::Counted::decode(&[3, 6, 7, 8]).unwrap();
    assert_eq!(c.x, [6, 7, 8]);
}

#[test]
fn the_generated_rust_writes_one_value_into_every_copy() {
    let f = same::Fixed { x: vec![7], y: 9 };
    assert_eq!(f.to_bytes().unwrap(), [7, 0, 7, 0, 7, 9]);
    let f = same::Fixed {
        x: vec![1, 2, 3],
        y: 9,
    };
    assert_eq!(f.to_bytes().unwrap_err().kind(), "BadSize");
    // N is the program's to give.
    let c = same::Counted { n: 3, x: vec![6] };
    assert_eq!(c.to_bytes().unwrap(), [3, 6, 6, 6]);
    let r = same::Records {
        n: 2,
        rec: vec![same::Rec { a: 5, b: 6 }],
    };
    assert_eq!(r.to_bytes().unwrap(), [2, 5, 6, 5, 6]);
    assert_eq!(same::Set { v: vec![3] }.to_bytes().unwrap(), [3, 3]);
    // Decoding gives every copy, as under each-copy.
    let c = same::Counted::decode(&[3, 6, 7, 8]).unwrap();
    assert_eq!((c.n, c.x), (3, vec![6, 7, 8]));
}

#[test]
fn the_generated_python_takes_a_value_for_each_copy() {
    let script = r#"print(attempt(sat.Fixed(x=[1, 2, 3], y=9)))
print(attempt(sat.Fixed(x=[7], y=9)))
print(attempt(sat.Counted(x=[4, 5])))
print(attempt(sat.Records(rec=[sat.Rec(a=1, b=2), sat.Rec(a=3, b=4)])))
print(attempt(sat.Set(v=[1, 2])))
print(sat.Counted.decode(bytes([3, 6, 7, 8])).x)
"#;
    let Some(got) = in_python("repeat-encode:each-copy", script) else {
        return;
    };
    let want = [
        "010002000309",
        "error BadSize",
        "020405",
        "0201020304",
        "0102",
        "[6, 7, 8]",
    ];
    assert_eq!(got, want);
}

#[test]
fn the_generated_python_writes_one_value_into_every_copy() {
    let script = r#"print(attempt(sat.Fixed(x=[7], y=9)))
print(attempt(sat.Fixed(x=[1, 2, 3], y=9)))
print(attempt(sat.Counted(n=3, x=[6])))
print(attempt(sat.Records(n=2, rec=[sat.Rec(a=5, b=6)])))
print(attempt(sat.Set(v=[3])))
c = sat.Counted.decode(bytes([3, 6, 7, 8]))
print(c.n, c.x)
"#;
    let Some(got) = in_python("repeat-encode:same-value", script) else {
        return;
    };
    let want = [
        "070007000709",
        "error BadSize",
        "03060606",
        "0205060506",
        "0303",
        "3 [6, 7, 8]",
    ];
    assert_eq!(got, want);
}

#[test]
fn the_run_time_codec_takes_a_value_for_each_copy() {
    let m = runtime("repeat-encode:each-copy");
    let x = [("X[0]", 1), ("X[1]", 2), ("X[2]", 3), ("Y", 9)];
    assert_eq!(
        packed(&m, "/Rep/Fixed", false, &x).unwrap(),
        [1, 0, 2, 0, 3, 9]
    );
    let got = packed(&m, "/Rep/Fixed", false, &[("X[0]", 7), ("Y", 9)]);
    let got = got.unwrap_err();
    assert!(got.contains("field has no value"), "{got}");
    let x = [("X[0]", 4), ("X[1]", 5)];
    assert_eq!(packed(&m, "/Rep/Counted", false, &x).unwrap(), [2, 4, 5]);
    let rec = [
        ("Rec[0].A", 1),
        ("Rec[0].B", 2),
        ("Rec[1].A", 3),
        ("Rec[1].B", 4),
    ];
    assert_eq!(
        packed(&m, "/Rep/Records", false, &rec).unwrap(),
        [2, 1, 2, 3, 4]
    );
    let v = [("V[0]", 1), ("V[1]", 2)];
    assert_eq!(packed(&m, "/Rep/Set", true, &v).unwrap(), [1, 2]);
}

#[test]
fn the_run_time_codec_writes_one_value_into_every_copy() {
    let m = runtime("repeat-encode:same-value");
    let x = [("X[0]", 7), ("Y", 9)];
    assert_eq!(
        packed(&m, "/Rep/Fixed", false, &x).unwrap(),
        [7, 0, 7, 0, 7, 9]
    );
    let x = [("X[0]", 1), ("X[1]", 2), ("X[2]", 3), ("Y", 9)];
    let got = packed(&m, "/Rep/Fixed", false, &x).unwrap_err();
    assert!(got.contains("invalid size or count"), "{got}");
    // N is the program's to give.
    let x = [("N", 3), ("X[0]", 6)];
    assert_eq!(packed(&m, "/Rep/Counted", false, &x).unwrap(), [3, 6, 6, 6]);
    let rec = [("N", 2), ("Rec[0].A", 5), ("Rec[0].B", 6)];
    assert_eq!(
        packed(&m, "/Rep/Records", false, &rec).unwrap(),
        [2, 5, 6, 5, 6]
    );
    assert_eq!(
        packed(&m, "/Rep/Set", true, &[("V[0]", 3)]).unwrap(),
        [3, 3]
    );
    // Decoding gives every copy, as under each-copy.
    let node = m.container(m.top(), "/Rep/Counted").unwrap();
    let mut scratch = m.scratch();
    m.unpack(node, &[3, 6, 7, 8], &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let got: Vec<String> = ["X[0]", "X[1]", "X[2]"]
        .iter()
        .map(|e| format!("{:?}", store.get(m.entry(node, e).unwrap()).unwrap()))
        .collect();
    assert_eq!(got, ["Int(6)", "Int(7)", "Int(8)"]);
}

/// The readings for [`segment_doc`]: `repeat-encode:reject`, which must
/// accept it, with the Count as the number of segments (contradictory
/// 15) and the first segment the most significant (contradictory 20).
const SEGMENT_FLAGS: &str =
    "repeat-encode:reject,repeat-count:count-all,segment-order:msb-first";

/// A document whose only repeated entry is a segment entry: P holds X, 16
/// bits, as a ParameterSegmentRefEntry of 8 bits repeated twice, so that
/// its copies are X's two bytes, the most significant first.
///
/// # Returns
///
/// The document's text.
fn segment_doc() -> String {
    mission(
        r#"<ParameterTypeSet><IntegerParameterType name="U16"
          signed="false"><IntegerDataEncoding sizeInBits="16"/>
          </IntegerParameterType></ParameterTypeSet>
        <ParameterSet><Parameter name="X" parameterTypeRef="U16"/>
          </ParameterSet>
        <ContainerSet><SequenceContainer name="P"><EntryList>
          <ParameterSegmentRefEntry parameterRef="X" sizeInBits="8">
          <RepeatEntry><Count><FixedValue>2</FixedValue></Count>
          </RepeatEntry></ParameterSegmentRefEntry></EntryList>
          </SequenceContainer></ContainerSet>"#,
        "",
    )
}

// The copies of a repeated segment entry are successive segments of one
// whole value (the schema's ParameterSegmentRefEntryType, XTCE 1.3 line
// 631; the user, 2026-12-27, Q503), so repeat-encode, whose readings
// differ only in what encoding takes for copies of a value, doesn't
// reach them, and its reject accepts the document.
#[test]
fn reject_takes_a_repeated_segment_entry_in_the_run_time_codec() {
    let r = Resolutions::parse(SEGMENT_FLAGS.split(',')).unwrap();
    let m = dynxtce::Mission::read_from_with(
        [("segments.xtce", segment_doc().as_bytes())],
        &r,
    )
    .unwrap_or_else(|e| panic!("refused under {SEGMENT_FLAGS}: {e}"));
    let node = m.container(m.top(), "/Sat/P").unwrap();
    let mut store = m.store();
    let slot = m.entry(node, "X").unwrap();
    store.set(slot, Datum::Int(0x1122)).unwrap();
    let mut out = Buffer::with_capacity(8);
    let packet = m.pack(node, &store, &mut out).unwrap().to_vec();
    assert_eq!(packet, [0x11, 0x22]);
}

#[test]
fn reject_takes_a_repeated_segment_entry_in_the_generated_python() {
    let m = compile_with(&[&segment_doc()], &Options::current(SEGMENT_FLAGS));
    let code = python::emit(&m, "segments.xtce").unwrap();
    let script = r#"import sat
p = sat.P.decode(bytes([0x11, 0x22]))
print(hex(p.x), p.to_bytes().hex())
"#;
    let Some(out) = support::run_python(&code, script) else {
        return;
    };
    assert_eq!(out.trim(), "0x1122 1122");
}

#[test]
fn reject_takes_a_repeated_segment_entry_in_the_generated_c() {
    let m = compile_with(&[&segment_doc()], &Options::current(SEGMENT_FLAGS));
    let code = c::emit(&m, "segments.xtce", Some("sat_")).unwrap();
    let main = r#"
int main(void)
{
	sat_P p;
	uint8_t buf[4];
	size_t len = 0;
	xtce_pk_error e;
	sat_P_init(&p);
	p.x = 0x1122;
	if (sat_P_encode(&p, buf, sizeof buf, &len, &e) != 0)
		printf("error %d\n", (int)e.code);
	else
		printf("%zu %02x %02x\n", len, (unsigned)buf[0],
			(unsigned)buf[1]);
	return 0;
}
"#;
    let Some(out) = support::run_c(&code, main) else {
        return;
    };
    assert_eq!(out.trim(), "2 11 22");
}
