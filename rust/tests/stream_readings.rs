//! Tests of the `--resolve-open` readings of streams. First
//! `--resolve-open invert-target` (undefined 29), what a stream's
//! `inverted` and its AutoInvert invert: its `reject`, which refuses a
//! stream whose line code decodes a bit from a change of level when it is
//! inverted or has an AutoInvert; `levels`, which inverts the levels
//! before decoding; and `decoded-bits`, which complements the bits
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
//! Then the streams refused under points whose only resolution is
//! `reject`, each in a test of its own: an AutoInvert on a
//! VariableFrameStream (`variable-stream-auto-invert`, undefined 186),
//! and a CustomStream with a line code or an inversion
//! (`custom-stream-line-code`, undefined 187).
//!
//! Then undefined 29's other points: `start-level-value`, the level an
//! NRZ-M or NRZ-S stream starts from, and `flag-pattern`, a variable
//! stream's flag. Each's `reject` is tried on one construct that reaches
//! it, with every other point read, and each reading that changes what is
//! found in the run-time codec and in the generated C and Python.
//!
//! Then `check-zero` (incomplete 40), what Check does where
//! `checkToLockGoodFrames` is 0: its `reject`, and `relock-at-once` and
//! `search-at-once` in the run-time codec and in the generated C and
//! Python.
//!
//! Then `frames-given` (undefined 188), which frames a fixed frame stream
//! gives: its `reject`, which refuses at run time the input completing a
//! frame found outside Lock, and `locked-only` and `from-locking-frame`,
//! the same way.
//!
//! Then `frame-too-long` (undefined 193), what a variable frame stream
//! does with a frame longer than the largest container it holds: its
//! `truncate`, the default, which decodes the frame's first bits, and
//! `reject`, which refuses at run time the input completing it, in the
//! run-time codec and in the generated Rust, C and Python.
//!
//! Last, two of a stream's settings that are not open: a sync mask, whose
//! 0 bits are ignored, and a Bi-phase stream's `frameLengthInBits`, which
//! counts data bits, each tried the same way.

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
/// read with, besides `invert-target`'s, and of undefined 29's other
/// points, which tcs-xtce 0 took; check-zero's `relock-at-once`, which
/// only the check-zero tests reach; and frames-given's
/// `from-locking-frame`, which gives the frame whose pattern locks the
/// stream and those after it.
const SYNC: &str = "sync-check:consecutive,auto-invert-count:bits-searched,\
                    auto-invert-lock-loss:keep,start-level-value:zero,\
                    flag-pattern:hdlc,check-zero:relock-at-once,\
                    frames-given:from-locking-frame";

/// Gives [`SYNC`] without one point's reading, so that the point is left
/// at its default, `reject`.
///
/// # Arguments
///
/// * `tag` - The point.
///
/// # Returns
///
/// The `--resolve-open` value, never freed, as the test options need.
fn sync_without(tag: &str) -> &'static str {
    let lead = format!("{tag}:");
    let kept: Vec<&str> =
        SYNC.split(',').filter(|i| !i.starts_with(&lead)).collect();
    assert_ne!(kept.len(), SYNC.split(',').count(), "{tag}");
    leak(kept.join(","))
}

/// Gives [`SYNC`] with one point's reading changed.
///
/// # Arguments
///
/// * `tag`     - The point.
/// * `reading` - Its reading.
///
/// # Returns
///
/// The `--resolve-open` value, never freed, as the test options need.
fn sync_with(tag: &str, reading: &str) -> &'static str {
    leak(format!("{},{tag}:{reading}", sync_without(tag)))
}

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
    fixed(
        &format!(r#"frameLengthInBits="16" {attrs}"#),
        extra,
        r#"pattern="A5" patternLengthInBits="8""#,
    )
}

