//! Tests of `--resolve-open binary-span` (incomplete 6) applied when the
//! packet is read, to binary data whose size in bits another value gives
//! at run time and that need not be whole bytes (the user's decision
//! Q-175-F2, 2026-12-30), in the generated Rust, C and Python and in the
//! run-time codec, decoding and encoding. The Makefile generates the Rust
//! of `tests/mission/binary-span.xtce` under `exact-bits`, `whole-bytes`
//! and `reject`; its C and Python are generated here.
//!
//! Each case is a packet's bytes, and what every codec makes of them: the
//! values decoded, then the bytes encoding those values gives, which are
//! the packet again; or the kind of error decoding refuses it with.

mod support;

#[path = "mission/binary_span_exact.rs"]
mod exact;

#[path = "mission/binary_span_whole.rs"]
mod whole;

#[path = "mission/binary_span_reject.rs"]
mod reject;

use std::process::Command;
use tcsxtce::packet::{Packet, PacketError};
use tcsxtce_parse::dynxtce::{self, numbered, Datum, Resolutions};

/// The readings of the other issues the mission reaches: the data is held
/// right-aligned (binary-partial, undefined 5), and the bits no entry
/// occupies must be zero (unused-bits, undefined 6).
const OTHERS: &str = "binary-partial:right-aligned,unused-bits:must-be-zero";

/// A decoding case: the binary-span reading, the packet's container, its
/// bytes in hexadecimal, and what decoding and encoding again give.
type Case = (&'static str, &'static str, &'static str, &'static str);

/// The decoding cases. Follows holds N, X of N bits and Z of 4 bits;
/// Ends N and X; Looked N, W of 4 bits where N is 1 and 8 bits where it
/// is 3, and Z; Pair N, X and Y, both of N bits. Each result gives the
/// values in order, each binary value in hexadecimal, then the packet
/// encoding them gives.
const CASES: &[Case] = &[
    // N is 4 and X the 4 bits A: Z follows at once.
    ("exact-bits", "Follows", "04a3", "4 0a 3 04a3"),
    ("exact-bits", "Follows", "08ab30", "8 ab 3 08ab30"),
    ("exact-bits", "Ends", "04a0", "4 0a 04a0"),
    // The 4 bits after X, which ends the packet, must be zero.
    ("exact-bits", "Ends", "04a5", "error Unused"),
    ("exact-bits", "Looked", "01a3", "1 0a 3 01a3"),
    ("exact-bits", "Looked", "03ab30", "3 ab 3 03ab30"),
    ("exact-bits", "Pair", "04ab", "4 0a 0b 04ab"),
    // Z follows after the rest of X's byte, which must be zero.
    ("whole-bytes", "Follows", "04a030", "4 0a 3 04a030"),
    ("whole-bytes", "Follows", "04a530", "error Unused"),
    ("whole-bytes", "Follows", "08ab30", "8 ab 3 08ab30"),
    ("whole-bytes", "Ends", "04a0", "4 0a 04a0"),
    ("whole-bytes", "Looked", "01a030", "1 0a 3 01a030"),
    ("whole-bytes", "Pair", "04a0b0", "4 0a 0b 04a0b0"),
    // Refused where the readings place what follows X differently;
    // taken where X is whole bytes, or ends the packet.
    ("reject", "Follows", "04a3", "error BinarySpan"),
    ("reject", "Follows", "08ab30", "8 ab 3 08ab30"),
    ("reject", "Ends", "04a0", "4 0a 04a0"),
    ("reject", "Looked", "01a3", "error BinarySpan"),
    ("reject", "Looked", "03ab30", "3 ab 3 03ab30"),
    ("reject", "Pair", "04ab", "error BinarySpan"),
    ("reject", "Pair", "08abcd", "8 ab cd 08abcd"),
];

/// An encoding case: the binary-span reading, the packet's container, its
/// values as in [`CASES`], and what encoding them gives.
const ENCODED: &[Case] = &[
    // Under reject, values the readings lay out differently.
    ("reject", "Follows", "4 0a 3", "encode BinarySpan"),
    ("reject", "Looked", "1 0a 3", "encode BinarySpan"),
    ("reject", "Pair", "4 0a 0b", "encode BinarySpan"),
    // X's byte holds bits above its 4.
    ("exact-bits", "Follows", "4 1a 3", "encode OutOfRange"),
    // X's bytes are more than its bits take.
    ("exact-bits", "Follows", "4 0a00 3", "encode BadSize"),
    ("whole-bytes", "Follows", "4 0a 3", "04a030"),
];

