//! Tests of a comparison on a parameter that a RepeatEntry lays out
//! several times, on `tests/mission/repeated-copy.xtce` and documents
//! made here: the comparison reads one copy, the one instance 0 names as
//! `--resolve-open instance-zero` (contradictory 28) places it, rather
//! than the copies as a whole array (undefined 77 is about whole arrays
//! and aggregates, which these copies are not): `reject`, the default,
//! refuses it where the packet holds the parameter more than once before
//! the reference; `last` reads the last copy; `first-in-packet` the
//! first value in the packet. In the run-time codec and in the generated
//! Rust, C and Python. The Makefile generates the Rust, under `last`; the
//! C and the Python are generated here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with `instance-zero:last`.
#[path = "mission/repeated_copy.rs"]
mod rc;

use support::{run_c, run_python, top, unhex};
use tcs_xtce::emit::{c, python};
use tcsxtce::packet::Packet;
use tcsxtce_parse::dynxtce::{self, numbered, Resolutions};
use tcsxtce_parse::model::Error;
use tcsxtce_parse::setting::Spelling;
use xtce::{compile_with, try_compile_with, Options};

/// The readings the mission needs besides the point's: a string of one
/// character with no terminator (contradictory 73), a RepeatEntry's
/// Count as the number of copies (contradictory 15), and a value for
/// each copy when encoding (ambiguous 107).
const OTHERS: &str = "string-fixed-padding:keep-padding,\
                      repeat-count:count-all,repeat-encode:each-copy";

/// [`OTHERS`] and `instance-zero:last`.
const LAST: &str = "string-fixed-padding:keep-padding,\
                    repeat-count:count-all,repeat-encode:each-copy,\
                    instance-zero:last";

/// [`OTHERS`] and `instance-zero:first-in-packet`.
const FIRST: &str = "string-fixed-padding:keep-padding,\
                     repeat-count:count-all,repeat-encode:each-copy,\
                     instance-zero:first-in-packet";

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/repeated-copy.xtce"))
        .unwrap()
}

/// Reads the mission into the run-time codec.
///
/// # Arguments
///
/// * `flags` - The readings, as `issue:resolution` separated by commas.
///
/// # Returns
///
/// The mission.
fn runtime(flags: &str) -> dynxtce::Mission {
    let r = Resolutions::parse(flags.split(',')).unwrap();
    let text = doc();
    dynxtce::Mission::read_from_with(numbered([text.as_bytes()]), &r)
        .unwrap_or_else(|e| panic!("{flags}: {e}"))
}

/// Decodes a packet of a container in the run-time codec.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `name`  - The container's path.
/// * `bytes` - The packet, as hex.
///
/// # Returns
///
/// `Y=` and Y's value, `no Y`, or `error` and the kind of the error.
fn y_of(m: &dynxtce::Mission, name: &str, bytes: &str) -> String {
    let p = m.container(m.top(), name).unwrap();
    let mut scratch = m.scratch();
    if let Err(e) = m.unpack(p, &unhex(bytes), &mut scratch) {
        return match &e {
            dynxtce::RunError::Packet(p) => format!("error {}", p.kind()),
            e => panic!("{e}"),
        };
    }
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let y = m.parameter(m.top(), "/Rc/Y").unwrap();
    match store.get(y) {
        Some(dynxtce::Datum::Int(v)) => format!("Y={v}"),
        _ => "no Y".into(),
    }
}

/// Reads a document, which must be refused as unsupported.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - The readings.
///
/// # Returns
///
/// Why, as the command line words it.
///
/// # Panics
///
/// If it is read, or refused otherwise than as unsupported.
fn refused(text: &str, flags: &'static str) -> String {
    match try_compile_with(&[text], &Options::current(flags)) {
        Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("read, but should be refused"),
    }
}

#[test]
fn reject_refuses_a_comparison_on_repeated_copies() {
    let got = refused(&doc(), OTHERS);
    for part in [
        "container /Rc/Plain",
        "instance 0 of /Rc/H, which the packet holds 3 times before it",
        "(contradictory 28)",
        "--resolve-open instance-zero:reject rejects it",
    ] {
        assert!(got.contains(part), "{part}: {got}");
    }
    assert!(!got.contains("undefined 77"), "{got}");
}

