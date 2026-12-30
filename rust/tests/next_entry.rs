//! Code generated from `tests/mission/next-entry.xtce`, whose entries are
//! located from the next entry: tcs-xtce warns of each container that
//! uses such a location, as XTCE 1.2 and 1.3 propose it for deprecation.
//! The Makefile generates its Rust, comparing the warnings with
//! `tests/mission/next-entry.stderr` so that the build doesn't show them;
//! its C and Python are generated here. The run-time codec's tests of the
//! same locations are in tcsxtce-parse's `tests/end_locations.rs`. One
//! test generates Python from a document of its own, [`CONDITIONAL`],
//! whose entry located from the next entry has an IncludeCondition.

mod support;

#[path = "mission/next_entry.rs"]
mod next;

use next::{NextBack, NextIndirect, NextPair, NextSized, NiNames, NsNames};
use std::process::Command;
use tcsxtce::packet::Packet;

/// The warning tcs-xtce gives for each container, after its name.
const DEPRECATED: &str = ": entries located from the next entry \
    (referenceLocation=\"nextEntry\"), which XTCE 1.2 and 1.3 propose for \
    deprecation and say should be avoided: locate each from the \
    container's start or the previous entry instead";

/// Runs tcs-xtce on the mission, writing the code to standard output.
///
/// # Arguments
///
/// * `lang` - The language: `c`, `rust` or `python`.
///
/// # Returns
///
/// The code, and what tcs-xtce wrote to standard error.
///
/// # Panics
///
/// If tcs-xtce fails.
fn generate(lang: &str) -> (String, String) {
    let mission = support::top().join("tests/mission/next-entry.xtce");
    // The readings tcs-xtce 0 took by default for the issues the mission
    // reaches, as the Makefile's NEXT_RES gives them.
    let out = Command::new(env!("CARGO_BIN_EXE_tcs-xtce"))
        .arg(&mission)
        .args(["-", "--lang", lang])
        .args(["--resolve-open", "overlap:overwrite,unused-bits:unchecked"])
        .output()
        .unwrap();
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(out.status.success(), "{lang}: {err}");
    (String::from_utf8(out.stdout).unwrap(), err)
}

#[test]
fn each_container_using_next_entry_is_warned_of() {
    for lang in ["c", "rust", "python"] {
        let (_, err) = generate(lang);
        let want: Vec<String> =
            ["NextBack", "NextPair", "NextIndirect", "NextSized"]
                .iter()
                .map(|c| {
                    format!(
                        "tcs-xtce: warning: container /Next/{c}{DEPRECATED}"
                    )
                })
                .collect();
        let got: Vec<&str> = err.lines().collect();
        assert_eq!(got, want, "{lang}");
    }
}

#[test]
fn the_generated_c_compiles_as_c_and_cxx() {
    let (code, _) = generate("c");
    if support::have_cc() {
        support::assert_compiles(&code, &["c", "c++"]);
    }
}

/// Encodes and decodes each packet in the generated Python, printing the
/// bytes and whether decoding gives the packet back.
const SCRIPT: &str = r#"
for n in (8, 16):
    p = sat.NextBack(nb_n=n, nb_a=0x11, nb_b=0x22)
    b = p.to_bytes()
    print(b.hex(), sat.NextBack.decode(b) == p)
p = sat.NextPair(np_a=0x11, np_blob=bytes([0xBB, 0xCC]), np_b=0x22)
b = p.to_bytes()
print(b.hex(), sat.NextPair.decode(b) == p)
for h in ("00110022", "80220022"):
    b = bytes.fromhex(h)
    p = sat.NextIndirect.decode(b)
    print(p.ni_a, p.ni_b, p.to_bytes() == b)
"#;

#[test]
fn the_generated_python_places_entries_back_from_the_next() {
    // Before, every packet was refused: NbA's distance is NbN's, NpBox
    // goes back from NpB, located from the packet's end, and NextIndirect's
    // indirect entry holds one of two parameters.
    let (code, _) = generate("python");
    let Some(out) =
        support::run_python(&code, &format!("import sat\n{SCRIPT}"))
    else {
        return;
    };
    // NbB is at bit 40, and NbA ends NbN bits before it; NpBox, NpA then
    // NpBlob of NpN (16) bits, ends 8 bits before NpB, the last byte; NiA
    // or NiB ends 8 bits before NiZ, at bit 24.
    let got: Vec<&str> = out.lines().collect();
    assert_eq!(
        got,
        [
            "080000110022 True",
            "100011000022 True",
            "1011bbcc0022 True",
            "17 None True",
            "None 34 True",
        ]
    );
}

