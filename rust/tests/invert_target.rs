//! Tests of `--resolve-open invert-target` (undefined 29), what a
//! stream's `inverted` and its AutoInvert invert: its `reject`, which
//! refuses a stream whose line code decodes a bit from a change of level
//! when it is inverted or has an AutoInvert; `levels`, which inverts the
//! levels before decoding; and `decoded-bits`, which complements the bits
//! decoded. Each reading is tried in the run-time codec and in the
//! generated C and Python, on an inverted NRZ-M stream and on a Bi-phase-M
//! stream with an AutoInvert, and the generated Rust is checked to give
//! the runtime the reading, which the runtime's own tests try. So is what
//! an InvertAlgorithm is given under each: a level or a decoded bit.
//!
//! Then `--resolve-open start-level` (undefined 184), whether inverting
//! an NRZ-M or NRZ-S stream's levels inverts its starting level too: its
//! `reject`, `after-inversion` and `before-inversion`, the same way.
//!
//! Last, the streams tcs-xtce refuses as not implemented, each in a test
//! of its own: an AutoInvert on a VariableFrameStream, and a CustomStream
//! with a line code or an inversion.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

use std::sync::Arc;
use support::run_c;
use tcs_xtce::emit::{c, python, rust};
use tcsxtce_parse::dynxtce::{self, Algorithm, Resolutions};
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

