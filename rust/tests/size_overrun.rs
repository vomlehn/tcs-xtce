//! Tests of `--resolve-open size-overrun` (incomplete 36): containers
//! whose entries may take more bits than their BinaryEncoding/SizeInBits,
//! on `tests/mission/size-overrun.xtce`, as the user decided it in
//! Q-178-1 (2026-12-30) and Q-dp-1 (2026-12-31). Under `reject`, the
//! default, such a container is refused; under `runtime-error`, decoding
//! and encoding fail with BadSize in a packet whose entries run past the
//! size. Entries that take fewer bits than the size are padded. The
//! reading `entries-win`, the size the least the container takes, is no
//! more (Q-dp-1). Each of Fixed (a fixed size), Given (a size a value
//! gives) and Holder (which includes Fixed) is tried with entries shorter
//! than, as long as and longer than the size, decoding and encoding, in
//! the generated Rust, which the Makefile generates, and in the generated
//! C and Python and the run-time codec, made here. Small documents
//! written here try the refusal of entries that run past a fixed size in
//! every packet (D1), and an entry located from the container's end.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with `size-overrun:runtime-error`.
#[path = "mission/size_overrun_runtime.rs"]
mod runtime;

use support::{
    codec_line, mission_text, python_cases, run_c, run_python, shown, unhex,
    C_BYTES, C_OPT, PY_CASES,
};
use tcs_xtce::emit::{c, python};
use tcsxtce::packet::Packet;
use tcsxtce_parse::dynxtce::{self, Resolutions};
use tcsxtce_parse::model::Error;
use tcsxtce_parse::setting::Spelling;
use xtce::{compile_with, try_compile_with, Options};

/// The reading of the other issue the mission reaches: the padding up to
/// a size goes unchecked (undefined 6).
const OTHERS: &str = "unused-bits:unchecked";

/// The readings tried, each with [`OTHERS`].
const RUNTIME: &str = "unused-bits:unchecked,size-overrun:runtime-error";

/// Each packet tried: its container, its bytes, as hex, and its values in
/// the order the container holds them, each absent one `None`. The
/// values of Holder are Fixed's, then Tail.
const CASES: [(&str, &str, &[Option<u8>]); 9] = [
    // Fixed, 16 bits: 8 bits of entries, padded.
    ("Fixed", "0000", &[Some(0), None, None]),
    // As long as the size.
    ("Fixed", "01bb", &[Some(1), Some(0xbb), None]),
    // 24 bits of entries, past the size.
    ("Fixed", "02bbcc", &[Some(2), Some(0xbb), Some(0xcc)]),
    // Given, 24 bits by Size: 16 bits of entries, padded.
    ("Given", "180000", &[Some(24), Some(0), None, None]),
    // As long as the size.
    ("Given", "1801bb", &[Some(24), Some(1), Some(0xbb), None]),
    // 32 bits of entries, past the size.
    (
        "Given",
        "1802bbcc",
        &[Some(24), Some(2), Some(0xbb), Some(0xcc)],
    ),
    // Holder: Fixed padded to its size, then Tail.
    ("Holder", "00007e", &[Some(0), None, None, Some(0x7e)]),
    // Fixed as long as its size, then Tail.
    ("Holder", "01bb7e", &[Some(1), Some(0xbb), None, Some(0x7e)]),
    // Fixed past its size, then Tail.
    (
        "Holder",
        "02bbcc7e",
        &[Some(2), Some(0xbb), Some(0xcc), Some(0x7e)],
    ),
];

/// The entries of each container, in the order [`CASES`] gives their
/// values.
const NAMES: [(&str, &[&str]); 3] = [
    ("Fixed", &["Flag", "B", "C"]),
    ("Given", &["Size", "GFlag", "GB", "GC"]),
    ("Holder", &["Flag", "B", "C", "Tail"]),
];

/// Whether a case's entries run past the size.
///
/// # Arguments
///
/// * `hex` - The case's bytes, as hex.
///
/// # Returns
///
/// True for the three longer cases.
fn longer(hex: &str) -> bool {
    matches!(hex, "02bbcc" | "1802bbcc" | "02bbcc7e")
}

/// Gives the line each case prints under `runtime-error`: its values,
/// absent ones as `-`, and the bytes encoding gives, as hex; or, where
/// decoding and encoding fail, the kind of each failure.
///
/// # Returns
///
/// The lines, in the order of [`CASES`].
fn want() -> Vec<String> {
    CASES
        .iter()
        .map(|(_, hex, values)| {
            if longer(hex) {
                return "BadSize BadSize".to_string();
            }
            format!("{} {hex}", shown(values))
        })
        .collect()
}

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    mission_text("size-overrun.xtce")
}

