//! Tests of `--resolve-open invert-target` (undefined 29), what a
//! stream's `inverted` and its AutoInvert invert: its `reject`, which
//! refuses a stream whose line code decodes a bit from a change of level
//! when it is inverted or has an AutoInvert; `levels`, which inverts the
//! levels before decoding; and `decoded-bits`, which complements the bits
//! decoded. Each reading is tried in the run-time codec and in the
//! generated C and Python, on an inverted NRZ-M stream and on a Bi-phase-M
//! stream with an AutoInvert, and the generated Rust is checked to give
//! the runtime the reading, which the runtime's own tests try.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

use std::sync::Arc;
use support::run_c;
use tcs_xtce::emit::{c, python, rust};
use tcsxtce_parse::dynxtce::{self, Resolutions};
use tcsxtce_parse::model::Error;
use tcsxtce_parse::setting::Spelling;
use xtce::{compile_with, try_compile_with, Options};

/// The readings of the sync strategy and the AutoInvert the documents are
/// read with, besides `invert-target`'s.
const SYNC: &str = "sync-check:consecutive,auto-invert-count:bits-searched,\
                    auto-invert-lock-loss:keep";

/// The frames the streams carry: each two bytes, the sync pattern A5 and a
/// byte of data.
const FRAMES: [u8; 8] = [0xa5, 0x11, 0xa5, 0x22, 0xa5, 0x33, 0xa5, 0x44];

/// Gives a document with one stream of 16-bit frames, each the
/// parameters Sync and Data.
///
/// # Arguments
///
/// * `stream` - The stream's XML.
///
/// # Returns
///
/// The document.
fn doc_with(stream: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214" name="Inv">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="Sync" parameterTypeRef="U8"/>
      <Parameter name="Data" parameterTypeRef="U8"/>
    </ParameterSet>
    <ContainerSet>
      <SequenceContainer name="Frame">
        <EntryList>
          <ParameterRefEntry parameterRef="Sync"/>
          <ParameterRefEntry parameterRef="Data"/>
        </EntryList>
      </SequenceContainer>
    </ContainerSet>
    <StreamSet>{stream}</StreamSet>
  </TelemetryMetaData>
</SpaceSystem>
"#
    )
}

/// Gives a document with one fixed frame stream, Inv, of 16-bit frames
/// led by the 8-bit pattern A5, which two good patterns in a row lock.
///
/// # Arguments
///
/// * `attrs` - The stream's `pcmType` and `inverted`, as attributes.
/// * `extra` - What goes in its SyncStrategy before the SyncPattern.
///
/// # Returns
///
/// The document.
fn doc(attrs: &str, extra: &str) -> String {
    doc_with(&format!(
        r#"
      <FixedFrameStream name="Inv" frameLengthInBits="16" {attrs}>
        <ContainerRef containerRef="Frame"/>
        <SyncStrategy verifyToLockGoodFrames="2"
                      checkToLockGoodFrames="1">
          {extra}
          <SyncPattern pattern="A5" patternLengthInBits="8"/>
        </SyncStrategy>
      </FixedFrameStream>"#
    ))
}

/// Gives a document with one variable frame stream, V, with an
/// AutoInvert, which inverts nothing on a variable stream.
///
/// # Arguments
///
/// * `attrs` - The stream's `pcmType` and `inverted`, as attributes.
///
/// # Returns
///
/// The document.
fn variable(attrs: &str) -> String {
    doc_with(&format!(
        r#"
      <VariableFrameStream name="V" {attrs}>
        <ContainerRef containerRef="Frame"/>
        <SyncStrategy><AutoInvert/><Flag/></SyncStrategy>
      </VariableFrameStream>"#
    ))
}

