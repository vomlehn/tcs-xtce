//! Tests of `--resolve-open union-size` (incomplete 41): a matched derived
//! container, laid over the others (contradictory 22), that gives its own
//! BinaryEncoding/SizeInBits, on `tests/mission/union-size.xtce`, as the
//! user decided it on 2026-12-30. Each match's extent is its own size,
//! counting its own entries from where they start after the included
//! container's (ambiguous 9), where it gives one, and how far its entries
//! reach otherwise; where its entries may run past its size, that holds
//! only under `declared-size`, and under `reject`, the default, the
//! mission is refused, naming `declared-size`;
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

use support::{
    codec_line, mission_text, python_cases, run_c, run_python, rust_line,
    C_BYTES, C_OPT, PY_CASES,
};
use tcs_xtce::emit::{c, python};
use tcsxtce_parse::dynxtce::{self, Resolutions};
use tcsxtce_parse::model::Error;
use tcsxtce_parse::setting::Spelling;
use xtce::{compile_with, try_compile_with, Options};

/// The readings of the other issues the mission reaches: a size from a
/// value that may be less than the entries (incomplete 36), and padding
/// that must be zero (undefined 6).
const OTHERS: &str = "size-overrun:runtime-error,unused-bits:must-be-zero";

/// [`OTHERS`], with `union-size:declared-size`.
const DECLARED: &str = "size-overrun:runtime-error,\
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
    // BodyA's 24 bits, after k.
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
    // GA's size, from n, is 24 bits after gk: gc lies in its padding.
    (
        "Given",
        "1801aabb000c",
        [Some(24), Some(1), Some(170), Some(170), Some(187), Some(12)],
        "24 1 170 170 187 12 1801aabb000c",
    ),
    // GA's size is 8 bits, its own entry's: GB's 24 bits are the
    // furthest.
    (
        "Given",
        "0801aabb0c",
        [Some(8), Some(1), Some(170), Some(170), Some(187), Some(12)],
        "8 1 170 170 187 12 0801aabb0c",
    ),
    // GA's size is 0 bits, less than its own entry's 8.
    (
        "Given",
        "0001aabb0c",
        [Some(0), Some(1), Some(170), Some(170), Some(187), Some(12)],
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

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    mission_text("union-size.xtce")
}

#[test]
fn reject_refuses_a_matched_container_size_its_entries_may_run_past() {
    // GA's size, from a value, may be less than its entries; BodyA's, 32
    // bits, always holds them, and is taken (incomplete 41).
    let got = match try_compile_with(&[&doc()], &Options::current(OTHERS)) {
        Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("read under union-size:reject"),
    };
    assert!(!got.contains("/Demo/BodyA"), "{got}");
    for part in [
        "container /Demo/GA: derived from abstract container /Demo/GBody \
         that it includes, it has a BinaryEncoding with a SizeInBits its \
         entries may run past",
        "(incomplete 41)",
        "--resolve-open union-size:reject rejects it",
        "give union-size its other resolution, declared-size",
    ] {
        assert!(got.contains(part), "{part:?} not in {got}");
    }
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

/// Each container's Python field names, in the order of [`NAMES`], for
/// [`PY_CASES`].
const FIELDS: &str = r#"FIELDS = {"Outer": ("h", "k", "a", "b", "c", "tail"),
          "Given": ("n", "gk", "ga", "gb", "gc", "gtail")}
"#;

#[test]
fn the_generated_python_follows_declared_size() {
    let m = compile_with(&[&doc()], &Options::current(DECLARED));
    let code = python::emit(&m, "union-size.xtce").unwrap();
    let rows = CASES.iter().map(|(name, hex, v, _)| (*name, *hex, &v[..]));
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
	sat_Given g24 = {24, 1, true, 170, true, 170, true, 187, 12};
	sat_Given g8 = {8, 1, true, 170, true, 170, true, 187, 12};
	sat_Given g0 = {0, 1, true, 170, true, 170, true, 187, 12};
	outer("00010a0b000c", &o1);
	outer("00020a0b0c", &o2);
	outer("00010a0b070c", &o1);
	outer("00010a0b000c", &o4);
	given("1801aabb000c", &g24);
	given("0801aabb0c", &g8);
	given("0001aabb0c", &g0);
	return 0;
}
"#;

#[test]
fn the_generated_c_follows_declared_size() {
    let m = compile_with(&[&doc()], &Options::current(DECLARED));
    let code = c::emit(&m, "union-size.xtce", Some("sat_")).unwrap();
    let Some(out) = run_c(&code, &format!("{C_BYTES}{C_OPT}{C_MAIN}")) else {
        return;
    };
    assert_eq!(out.lines().collect::<Vec<_>>(), want());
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
        .map(|(name, hex, values, _)| {
            let names = NAMES.iter().find(|(n, _)| n == name).unwrap().1;
            codec_line(&m, &format!("/Demo/{name}"), &names, hex, values)
        })
        .collect();
    assert_eq!(got, want());
}
