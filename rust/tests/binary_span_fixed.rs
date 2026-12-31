//! Tests of binary data whose size in bits an argument gives, where an
//! argument assignment fixes that argument in each copy of a repeated
//! container, as `--resolve-open included-assignment:fixed` reads it:
//! the data has the fixed size the assigned value gives, which need not
//! be whole bytes, and is laid out as `--resolve-open binary-span`
//! (incomplete 6) says. Tested in the generated Rust, C and Python and in
//! the run-time codec, decoding and encoding. The Makefile generates the
//! Rust of `tests/mission/binary-span-fixed.xtce` under `exact-bits` and
//! `whole-bytes` (mk/binary-span-fixed.mk); its C and Python are
//! generated here. Under `reject` the mission is refused, as each copy's
//! 4 bits have more of the packet after them.
//!
//! Each case is a packet's bytes, and what every codec makes of them: the
//! data of each copy decoded, then the bytes encoding those copies gives,
//! which are the packet again; or the kind of error decoding refuses it
//! with.

mod support;

#[path = "mission/binary_span_fixed_exact.rs"]
mod exact;

#[path = "mission/binary_span_fixed_whole.rs"]
mod whole;

use std::process::Command;
use tcsxtce::packet::{Packet, PacketError};
use tcsxtce_parse::dynxtce::{self, numbered, Datum, Resolutions};

/// The readings of the other issues the mission reaches, as
/// mk/binary-span-fixed.mk gives them.
const OTHERS: &str = "included-assignment:fixed,repeat-count:count-all,\
                      repeat-encode:each-copy,binary-partial:right-aligned,\
                      unused-bits:must-be-zero";

/// A decoding case: the binary-span reading, the packet (`Nibs`, whose
/// copies' X is 4 bits, or `Bytes`, whose copies' X is 8), its bytes in
/// hexadecimal, and what decoding and encoding again give.
type Case = (&'static str, &'static str, &'static str, &'static str);

/// The decoding cases. Each packet is N, then N copies of Len, fixed at 4
/// in Nibs and 8 in Bytes, and X, of Len bits. Each result gives each
/// copy's X in hexadecimal, then the packet encoding them gives.
const CASES: &[Case] = &[
    // The copies follow one another at once: the second's Len starts
    // in the middle of a byte.
    ("exact-bits", "Nibs", "0104a0", "0a 0104a0"),
    ("exact-bits", "Nibs", "0204a04b", "0a 0b 0204a04b"),
    // The 4 bits after the last X, which ends the packet, must be zero.
    ("exact-bits", "Nibs", "0104a5", "error Unused"),
    // Len must be what the assignment fixes it at.
    ("exact-bits", "Nibs", "0105a0", "error Mismatch"),
    ("exact-bits", "Bytes", "0208ab08cd", "ab cd 0208ab08cd"),
    // Each X fills the rest of its byte, which must be zero.
    ("whole-bytes", "Nibs", "0104a0", "0a 0104a0"),
    ("whole-bytes", "Nibs", "0204a004b0", "0a 0b 0204a004b0"),
    ("whole-bytes", "Nibs", "0204a504b0", "error Unused"),
    ("whole-bytes", "Nibs", "0205a004b0", "error Mismatch"),
    ("whole-bytes", "Bytes", "0208ab08cd", "ab cd 0208ab08cd"),
];

/// An encoding case: the binary-span reading, the packet, each copy's X
/// in hexadecimal, and what encoding them gives.
const ENCODED: &[Case] = &[
    ("whole-bytes", "Nibs", "0a 0b", "0204a004b0"),
    // X's byte holds bits above its 4.
    ("exact-bits", "Nibs", "1a", "encode OutOfRange"),
    // X's bytes are more than its fixed size, one byte, holds.
    ("exact-bits", "Nibs", "0a00", "encode TooLong"),
    ("whole-bytes", "Nibs", "0a00", "encode TooLong"),
];

/// The readings in the order the cases name them; `reject` refuses the
/// mission.
const READINGS: [&str; 2] = ["exact-bits", "whole-bytes"];

