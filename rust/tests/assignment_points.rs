//! Tests the codecs generated from `tests/mission/assignment-points.xtce`,
//! whose commands' ArgumentAssignments rest on readings of points XTCE
//! leaves undefined: an argument or a part of one assigned twice in one
//! list (undefined 172, `assignment-repeated:last-wins`), an argument
//! assigned whole and by a part in one list (undefined 173,
//! `assignment-whole-and-part:part-overrides`), parts of an argument
//! assigned across an inheritance chain (undefined 174,
//! `assignment-parts-inherited:merge-parts`), an element of an array
//! argument whose size is known only when the command is sent (undefined
//! 175, `assignment-variable-element:refuse-if-short`), and an aggregate's
//! whole value in JSON (undefined 179, `assignment-whole-value:json`).
//! The Makefile
//! generates the Rust under those readings; the C and Python are
//! generated here. The run-time codec's tests of each point are in
//! rust/tcsxtce-parse/tests/assignment_*.rs.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust.
#[path = "mission/assignment_points.rs"]
mod aspt;

use support::{assert_compiles, run_c, run_python, top};
use tcs_xtce::emit::{c, python};
use tcsxtce::packet::{Packet, PacketError};
use xtce::{compile_with, Options};

/// The readings the mission is generated under, as the Makefile's
/// mk/assignment-points.mk gives them.
const READINGS: &str = "assignment-repeated:last-wins,\
    assignment-parts-inherited:merge-parts,\
    assignment-variable-element:refuse-if-short,\
    assignment-whole-and-part:part-overrides,assignment-whole-value:json,\
    argument-no-value:zero";

/// What Rep's packet holds: op 1, A's last value 6, and G's m, its last
/// value 3, and n 2.
const REP: [u8; 4] = [1, 6, 3, 2];

/// What In's packet holds: op 3, and G's m 1 from InMid and n 2 from In.
const IN: [u8; 3] = [3, 1, 2];

/// What Over's packet holds: op 4, and G's m 5 and n 6, Over's own.
const OVER: [u8; 3] = [4, 5, 6];

/// What Var's packet holds with v given as 9 and 7: op 6, count 2, and
/// v's elements.
const VAR: [u8; 4] = [6, 2, 9, 7];

/// What Whole's packet holds: op 7, and G's whole value, m 8 and n 9.
const WHOLE: [u8; 3] = [7, 8, 9];

/// What Laid's packet holds: op 8, and G's m 1 from the whole value and n
/// 5 from the part assigned.
const LAID: [u8; 3] = [8, 1, 5];

/// What Merged's packet holds: op 9, and G's m 1 from WholeMid's whole
/// value and n 4, Merged's own.
const MERGED: [u8; 3] = [9, 1, 4];

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/assignment-points.xtce"))
        .unwrap()
}

#[test]
fn the_generated_rust_takes_the_last_value_assigned() {
    assert_eq!(aspt::Rep {}.to_bytes().unwrap(), REP);
    assert_eq!(aspt::Rep::decode(&REP).unwrap(), aspt::Rep {});
    // The first values, 5 and 1, are no longer what Rep holds.
    assert!(aspt::Rep::decode(&[1, 5, 3, 2]).is_err());
    assert!(aspt::Rep::decode(&[1, 6, 1, 2]).is_err());
}

#[test]
fn the_generated_rust_merges_parts_across_the_chain() {
    assert_eq!(aspt::In {}.to_bytes().unwrap(), IN);
    assert_eq!(aspt::Over {}.to_bytes().unwrap(), OVER);
    assert_eq!(
        aspt::InBaseKind::decode(&IN).unwrap(),
        aspt::InBaseKind::In(aspt::In {})
    );
    assert_eq!(
        aspt::InBaseKind::decode(&OVER).unwrap(),
        aspt::InBaseKind::Over(aspt::Over {})
    );
    // InMid's m, 1, holds for In but not for Over, whose own m replaces
    // it.
    assert!(aspt::In::decode(&[3, 2, 2]).is_err());
    assert!(aspt::Over::decode(&[4, 1, 6]).is_err());
}

#[test]
fn the_generated_rust_refuses_an_array_too_short_for_its_element() {
    let var = |v: &[u8]| aspt::Var { v: v.to_vec() };
    assert_eq!(var(&[9, 7]).to_bytes().unwrap(), VAR);
    assert_eq!(aspt::Var::decode(&VAR).unwrap(), var(&[9, 7]));
    // An array with no element 1 is too short.
    for short in [&[][..], &[7][..]] {
        assert_eq!(
            var(short).to_bytes(),
            Err(PacketError::ShortArray {
                field: "v",
                index: 1,
                size: short.len(),
            }),
            "{short:?}"
        );
    }
    // One long enough, with element 1 other than 7, fails the
    // assignment's check.
    assert!(matches!(
        var(&[9, 8]).to_bytes(),
        Err(PacketError::Mismatch {
            container: "/Ap/Var",
            ..
        })
    ));
    assert!(aspt::Var::decode(&[6, 2, 9, 8]).is_err());
}

