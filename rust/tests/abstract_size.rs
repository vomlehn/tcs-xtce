//! Tests of `--resolve-open inherited-size` (ambiguous 9) for an abstract
//! container with a BinaryEncoding/SizeInBits that a ContainerRefEntry
//! includes with the containers derived from it (contradictory 22), on
//! `tests/mission/abstract-size.xtce`. Under `inherit-literally` a
//! derived container taken without a size of its own has the abstract
//! container's, counting its own entries; under `not-inherited` it has
//! none; under both, a derived container's own size counts its own
//! entries, and where none of them is taken the abstract container is
//! included alone, padded to its size. Each case is decoded and encoded
//! in the generated Rust, which the Makefile generates, and in the
//! generated C and Python and the run-time codec, made here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with `inherited-size:inherit-literally`.
#[path = "mission/abstract_size_literal.rs"]
mod literal;

/// The mission's Rust, generated with `inherited-size:not-inherited`.
#[path = "mission/abstract_size_not.rs"]
mod not_inherited;

use support::{run_c, run_python, top, unhex};
use tcs_xtce::emit::{c, python};
use tcsxtce::packet::Packet;
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{self, Datum, Resolutions};
use tcsxtce_parse::model::Error;
use tcsxtce_parse::setting::Spelling;
use xtce::{compile_with, try_compile_with, Options};

/// The reading of the other issue the mission reaches: padding must be
/// zero (undefined 6).
const OTHERS: &str = "unused-bits:must-be-zero";

/// [`OTHERS`], with `inherited-size:inherit-literally`.
const LITERAL: &str = "unused-bits:must-be-zero,\
                       inherited-size:inherit-literally";

/// [`OTHERS`], with `inherited-size:not-inherited`.
const NOT_INHERITED: &str = "unused-bits:must-be-zero,\
                             inherited-size:not-inherited";

/// One case: the bytes decoded, as hex, the values encoded, in the order
/// of [`NAMES`], an absent one `None`, and the line expected: the values
/// decoded, absent ones as `-`, and the bytes encoding gives, as hex, or,
/// where either fails, the kind of failure.
type Case = (&'static str, [Option<u8>; 6], &'static str);

/// The cases under `inherit-literally`.
const LITERAL_CASES: [Case; 6] = [
    // k is 1: BodyA, taken, has Body's 32 bits, counting its own a, from
    // where its entries start after k: 24 bits of padding before tail.
    (
        "00010a0000000c",
        [Some(0), Some(1), Some(10), None, None, Some(12)],
        "0 1 10 - - 12 00010a0000000c",
    ),
    // BodyA's padding isn't zero.
    (
        "00010a0007000c",
        [Some(0), Some(1), Some(10), None, None, Some(12)],
        "Unused 00010a0000000c",
    ),
    // k is 2: BodyB's own 24 bits, counting b and c: 8 bits of padding.
    (
        "00020b0d000c",
        [Some(0), Some(2), None, Some(11), Some(13), Some(12)],
        "0 2 - 11 13 12 00020b0d000c",
    ),
    // k is 3: none is taken, and Body alone is its 32 bits, k and 24
    // bits of padding.
    (
        "00030000000c",
        [Some(0), Some(3), None, None, None, Some(12)],
        "0 3 - - - 12 00030000000c",
    ),
    // Body's padding, where none is taken, isn't zero.
    (
        "00030700000c",
        [Some(0), Some(3), None, None, None, Some(12)],
        "Unused 00030000000c",
    ),
    // A value given for BodyA, which k leaves out.
    (
        "00030000000c",
        [Some(0), Some(3), Some(10), None, None, Some(12)],
        "0 3 - - - 12 Excluded",
    ),
];

/// The cases under `not-inherited`.
const NOT_INHERITED_CASES: [Case; 4] = [
    // k is 1: BodyA has no size, and tail follows a.
    (
        "00010a0c",
        [Some(0), Some(1), Some(10), None, None, Some(12)],
        "0 1 10 - - 12 00010a0c",
    ),
    // k is 2: BodyB's own 24 bits, as under inherit-literally.
    (
        "00020b0d000c",
        [Some(0), Some(2), None, Some(11), Some(13), Some(12)],
        "0 2 - 11 13 12 00020b0d000c",
    ),
    // k is 3: none is taken, and Body alone is its 32 bits.
    (
        "00030000000c",
        [Some(0), Some(3), None, None, None, Some(12)],
        "0 3 - - - 12 00030000000c",
    ),
    // Body's padding, where none is taken, isn't zero.
    (
        "00030700000c",
        [Some(0), Some(3), None, None, None, Some(12)],
        "Unused 00030000000c",
    ),
];