#[test]
fn last_reads_the_last_copy_in_the_run_time_codec() {
    let m = runtime(LAST);
    assert_eq!(y_of(&m, "/Rc/Plain", "02020109"), "Y=9");
    assert_eq!(y_of(&m, "/Rc/Plain", "010203"), "no Y");
    // S names H: the last of H's three values is the second copy.
    assert_eq!(y_of(&m, "/Rc/Mixed", "0048070109"), "Y=9");
    assert_eq!(y_of(&m, "/Rc/Mixed", "01480702"), "no Y");
    // S names X: H's one value is the one before S.
    assert_eq!(y_of(&m, "/Rc/Mixed", "0158050609"), "Y=9");
    assert_eq!(y_of(&m, "/Rc/Mixed", "00580506"), "no Y");
}

#[test]
fn first_in_packet_reads_the_first_value_in_the_run_time_codec() {
    let m = runtime(FIRST);
    assert_eq!(y_of(&m, "/Rc/Plain", "01020309"), "Y=9");
    assert_eq!(y_of(&m, "/Rc/Plain", "020201"), "no Y");
    assert_eq!(y_of(&m, "/Rc/Mixed", "00480701"), "no Y");
    assert_eq!(y_of(&m, "/Rc/Mixed", "0148070209"), "Y=9");
    assert_eq!(y_of(&m, "/Rc/Mixed", "0158050609"), "Y=9");
}

#[test]
fn the_generated_rust_reads_the_last_copy() {
    let p = rc::Plain::decode(&unhex("02020109")).unwrap();
    assert_eq!(p.y, Some(9));
    let p = rc::Plain::decode(&unhex("010203")).unwrap();
    assert_eq!(p.y, None);
    let p = rc::Mixed::decode(&unhex("0048070109")).unwrap();
    assert_eq!(p.y, Some(9));
    let p = rc::Mixed::decode(&unhex("01480702")).unwrap();
    assert_eq!(p.y, None);
    let p = rc::Mixed::decode(&unhex("0158050609")).unwrap();
    assert_eq!(p.y, Some(9));
}

#[test]
fn the_generated_python_follows_each_reading() {
    let script = r#"import sat
for name, h in CASES:
    p = getattr(sat, name).decode(bytes.fromhex(h))
    print(p.y)
"#;
    for (flags, cases, want) in [
        (
            LAST,
            r#"[("Plain", "02020109"), ("Plain", "010203"),
                ("Mixed", "0048070109"), ("Mixed", "0158050609")]"#,
            ["9", "None", "9", "9"],
        ),
        (
            FIRST,
            r#"[("Plain", "01020309"), ("Plain", "020201"),
                ("Mixed", "00480701"), ("Mixed", "0158050609")]"#,
            ["9", "None", "None", "9"],
        ),
    ] {
        let m = compile_with(&[&doc()], &Options::current(flags));
        let code = python::emit(&m, "repeated-copy.xtce").unwrap();
        let script = format!("CASES = {cases}\n{script}");
        let Some(out) = run_python(&code, &script) else {
            return;
        };
        assert_eq!(out.lines().collect::<Vec<_>>(), want, "{flags}");
    }
}