/// Decodes a case's bytes with a generated Rust packet type, checking
/// that a packet decoded is the case's value, and gives the line
/// [`support::rust_line`] prints, as [`want`] does.
///
/// # Arguments
///
/// * `hex`    - The bytes, as hex.
/// * `value`  - The packet the case's values make.
/// * `values` - Gives a decoded packet's values.
///
/// # Returns
///
/// The line.
///
/// # Panics
///
/// If a packet decoded isn't the case's value.
fn rust_line<P: Packet + PartialEq + std::fmt::Debug>(
    hex: &str,
    value: &P,
    values: impl Fn(&P) -> Vec<Option<u8>>,
) -> String {
    if let Ok(p) = P::decode(&unhex(hex)) {
        assert_eq!(&p, value, "{hex}");
    }
    support::rust_line(hex, value, values)
}

/// Gives each case's line in one generated Rust module, as
/// [`rust_line`] prints it.
macro_rules! rust_lines {
    ($m:ident) => {
        CASES
            .iter()
            .map(|(name, hex, v)| match *name {
                "Fixed" => rust_line(
                    hex,
                    &$m::Fixed {
                        flag: v[0].unwrap(),
                        b: v[1],
                        c: v[2],
                    },
                    |p| vec![Some(p.flag), p.b, p.c],
                ),
                "Given" => rust_line(
                    hex,
                    &$m::Given {
                        size: v[0].unwrap(),
                        g_flag: v[1].unwrap(),
                        gb: v[2],
                        gc: v[3],
                    },
                    |p| vec![Some(p.size), Some(p.g_flag), p.gb, p.gc],
                ),
                _ => rust_line(
                    hex,
                    &$m::Holder {
                        flag: v[0].unwrap(),
                        b: v[1],
                        c: v[2],
                        tail: v[3].unwrap(),
                    },
                    |p| vec![Some(p.flag), p.b, p.c, Some(p.tail)],
                ),
            })
            .collect::<Vec<_>>()
    };
}

#[test]
fn reject_refuses_each_container_whose_entries_may_run_past_its_size() {
    let got = match try_compile_with(&[&doc()], &Options::current(OTHERS)) {
        Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("read under size-overrun:reject"),
    };
    for part in [
        "container /Over/Fixed: its entries may take up to 24 bits, and its \
         SizeInBits is 16",
        "container /Over/Given: its entries may take up to 32 bits, and its \
         SizeInBits, from 'Size', may be as little as 0",
        "container /Over/Holder: container /Over/Fixed: its entries may take \
         up to 24 bits, and its SizeInBits is 16",
        "(incomplete 36)",
        "--resolve-open size-overrun:reject rejects it",
        "its other resolution, runtime-error",
        "size-overrun:tcsxtce-0",
    ] {
        assert!(got.contains(part), "{part:?} not in {got}");
    }
}

#[test]
fn the_pin_of_tcsxtce_0_reads_the_mission_as_runtime_error() {
    let flags = "unused-bits:unchecked,size-overrun:tcsxtce-0";
    let r = Resolutions::parse(flags.split(',')).unwrap();
    assert_eq!(r.get("size-overrun"), "runtime-error");
}

#[test]
fn the_generated_rust_follows_runtime_error() {
    assert_eq!(rust_lines!(runtime), want());
}

/// Each container's Python field names, in the order of [`NAMES`], for
/// [`PY_CASES`].
const FIELDS: &str = r#"FIELDS = {"Fixed": ("flag", "b", "c"),
          "Given": ("size", "g_flag", "gb", "gc"),
          "Holder": ("flag", "b", "c", "tail")}
"#;

#[test]
fn the_generated_python_follows_runtime_error() {
    let m = compile_with(&[&doc()], &Options::current(RUNTIME));
    let code = python::emit(&m, "size-overrun.xtce").unwrap();
    let rows = CASES.iter().map(|(name, hex, v)| (*name, *hex, *v));
    let script = format!("{FIELDS}{}{PY_CASES}", python_cases(rows));
    let Some(out) = run_python(&code, &script) else {
        return;
    };
    assert_eq!(out.lines().collect::<Vec<_>>(), want());
}

/// The C program: for each case, decodes its bytes and encodes the value
/// it gives, printing as [`want`] does. [`C_BYTES`] and [`C_OPT`] are put
/// before it.
const C_MAIN: &str = r#"

static const char *kind(const xtce_pk_error *e)
{
	return e->code == XTCE_PK_BAD_SIZE ? "BadSize" : "other";
}