/// Gives the bytes of hexadecimal text.
///
/// # Arguments
///
/// * `h` - The text.
///
/// # Returns
///
/// The bytes.
fn unhex(h: &str) -> Vec<u8> {
    support::unhex(h)
}

/// Gives bytes as hexadecimal text, two lower-case digits a byte.
///
/// # Arguments
///
/// * `b` - The bytes.
///
/// # Returns
///
/// The text.
fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Gives the line a case's result is compared with, from a decoding.
///
/// # Arguments
///
/// * `got` - The values decoded, as text, and what encoding them gave; or
///           the error decoding gave.
///
/// # Returns
///
/// The line, as [`CASES`] gives it.
fn line(
    got: Result<(String, Result<Vec<u8>, PacketError>), PacketError>,
) -> String {
    match got {
        Ok((v, Ok(b))) => format!("{v} {}", hex(&b)),
        Ok((v, Err(e))) => format!("{v} encode {}", e.kind()),
        Err(e) => format!("error {}", e.kind()),
    }
}

/// Decodes a packet with the generated Rust of one module, and encodes
/// what it gives again.
macro_rules! rust_case {
    ($m:ident, $packet:expr, $data:expr) => {
        match $packet {
            "Follows" => line($m::Follows::decode($data).map(|p| {
                (format!("{} {} {}", p.n, hex(&p.x), p.z), p.to_bytes())
            })),
            "Ends" => line(
                $m::Ends::decode($data)
                    .map(|p| (format!("{} {}", p.n, hex(&p.x)), p.to_bytes())),
            ),
            "Looked" => line($m::Looked::decode($data).map(|p| {
                (format!("{} {} {}", p.n, hex(&p.w_), p.z), p.to_bytes())
            })),
            _ => line($m::Pair::decode($data).map(|p| {
                (format!("{} {} {}", p.n, hex(&p.x), hex(&p.y)), p.to_bytes())
            })),
        }
    };
}

/// Encodes values with the generated Rust of one module.
macro_rules! rust_encode {
    ($m:ident, $packet:expr, $v:expr) => {{
        let n: u8 = $v[0].parse().unwrap();
        let x = unhex($v[1]);
        let got = match $packet {
            "Follows" => $m::Follows {
                n,
                x,
                z: $v[2].parse().unwrap(),
            }
            .to_bytes(),
            "Looked" => $m::Looked {
                n,
                w_: x,
                z: $v[2].parse().unwrap(),
            }
            .to_bytes(),
            _ => $m::Pair {
                n,
                x,
                y: unhex($v[2]),
            }
            .to_bytes(),
        };
        match got {
            Ok(b) => hex(&b),
            Err(e) => format!("encode {}", e.kind()),
        }
    }};
}

#[test]
fn the_generated_rust_lays_out_bits_a_value_sizes() {
    for &(reading, packet, data, want) in CASES {
        let data = unhex(data);
        let got = match reading {
            "exact-bits" => rust_case!(exact, packet, &data),
            "whole-bytes" => rust_case!(whole, packet, &data),
            _ => rust_case!(reject, packet, &data),
        };
        assert_eq!(got, want, "{reading} {packet}");
    }
    for &(reading, packet, values, want) in ENCODED {
        let v: Vec<&str> = values.split(' ').collect();
        let got = match reading {
            "exact-bits" => rust_encode!(exact, packet, v),
            "whole-bytes" => rust_encode!(whole, packet, v),
            _ => rust_encode!(reject, packet, v),
        };
        assert_eq!(got, want, "{reading} {packet} {values}");
    }
}

/// Runs tcs-xtce on the mission, writing the code to standard output.
///
/// # Arguments
///
/// * `lang`    - The language: `c` or `python`.
/// * `reading` - The binary-span reading.
///
/// # Returns
///
/// The code.
///
/// # Panics
///
/// If tcs-xtce fails.
fn generate(lang: &str, reading: &str) -> String {
    let mission = support::top().join("tests/mission/binary-span.xtce");
    let readings = format!("{OTHERS},binary-span:{reading}");
    let out = Command::new(env!("CARGO_BIN_EXE_tcs-xtce"))
        .arg(&mission)
        .args(["-", "--lang", lang, "--resolve-open", &readings])
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{lang} {reading}: {err}");
    String::from_utf8(out.stdout).unwrap()
}

