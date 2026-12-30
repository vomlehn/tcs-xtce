//! Tests of the streams the parser takes from a StreamSet: what it makes
//! of their sync strategies, and how they feed one another. Ported from
//! the Python parser's `python/tests/compiler/test_streams.py`.

mod xtce;

use tcsxtce_parse::model::{stream_functions, Mission, Stream};
use xtce::{
    assert_invalid, assert_loop, assert_reject_only, assert_rejected,
    assert_rejects, assert_unsupported, compile, compile_with, mission,
    resolved, Options,
};

/// Builds telemetry with a container F and a StreamSet.
///
/// # Arguments
///
/// * `stream` - The XML inside the StreamSet.
///
/// # Returns
///
/// The XTCE document.
fn stream_mission(stream: &str) -> String {
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
        </ParameterTypeSet>
        <ParameterSet><Parameter name="A" parameterTypeRef="U8"/>
        </ParameterSet>
        <ContainerSet><SequenceContainer name="F"><EntryList>
          <ParameterRefEntry parameterRef="A"/></EntryList>
        </SequenceContainer></ContainerSet>
        <StreamSet>{stream}</StreamSet>"#
        ),
        "",
    )
}

/// Builds a FixedFrameStream S carrying container F.
///
/// # Arguments
///
/// * `pattern`    - The SyncPattern element's attributes.
/// * `extra`      - XML to put in the SyncStrategy before the SyncPattern.
/// * `attrs`      - More attributes of the FixedFrameStream.
/// * `frame_bits` - The frame length in bits.
///
/// # Returns
///
/// The FixedFrameStream's XML.
fn fixed(pattern: &str, extra: &str, attrs: &str, frame_bits: i64) -> String {
    format!(
        r#"<FixedFrameStream name="S" frameLengthInBits="{frame_bits}"
        {attrs}>
        <ContainerRef containerRef="F"/>
        <SyncStrategy>{extra}<SyncPattern {pattern}/></SyncStrategy>
        </FixedFrameStream>"#
    )
}

/// Gives a mission's only stream.
///
/// # Arguments
///
/// * `m` - The mission.
///
/// # Returns
///
/// The stream.
///
/// # Panics
///
/// If the mission has more or fewer streams than one.
fn only(m: &Mission) -> &Stream {
    assert_eq!(m.streams.len(), 1);
    m.streams[0].get(&m.recs)
}

#[test]
fn a_fixed_frame_stream() {
    // An inverted NRZ-S stream with an AutoInvert reaches undefined 29's
    // invert-target, which tcs-xtce 0 took no reading of, and under its
    // levels undefined 184's start-level.
    let m = compile_with(
        &[&stream_mission(&fixed(
            concat!(
                r#"pattern="FF1ACFFC1D" patternLengthInBits="32" "#,
                r#"mask="0FFFFFF0F0" maskLengthInBits="32""#,
            ),
            r#"<AutoInvert badFramesToAutoInvert="2"/>"#,
            r#"syncApertureInBits="2" pcmType="NRZS" inverted="true""#,
            64,
        ))],
        &Options::resolving("invert-target:levels,start-level:after-inversion"),
    );
    let st = only(&m);
    assert_eq!(
        (st.ident.as_str(), st.container.as_str(), st.fixed),
        ("SStream", "/Sat/F", true)
    );
    // Truncated from the left: the pattern and the mask each to 32 bits.
    assert_eq!(
        (format!("{:X}", st.pattern), format!("{:X}", st.mask)),
        ("1ACFFC1D".to_owned(), "FFFFF0F0".to_owned())
    );
    assert_eq!(
        (st.aperture, st.invert_after, st.pcm.as_str(), st.inverted),
        (2, 128, "NRZS", true)
    );
    assert_eq!((st.verify, st.check), (4, 1));
}

#[test]
fn a_variable_frame_stream() {
    let m = compile(&stream_mission(concat!(
        r#"<VariableFrameStream name="V">"#,
        r#"<ContainerRef containerRef="F"/>"#,
        r#"<SyncStrategy><Flag flagSizeInBits="7" "#,
        r#"flagBitType="zeros"/></SyncStrategy>"#,
        r#"</VariableFrameStream>"#,
    )));
    let st = only(&m);
    assert_eq!(
        (st.fixed, st.flag_bits, st.flag_ones, st.max_bits),
        (false, 7, false, 8)
    );
}

