//! Tests of `--resolve-open union-size` (incomplete 41): under
//! `dynamic-match:overlay`, a matched derived container that gives its own
//! BinaryEncoding/SizeInBits, on `tests/mission/union-size.xtce`, as the
//! user decided it on 2026-12-30. Under `reject`, the default, the
//! mission is refused, naming `declared-size`. Under `declared-size`,
//! each match's extent is its own size, from the included container's
//! start, where it gives one, and how far its entries reach otherwise;
//! the overlay ends at the furthest. Its padding follows the overlay, so
//! it lies under no other match's fields: encoding doesn't refuse them
//! with BadOverlay and decoding doesn't check them as padding, while
//! padding past all the matches' entries must be zero under
//! `unused-bits:must-be-zero`. A size smaller than its container's
//! entries fails with BadSize. Each case is decoded and encoded in the
//! generated Rust, which the Makefile generates, and in the generated C
//! and Python and the run-time codec, made here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with `union-size:declared-size`.
#[path = "mission/union_size.rs"]
mod declared;

use support::{run_c, run_python, top};
use tcs_xtce::emit::{c, python};
use tcsxtce::packet::Packet;
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{self, Datum, Resolutions};
use tcsxtce_parse::model::Error;
use tcsxtce_parse::setting::Spelling;
use xtce::{compile_with, try_compile_with, Options};

/// The readings of the other issues the mission reaches: the overlay
/// (contradictory 22), a size from a value that may be less than the
/// entries (incomplete 36), and padding that must be zero (undefined 6).
const OTHERS: &str = "dynamic-match:overlay,size-overrun:runtime-error,\
                      unused-bits:must-be-zero";

/// [`OTHERS`], with `union-size:declared-size`.
const DECLARED: &str = "dynamic-match:overlay,size-overrun:runtime-error,\
                        unused-bits:must-be-zero,union-size:declared-size";

/// One case: its container, the bytes decoded, as hex, the values
/// encoded, in the order of [`NAMES`], an absent one `None`, and the line
/// expected: the values decoded, absent ones as `-`, and the bytes
/// encoding gives, as hex, or, where either fails, the kind of failure.
type Case = (&'static str, &'static str, [Option<u8>; 6], &'static str);

/// The cases.
const CASES: [Case; 7] = [
    // The question's packet: k is 1, so BodyA and BodyB both match; a
    // and b share a byte, c lies in BodyA's padding, and tail follows
    // BodyA's 32 bits.
    (
        "Outer",
        "00010a0b000c",
        [Some(0), Some(1), Some(10), Some(10), Some(11), Some(12)],
        "0 1 10 10 11 12 00010a0b000c",
    ),
    // Only BodyB matches: tail follows c.
    (
        "Outer",
        "00020a0b0c",
        [Some(0), Some(2), None, Some(10), Some(11), Some(12)],
        "0 2 - 10 11 12 00020a0b0c",
    ),
    // BodyA's padding past BodyB's entries isn't zero.
    (
        "Outer",
        "00010a0b070c",
        [Some(0), Some(1), Some(10), Some(10), Some(11), Some(12)],
        "Unused 00010a0b000c",
    ),
    // a and b, which share a byte, given different values to encode.
    (
        "Outer",
        "00010a0b000c",
        [Some(0), Some(1), Some(10), Some(11), Some(11), Some(12)],
        "0 1 10 10 11 12 BadOverlay",
    ),
    // GA's size, from n, is 32 bits: gc lies in its padding.
    (
        "Given",
        "2001aabb000c",
        [Some(32), Some(1), Some(170), Some(170), Some(187), Some(12)],
        "32 1 170 170 187 12 2001aabb000c",
    ),
    // GA's size is 16 bits, its entries' own: GB's 24 bits are the
    // furthest.
    (
        "Given",
        "1001aabb0c",
        [Some(16), Some(1), Some(170), Some(170), Some(187), Some(12)],
        "16 1 170 170 187 12 1001aabb0c",
    ),
    // GA's size is 8 bits, less than its entries' 16.
    (
        "Given",
        "0801aabb0c",
        [Some(8), Some(1), Some(170), Some(170), Some(187), Some(12)],
        "BadSize BadSize",
    ),
];

/// The entries of each container, in the order [`CASES`] gives their
/// values.
const NAMES: [(&str, [&str; 6]); 2] = [
    ("Outer", ["h", "k", "a", "b", "c", "tail"]),
    ("Given", ["n", "gk", "ga", "gb", "gc", "gtail"]),
];

/// The lines the cases should print.
///
/// # Returns
///
/// Each case's line, in the order of [`CASES`].
fn want() -> Vec<&'static str> {
    CASES.iter().map(|c| c.3).collect()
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

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/union-size.xtce"))
        .unwrap()
}

#[test]
fn reject_refuses_each_matched_container_with_its_own_size() {
    let got = match try_compile_with(&[&doc()], &Options::current(OTHERS)) {
        Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("read under union-size:reject"),
    };
    for part in [
        "container /Demo/BodyA: derived from abstract container /Demo/Body \
         that it includes, it has a BinaryEncoding with a SizeInBits",
        "container /Demo/GA: derived from abstract container /Demo/GBody",
        "(incomplete 41)",
        "--resolve-open union-size:reject rejects it",
        "give union-size its other resolution, declared-size",
    ] {
        assert!(got.contains(part), "{part:?} not in {got}");
    }
}

