//! Tests of `--resolve-open size-overrun` (incomplete 36): containers
//! whose entries may take more bits than their BinaryEncoding/SizeInBits,
//! on `tests/mission/size-overrun.xtce`, as the user decided it in
//! Q-178-1 (2026-12-30). Under `reject`, the default, such a container is
//! refused; under `runtime-error`, decoding and encoding fail with
//! BadSize in a packet whose entries run past the size; under
//! `entries-win`, the size is the least the container takes. Entries that
//! take fewer bits than the size are padded under both. Each of Fixed (a
//! fixed size), Given (a size a value gives) and Holder (which includes
//! Fixed) is tried with entries shorter than, as long as and longer than
//! the size, decoding and encoding, in the generated Rust, which the
//! Makefile generates, and in the generated C and Python and the run-time
//! codec, made here. Small documents written here try the refusals: the
//! entries that run past a fixed size in every packet (D1), and an entry
//! located from the container's end under `entries-win` (E1).

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with `size-overrun:runtime-error`.
#[path = "mission/size_overrun_runtime.rs"]
mod runtime;

/// The mission's Rust, generated with `size-overrun:entries-win`.
#[path = "mission/size_overrun_entries.rs"]
mod entries;

use support::{run_c, run_python, top};
use tcs_xtce::emit::{c, python};
use tcsxtce::packet::Packet;
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{self, Datum, Resolutions};
use tcsxtce_parse::model::Error;
use tcsxtce_parse::setting::Spelling;
use xtce::{compile_with, try_compile_with, Options};

/// The reading of the other issue the mission reaches: the padding up to
/// a size goes unchecked (undefined 6).
const OTHERS: &str = "unused-bits:unchecked";

/// The readings tried, each with [`OTHERS`].
const RUNTIME: &str = "unused-bits:unchecked,size-overrun:runtime-error";

/// The reading that makes the size the least the container takes.
const ENTRIES: &str = "unused-bits:unchecked,size-overrun:entries-win";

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
    // Fixed past its size, then Tail, after it under entries-win.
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

/// Gives the line each case prints under a reading: its values, absent
/// ones as `-`, and the bytes encoding gives, as hex; or, where decoding
/// and encoding fail, the kind of each failure.
///
/// # Arguments
///
/// * `entries_win` - Whether the reading is `entries-win`, rather than
///                   `runtime-error`.
///
/// # Returns
///
/// The lines, in the order of [`CASES`].
fn want(entries_win: bool) -> Vec<String> {
    CASES
        .iter()
        .map(|(_, hex, values)| {
            if longer(hex) && !entries_win {
                return "BadSize BadSize".to_string();
            }
            format!("{} {hex}", shown(values))
        })
        .collect()
}

/// Shows values as the tests print them.
///
/// # Arguments
///
/// * `values` - The values, each absent one `None`.
///
/// # Returns
///
/// Them, separated by spaces, absent ones as `-`.
fn shown(values: &[Option<u8>]) -> String {
    values
        .iter()
        .map(|v| v.map_or("-".to_string(), |v| v.to_string()))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/size-overrun.xtce"))
        .unwrap()
}

/// Decodes a case's bytes with a generated Rust packet type and encodes
/// the value the case gives, printing as [`want`] does.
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
fn rust_line<P: Packet + PartialEq + std::fmt::Debug>(
    hex: &str,
    value: &P,
    values: impl Fn(&P) -> Vec<Option<u8>>,
) -> String {
    let bytes = hex_bytes(hex);
    let decoded = match P::decode(&bytes) {
        Ok(p) => {
            assert_eq!(&p, value, "{hex}");
            shown(&values(&p))
        }
        Err(e) => e.kind().to_string(),
    };
    let encoded = match value.to_bytes() {
        Ok(b) => hex_of(&b),
        Err(e) => e.kind().to_string(),
    };
    format!("{decoded} {encoded}")
}

/// Turns hex into bytes.
///
/// # Arguments
///
/// * `hex` - Pairs of hex digits.
///
/// # Returns
///
/// The bytes.
fn hex_bytes(hex: &str) -> Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect()
}