#[test]
fn the_generated_c_follows_each_reading() {
    let main = r#"
static void plain(const char *hex)
{
	uint8_t buf[8];
	size_t n = strlen(hex) / 2;
	sat_Plain p;
	xtce_pk_error err;
	for (size_t i = 0; i < n; i++) {
		unsigned v;
		sscanf(hex + 2 * i, "%2x", &v);
		buf[i] = (uint8_t)v;
	}
	int rc = sat_Plain_decode(&p, buf, n, &err);
	printf("%s %d\n", xtce_pk_error_kind(rc),
		rc == 0 && p.has_y ? p.y : -1);
}

static void mixed(const char *hex)
{
	uint8_t buf[8];
	size_t n = strlen(hex) / 2;
	sat_Mixed p;
	xtce_pk_error err;
	for (size_t i = 0; i < n; i++) {
		unsigned v;
		sscanf(hex + 2 * i, "%2x", &v);
		buf[i] = (uint8_t)v;
	}
	int rc = sat_Mixed_decode(&p, buf, n, &err);
	printf("%s %d\n", xtce_pk_error_kind(rc),
		rc == 0 && p.has_y ? p.y : -1);
}

int main(void)
{
	plain(PLAIN_Y);
	plain(PLAIN_NO_Y);
	mixed(MIXED_H);
	return 0;
}
"#;
    for (flags, defs, want) in [
        (
            LAST,
            "#define PLAIN_Y \"02020109\"\n#define PLAIN_NO_Y \"010203\"\n\
             #define MIXED_H \"0048070109\"\n",
            ["Ok 9", "Ok -1", "Ok 9"],
        ),
        (
            FIRST,
            "#define PLAIN_Y \"01020309\"\n#define PLAIN_NO_Y \"020201\"\n\
             #define MIXED_H \"00480701\"\n",
            ["Ok 9", "Ok -1", "Ok -1"],
        ),
    ] {
        let m = compile_with(&[&doc()], &Options::current(flags));
        let code = c::emit(&m, "repeated-copy.xtce", Some("sat_")).unwrap();
        let Some(out) =
            run_c(&code, &format!("#include <string.h>\n{defs}{main}"))
        else {
            return;
        };
        assert_eq!(out.lines().collect::<Vec<_>>(), want, "{flags}");
    }
}

/// A document of a container V holding N, then as many copies of H as N
/// says, then Y only where H is 1.
///
/// # Returns
///
/// The document.
fn counted_doc() -> String {
    xtce::mission(
        r#"<ParameterTypeSet><IntegerParameterType name="U8"
             signed="false"><IntegerDataEncoding sizeInBits="8"/>
           </IntegerParameterType></ParameterTypeSet>
           <ParameterSet><Parameter name="N" parameterTypeRef="U8"/>
           <Parameter name="H" parameterTypeRef="U8"/>
           <Parameter name="Y" parameterTypeRef="U8"/></ParameterSet>
           <ContainerSet><SequenceContainer name="V"><EntryList>
           <ParameterRefEntry parameterRef="N"/>
           <ParameterRefEntry parameterRef="H"><RepeatEntry><Count>
             <DynamicValue><ParameterInstanceRef parameterRef="N"/>
             </DynamicValue></Count></RepeatEntry></ParameterRefEntry>
           <ParameterRefEntry parameterRef="Y"><IncludeCondition>
             <Comparison parameterRef="H" value="1"/></IncludeCondition>
           </ParameterRefEntry></EntryList></SequenceContainer>
           </ContainerSet>"#,
        "",
    )
}

#[test]
fn last_refuses_copies_whose_count_another_value_gives() {
    // Which copy is the last is known only as the packet is decoded.
    let got = refused(&counted_doc(), LAST);
    assert!(got.contains("not yet supported"), "{got}");
    assert!(got.contains("/Sat/H"), "{got}");
}

#[test]
fn first_in_packet_reads_the_first_of_copies_another_value_counts() {
    let r = Resolutions::parse(FIRST.split(',')).unwrap();
    let text = counted_doc();
    let m = dynxtce::Mission::read_from_with(numbered([text.as_bytes()]), &r)
        .unwrap_or_else(|e| panic!("{e}"));
    let p = m.container(m.top(), "/Sat/V").unwrap();
    for (hex, want) in [("02010509", Some(9)), ("020501", None)] {
        let mut scratch = m.scratch();
        m.unpack(p, &unhex(hex), &mut scratch).unwrap();
        let mut store = m.store();
        store.commit(&scratch).unwrap();
        let y = m.parameter(m.top(), "/Sat/Y").unwrap();
        let got = match store.get(y) {
            Some(dynxtce::Datum::Int(v)) => Some(v),
            _ => None,
        };
        assert_eq!(got, want, "{hex}");
    }
}