/// Outer's entries, in the order [`Case`] gives their values.
const NAMES: [&str; 6] = ["h", "k", "a", "b", "c", "tail"];

/// The lines some cases should print.
///
/// # Arguments
///
/// * `cases` - The cases.
///
/// # Returns
///
/// Each case's line, in their order.
fn want(cases: &[Case]) -> Vec<&'static str> {
    cases.iter().map(|c| c.2).collect()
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

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/abstract-size.xtce"))
        .unwrap()
}

#[test]
fn reject_refuses_the_abstract_containers_size() {
    // Body's size, which BodyA inherits: refused by default, naming the
    // readings that read it.
    let got = match try_compile_with(&[&doc()], &Options::current(OTHERS)) {
        Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("read under inherited-size:reject"),
    };
    for part in [
        "abstract container /Demo/Body has a SizeInBits",
        "(ambiguous 9)",
        "--resolve-open inherited-size:reject rejects it",
    ] {
        assert!(got.contains(part), "{part:?} not in {got}");
    }
}

#[test]
fn whole_packet_refuses_a_size_beside_the_abstract_containers() {
    // BodyB's own size beside Body's, which whole-packet reads as the
    // size of the whole included container: refused, naming the readings
    // that read both.
    let flags = "unused-bits:must-be-zero,inherited-size:whole-packet";
    let got = match try_compile_with(&[&doc()], &Options::current(flags)) {
        Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("read under inherited-size:whole-packet"),
    };
    for part in [
        "container /Demo/BodyB, derived from abstract container \
         /Demo/Body that it includes, has a SizeInBits",
        "give the size to one of them only",
        "inherit-literally or not-inherited",
    ] {
        assert!(got.contains(part), "{part:?} not in {got}");
    }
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
fn rust_line<P: Packet>(
    hex: &str,
    value: &P,
    values: impl Fn(&P) -> Vec<Option<u8>>,
) -> String {
    let decoded = match P::decode(&unhex(hex)) {
        Ok(p) => shown(&values(&p)),
        Err(e) => e.kind().to_string(),
    };
    let encoded = match value.to_bytes() {
        Ok(b) => hex_of(&b),
        Err(e) => e.kind().to_string(),
    };
    format!("{decoded} {encoded}")
}

#[test]
fn the_generated_rust_follows_inherit_literally() {
    use literal::Outer;
    let got: Vec<String> = LITERAL_CASES
        .iter()
        .map(|(hex, v, _)| {
            rust_line(
                hex,
                &Outer {
                    h: v[0].unwrap(),
                    k: v[1].unwrap(),
                    a: v[2],
                    b: v[3],
                    c: v[4],
                    tail: v[5].unwrap(),
                },
                |p| vec![Some(p.h), Some(p.k), p.a, p.b, p.c, Some(p.tail)],
            )
        })
        .collect();
    assert_eq!(got, want(&LITERAL_CASES));
}

#[test]
fn the_generated_rust_follows_not_inherited() {
    use not_inherited::Outer;
    let got: Vec<String> = NOT_INHERITED_CASES
        .iter()
        .map(|(hex, v, _)| {
            rust_line(
                hex,
                &Outer {
                    h: v[0].unwrap(),
                    k: v[1].unwrap(),
                    a: v[2],
                    b: v[3],
                    c: v[4],
                    tail: v[5].unwrap(),
                },
                |p| vec![Some(p.h), Some(p.k), p.a, p.b, p.c, Some(p.tail)],
            )
        })
        .collect();
    assert_eq!(got, want(&NOT_INHERITED_CASES));
}

/// The Python that decodes each case and encodes the value it gives,
/// printing as [`want`] does. `CASES` is put before it.
const SCRIPT: &str = r#"import sat
from tcsxtce import packet as pk
FIELDS = ("h", "k", "a", "b", "c", "tail")
for hexs, values in CASES:
    try:
        p = sat.Outer.decode(bytes.fromhex(hexs))
        got = [getattr(p, f) for f in FIELDS]
        decoded = " ".join("-" if v is None else str(v) for v in got)
    except pk.PacketError as e:
        decoded = e.kind
    try:
        encoded = sat.Outer(**dict(zip(FIELDS, values))).to_bytes().hex()
    except pk.PacketError as e:
        encoded = e.kind
    print(decoded, encoded)
"#;

/// Writes some cases as a Python list of (hex, values).
///
/// # Arguments
///
/// * `cases` - The cases.
///
/// # Returns
///
/// The assignment to `CASES`.
fn python_cases(cases: &[Case]) -> String {
    let rows: Vec<String> = cases
        .iter()
        .map(|(hex, values, _)| {
            let v: Vec<String> = values
                .iter()
                .map(|v| v.map_or("None".to_string(), |v| v.to_string()))
                .collect();
            format!("({hex:?}, [{}])", v.join(", "))
        })
        .collect();
    format!("CASES = [{}]\n", rows.join(", "))
}

/// Runs some cases in the Python generated under some readings.
///
/// # Arguments
///
/// * `flags` - The readings.
/// * `cases` - The cases.
fn python_follows(flags: &'static str, cases: &[Case]) {
    let m = compile_with(&[&doc()], &Options::current(flags));
    let code = python::emit(&m, "abstract-size.xtce").unwrap();
    let script = format!("{}{SCRIPT}", python_cases(cases));
    let Some(out) = run_python(&code, &script) else {
        return;
    };
    assert_eq!(out.lines().collect::<Vec<_>>(), want(cases), "{flags}");
}

#[test]
fn the_generated_python_follows_inherit_literally() {
    python_follows(LITERAL, &LITERAL_CASES);
}

#[test]
fn the_generated_python_follows_not_inherited() {
    python_follows(NOT_INHERITED, &NOT_INHERITED_CASES);
}

/// The C program: for each case of `CASES`, put before it, decodes its
/// bytes and encodes the value it gives, printing as [`want`] does.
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
	switch (e->code) {
	case XTCE_PK_BAD_SIZE:
		return "BadSize";
	case XTCE_PK_EXCLUDED:
		return "Excluded";
	case XTCE_PK_UNUSED:
		return "Unused";
	default:
		return "other";
	}
}