#[test]
fn the_generated_rust_goes_back_by_the_distance_a_value_gives() {
    // NbB is at bit 40; NbA ends NbN bits before it.
    for (n, bytes) in [
        (8, [8, 0, 0, 0x11, 0, 0x22]),
        (16, [16, 0, 0x11, 0, 0, 0x22]),
    ] {
        let p = NextBack {
            nb_n: n,
            nb_a: 0x11,
            nb_b: 0x22,
        };
        assert_eq!(p.to_bytes().unwrap(), bytes);
        assert_eq!(NextBack::decode(&bytes).unwrap(), p);
    }
}

#[test]
fn the_generated_rust_goes_back_from_the_packets_last_byte() {
    // NpB is the last byte; NpBox, NpA then NpBlob of NpN bits, ends 8
    // bits before it.
    let p = NextPair {
        np_a: 0x11,
        np_blob: vec![0xbb, 0xcc],
        np_b: 0x22,
    };
    let bytes = [16, 0x11, 0xbb, 0xcc, 0, 0x22];
    assert_eq!(p.to_bytes().unwrap(), bytes);
    assert_eq!(NextPair::decode(&bytes).unwrap(), p);
}

/// A packet C of G, then X, there when G is 1 and ending where Z starts,
/// then Z, at bit 16.
const CONDITIONAL: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214" name="Cond">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="G" parameterTypeRef="U8"/>
      <Parameter name="X" parameterTypeRef="U8"/>
      <Parameter name="Z" parameterTypeRef="U8"/>
    </ParameterSet>
    <ContainerSet>
      <SequenceContainer name="C">
        <EntryList>
          <ParameterRefEntry parameterRef="G"/>
          <ParameterRefEntry parameterRef="X">
            <LocationInContainerInBits referenceLocation="nextEntry">
              <FixedValue>0</FixedValue>
            </LocationInContainerInBits>
            <IncludeCondition>
              <Comparison parameterRef="G" value="1"/>
            </IncludeCondition>
          </ParameterRefEntry>
          <ParameterRefEntry parameterRef="Z">
            <LocationInContainerInBits referenceLocation="containerStart">
              <FixedValue>16</FixedValue>
            </LocationInContainerInBits>
          </ParameterRefEntry>
        </EntryList>
      </SequenceContainer>
    </ContainerSet>
  </TelemetryMetaData>
</SpaceSystem>
"#;

#[test]
fn the_generated_python_places_a_conditional_entry_from_the_next() {
    // Before, X was refused as having no entry after it, though Z
    // follows it.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cond.xtce");
    std::fs::write(&path, CONDITIONAL).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_tcs-xtce"))
        .arg(&path)
        .args(["-", "--lang", "python"])
        .args(["--resolve-open", "overlap:overwrite,unused-bits:unchecked"])
        .output()
        .unwrap();
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(out.status.success(), "{err}");
    let code = String::from_utf8(out.stdout).unwrap();
    let script = r#"
for b in (bytes([1, 0x11, 0x22]), bytes([0, 0, 0x22])):
    p = sat.C.decode(b)
    print(p.x, p.z, p.to_bytes() == b)
"#;
    let Some(got) =
        support::run_python(&code, &format!("import sat\n{script}"))
    else {
        return;
    };
    // G 1: X ends where Z starts; G 0: no X, and Z still at bit 16.
    let got: Vec<&str> = got.lines().collect();
    assert_eq!(got, ["17 34 True", "None 34 True"]);
}

/// Runs tcs-xtce on a document of its own, writing the code to standard
/// output.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `lang`    - The language: `c`, `rust` or `python`.
/// * `resolve` - The `--resolve-open` readings.
///
/// # Returns
///
/// The code.
///
/// # Errors
///
/// What tcs-xtce wrote to standard error, if it failed.
fn generate_doc(
    text: &str,
    lang: &str,
    resolve: &str,
) -> Result<String, String> {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("doc.xtce");
    std::fs::write(&path, text).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_tcs-xtce"))
        .arg(&path)
        .args(["-", "--lang", lang, "--resolve-open", resolve])
        .output()
        .unwrap();
    if out.status.success() {
        Ok(String::from_utf8(out.stdout).unwrap())
    } else {
        Err(String::from_utf8(out.stderr).unwrap())
    }
}