/// The readings in the order the cases name them.
const READINGS: [&str; 3] = ["exact-bits", "whole-bytes", "reject"];

/// Lists a reading's cases, decoding ones and then encoding ones.
///
/// # Arguments
///
/// * `reading` - The binary-span reading.
///
/// # Returns
///
/// The decoding cases, then the encoding ones.
fn cases_of(reading: &str) -> (Vec<Case>, Vec<Case>) {
    let of = |c: &[Case]| -> Vec<Case> {
        c.iter().copied().filter(|c| c.0 == reading).collect()
    };
    (of(CASES), of(ENCODED))
}

/// The C that prints a line for each case of [`CASES`] and [`ENCODED`]:
/// helpers that decode and encode each container.
const C_HELPERS: &str = r#"#include <string.h>
static void hex(const uint8_t* b, size_t n)
{
	for (size_t i = 0; i < n; i++)
		printf("%02x", b[i]);
}
static void done(int rc, const uint8_t* b, size_t n)
{
	if (rc != 0) {
		printf(" encode %s\n", xtce_pk_error_kind(rc));
		return;
	}
	printf(" ");
	hex(b, n);
	printf("\n");
}
static void follows(const uint8_t* d, size_t len)
{
	span_Follows p;
	uint8_t b[64];
	size_t n = 0;
	int rc = span_Follows_decode(&p, d, len, NULL);
	if (rc != 0) {
		printf("error %s\n", xtce_pk_error_kind(rc));
		return;
	}
	printf("%u ", (unsigned)p.n);
	hex(p.x.data, p.x.len);
	printf(" %u", (unsigned)p.z);
	rc = span_Follows_encode(&p, b, sizeof b, &n, NULL);
	done(rc, b, n);
}
static void ends(const uint8_t* d, size_t len)
{
	span_Ends p;
	uint8_t b[64];
	size_t n = 0;
	int rc = span_Ends_decode(&p, d, len, NULL);
	if (rc != 0) {
		printf("error %s\n", xtce_pk_error_kind(rc));
		return;
	}
	printf("%u ", (unsigned)p.n);
	hex(p.x.data, p.x.len);
	rc = span_Ends_encode(&p, b, sizeof b, &n, NULL);
	done(rc, b, n);
}
static void looked(const uint8_t* d, size_t len)
{
	span_Looked p;
	uint8_t b[64];
	size_t n = 0;
	int rc = span_Looked_decode(&p, d, len, NULL);
	if (rc != 0) {
		printf("error %s\n", xtce_pk_error_kind(rc));
		return;
	}
	printf("%u ", (unsigned)p.n);
	hex(p.w_.data, p.w_.len);
	printf(" %u", (unsigned)p.z);
	rc = span_Looked_encode(&p, b, sizeof b, &n, NULL);
	done(rc, b, n);
}
static void pair(const uint8_t* d, size_t len)
{
	span_Pair p;
	uint8_t b[64];
	size_t n = 0;
	int rc = span_Pair_decode(&p, d, len, NULL);
	if (rc != 0) {
		printf("error %s\n", xtce_pk_error_kind(rc));
		return;
	}
	printf("%u ", (unsigned)p.n);
	hex(p.x.data, p.x.len);
	printf(" ");
	hex(p.y.data, p.y.len);
	rc = span_Pair_encode(&p, b, sizeof b, &n, NULL);
	done(rc, b, n);
}
static void encoded(int rc, const uint8_t* b, size_t n)
{
	if (rc != 0)
		printf("encode %s\n", xtce_pk_error_kind(rc));
	else {
		hex(b, n);
		printf("\n");
	}
}
"#;

/// Gives a C array initializer of bytes.
///
/// # Arguments
///
/// * `b` - The bytes.
///
/// # Returns
///
/// The initializer's contents, the bytes separated by commas.
fn c_bytes(b: &[u8]) -> String {
    let each: Vec<String> = b.iter().map(|x| format!("0x{x:02x}")).collect();
    each.join(", ")
}

