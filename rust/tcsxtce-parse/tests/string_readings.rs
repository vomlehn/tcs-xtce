//! Checks the readings of what a string's size tag counts
//! (`size-tag-unit`: bytes, bits or characters), whether a string's
//! sizes count its size tag and terminator (`string-size-includes`),
//! both undefined 12, and what a fixed-size string with neither a
//! terminator nor a size tag holds (`string-fixed-padding`,
//! contradictory 73): each default refusal, and each other reading's
//! effect on the run-time codec, decoding and encoding alike.

mod xtce;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{numbered, Datum, Mission, Resolutions, RunError};
use tcsxtce_parse::setting::Spelling;
use xtce::{
    assert_rejected, command, decoded, encoded, mission, resolved, runtime,
    try_compile_with, typed, Options, TCSXTCE_0,
};

/// A mission whose parameter X is a US-ASCII string with the encoding's
/// size given.
///
/// # Arguments
///
/// * `size` - The StringDataEncoding's size element, SizeInBits or
///            Variable, whole.
///
/// # Returns
///
/// The document.
fn ascii(size: &str) -> String {
    typed(
        &format!(
            r#"<StringParameterType name="S">
             <StringDataEncoding encoding="US-ASCII">{size}
             </StringDataEncoding></StringParameterType>"#
        ),
        "S",
    )
}

/// A string as the run-time codec decodes it.
///
/// # Arguments
///
/// * `s` - The string.
///
/// # Returns
///
/// Its Debug form, as [`decoded`] gives it.
fn text(s: &str) -> Result<String, &'static str> {
    Ok(format!("{:?}", Datum::Str(s)))
}

/// A variable string of at most 64 bits after an 8-bit size tag.
const TAGGED: &str = r#"<Variable maxSizeInBits="64">
    <LeadingSize sizeInBitsOfSizeTag="8"/></Variable>"#;

#[test]
fn a_size_tag_is_rejected_by_default_in_us_ascii_too() {
    // Bytes and bits give different tags in every character set; tcs-xtce
    // once took a tag in US-ASCII under reject, encoding SAFE as 04 53 41
    // 46 45.
    let text = ascii(TAGGED);
    assert_rejected(&text, "size-tag-unit:reject");
    let got = resolved(&text, "size-tag-unit:reject").unwrap_err();
    assert!(got.contains("bytes, bits"), "{got}");
    assert!(got.contains("undefined 12"), "{got}");
}

#[test]
fn a_size_tag_counts_bytes_or_bits() {
    let text = ascii(TAGGED);
    let m = runtime(&text, "size-tag-unit:bytes");
    let packet = b"\x04SAFE";
    assert_eq!(encoded(&m, Datum::Str("SAFE")), Ok(packet.to_vec()));
    assert_eq!(decoded(&m, packet), self::text("SAFE"));
    let m = runtime(&text, "size-tag-unit:bits");
    let packet = b"\x20SAFE";
    assert_eq!(encoded(&m, Datum::Str("SAFE")), Ok(packet.to_vec()));
    assert_eq!(decoded(&m, packet), self::text("SAFE"));
    // 33 bits aren't whole bytes; 72 are more than the string's 64.
    assert_eq!(decoded(&m, b"\x21SAFEX"), Err("InvalidValue"));
    assert_eq!(decoded(&m, b"\x48SAFEMODE!"), Err("TooLong"));
    // A tag of 8 bits counts at most 255 bits, 31 bytes.
    let wide = ascii(
        r#"<Variable maxSizeInBits="512">
        <LeadingSize sizeInBitsOfSizeTag="8"/></Variable>"#,
    );
    let m = runtime(&wide, "size-tag-unit:bits");
    assert!(encoded(&m, Datum::Str(&"A".repeat(31))).is_ok());
    assert!(encoded(&m, Datum::Str(&"A".repeat(32))).is_err());
}

/// A mission whose parameter X is a string in a character set, of at
/// most 128 bits after an 8-bit size tag.
///
/// # Arguments
///
/// * `charset` - The StringDataEncoding's encoding attribute.
///
/// # Returns
///
/// The document.
fn tagged_in(charset: &str) -> String {
    typed(
        &format!(
            r#"<StringParameterType name="S">
             <StringDataEncoding encoding="{charset}">
             <Variable maxSizeInBits="128">
             <LeadingSize sizeInBitsOfSizeTag="8"/></Variable>
             </StringDataEncoding></StringParameterType>"#
        ),
        "S",
    )
}

