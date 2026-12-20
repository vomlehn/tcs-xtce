//! Tests commands whose packets hold part of an array argument, by an
//! ArrayArgumentRefEntry with a DimensionList, on
//! `tests/mission/array-arg-subset.xtce`, in the generated Rust, C and
//! Python: each command's field holds the elements its packet holds, in
//! the packet's order, and encodes and decodes them. The run-time codec
//! once refused such a command although the argument was given whole
//! (`rust/tcsxtce-parse/tests/array_arg_subset.rs` tests it); these check
//! that the generated code, whose fields never shared that fault, agrees
//! with it on the same packets. The Makefile generates the Rust; the C
//! and Python are generated here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with [`READINGS`].
#[path = "mission/array_arg_subset.rs"]
mod aas;

use support::{assert_compiles, run_c, run_python, top};
use tcs_xtce::emit::{c, python};
use tcsxtce::packet::Packet;
use xtce::{compile_with, Options};

/// The readings the mission is read with: an argument with no value is
/// sent as zero, and the last index of an array varies fastest.
const READINGS: &str = "argument-no-value:zero,array-order:row-major";

/// Each command's packet when the argument G's element at row r and
/// column c is 10 r + c: Head's holds rows 0 and 1 of columns 0 and 1,
/// where each dimension starts; Middle's row 1 of columns 1 and 2,
/// inside each; Tail's rows 1 and 2 of columns 2 and 3, where each ends.
const PACKETS: [(&str, &[u8]); 3] = [
    ("Head", &[0, 1, 10, 11]),
    ("Middle", &[11, 12]),
    ("Tail", &[12, 13, 22, 23]),
];

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/array-arg-subset.xtce"))
        .unwrap()
}

/// Encodes a packet's elements and decodes them again in the generated
/// Rust.
///
/// # Arguments
///
/// * `g`   - The elements.
/// * `set` - Puts elements into the packet's field G.
/// * `get` - Takes them from it.
///
/// # Returns
///
/// The packet, and the elements decoded from it.
fn rust_round_trip<P: Packet + Default>(
    g: &[u8],
    set: fn(&mut P, Vec<u8>),
    get: fn(&P) -> Vec<u8>,
) -> (Vec<u8>, Vec<u8>) {
    let mut p = P::default();
    set(&mut p, g.to_vec());
    let bytes = p.encode().unwrap();
    let back = P::decode(&bytes).unwrap();
    (bytes, get(&back))
}

#[test]
fn the_generated_rust_encodes_and_decodes_each_part() {
    for (name, want) in PACKETS {
        let got = match name {
            "Head" => rust_round_trip::<aas::Head>(
                want,
                |p, g| p.g = g,
                |p| p.g.clone(),
            ),
            "Middle" => rust_round_trip::<aas::Middle>(
                want,
                |p, g| p.g = g,
                |p| p.g.clone(),
            ),
            _ => rust_round_trip::<aas::Tail>(
                want,
                |p, g| p.g = g,
                |p| p.g.clone(),
            ),
        };
        assert_eq!(got, (want.to_vec(), want.to_vec()), "{name}");
    }
}

/// Encodes each command's packet from its elements, decodes it again,
/// and prints the packet's bytes and the elements decoded, in hex.
const C_MAIN: &str = r#"#define ROUND_TRIP(T, ...) do { \
	static const uint8_t want[] = {__VA_ARGS__}; \
	sat_##T p, back; \
	uint8_t buf[8]; \
	size_t len = 0; \
	sat_##T##_init(&p); \
	p.g.len = sizeof want; \
	memcpy(p.g.data, want, sizeof want); \
	if (sat_##T##_encode(&p, buf, sizeof buf, &len, NULL) != 0 \
	    || sat_##T##_decode(&back, buf, len, NULL) != 0) \
		return 1; \
	for (size_t i = 0; i < len; ++i) \
		printf("%02x", buf[i]); \
	printf(" "); \
	for (size_t i = 0; i < back.g.len; ++i) \
		printf("%02x", back.g.data[i]); \
	printf("\n"); \
} while (0)

int main(void) {
	ROUND_TRIP(Head, 0, 1, 10, 11);
	ROUND_TRIP(Middle, 11, 12);
	ROUND_TRIP(Tail, 12, 13, 22, 23);
	return 0;
}
"#;

/// Gives the lines the C and Python print: each packet in hex, twice.
///
/// # Returns
///
/// The text.
fn printed() -> String {
    PACKETS
        .iter()
        .map(|(_, p)| {
            let h: String = p.iter().map(|b| format!("{b:02x}")).collect();
            format!("{h} {h}\n")
        })
        .collect()
}

#[test]
fn the_generated_c_encodes_and_decodes_each_part() {
    let m = compile_with(&[&doc()], &Options::current(READINGS));
    let code = c::emit(&m, "array-arg-subset.xtce", Some("sat_")).unwrap();
    let main = format!("#include <string.h>\n{C_MAIN}");
    if let Some(got) = run_c(&code, &main) {
        assert_eq!(got, printed());
        assert_compiles(&code, &["c", "c++"]);
    }
}

#[test]
fn the_generated_python_encodes_and_decodes_each_part() {
    let script = format!(
        r#"import sat
for name, g in {:?}:
    data = getattr(sat, name)(g=list(g)).encode()
    back = getattr(sat, name).decode(data)
    print(data.hex(), bytes(back.g).hex())
"#,
        PACKETS
            .iter()
            .map(|(n, p)| (n.to_string(), p.to_vec()))
            .collect::<Vec<_>>()
    );
    let m = compile_with(&[&doc()], &Options::current(READINGS));
    let code = python::emit(&m, "array-arg-subset.xtce").unwrap();
    if let Some(out) = run_python(&code, &script) {
        assert_eq!(out, printed());
    }
}