/// Writes the C statements that encode one case of [`ENCODED`].
///
/// # Arguments
///
/// * `packet` - The container.
/// * `values` - The values, as [`ENCODED`] gives them.
///
/// # Returns
///
/// The statements, a block of their own.
fn c_encode(packet: &str, values: &str) -> String {
    let v: Vec<&str> = values.split(' ').collect();
    let x = unhex(v[1]);
    let (ty, data, last) = match packet {
        "Follows" => ("span_Follows", "x", format!("p.z = {};", v[2])),
        "Looked" => ("span_Looked", "w_", format!("p.z = {};", v[2])),
        _ => {
            let y = unhex(v[2]);
            (
                "span_Pair",
                "x",
                format!(
                    "{{ static const uint8_t y[] = {{ {} }}; \
                     memcpy(p.y.data, y, sizeof y); p.y.len = sizeof y; }}",
                    c_bytes(&y)
                ),
            )
        }
    };
    format!(
        "\t{{\n\t\t{ty} p;\n\t\tuint8_t b[64];\n\t\tsize_t n = 0;\n\
         \t\tstatic const uint8_t x[] = {{ {} }};\n\
         \t\t{ty}_init(&p);\n\t\tp.n = {};\n\
         \t\tmemcpy(p.{data}.data, x, sizeof x);\n\
         \t\tp.{data}.len = sizeof x;\n\t\t{last}\n\
         \t\tint rc = {ty}_encode(&p, b, sizeof b, &n, NULL);\n\
         \t\tencoded(rc, b, n);\n\t}}\n",
        c_bytes(&x),
        v[0]
    )
}

#[test]
fn the_generated_c_lays_out_bits_a_value_sizes() {
    for reading in READINGS {
        let (decoding, encoding) = cases_of(reading);
        let mut main = format!("{C_HELPERS}int main(void)\n{{\n");
        for (_, packet, data, _) in &decoding {
            let call = match *packet {
                "Follows" => "follows",
                "Ends" => "ends",
                "Looked" => "looked",
                _ => "pair",
            };
            main.push_str(&format!(
                "\t{{\n\t\tstatic const uint8_t d[] = {{ {} }};\n\
                 \t\t{call}(d, sizeof d);\n\t}}\n",
                c_bytes(&unhex(data))
            ));
        }
        for (_, packet, values, _) in &encoding {
            main.push_str(&c_encode(packet, values));
        }
        main.push_str("\treturn 0;\n}\n");
        let code = generate("c", reading);
        let Some(got) = support::run_c(&code, &main) else {
            return;
        };
        let want: Vec<&str> =
            decoding.iter().chain(&encoding).map(|c| c.3).collect();
        assert_eq!(got.lines().collect::<Vec<_>>(), want, "{reading}");
    }
}

/// The Python that prints a line for each case: helpers that decode and
/// encode each container.
const PY_HELPERS: &str = r#"import sat
from tcsxtce.packet import PacketError

def show(p):
    if hasattr(p, "w_"):
        return f"{p.n} {p.w_.hex()} {p.z}"
    if hasattr(p, "y"):
        return f"{p.n} {p.x.hex()} {p.y.hex()}"
    if hasattr(p, "z"):
        return f"{p.n} {p.x.hex()} {p.z}"
    return f"{p.n} {p.x.hex()}"

def case(kind, data):
    try:
        p = getattr(sat, kind).decode(bytes.fromhex(data))
    except PacketError as e:
        print("error", e.kind)
        return
    try:
        print(show(p), p.to_bytes().hex())
    except PacketError as e:
        print(show(p), "encode", e.kind)

def encode(kind, values):
    v = values.split(" ")
    x = bytes.fromhex(v[1])
    if kind == "Follows":
        p = sat.Follows(n=int(v[0]), x=x, z=int(v[2]))
    elif kind == "Looked":
        p = sat.Looked(n=int(v[0]), w_=x, z=int(v[2]))
    else:
        p = sat.Pair(n=int(v[0]), x=x, y=bytes.fromhex(v[2]))
    try:
        print(p.to_bytes().hex())
    except PacketError as e:
        print("encode", e.kind)
"#;

#[test]
fn the_generated_python_lays_out_bits_a_value_sizes() {
    for reading in READINGS {
        let (decoding, encoding) = cases_of(reading);
        let mut script = PY_HELPERS.to_string();
        for (_, packet, data, _) in &decoding {
            script.push_str(&format!("case({packet:?}, {data:?})\n"));
        }
        for (_, packet, values, _) in &encoding {
            script.push_str(&format!("encode({packet:?}, {values:?})\n"));
        }
        let code = generate("python", reading);
        let Some(got) = support::run_python(&code, &script) else {
            return;
        };
        let want: Vec<&str> =
            decoding.iter().chain(&encoding).map(|c| c.3).collect();
        assert_eq!(got.lines().collect::<Vec<_>>(), want, "{reading}");
    }
}