#[test]
fn a_size_tag_counts_characters_without_the_byte_order_mark() {
    let r = "size-tag-unit:characters";
    // In UTF-8, é takes two bytes and is one character.
    let m = runtime(&tagged_in("UTF-8"), r);
    let packet = b"\x04caf\xc3\xa9";
    assert_eq!(encoded(&m, Datum::Str("café")), Ok(packet.to_vec()));
    assert_eq!(decoded(&m, packet), text("café"));
    // A byte that starts no character.
    assert_eq!(decoded(&m, b"\x01\x80"), Err("InvalidString"));
    // In UTF-16, the byte order mark is no character, and a character
    // beyond U+FFFF, a pair of code units, is one.
    let m = runtime(&tagged_in("UTF-16"), r);
    let packet = b"\x02\xfe\xff\x00A\xd8\x3d\xde\x00";
    assert_eq!(encoded(&m, Datum::Str("A\u{1f600}")), Ok(packet.to_vec()));
    assert_eq!(decoded(&m, packet), text("A\u{1f600}"));
    // Read in the order the mark gives.
    let le = b"\x02\xff\xfeA\x00\x3d\xd8\x00\xde";
    assert_eq!(decoded(&m, le), text("A\u{1f600}"));
    // More characters than the 128 bits after the tag hold.
    let m = runtime(&tagged_in("US-ASCII"), r);
    assert_eq!(decoded(&m, b"\x10SAFEMODESAFEMODE"), Err("TooLong"));
    assert_eq!(decoded(&m, b"\x04SAFE"), text("SAFE"));
}

#[test]
fn a_size_counts_the_tag_in_or_apart() {
    // The conformance suite's string-size-includes: four characters fit
    // 32 bits only where the 16-bit tag is counted apart.
    let text = ascii(
        r#"<Variable maxSizeInBits="32">
        <LeadingSize sizeInBitsOfSizeTag="16"/></Variable>"#,
    );
    let m = runtime(&text, "string-size-includes:counted-in");
    assert!(encoded(&m, Datum::Str("ABCD")).is_err());
    assert_eq!(encoded(&m, Datum::Str("AB")), Ok(b"\0\x02AB".to_vec()));
    let m = runtime(&text, "string-size-includes:counted-apart");
    let packet = b"\0\x04ABCD";
    assert_eq!(encoded(&m, Datum::Str("ABCD")), Ok(packet.to_vec()));
    assert_eq!(decoded(&m, packet), self::text("ABCD"));
    assert!(encoded(&m, Datum::Str("ABCDE")).is_err());
    let r = "string-size-includes:counted-apart,size-tag-unit:bits";
    let m = runtime(&text, r);
    assert_eq!(encoded(&m, Datum::Str("ABCD")), Ok(b"\0\x20ABCD".to_vec()));
    // A fixed size with a tag: the tag, then 32 bits of characters.
    let fixed = ascii(
        r#"<SizeInBits><Fixed><FixedValue>32</FixedValue></Fixed>
        <LeadingSize sizeInBitsOfSizeTag="8"/></SizeInBits>"#,
    );
    let m = runtime(&fixed, "string-size-includes:counted-apart");
    assert_eq!(encoded(&m, Datum::Str("AB")), Ok(b"\x02AB\0\0".to_vec()));
    assert_eq!(decoded(&m, b"\x04ABCD"), self::text("ABCD"));
}