static void opt(bool has, unsigned v)
{
	if (has)
		printf(" %u", v);
	else
		printf(" -");
}

static void outer(const char *hex, const sat_Outer *v)
{
	uint8_t in[16], buf[16];
	size_t n = 0, len = 0;
	unsigned x;
	sat_Outer p;
	xtce_pk_error e;
	while (sscanf(hex + 2 * n, "%2x", &x) == 1)
		in[n++] = (uint8_t)x;
	if (sat_Outer_decode(&p, in, n, &e) != 0) {
		printf("%s", kind(&e));
	} else {
		printf("%u %u", (unsigned)p.h, (unsigned)p.k);
		opt(p.has_a, p.a);
		opt(p.has_b, p.b);
		opt(p.has_c, p.c);
		printf(" %u", (unsigned)p.tail);
	}
	printf(" ");
	if (sat_Outer_encode(v, buf, sizeof buf, &len, &e) != 0)
		printf("%s\n", kind(&e));
	else
		bytes(buf, len);
}

int main(void)
{
	size_t i;
	for (i = 0; i < sizeof CASES / sizeof CASES[0]; i++)
		outer(CASES[i].hex, &CASES[i].v);
	return 0;
}
"#;

/// Writes some cases as a C array `CASES` of their bytes, as hex, and
/// the values to encode.
///
/// # Arguments
///
/// * `cases` - The cases.
///
/// # Returns
///
/// The array's definition.
fn c_cases(cases: &[Case]) -> String {
    let opt = |v: Option<u8>| match v {
        Some(v) => format!("true, {v}"),
        None => "false, 0".to_string(),
    };
    let rows: Vec<String> = cases
        .iter()
        .map(|(hex, v, _)| {
            format!(
                "\t{{\"{hex}\", {{{}, {}, {}, {}, {}, {}}}}},\n",
                v[0].unwrap(),
                v[1].unwrap(),
                opt(v[2]),
                opt(v[3]),
                opt(v[4]),
                v[5].unwrap()
            )
        })
        .collect();
    format!(
        "static const struct {{\n\tconst char *hex;\n\tsat_Outer v;\n}} \
         CASES[] = {{\n{}}};\n",
        rows.concat()
    )
}