/// The inverted NRZ-M stream.
///
/// # Returns
///
/// Its document.
fn nrzm_inverted() -> String {
    doc(r#"pcmType="NRZM" inverted="true""#, "")
}

/// The Bi-phase-M stream with an AutoInvert, which three frames' worth of
/// bits searched in vain invert.
///
/// # Returns
///
/// Its document.
fn biphase_m_auto() -> String {
    doc(
        r#"pcmType="BiPhaseM""#,
        r#"<AutoInvert badFramesToAutoInvert="3"/>"#,
    )
}

/// Gives the bits of bytes, most significant first.
///
/// # Arguments
///
/// * `bytes` - The bytes.
///
/// # Returns
///
/// The bits, each 0 or 1.
fn bits_of(bytes: &[u8]) -> Vec<u8> {
    bytes
        .iter()
        .flat_map(|b| (0..8).rev().map(move |i| (b >> i) & 1))
        .collect()
}

/// Packs levels into bytes, most significant first, the last byte padded
/// with zeros.
///
/// # Arguments
///
/// * `levels` - The levels, each 0 or 1.
///
/// # Returns
///
/// The bytes.
fn pack(levels: &[u8]) -> Vec<u8> {
    levels
        .chunks(8)
        .map(|c| c.iter().enumerate().fold(0, |a, (i, l)| a | l << (7 - i)))
        .collect()
}

/// Codes bits as NRZ-M levels, a one a change of level, from level 0, and
/// inverts the levels.
///
/// # Arguments
///
/// * `bits` - The bits.
///
/// # Returns
///
/// The inverted levels, packed into bytes.
fn nrzm_on_inverted_line(bits: &[u8]) -> Vec<u8> {
    let mut level = 0;
    let levels: Vec<u8> = bits
        .iter()
        .map(|b| {
            level ^= b;
            level ^ 1
        })
        .collect();
    pack(&levels)
}

/// Codes bits as Bi-phase-M levels: each bit two levels, a one a change
/// of level in mid bit.
///
/// # Arguments
///
/// * `bits` - The bits.
///
/// # Returns
///
/// The levels, packed into bytes.
fn biphase_m(bits: &[u8]) -> Vec<u8> {
    let mut level = 0;
    let levels: Vec<u8> = bits
        .iter()
        .flat_map(|b| {
            // A change of level at the start of every bit.
            level ^= 1;
            let first = level;
            level ^= b;
            [first, level]
        })
        .collect();
    pack(&levels)
}

/// The complement of each of some bytes.
///
/// # Arguments
///
/// * `bytes` - The bytes.
///
/// # Returns
///
/// Their complements.
fn complement(bytes: &[u8]) -> Vec<u8> {
    bytes.iter().map(|b| !b).collect()
}

/// Gives the streams of bytes tried on a document, each with the frames
/// each reading finds in it.
///
/// # Arguments
///
/// * `auto` - Whether the document is [`biphase_m_auto`], else
///            [`nrzm_inverted`].
///
/// # Returns
///
/// Each stream of bytes, the frames `levels` finds in it, and the frames
/// `decoded-bits` finds.
fn cases(auto: bool) -> Vec<(Vec<u8>, Vec<u8>, Vec<u8>)> {
    // A byte that leads every stream, so that NRZ-M's first bit, which
    // inverting the levels changes, is in no frame.
    let lead = [0u8];
    let plain: Vec<u8> = lead.iter().chain(&FRAMES).copied().collect();
    let flipped: Vec<u8> =
        lead.iter().copied().chain(complement(&FRAMES)).collect();
    let found = FRAMES[..6].to_vec();
    if auto {
        // Eight bytes of zeros, more than the 48 bits searched in vain
        // that invert the stream, then the frames: as they are, which
        // both readings find before the inversion; and complemented,
        // which only decoded-bits finds after it, as inverting the levels
        // of Bi-phase-M changes no bit.
        let zeros = [0u8; 8];
        let ahead = |frames: &[u8]| {
            let all: Vec<u8> = zeros.iter().chain(frames).copied().collect();
            biphase_m(&bits_of(&all))
        };
        vec![
            (biphase_m(&bits_of(&plain)), found.clone(), found.clone()),
            (ahead(&complement(&FRAMES)), vec![], found),
        ]
    } else {
        // The frames coded as NRZ-M on an inverted line, which levels
        // finds; and their complements, which decoded-bits finds.
        vec![
            (
                nrzm_on_inverted_line(&bits_of(&plain)),
                found.clone(),
                vec![],
            ),
            (nrzm_on_inverted_line(&bits_of(&flipped)), vec![], found),
        ]
    }
}

/// Gives the flags of a reading.
///
/// # Arguments
///
/// * `target` - The invert-target reading.
///
/// # Returns
///
/// The `--resolve-open` value, never freed, as the test options need.
fn flags(target: &str) -> &'static str {
    Box::leak(format!("{SYNC},invert-target:{target}").into_boxed_str())
}