#[test]
fn first_takes_a_matched_container_size_whatever_union_size_says() {
    // Under dynamic-match:first, only one container is taken, and the
    // point isn't reached: union-size:reject refuses nothing.
    let flags = "dynamic-match:first,size-overrun:runtime-error,\
                 unused-bits:must-be-zero";
    compile_with(&[&doc()], &Options::current(flags));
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
    let decoded = match P::decode(&hex_bytes(hex)) {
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
fn the_generated_rust_follows_declared_size() {
    use declared::{Given, Outer};
    let got: Vec<String> = CASES
        .iter()
        .map(|(name, hex, v, _)| match *name {
            "Outer" => rust_line(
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
            ),
            _ => rust_line(
                hex,
                &Given {
                    n: v[0].unwrap(),
                    gk: v[1].unwrap(),
                    ga: v[2],
                    gb: v[3],
                    gc: v[4],
                    gtail: v[5].unwrap(),
                },
                |p| {
                    vec![Some(p.n), Some(p.gk), p.ga, p.gb, p.gc, Some(p.gtail)]
                },
            ),
        })
        .collect();
    assert_eq!(got, want());
}

/// The Python that decodes each case and encodes the value it gives,
/// printing as [`want`] does. `CASES` is put before it.
const SCRIPT: &str = r#"import sat
from tcsxtce import packet as pk
FIELDS = {"Outer": ("h", "k", "a", "b", "c", "tail"),
          "Given": ("n", "gk", "ga", "gb", "gc", "gtail")}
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
        .map(|(name, hex, values, _)| {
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
fn the_generated_python_follows_declared_size() {
    let m = compile_with(&[&doc()], &Options::current(DECLARED));
    let code = python::emit(&m, "union-size.xtce").unwrap();
    let script = format!("{}{SCRIPT}", python_cases());
    let Some(out) = run_python(&code, &script) else {
        return;
    };
    assert_eq!(out.lines().collect::<Vec<_>>(), want());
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
	switch (e->code) {
	case XTCE_PK_BAD_OVERLAY:
		return "BadOverlay";
	case XTCE_PK_BAD_SIZE:
		return "BadSize";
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
	uint8_t in[8], buf[8];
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

static void given(const char *hex, const sat_Given *v)
{
	uint8_t in[8], buf[8];
	size_t n = 0, len = 0;
	unsigned x;
	sat_Given p;
	xtce_pk_error e;
	while (sscanf(hex + 2 * n, "%2x", &x) == 1)
		in[n++] = (uint8_t)x;
	if (sat_Given_decode(&p, in, n, &e) != 0) {
		printf("%s", kind(&e));
	} else {
		printf("%u %u", (unsigned)p.n, (unsigned)p.gk);
		opt(p.has_ga, p.ga);
		opt(p.has_gb, p.gb);
		opt(p.has_gc, p.gc);
		printf(" %u", (unsigned)p.gtail);
	}
	printf(" ");
	if (sat_Given_encode(v, buf, sizeof buf, &len, &e) != 0)
		printf("%s\n", kind(&e));
	else
		bytes(buf, len);
}

int main(void)
{
	sat_Outer o1 = {0, 1, true, 10, true, 10, true, 11, 12};
	sat_Outer o2 = {0, 2, false, 0, true, 10, true, 11, 12};
	sat_Outer o4 = {0, 1, true, 10, true, 11, true, 11, 12};
	sat_Given g32 = {32, 1, true, 170, true, 170, true, 187, 12};
	sat_Given g16 = {16, 1, true, 170, true, 170, true, 187, 12};
	sat_Given g8 = {8, 1, true, 170, true, 170, true, 187, 12};
	outer("00010a0b000c", &o1);
	outer("00020a0b0c", &o2);
	outer("00010a0b070c", &o1);
	outer("00010a0b000c", &o4);
	given("2001aabb000c", &g32);
	given("1001aabb0c", &g16);
	given("0801aabb0c", &g8);
	return 0;
}
"#;

#[test]
fn the_generated_c_follows_declared_size() {
    let m = compile_with(&[&doc()], &Options::current(DECLARED));
    let code = c::emit(&m, "union-size.xtce", Some("sat_")).unwrap();
    let Some(out) = run_c(&code, C_MAIN) else {
        return;
    };
    assert_eq!(out.lines().collect::<Vec<_>>(), want());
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
    let node = m.container(m.top(), &format!("/Demo/{name}")).unwrap();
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
fn the_run_time_codec_follows_declared_size() {
    let r = Resolutions::parse(DECLARED.split(',')).unwrap();
    let m = dynxtce::Mission::read_from_with(
        [("union-size.xtce", doc().as_bytes())],
        &r,
    )
    .unwrap();
    let got: Vec<String> = CASES
        .iter()
        .map(|(name, hex, values, _)| codec_line(&m, name, hex, values))
        .collect();
    assert_eq!(got, want());
}