/// Runs some cases in the C generated under some readings.
///
/// # Arguments
///
/// * `flags` - The readings.
/// * `cases` - The cases.
fn c_follows(flags: &'static str, cases: &[Case]) {
    let m = compile_with(&[&doc()], &Options::current(flags));
    let code = c::emit(&m, "abstract-size.xtce", Some("sat_")).unwrap();
    let main = format!("{}{C_MAIN}", c_cases(cases));
    let Some(out) = run_c(&code, &main) else {
        return;
    };
    assert_eq!(out.lines().collect::<Vec<_>>(), want(cases), "{flags}");
}

#[test]
fn the_generated_c_follows_inherit_literally() {
    c_follows(LITERAL, &LITERAL_CASES);
}

#[test]
fn the_generated_c_follows_not_inherited() {
    c_follows(NOT_INHERITED, &NOT_INHERITED_CASES);
}

/// Decodes a case's bytes with the run-time codec and encodes the values
/// it gives, printing as [`want`] does.
///
/// # Arguments
///
/// * `m`      - The mission.
/// * `hex`    - The bytes, as hex.
/// * `values` - The case's values, in the order of [`NAMES`].
///
/// # Returns
///
/// The line.
fn codec_line(
    m: &dynxtce::Mission,
    hex: &str,
    values: &[Option<u8>],
) -> String {
    let node = m.container(m.top(), "/Demo/Outer").unwrap();
    let mut scratch = m.scratch();
    let decoded = match m.unpack(node, &unhex(hex), &mut scratch) {
        Ok(_) => {
            let mut store = m.store();
            store.commit(&scratch).unwrap();
            let got: Vec<Option<u8>> = NAMES
                .iter()
                .map(|n| match store.get(m.entry(node, n).unwrap()) {
                    Some(Datum::Int(v)) => Some(u8::try_from(v).unwrap()),
                    None => None,
                    Some(d) => panic!("{n} is {d:?}"),
                })
                .collect();
            shown(&got)
        }
        Err(dynxtce::RunError::Packet(e)) => e.kind().to_string(),
        Err(e) => panic!("{hex}: {e}"),
    };
    let mut store = m.store();
    for (n, v) in NAMES.iter().zip(values) {
        if let Some(v) = v {
            let slot = m.entry(node, n).unwrap();
            store.set(slot, Datum::Int(i128::from(*v))).unwrap();
        }
    }
    let mut out = Buffer::with_capacity(16);
    let encoded = match m.pack(node, &store, &mut out) {
        Ok(b) => hex_of(b),
        Err(dynxtce::RunError::Packet(e)) => e.kind().to_string(),
        Err(e) => panic!("{hex}: {e}"),
    };
    format!("{decoded} {encoded}")
}

/// Runs some cases in the run-time codec under some readings.
///
/// # Arguments
///
/// * `flags` - The readings.
/// * `cases` - The cases.
fn codec_follows(flags: &str, cases: &[Case]) {
    let r = Resolutions::parse(flags.split(',')).unwrap();
    let m = dynxtce::Mission::read_from_with(
        [("abstract-size.xtce", doc().as_bytes())],
        &r,
    )
    .unwrap();
    let got: Vec<String> = cases
        .iter()
        .map(|(hex, values, _)| codec_line(&m, hex, values))
        .collect();
    assert_eq!(got, want(cases), "{flags}");
}

#[test]
fn the_run_time_codec_follows_inherit_literally() {
    codec_follows(LITERAL, &LITERAL_CASES);
}

#[test]
fn the_run_time_codec_follows_not_inherited() {
    codec_follows(NOT_INHERITED, &NOT_INHERITED_CASES);
}