/// Reads the mission into the run-time codec.
///
/// # Arguments
///
/// * `reading` - The binary-span reading.
///
/// # Returns
///
/// The mission.
fn runtime(reading: &str) -> dynxtce::Mission {
    let path = support::top().join("tests/mission/binary-span.xtce");
    let doc = std::fs::read_to_string(path).unwrap();
    let readings = format!("{OTHERS},binary-span:{reading}");
    let r = Resolutions::parse([readings.as_str()]).unwrap();
    dynxtce::Mission::read_from_with(numbered([doc.as_bytes()]), &r)
        .unwrap_or_else(|e| panic!("{reading}: {e}"))
}

/// The parameters of each container, in order, and whether each is
/// binary data.
///
/// # Arguments
///
/// * `packet` - The container.
///
/// # Returns
///
/// Their names and kinds.
fn params(packet: &str) -> &'static [(&'static str, bool)] {
    match packet {
        "Follows" => &[("N", false), ("X", true), ("Z", false)],
        "Ends" => &[("N", false), ("X", true)],
        "Looked" => &[("N", false), ("W", true), ("Z", false)],
        _ => &[("N", false), ("X", true), ("Y", true)],
    }
}

/// Encodes values with the run-time codec.
///
/// # Arguments
///
/// * `m`      - The mission.
/// * `packet` - The container.
/// * `values` - The values, as [`ENCODED`] gives them.
///
/// # Returns
///
/// The line, as [`ENCODED`] gives it, with what follows "encode" the kind
/// of the error.
fn runtime_encode(m: &dynxtce::Mission, packet: &str, values: &str) -> String {
    let p = m.container(m.top(), &format!("/Span/{packet}")).unwrap();
    let mut store = m.store();
    for (v, (name, binary)) in values.split(' ').zip(params(packet)) {
        let at = m.parameter(m.top(), &format!("/Span/{name}")).unwrap();
        let bytes = if *binary { unhex(v) } else { Vec::new() };
        let d = if *binary {
            Datum::Binary(&bytes)
        } else {
            Datum::Int(v.parse().unwrap())
        };
        store.set(at, d).unwrap();
    }
    let mut out = tcsxtce_parse::buffer::Buffer::with_capacity(16);
    match m.pack(p, &store, &mut out) {
        Ok(b) => hex(b),
        Err(dynxtce::RunError::Packet(e)) => {
            format!("encode {}", e.error.kind())
        }
        Err(e) => panic!("{packet} {values}: {e}"),
    }
}

#[test]
fn the_run_time_codec_lays_out_bits_a_value_sizes() {
    for reading in READINGS {
        let m = runtime(reading);
        let (decoding, encoding) = cases_of(reading);
        for (_, packet, data, want) in decoding {
            let p = m.container(m.top(), &format!("/Span/{packet}")).unwrap();
            let mut scratch = m.scratch();
            let got = match m.unpack(p, &unhex(data), &mut scratch) {
                Ok(_) => {
                    let mut store = m.store();
                    store.commit(&scratch).unwrap();
                    let values: Vec<String> = params(packet)
                        .iter()
                        .map(|(name, _)| {
                            let at = m
                                .parameter(m.top(), &format!("/Span/{name}"))
                                .unwrap();
                            match store.get(at).unwrap() {
                                Datum::Binary(b) => hex(b),
                                Datum::Int(i) => i.to_string(),
                                d => panic!("{d:?}"),
                            }
                        })
                        .collect();
                    let values = values.join(" ");
                    let again = runtime_encode(&m, packet, &values);
                    format!("{values} {again}")
                }
                Err(dynxtce::RunError::Packet(e)) => {
                    format!("error {}", e.error.kind())
                }
                Err(e) => panic!("{reading} {packet}: {e}"),
            };
            assert_eq!(got, want, "{reading} {packet} {data}");
        }
        for (_, packet, values, want) in encoding {
            let got = runtime_encode(&m, packet, values);
            assert_eq!(got, want, "{reading} {packet} {values}");
        }
    }
}