#[test]
fn a_size_counts_the_terminator_in_or_apart() {
    let fixed = ascii(
        r#"<SizeInBits><Fixed><FixedValue>32</FixedValue></Fixed>
        <TerminationChar>00</TerminationChar></SizeInBits>"#,
    );
    // Counted in: four characters fill the field, with no terminator.
    let m = runtime(&fixed, "string-size-includes:counted-in");
    assert_eq!(encoded(&m, Datum::Str("ABCD")), Ok(b"ABCD".to_vec()));
    assert_eq!(encoded(&m, Datum::Str("AB")), Ok(b"AB\0\0".to_vec()));
    // Counted apart: the terminator always follows the characters, in a
    // byte of its own beyond their 32 bits.
    let m = runtime(&fixed, "string-size-includes:counted-apart");
    assert_eq!(encoded(&m, Datum::Str("ABCD")), Ok(b"ABCD\0".to_vec()));
    assert_eq!(encoded(&m, Datum::Str("AB")), Ok(b"AB\0\0\0".to_vec()));
    assert!(encoded(&m, Datum::Str("ABCDE")).is_err());
    assert_eq!(decoded(&m, b"ABCD\0"), text("ABCD"));
    assert_eq!(decoded(&m, b"AB\0\0\0"), text("AB"));
    // No terminator where one must follow.
    assert_eq!(decoded(&m, b"ABCDE"), Err("Unterminated"));
    // A variable string: at most 32 bits of characters, then the
    // terminator.
    let variable = ascii(
        r#"<Variable maxSizeInBits="32">
        <TerminationChar>00</TerminationChar></Variable>"#,
    );
    let m = runtime(&variable, "string-size-includes:counted-in");
    assert!(encoded(&m, Datum::Str("ABCD")).is_err());
    let m = runtime(&variable, "string-size-includes:counted-apart");
    assert_eq!(encoded(&m, Datum::Str("ABCD")), Ok(b"ABCD\0".to_vec()));
    assert_eq!(decoded(&m, b"ABCD\0"), text("ABCD"));
    assert!(encoded(&m, Datum::Str("ABCDE")).is_err());
}

/// An 8-byte fixed-size string with neither a terminator nor a size tag,
/// as the conformance suite's string-fixed-padding test has it.
const PADDED: &str = r#"<SizeInBits><Fixed><FixedValue>64</FixedValue>
    </Fixed></SizeInBits>"#;

#[test]
fn a_fixed_string_without_a_terminator_is_rejected_by_default() {
    let text = ascii(PADDED);
    assert_rejected(&text, "string-fixed-padding:reject");
    let got = resolved(&text, "string-fixed-padding:reject").unwrap_err();
    assert!(got.contains("keep-padding, strip-nul"), "{got}");
    assert!(got.contains("contradictory 73"), "{got}");
}

#[test]
fn keep_padding_is_the_whole_field_both_ways() {
    // Decoding keeps the zero bytes, and so encoding refuses a value that
    // doesn't fill the field rather than padding it: tcs-xtce once
    // decoded as keep-padding but encoded SAFE followed by zeros.
    let m = runtime(&ascii(PADDED), "string-fixed-padding:keep-padding");
    let short = b"SAFE\0\0\0\0";
    assert_eq!(decoded(&m, short), text("SAFE\0\0\0\0"));
    assert_eq!(encoded(&m, Datum::Str("SAFE\0\0\0\0")), Ok(short.to_vec()));
    let got = encoded(&m, Datum::Str("SAFE")).unwrap_err();
    assert!(got.starts_with("pack: "), "{got}");
    assert_eq!(decoded(&m, b"SAFEMODE"), text("SAFEMODE"));
    assert_eq!(
        encoded(&m, Datum::Str("SAFEMODE")),
        Ok(b"SAFEMODE".to_vec())
    );
    assert!(encoded(&m, Datum::Str("SAFEMODE!")).is_err());
}

#[test]
fn strip_nul_ends_at_the_first_zero_both_ways() {
    let m = runtime(&ascii(PADDED), "string-fixed-padding:strip-nul");
    let short = b"SAFE\0\0\0\0";
    assert_eq!(decoded(&m, short), text("SAFE"));
    assert_eq!(encoded(&m, Datum::Str("SAFE")), Ok(short.to_vec()));
    assert_eq!(decoded(&m, b"SAFE\0ODE"), text("SAFE"));
    assert_eq!(decoded(&m, b"SAFEMODE"), text("SAFEMODE"));
    assert_eq!(
        encoded(&m, Datum::Str("SAFEMODE")),
        Ok(b"SAFEMODE".to_vec())
    );
    assert!(encoded(&m, Datum::Str("SAFEMODE!")).is_err());
}

/// A mission whose parameter X is a string of a fixed size in a
/// character set, with neither a terminator nor a size tag.
///
/// # Arguments
///
/// * `charset` - The StringDataEncoding's encoding attribute.
/// * `bits`    - The fixed size.
///
/// # Returns
///
/// The document.
fn fixed_in(charset: &str, bits: u32) -> String {
    typed(
        &format!(
            r#"<StringParameterType name="S">
             <StringDataEncoding encoding="{charset}"><SizeInBits>
             <Fixed><FixedValue>{bits}</FixedValue></Fixed></SizeInBits>
             </StringDataEncoding></StringParameterType>"#
        ),
        "S",
    )
}

