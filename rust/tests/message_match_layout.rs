//! Tests of `--resolve-open message-match-layout` (incomplete 21), where
//! a message's MatchCriteria find the values they compare when the
//! messages' containers differ, on
//! `tests/mission/message-match-layout.xtce`, read with
//! `message-container:with-base`: `reject`,
//! which refuses messages whose readings differ; `each-candidate`, which
//! tests each message's criteria in its own container; and `shared-base`,
//! which needs the compared values in a base the containers share. Each is
//! tried in the run-time codec and in the generated Rust, C and Python.
//! The Makefile generates the Rust, with `each-candidate`; the C and
//! Python are generated here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with
/// `message-match-layout:each-candidate`.
#[path = "mission/message_match_layout.rs"]
mod mml;

use support::{run_c, top};
use tcs_xtce::emit::{c, python};
use tcsxtce::packet::Packet;
use tcsxtce_parse::dynxtce::{self, Resolutions};
use tcsxtce_parse::model::Error;
use tcsxtce_parse::setting::Spelling;
use xtce::{compile_with, try_compile_with, Options};

/// The readings of the other issues the mission reaches.
const OTHERS: &str = "message-container:with-base";

/// Each packet tried: the container it is decoded as, its bytes, and the
/// packet it is, its message where its criteria hold. Shared's are read
/// alike by every reading; Own's only by each-candidate.
const PACKETS: [(&str, [u8; 2], &str); 5] = [
    ("/Msg/Shared/Hdr", [1, 9], "/Msg/Shared/SA"),
    ("/Msg/Shared/Hdr", [2, 9], "/Msg/Shared/SB"),
    ("/Msg/Own/CX", [1, 7], "/Msg/Own/OX"),
    ("/Msg/Own/CX", [3, 7], "/Msg/Own/CX"),
    ("/Msg/Own/CY", [7, 2], "/Msg/Own/OY"),
];

/// Gives the flags of a reading.
///
/// # Arguments
///
/// * `reading` - The message-match-layout reading.
///
/// # Returns
///
/// The `--resolve-open` value, never freed, as the test options need.
fn flags(reading: &str) -> &'static str {
    let f = format!("message-match-layout:{reading},{OTHERS}");
    Box::leak(f.into_boxed_str())
}

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(
        top().join("tests/mission/message-match-layout.xtce"),
    )
    .unwrap()
}

/// Reads the mission with readings, and gives the refusal.
///
/// # Arguments
///
/// * `flags` - The `--resolve-open` readings.
///
/// # Returns
///
/// The refusal's text, as the command line words it.
fn refusal(flags: &'static str) -> String {
    match try_compile_with(&[&doc()], &Options::current(flags)) {
        Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{flags}: {}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("{flags}: compiled"),
    }
}

#[test]
fn reject_refuses_messages_the_readings_read_differently() {
    let got = refusal(flags("reject"));
    for m in ["OX", "OY"] {
        assert!(got.contains(&format!("message /Msg/Own/{m}:")), "{got}");
    }
    for m in ["SA", "SB"] {
        assert!(!got.contains(&format!("/Msg/Shared/{m}:")), "{got}");
    }
    assert!(got.contains("compare L"), "{got}");
    assert!(got.contains("(incomplete 21)"), "{got}");
    assert!(
        got.contains("message-match-layout:reject rejects it"),
        "{got}"
    );
    assert!(got.contains("each-candidate, shared-base"), "{got}");
}

#[test]
fn shared_base_refuses_a_value_outside_a_shared_base() {
    let got = refusal(flags("shared-base"));
    assert!(got.contains("message /Msg/Own/OX:"), "{got}");
    assert!(!got.contains("/Msg/Shared/SA:"), "{got}");
    assert!(
        got.contains("under --resolve-open message-match-layout:shared-base"),
        "{got}"
    );
    assert!(
        got.contains("--resolve-open message-match-layout:each-candidate"),
        "{got}"
    );
    let r = Resolutions::parse(["message-match-layout:tcsxtce-0"]).unwrap();
    assert_eq!(r.get("message-match-layout"), "each-candidate");
}