/// Reads a document with readings, and gives the refusal.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - The `--resolve-open` readings.
///
/// # Returns
///
/// The refusal's text, as the command line words it.
fn refusal(text: &str, flags: &'static str) -> String {
    match try_compile_with(&[text], &Options::current(flags)) {
        Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{flags}: {}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("{flags}: compiled"),
    }
}

/// The documents each refusal test tries.
///
/// # Returns
///
/// Each document, whether it is [`biphase_m_auto`], and its name.
fn docs() -> [(String, bool, &'static str); 2] {
    [
        (nrzm_inverted(), false, "NRZ-M, inverted"),
        (biphase_m_auto(), true, "Bi-phase-M, AutoInvert"),
    ]
}

#[test]
fn reject_refuses_where_the_readings_differ() {
    let got = refusal(&nrzm_inverted(), SYNC);
    assert!(got.contains("/Inv/Inv"), "{got}");
    assert!(
        got.contains("pcmType=\"NRZM\" with inverted=\"true\""),
        "{got}"
    );
    assert!(got.contains("only the stream's first bit"), "{got}");
    assert!(got.contains("(undefined 29)"), "{got}");
    assert!(got.contains("invert-target:reject rejects it"), "{got}");
    assert!(got.contains("levels, decoded-bits"), "{got}");
    let got = refusal(&biphase_m_auto(), SYNC);
    assert!(
        got.contains("pcmType=\"BiPhaseM\" with an AutoInvert"),
        "{got}"
    );
    assert!(got.contains("changes no bit,"), "{got}");
    let both = doc(
        r#"pcmType="BiPhaseS" inverted="true""#,
        r#"<AutoInvert badFramesToAutoInvert="3"/>"#,
    );
    let got = refusal(&both, SYNC);
    assert!(got.contains("inverted=\"true\" and an AutoInvert"), "{got}");
    for pcm in ["NRZS", "BiPhaseS"] {
        let one = doc(&format!(r#"pcmType="{pcm}" inverted="true""#), "");
        let got = refusal(&one, SYNC);
        assert!(got.contains(&format!("pcmType=\"{pcm}\"")), "{got}");
    }
    // tcs-xtce 0 took no reading of it, so its pin rejects it.
    let r = Resolutions::parse(["invert-target:tcsxtce-0"]).unwrap();
    assert_eq!(r.get("invert-target"), "reject");
    refusal(
        &nrzm_inverted(),
        Box::leak(format!("all:tcsxtce-0,{SYNC}").into()),
    );
}

#[test]
fn reject_takes_what_the_readings_agree_on() {
    let auto = r#"<AutoInvert badFramesToAutoInvert="3"/>"#;
    let fine = [
        // NRZ-L's and Bi-phase-L's bits are their levels.
        doc(r#"pcmType="NRZL" inverted="true""#, auto),
        doc(r#"pcmType="BiPhaseL" inverted="true""#, auto),
        // Nothing is inverted.
        doc(r#"pcmType="NRZM""#, ""),
        doc(r#"pcmType="BiPhaseS" inverted="false""#, ""),
    ];
    for d in fine {
        let m = compile_with(&[&d], &Options::current(SYNC));
        assert!(!m.streams[0].get(&m.recs).invert_bits);
    }
    // A variable stream's AutoInvert inverts nothing, but its inverted
    // does.
    compile_with(&[&variable(r#"pcmType="NRZM""#)], &Options::current(SYNC));
    let got = refusal(&variable(r#"pcmType="NRZM" inverted="true""#), SYNC);
    assert!(
        got.contains("pcmType=\"NRZM\" with inverted=\"true\","),
        "{got}"
    );
}

#[test]
fn the_readings_set_what_the_runtime_inverts() {
    for (target, bits) in [("levels", false), ("decoded-bits", true)] {
        for (d, _, name) in docs() {
            let m = compile_with(&[&d], &Options::current(flags(target)));
            let st = m.streams[0].get(&m.recs);
            assert_eq!(st.invert_bits, bits, "{name}, {target}");
            // The generated Rust gives the runtime the reading.
            let code = rust::emit(&m, "inv.xtce", false);
            assert!(
                code.contains(&format!("invert_bits: {bits},")),
                "{name}, {target}"
            );
        }
    }
}

#[test]
fn the_run_time_codec_inverts_as_its_readings_say() {
    for target in ["levels", "decoded-bits"] {
        let f = flags(target);
        let r = Resolutions::parse(f.split(',')).unwrap();
        for (d, auto, name) in docs() {
            let m = Arc::new(
                dynxtce::Mission::read_from_with(
                    [("inv.xtce", d.as_bytes())],
                    &r,
                )
                .unwrap_or_else(|e| panic!("{f}: {e}")),
            );
            for (data, levels, bits) in cases(auto) {
                let mut s = m.stream("/Inv/Inv").unwrap();
                let mut got = Vec::new();
                s.push(&data, |frame| got.extend_from_slice(frame));
                let want = if target == "levels" { levels } else { bits };
                assert_eq!(got, want, "{name}, {target}");
            }
        }
    }
}

#[test]
fn the_generated_c_inverts_as_its_readings_say() {
    for target in ["levels", "decoded-bits"] {
        let f = flags(target);
        for (d, auto, name) in docs() {
            let m = compile_with(&[&d], &Options::current(f));
            let code = c::emit(&m, "inv.xtce", Some("sat_")).unwrap();
            let mut main = String::from(
                "static void show(void* ctx, const uint8_t* f, size_t n) {\n\
                 \t(void)ctx;\n\tfor (size_t i = 0; i < n; i++)\n\
                 \t\tprintf(\"%02x\", f[i]);\n}\n\nint main(void) {\n",
            );
            for (data, _, _) in cases(auto) {
                let bytes: Vec<String> =
                    data.iter().map(|b| format!("{b:#04x}")).collect();
                main.push_str(&format!(
                    "\t{{\n\t\tstatic const uint8_t d[] = {{{}}};\n\
                     \t\tsat_InvStream s;\n\t\tsat_InvStream_init(&s);\n\
                     \t\tsat_InvStream_push(&s, d, sizeof d, show, NULL);\n\
                     \t\tprintf(\"\\n\");\n\t}}\n",
                    bytes.join(", ")
                ));
            }
            main.push_str("\treturn 0;\n}\n");
            let Some(got) = run_c(&code, &main) else {
                return;
            };
            let want: Vec<String> = cases(auto)
                .into_iter()
                .map(|(_, levels, bits)| {
                    let w = if target == "levels" { levels } else { bits };
                    w.iter().map(|b| format!("{b:02x}")).collect()
                })
                .collect();
            assert_eq!(got.lines().collect::<Vec<_>>(), want, "{name}, {f}");
        }
    }
}

#[test]
fn the_generated_python_inverts_as_its_readings_say() {
    for target in ["levels", "decoded-bits"] {
        let f = flags(target);
        for (d, auto, name) in docs() {
            let mut script = String::from("import sat\n");
            for (data, _, _) in cases(auto) {
                script.push_str(&format!(
                    "s = sat.InvStream()\n\
                     print(b''.join(s.push(bytes({data:?}))).hex())\n"
                ));
            }
            let m = compile_with(&[&d], &Options::current(f));
            let code = python::emit(&m, "inv.xtce").unwrap();
            let Some(out) = support::run_python(&code, &script) else {
                return;
            };
            let want: Vec<String> = cases(auto)
                .into_iter()
                .map(|(_, levels, bits)| {
                    let w = if target == "levels" { levels } else { bits };
                    w.iter().map(|b| format!("{b:02x}")).collect()
                })
                .collect();
            assert_eq!(out.lines().collect::<Vec<_>>(), want, "{name}, {f}");
        }
    }
}