#[test]
fn strip_nul_ends_at_the_first_zero_code_unit() {
    // Under nul-width:whole-character a zero byte that is half of a UTF-16
    // code unit, or a quarter of a UTF-32 one, ends nothing: a rule that
    // stopped at the first zero byte would give both strings empty.
    let r = "string-fixed-padding:strip-nul,nul-width:whole-character";
    let m = runtime(&fixed_in("UTF-16BE", 48), r);
    let packet = b"\x00\x41\x20\xac\x00\x00";
    assert_eq!(decoded(&m, packet), text("A\u{20ac}"));
    assert_eq!(encoded(&m, Datum::Str("A\u{20ac}")), Ok(packet.to_vec()));
    let m = runtime(&fixed_in("UTF-32BE", 64), r);
    let packet = b"\x00\x00\x03\xa9\x00\x00\x00\x00";
    assert_eq!(decoded(&m, packet), text("\u{3a9}"));
    assert_eq!(encoded(&m, Datum::Str("\u{3a9}")), Ok(packet.to_vec()));
}

#[test]
fn strip_nul_in_utf16_and_utf32_is_rejected_by_default() {
    // XTCE's NUL is the one byte 00, which in UTF-16 and UTF-32 may be a
    // zero byte or a whole zero character (ambiguous 108).
    let r = "string-fixed-padding:strip-nul,nul-width:reject";
    for (charset, bits) in [
        ("UTF-16", 48),
        ("UTF-16LE", 48),
        ("UTF-16BE", 48),
        ("UTF-32", 64),
        ("UTF-32LE", 64),
        ("UTF-32BE", 64),
    ] {
        let text = fixed_in(charset, bits);
        let got = resolved(&text, r).unwrap_err();
        assert!(got.contains("nul-width:reject rejects it"), "{got}");
        assert!(got.contains("whole-character"), "{got}");
        assert!(got.contains("ambiguous 108"), "{got}");
        assert!(got.contains(charset), "{got}");
        assert_strip_nul_refused_now(&text);
    }
    // Where a zero byte is the NUL character the readings agree, and
    // nothing is refused.
    for charset in ["US-ASCII", "ISO-8859-1", "Windows-1252", "UTF-8"] {
        assert_eq!(resolved(&fixed_in(charset, 64), r), Ok(()), "{charset}");
    }
    // Nor is a string kept whole, which strips no NUL.
    let r = "string-fixed-padding:keep-padding,nul-width:reject";
    assert_eq!(resolved(&fixed_in("UTF-16BE", 48), r), Ok(()));
}

