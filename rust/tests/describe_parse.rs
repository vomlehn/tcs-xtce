//! Tests of reading canonical text back (docs/tcs-xtce.rst, "Reading
//! canonical text back"): `FromStr` in Rust, `_parse` in C and `parse` in
//! Python, with the value after a label that names several values.
//!
//! `tests/packet_check.sh` reads every decoded packet of the demo's
//! vectors, and thousands of random ones, back from its text in every
//! language too.

#[path = "mission/demo.rs"]
mod demo;
mod support;

use demo::*;
use tcsxtce::packet::ScanErrorKind;

/// A Housekeeping packet with a value in every field, a mode the label
/// `Error` names with 15 others.
///
/// # Returns
///
/// The packet.
fn housekeeping() -> Housekeeping {
    Housekeeping {
        sec_hdr_flag: true,
        seq_flags: SeqFlagsType::UNSEGMENTED,
        seq_count: 42,
        mode: ModeType(17),
        temperature: 25.25,
        battery_voltage: -1e-5,
        bus_current: 1.5e16,
        uptime: u32::MAX,
        attitude: f64::INFINITY,
        delta: i16::MIN,
        offset: -5,
        trim: -3,
        ..Default::default()
    }
}

/// The text Housekeeping's describe writes for [`housekeeping`].
const HOUSEKEEPING: &str = "Housekeeping{version=0, sec_hdr_flag=true, \
    seq_flags=Unsegmented, seq_count=42, packet_length=0, mode=Error(17), \
    temperature=25.25, battery_voltage=-1e-05, charging=false, \
    bus_current=1.5e+16, uptime=4294967295, attitude=INF, delta=-32768, \
    offset=-5, trim=-3}";

#[test]
fn rust_reads_its_text_back() {
    let hk = housekeeping();
    assert_eq!(hk.to_string(), HOUSEKEEPING);
    assert_eq!(HOUSEKEEPING.parse::<Housekeeping>().unwrap(), hk);
    // A kind reads the member its name names.
    let kind: CCSDSPacketKind = HOUSEKEEPING.parse().unwrap();
    assert_eq!(kind, CCSDSPacketKind::Housekeeping(hk));
    // Strings, binary values, arrays, aggregates and absent values.
    let event = Event {
        origin: "OR\"\\\u{1}".into(),
        message: "é".into(),
        data_: vec![0xde, 0xad],
        coarse_time: Some(1.5),
        ..Default::default()
    };
    assert_eq!(event.to_string().parse::<Event>().unwrap(), event);
    let targets = Targets {
        start: PositionType { x: 1, y: -1 },
        targets: vec![TargetType {
            mode: ModeType::SCIENCE,
            name_: "a, b}".into(),
            ..Default::default()
        }],
        home: None,
        ..Default::default()
    };
    let text = targets.to_string();
    assert!(text.contains("targets=[{id_=0, mode=Science, name_=\"a, b}\""));
    assert_eq!(text.parse::<Targets>().unwrap(), targets);
}

#[test]
fn rust_refuses_other_text() {
    let refused = |text: &str| text.parse::<Housekeeping>().unwrap_err();
    let swap = |from: &str, to: &str| HOUSEKEEPING.replacen(from, to, 1);
    // A label that names several values needs the value, one it names; a
    // number a label names is written as the label.
    let e = refused(&swap("Error(17)", "Error"));
    assert_eq!(e.kind, ScanErrorKind::LabelValue);
    assert_eq!(refused(&swap("Error(17)", "Error(3)")).kind, e.kind);
    assert_eq!(
        refused(&swap("Error(17)", "17")).kind,
        ScanErrorKind::Listed
    );
    // Integers and floats only as describe writes them.
    for (from, to) in [
        ("seq_count=42", "seq_count=042"),
        ("seq_count=42", "seq_count=+42"),
        ("seq_count=42", "seq_count=42O"),
        ("trim=-3", "trim=-300"),
        ("seq_count=42", "seq_count=65536"),
        ("temperature=25.25", "temperature=25.250"),
        ("bus_current=1.5e+16", "bus_current=1.5e16"),
        ("attitude=INF", "attitude=inf"),
    ] {
        let e = refused(&swap(from, to));
        assert!(
            matches!(e.kind, ScanErrorKind::Integer | ScanErrorKind::Float),
            "{to}: {e}"
        );
    }
    // Spaces, separators and trailing text describe doesn't write.
    let e = refused(&swap(", seq_flags", ",  seq_flags"));
    assert_eq!((e.kind, e.at), (ScanErrorKind::Text, 41));
    assert_eq!(
        e.to_string(),
        "at byte 41 of the text, in `seq_flags`: expected `, seq_flags=`, \
         but found `,  seq_flags=Unsegmented...`"
    );
    let e = refused(&format!("{HOUSEKEEPING} "));
    assert_eq!(e.kind, ScanErrorKind::Trailing);
    // A kind refuses a name none of its packets has.
    let e = HOUSEKEEPING
        .replacen("Housekeeping", "Housekeeper", 1)
        .parse::<CCSDSPacketKind>()
        .unwrap_err();
    assert_eq!(e.kind, ScanErrorKind::Packet);
}

/// A C program reading the demo's Housekeeping text back, printing what
/// `_describe` writes of it, then the error of each text refused.
const C_MAIN: &str = r#"
static void parse(const char* text) {
	demo_Housekeeping hk;
	xtce_pk_scan_error err;
	char buf[1024];
	if (demo_Housekeeping_parse(&hk, text, strlen(text), &err) == 0) {
		demo_Housekeeping_describe(&hk, buf, sizeof buf);
	} else {
		xtce_pk_scan_error_message(&err, buf, sizeof buf);
	}
	printf("%s\n", buf);
}