static void fixed(const uint8_t *in, size_t n, const sat_Fixed *v)
{
	sat_Fixed p;
	uint8_t buf[8];
	size_t len = 0;
	xtce_pk_error e;
	if (sat_Fixed_decode(&p, in, n, &e) != 0) {
		printf("%s", kind(&e));
	} else {
		printf("%u", (unsigned)p.flag);
		opt(p.has_b, p.b);
		opt(p.has_c, p.c);
	}
	printf(" ");
	if (sat_Fixed_encode(v, buf, sizeof buf, &len, &e) != 0)
		printf("%s\n", kind(&e));
	else
		bytes(buf, len);
}

static void given(const uint8_t *in, size_t n, const sat_Given *v)
{
	sat_Given p;
	uint8_t buf[8];
	size_t len = 0;
	xtce_pk_error e;
	if (sat_Given_decode(&p, in, n, &e) != 0) {
		printf("%s", kind(&e));
	} else {
		printf("%u %u", (unsigned)p.size, (unsigned)p.g_flag);
		opt(p.has_gb, p.gb);
		opt(p.has_gc, p.gc);
	}
	printf(" ");
	if (sat_Given_encode(v, buf, sizeof buf, &len, &e) != 0)
		printf("%s\n", kind(&e));
	else
		bytes(buf, len);
}

static void holder(const uint8_t *in, size_t n, const sat_Holder *v)
{
	sat_Holder p;
	uint8_t buf[8];
	size_t len = 0;
	xtce_pk_error e;
	if (sat_Holder_decode(&p, in, n, &e) != 0) {
		printf("%s", kind(&e));
	} else {
		printf("%u", (unsigned)p.flag);
		opt(p.has_b, p.b);
		opt(p.has_c, p.c);
		printf(" %u", (unsigned)p.tail);
	}
	printf(" ");
	if (sat_Holder_encode(v, buf, sizeof buf, &len, &e) != 0)
		printf("%s\n", kind(&e));
	else
		bytes(buf, len);
}

int main(void)
{
	static const uint8_t f0[] = {0x00, 0x00};
	static const uint8_t f1[] = {0x01, 0xbb};
	static const uint8_t f2[] = {0x02, 0xbb, 0xcc};
	static const uint8_t g0[] = {0x18, 0x00, 0x00};
	static const uint8_t g1[] = {0x18, 0x01, 0xbb};
	static const uint8_t g2[] = {0x18, 0x02, 0xbb, 0xcc};
	static const uint8_t h0[] = {0x00, 0x00, 0x7e};
	static const uint8_t h1[] = {0x01, 0xbb, 0x7e};
	static const uint8_t h2[] = {0x02, 0xbb, 0xcc, 0x7e};
	sat_Fixed vf0 = {0, false, 0, false, 0};
	sat_Fixed vf1 = {1, true, 0xbb, false, 0};
	sat_Fixed vf2 = {2, true, 0xbb, true, 0xcc};
	sat_Given vg0 = {24, 0, false, 0, false, 0};
	sat_Given vg1 = {24, 1, true, 0xbb, false, 0};
	sat_Given vg2 = {24, 2, true, 0xbb, true, 0xcc};
	sat_Holder vh0 = {0, false, 0, false, 0, 0x7e};
	sat_Holder vh1 = {1, true, 0xbb, false, 0, 0x7e};
	sat_Holder vh2 = {2, true, 0xbb, true, 0xcc, 0x7e};
	fixed(f0, sizeof f0, &vf0);
	fixed(f1, sizeof f1, &vf1);
	fixed(f2, sizeof f2, &vf2);
	given(g0, sizeof g0, &vg0);
	given(g1, sizeof g1, &vg1);
	given(g2, sizeof g2, &vg2);
	holder(h0, sizeof h0, &vh0);
	holder(h1, sizeof h1, &vh1);
	holder(h2, sizeof h2, &vh2);
	return 0;
}
"#;

#[test]
fn the_generated_c_follows_runtime_error() {
    let m = compile_with(&[&doc()], &Options::current(RUNTIME));
    let code = c::emit(&m, "size-overrun.xtce", Some("sat_")).unwrap();
    let Some(out) = run_c(&code, &format!("{C_BYTES}{C_OPT}{C_MAIN}")) else {
        return;
    };
    assert_eq!(out.lines().collect::<Vec<_>>(), want());
}

#[test]
fn the_run_time_codec_follows_runtime_error() {
    let r = Resolutions::parse(RUNTIME.split(',')).unwrap();
    let m = dynxtce::Mission::read_from_with(
        [("size-overrun.xtce", doc().as_bytes())],
        &r,
    )
    .unwrap();
    let got: Vec<String> = CASES
        .iter()
        .map(|(name, hex, values)| {
            let names = NAMES.iter().find(|(n, _)| n == name).unwrap().1;
            codec_line(&m, &format!("/Over/{name}"), names, hex, values)
        })
        .collect();
    assert_eq!(got, want());
}