/// Turns hexadecimal text into bytes.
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
/// * `got` - The copies' data decoded, as text, and what encoding them
///           gave; or the error decoding gave.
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

/// Decodes a packet with the generated Rust of one module, and encodes
/// what it gives again.
macro_rules! rust_case {
    ($m:ident, $packet:expr, $data:expr) => {
        match $packet {
            "Nibs" => line($m::SetNibs::decode($data).map(|p| {
                let x: Vec<String> =
                    p.nib_container.iter().map(|c| hex(&c.x)).collect();
                (x.join(" "), p.to_bytes())
            })),
            _ => line($m::SetBytes::decode($data).map(|p| {
                let x: Vec<String> =
                    p.byte_container.iter().map(|c| hex(&c.x)).collect();
                (x.join(" "), p.to_bytes())
            })),
        }
    };
}

/// Encodes Nibs's copies with the generated Rust of one module.
macro_rules! rust_encode {
    ($m:ident, $values:expr) => {{
        let p = $m::SetNibs {
            nib_container: $values
                .split(' ')
                .map(|x| $m::NibContainer { x: unhex(x) })
                .collect(),
        };
        match p.to_bytes() {
            Ok(b) => hex(&b),
            Err(e) => format!("encode {}", e.kind()),
        }
    }};
}