/// Turns bytes into hex.
///
/// # Arguments
///
/// * `b` - The bytes.
///
/// # Returns
///
/// Two lower-case hex digits for each.
fn hex_of(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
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
        "one of its other resolutions, runtime-error, entries-win",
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
fn the_generated_rust_follows_each_reading() {
    assert_eq!(rust_lines!(runtime), want(false));
    assert_eq!(rust_lines!(entries), want(true));
}

/// The Python that decodes each case and encodes the value it gives,
/// printing as [`want`] does. `CASES` is put before it.
const SCRIPT: &str = r#"import sat
from tcsxtce import packet as pk
FIELDS = {"Fixed": ("flag", "b", "c"),
          "Given": ("size", "g_flag", "gb", "gc"),
          "Holder": ("flag", "b", "c", "tail")}
for name, hexs, values in CASES:
    cls = getattr(sat, name)
    fields = FIELDS[name]
    try:
        p = cls.decode(bytes.fromhex(hexs))
        got = [getattr(p, f) for f in fields]
        decoded = " ".join("-" if v is None else str(v) for v in got)
    except pk.PacketError as e:
        decoded = e.kind
    try:
        encoded = cls(**dict(zip(fields, values))).to_bytes().hex()
    except pk.PacketError as e:
        encoded = e.kind
    print(decoded, encoded)
"#;

/// Writes [`CASES`] as a Python list of (container, hex, values).
///
/// # Returns
///
/// The assignment to `CASES`.
fn python_cases() -> String {
    let rows: Vec<String> = CASES
        .iter()
        .map(|(name, hex, values)| {
            let v: Vec<String> = values
                .iter()
                .map(|v| v.map_or("None".to_string(), |v| v.to_string()))
                .collect();
            format!("({name:?}, {hex:?}, [{}])", v.join(", "))
        })
        .collect();
    format!("CASES = [{}]\n", rows.join(", "))
}

#[test]
fn the_generated_python_follows_each_reading() {
    for (flags, entries_win) in [(RUNTIME, false), (ENTRIES, true)] {
        let m = compile_with(&[&doc()], &Options::current(flags));
        let code = python::emit(&m, "size-overrun.xtce").unwrap();
        let script = format!("{}{SCRIPT}", python_cases());
        let Some(out) = run_python(&code, &script) else {
            return;
        };
        assert_eq!(
            out.lines().collect::<Vec<_>>(),
            want(entries_win),
            "{flags}"
        );
    }
}

/// The C program: for each case, decodes its bytes and encodes the value
/// it gives, printing as [`want`] does.
const C_MAIN: &str = r#"
static void bytes(const uint8_t *buf, size_t len)
{
	size_t i;
	for (i = 0; i < len; i++)
		printf("%02x", (unsigned)buf[i]);
	printf("\n");
}

static const char *kind(const xtce_pk_error *e)
{
	return e->code == XTCE_PK_BAD_SIZE ? "BadSize" : "other";
}

static void opt(bool has, unsigned v)
{
	if (has)
		printf(" %u", v);
	else
		printf(" -");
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
fn the_generated_c_follows_each_reading() {
    for (flags, entries_win) in [(RUNTIME, false), (ENTRIES, true)] {
        let m = compile_with(&[&doc()], &Options::current(flags));
        let code = c::emit(&m, "size-overrun.xtce", Some("sat_")).unwrap();
        let Some(out) = run_c(&code, C_MAIN) else {
            return;
        };
        assert_eq!(
            out.lines().collect::<Vec<_>>(),
            want(entries_win),
            "{flags}"
        );
    }
}

/// Decodes a case's bytes with the run-time codec and encodes the values
/// it gives, printing as [`want`] does.
///
/// # Arguments
///
/// * `m`      - The mission.
/// * `name`   - The container's name.
/// * `hex`    - The bytes, as hex.
/// * `values` - The case's values, in the order of [`NAMES`].
///
/// # Returns
///
/// The line.
fn codec_line(
    m: &dynxtce::Mission,
    name: &str,
    hex: &str,
    values: &[Option<u8>],
) -> String {
    let node = m.container(m.top(), &format!("/Over/{name}")).unwrap();
    let names = NAMES.iter().find(|(n, _)| *n == name).unwrap().1;
    let mut scratch = m.scratch();
    let decoded = match m.unpack(node, &hex_bytes(hex), &mut scratch) {
        Ok(_) => {
            let mut store = m.store();
            store.commit(&scratch).unwrap();
            let got: Vec<Option<u8>> = names
                .iter()
                .map(|n| match store.get(m.entry(node, n).unwrap()) {
                    Some(Datum::Int(v)) => Some(u8::try_from(v).unwrap()),
                    None => None,
                    Some(d) => panic!("{name}: {n} is {d:?}"),
                })
                .collect();
            shown(&got)
        }
        Err(dynxtce::RunError::Packet(e)) => e.kind().to_string(),
        Err(e) => panic!("{name} {hex}: {e}"),
    };
    let mut store = m.store();
    for (n, v) in names.iter().zip(values) {
        if let Some(v) = v {
            let slot = m.entry(node, n).unwrap();
            store.set(slot, Datum::Int(i128::from(*v))).unwrap();
        }
    }
    let mut out = Buffer::with_capacity(16);
    let encoded = match m.pack(node, &store, &mut out) {
        Ok(b) => hex_of(b),
        Err(dynxtce::RunError::Packet(e)) => e.kind().to_string(),
        Err(e) => panic!("{name} {hex}: {e}"),
    };
    format!("{decoded} {encoded}")
}

#[test]
fn the_run_time_codec_follows_each_reading() {
    for (flags, entries_win) in [(RUNTIME, false), (ENTRIES, true)] {
        let r = Resolutions::parse(flags.split(',')).unwrap();
        let m = dynxtce::Mission::read_from_with(
            [("size-overrun.xtce", doc().as_bytes())],
            &r,
        )
        .unwrap();
        let got: Vec<String> = CASES
            .iter()
            .map(|(name, hex, values)| codec_line(&m, name, hex, values))
            .collect();
        assert_eq!(got, want(entries_win), "{flags}");
    }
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

/// Entries that may run past the size, then End, located 8 bits before
/// the container's end (E1).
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
fn entries_always_past_a_fixed_size_are_refused_but_by_entries_win() {
    let text = one(ALWAYS);
    let what = "container /One/Box: its entries take 24 bits in every \
                packet, and its SizeInBits is 16";
    // Under reject, only entries-win is offered: the pin's
    // runtime-error refuses it too.
    let got = refused(&text, "size-overrun:reject");
    assert!(got.contains(what), "{got}");
    assert!(
        got.contains("or give --resolve-open size-overrun:entries-win"),
        "{got}"
    );
    assert!(!got.contains("tcsxtce-0"), "{got}");
    let got = refused(&text, "size-overrun:runtime-error");
    assert!(got.contains(what), "{got}");
    assert!(
        got.contains(
            "--resolve-open size-overrun:runtime-error fails every such \
             packet, and so refuses it"
        ),
        "{got}"
    );
    assert!(
        got.contains("give --resolve-open size-overrun:entries-win"),
        "{got}"
    );
    // Under entries-win the container is its entries' 24 bits.
    let r = Resolutions::parse(["size-overrun:entries-win"]).unwrap();
    let m =
        dynxtce::Mission::read_from_with([("one.xtce", text.as_bytes())], &r)
            .unwrap();
    let node = m.container(m.top(), "/One/Box").unwrap();
    let mut scratch = m.scratch();
    m.unpack(node, &[1, 2, 3], &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let mut out = Buffer::with_capacity(8);
    assert_eq!(m.pack(node, &store, &mut out).unwrap(), &[1, 2, 3]);
}

#[test]
fn entries_win_refuses_an_entry_located_from_an_end_entries_may_move() {
    let text = one(FROM_END);
    let got = refused(
        &text,
        "unused-bits:unchecked,overlap:runtime-error,size-overrun:entries-win",
    );
    for part in [
        "container /One/Box: it has an entry located from its end \
         (referenceLocation=\"containerEnd\"), and its entries may take up \
         to 24 bits, while its SizeInBits is 16",
        "(incomplete 36)",
        "give --resolve-open size-overrun:runtime-error",
    ] {
        assert!(got.contains(part), "{part:?} not in {got}");
    }
    // Under runtime-error the end is the size, and the document is read.
    compile_with(
        &[&text],
        &Options::current(
            "unused-bits:unchecked,overlap:runtime-error,\
             size-overrun:runtime-error",
        ),
    );
}