/// Gives a document with one fixed frame stream, Inv, which the good
/// pattern after the one Search finds locks.
///
/// # Arguments
///
/// * `attrs` - The stream's attributes, `frameLengthInBits` among them.
/// * `extra` - What goes in its SyncStrategy before the SyncPattern.
/// * `sync`  - The SyncPattern's attributes.
///
/// # Returns
///
/// The document.
fn fixed(attrs: &str, extra: &str, sync: &str) -> String {
    doc_with(&format!(
        r#"
      <FixedFrameStream name="Inv" {attrs}>
        <ContainerRef containerRef="Frame"/>
        <SyncStrategy verifyToLockGoodFrames="1"
                      checkToLockGoodFrames="1">
          {extra}
          <SyncPattern {sync}/>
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
    // The first pattern is found in Search and the second locks the
    // stream; the last frame isn't given, as no pattern follows it.
    let found = FRAMES[2..6].to_vec();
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
    invert: Option<fn(u8) -> Option<u8>>,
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
            s.push(d, |frame| got.extend_from_slice(frame)).unwrap();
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
///              given `b` and `out`, if the stream has one.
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
                "static bool one(uint8_t b, uint8_t* out) {{\n\t(void)b;\n\t\
                 {body}\n}}\n\n"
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
             \t\tsat_InvStream_push(&s, d, sizeof d, show, NULL, NULL);\n\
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
        let got = runtime_frames(&d, flags(target), &data, Some(|_| Some(1)));
        check_invert_algorithm(target, &got);
    }
}

#[test]
fn the_generated_c_gives_an_invert_algorithm_levels_or_bits() {
    let (d, data) = invert_algorithm_case();
    for target in ["levels", "decoded-bits"] {
        let one = Some("*out = 1;\n\treturn true;");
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
/// leaves every bit as it was, finds every pattern, and gives the second
/// and third frames, the second's pattern locking the stream;
/// `after-inversion` decodes the first bit against 0 after the
/// inversion, which complements it, so the first pattern, 25, isn't
/// found, the third locks the stream, and only the third frame is given.
///
/// # Returns
///
/// The stream of bytes, and the frames each reading finds, as
/// hexadecimal text: `before-inversion`'s, then `after-inversion`'s.
fn start_case() -> (Vec<Vec<u8>>, String, String) {
    let data = vec![nrzm(&bits_of(&START_FRAMES))];
    (data, hex(&START_FRAMES[2..6]), hex(&START_FRAMES[4..6]))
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
/// * `text`  - The document.
/// * `flags` - The `--resolve-open` readings.
///
/// # Returns
///
/// The refusal's text.
fn runtime_refusal(text: &str, flags: &str) -> String {
    let r = Resolutions::parse(flags.split(',')).unwrap();
    match dynxtce::Mission::read_from_with([("inv.xtce", text.as_bytes())], &r)
    {
        Err(e) => e.to_string(),
        Ok(_) => panic!("read"),
    }
}

/// Checks the refusal of a point whose only resolution is `reject`: it
/// names the point and the issue, says tcs-xtce has no reading, and
/// offers no other resolution, nor the pin.
///
/// # Arguments
///
/// * `got`   - The refusal.
/// * `tag`   - The point.
/// * `issue` - The issue, such as `undefined 186`.
fn check_only_reject(got: &str, tag: &str, issue: &str) {
    assert!(got.contains(&format!("({issue})")), "{got}");
    assert!(got.contains("tcs-xtce has no reading of it"), "{got}");
    assert!(got.contains(&format!("{tag}:reject")), "{got}");
    assert!(!got.contains("tcsxtce-0"), "{got}");
    assert!(!got.contains("other resolution"), "{got}");
}

#[test]
fn an_auto_invert_on_a_variable_stream_is_refused() {
    let d = variable("", r#"<AutoInvert badFramesToAutoInvert="3"/>"#);
    for got in [refusal(&d, SYNC), runtime_refusal(&d, SYNC)] {
        assert!(got.contains("/Inv/V"), "{got}");
        assert!(got.contains("has an AutoInvert"), "{got}");
        assert!(got.contains("VariableFrameStream"), "{got}");
        assert!(got.contains("leave out the AutoInvert"), "{got}");
        check_only_reject(&got, "variable-stream-auto-invert", "undefined 186");
    }
    // tcs-xtce 0 ignored it, which no reading gives: its pin refuses too.
    let r = Resolutions::parse(["variable-stream-auto-invert:tcsxtce-0"]);
    assert_eq!(r.unwrap().get("variable-stream-auto-invert"), "reject");
    let pinned = leak(format!("all:tcsxtce-0,{SYNC}"));
    let got = refusal(&d, pinned);
    assert!(got.contains("(undefined 186)"), "{got}");
}

#[test]
fn an_invert_algorithm_on_a_variable_stream_is_refused() {
    let d = variable(
        "",
        r#"<AutoInvert><InvertAlgorithm name="One"/></AutoInvert>"#,
    );
    let got = refusal(&d, SYNC);
    assert!(got.contains("has an AutoInvert"), "{got}");
    check_only_reject(&got, "variable-stream-auto-invert", "undefined 186");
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
fn a_custom_stream_with_a_line_code_is_refused() {
    let d = custom(r#"pcmType="NRZM""#);
    for got in [refusal(&d, SYNC), runtime_refusal(&d, SYNC)] {
        assert!(got.contains("/Inv/C"), "{got}");
        assert!(
            got.contains("a CustomStream with pcmType=\"NRZM\","),
            "{got}"
        );
        assert!(got.contains("leave out pcmType and inverted"), "{got}");
        check_only_reject(&got, "custom-stream-line-code", "undefined 187");
    }
    // tcs-xtce 0 ignored it, which no reading gives: its pin refuses too.
    let r = Resolutions::parse(["custom-stream-line-code:tcsxtce-0"]);
    assert_eq!(r.unwrap().get("custom-stream-line-code"), "reject");
    let pinned = leak(format!("all:tcsxtce-0,{SYNC}"));
    let got = refusal(&d, pinned);
    assert!(got.contains("(undefined 187)"), "{got}");
}

#[test]
fn an_inverted_custom_stream_is_refused() {
    let d = custom(r#"inverted="true""#);
    for got in [refusal(&d, SYNC), runtime_refusal(&d, SYNC)] {
        assert!(
            got.contains("a CustomStream with inverted=\"true\","),
            "{got}"
        );
        check_only_reject(&got, "custom-stream-line-code", "undefined 187");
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

/// Checks the refusal of one of undefined 29's points under `reject`: it
/// names the stream, the point, the issue and the readings that relax it,
/// and the pin that takes tcs-xtce 0's.
///
/// # Arguments
///
/// * `got`    - The refusal.
/// * `tag`    - The point.
/// * `others` - Its readings besides `reject`, as the refusal lists them.
fn check_point_refusal(got: &str, tag: &str, others: &str) {
    assert!(got.contains("/Inv/"), "{got}");
    assert!(got.contains("(undefined 29)"), "{got}");
    assert!(got.contains(&format!("{tag}:reject")), "{got}");
    assert!(got.contains(others), "{got}");
    assert!(got.contains(&format!("{tag}:tcsxtce-0")), "{got}");
}

/// Checks that tcs-xtce 0's pin of a point gives the reading tcs-xtce 0
/// took.
///
/// # Arguments
///
/// * `tag`  - The point.
/// * `want` - The reading.
fn check_pin(tag: &str, want: &str) {
    let r = Resolutions::parse([leak(format!("{tag}:tcsxtce-0"))]).unwrap();
    assert_eq!(r.get(tag), want, "{tag}");
}

#[test]
fn start_level_value_reject_refuses_an_nrz_m_or_nrz_s_stream() {
    let flags = sync_without("start-level-value");
    for pcm in ["NRZM", "NRZS"] {
        let d = doc(&format!(r#"pcmType="{pcm}""#), "");
        for got in [refusal(&d, flags), runtime_refusal(&d, flags)] {
            let what = format!("pcmType=\"{pcm}\", which decodes each bit");
            assert!(got.contains(&what), "{got}");
            check_point_refusal(&got, "start-level-value", "zero, one");
        }
    }
    // A variable stream has a starting level too.
    let v = variable(r#"pcmType="NRZS""#, "");
    let got = refusal(&v, flags);
    check_point_refusal(&got, "start-level-value", "zero, one");
}

#[test]
fn start_level_value_is_not_reached_without_a_starting_level() {
    let flags = sync_without("start-level-value");
    for pcm in ["NRZL", "BiPhaseL", "BiPhaseM", "BiPhaseS"] {
        let d = doc(&format!(r#"pcmType="{pcm}""#), "");
        let m = compile_with(&[&d], &Options::current(flags));
        assert!(!m.streams[0].get(&m.recs).start_one, "{pcm}");
    }
}

/// An NRZ-M stream, not inverted, which reaches `start-level-value`.
///
/// # Returns
///
/// Its document.
fn nrzm_doc() -> String {
    doc(r#"pcmType="NRZM""#, "")
}

#[test]
fn the_start_level_value_readings_set_the_starting_level() {
    for (value, one) in [("zero", false), ("one", true)] {
        let flags = sync_with("start-level-value", value);
        let m = compile_with(&[&nrzm_doc()], &Options::current(flags));
        assert_eq!(m.streams[0].get(&m.recs).start_one, one, "{value}");
        // The generated Rust gives the runtime the reading.
        let code = rust::emit(&m, "inv.xtce", false);
        assert!(code.contains(&format!("start_one: {one},")), "{value}");
    }
    check_pin("start-level-value", "zero");
}

/// The bytes the start-level-value tests push: [`START_FRAMES`] coded as
/// NRZ-M from level 0. `zero` decodes them as they were coded, finds every
/// pattern, and gives the second and third frames, the second's pattern
/// locking the stream; `one` decodes the first bit against 1, which
/// complements it, so the first pattern, 25, isn't found, the third locks
/// the stream, and only the third frame is given.
///
/// # Returns
///
/// The stream of bytes, and the frames each reading finds, as
/// hexadecimal text: `zero`'s, then `one`'s.
fn level_case() -> (Vec<Vec<u8>>, String, String) {
    let data = vec![nrzm(&bits_of(&START_FRAMES))];
    (data, hex(&START_FRAMES[2..6]), hex(&START_FRAMES[4..6]))
}

#[test]
fn the_run_time_codec_starts_at_the_level_its_readings_say() {
    let (data, zero, one) = level_case();
    for (value, want) in [("zero", zero), ("one", one)] {
        let flags = sync_with("start-level-value", value);
        let got = runtime_frames(&nrzm_doc(), flags, &data, None);
        assert_eq!(got, [want], "{value}");
    }
}

#[test]
fn the_generated_c_starts_at_the_level_its_readings_say() {
    let (data, zero, one) = level_case();
    for (value, want) in [("zero", zero), ("one", one)] {
        let flags = sync_with("start-level-value", value);
        let Some(got) = c_frames(&nrzm_doc(), flags, &data, None) else {
            return;
        };
        assert_eq!(got, [want], "{value}");
    }
}

#[test]
fn the_generated_python_starts_at_the_level_its_readings_say() {
    let (data, zero, one) = level_case();
    for (value, want) in [("zero", zero), ("one", one)] {
        let flags = sync_with("start-level-value", value);
        let Some(got) = python_frames(&nrzm_doc(), flags, &data, None) else {
            return;
        };
        assert_eq!(got, [want], "{value}");
    }
}

/// A stream whose sync pattern, A5, has the mask F0: its high four bits
/// compared, and its low four ignored.
///
/// # Returns
///
/// Its document.
fn masked_doc() -> String {
    fixed(
        r#"frameLengthInBits="16""#,
        "",
        r#"pattern="A5" mask="F0" patternLengthInBits="8""#,
    )
}

/// The bytes the mask tests push: frames whose first byte matches A5 in
/// its high four bits only, which the mask F0 finds, and the second and
/// third frames given, the second's pattern locking the stream, as the
/// first is found in Search and the last isn't followed by a pattern.
///
/// # Returns
///
/// The stream of bytes, and the frames found, as hexadecimal text.
fn mask_case() -> (Vec<Vec<u8>>, String) {
    let frames = [0xa0, 0x11, 0xaf, 0x22, 0xa3, 0x33, 0xaa, 0x44];
    (vec![frames.to_vec()], hex(&frames[2..6]))
}

#[test]
fn a_masks_bits_are_compared_where_it_has_ones() {
    let m = compile_with(&[&masked_doc()], &Options::current(SYNC));
    assert_eq!(m.streams[0].get(&m.recs).mask, 0xf0.into());
    // No mask compares every bit: the same bytes give no frame.
    let (data, _) = mask_case();
    let d = doc("", "");
    assert!(runtime_frames(&d, SYNC, &data, None)[0].is_empty());
}

#[test]
fn the_run_time_codec_refuses_a_mask_whose_length_is_not_its_patterns() {
    for (mask, said) in [
        (
            r#"mask="0F" maskLengthInBits="4""#,
            r#"maskLengthInBits="4""#,
        ),
        (
            r#"mask="FFFF""#,
            "4 hexadecimal digits and no maskLengthInBits",
        ),
    ] {
        let d = fixed(
            r#"frameLengthInBits="16""#,
            "",
            &format!(r#"pattern="A5" {mask} patternLengthInBits="8""#),
        );
        let got = runtime_refusal(&d, SYNC);
        assert!(got.contains("/Inv/Inv"), "{got}");
        assert!(got.contains(said), "{got}");
        assert!(got.contains("a mask must be as long as"), "{got}");
    }
}

#[test]
fn the_run_time_codec_ignores_a_masks_zero_bits() {
    let (data, want) = mask_case();
    let got = runtime_frames(&masked_doc(), SYNC, &data, None);
    assert_eq!(got, [want]);
}

#[test]
fn the_generated_c_ignores_a_masks_zero_bits() {
    let (data, want) = mask_case();
    let Some(got) = c_frames(&masked_doc(), SYNC, &data, None) else {
        return;
    };
    assert_eq!(got, [want]);
}

#[test]
fn the_generated_python_ignores_a_masks_zero_bits() {
    let (data, want) = mask_case();
    let Some(got) = python_frames(&masked_doc(), SYNC, &data, None) else {
        return;
    };
    assert_eq!(got, [want]);
}

/// A stream whose `frameLengthInBits` is some length, of the frames of
/// [`doc`].
///
/// # Arguments
///
/// * `length` - The length.
/// * `attrs`  - Its other attributes.
///
/// # Returns
///
/// Its document.
fn doc_length(length: u32, attrs: &str) -> String {
    fixed(
        &format!(r#"frameLengthInBits="{length}" {attrs}"#),
        "",
        r#"pattern="A5" patternLengthInBits="8""#,
    )
}

#[test]
fn a_frame_length_counts_data_bits_for_every_line_code() {
    let codes = ["NRZL", "NRZM", "NRZS", "BiPhaseL", "BiPhaseM", "BiPhaseS"];
    for pcm in codes {
        let d = doc_length(16, &format!(r#"pcmType="{pcm}""#));
        let m = compile_with(&[&d], &Options::current(SYNC));
        assert_eq!(m.streams[0].get(&m.recs).frame_bits, 16, "{pcm}");
    }
}

/// The case the Bi-phase frame length tests read: a Bi-phase-M stream of
/// 16-bit frames, whose `frameLengthInBits` is 16, and the bytes coded
/// as Bi-phase-M, of which the second and third frames are given.
///
/// # Returns
///
/// The document, the bytes, and the frames given, as hexadecimal text.
fn length_case() -> (String, Vec<Vec<u8>>, String) {
    let d = doc_length(16, r#"pcmType="BiPhaseM""#);
    (d, vec![biphase_m(&bits_of(&FRAMES))], hex(&FRAMES[2..6]))
}

#[test]
fn the_run_time_codec_counts_a_biphase_frame_in_data_bits() {
    let (d, data, want) = length_case();
    assert_eq!(runtime_frames(&d, SYNC, &data, None), [want]);
}

#[test]
fn the_generated_c_counts_a_biphase_frame_in_data_bits() {
    let (d, data, want) = length_case();
    let Some(got) = c_frames(&d, SYNC, &data, None) else {
        return;
    };
    assert_eq!(got, [want]);
}

#[test]
fn the_generated_python_counts_a_biphase_frame_in_data_bits() {
    let (d, data, want) = length_case();
    let Some(got) = python_frames(&d, SYNC, &data, None) else {
        return;
    };
    assert_eq!(got, [want]);
}

#[test]
fn flag_pattern_reject_refuses_a_variable_stream() {
    let flags = sync_without("flag-pattern");
    for (kind, run) in [("ones", "6 ones with a zero"), ("zeros", "6 zeros")] {
        let d = doc_with(&format!(
            r#"
      <VariableFrameStream name="V">
        <ContainerRef containerRef="Frame"/>
        <SyncStrategy><Flag flagBitType="{kind}"/></SyncStrategy>
      </VariableFrameStream>"#
        ));
        for got in [refusal(&d, flags), runtime_refusal(&d, flags)] {
            assert!(got.contains("/Inv/V"), "{got}");
            assert!(got.contains(run), "{got}");
            check_point_refusal(
                &got,
                "flag-pattern",
                "its other resolution, hdlc",
            );
        }
    }
    check_pin("flag-pattern", "hdlc");
}

#[test]
fn flag_pattern_hdlc_reads_a_variable_stream() {
    let m = compile_with(&[&variable("", "")], &Options::current(SYNC));
    let st = m.streams[0].get(&m.recs);
    assert_eq!((st.flag_bits, st.flag_ones), (6, true));
    // A fixed stream doesn't reach it.
    let flags = sync_without("flag-pattern");
    compile_with(&[&doc("", "")], &Options::current(flags));
}

/// Gives a document with one fixed frame stream, Inv, of 16-bit frames
/// led by the 8-bit pattern A5, which locks on the first pattern found and
/// whose Check needs no good pattern: `checkToLockGoodFrames` is 0.
///
/// # Returns
///
/// The document.
fn check_zero_doc() -> String {
    doc_with(
        r#"
      <FixedFrameStream name="Inv" frameLengthInBits="16">
        <ContainerRef containerRef="Frame"/>
        <SyncStrategy verifyToLockGoodFrames="0"
                      checkToLockGoodFrames="0">
          <SyncPattern pattern="A5" patternLengthInBits="8"/>
        </SyncStrategy>
      </FixedFrameStream>"#,
    )
}

/// The bytes the check-zero tests push, and the frames each reading
/// finds. Two frames lock the stream; the third's place holds 00 and the
/// fourth's 33, both missed; A5 lies between them, a byte off the frames'
/// grid. `relock-at-once` stays in Lock through both misses, keeps the
/// grid and finds A5 44 on it; `search-at-once` searches again at the
/// first miss, finds the A5 off the grid, gives A5 33 from there, misses
/// the next and searches again, to find A5 44. A frame is given once the
/// place of the pattern after it has come, so the last, A5 55, is not.
///
/// # Returns
///
/// The stream of bytes, and the frames each reading finds, as
/// hexadecimal text: `relock-at-once`'s, then `search-at-once`'s.
fn check_zero_case() -> (Vec<Vec<u8>>, String, String) {
    let data = vec![vec![
        0xa5, 0x11, 0xa5, 0x22, 0x00, 0xa5, 0x33, 0x00, 0xa5, 0x44, 0xa5, 0x55,
    ]];
    (data, "a511a522a544".into(), "a511a522a533a544".into())
}

#[test]
fn check_zero_reject_refuses_a_check_of_zero() {
    let flags = sync_without("check-zero");
    for got in [
        refusal(&check_zero_doc(), flags),
        runtime_refusal(&check_zero_doc(), flags),
    ] {
        assert!(got.contains("/Inv/Inv"), "{got}");
        assert!(got.contains("checkToLockGoodFrames=\"0\""), "{got}");
        assert!(got.contains("(incomplete 40)"), "{got}");
        assert!(got.contains("check-zero:reject"), "{got}");
        assert!(got.contains("relock-at-once"), "{got}");
        assert!(got.contains("search-at-once"), "{got}");
    }
    // tcs-xtce 0 read 0 as 1, which no reading gives.
    check_pin("check-zero", "reject");
    // A checkToLockGoodFrames of 1, the default, doesn't reach it.
    compile_with(&[&doc("", "")], &Options::current(flags));
}

#[test]
fn the_check_zero_readings_set_what_check_does() {
    let readings = [("relock-at-once", true), ("search-at-once", false)];
    for (value, relock) in readings {
        let flags = sync_with("check-zero", value);
        let m = compile_with(&[&check_zero_doc()], &Options::current(flags));
        assert_eq!(m.streams[0].get(&m.recs).check_relock, relock, "{value}");
        // The generated Rust gives the runtime the reading.
        let code = rust::emit(&m, "inv.xtce", false);
        assert!(
            code.contains(&format!("check_relock: {relock},")),
            "{value}"
        );
    }
}

#[test]
fn the_run_time_codec_ends_check_as_check_zero_says() {
    let (data, relock, search) = check_zero_case();
    let readings = [("relock-at-once", relock), ("search-at-once", search)];
    for (value, want) in readings {
        let flags = sync_with("check-zero", value);
        let got = runtime_frames(&check_zero_doc(), flags, &data, None);
        assert_eq!(got, [want], "{value}");
    }
}

#[test]
fn the_generated_c_ends_check_as_check_zero_says() {
    let (data, relock, search) = check_zero_case();
    let readings = [("relock-at-once", relock), ("search-at-once", search)];
    for (value, want) in readings {
        let flags = sync_with("check-zero", value);
        let Some(got) = c_frames(&check_zero_doc(), flags, &data, None) else {
            return;
        };
        assert_eq!(got, [want], "{value}");
    }
}

#[test]
fn the_generated_python_ends_check_as_check_zero_says() {
    let (data, relock, search) = check_zero_case();
    let readings = [("relock-at-once", relock), ("search-at-once", search)];
    for (value, want) in readings {
        let flags = sync_with("check-zero", value);
        let Some(got) = python_frames(&check_zero_doc(), flags, &data, None)
        else {
            return;
        };
        assert_eq!(got, [want], "{value}");
    }
}

/// Gives a document with one fixed frame stream, Inv, of 16-bit frames
/// led by the 8-bit pattern A5, which locks on the first pattern found and
/// whose Check takes 3 frames: `checkToLockGoodFrames` is 3, which
/// sync-check's readings take differently (ambiguous 10).
///
/// # Returns
///
/// The document.
fn check_three_doc() -> String {
    doc_with(
        r#"
      <FixedFrameStream name="Inv" frameLengthInBits="16">
        <ContainerRef containerRef="Frame"/>
        <SyncStrategy verifyToLockGoodFrames="0"
                      checkToLockGoodFrames="3">
          <SyncPattern pattern="A5" patternLengthInBits="8"/>
        </SyncStrategy>
      </FixedFrameStream>"#,
    )
}

/// The bytes the sync-check tests push, and the frames each reading
/// finds. Two frames lock the stream; the third's place holds 00 and the
/// fourth's 33, both missed; the fifth's holds A5 44. `within-frames`
/// stays in Check through both misses, finds A5 44 within 3 frames and
/// locks again on it; `consecutive` searches again at the second miss,
/// finds the A5 a byte off the grid, gives A5 33 from there, misses the
/// next two and searches again, to find A5 44. A frame is given once the
/// place of the pattern after it has come, so the last, A5 66, is not.
///
/// # Returns
///
/// The stream of bytes, and the frames each reading finds, as
/// hexadecimal text: `within-frames`', then `consecutive`'s.
fn check_three_case() -> (Vec<Vec<u8>>, String, String) {
    let data = vec![vec![
        0xa5, 0x11, 0xa5, 0x22, 0x00, 0xa5, 0x33, 0x00, 0xa5, 0x44, 0xa5, 0x55,
        0xa5, 0x66,
    ]];
    (
        data,
        "a511a522a544a555".into(),
        "a511a522a533a544a555".into(),
    )
}

#[test]
fn the_sync_check_readings_set_what_check_does() {
    let readings = [("within-frames", true), ("consecutive", false)];
    for (value, within) in readings {
        let flags = sync_with("sync-check", value);
        let m = compile_with(&[&check_three_doc()], &Options::current(flags));
        assert_eq!(m.streams[0].get(&m.recs).check_within, within, "{value}");
        // The generated Rust gives the runtime the reading.
        let code = rust::emit(&m, "inv.xtce", false);
        assert!(
            code.contains(&format!("check_within: {within},")),
            "{value}"
        );
    }
    let got = refusal(&check_three_doc(), sync_without("sync-check"));
    assert!(got.contains("within-frames"), "{got}");
}

#[test]
fn the_run_time_codec_ends_check_as_sync_check_says() {
    let (data, within, consecutive) = check_three_case();
    let readings = [("within-frames", within), ("consecutive", consecutive)];
    for (value, want) in readings {
        let flags = sync_with("sync-check", value);
        let got = runtime_frames(&check_three_doc(), flags, &data, None);
        assert_eq!(got, [want], "{value}");
    }
}

#[test]
fn the_generated_c_ends_check_as_sync_check_says() {
    let (data, within, consecutive) = check_three_case();
    let readings = [("within-frames", within), ("consecutive", consecutive)];
    for (value, want) in readings {
        let flags = sync_with("sync-check", value);
        let Some(got) = c_frames(&check_three_doc(), flags, &data, None) else {
            return;
        };
        assert_eq!(got, [want], "{value}");
    }
}

#[test]
fn the_generated_python_ends_check_as_sync_check_says() {
    let (data, within, consecutive) = check_three_case();
    let readings = [("within-frames", within), ("consecutive", consecutive)];
    for (value, want) in readings {
        let flags = sync_with("sync-check", value);
        let Some(got) = python_frames(&check_three_doc(), flags, &data, None)
        else {
            return;
        };
        assert_eq!(got, [want], "{value}");
    }
}

/// Gives a document with one fixed frame stream, Inv, of 16-bit frames
/// led by the 8-bit pattern A5, which locks on the good pattern after the
/// one Search finds and takes one to lock again after a miss.
///
/// # Returns
///
/// The document.
fn frames_given_doc() -> String {
    doc_with(
        r#"
      <FixedFrameStream name="Inv" frameLengthInBits="16">
        <ContainerRef containerRef="Frame"/>
        <SyncStrategy verifyToLockGoodFrames="1"
                      checkToLockGoodFrames="1">
          <SyncPattern pattern="A5" patternLengthInBits="8"/>
        </SyncStrategy>
      </FixedFrameStream>"#,
    )
}

/// The bytes the frames-given tests push, and the frames each reading
/// gives. The pattern of A5 11 is found in Search, of A5 22 in Verify,
/// which locks the stream, and of A5 33 in Lock; the fourth frame's place
/// holds 00, a miss, which sends the stream to Check; the pattern of
/// A5 55 is found in Check, which locks it again, and those of A5 66 and
/// A5 77 in Lock. A frame is given once the place of the pattern after it
/// has come, so the last, A5 88, is not.
///
/// # Returns
///
/// The stream of bytes, and the frames each reading gives, as hexadecimal
/// text: `locked-only`'s, then `from-locking-frame`'s.
fn frames_given_case() -> (Vec<Vec<u8>>, String, String) {
    let data = vec![vec![
        0xa5, 0x11, 0xa5, 0x22, 0xa5, 0x33, 0x00, 0x44, 0xa5, 0x55, 0xa5, 0x66,
        0xa5, 0x77, 0xa5, 0x88,
    ]];
    (data, "a533a566a577".into(), "a522a533a555a566a577".into())
}

#[test]
fn frames_given_reject_refuses_a_frame_found_outside_lock() {
    let flags = sync_without("frames-given");
    // The document is taken: the refusal is the stream's, at run time.
    let m = compile_with(&[&frames_given_doc()], &Options::current(flags));
    assert_eq!(m.streams[0].get(&m.recs).frames_given, "reject");
    let code = rust::emit(&m, "inv.xtce", false);
    assert!(code.contains("frames_given: pk::FramesGiven::Reject,"));
    let r = Resolutions::parse(flags.split(',')).unwrap();
    let text = frames_given_doc();
    let m =
        dynxtce::Mission::read_from_with([("inv.xtce", text.as_bytes())], &r)
            .unwrap();
    let m = Arc::new(m);
    let (data, _, _) = frames_given_case();
    let mut s = m.stream("/Inv/Inv").unwrap();
    let mut given = 0;
    let e = s.push(&data[0], |_| given += 1).unwrap_err();
    // The first frame, whose pattern was found in Search, is refused once
    // the place of the next pattern comes; none is given.
    assert_eq!(given, 0);
    let got = s.describe(&e, Spelling::CommandLine);
    assert!(got.contains("stream /Inv/Inv"), "{got}");
    assert!(got.contains("starting at bit 0"), "{got}");
    assert!(got.contains("in Search, not in Lock"), "{got}");
    assert!(got.contains("frames-given:reject"), "{got}");
    assert!(got.contains("frames-given:locked-only"), "{got}");
    assert!(got.contains("frames-given:from-locking-frame"), "{got}");
    assert!(got.contains("(undefined 188)"), "{got}");
    // The stream takes nothing more.
    assert!(s.push(&[0xa5, 0x99], |_| given += 1).is_err());
    assert_eq!(given, 0);
    // tcs-xtce 0 gave a frame found in Verify too, which no reading gives.
    check_pin("frames-given", "reject");
}

#[test]
fn the_generated_c_refuses_a_frame_found_outside_lock() {
    let flags = sync_without("frames-given");
    let m = compile_with(&[&frames_given_doc()], &Options::current(flags));
    let code = c::emit(&m, "inv.xtce", Some("sat_")).unwrap();
    let main = "static void none(void* ctx, const uint8_t* f, size_t n) {\n\
                \t(void)ctx;\n\t(void)f;\n\t(void)n;\n\
                \tprintf(\"a frame\\n\");\n}\n\n\
                int main(void) {\n\
                \tstatic const uint8_t d[] = {0xa5, 0x11, 0xa5, 0x22};\n\
                \tsat_InvStream s;\n\
                \txtce_pk_error e;\n\
                \tsat_InvStream_init(&s);\n\
                \tint r = sat_InvStream_push(&s, d, sizeof d, none, NULL, \
                &e);\n\
                \tprintf(\"%d %d %s %s %zu\\n\", r == \
                XTCE_PK_FRAME_OUTSIDE_LOCK, e.code == r, e.field, \
                e.detail, e.bits);\n\
                \treturn 0;\n}\n";
    let Some(got) = run_c(&code, main) else {
        return;
    };
    assert_eq!(got.trim(), "1 1 /Inv/Inv Search 0");
}

#[test]
fn the_generated_python_refuses_a_frame_found_outside_lock() {
    let flags = sync_without("frames-given");
    let m = compile_with(&[&frames_given_doc()], &Options::current(flags));
    let code = python::emit(&m, "inv.xtce").unwrap();
    let script = "import sat\n\
                  from tcsxtce.packet import PacketError\n\
                  s = sat.InvStream()\n\
                  try:\n\
                  \x20   s.push(bytes([0xa5, 0x11, 0xa5, 0x22]))\n\
                  except PacketError as e:\n\
                  \x20   print(e.kind, *e.what)\n";
    let Some(got) = support::run_python(&code, script) else {
        return;
    };
    assert_eq!(got.trim(), "FrameOutsideLock /Inv/Inv Search 0 0");
}

#[test]
fn the_frames_given_readings_set_what_the_stream_gives() {
    let readings = [
        ("locked-only", "LockedOnly"),
        ("from-locking-frame", "FromLockingFrame"),
    ];
    for (value, variant) in readings {
        let flags = sync_with("frames-given", value);
        let m = compile_with(&[&frames_given_doc()], &Options::current(flags));
        assert_eq!(m.streams[0].get(&m.recs).frames_given, value);
        // The generated Rust gives the runtime the reading.
        let code = rust::emit(&m, "inv.xtce", false);
        let want = format!("frames_given: pk::FramesGiven::{variant},");
        assert!(code.contains(&want), "{value}");
    }
}

#[test]
fn the_run_time_codec_gives_the_frames_frames_given_says() {
    let (data, locked, locking) = frames_given_case();
    let readings = [("locked-only", locked), ("from-locking-frame", locking)];
    for (value, want) in readings {
        let flags = sync_with("frames-given", value);
        let got = runtime_frames(&frames_given_doc(), flags, &data, None);
        assert_eq!(got, [want], "{value}");
    }
}

#[test]
fn the_generated_c_gives_the_frames_frames_given_says() {
    let (data, locked, locking) = frames_given_case();
    let readings = [("locked-only", locked), ("from-locking-frame", locking)];
    for (value, want) in readings {
        let flags = sync_with("frames-given", value);
        let Some(got) = c_frames(&frames_given_doc(), flags, &data, None)
        else {
            return;
        };
        assert_eq!(got, [want], "{value}");
    }
}

#[test]
fn the_generated_python_gives_the_frames_frames_given_says() {
    let (data, locked, locking) = frames_given_case();
    let readings = [("locked-only", locked), ("from-locking-frame", locking)];
    for (value, want) in readings {
        let flags = sync_with("frames-given", value);
        let Some(got) = python_frames(&frames_given_doc(), flags, &data, None)
        else {
            return;
        };
        assert_eq!(got, [want], "{value}");
    }
}

/// The bytes the Verify-counting tests push, A5 11 to A5 44, and the
/// frames frames-given's `locked-only` gives: with a
/// `verifyToLockGoodFrames` of 1, the pattern of A5 11 is found in
/// Search and that of A5 22 in Verify, which locks the stream, so A5 33
/// is the first frame found in Lock (Q-frames-1). Counting Search's
/// pattern as Verify's one would lock on A5 11 and give A5 22 too.
///
/// # Returns
///
/// The stream of bytes, and the frames given, as hexadecimal text.
fn verify_one_case() -> (Vec<Vec<u8>>, String) {
    let data = vec![vec![0xa5, 0x11, 0xa5, 0x22, 0xa5, 0x33, 0xa5, 0x44]];
    (data, "a533".into())
}

#[test]
fn the_run_time_codec_needs_a_verify_pattern_after_searchs() {
    let (data, want) = verify_one_case();
    let flags = sync_with("frames-given", "locked-only");
    let got = runtime_frames(&frames_given_doc(), flags, &data, None);
    assert_eq!(got, [want]);
}

#[test]
fn the_generated_c_needs_a_verify_pattern_after_searchs() {
    let (data, want) = verify_one_case();
    let flags = sync_with("frames-given", "locked-only");
    let Some(got) = c_frames(&frames_given_doc(), flags, &data, None) else {
        return;
    };
    assert_eq!(got, [want]);
}

#[test]
fn the_generated_python_needs_a_verify_pattern_after_searchs() {
    let (data, want) = verify_one_case();
    let flags = sync_with("frames-given", "locked-only");
    let Some(got) = python_frames(&frames_given_doc(), flags, &data, None)
    else {
        return;
    };
    assert_eq!(got, [want]);
}

/// Gives the readings of [`SYNC`] with frame-too-long's `reject`, which
/// SYNC leaves at its default, `truncate`.
///
/// # Returns
///
/// The `--resolve-open` value, never freed, as the test options need.
fn too_long_reject() -> &'static str {
    leak(format!("{SYNC},frame-too-long:reject"))
}

/// Gives a document with one variable frame stream, Inv, of HDLC frames
/// of the 16-bit container Frame, the largest it holds.
///
/// # Returns
///
/// The document.
fn too_long_doc() -> String {
    doc_with(
        r#"
      <VariableFrameStream name="Inv">
        <ContainerRef containerRef="Frame"/>
        <SyncStrategy><Flag/></SyncStrategy>
      </VariableFrameStream>"#,
    )
}

/// Gives the bytes of a variable frame stream: a flag, `first`'s bits,
/// a flag, the frame A5 22, a flag, and ones to the end of the byte.
/// None of the frames' bits holds five ones in a row, so that no bit is
/// stuffed.
///
/// # Arguments
///
/// * `first` - The first frame's bits, each 0 or 1.
///
/// # Returns
///
/// The bytes.
fn flagged(first: &[u8]) -> Vec<u8> {
    let flag = [0u8, 1, 1, 1, 1, 1, 1, 0];
    let mut bits: Vec<u8> = flag.to_vec();
    bits.extend_from_slice(first);
    bits.extend(flag);
    bits.extend(bits_of(&[0xa5, 0x22]));
    bits.extend(flag);
    while bits.len() % 8 != 0 {
        bits.push(1);
    }
    pack(&bits)
}

/// The streams of bytes the frame-too-long tests push: a first frame of
/// A5 11, exactly the 16 bits of the largest container; of A5 11 and
/// one bit more, a 0; and of A5 11 A5 11 A5, past the bits the
/// synchronizer keeps. Each is followed by the frame A5 22.
///
/// # Returns
///
/// The three streams of bytes, in that order.
fn too_long_case() -> Vec<Vec<u8>> {
    let exact = bits_of(&[0xa5, 0x11]);
    let mut over = exact.clone();
    over.push(0);
    let far = bits_of(&[0xa5, 0x11, 0xa5, 0x11, 0xa5]);
    vec![flagged(&exact), flagged(&over), flagged(&far)]
}

#[test]
fn frame_too_long_truncate_is_the_default_and_decodes_the_first_bits() {
    // SYNC gives frame-too-long no reading: its default, truncate.
    let m = compile_with(&[&too_long_doc()], &Options::current(SYNC));
    assert_eq!(m.streams[0].get(&m.recs).frame_too_long, "truncate");
    let code = rust::emit(&m, "inv.xtce", false);
    assert!(code.contains("too_long: pk::LongFrames::Truncate,"));
    // Each first frame gives A5 11, cut where it is longer.
    let want = vec!["a511a522".to_string(); 3];
    let data = too_long_case();
    assert_eq!(runtime_frames(&too_long_doc(), SYNC, &data, None), want);
    if let Some(got) = c_frames(&too_long_doc(), SYNC, &data, None) {
        assert_eq!(got, want);
    }
    if let Some(got) = python_frames(&too_long_doc(), SYNC, &data, None) {
        assert_eq!(got, want);
    }
}

#[test]
fn frame_too_long_reject_takes_a_frame_of_the_most_bits() {
    let flags = too_long_reject();
    let data = &too_long_case()[..1];
    let want = ["a511a522"];
    assert_eq!(runtime_frames(&too_long_doc(), flags, data, None), want);
    if let Some(got) = c_frames(&too_long_doc(), flags, data, None) {
        assert_eq!(got, want);
    }
    if let Some(got) = python_frames(&too_long_doc(), flags, data, None) {
        assert_eq!(got, want);
    }
}

#[test]
fn frame_too_long_reject_refuses_a_frame_one_bit_too_long_or_more() {
    let flags = too_long_reject();
    // The document is taken: the refusal is the stream's, at run time.
    let m = compile_with(&[&too_long_doc()], &Options::current(flags));
    assert_eq!(m.streams[0].get(&m.recs).frame_too_long, "reject");
    let code = rust::emit(&m, "inv.xtce", false);
    assert!(code.contains("too_long: pk::LongFrames::Reject,"));
    let r = Resolutions::parse(flags.split(',')).unwrap();
    let text = too_long_doc();
    let m =
        dynxtce::Mission::read_from_with([("inv.xtce", text.as_bytes())], &r)
            .unwrap();
    let m = Arc::new(m);
    for d in &too_long_case()[1..] {
        let mut s = m.stream("/Inv/Inv").unwrap();
        let mut given = 0;
        let e = s.push(d, |_| given += 1).unwrap_err();
        // The frame after it, in the bytes after the refused one, isn't
        // taken.
        assert_eq!(given, 0);
        let got = s.describe(&e, Spelling::CommandLine);
        assert!(got.contains("stream /Inv/Inv"), "{got}");
        assert!(got.contains("more than 16 bits"), "{got}");
        assert!(got.contains("frame-too-long:reject"), "{got}");
        assert!(got.contains("frame-too-long:truncate"), "{got}");
        assert!(got.contains("(undefined 193)"), "{got}");
    }
    // tcs-xtce 0 dropped such a frame, which no reading does.
    check_pin("frame-too-long", "reject");
}

#[test]
fn the_generated_c_refuses_a_frame_too_long() {
    let flags = too_long_reject();
    let m = compile_with(&[&too_long_doc()], &Options::current(flags));
    let code = c::emit(&m, "inv.xtce", Some("sat_")).unwrap();
    let bytes: Vec<String> = too_long_case()[1]
        .iter()
        .map(|b| format!("{b:#04x}"))
        .collect();
    let main = format!(
        "static void none(void* ctx, const uint8_t* f, size_t n) {{\n\
         \t(void)ctx;\n\t(void)f;\n\t(void)n;\n\
         \tprintf(\"a frame\\n\");\n}}\n\n\
         int main(void) {{\n\
         \tstatic const uint8_t d[] = {{{}}};\n\
         \tsat_InvStream s;\n\
         \txtce_pk_error e;\n\
         \tsat_InvStream_init(&s);\n\
         \tint r = sat_InvStream_push(&s, d, sizeof d, none, NULL, &e);\n\
         \tprintf(\"%d %d %s %zu\\n\", r == XTCE_PK_FRAME_TOO_LONG, \
         e.code == r, e.field, e.bits);\n\
         \treturn 0;\n}}\n",
        bytes.join(", ")
    );
    let Some(got) = run_c(&code, &main) else {
        return;
    };
    assert_eq!(got.trim(), "1 1 /Inv/Inv 16");
}

#[test]
fn the_generated_python_refuses_a_frame_too_long() {
    let flags = too_long_reject();
    let m = compile_with(&[&too_long_doc()], &Options::current(flags));
    let code = python::emit(&m, "inv.xtce").unwrap();
    let script = format!(
        "import sat\n\
         from tcsxtce.packet import PacketError\n\
         s = sat.InvStream()\n\
         try:\n\
         \x20   s.push(bytes({:?}))\n\
         except PacketError as e:\n\
         \x20   print(e.kind, *e.what)\n",
        too_long_case()[1]
    );
    let Some(got) = support::run_python(&code, &script) else {
        return;
    };
    assert_eq!(got.trim(), "FrameTooLong /Inv/Inv  16 0");
}