#[test]
fn an_entry_before_one_that_follows_on_is_refused_in_every_language() {
    // X's next entry, Z, follows X with no location of its own, so X's
    // location has no fixed address to count back from (660.1-G-2
    // 5.3.2.2.5). tcs-xtce once read the distance as the gap between them.
    let text = CONDITIONAL
        .replace(
            r#"            <IncludeCondition>
              <Comparison parameterRef="G" value="1"/>
            </IncludeCondition>
"#,
            "",
        )
        .replace(
            r#"<ParameterRefEntry parameterRef="Z">
            <LocationInContainerInBits referenceLocation="containerStart">
              <FixedValue>16</FixedValue>
            </LocationInContainerInBits>
          </ParameterRefEntry>"#,
            r#"<ParameterRefEntry parameterRef="Z"/>"#,
        );
    assert!(!text.contains("IncludeCondition") && !text.contains("16"));
    for lang in ["c", "rust", "python"] {
        let err =
            generate_doc(&text, lang, "unused-bits:unchecked").expect_err(lang);
        assert!(
            err.contains("where the next entry has no fixed address"),
            "{lang}: {err}"
        );
    }
}

#[test]
fn the_generated_rust_goes_back_over_an_indirect_entry() {
    // NiA and NiB are both 8 bits, so that whichever NiSel names ends 8
    // bits before NiZ, at bit 24. tcs-xtce once refused the entry, as
    // though its size couldn't be told before reading it.
    for (sel, a, b, bytes) in [
        (NiNames::NI_A, Some(0x11), None, [0x00, 0x11, 0, 0x22]),
        (NiNames::NI_B, None, Some(0x11), [0x80, 0x11, 0, 0x22]),
    ] {
        let p = NextIndirect {
            ni_sel: sel,
            ni_a: a,
            ni_b: b,
            ni_z: 0x22,
        };
        assert_eq!(p.to_bytes().unwrap(), bytes);
        assert_eq!(NextIndirect::decode(&bytes).unwrap(), p);
    }
}

/// NextSized packets that decode: NsSel's label, NsD, the bytes, and the
/// value of the parameter NsSel names. Each parameter ends NsD bits
/// before NsZ, 0x5a at bit 32: NsX (8 bits) at bit 24, NsQ (7) at 25,
/// NsP (1) at 31, and NsY (4), with NsD 4, at 24.
const SIZED: [(&str, u8, [u8; 5], u8); 4] = [
    ("NsX", 0, [0x00, 0x00, 0x00, 0x2a, 0x5a], 42),
    ("NsQ", 0, [0x00, 0x40, 0x00, 0x21, 0x5a], 33),
    ("NsP", 0, [0x00, 0x80, 0x00, 0x01, 0x5a], 1),
    ("NsY", 4, [0x04, 0xc0, 0x00, 0xb0, 0x5a], 11),
];

/// A NextSized packet that fails: NsD 16 would put NsX, 8 bits, at bit
/// 8, over NsSel, which ends at bit 10. Where it starts is a value's
/// doing, so that overlap doesn't cover it: it fails with BadPosition,
/// in decoding and in encoding (the user's decision Q-333-1,
/// 2026-12-27).
const SIZED_OVER: [u8; 5] = [0x10, 0x00, 0x2a, 0x00, 0x5a];

#[test]
fn the_generated_rust_goes_back_by_the_size_of_the_parameter_chosen() {
    // tcs-xtce once refused the entry, as its choices differ in size.
    for (label, d, bytes, v) in SIZED {
        let mut p = NextSized {
            ns_d: d,
            ns_sel: NsNames::NS_X,
            ns_x: None,
            ns_q: None,
            ns_p: None,
            ns_y: None,
            ns_z: 0x5a,
        };
        match label {
            "NsX" => p.ns_x = Some(v),
            "NsQ" => (p.ns_sel, p.ns_q) = (NsNames::NS_Q, Some(v)),
            "NsP" => (p.ns_sel, p.ns_p) = (NsNames::NS_P, Some(v)),
            _ => (p.ns_sel, p.ns_y) = (NsNames::NS_Y, Some(v)),
        }
        assert_eq!(p.to_bytes().unwrap(), bytes, "{label}");
        assert_eq!(NextSized::decode(&bytes).unwrap(), p, "{label}");
    }
    let e = NextSized::decode(&SIZED_OVER).unwrap_err();
    assert!(format!("{e:?}").contains("BadPosition"), "{e:?}");
    let p = NextSized {
        ns_d: 16,
        ns_sel: NsNames::NS_X,
        ns_x: Some(0x2a),
        ns_q: None,
        ns_p: None,
        ns_y: None,
        ns_z: 0x5a,
    };
    let e = p.to_bytes().unwrap_err();
    assert!(format!("{e:?}").contains("BadPosition"), "{e:?}");
}