#[test]
fn the_generated_rust_lays_out_bits_a_fixed_value_sizes() {
    for &(reading, packet, data, want) in CASES {
        let data = unhex(data);
        let got = match reading {
            "exact-bits" => rust_case!(exact, packet, &data),
            _ => rust_case!(whole, packet, &data),
        };
        assert_eq!(got, want, "{reading} {packet}");
    }
    for &(reading, _, values, want) in ENCODED {
        let got = match reading {
            "exact-bits" => rust_encode!(exact, values),
            _ => rust_encode!(whole, values),
        };
        assert_eq!(got, want, "{reading} {values}");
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
/// Whether tcs-xtce succeeded, then what it wrote to standard output,
/// then what it wrote to standard error.
fn generate(lang: &str, reading: &str) -> (bool, String, String) {
    let mission = support::top().join("tests/mission/binary-span-fixed.xtce");
    let readings = format!("{OTHERS},binary-span:{reading}");
    let out = Command::new(env!("CARGO_BIN_EXE_tcs-xtce"))
        .arg(&mission)
        .args(["-", "--lang", lang, "--resolve-open", &readings])
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// Generates the mission's code under a reading that accepts it.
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
fn generated(lang: &str, reading: &str) -> String {
    let (ok, code, err) = generate(lang, reading);
    assert!(ok, "{lang} {reading}: {err}");
    code
}

/// The C that prints a line for each case of [`CASES`] and [`ENCODED`]:
/// helpers that decode and encode each packet.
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
static void nibs(const uint8_t* d, size_t len)
{
	span_fix_SetNibs p;
	uint8_t b[64];
	size_t n = 0;
	int rc = span_fix_SetNibs_decode(&p, d, len, NULL);
	if (rc != 0) {
		printf("error %s\n", xtce_pk_error_kind(rc));
		return;
	}
	for (size_t i = 0; i < p.nib_container.len; i++) {
		if (i != 0)
			printf(" ");
		hex(p.nib_container.data[i].x.data,
			sizeof p.nib_container.data[i].x.data);
	}
	rc = span_fix_SetNibs_encode(&p, b, sizeof b, &n, NULL);
	done(rc, b, n);
}
static void bytes(const uint8_t* d, size_t len)
{
	span_fix_SetBytes p;
	uint8_t b[64];
	size_t n = 0;
	int rc = span_fix_SetBytes_decode(&p, d, len, NULL);
	if (rc != 0) {
		printf("error %s\n", xtce_pk_error_kind(rc));
		return;
	}
	for (size_t i = 0; i < p.byte_container.len; i++) {
		if (i != 0)
			printf(" ");
		hex(p.byte_container.data[i].x.data,
			sizeof p.byte_container.data[i].x.data);
	}
	rc = span_fix_SetBytes_encode(&p, b, sizeof b, &n, NULL);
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

/// Writes the C statements that encode one case of [`ENCODED`]: Nibs
/// with a copy for each X given.
///
/// # Arguments
///
/// * `values` - Each copy's X, as [`ENCODED`] gives them.
///
/// # Returns
///
/// The statements, a block of their own.
fn c_encode(values: &str) -> String {
    let mut copies = String::new();
    for (i, x) in values.split(' ').enumerate() {
        let x = unhex(x);
        copies.push_str(&format!(
            "\t\t{{\n\t\t\tstatic const uint8_t x[] = {{ {} }};\n\
             \t\t\tmemcpy(p.nib_container.data[{i}].x.data, x, \
             sizeof x);\n\t\t}}\n",
            c_bytes(&x)
        ));
    }
    format!(
        "\t{{\n\t\tspan_fix_SetNibs p;\n\t\tuint8_t b[64];\n\
         \t\tsize_t n = 0;\n\t\tspan_fix_SetNibs_init(&p);\n\
         \t\tp.nib_container.len = {};\n{copies}\
         \t\tint rc = span_fix_SetNibs_encode(&p, b, sizeof b, &n, NULL);\n\
         \t\tencoded(rc, b, n);\n\t}}\n",
        values.split(' ').count()
    )
}

#[test]
fn the_generated_c_lays_out_bits_a_fixed_value_sizes() {
    for reading in READINGS {
        let (decoding, encoding) = cases_of(reading);
        let mut main = format!("{C_HELPERS}int main(void)\n{{\n");
        for (_, packet, data, _) in &decoding {
            let call = if *packet == "Nibs" { "nibs" } else { "bytes" };
            main.push_str(&format!(
                "\t{{\n\t\tstatic const uint8_t d[] = {{ {} }};\n\
                 \t\t{call}(d, sizeof d);\n\t}}\n",
                c_bytes(&unhex(data))
            ));
        }
        // C holds X in an array of its fixed size, one byte, so X of more
        // bytes can't be given it: those cases are left out.
        let encoding: Vec<Case> = encoding
            .into_iter()
            .filter(|c| c.2.split(' ').all(|x| x.len() == 2))
            .collect();
        for (_, _, values, _) in &encoding {
            main.push_str(&c_encode(values));
        }
        main.push_str("\treturn 0;\n}\n");
        let code = generated("c", reading);
        let Some(got) = support::run_c(&code, &main) else {
            return;
        };
        let want: Vec<&str> =
            decoding.iter().chain(&encoding).map(|c| c.3).collect();
        assert_eq!(got.lines().collect::<Vec<_>>(), want, "{reading}");
    }
}

/// The Python that prints a line for each case: helpers that decode and
/// encode each packet.
const PY_HELPERS: &str = r#"import sat
from tcsxtce.packet import PacketError

def show(p):
    copies = getattr(p, "nib_container", None)
    if copies is None:
        copies = p.byte_container
    return " ".join(c.x.hex() for c in copies)

def case(kind, data):
    cls = sat.SetNibs if kind == "Nibs" else sat.SetBytes
    try:
        p = cls.decode(bytes.fromhex(data))
    except PacketError as e:
        print("error", e.kind)
        return
    try:
        print(show(p), p.to_bytes().hex())
    except PacketError as e:
        print(show(p), "encode", e.kind)

def encode(values):
    copies = [sat.NibContainer(x=bytes.fromhex(x)) for x in values.split(" ")]
    p = sat.SetNibs(nib_container=copies)
    try:
        print(p.to_bytes().hex())
    except PacketError as e:
        print("encode", e.kind)
"#;

#[test]
fn the_generated_python_lays_out_bits_a_fixed_value_sizes() {
    for reading in READINGS {
        let (decoding, encoding) = cases_of(reading);
        let mut script = PY_HELPERS.to_string();
        for (_, packet, data, _) in &decoding {
            script.push_str(&format!("case({packet:?}, {data:?})\n"));
        }
        for (_, _, values, _) in &encoding {
            script.push_str(&format!("encode({values:?})\n"));
        }
        let code = generated("python", reading);
        let Some(got) = support::run_python(&code, &script) else {
            return;
        };
        let want: Vec<&str> =
            decoding.iter().chain(&encoding).map(|c| c.3).collect();
        assert_eq!(got.lines().collect::<Vec<_>>(), want, "{reading}");
    }
}

/// Reads a document into the run-time codec.
///
/// # Arguments
///
/// * `doc`     - The document.
/// * `reading` - The binary-span reading.
///
/// # Returns
///
/// The mission.
///
/// # Errors
///
/// The error reading the document gave, as text, where the codec refuses
/// it.
fn read(doc: &str, reading: &str) -> Result<dynxtce::Mission, String> {
    let readings = format!("{OTHERS},binary-span:{reading}");
    let r = Resolutions::parse([readings.as_str()]).unwrap();
    dynxtce::Mission::read_from_with(numbered([doc.as_bytes()]), &r)
        .map_err(|e| e.to_string())
}

/// Gives the mission's text.
///
/// # Returns
///
/// The text of `tests/mission/binary-span-fixed.xtce`.
fn mission() -> String {
    let path = support::top().join("tests/mission/binary-span-fixed.xtce");
    std::fs::read_to_string(path).unwrap()
}

/// Gives the meta-command and the name of its repeated container's
/// copies for a packet of the cases.
///
/// # Arguments
///
/// * `packet` - `Nibs` or `Bytes`.
///
/// # Returns
///
/// The meta-command's path, and the copies' name.
fn command(packet: &str) -> (&'static str, &'static str) {
    if packet == "Nibs" {
        ("/SpanFix/SetNibs", "NibContainer")
    } else {
        ("/SpanFix/SetBytes", "ByteContainer")
    }
}

/// Encodes copies' data with the run-time codec.
///
/// # Arguments
///
/// * `m`      - The mission.
/// * `packet` - The packet.
/// * `values` - Each copy's X, as [`ENCODED`] gives them.
///
/// # Returns
///
/// The line, as [`ENCODED`] gives it, with what follows "encode" the kind
/// of the error; or, where the store refuses an X, "set" and the
/// store's error.
fn runtime_encode(m: &dynxtce::Mission, packet: &str, values: &str) -> String {
    let (path, copies) = command(packet);
    let cmd = m.meta_command(m.top(), path).unwrap();
    let mut store = m.store();
    let xs: Vec<Vec<u8>> = values.split(' ').map(unhex).collect();
    let n = m.entry(cmd, "N").unwrap();
    store.set(n, Datum::Int(xs.len() as i128)).unwrap();
    for (i, x) in xs.iter().enumerate() {
        let at = m.entry(cmd, &format!("{copies}[{i}].X")).unwrap();
        if let Err(e) = store.set(at, Datum::Binary(x)) {
            return format!("set {e:?}");
        }
    }
    let mut out = tcsxtce_parse::buffer::Buffer::with_capacity(16);
    match m.pack(cmd, &store, &mut out) {
        Ok(b) => hex(b),
        Err(dynxtce::RunError::Packet(e)) => {
            format!("encode {}", e.error.kind())
        }
        Err(e) => panic!("{packet} {values}: {e}"),
    }
}

#[test]
fn the_run_time_codec_lays_out_bits_a_fixed_value_sizes() {
    for reading in READINGS {
        let m = read(&mission(), reading).unwrap();
        let (decoding, encoding) = cases_of(reading);
        for (_, packet, data, want) in decoding {
            let (path, copies) = command(packet);
            let cmd = m.meta_command(m.top(), path).unwrap();
            let mut scratch = m.scratch();
            let got = match m.unpack(cmd, &unhex(data), &mut scratch) {
                Ok(_) => {
                    let mut store = m.store();
                    store.commit(&scratch).unwrap();
                    let n = match store.get(m.entry(cmd, "N").unwrap()) {
                        Some(Datum::Int(n)) => n as usize,
                        d => panic!("{d:?}"),
                    };
                    let values: Vec<String> = (0..n)
                        .map(|i| {
                            let name = format!("{copies}[{i}].X");
                            match store.get(m.entry(cmd, &name).unwrap()) {
                                Some(Datum::Binary(b)) => hex(b),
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
                // The run-time codec's name for the generated code's
                // Mismatch: a value doesn't meet the criterion, here the
                // assignment, its container requires.
                Err(dynxtce::RunError::Requires { .. }) => {
                    "error Mismatch".to_string()
                }
                Err(e) => panic!("{reading} {packet}: {e}"),
            };
            assert_eq!(got, want, "{reading} {packet} {data}");
        }
        for (_, packet, values, want) in encoding {
            let got = runtime_encode(&m, packet, values);
            // The run-time codec's store refuses an X of more bytes than
            // its fixed size as it is set, before the packet is encoded.
            let want = if want == "encode TooLong" {
                "set OutOfRange"
            } else {
                want
            };
            assert_eq!(got, want, "{reading} {packet} {values}");
        }
    }
}

/// Checks that a refusal names binary-span and the 4-bit data.
///
/// # Arguments
///
/// * `err` - The refusal's text.
fn assert_refused_by_reject(err: &str) {
    assert!(err.contains("binary-span:reject"), "{err}");
    assert!(err.contains("NibContainer"), "{err}");
    assert!(err.contains("incomplete 6"), "{err}");
    assert!(!err.contains("ByteContainer"), "{err}");
}

#[test]
fn reject_refuses_bits_a_fixed_value_sizes_with_more_after_them() {
    // Each copy's 4 bits have the next copy, or the end of the packet's
    // byte, after them: refused once, for Nibs; Bytes, whole bytes, is
    // laid out alike by every reading.
    let e = read(&mission(), "reject").expect_err("refused");
    assert_refused_by_reject(&e);
    for lang in ["rust", "c", "python"] {
        let (ok, _, err) = generate(lang, "reject");
        assert!(!ok, "{lang}");
        assert_refused_by_reject(&err);
    }
    // Without Nibs, reject takes the mission.
    let doc = mission();
    let start = doc.find("      <MetaCommand name=\"Nib\"").unwrap();
    let end = doc.find("      <MetaCommand name=\"Byte\"").unwrap();
    let bytes_only = format!("{}{}", &doc[..start], &doc[end..]);
    let m = read(&bytes_only, "reject").unwrap();
    assert_eq!(runtime_encode(&m, "Bytes", "ab cd"), "0208ab08cd");
}

#[test]
fn an_assigned_value_that_gives_no_size_in_bits_is_refused() {
    // Len, fixed at 4, less 8 gives X -4 bits.
    let doc = mission().replace(
        "<ArgumentInstanceRef argumentRef=\"Len\"/>\n            \
         </DynamicValue>",
        "<ArgumentInstanceRef argumentRef=\"Len\"/>\n            \
         <LinearAdjustment intercept=\"-8\"/></DynamicValue>",
    );
    assert_ne!(doc, mission());
    let e = read(&doc, "exact-bits").expect_err("refused");
    assert!(e.contains("Len, fixed by Len = 4"), "{e}");
    assert!(e.contains("isn't a whole, non-negative number"), "{e}");
    // Half of Len, fixed at 3, gives X 1.5 bits; Byte's 8 gives 4.
    let doc = mission()
        .replace(
            "<ArgumentInstanceRef argumentRef=\"Len\"/>\n            \
             </DynamicValue>",
            "<ArgumentInstanceRef argumentRef=\"Len\"/>\n            \
             <LinearAdjustment slope=\"0.5\"/></DynamicValue>",
        )
        .replace("argumentValue=\"4\"", "argumentValue=\"3\"");
    let e = read(&doc, "exact-bits").expect_err("refused");
    assert!(e.contains("Len, fixed by Len = 3"), "{e}");
    assert!(e.contains("isn't a whole, non-negative number"), "{e}");
    assert!(!e.contains("ByteContainer"), "{e}");
}