int main(void) {
	demo_CCSDSPacketKind k;
	char buf[1024];
	parse(TEXT);
	parse("Housekeeping{version=0, sec_hdr_flag=yes}");
	if (demo_CCSDSPacketKind_parse(&k, TEXT, strlen(TEXT), NULL) != 0 ||
	    k.tag != demo_CCSDSPacketKind_Housekeeping_tag)
		return 1;
	demo_CCSDSPacketKind_describe(&k, buf, sizeof buf);
	printf("%s\n", buf);
	return 0;
}
"#;

#[test]
fn c_reads_its_text_back() {
    let main = format!(
        "#include <string.h>\n#define TEXT {}\n{C_MAIN}",
        quoted(HOUSEKEEPING)
    );
    let Some(out) = support::run_c(&support::generate_demo("c"), &main) else {
        return;
    };
    assert_eq!(
        out,
        format!(
            "{HOUSEKEEPING}\nat byte 37 of the text, in `sec_hdr_flag`: \
             expected `true` or `false`, but found `yes}}`\n{HOUSEKEEPING}\n"
        )
    );
}

#[test]
fn python_reads_its_text_back() {
    let script = format!(
        "import sat\n\
         from tcsxtce.packet import ScanError\n\
         text = {}\n\
         hk = sat.Housekeeping.parse(text)\n\
         print(hk.describe())\n\
         print(sat.CCSDSPacketKind.parse(text) == hk)\n\
         try:\n    sat.Housekeeping.parse(text.replace('Error(17)', '17'))\n\
         except ScanError as e:\n    print(e)\n",
        quoted(HOUSEKEEPING)
    );
    let Some(out) =
        support::run_python(&support::generate_demo("python"), &script)
    else {
        return;
    };
    assert_eq!(
        out,
        format!(
            "{HOUSEKEEPING}\nTrue\nat byte 102 of the text, in `mode`: \
             expected the label enumeration `/Demo/ModeType` gives this \
             number, which describe writes in place of the number, but \
             found `17, temperature=25.25, b...`\n"
        )
    );
}

/// Quotes text as a C or Python string literal: in double quotes, with
/// `"` and `\` escaped.
///
/// # Arguments
///
/// * `s` - The text, which has no control characters.
///
/// # Returns
///
/// The literal.
fn quoted(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// A mission whose enumeration has labels describe must quote: one that
/// reads as a number, `none`, one with a space, and one with a quote,
/// separators and a range; and one it writes bare.
const ODD: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214" name="Odd">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <EnumeratedParameterType name="OddType">
        <IntegerDataEncoding sizeInBits="8"/>
        <EnumerationList>
          <Enumeration value="0" label="2"/>
          <Enumeration value="1" label="none"/>
          <Enumeration value="2" label="LOW POWER"/>
          <Enumeration value="3" maxValue="4" label="a&quot;b,}"/>
          <Enumeration value="5" label="OK_2"/>
        </EnumerationList>
      </EnumeratedParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="Mode" parameterTypeRef="OddType"/>
    </ParameterSet>
    <ContainerSet>
      <SequenceContainer name="Labelled">
        <EntryList>
          <ParameterRefEntry parameterRef="Mode"/>
        </EntryList>
      </SequenceContainer>
    </ContainerSet>
  </TelemetryMetaData>
</SpaceSystem>
"#;

/// What describe writes for [`ODD`]'s mode 0 to 6, each read back.
const ODD_TEXT: &str = "Labelled{mode=\"2\"}\nLabelled{mode=\"none\"}\n\
    Labelled{mode=\"LOW POWER\"}\nLabelled{mode=\"a\\\"b,}\"(3)}\n\
    Labelled{mode=\"a\\\"b,}\"(4)}\nLabelled{mode=OK_2}\n\
    Labelled{mode=6}\n";

/// Generates [`ODD`]'s code.
///
/// # Arguments
///
/// * `lang` - `c` or `python`.
///
/// # Returns
///
/// The code.
///
/// # Panics
///
/// If tcs-xtce fails.
fn odd(lang: &str) -> String {
    let d = tempfile::tempdir().unwrap();
    let mission = d.path().join("odd.xtce");
    std::fs::write(&mission, ODD).unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_tcs-xtce"))
        .arg(&mission)
        .args([
            "-",
            "--lang",
            lang,
            "--resolve-open",
            "unlisted-enum:accept",
        ])
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{lang}: {err}");
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn c_quotes_labels_that_need_it() {
    let main = r#"
#include <string.h>
int main(void) {
	int v;
	for (v = 0; v <= 6; ++v) {
		odd_Labelled p, q;
		char a[128], b[128];
		odd_Labelled_init(&p);
		p.mode = (odd_OddType)v;
		odd_Labelled_describe(&p, a, sizeof a);
		if (odd_Labelled_parse(&q, a, strlen(a), NULL) != 0)
			return 1;
		odd_Labelled_describe(&q, b, sizeof b);
		if (strcmp(a, b) != 0 || q.mode != p.mode)
			return 2;
		printf("%s\n", a);
	}
	return 0;
}
"#;
    let Some(out) = support::run_c(&odd("c"), main) else {
        return;
    };
    assert_eq!(out, ODD_TEXT);
}

#[test]
fn python_quotes_labels_that_need_it() {
    let script = "import sat\n\
        from tcsxtce.packet import enum_value\n\
        for v in range(7):\n    \
            p = sat.Labelled(mode=enum_value(sat.OddType, v))\n    \
            t = p.describe()\n    \
            assert sat.Labelled.parse(t) == p, t\n    \
            print(t)\n";
    let Some(out) = support::run_python(&odd("python"), script) else {
        return;
    };
    assert_eq!(out, ODD_TEXT);
}