#[test]
fn the_generated_rust_takes_a_whole_value() {
    assert_eq!(aspt::Whole {}.to_bytes().unwrap(), WHOLE);
    assert_eq!(aspt::Laid {}.to_bytes().unwrap(), LAID);
    assert_eq!(aspt::Merged {}.to_bytes().unwrap(), MERGED);
    assert_eq!(
        aspt::WholeBaseKind::decode(&WHOLE).unwrap(),
        aspt::WholeBaseKind::Whole(aspt::Whole {})
    );
    assert_eq!(
        aspt::WholeBaseKind::decode(&LAID).unwrap(),
        aspt::WholeBaseKind::Laid(aspt::Laid {})
    );
    assert_eq!(aspt::Merged::decode(&MERGED).unwrap(), aspt::Merged {});
    // Laid's part replaces the whole value's n, 2; Merged's own n
    // replaces WholeMid's.
    assert!(aspt::Whole::decode(&[7, 8, 8]).is_err());
    assert!(aspt::Laid::decode(&[8, 1, 2]).is_err());
    assert!(aspt::Merged::decode(&[9, 1, 2]).is_err());
}

#[test]
fn the_generated_c_follows_the_readings() {
    let m = compile_with(&[&doc()], &Options::current(READINGS));
    let code = c::emit(&m, "assignment-points.xtce", Some("sat_")).unwrap();
    let main = r#"
static void show(const uint8_t* b, size_t n) {
	for (size_t i = 0; i < n; i++)
		printf("%02x", b[i]);
	printf("\n");
}

int main(void) {
	uint8_t buf[8];
	size_t len = 0;
	xtce_pk_error err;
	sat_Rep rep;
	sat_In in;
	sat_Over over;
	sat_Var var;
	sat_Whole whole;
	sat_Laid laid;
	sat_Merged merged;
	sat_Rep_init(&rep);
	sat_In_init(&in);
	sat_Over_init(&over);
	sat_Var_init(&var);
	sat_Whole_init(&whole);
	sat_Laid_init(&laid);
	sat_Merged_init(&merged);
	if (sat_Rep_encode(&rep, buf, sizeof buf, &len, NULL) != XTCE_PK_OK)
		return 1;
	show(buf, len);
	if (sat_In_encode(&in, buf, sizeof buf, &len, NULL) != XTCE_PK_OK)
		return 2;
	show(buf, len);
	if (sat_Over_encode(&over, buf, sizeof buf, &len, NULL) != XTCE_PK_OK)
		return 3;
	show(buf, len);
	var.v.len = 2;
	var.v.data[0] = 9;
	var.v.data[1] = 7;
	if (sat_Var_encode(&var, buf, sizeof buf, &len, NULL) != XTCE_PK_OK)
		return 4;
	show(buf, len);
	var.v.len = 1;
	if (sat_Var_encode(&var, buf, sizeof buf, &len, &err)
	    != XTCE_PK_SHORT_ARRAY)
		return 5;
	printf("%d %s %zu %zu\n", err.code, err.field, err.bits, err.word);
	var.v.len = 2;
	var.v.data[1] = 8;
	if (sat_Var_encode(&var, buf, sizeof buf, &len, NULL)
	    != XTCE_PK_MISMATCH)
		return 6;
	if (sat_Whole_encode(&whole, buf, sizeof buf, &len, NULL)
	    != XTCE_PK_OK)
		return 7;
	show(buf, len);
	if (sat_Laid_encode(&laid, buf, sizeof buf, &len, NULL) != XTCE_PK_OK)
		return 8;
	show(buf, len);
	if (sat_Merged_encode(&merged, buf, sizeof buf, &len, NULL)
	    != XTCE_PK_OK)
		return 9;
	show(buf, len);
	return 0;
}
"#;
    if let Some(got) = run_c(&code, main) {
        assert_eq!(
            got,
            "01060302\n030102\n040506\n06020907\n31 v 1 1\n\
             070809\n080105\n090104\n"
        );
        assert_compiles(&code, &["c", "c++"]);
    }
}

#[test]
fn the_generated_python_follows_the_readings() {
    let script = r#"import sat
from tcsxtce import packet as pk
print(sat.Rep().to_bytes().hex())
print(sat.In().to_bytes().hex())
print(sat.Over().to_bytes().hex())
print(sat.Var(v=[9, 7]).to_bytes().hex())
try:
    sat.Var(v=[9]).to_bytes()
except pk.PacketError as e:
    print(e.kind, e.what)
try:
    sat.Var(v=[9, 8]).to_bytes()
except pk.PacketError as e:
    print(e.kind)
print(sat.Whole().to_bytes().hex())
print(sat.Laid().to_bytes().hex())
print(sat.Merged().to_bytes().hex())
"#;
    let m = compile_with(&[&doc()], &Options::current(READINGS));
    let code = python::emit(&m, "assignment-points.xtce").unwrap();
    if let Some(out) = run_python(&code, script) {
        assert_eq!(
            out,
            "01060302\n030102\n040506\n06020907\n\
             ShortArray ('v', '', 1, 1)\nMismatch\n\
             070809\n080105\n090104\n"
        );
    }
}