#[test]
fn an_abstract_base_of_a_message_is_named_when_refused() {
    // CB made abstract, and taking K below 2 as CA does, so that the two
    // may both match (undefined 24, refused by default): only message SB
    // derives from CB, and the refusal must still name CB, not give an
    // empty list.
    let d = doc()
        .replace(
            r#"<SequenceContainer name="CB">"#,
            r#"<SequenceContainer name="CB" abstract="true">"#,
        )
        .replace(
            "comparisonOperator=\"&gt;=\"",
            "comparisonOperator=\"&lt;\"",
        );
    match try_compile_with(&[&d], &Options::current(flags("each-candidate"))) {
        Err(Error::Unsupported(m)) => {
            let got = m.render(Spelling::CommandLine);
            assert!(got.contains("/Msg/Shared/CB: container"), "{got}");
            assert!(got.contains("(undefined 24)"), "{got}");
        }
        Err(e) => panic!("{}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("compiled"),
    }
}

#[test]
fn the_run_time_codec_tests_each_message_in_its_own_container() {
    for reading in ["each-candidate", "tcsxtce-0"] {
        let f = flags(reading);
        let r = Resolutions::parse(f.split(',')).unwrap();
        let m = dynxtce::Mission::read_from_with(
            [("message-match-layout.xtce", doc().as_bytes())],
            &r,
        )
        .unwrap_or_else(|e| panic!("{f}: {e}"));
        for (c, bytes, want) in PACKETS {
            let c = m.container(m.top(), c).unwrap();
            let mut scratch = m.scratch();
            let n = m.classify(c, &bytes, &mut scratch).unwrap();
            assert_eq!(m.path_of_node(n), want, "{f}");
        }
    }
    // The other readings refuse Own's messages.
    for reading in ["reject", "shared-base"] {
        let f = flags(reading);
        let r = Resolutions::parse(f.split(',')).unwrap();
        assert!(dynxtce::Mission::read_from_with(
            [("message-match-layout.xtce", doc().as_bytes())],
            &r,
        )
        .is_err());
    }
}

#[test]
fn the_generated_rust_tests_each_message_in_its_own_container() {
    use mml::{CXKind, CYKind, HdrKind};
    assert!(matches!(HdrKind::decode(&[1, 9]), Ok(HdrKind::SA(_))));
    assert!(matches!(HdrKind::decode(&[2, 9]), Ok(HdrKind::SB(_))));
    assert!(matches!(CXKind::decode(&[1, 7]), Ok(CXKind::OX(_))));
    assert!(matches!(CXKind::decode(&[3, 7]), Ok(CXKind::CX(_))));
    assert!(matches!(CYKind::decode(&[7, 2]), Ok(CYKind::OY(_))));
    // Encoding a message writes the value its criteria fix.
    assert_eq!(mml::OX { x: 7 }.to_bytes().unwrap(), [1, 7]);
    assert_eq!(mml::OY { y: 7 }.to_bytes().unwrap(), [7, 2]);
}

/// Prints, for each of [`PACKETS`], 1 if the generated C decodes it as
/// the packet it is, by its kind's tag.
const C_MAIN: &str = r#"int main(void) {
	uint8_t d[2];
	sat_HdrKind h;
	sat_CXKind x;
	sat_CYKind y;
	d[0] = 1; d[1] = 9;
	if (sat_HdrKind_decode(&h, d, 2, NULL) != 0) return 1;
	printf("%d\n", h.tag == sat_HdrKind_SA_tag);
	d[0] = 2;
	if (sat_HdrKind_decode(&h, d, 2, NULL) != 0) return 1;
	printf("%d\n", h.tag == sat_HdrKind_SB_tag);
	d[0] = 1; d[1] = 7;
	if (sat_CXKind_decode(&x, d, 2, NULL) != 0) return 1;
	printf("%d\n", x.tag == sat_CXKind_OX_tag);
	d[0] = 3;
	if (sat_CXKind_decode(&x, d, 2, NULL) != 0) return 1;
	printf("%d\n", x.tag == sat_CXKind_CX_tag);
	d[0] = 7; d[1] = 2;
	if (sat_CYKind_decode(&y, d, 2, NULL) != 0) return 1;
	printf("%d\n", y.tag == sat_CYKind_OY_tag);
	return 0;
}
"#;

#[test]
fn the_generated_c_tests_each_message_in_its_own_container() {
    let m = compile_with(&[&doc()], &Options::current(flags("each-candidate")));
    let code = c::emit(&m, "message-match-layout.xtce", Some("sat_")).unwrap();
    if let Some(got) = run_c(&code, C_MAIN) {
        assert_eq!(got, "1\n1\n1\n1\n1\n");
    }
}

#[test]
fn the_generated_python_tests_each_message_in_its_own_container() {
    let mut script = String::from("import sat\n");
    for (c, bytes, _) in PACKETS {
        let kind = format!("{}Kind", c.rsplit('/').next().unwrap());
        script.push_str(&format!(
            "print(type(sat.{kind}.decode(bytes({bytes:?}))).__name__)\n"
        ));
    }
    let m = compile_with(&[&doc()], &Options::current(flags("each-candidate")));
    let code = python::emit(&m, "message-match-layout.xtce").unwrap();
    let Some(out) = support::run_python(&code, &script) else {
        return;
    };
    let want: Vec<&str> = PACKETS
        .iter()
        .map(|(_, _, w)| w.rsplit('/').next().unwrap())
        .collect();
    assert_eq!(out.lines().collect::<Vec<_>>(), want);
}