/// Asserts that this version's defaults, with
/// `string-fixed-padding:strip-nul`, refuse a document as `nul-width`'s
/// `reject` does.
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Panics
///
/// If the document is taken, or refused for another reason.
fn assert_strip_nul_refused_now(text: &str) {
    // UTF-16LE and UTF-32LE have no byteOrder, whose default contradicts
    // them; that issue is settled here so as to reach this one.
    let o = Options::current(
        "string-fixed-padding:strip-nul,charset-byte-order:charset-wins",
    );
    let got = try_compile_with(&[text], &o).unwrap_err().to_string();
    assert!(got.contains(r#"["nul-width:reject"]) rejects it"#), "{got}");
}

/// A mission with a meta-command C whose arguments are N, an 8-bit
/// count of bytes, and S, a US-ASCII string whose size N gives, each in
/// the command after the other.
///
/// # Arguments
///
/// * `ends` - The Variable size's LeadingSize or TerminationChar, whole.
///
/// # Returns
///
/// The document.
fn sized_argument(ends: &str) -> String {
    let c = command(
        "C",
        r#"<Argument name="N" argumentTypeRef="U8"/>
           <Argument name="S" argumentTypeRef="S"/>"#,
        r#"<ArgumentRefEntry argumentRef="N"/>
           <ArgumentRefEntry argumentRef="S"/>"#,
    );
    mission(
        "",
        &format!(
            r#"<ArgumentTypeSet>
             <IntegerArgumentType name="U8">
               <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
             <StringArgumentType name="S">
               <StringDataEncoding encoding="US-ASCII">
               <Variable maxSizeInBits="64"><DynamicValue>
                 <ArgumentInstanceRef argumentRef="N"/>
                 <LinearAdjustment slope="8"/></DynamicValue>{ends}
               </Variable></StringDataEncoding></StringArgumentType>
             </ArgumentTypeSet><MetaCommandSet>{c}</MetaCommandSet>"#
        ),
    )
}

/// Encodes meta-command C of a mission [`sized_argument`] builds.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `n` - N's value, the bytes S's size gives.
/// * `s` - S's value.
///
/// # Returns
///
/// The command's bytes.
///
/// # Errors
///
/// Why encoding failed, as text.
fn sent(m: &Mission, n: i128, s: &str) -> Result<Vec<u8>, String> {
    let c = m.meta_command(m.top(), "/Sat/C").unwrap();
    let mut store = m.store();
    store
        .set(m.argument(c, "N").unwrap(), Datum::Int(n))
        .unwrap();
    store
        .set(m.argument(c, "S").unwrap(), Datum::Str(s))
        .unwrap();
    let mut out = Buffer::with_capacity(16);
    m.pack(c, &store, &mut out)
        .map(|b| b.to_vec())
        .map_err(|e| e.to_string())
}

/// Decodes meta-command C of a mission [`sized_argument`] builds.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `data` - The command's bytes.
///
/// # Returns
///
/// S's value as Debug text.
///
/// # Errors
///
/// The kind of error decoding gives.
fn received(m: &Mission, data: &[u8]) -> Result<String, &'static str> {
    let c = m.meta_command(m.top(), "/Sat/C").unwrap();
    let mut scratch = m.scratch();
    m.unpack(c, data, &mut scratch).map_err(|e| match e {
        RunError::Packet(p) => p.error.kind(),
        e => panic!("{e}"),
    })?;
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    Ok(format!(
        "{:?}",
        store.get(m.argument(c, "S").unwrap()).unwrap()
    ))
}

/// Checks that a document is refused under
/// `string-size-includes:counted-apart`, with a size another value gives
/// a string as its whole allocation, by the parser and by the run-time
/// codec, whatever else is chosen, and that the refusal says why and
/// names `counted-in`.
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Panics
///
/// If either takes it, or says something else.
fn assert_apart_refused(text: &str) {
    let flags = "string-size-includes:counted-apart";
    let parsed = resolved(text, flags).unwrap_err();
    let read = Resolutions::parse([TCSXTCE_0, flags]).unwrap();
    let err = match Mission::read_from_with(numbered([text.as_bytes()]), &read)
    {
        Ok(_) => panic!("the run-time codec took it"),
        Err(e) => e,
    };
    // A library caller is told of the library's settings, and the
    // tcs-xtce program of its options, which name the reading in force
    // and the one that relaxes the refusal.
    let codec = err.to_string();
    assert!(!codec.contains("--resolve-open"), "{codec}");
    let line = err.render(Spelling::CommandLine);
    assert!(
        line.contains("--resolve-open string-size-includes:counted-apart"),
        "{line}"
    );
    assert!(
        line.contains("give --resolve-open string-size-includes:counted-in"),
        "{line}"
    );
    for got in [parsed, codec] {
        assert!(got.contains("whole allocation"), "{got}");
        assert!(got.contains("counted-apart puts the"), "{got}");
        assert!(got.contains("string-size-includes:counted-in"), "{got}");
    }
}

#[test]
fn an_argument_size_another_value_gives_counts_the_end_in() {
    // string-size-includes covers a size an ArgumentInstanceRef gives
    // as it does a parameter's. That size is the string's whole
    // allocation: the terminator or the size tag lies inside N bytes, and
    // counted-apart, which would put it beyond them, is refused.
    let ended = sized_argument("<TerminationChar>00</TerminationChar>");
    assert_rejected(&ended, "string-size-includes:reject");
    let m = runtime(&ended, "string-size-includes:counted-in");
    assert_eq!(sent(&m, 4, "AB"), Ok(b"\x04AB\0\0".to_vec()));
    assert_eq!(sent(&m, 4, "ABCD"), Ok(b"\x04ABCD".to_vec()));
    assert_eq!(received(&m, b"\x04AB\0\0"), text("AB"));
    assert_eq!(received(&m, b"\x04ABCD"), text("ABCD"));
    assert_apart_refused(&ended);
    let tagged = sized_argument(r#"<LeadingSize sizeInBitsOfSizeTag="8"/>"#);
    assert_rejected(&tagged, "string-size-includes:reject");
    let m = runtime(&tagged, "string-size-includes:counted-in");
    assert_eq!(sent(&m, 4, "AB"), Ok(b"\x04\x02AB\0".to_vec()));
    assert!(sent(&m, 4, "ABCD").is_err());
    assert_eq!(received(&m, b"\x04\x02AB\0"), text("AB"));
    assert_apart_refused(&tagged);
}