#[test]
fn the_generated_c_goes_back_by_the_size_of_the_parameter_chosen() {
    let (code, _) = generate("c");
    // Decodes each packet, prints the parameter NsSel names, and encodes
    // it again, printing whether that gives the packet back; then prints
    // the error codes of decoding and encoding the one that fails.
    let mut main = String::from(
        "#include <string.h>\n\
         #define SHOW(F, ...) do { \\\n\
         \tstatic const uint8_t d[] = { __VA_ARGS__ }; \\\n\
         \tuint8_t b[8]; size_t n = 0; \\\n\
         \tnext_NextSized p; \\\n\
         \tif (next_NextSized_decode(&p, d, sizeof d, NULL) != 0) \\\n\
         \t\treturn 1; \\\n\
         \tif (!p.has_##F) \\\n\
         \t\treturn 2; \\\n\
         \tif (next_NextSized_encode(&p, b, sizeof b, &n, NULL) != 0) \\\n\
         \t\treturn 3; \\\n\
         \tprintf(\"%u %d\\n\", (unsigned)p.F, \\\n\
         \t\tn == sizeof d && memcmp(b, d, n) == 0); \\\n\
         } while (0)\n\
         int main(void) {\n",
    );
    for (label, _, bytes, _) in SIZED {
        let field = match label {
            "NsX" => "ns_x",
            "NsQ" => "ns_q",
            "NsP" => "ns_p",
            _ => "ns_y",
        };
        let bytes: Vec<String> = bytes.iter().map(u8::to_string).collect();
        main.push_str(&format!("\tSHOW({field}, {});\n", bytes.join(", ")));
    }
    let over: Vec<String> = SIZED_OVER.iter().map(u8::to_string).collect();
    main.push_str(&format!(
        "\t{{\n\
         \t\tstatic const uint8_t d[] = {{ {} }};\n\
         \t\tuint8_t b[8]; size_t n = 0;\n\
         \t\tnext_NextSized p;\n\
         \t\tnext_NextSized_init(&p);\n\
         \t\tprintf(\"%d\\n\", next_NextSized_decode(&p, d, sizeof d, \
         NULL) == XTCE_PK_BAD_POSITION);\n\
         \t\tnext_NextSized_init(&p);\n\
         \t\tp.ns_d = 16; p.has_ns_x = true; p.ns_x = 0x2a;\n\
         \t\tp.ns_z = 0x5a;\n\
         \t\tprintf(\"%d\\n\", next_NextSized_encode(&p, b, sizeof b, \
         &n, NULL) == XTCE_PK_BAD_POSITION);\n\
         \t}}\n\
         \treturn 0;\n}}\n",
        over.join(", ")
    ));
    let Some(got) = support::run_c(&code, &main) else {
        return;
    };
    let got: Vec<&str> = got.lines().collect();
    assert_eq!(got, ["42 1", "33 1", "1 1", "11 1", "1", "1"]);
}

#[test]
fn the_generated_python_goes_back_by_the_size_of_the_parameter_chosen() {
    let (code, _) = generate("python");
    let mut script =
        String::from("import sat\nfrom tcsxtce.packet import PacketError\n");
    for (label, _, bytes, _) in SIZED {
        let field = match label {
            "NsX" => "ns_x",
            "NsQ" => "ns_q",
            "NsP" => "ns_p",
            _ => "ns_y",
        };
        let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        script.push_str(&format!(
            "b = bytes.fromhex('{hex}')\n\
             p = sat.NextSized.decode(b)\n\
             print(p.{field}, p.to_bytes() == b)\n"
        ));
    }
    let hex: String = SIZED_OVER.iter().map(|b| format!("{b:02x}")).collect();
    script.push_str(&format!(
        "try:\n\
         \x20   sat.NextSized.decode(bytes.fromhex('{hex}'))\n\
         except PacketError as e:\n\
         \x20   print(e.kind)\n\
         try:\n\
         \x20   sat.NextSized(ns_d=16, ns_sel=sat.NsNames.NS_X, ns_x=0x2a,\n\
         \x20                 ns_z=0x5a).to_bytes()\n\
         except PacketError as e:\n\
         \x20   print(e.kind)\n"
    ));
    let Some(out) = support::run_python(&code, &script) else {
        return;
    };
    let got: Vec<&str> = out.lines().collect();
    assert_eq!(
        got,
        [
            "42 True",
            "33 True",
            "1 True",
            "11 True",
            "BadPosition",
            "BadPosition",
        ]
    );
}