/// Gives a document with one variable frame stream, V.
///
/// # Arguments
///
/// * `attrs` - The stream's `pcmType` and `inverted`, as attributes.
/// * `extra` - What goes in its SyncStrategy before the Flag.
///
/// # Returns
///
/// The document.
fn variable(attrs: &str, extra: &str) -> String {
    doc_with(&format!(
        r#"
      <VariableFrameStream name="V" {attrs}>
        <ContainerRef containerRef="Frame"/>
        <SyncStrategy>{extra}<Flag/></SyncStrategy>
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

/// Gives the flags of a reading of invert-target, with
/// `start-level:after-inversion`, which the streams of [`cases`] read as
/// `before-inversion` does, as their first bit is in no frame.
///
/// # Arguments
///
/// * `target` - The invert-target reading.
///
/// # Returns
///
/// The `--resolve-open` value, never freed, as the test options need.
fn flags(target: &str) -> &'static str {
    leak(format!(
        "{SYNC},invert-target:{target},start-level:after-inversion"
    ))
}

/// Keeps a string for the rest of the run, as the test options need.
///
/// # Arguments
///
/// * `s` - The string.
///
/// # Returns
///
/// The string, never freed.
fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// Gives bytes as hexadecimal text, two digits each.
///
/// # Arguments
///
/// * `bytes` - The bytes.
///
/// # Returns
///
/// The text.
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Pushes each of several streams of bytes through a new stream `/Inv/Inv`
/// of the run-time codec.
///
/// # Arguments
///
/// * `text`   - The document.
/// * `flags`  - The `--resolve-open` readings.
/// * `data`   - Each stream of bytes.
/// * `invert` - The function of the InvertAlgorithm One, if the stream
///              has one.
///
/// # Returns
///
/// The frames each stream of bytes gives, as hexadecimal text.
fn runtime_frames(
    text: &str,
    flags: &str,
    data: &[Vec<u8>],
    invert: Option<fn(u8) -> u8>,
) -> Vec<String> {
    let r = Resolutions::parse(flags.split(',')).unwrap();
    let mut m =
        dynxtce::Mission::read_from_with([("inv.xtce", text.as_bytes())], &r)
            .unwrap_or_else(|e| panic!("{flags}: {e}"));
    if let Some(f) = invert {
        m.set_algorithm("One", Algorithm::bit_invert(f)).unwrap();
    }
    let m = Arc::new(m);
    data.iter()
        .map(|d| {
            let mut s = m.stream("/Inv/Inv").unwrap();
            let mut got = Vec::new();
            s.push(d, |frame| got.extend_from_slice(frame));
            hex(&got)
        })
        .collect()
}

/// Pushes each of several streams of bytes through a new stream `/Inv/Inv`
/// of the generated C.
///
/// # Arguments
///
/// * `text`   - The document.
/// * `flags`  - The `--resolve-open` readings.
/// * `data`   - Each stream of bytes.
/// * `invert` - The body of the C function of the InvertAlgorithm One,
///              given `b`, if the stream has one.
///
/// # Returns
///
/// The frames each stream of bytes gives, as hexadecimal text; `None` if
/// there is no C compiler.
fn c_frames(
    text: &str,
    flags: &'static str,
    data: &[Vec<u8>],
    invert: Option<&str>,
) -> Option<Vec<String>> {
    let m = compile_with(&[text], &Options::current(flags));
    let code = c::emit(&m, "inv.xtce", Some("sat_")).unwrap();
    let mut main = String::from(
        "static void show(void* ctx, const uint8_t* f, size_t n) {\n\
         \t(void)ctx;\n\tfor (size_t i = 0; i < n; i++)\n\
         \t\tprintf(\"%02x\", f[i]);\n}\n\n",
    );
    let init = match invert {
        Some(body) => {
            main.push_str(&format!(
                "static uint8_t one(uint8_t b) {{\n\t(void)b;\n\t{body}\n}}\n\n"
            ));
            "sat_InvStream_init(&s, one)"
        }
        None => "sat_InvStream_init(&s)",
    };
    main.push_str("int main(void) {\n");
    for d in data {
        let bytes: Vec<String> =
            d.iter().map(|b| format!("{b:#04x}")).collect();
        main.push_str(&format!(
            "\t{{\n\t\tstatic const uint8_t d[] = {{{}}};\n\
             \t\tsat_InvStream s;\n\t\t{init};\n\
             \t\tsat_InvStream_push(&s, d, sizeof d, show, NULL);\n\
             \t\tprintf(\"\\n\");\n\t}}\n",
            bytes.join(", ")
        ));
    }
    main.push_str("\treturn 0;\n}\n");
    let got = run_c(&code, &main)?;
    Some(got.lines().map(str::to_owned).collect())
}

/// Pushes each of several streams of bytes through a new stream `/Inv/Inv`
/// of the generated Python.
///
/// # Arguments
///
/// * `text`   - The document.
/// * `flags`  - The `--resolve-open` readings.
/// * `data`   - Each stream of bytes.
/// * `invert` - The Python expression of the function of the
///              InvertAlgorithm One, if the stream has one.
///
/// # Returns
///
/// The frames each stream of bytes gives, as hexadecimal text; `None` if
/// there is no Python.
fn python_frames(
    text: &str,
    flags: &'static str,
    data: &[Vec<u8>],
    invert: Option<&str>,
) -> Option<Vec<String>> {
    let mut script = String::from("import sat\n");
    for d in data {
        script.push_str(&format!(
            "s = sat.InvStream({})\n\
             print(b''.join(s.push(bytes({d:?}))).hex())\n",
            invert.unwrap_or("")
        ));
    }
    let m = compile_with(&[text], &Options::current(flags));
    let code = python::emit(&m, "inv.xtce").unwrap();
    let out = support::run_python(&code, &script)?;
    Some(out.lines().map(str::to_owned).collect())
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
    // A variable stream's inverted inverts it.
    let plain = variable(r#"pcmType="NRZM""#, "");
    compile_with(&[&plain], &Options::current(SYNC));
    let inverted = variable(r#"pcmType="NRZM" inverted="true""#, "");
    let got = refusal(&inverted, SYNC);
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

/// Gives what each of [`cases`] gives under a reading of invert-target.
///
/// # Arguments
///
/// * `auto`   - Whether the document is [`biphase_m_auto`].
/// * `target` - The reading.
///
/// # Returns
///
/// The frames of each case, as hexadecimal text.
fn wanted(auto: bool, target: &str) -> Vec<String> {
    cases(auto)
        .into_iter()
        .map(|(_, levels, bits)| {
            hex(if target == "levels" { &levels } else { &bits })
        })
        .collect()
}

/// The streams of bytes of [`cases`].
///
/// # Arguments
///
/// * `auto` - Whether the document is [`biphase_m_auto`].
///
/// # Returns
///
/// Each stream of bytes.
fn data_of(auto: bool) -> Vec<Vec<u8>> {
    cases(auto).into_iter().map(|(d, _, _)| d).collect()
}

#[test]
fn the_run_time_codec_inverts_as_its_readings_say() {
    for target in ["levels", "decoded-bits"] {
        let f = flags(target);
        for (d, auto, name) in docs() {
            let got = runtime_frames(&d, f, &data_of(auto), None);
            assert_eq!(got, wanted(auto, target), "{name}, {target}");
        }
    }
}

#[test]
fn the_generated_c_inverts_as_its_readings_say() {
    for target in ["levels", "decoded-bits"] {
        let f = flags(target);
        for (d, auto, name) in docs() {
            let Some(got) = c_frames(&d, f, &data_of(auto), None) else {
                return;
            };
            assert_eq!(got, wanted(auto, target), "{name}, {f}");
        }
    }
}

#[test]
fn the_generated_python_inverts_as_its_readings_say() {
    for target in ["levels", "decoded-bits"] {
        let f = flags(target);
        for (d, auto, name) in docs() {
            let Some(got) = python_frames(&d, f, &data_of(auto), None) else {
                return;
            };
            assert_eq!(got, wanted(auto, target), "{name}, {f}");
        }
    }
}

/// A Bi-phase-M stream whose AutoInvert has the InvertAlgorithm One,
/// looking for the pattern 00, and bytes that hold no run of eight zeros
/// once decoded, so that the stream is inverted after 48 bits searched.
/// One gives 1 for whatever it is given: under invert-target:levels each
/// level of the line, which makes every level 1, so no change of level
/// and every bit 0, and the pattern is found; under decoded-bits each
/// bit, which makes every bit 1, and it isn't.
///
/// # Returns
///
/// The document, and the stream of bytes.
fn invert_algorithm_case() -> (String, Vec<Vec<u8>>) {
    let d = doc_with(
        r#"
      <FixedFrameStream name="Inv" frameLengthInBits="16"
                        pcmType="BiPhaseM">
        <ContainerRef containerRef="Frame"/>
        <SyncStrategy verifyToLockGoodFrames="2"
                      checkToLockGoodFrames="1">
          <AutoInvert badFramesToAutoInvert="3">
            <InvertAlgorithm name="One"/>
          </AutoInvert>
          <SyncPattern pattern="00" patternLengthInBits="8"/>
        </SyncStrategy>
      </FixedFrameStream>"#,
    );
    (d, vec![biphase_m(&bits_of(&[0xaa; 16]))])
}

/// Checks what an InvertAlgorithm given levels, under invert-target:levels,
/// and given decoded bits, under decoded-bits, makes of the stream of
/// [`invert_algorithm_case`]: frames of zeros, and none.
///
/// # Arguments
///
/// * `target` - The reading.
/// * `got`    - The frames the stream gave, as hexadecimal text.
fn check_invert_algorithm(target: &str, got: &[String]) {
    assert_eq!(got.len(), 1, "{target}");
    if target == "levels" {
        assert!(!got[0].is_empty(), "levels: no frames");
        assert!(got[0].bytes().all(|c| c == b'0'), "levels: {}", got[0]);
    } else {
        assert_eq!(got[0], "", "{target}");
    }
}

#[test]
fn the_run_time_codec_gives_an_invert_algorithm_levels_or_bits() {
    let (d, data) = invert_algorithm_case();
    for target in ["levels", "decoded-bits"] {
        let got = runtime_frames(&d, flags(target), &data, Some(|_| 1));
        check_invert_algorithm(target, &got);
    }
}

#[test]
fn the_generated_c_gives_an_invert_algorithm_levels_or_bits() {
    let (d, data) = invert_algorithm_case();
    for target in ["levels", "decoded-bits"] {
        let one = Some("return 1;");
        let Some(got) = c_frames(&d, flags(target), &data, one) else {
            return;
        };
        check_invert_algorithm(target, &got);
    }
}

#[test]
fn the_generated_python_gives_an_invert_algorithm_levels_or_bits() {
    let (d, data) = invert_algorithm_case();
    for target in ["levels", "decoded-bits"] {
        let one = Some("lambda b: 1");
        let Some(got) = python_frames(&d, flags(target), &data, one) else {
            return;
        };
        check_invert_algorithm(target, &got);
    }
}

/// The frames of the start-level tests: each two bytes, the sync pattern
/// A5 and a byte of data, the first pattern at the stream's first bit.
const START_FRAMES: [u8; 8] = [0xa5, 0x11, 0xa5, 0x22, 0xa5, 0x33, 0xa5, 0x44];

/// Codes bits as NRZ-M levels, a one a change of level, from level 0.
///
/// # Arguments
///
/// * `bits` - The bits.
///
/// # Returns
///
/// The levels, packed into bytes.
fn nrzm(bits: &[u8]) -> Vec<u8> {
    let mut level = 0;
    let levels: Vec<u8> = bits
        .iter()
        .map(|b| {
            level ^= b;
            level
        })
        .collect();
    pack(&levels)
}

/// Gives the flags of a reading of start-level, with
/// `invert-target:levels`, under which it is reached.
///
/// # Arguments
///
/// * `start` - The start-level reading.
///
/// # Returns
///
/// The `--resolve-open` value, never freed, as the test options need.
fn start_flags(start: &str) -> &'static str {
    leak(format!("{SYNC},invert-target:levels,start-level:{start}"))
}

/// The bytes the start-level tests push: [`START_FRAMES`] coded as NRZ-M
/// from level 0, put on the line uninverted. Read as an inverted stream,
/// `before-inversion` inverts the starting level with the line's, which
/// leaves every bit as it was, and finds the first three frames;
/// `after-inversion` decodes the first bit against 0 after the
/// inversion, which complements it, so the first pattern, 25, isn't
/// found, and nor is the first frame.
///
/// # Returns
///
/// The stream of bytes, and the frames each reading finds, as
/// hexadecimal text: `before-inversion`'s, then `after-inversion`'s.
fn start_case() -> (Vec<Vec<u8>>, String, String) {
    let data = vec![nrzm(&bits_of(&START_FRAMES))];
    (data, hex(&START_FRAMES[..6]), hex(&START_FRAMES[2..6]))
}

/// The inverted NRZ-M stream of the start-level tests, which locks on two
/// patterns in a row.
///
/// # Returns
///
/// Its document.
fn start_doc() -> String {
    doc(r#"pcmType="NRZM" inverted="true""#, "")
}

#[test]
fn start_level_reject_refuses_where_the_readings_differ() {
    let flags = leak(format!("{SYNC},invert-target:levels"));
    let got = refusal(&start_doc(), flags);
    assert!(got.contains("/Inv/Inv"), "{got}");
    assert!(
        got.contains("pcmType=\"NRZM\" with inverted=\"true\""),
        "{got}"
    );
    assert!(got.contains("(undefined 184)"), "{got}");
    assert!(got.contains("start-level:reject rejects it"), "{got}");
    assert!(got.contains("after-inversion, before-inversion"), "{got}");
    // An AutoInvert inverts the levels too, and NRZ-S has a starting
    // level as NRZ-M does.
    let auto = doc(
        r#"pcmType="NRZS""#,
        r#"<AutoInvert badFramesToAutoInvert="3"/>"#,
    );
    let got = refusal(&auto, flags);
    assert!(
        got.contains("pcmType=\"NRZS\" with an AutoInvert,"),
        "{got}"
    );
    // A variable stream has a starting level too.
    let v = variable(r#"pcmType="NRZS" inverted="true""#, "");
    let got = refusal(&v, flags);
    assert!(got.contains("(undefined 184)"), "{got}");
    // tcs-xtce 0 left the starting level 0 after the inversion.
    let r = Resolutions::parse(["start-level:tcsxtce-0"]).unwrap();
    assert_eq!(r.get("start-level"), "after-inversion");
    let pinned = leak(format!("all:tcsxtce-0,{SYNC},invert-target:levels"));
    let m = compile_with(&[&start_doc()], &Options::current(pinned));
    assert!(!m.streams[0].get(&m.recs).invert_start);
}

#[test]
fn start_level_reject_takes_what_the_readings_agree_on() {
    let flags = leak(format!("{SYNC},invert-target:levels"));
    let auto = r#"<AutoInvert badFramesToAutoInvert="3"/>"#;
    let fine = [
        // No starting level.
        doc(r#"pcmType="NRZL" inverted="true""#, auto),
        doc(r#"pcmType="BiPhaseM" inverted="true""#, auto),
        // Nothing is inverted.
        doc(r#"pcmType="NRZM""#, ""),
        doc(r#"pcmType="NRZS" inverted="false""#, ""),
    ];
    for d in &fine {
        let m = compile_with(&[d], &Options::current(flags));
        assert!(!m.streams[0].get(&m.recs).invert_start);
    }
    // Under decoded-bits no level is inverted.
    let bits = leak(format!("{SYNC},invert-target:decoded-bits"));
    let m = compile_with(&[&start_doc()], &Options::current(bits));
    assert!(!m.streams[0].get(&m.recs).invert_start);
}

#[test]
fn the_start_level_readings_set_what_the_runtime_inverts() {
    for (start, invert) in
        [("before-inversion", true), ("after-inversion", false)]
    {
        let m = compile_with(
            &[&start_doc()],
            &Options::current(start_flags(start)),
        );
        assert_eq!(m.streams[0].get(&m.recs).invert_start, invert, "{start}");
        // The generated Rust gives the runtime the reading.
        let code = rust::emit(&m, "inv.xtce", false);
        assert!(
            code.contains(&format!("invert_start: {invert},")),
            "{start}"
        );
    }
}

#[test]
fn the_run_time_codec_starts_as_its_readings_say() {
    let (data, before, after) = start_case();
    for (start, want) in
        [("before-inversion", before), ("after-inversion", after)]
    {
        let got = runtime_frames(&start_doc(), start_flags(start), &data, None);
        assert_eq!(got, [want], "{start}");
    }
}

#[test]
fn the_generated_c_starts_as_its_readings_say() {
    let (data, before, after) = start_case();
    for (start, want) in
        [("before-inversion", before), ("after-inversion", after)]
    {
        let Some(got) = c_frames(&start_doc(), start_flags(start), &data, None)
        else {
            return;
        };
        assert_eq!(got, [want], "{start}");
    }
}

#[test]
fn the_generated_python_starts_as_its_readings_say() {
    let (data, before, after) = start_case();
    for (start, want) in
        [("before-inversion", before), ("after-inversion", after)]
    {
        let f = start_flags(start);
        let Some(got) = python_frames(&start_doc(), f, &data, None) else {
            return;
        };
        assert_eq!(got, [want], "{start}");
    }
}

/// Reads a document in the run-time codec, and gives the refusal.
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Returns
///
/// The refusal's text.
fn runtime_refusal(text: &str) -> String {
    let r = Resolutions::parse(SYNC.split(',')).unwrap();
    match dynxtce::Mission::read_from_with([("inv.xtce", text.as_bytes())], &r)
    {
        Err(e) => e.to_string(),
        Ok(_) => panic!("read"),
    }
}

#[test]
fn an_auto_invert_on_a_variable_stream_is_not_implemented() {
    let d = variable("", r#"<AutoInvert badFramesToAutoInvert="3"/>"#);
    for got in [refusal(&d, SYNC), runtime_refusal(&d)] {
        assert!(got.contains("/Inv/V"), "{got}");
        assert!(got.contains("has an AutoInvert"), "{got}");
        assert!(got.contains("VariableFrameStream"), "{got}");
        assert!(got.contains("Not implemented"), "{got}");
        assert!(got.contains("leave out the AutoInvert"), "{got}");
    }
}

#[test]
fn an_invert_algorithm_on_a_variable_stream_is_not_implemented() {
    let d = variable(
        "",
        r#"<AutoInvert><InvertAlgorithm name="One"/></AutoInvert>"#,
    );
    let got = refusal(&d, SYNC);
    assert!(got.contains("has an AutoInvert"), "{got}");
}

/// Gives a document with a CustomStream C, which decodes into the fixed
/// stream Inv.
///
/// # Arguments
///
/// * `attrs` - The CustomStream's `pcmType` and `inverted`, as
///             attributes.
///
/// # Returns
///
/// The document.
fn custom(attrs: &str) -> String {
    doc_with(&format!(
        r#"
      <CustomStream name="C" encodedStreamRef="C" decodedStreamRef="Inv"
                    {attrs}>
        <EncodingAlgorithm name="E"/>
        <DecodingAlgorithm name="D"/>
      </CustomStream>
      <FixedFrameStream name="Inv" frameLengthInBits="16">
        <ContainerRef containerRef="Frame"/>
        <SyncStrategy>
          <SyncPattern pattern="A5" patternLengthInBits="8"/>
        </SyncStrategy>
      </FixedFrameStream>"#
    ))
}

#[test]
fn a_custom_stream_with_a_line_code_is_not_implemented() {
    let d = custom(r#"pcmType="NRZM""#);
    for got in [refusal(&d, SYNC), runtime_refusal(&d)] {
        assert!(got.contains("/Inv/C"), "{got}");
        assert!(
            got.contains("a CustomStream with pcmType=\"NRZM\","),
            "{got}"
        );
        assert!(got.contains("Not implemented"), "{got}");
        assert!(got.contains("leave out pcmType and inverted"), "{got}");
    }
}

#[test]
fn an_inverted_custom_stream_is_not_implemented() {
    let d = custom(r#"inverted="true""#);
    for got in [refusal(&d, SYNC), runtime_refusal(&d)] {
        assert!(
            got.contains("a CustomStream with inverted=\"true\","),
            "{got}"
        );
    }
}

#[test]
fn a_custom_stream_with_the_default_line_is_read() {
    // NRZ-L, not inverted, passes the bytes on as they are, as tcs-xtce
    // does, whether written or not.
    for attrs in ["", r#"pcmType="NRZL" inverted="false""#] {
        compile_with(&[&custom(attrs)], &Options::current(SYNC));
    }
}