#[test]
fn a_stream_of_a_service() {
    let text = stream_mission(concat!(
        r#"<VariableFrameStream name="V"><ServiceRef "#,
        r#"serviceRef="Svc"/><SyncStrategy><Flag/>"#,
        r#"</SyncStrategy></VariableFrameStream>"#,
    ))
    .replace(
        "</TelemetryMetaData>",
        concat!(
            "</TelemetryMetaData>",
            r#"<ServiceSet><Service name="Svc"><ContainerRefSet>"#,
            r#"<ContainerRef containerRef="F"/></ContainerRefSet>"#,
            r#"</Service></ServiceSet>"#,
        ),
    );
    let m = compile(&text);
    let st = only(&m);
    assert_eq!(
        (st.container.as_str(), st.service.clone(), st.max_bits),
        ("/Sat/Svc", vec!["/Sat/F".to_owned()], 8)
    );
}

#[test]
fn every_pcm_type_xtce_allows_is_supported() {
    // The schema's PCMType allows these six, and nothing else.
    for pcm in ["NRZL", "NRZM", "NRZS", "BiPhaseL", "BiPhaseM", "BiPhaseS"] {
        let m = compile(&stream_mission(&fixed(
            r#"pattern="1ACFFC1D" patternLengthInBits="32""#,
            "",
            &format!(r#"pcmType="{pcm}""#),
            64,
        )));
        assert_eq!(m.streams[0].get(&m.recs).pcm, pcm);
    }
    // Anything else breaks the schema, and the reader refuses it.
    let doc = stream_mission(&fixed(
        r#"pattern="1ACFFC1D" patternLengthInBits="32""#,
        "",
        r#"pcmType="Manchester""#,
        64,
    ));
    let e = tcsxtce_parse::Document::from_bytes(doc.as_bytes()).unwrap_err();
    let want = concat!(
        r#": "Manchester" is not one of the values the XTCE 1.3 schema "#,
        r#"allows for PCMType, which are "NRZL", "NRZM", "NRZS", "#,
        r#""BiPhaseL", "BiPhaseM" and "BiPhaseS"; use one of them"#
    );
    assert!(e.message.ends_with(want), "{}", e.message);
    assert!(
        e.message.starts_with("attribute pcmType on <"),
        "{}",
        e.message
    );
}

#[test]
fn biphase_and_long_patterns() {
    for pcm in ["BiPhaseL", "BiPhaseM", "BiPhaseS"] {
        let m = compile(&stream_mission(&fixed(
            r#"pattern="FAF320034ACFFC1D5A5A" patternLengthInBits="80""#,
            "",
            &format!(r#"pcmType="{pcm}""#),
            160,
        )));
        let st = m.streams[0].get(&m.recs);
        assert_eq!((st.pcm.as_str(), st.pattern_bits), (pcm, 80), "{pcm}");
        assert_eq!(
            format!("{:X}", st.pattern),
            "FAF320034ACFFC1D5A5A",
            "{pcm}"
        );
    }
}

#[test]
fn a_wide_aperture() {
    let m = compile(&stream_mission(&fixed(
        r#"pattern="1ACF" patternLengthInBits="16""#,
        "",
        r#"syncApertureInBits="100""#,
        64,
    )));
    assert_eq!(m.streams[0].get(&m.recs).aperture, 100);
}

#[test]
fn streams_feed_one_another() {
    let custom = concat!(
        r#"<CustomStream name="C" encodedStreamRef="C" "#,
        r#"decodedStreamRef="S"><EncodingAlgorithm name="E"/>"#,
        r#"<DecodingAlgorithm name="D"/></CustomStream>"#,
    );
    let nested = concat!(
        r#"<VariableFrameStream name="V"><ContainerRef "#,
        r#"containerRef="F"/><StreamRef streamRef="S"/><SyncStrategy>"#,
        r#"<Flag/></SyncStrategy></VariableFrameStream>"#,
    );
    let inverted = fixed(
        r#"pattern="1ACF" patternLengthInBits="16""#,
        r#"<AutoInvert><InvertAlgorithm name="I"/></AutoInvert>"#,
        "",
        64,
    );
    let m = compile(&stream_mission(&format!("{nested}{inverted}{custom}")));
    // Each after the streams that feed it.
    assert_eq!(m.streams.len(), 3);
    let (ch, sh, vh) = (m.streams[0], m.streams[1], m.streams[2]);
    let (c, s, v) = (ch.get(&m.recs), sh.get(&m.recs), vh.get(&m.recs));
    assert_eq!(
        (c.key.as_str(), c.custom, c.decoder.as_str(), c.feeder),
        ("/Sat/C", true, "D", None)
    );
    assert_eq!((s.feeder, s.inverter.as_str()), (Some(ch), "I"));
    assert_eq!(v.feeder, Some(sh));
    let functions: Vec<(&str, String)> = stream_functions(&vh, &m.recs)
        .expect("no loop")
        .into_iter()
        .map(|(k, x)| (k, x.get(&m.recs).key.clone()))
        .collect();
    assert_eq!(
        functions,
        [
            ("decode", "/Sat/C".to_owned()),
            ("invert", "/Sat/S".to_owned())
        ]
    );
}

#[test]
fn streams_in_a_loop_are_refused() {
    let custom = concat!(
        r#"<CustomStream name="C" encodedStreamRef="C" "#,
        r#"decodedStreamRef="C"><EncodingAlgorithm name="E"/>"#,
        r#"<DecodingAlgorithm name="D"/></CustomStream>"#,
    );
    let looped = concat!(
        r#"<VariableFrameStream name="V"><ContainerRef "#,
        r#"containerRef="F"/><StreamRef streamRef="W"/><SyncStrategy>"#,
        r#"<Flag/></SyncStrategy></VariableFrameStream>"#,
        r#"<VariableFrameStream name="W"><ContainerRef "#,
        r#"containerRef="F"/><StreamRef streamRef="V"/><SyncStrategy>"#,
        r#"<Flag/></SyncStrategy></VariableFrameStream>"#,
    );
    let cases = [
        (custom, "stream /Sat/C: decodes into itself, a loop"),
        (
            looped,
            "streams feed one another in a loop: /Sat/V <- /Sat/W <- \
             /Sat/V",
        ),
    ];
    for (stream, why) in cases {
        assert_loop(&stream_mission(stream), why);
    }
}

#[test]
fn stream_issues_are_never_skipped() {
    let cases = [(
        fixed(
            concat!(
                r#"pattern="1ACF" patternLengthInBits="16" "#,
                r#"bitLocationFromStartOfContainer="50""#,
            ),
            "",
            "",
            64,
        ),
        "a sync pattern outside the frame",
    )];
    for (stream, why) in cases {
        assert_invalid(&stream_mission(&stream), why);
    }
}

#[test]
fn a_decoding_and_an_invert_algorithm_of_one_name_are_refused() {
    // One name, one algorithm (ambiguous 15), used as a CustomStream's
    // DecodingAlgorithm and as a fixed stream's InvertAlgorithm, which
    // one function can't be.
    let custom = concat!(
        r#"<CustomStream name="C" encodedStreamRef="C" "#,
        r#"decodedStreamRef="S"><EncodingAlgorithm name="E"/>"#,
        r#"<DecodingAlgorithm name="I"/></CustomStream>"#,
    );
    let inverted = fixed(
        r#"pattern="1ACF" patternLengthInBits="16""#,
        r#"<AutoInvert><InvertAlgorithm name="I"/></AutoInvert>"#,
        "",
        64,
    );
    assert_unsupported(
        &stream_mission(&format!("{inverted}{custom}")),
        "algorithm I is used as a DecodingAlgorithm, and also as an \
         InvertAlgorithm",
    );
}

#[test]
fn a_decoding_algorithm_output_set_is_refused() {
    // Setting decoding quality parameters is a processor's work.
    let custom = concat!(
        r#"<CustomStream name="C" encodedStreamRef="C" "#,
        r#"decodedStreamRef="S"><EncodingAlgorithm name="E"/>"#,
        r#"<DecodingAlgorithm name="D"><OutputSet>"#,
        r#"<OutputParameterRef parameterRef="A"/></OutputSet>"#,
        r#"</DecodingAlgorithm></CustomStream>"#,
    );
    let inverted =
        fixed(r#"pattern="1ACF" patternLengthInBits="16""#, "", "", 64);
    assert_unsupported(
        &stream_mission(&format!("{inverted}{custom}")),
        "stream /Sat/C: its DecodingAlgorithm D has an OutputSet",
    );
}

#[test]
fn a_flag_of_fewer_than_two_bits_is_rejected() {
    // Undefined 29: no flag pattern is given, and 1 bit leaves nothing
    // before the bit inserted.
    let v = concat!(
        r#"<VariableFrameStream name="V"><ContainerRef "#,
        r#"containerRef="F"/><SyncStrategy><Flag flagSizeInBits="1"/>"#,
        r#"</SyncStrategy></VariableFrameStream>"#,
    );
    assert_rejected(&stream_mission(v), "short-flag:reject");
}

#[test]
fn a_check_of_more_than_one_frame_is_rejected() {
    // Ambiguous 10: two good markers in a row, or one within two frames.
    let doc = |check: u32| {
        stream_mission(&format!(
            r#"<FixedFrameStream name="S" frameLengthInBits="64">
            <ContainerRef containerRef="F"/>
            <SyncStrategy checkToLockGoodFrames="{check}"
            verifyToLockGoodFrames="0">
            <SyncPattern pattern="1ACF" patternLengthInBits="16"/>
            </SyncStrategy></FixedFrameStream>"#
        ))
    };
    assert_rejects(&doc(2), &doc(1), "sync-check:reject");
    let m = compile(&doc(2));
    assert_eq!(only(&m).check, 2);
}

#[test]
fn a_verify_of_one_frame_or_more_is_rejected() {
    // Ambiguous 10: whether Search's marker counts toward
    // verifyToLockGoodFrames, and what a miss in Verify does. With 0,
    // every reading locks on Search's marker.
    let doc = |verify: &str| {
        stream_mission(&format!(
            r#"<FixedFrameStream name="S" frameLengthInBits="64">
            <ContainerRef containerRef="F"/>
            <SyncStrategy {verify}>
            <SyncPattern pattern="1ACF" patternLengthInBits="16"/>
            </SyncStrategy></FixedFrameStream>"#
        ))
    };
    let fine = doc(r#"verifyToLockGoodFrames="0""#);
    for bad in ["", r#"verifyToLockGoodFrames="1""#] {
        assert_rejects(&doc(bad), &fine, "sync-check:reject");
        let got = resolved(&doc(bad), "sync-check:reject").unwrap_err();
        assert!(got.contains("what a missed marker in Verify"), "{got}");
    }
    assert_eq!(resolved(&doc(""), "sync-check:consecutive"), Ok(()));
    assert_eq!(only(&compile(&doc(""))).verify, 4);
}

#[test]
fn a_mask_as_long_as_its_pattern_is_taken() {
    let doc = |attrs: &str| stream_mission(&fixed(attrs, "", "", 64));
    // Without maskLengthInBits, the mask is as long as its digits make
    // it: FFFF00FF is 32 bits, the pattern's length.
    let m = compile(&doc(concat!(
        r#"pattern="1ACFFC1D" patternLengthInBits="32" "#,
        r#"mask="FFFF00FF""#,
    )));
    assert_eq!(format!("{:X}", only(&m).mask), "FFFF00FF");
    // With it, the mask is that long, truncated from the left, and a mask
    // of fewer digits has zeros on the left.
    for (mask, want) in [("0FF0F0", "FF0F0"), ("F0", "F0")] {
        let m = compile(&doc(&format!(
            r#"pattern="01ACFF" mask="{mask}" maskLengthInBits="20"
               patternLengthInBits="20""#
        )));
        assert_eq!(format!("{:X}", only(&m).mask), want, "{mask}");
    }
}

#[test]
fn a_mask_whose_length_is_not_its_patterns_is_invalid() {
    let doc = |attrs: &str| stream_mission(&fixed(attrs, "", "", 64));
    // maskLengthInBits shorter, and longer, than patternLengthInBits.
    for length in [12, 40] {
        assert_invalid(
            &doc(&format!(
                r#"pattern="1ACFFC1D" patternLengthInBits="32"
                   mask="FFFFFFFF" maskLengthInBits="{length}""#
            )),
            &format!(
                "a SyncPattern whose mask 'FFFFFFFF' has \
                 maskLengthInBits=\"{length}\", but whose pattern has \
                 patternLengthInBits=\"32\"; a mask must be as long as \
                 its pattern"
            ),
        );
    }
    // No maskLengthInBits, and digits for fewer, or more, bits than the
    // pattern's.
    for (mask, digits) in [("FFFF", 4), ("FFFFFFFFFF", 10)] {
        assert_invalid(
            &doc(&format!(
                r#"pattern="1ACFFC1D" patternLengthInBits="32"
                   mask="{mask}""#
            )),
            &format!(
                "has {digits} hexadecimal digits and no maskLengthInBits, \
                 which make it {} bits long, but whose pattern has \
                 patternLengthInBits=\"32\"",
                digits * 4
            ),
        );
    }
    // The fix offered: digits where the pattern is whole octets, and
    // maskLengthInBits where it isn't.
    assert_invalid(
        &doc(r#"pattern="1ACFFC1D" patternLengthInBits="32" mask="FF""#),
        "give the mask 8 hexadecimal digits, or add \
         maskLengthInBits=\"32\"",
    );
    assert_invalid(
        &doc(r#"pattern="1D" patternLengthInBits="5" mask="1F""#),
        "add maskLengthInBits=\"5\", as xs:hexBinary writes whole octets",
    );
}

#[test]
fn a_sync_pattern_longer_than_its_length_is_rejected() {
    // Contradictory 43: the Element Description's example gives the
    // 32-bit marker 1ACFFC1D a patternLengthInBits of 8, and the schema
    // says to truncate the pattern from the left, keeping 1D.
    let doc = |attrs: &str| stream_mission(&fixed(attrs, "", "", 64));
    let fine = doc(r#"pattern="1ACFFC1D" patternLengthInBits="32""#);
    for bad in [
        // The example: three octets too many.
        r#"pattern="1ACFFC1D" patternLengthInBits="8""#,
        // One octet too many, though it is zero.
        r#"pattern="001D" patternLengthInBits="8""#,
        // A one bit above the length, in the octet that holds it.
        r#"pattern="3F" patternLengthInBits="5""#,
    ] {
        assert_rejects(&doc(bad), &fine, "sync-pattern-length:reject");
        let got = resolved(&doc(bad), "sync-pattern-length:reject");
        let got = got.unwrap_err();
        assert!(got.contains("(contradictory 43)"), "{got}");
        assert!(got.contains("truncate-left"), "{got}");
    }
    let got = resolved(
        &doc(r#"pattern="1ACFFC1D" patternLengthInBits="8""#),
        "sync-pattern-length:reject",
    )
    .unwrap_err();
    assert!(got.contains("written in 32 bits"), "{got}");
    assert!(got.contains("keeping 1D"), "{got}");
    // Zeros that only pad the last octet, as xs:hexBinary writes whole
    // octets, hold no more than the length: every reading agrees.
    for padded in [
        r#"pattern="1D" patternLengthInBits="5""#,
        r#"pattern="0ACF" patternLengthInBits="12""#,
    ] {
        assert_eq!(
            resolved(&doc(padded), "sync-pattern-length:reject"),
            Ok(()),
            "{padded}"
        );
    }
    // truncate-left, tcs-xtce 0's reading, keeps the low bits.
    for flags in [
        "sync-pattern-length:truncate-left",
        "sync-pattern-length:tcsxtce-0",
    ] {
        let text = doc(r#"pattern="1ACFFC1D" patternLengthInBits="8""#);
        assert_eq!(resolved(&text, flags), Ok(()), "{flags}");
    }
    let m = compile(&doc(r#"pattern="1ACFFC1D" patternLengthInBits="8""#));
    let st = only(&m);
    assert_eq!(
        (format!("{:X}", st.pattern), st.pattern_bits),
        ("1D".to_owned(), 8)
    );
}

#[test]
fn an_empty_sync_pattern_is_an_issue() {
    // Before, it was read as a pattern of zeros.
    assert_invalid(
        &stream_mission(&fixed(
            r#"pattern="" patternLengthInBits="16""#,
            "",
            "",
            64,
        )),
        "an empty sync pattern",
    );
}

#[test]
fn a_stream_that_decodes_into_one_that_feeds_it_is_a_loop() {
    let custom = concat!(
        r#"<CustomStream name="C" encodedStreamRef="T" "#,
        r#"decodedStreamRef="T"><EncodingAlgorithm name="E"/>"#,
        r#"<DecodingAlgorithm name="D"/></CustomStream>"#,
    );
    let t = concat!(
        r#"<VariableFrameStream name="T"><ContainerRef "#,
        r#"containerRef="F"/><SyncStrategy><Flag/></SyncStrategy>"#,
        r#"</VariableFrameStream>"#,
    );
    for streams in [format!("{custom}{t}"), format!("{t}{custom}")] {
        let doc = stream_mission(&streams);
        let got = resolved(&doc, "").unwrap_err();
        assert!(got.contains("streams feed one another in a loop"), "{got}");
        assert!(
            got.contains("/Sat/C <- /Sat/T <- /Sat/C")
                || got.contains("/Sat/T <- /Sat/C <- /Sat/T"),
            "{got}"
        );
    }
}

#[test]
fn a_stream_decoded_into_by_two_is_refused_in_either_order() {
    // T has a StreamRef to X, and C decodes into it too. Before, C
    // written before T was taken, T's StreamRef replacing C silently.
    let custom = concat!(
        r#"<CustomStream name="C" encodedStreamRef="X" "#,
        r#"decodedStreamRef="T"><EncodingAlgorithm name="E"/>"#,
        r#"<DecodingAlgorithm name="D"/></CustomStream>"#,
    );
    let x = concat!(
        r#"<VariableFrameStream name="X"><ContainerRef "#,
        r#"containerRef="F"/><SyncStrategy><Flag/></SyncStrategy>"#,
        r#"</VariableFrameStream>"#,
    );
    let t = concat!(
        r#"<VariableFrameStream name="T"><ContainerRef "#,
        r#"containerRef="F"/><StreamRef streamRef="X"/><SyncStrategy>"#,
        r#"<Flag/></SyncStrategy></VariableFrameStream>"#,
    );
    for streams in [format!("{custom}{x}{t}"), format!("{x}{t}{custom}")] {
        let doc = stream_mission(&streams);
        assert_reject_only(&resolved(&doc, "").unwrap_err(), "stream-sources");
        let got = resolved(&doc, "").unwrap_err();
        assert!(
            got.contains(
                "stream /Sat/T is fed by both /Sat/C and /Sat/X, and XTCE \
                 doesn't say how the bytes of two sources would combine \
                 (undefined 84)"
            ),
            "{got}"
        );
        assert!(got.contains("a copy of /Sat/T with another name"), "{got}");
    }
}

#[test]
fn a_custom_stream_fed_by_another_and_its_own_input_is_refused() {
    // D reads X and is decoded into by C too: two sources, whichever is
    // linked first. Before, C written before D was taken, D's input
    // replacing C silently.
    let c = concat!(
        r#"<CustomStream name="C" encodedStreamRef="X" "#,
        r#"decodedStreamRef="D"><EncodingAlgorithm name="E"/>"#,
        r#"<DecodingAlgorithm name="Dc"/></CustomStream>"#,
    );
    let d = concat!(
        r#"<CustomStream name="D" encodedStreamRef="X" "#,
        r#"decodedStreamRef="T"><EncodingAlgorithm name="E2"/>"#,
        r#"<DecodingAlgorithm name="Dd"/></CustomStream>"#,
    );
    let x = concat!(
        r#"<VariableFrameStream name="X"><ContainerRef "#,
        r#"containerRef="F"/><SyncStrategy><Flag/></SyncStrategy>"#,
        r#"</VariableFrameStream>"#,
    );
    let t = concat!(
        r#"<VariableFrameStream name="T"><ContainerRef "#,
        r#"containerRef="F"/><SyncStrategy><Flag/></SyncStrategy>"#,
        r#"</VariableFrameStream>"#,
    );
    for streams in [format!("{c}{d}{x}{t}"), format!("{d}{c}{x}{t}")] {
        let got = resolved(&stream_mission(&streams), "").unwrap_err();
        assert!(got.contains("stream /Sat/D is fed by both"), "{got}");
        assert!(got.contains("stream-sources:reject rejects it"), "{got}");
    }
}

#[test]
fn a_sync_pattern_or_mask_is_hexadecimal_digits_alone() {
    // xs:hexBinary has no sign and no `_`, which Python's int(s, 16)
    // takes, and no 0x, which tcs-xtce took before documents were checked
    // against the schema; the check refuses each. The space around it
    // the schema's whiteSpace collapse removes is taken.
    for pattern in ["1A_CF", "-1ACF", "+1ACF", "1A CF", "0x_1ACF", "0x1ACF"] {
        assert_invalid(
            &stream_mission(&fixed(
                &format!(r#"pattern="{pattern}" patternLengthInBits="16""#),
                "",
                "",
                64,
            )),
            "which isn't an even number of hexadecimal digits",
        );
    }
    assert_invalid(
        &stream_mission(&fixed(
            r#"pattern="1ACF" patternLengthInBits="16" mask="F_F""#,
            "",
            "",
            64,
        )),
        "attribute mask of <SyncPattern> is \"F_F\", which isn't",
    );
    for pattern in [" 1ACF ", "1acf"] {
        let m = compile(&stream_mission(&fixed(
            &format!(r#"pattern="{pattern}" patternLengthInBits="16""#),
            "",
            "",
            64,
        )));
        let got = format!("{:X}", only(&m).pattern);
        assert_eq!(got, "1ACF", "{pattern:?}");
    }
}
