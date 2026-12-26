//! Tests the codecs generated from `tests/mission/assign-parts.xtce`, whose
//! commands' ArgumentAssignments name elements and members of arguments
//! (`X.m`, `Y[0]`), as the XTCE 1.3 schema's ExpandedNameReferenceNoPathType
//! allows. The assignments to every part of an argument fix it whole: the
//! generated Rust, C and Python write it with no field for it, and
//! decoding checks each part. tcs-xtce once refused each such assignment as
//! one to an unknown argument. The Makefile generates the Rust; the C and
//! Python are generated here. rust/tcsxtce-parse/tests/assign_parts.rs
//! tests the run-time codec.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust.
#[path = "mission/assign_parts.rs"]
mod asp;

use support::{assert_compiles, run_c, run_python, top};
use tcs_xtce::emit::{c, python};
use tcsxtce::packet::{Packet, PacketError};
use xtce::{compile_with, Options};

/// What Both's packet holds: op 1, X's m 20 and n 3, and Y's 7 and 9.
const BOTH: [u8; 5] = [1, 20, 3, 7, 9];

/// What First's packet holds: op 2, and Y's first element, 5, alone.
const FIRST: [u8; 2] = [2, 5];

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/assign-parts.xtce"))
        .unwrap()
}

#[test]
fn the_generated_rust_writes_the_parts_assigned() {
    assert_eq!(asp::Both {}.to_bytes().unwrap(), BOTH);
    assert_eq!(asp::First {}.to_bytes().unwrap(), FIRST);
    assert_eq!(asp::Both::decode(&BOTH).unwrap(), asp::Both {});
    assert_eq!(asp::First::decode(&FIRST).unwrap(), asp::First {});
    assert_eq!(
        asp::BaseKind::decode(&BOTH).unwrap(),
        asp::BaseKind::Both(asp::Both {})
    );
    // Decoding checks each part.
    for at in 1..5 {
        let mut bad = BOTH;
        bad[at] += 1;
        assert!(
            matches!(
                asp::Both::decode(&bad),
                Err(PacketError::Mismatch {
                    container: "/Asp/Both",
                    ..
                })
            ),
            "byte {at}"
        );
        assert!(asp::BaseKind::decode(&bad).is_err(), "byte {at}");
    }
    assert!(asp::First::decode(&[2, 6]).is_err());
}

#[test]
fn the_generated_c_writes_the_parts_assigned() {
    let m = compile_with(&[&doc()], &Options::current(""));
    let code = c::emit(&m, "assign-parts.xtce", Some("sat_")).unwrap();
    let main = r#"
static void show(const uint8_t* b, size_t n) {
	for (size_t i = 0; i < n; i++)
		printf("%02x", b[i]);
	printf("\n");
}

int main(void) {
	uint8_t buf[8];
	size_t len = 0;
	sat_Both both;
	sat_First first;
	sat_Both_init(&both);
	sat_First_init(&first);
	if (sat_Both_encode(&both, buf, sizeof buf, &len, NULL) != XTCE_PK_OK)
		return 1;
	show(buf, len);
	if (sat_Both_decode(&both, buf, len, NULL) != XTCE_PK_OK)
		return 2;
	buf[2] = 4;
	if (sat_Both_decode(&both, buf, len, NULL) != XTCE_PK_MISMATCH)
		return 3;
	if (sat_First_encode(&first, buf, sizeof buf, &len, NULL)
	    != XTCE_PK_OK)
		return 4;
	show(buf, len);
	return 0;
}
"#;
    if let Some(got) = run_c(&code, main) {
        assert_eq!(got, "0114030709\n0205\n");
        assert_compiles(&code, &["c", "c++"]);
    }
}

#[test]
fn the_generated_python_writes_the_parts_assigned() {
    let script = r#"import sat
from tcsxtce import packet as pk
print(sat.Both().to_bytes().hex())
print(sat.First().to_bytes().hex())
sat.Both.decode(bytes.fromhex("0114030709"))
try:
    sat.Both.decode(bytes.fromhex("0114040709"))
except pk.PacketError as e:
    print(e.kind)
"#;
    let m = compile_with(&[&doc()], &Options::current(""));
    let code = python::emit(&m, "assign-parts.xtce").unwrap();
    if let Some(out) = run_python(&code, script) {
        assert_eq!(out, "0114030709\n0205\nMismatch\n");
    }
}