/// A one-container document: a 16-bit container, with a BinaryEncoding
/// whose SizeInBits is 16, holding the entries given.
///
/// # Arguments
///
/// * `entries` - The EntryList's entries.
///
/// # Returns
///
/// The document.
fn one(entries: &str) -> String {
    format!(
        r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
    name="One">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="Flag" parameterTypeRef="U8"/>
      <Parameter name="B" parameterTypeRef="U8"/>
      <Parameter name="C" parameterTypeRef="U8"/>
      <Parameter name="End" parameterTypeRef="U8"/>
    </ParameterSet>
    <ContainerSet>
      <SequenceContainer name="Box">
        <BinaryEncoding>
          <SizeInBits>
            <FixedValue>16</FixedValue>
          </SizeInBits>
        </BinaryEncoding>
        <EntryList>
{entries}
        </EntryList>
      </SequenceContainer>
    </ContainerSet>
  </TelemetryMetaData>
</SpaceSystem>
"#
    )
}

/// Three bytes of entries, always past the size of 16 bits (D1).
const ALWAYS: &str = r#"          <ParameterRefEntry parameterRef="Flag"/>
          <ParameterRefEntry parameterRef="B"/>
          <ParameterRefEntry parameterRef="C"/>"#;

/// Entries that may run past the size, then End, located at the
/// container's end.
const FROM_END: &str = r#"          <ParameterRefEntry parameterRef="Flag"/>
          <ParameterRefEntry parameterRef="B">
            <IncludeCondition>
              <Comparison parameterRef="Flag" value="1"
                  comparisonOperator="&gt;="/>
            </IncludeCondition>
          </ParameterRefEntry>
          <ParameterRefEntry parameterRef="C">
            <IncludeCondition>
              <Comparison parameterRef="Flag" value="2"
                  comparisonOperator="&gt;="/>
            </IncludeCondition>
          </ParameterRefEntry>
          <ParameterRefEntry parameterRef="End">
            <LocationInContainerInBits referenceLocation="containerEnd">
              <FixedValue>0</FixedValue>
            </LocationInContainerInBits>
          </ParameterRefEntry>"#;

/// Compiles a document under readings and gives the refusal.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - The readings.
///
/// # Returns
///
/// The refusal's text.
///
/// # Panics
///
/// If it compiles, or fails otherwise.
fn refused(text: &str, flags: &'static str) -> String {
    match try_compile_with(&[text], &Options::current(flags)) {
        Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{flags}: {}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("read under {flags}"),
    }
}

#[test]
fn entries_always_past_a_fixed_size_are_refused_under_every_reading() {
    let text = one(ALWAYS);
    let what = "container /One/Box: its entries take 24 bits in every \
                packet, and its SizeInBits is 16";
    // Under reject no reading is offered: runtime-error, the pin's,
    // refuses it too.
    let got = refused(&text, "size-overrun:reject");
    assert!(got.contains(what), "{got}");
    assert!(got.contains("tcs-xtce has no reading of it"), "{got}");
    assert!(got.contains("change the document"), "{got}");
    assert!(!got.contains("runtime-error"), "{got}");
    assert!(!got.contains("tcsxtce-0"), "{got}");
    let got = refused(&text, "size-overrun:runtime-error");
    assert!(got.contains(what), "{got}");
    assert!(
        got.contains(
            "--resolve-open size-overrun:runtime-error fails every such \
             packet, and so refuses it: change the document, making the \
             size at least 24 bits or the entries fewer"
        ),
        "{got}"
    );
    // The run-time codec refuses it too.
    let r = Resolutions::parse(["size-overrun:runtime-error"]).unwrap();
    assert!(dynxtce::Mission::read_from_with(
        [("one.xtce", text.as_bytes())],
        &r
    )
    .is_err());
}

#[test]
fn entries_win_is_no_longer_a_reading() {
    // The user's decision Q-dp-1 (2026-12-31): SizeInBits is the number
    // of bits the container occupies, so no reading lets entries run
    // past it.
    let Err(e) = Resolutions::parse(["size-overrun:entries-win"]) else {
        panic!("entries-win was read");
    };
    let e = e.to_string();
    assert!(e.contains("entries-win"), "{e}");
}

#[test]
fn an_entry_from_the_end_is_placed_from_the_size_under_runtime_error() {
    // Under runtime-error the end is the size, and the document is read.
    compile_with(
        &[&one(FROM_END)],
        &Options::current(
            "unused-bits:unchecked,overlap:runtime-error,\
             size-overrun:runtime-error",
        ),
    );
}
