//! Tests `--resolve-open argument-no-value` (undefined 37) on arguments
//! whose arrays are of a fixed size and whose elements have no starting
//! value: the argument K, an array of three bytes, and G, an aggregate
//! of a byte B and an array M of two bytes. Under `reject` the document
//! is refused; under `zero` each element the program leaves unset is
//! sent as zero, in the run-time codec and in the code generated for
//! Rust, C and Python alike, which start such an argument full of zeros
//! rather than empty. The pin `tcsxtce-0` keeps what tcs-xtce 0's
//! generated code did, an empty array that encoding refuses.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;
use support::{assert_compiles, have_cc, run_c, run_python};
use tcs_xtce::emit::{c, python, rust};
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{self, numbered, Datum, Resolutions};
use xtce::{compile_with, mission, try_compile_with, Options};

/// The reading that sends an unset argument as zero, with that which
/// lays out an aggregate's array member (contradictory 77).
const ZERO: &str = "argument-no-value:zero,aggregate-array:allow";

/// Gives a mission whose meta-command C sends K, then G.
///
/// # Returns
///
/// The XTCE document.
fn doc() -> String {
    mission(
        "",
        r#"<ArgumentTypeSet>
          <IntegerArgumentType name="U8"><IntegerDataEncoding
              sizeInBits="8"/></IntegerArgumentType>
          <ArrayArgumentType name="Three" arrayTypeRef="U8"><DimensionList>
            <Dimension><StartingIndex><FixedValue>0</FixedValue>
            </StartingIndex><EndingIndex><FixedValue>2</FixedValue>
            </EndingIndex></Dimension></DimensionList>
          </ArrayArgumentType>
          <ArrayArgumentType name="Two" arrayTypeRef="U8"><DimensionList>
            <Dimension><StartingIndex><FixedValue>0</FixedValue>
            </StartingIndex><EndingIndex><FixedValue>1</FixedValue>
            </EndingIndex></Dimension></DimensionList>
          </ArrayArgumentType>
          <AggregateArgumentType name="Pair"><MemberList>
            <Member name="B" typeRef="U8"/>
            <Member name="M" typeRef="Two"/></MemberList>
          </AggregateArgumentType>
        </ArgumentTypeSet>
        <MetaCommandSet><MetaCommand name="C"><ArgumentList>
          <Argument name="K" argumentTypeRef="Three"/>
          <Argument name="G" argumentTypeRef="Pair"/></ArgumentList>
          <CommandContainer name="CC"><EntryList>
            <ArgumentRefEntry argumentRef="K"/>
            <ArgumentRefEntry argumentRef="G"/>
          </EntryList></CommandContainer></MetaCommand></MetaCommandSet>"#,
    )
}

#[test]
fn reject_refuses_the_document() {
    let e =
        try_compile_with(&[&doc()], &Options::current("aggregate-array:allow"))
            .unwrap_err()
            .to_string();
    for says in ["argument /Sat/C#K with no value", "(undefined 37)"] {
        assert!(e.contains(says), "{says}: {e}");
    }
}

#[test]
fn the_run_time_codec_sends_zero() {
    let r = Resolutions::parse([ZERO]).unwrap();
    let text = doc();
    let m = dynxtce::Mission::read_from_with(numbered([text.as_bytes()]), &r)
        .unwrap_or_else(|e| panic!("{e}"));
    let c = m.meta_command(m.top(), "/Sat/C").unwrap();
    let mut store = m.store();
    let mut out = Buffer::with_capacity(8);
    let got = m.pack(c, &store, &mut out).map(|b| b.to_vec());
    assert_eq!(got.map_err(|e| m.describe(&e)), Ok(vec![0; 6]));
    store
        .set(m.entry(c, "K[1]").unwrap(), Datum::Int(9))
        .unwrap();
    store
        .set(m.entry(c, "G.M[1]").unwrap(), Datum::Int(7))
        .unwrap();
    let mut out = Buffer::with_capacity(8);
    let got = m.pack(c, &store, &mut out).map(|b| b.to_vec());
    assert_eq!(got.map_err(|e| m.describe(&e)), Ok(vec![0, 9, 0, 0, 0, 7]));
}

#[test]
fn the_generated_python_sends_zero() {
    let m = compile_with(&[&doc()], &Options::current(ZERO));
    let code = python::emit(&m, "test.xtce").unwrap();
    let script = "import sat\n\
                  p = sat.C()\n\
                  print(p.to_bytes().hex())\n\
                  p.k[1] = 9\n\
                  p.g.m[1] = 7\n\
                  print(p.to_bytes().hex())\n";
    if let Some(out) = run_python(&code, script) {
        assert_eq!(out, "000000000000\n000900000007\n");
    }
}

#[test]
fn the_generated_c_sends_zero() {
    let m = compile_with(&[&doc()], &Options::current(ZERO));
    let code = c::emit(&m, "test.xtce", Some("sat_")).unwrap();
    let main = r#"static void show(const sat_C* p) {
	uint8_t buf[8];
	size_t n = 0;
	if (sat_C_encode(p, buf, sizeof buf, &n, NULL) != 0) {
		printf("refused\n");
		return;
	}
	for (size_t i = 0; i < n; i++)
		printf("%02x", buf[i]);
	printf("\n");
}

int main(void) {
	sat_C p;
	sat_C_init(&p);
	show(&p);
	p.k.data[1] = 9;
	p.g.m.data[1] = 7;
	show(&p);
	return 0;
}
"#;
    if let Some(got) = run_c(&code, main) {
        assert_eq!(got, "000000000000\n000900000007\n");
    }
    if have_cc() {
        assert_compiles(&code, &["c", "c++"]);
    }
}

#[test]
fn the_generated_rust_starts_full() {
    // Both arrays start with their elements' defaults, zero.
    let m = compile_with(&[&doc()], &Options::current(ZERO));
    let code = rust::emit(&m, "test.xtce", true);
    for says in [
        "k: vec![Default::default(); 3],",
        "m: vec![Default::default(); 2]",
    ] {
        assert!(code.contains(says), "{says}:\n{code}");
    }
}

#[test]
fn the_pin_starts_the_generated_arrays_empty() {
    // tcs-xtce 0's generated code started such an array empty, which
    // encoding refuses, as its run-time codec did.
    let m = compile_with(
        &[&doc()],
        &Options::current("argument-no-value:tcsxtce-0,aggregate-array:allow"),
    );
    let code = python::emit(&m, "test.xtce").unwrap();
    let script = "import sat\n\
                  from tcsxtce.packet import PacketError\n\
                  try:\n    \
                      sat.C().to_bytes()\n\
                  except PacketError as e:\n    \
                      print(e.kind)\n";
    if let Some(out) = run_python(&code, script) {
        assert_eq!(out, "BadSize\n");
    }
}
