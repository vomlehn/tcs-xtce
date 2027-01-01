//! Checks the readings of points XTCE leaves open that `--resolve-open`
//! chooses for a date and time from an OffsetFrom (`offset-from-value`),
//! a string type's restrictionPattern (`restriction-pattern`), a string
//! alarm's pattern (`alarm-pattern`), the layout of BCD
//! (`bcd-size`), a 1-bit signed integer (`signed-one-bit`) and a
//! calibrated integer of more than 64 bits (`wide-calibration`), a float
//! size the schema gives only other formats (`float-size`), a number held
//! as text (`number-text`), a least significant bit first value that isn't
//! whole bytes (`partial-bit-order`), a least significant bit first value
//! of whole bytes, a least significant bit first string or binary
//! data (`string-bit-order`), binary data that isn't whole bytes
//! (`binary-partial`), how many bits such data occupies (settled), and a
//! little-endian value that isn't whole bytes (`partial-byte-order`, and
//! the layouts of space_packet_parser and Yamcs that
//! `--match-implementation partial-byte-order` copies): each default
//! refusal, and each other reading's effect on the run-time codec. Points with
//! no reading to choose are checked to be refused, naming their issue.

mod xtce;

use tcsxtce_parse::dynxtce::{Datum, SetError};
use tcsxtce_parse::regex::{compile_pattern, compile_restriction};
use tcsxtce_parse::resolve::Resolutions;
use tcsxtce_parse::setting::Spelling;
use xtce::{
    assert_reject_only, assert_rejected, decoded, encoded, resolved,
    round_trip, runtime, typed,
};

/// A mission whose parameter X is a string of a 32-bit size tag and up to
/// 8 bytes of UTF-8, with a restrictionPattern.
///
/// # Arguments
///
/// * `pattern` - The restrictionPattern.
///
/// # Returns
///
/// The document.
fn restricted(pattern: &str) -> String {
    typed(
        &format!(
            r#"<StringParameterType name="S" restrictionPattern="{pattern}">
             <StringDataEncoding><Variable maxSizeInBits="96">
               <LeadingSize sizeInBitsOfSizeTag="32"/></Variable>
             </StringDataEncoding></StringParameterType>"#
        ),
        "S",
    )
}

/// A string as X's packet holds it: a 32-bit length, then the UTF-8.
///
/// # Arguments
///
/// * `s` - The string.
///
/// # Returns
///
/// The packet.
fn tagged(s: &str) -> Vec<u8> {
    let mut b = (s.len() as u32).to_be_bytes().to_vec();
    b.extend_from_slice(s.as_bytes());
    b
}

#[test]
fn a_restriction_pattern_in_the_syntax_read_is_taken_by_default() {
    let text = restricted("^PSU-B:");
    assert_eq!(resolved(&text, ""), Ok(()));
}

#[test]
fn a_restriction_pattern_matches_a_part_of_the_string() {
    // A part may match, as the Element Description's anchored examples
    // settle (undefined 18), with no option: the whole string must match
    // only where the pattern anchors both ends. whole, the reading the
    // examples rule out, refused "xAB1y", "PSU-B:on" and "is on", and
    // "anything" for the empty pattern.
    for (pattern, s, ok) in [
        ("[A-Z]{2}\\d", "AB1", true),
        ("[A-Z]{2}\\d", "xAB1y", true),
        ("[A-Z]{2}\\d", "ab1", false),
        ("^[A-Z]{2}\\d$", "xAB1y", false),
        ("^PSU-B:", "PSU-B:on", true),
        ("^PSU-B:", "x PSU-B:", false),
        ("on$", "is on", true),
        ("on$", "is on\n", true),
        ("on$", "on off", false),
        ("", "anything", true),
    ] {
        let text = restricted(pattern);
        let m = runtime(&text, "");
        let what = format!("{pattern:?} on {s:?}");
        let got = decoded(&m, &tagged(s));
        if ok {
            assert_eq!(got, Ok(format!("{:?}", Datum::Str(s))), "{what}");
            assert_eq!(encoded(&m, Datum::Str(s)), Ok(tagged(s)), "{what}");
        } else {
            assert_eq!(got, Err("OutOfRange"), "{what}");
            assert_eq!(
                encoded(&m, Datum::Str(s)),
                Err(format!("set: {:?}", SetError::OutOfRange)),
                "{what}"
            );
        }
    }
}

#[test]
fn a_restriction_pattern_refuses_an_initial_value_that_does_not_match() {
    let text = restricted("[A-Z]{2}\\d").replace(
        r#"restrictionPattern="#,
        r#"initialValue="ab1" restrictionPattern="#,
    );
    let got = resolved(&text, "").unwrap_err();
    assert!(got.contains("doesn't match type /Sat/S's restrictionPattern"));
    let fine = text.replace("ab1", "AB1");
    assert_eq!(resolved(&fine, ""), Ok(()));
}

#[test]
fn a_restriction_pattern_takes_only_what_string_alarms_take() {
    for (pattern, what) in [
        ("(a)\\1", "a backreference"),
        ("a(?=b)", "a lookaround"),
        ("[[:alpha:]]", "a POSIX class"),
        ("(?m)a", "flags other than (?i)"),
    ] {
        let got = compile_restriction(pattern)
            .unwrap_err()
            .render(Spelling::CommandLine);
        assert!(got.contains(what), "{pattern}: {got}");
        assert!(got.contains("restrictionPattern"), "{got}");
        assert!(got.contains("restriction-pattern:reject"), "{got}");
        assert!(got.contains("undefined 18"), "{got}");
    }
    // A pattern that isn't a regular expression is an issue.
    let got = compile_restriction("a(")
        .unwrap_err()
        .render(Spelling::CommandLine);
    assert!(got.contains("not a regular expression"), "{got}");
}

#[test]
fn an_alarm_pattern_outside_the_syntax_is_its_own_issue() {
    for (pattern, what) in [
        ("(a)\\1", "a backreference"),
        ("a(?=b)", "a lookaround"),
        ("\\p{L}", "a Unicode class"),
        ("[[:alpha:]]", "a POSIX class"),
        ("[a[b]]", "a class in a class"),
        ("[a&&b]", "a class operation"),
        ("(?m)a", "flags other than (?i)"),
        ("(?i:a)", "flags in a group"),
    ] {
        let got = compile_pattern(pattern)
            .unwrap_err()
            .render(Spelling::CommandLine);
        assert!(got.contains(what), "{pattern}: {got}");
        assert!(got.contains("alarm-pattern:reject rejects it"), "{got}");
        assert!(got.contains("undefined 40"), "{got}");
    }
}

#[test]
fn a_date_and_time_from_an_offset_from_is_rejected() {
    let text = typed(
        r#"<AbsoluteTimeParameterType name="T"
             initialValue="2020-01-01T00:00:00Z"><Encoding>
             <IntegerDataEncoding sizeInBits="32"/></Encoding>
             <ReferenceTime><OffsetFrom parameterRef="X"/></ReferenceTime>
           </AbsoluteTimeParameterType>"#,
        "T",
    );
    assert_rejected(&text, "offset-from-value:reject");
    let got = resolved(&text, "").unwrap_err();
    assert!(got.contains("undefined 15"), "{got}");
    // With no date and time, the type is read.
    let fine = text.replace(r#"initialValue="2020-01-01T00:00:00Z""#, "");
    assert_eq!(resolved(&fine, ""), Ok(()));
}

/// A mission whose parameter X is an unsigned integer of some BCD.
///
/// # Arguments
///
/// * `bits`     - Its size in bits.
/// * `encoding` - `BCD` or `packedBCD`.
///
/// # Returns
///
/// The document.
fn bcd(bits: u32, encoding: &str) -> String {
    typed(
        &format!(
            r#"<IntegerParameterType name="B" signed="false">
             <IntegerDataEncoding sizeInBits="{bits}" encoding="{encoding}"/>
           </IntegerParameterType>"#
        ),
        "B",
    )
}

#[test]
fn bcd_is_rejected_by_default_whatever_its_size() {
    // No document says how BCD or packed BCD lays out its digits, even in
    // whole bytes, so reject refuses every size; tcs-xtce once took whole
    // bytes under reject.
    for encoding in ["BCD", "packedBCD"] {
        for bits in [8, 12, 16, 32] {
            let text = bcd(bits, encoding);
            if bits % 8 == 0 {
                assert_rejected(&text, "bcd-size:reject");
            }
            let got = resolved(&text, "bcd-size:reject").unwrap_err();
            assert!(got.contains("bcd-size:reject rejects it"), "{got}");
            assert!(got.contains("bcd-size its other resolution, nibbles"));
            assert!(got.contains("undefined 11"), "{got}");
            assert_eq!(resolved(&text, "bcd-size:nibbles"), Ok(()));
        }
        // tcs-xtce 0 took whole bytes, and refused other sizes, as its
        // pin still does.
        assert_eq!(resolved(&bcd(16, encoding), "bcd-size:tcsxtce-0"), Ok(()));
        let got =
            resolved(&bcd(12, encoding), "bcd-size:tcsxtce-0").unwrap_err();
        assert!(got.contains("tcsxtce-0 rejects it"), "{got}");
        // A size that isn't 4-bit groups is refused under either reading,
        // as bcd-bits, which has none.
        for resolve in ["", "bcd-size:nibbles"] {
            let got = resolved(&bcd(10, encoding), resolve).unwrap_err();
            assert!(got.contains("aren't whole 4-bit groups"), "{got}");
            assert_reject_only(&got, "bcd-bits");
        }
    }
}

#[test]
fn bcd_of_whole_bytes_under_nibbles() {
    // packedBCD holds two digits to the byte; BCD one in the low 4 bits
    // of each byte, as the conformance suite's int-bcd test has them.
    let r = "bcd-size:nibbles";
    let m = runtime(&bcd(16, "packedBCD"), r);
    assert_eq!(decoded(&m, &[0x12, 0x34]), Ok("Int(1234)".into()));
    assert_eq!(encoded(&m, Datum::Int(9999)), Ok(vec![0x99, 0x99]));
    let m = runtime(&bcd(8, "BCD"), r);
    assert_eq!(decoded(&m, &[0x05]), Ok("Int(5)".into()));
    assert_eq!(encoded(&m, Datum::Int(9)), Ok(vec![0x09]));
    assert!(encoded(&m, Datum::Int(10)).is_err());
}

#[test]
fn bcd_of_6_10_or_14_bits_is_refused_by_every_codec() {
    // A size that isn't 4-bit groups has no layout (bcd-bits): the
    // compiler, which every generator reads through, and the run-time
    // codec both refuse it, so neither counts its digits.
    use tcsxtce_parse::dynxtce::{numbered, Mission, Resolutions};
    for bits in [6, 10, 14] {
        for encoding in ["BCD", "packedBCD"] {
            for resolve in ["", "bcd-size:nibbles"] {
                let text = bcd(bits, encoding);
                let got = resolved(&text, resolve).unwrap_err();
                assert!(got.contains("aren't whole 4-bit groups"), "{got}");
                let flags = Resolutions::parse(xtce::given([resolve])).unwrap();
                let read = Mission::read_from_with(
                    numbered([text.as_bytes()]),
                    &flags,
                );
                let said = match read {
                    Err(e) => e.render(Spelling::CommandLine),
                    Ok(m) => m.unsupported().join("\n"),
                };
                assert!(
                    said.contains("aren't whole 4-bit groups"),
                    "{bits} {encoding} {resolve}: {said}"
                );
            }
        }
    }
}

#[test]
fn the_compiler_and_run_time_codec_agree_on_what_encodings_hold() {
    // compile::types::int_range, which the generators read, and
    // RangeOf::limits, which the run-time codec's Store reads, for every
    // size each encoding takes: BCD's in 4-bit groups only (bcd-bits).
    use num_bigint::BigInt;
    use tcsxtce_parse::compile::types::int_range;
    use tcsxtce_parse::dynxtce::RangeOf;
    use tcsxtce_parse::model::{IntEnc, Order};
    for (encoding, of) in [
        ("unsigned", RangeOf::Unsigned),
        ("twosComplement", RangeOf::TwosComplement),
        ("signMagnitude", RangeOf::SignMagnitude),
        ("onesComplement", RangeOf::OnesComplement),
        ("BCD", RangeOf::Bcd),
        ("packedBCD", RangeOf::PackedBcd),
    ] {
        for bits in 1..=128u32 {
            let bcd = encoding.ends_with("BCD");
            if bcd && bits % 4 != 0 {
                continue;
            }
            let e = IntEnc {
                bits: i64::from(bits),
                encoding: encoding.into(),
                order: Order::Be,
                lsb: false,
            };
            let (lo, hi) = of.limits(bits);
            assert_eq!(
                int_range(&e),
                (BigInt::from(lo), BigInt::from(hi)),
                "{encoding} {bits}"
            );
        }
    }
}

#[test]
fn bcd_of_4_bit_groups_holds_a_digit_in_each() {
    // packedBCD of 12 bits holds three digits; BCD of 12 bits a digit in
    // its first 4 bits, then one in its byte; BCD of 4 bits one digit.
    let r = "bcd-size:nibbles";
    let m = runtime(&bcd(12, "packedBCD"), r);
    assert_eq!(decoded(&m, &[0x34, 0x50]), Ok("Int(345)".into()));
    assert_eq!(encoded(&m, Datum::Int(345)), Ok(vec![0x34, 0x50]));
    assert!(encoded(&m, Datum::Int(1000)).is_err());
    let m = runtime(&bcd(12, "BCD"), r);
    assert_eq!(decoded(&m, &[0x10, 0x70]), Ok("Int(17)".into()));
    assert_eq!(encoded(&m, Datum::Int(17)), Ok(vec![0x10, 0x70]));
    assert!(encoded(&m, Datum::Int(100)).is_err());
    assert_eq!(decoded(&m, &[0x1a, 0x70]), Err("InvalidValue"));
    let m = runtime(&bcd(4, "BCD"), r);
    assert_eq!(decoded(&m, &[0x90]), Ok("Int(9)".into()));
    assert_eq!(encoded(&m, Datum::Int(9)), Ok(vec![0x90]));
    assert!(encoded(&m, Datum::Int(10)).is_err());
}

/// A mission whose parameter X is a 1-bit signed integer.
///
/// # Arguments
///
/// * `encoding` - Its encoding.
///
/// # Returns
///
/// The document.
fn one_bit(encoding: &str) -> String {
    typed(
        &format!(
            r#"<IntegerParameterType name="S1">
             <IntegerDataEncoding sizeInBits="1" encoding="{encoding}"/>
           </IntegerParameterType>"#
        ),
        "S1",
    )
}

#[test]
fn a_one_bit_signed_integer_follows_its_encodings_arithmetic() {
    for encoding in ["signMagnitude", "onesComplement"] {
        let text = one_bit(encoding);
        // Refused by default, and under twos, which is about two's
        // complement alone.
        for resolve in ["", "signed-one-bit:twos"] {
            let got = resolved(&text, resolve).unwrap_err();
            assert!(got.contains("signed-one-bit:arithmetic"), "{got}");
        }
        // By default, as signed-one-bit's reject refusal.
        assert_rejected(&text, "signed-one-bit:reject");
        // Both bits are 0 (+0 and -0); 0 is written as a 0 bit.
        let m = runtime(&text, "signed-one-bit:arithmetic");
        assert_eq!(decoded(&m, &[0x80]), Ok("Int(0)".into()));
        assert_eq!(decoded(&m, &[0x00]), Ok("Int(0)".into()));
        assert_eq!(encoded(&m, Datum::Int(0)), Ok(vec![0x00]));
        for v in [-1, 1] {
            assert!(encoded(&m, Datum::Int(v)).is_err(), "{encoding} {v}");
        }
    }
    // Two's complement holds 0 and -1, as under twos.
    let m = runtime(&one_bit("twosComplement"), "signed-one-bit:arithmetic");
    assert_eq!(decoded(&m, &[0x80]), Ok("Int(-1)".into()));
    assert_eq!(encoded(&m, Datum::Int(-1)), Ok(vec![0x80]));
    assert!(encoded(&m, Datum::Int(1)).is_err());
}

/// A mission whose parameter X is a calibrated integer type of 128 bits
/// from a 96-bit raw value, 2^40 times it.
///
/// # Returns
///
/// The document.
fn wide_calibrated() -> String {
    typed(
        r#"<IntegerParameterType name="W" sizeInBits="128" signed="false">
           <IntegerDataEncoding sizeInBits="96"><DefaultCalibrator>
             <PolynomialCalibrator>
               <Term coefficient="1099511627776" exponent="1"/>
             </PolynomialCalibrator>
           </DefaultCalibrator></IntegerDataEncoding>
         </IntegerParameterType>"#,
        "W",
    )
}

#[test]
fn a_calibrated_integer_of_more_than_64_bits_is_rejected_by_default() {
    let text = wide_calibrated();
    assert_rejected(&text, "wide-calibration:reject");
    let got = resolved(&text, "").unwrap_err();
    assert!(got.contains("undefined 22"), "{got}");
    // 64 bits or fewer are calibrated as before.
    let fine = text.replace(r#"sizeInBits="128""#, r#"sizeInBits="64""#);
    assert_eq!(resolved(&fine, ""), Ok(()));
}

#[test]
fn a_calibrated_integer_of_more_than_64_bits_is_calibrated_in_doubles() {
    // Encoding inverts the calibrator (undefined 158).
    let flags = "wide-calibration:double,calibrator-inverse:invert";
    let m = runtime(&wide_calibrated(), flags);
    let mut raw = [0u8; 12];
    raw[4] = 0x10; // 2^60
    assert_eq!(decoded(&m, &raw), Ok(format!("Int({})", 1u128 << 100)));
    assert_eq!(encoded(&m, Datum::Int(1 << 100)), Ok(raw.to_vec()));
    // Rounded half up: 3 * 2^39 is raw 1.5, which is 2.
    let mut two = [0u8; 12];
    two[11] = 2;
    assert_eq!(encoded(&m, Datum::Int(3 << 39)), Ok(two.to_vec()));
    // A raw value of 2^95 is 2^135, past what 128 bits hold.
    let mut big = [0u8; 12];
    big[0] = 0x80;
    assert_eq!(decoded(&m, &big), Err("OutOfRange"));
}

/// A mission whose parameter X is a 16-bit signed integer held as text,
/// after an 8-bit size tag, of up to 8 characters.
///
/// # Returns
///
/// The document.
fn int_text() -> String {
    typed(
        r#"<IntegerParameterType name="N" sizeInBits="16" signed="true">
           <StringDataEncoding><Variable maxSizeInBits="64">
             <LeadingSize sizeInBitsOfSizeTag="8"/></Variable>
           </StringDataEncoding></IntegerParameterType>"#,
        "N",
    )
}

/// A mission whose parameter X is a float held as text, ended by a zero
/// byte, of up to 32 bytes.
///
/// # Returns
///
/// The document.
fn float_text() -> String {
    typed(
        r#"<FloatParameterType name="F">
           <StringDataEncoding><Variable maxSizeInBits="256">
             <TerminationChar>00</TerminationChar></Variable>
           </StringDataEncoding></FloatParameterType>"#,
        "F",
    )
}

/// Ends a float's text with the zero byte that ends its string.
///
/// # Arguments
///
/// * `s` - The text.
///
/// # Returns
///
/// The packet.
fn ended(s: &str) -> Vec<u8> {
    let mut b = s.as_bytes().to_vec();
    b.push(0);
    b
}

#[test]
fn a_number_held_as_text_is_rejected_by_default() {
    for text in [int_text(), float_text()] {
        assert_rejected(&text, "number-text:reject");
        let got = resolved(&text, "").unwrap_err();
        assert!(got.contains("undefined 19"), "{got}");
    }
}

/// The text as an integer type X's packet holds it: an 8-bit length, then
/// the text.
///
/// # Arguments
///
/// * `s` - The text.
///
/// # Returns
///
/// The packet.
fn counted(s: &str) -> Vec<u8> {
    let mut b = vec![s.len() as u8];
    b.extend_from_slice(s.as_bytes());
    b
}

#[test]
fn an_integer_held_as_text_is_an_xsd_integer() {
    let m = runtime(&int_text(), "number-text:decimal-text");
    assert_eq!(decoded(&m, &counted("-12")), Ok("Int(-12)".into()));
    assert_eq!(decoded(&m, &counted("+007")), Ok("Int(7)".into()));
    assert_eq!(decoded(&m, &counted("-32768")), Ok("Int(-32768)".into()));
    // Written in canonical form: no sign for a positive value, no leading
    // zeros.
    assert_eq!(encoded(&m, Datum::Int(-12)), Ok(counted("-12")));
    assert_eq!(encoded(&m, Datum::Int(7)), Ok(counted("7")));
    assert_eq!(encoded(&m, Datum::Int(0)), Ok(counted("0")));
    // Anything else isn't an xs:integer; one outside 16 bits isn't the
    // type's.
    for bad in ["", "+", "1.0", " 12", "12 ", "1e3", "0x10", "١٢"] {
        assert_eq!(decoded(&m, &counted(bad)), Err("InvalidValue"), "{bad}");
    }
    for big in ["32768", "-32769", "40000"] {
        assert_eq!(decoded(&m, &counted(big)), Err("OutOfRange"), "{big}");
    }
    assert!(encoded(&m, Datum::Int(40000)).is_err());
}

#[test]
fn a_float_held_as_text_is_an_xsd_double() {
    let m = runtime(&float_text(), "number-text:decimal-text");
    for (s, want) in [
        ("1.5", "Float(1.5)"),
        ("-.5E1", "Float(-5.0)"),
        ("1e3", "Float(1000.0)"),
        ("7.", "Float(7.0)"),
        ("INF", "Float(inf)"),
        ("-INF", "Float(-inf)"),
        ("NaN", "Float(NaN)"),
    ] {
        assert_eq!(decoded(&m, &ended(s)), Ok(want.into()), "{s}");
    }
    // Written in canonical form: a mantissa of one digit before the point
    // and at least one after it, and an exponent.
    for (v, want) in [
        (1.5, "1.5E0"),
        (100.0, "1.0E2"),
        (0.1, "1.0E-1"),
        (-0.0, "-0.0E0"),
        (0.0, "0.0E0"),
        (f64::INFINITY, "INF"),
        (f64::NEG_INFINITY, "-INF"),
        (f64::NAN, "NaN"),
    ] {
        assert_eq!(encoded(&m, Datum::Float(v)), Ok(ended(want)), "{v}");
    }
    for bad in ["", "inf", "+INF", "nan", "1.0 ", "1,5", "1e", "e3", "."] {
        assert_eq!(decoded(&m, &ended(bad)), Err("InvalidValue"), "{bad}");
    }
    // Text too large for a double.
    assert_eq!(decoded(&m, &ended("1E400")), Err("OutOfRange"));
}

#[test]
fn types_with_another_kinds_encoding_are_refused() {
    // Undefined 65: pairs the schema allows with no word on how the value
    // converts.
    let bin = r#"<BinaryDataEncoding><SizeInBits><FixedValue>8</FixedValue>
        </SizeInBits></BinaryDataEncoding>"#;
    let float = r#"<FloatDataEncoding sizeInBits="32"/>"#;
    let int = r#"<IntegerDataEncoding sizeInBits="8"/>"#;
    let string = r#"<StringDataEncoding><SizeInBits><Fixed><FixedValue>8
        </FixedValue></Fixed></SizeInBits></StringDataEncoding>"#;
    let labels = r#"<EnumerationList><Enumeration value="0" label="A"/>
        </EnumerationList>"#;
    for (kind, inner, enc) in [
        // Without a calibrator, which reads one with (see
        // a_calibrated_integer_held_as_a_float_follows_calibrated_rounding).
        ("Integer", "", float),
        ("Integer", "", bin),
        ("Float", "", bin),
        ("Enumerated", labels, float),
        ("Enumerated", labels, string),
        ("Enumerated", labels, bin),
        ("Boolean", "", float),
        ("Boolean", "", bin),
        ("String", "", int),
        ("String", "", float),
        ("Binary", "", int),
        ("Binary", "", float),
        ("Binary", "", string),
    ] {
        let text = typed(
            &format!(
                r#"<{kind}ParameterType name="T">{enc}{inner}
                </{kind}ParameterType>"#
            ),
            "T",
        );
        let got = resolved(&text, "").unwrap_err();
        assert!(got.contains("(undefined 65)"), "{kind}: {got}");
        assert_reject_only(&got, "encoding-kind");
        let hint = "give the encoding a calibrator";
        let float_int = kind == "Integer" && enc == float;
        assert_eq!(got.contains(hint), float_int, "{kind}: {got}");
    }
}

/// A mission whose parameter X is an integer type held as a 32-bit IEEE
/// 754 float, with a calibrator, 1 + 2x (undefined 65).
///
/// # Arguments
///
/// * `size` - The type's sizeInBits and signed attributes.
///
/// # Returns
///
/// The document.
fn int_in_float(size: &str) -> String {
    typed(
        &format!(
            r#"<IntegerParameterType name="T" {size}>
                 <FloatDataEncoding sizeInBits="32"><DefaultCalibrator>
                   <PolynomialCalibrator>
                     <Term coefficient="1" exponent="0"/>
                     <Term coefficient="2" exponent="1"/>
                   </PolynomialCalibrator>
                 </DefaultCalibrator></FloatDataEncoding>
               </IntegerParameterType>"#
        ),
        "T",
    )
}

/// Reads a document into the run-time codec with this version's
/// defaults and `--resolve-open` values.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - The values, separated by commas.
///
/// # Returns
///
/// The mission.
fn current_runtime(text: &str, flags: &str) -> tcsxtce_parse::dynxtce::Mission {
    use tcsxtce_parse::dynxtce::{numbered, Mission};
    let r = Resolutions::parse(flags.split(',')).unwrap();
    Mission::read_from_with(numbered([text.as_bytes()]), &r)
        .unwrap_or_else(|e| panic!("{flags}: {e}"))
}

#[test]
fn a_calibrated_integer_held_as_a_float_follows_calibrated_rounding() {
    // Undefined 65, read as an integer in an integer encoding is: the
    // float calibrated, then rounded (undefined 14). A raw 0.75 is 2.5.
    let text = int_in_float(r#"sizeInBits="16""#);
    let got = resolved(&text, "calibrated-rounding:reject").unwrap_err();
    assert!(
        got.contains("an integer type held as a float through a calibrator"),
        "{got}"
    );
    assert!(got.contains("(undefined 14)"), "{got}");
    assert!(!got.contains("undefined 65"), "{got}");
    for (rounding, want) in [
        ("half-up", 3),
        ("half-away", 3),
        ("half-even", 2),
        ("toward-zero", 2),
    ] {
        let flags = format!("calibrated-rounding:{rounding}");
        let m = current_runtime(&text, &flags);
        let got = decoded(&m, &0.75f32.to_be_bytes());
        assert_eq!(got, Ok(format!("Int({want})")), "{rounding}");
    }
}

#[test]
fn a_calibrated_integer_held_as_a_float_past_its_type_is_refused() {
    // A raw 200.0 is 401, more than 8 unsigned bits hold.
    let text = int_in_float(r#"sizeInBits="8" signed="false""#);
    let m = current_runtime(&text, "calibrated-rounding:half-away");
    assert_eq!(decoded(&m, &200f32.to_be_bytes()), Err("OutOfRange"));
    assert_eq!(decoded(&m, &127f32.to_be_bytes()), Ok("Int(255)".into()));
}

#[test]
fn an_initial_value_of_a_calibrated_integer_held_as_a_float_is_its_types() {
    // The initialValue is the integer, which its type's own size bounds,
    // as the float encoding gives no integer range.
    let text = int_in_float(r#"sizeInBits="8" signed="false""#);
    for (v, ok) in [("255", true), ("256", false), ("-1", false)] {
        let with = text.replace(
            r#"parameterTypeRef="T"/>"#,
            &format!(r#"parameterTypeRef="T" initialValue="{v}"/>"#),
        );
        assert_ne!(with, text);
        let got = resolved(&with, "calibrated-rounding:half-away");
        assert_eq!(got.is_ok(), ok, "{v}: {got:?}");
    }
}

#[test]
fn a_calibrated_integer_held_as_a_float_follows_calibrator_inverse() {
    // Undefined 158: encoding takes 3 back through 1 + 2x to 1.0, only
    // under invert.
    let text = int_in_float(r#"sizeInBits="16""#);
    let m = current_runtime(&text, "calibrated-rounding:half-away");
    let got = encoded(&m, Datum::Int(3)).unwrap_err();
    assert!(got.contains("calibrator-inverse:invert"), "{got}");
    let m = current_runtime(
        &text,
        "calibrated-rounding:half-away,calibrator-inverse:invert",
    );
    assert_eq!(encoded(&m, Datum::Int(3)), Ok(1f32.to_be_bytes().to_vec()));
}

#[test]
fn a_calibrator_on_an_enumeration_or_boolean_is_refused() {
    for (kind, inner) in [
        (
            "Enumerated",
            r#"<EnumerationList><Enumeration value="0" label="A"/>
            </EnumerationList>"#,
        ),
        ("Boolean", ""),
    ] {
        let text = typed(
            &format!(
                r#"<{kind}ParameterType name="T">
                <IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
                <PolynomialCalibrator><Term coefficient="2" exponent="1"/>
                </PolynomialCalibrator></DefaultCalibrator>
                </IntegerDataEncoding>{inner}</{kind}ParameterType>"#
            ),
            "T",
        );
        let got = resolved(&text, "").unwrap_err();
        assert!(got.contains("(undefined 16)"), "{kind}: {got}");
        assert_reject_only(&got, "enum-calibrator");
    }
}

/// A mission whose parameter X is a 12-bit unsigned integer, least
/// significant bit first, in a byte order.
///
/// # Arguments
///
/// * `order` - The byteOrder.
///
/// # Returns
///
/// The document.
fn lsb12(order: &str) -> String {
    typed(
        &format!(
            r#"<IntegerParameterType name="L" signed="false">
             <IntegerDataEncoding sizeInBits="12"
               bitOrder="leastSignificantBitFirst" byteOrder="{order}"/>
           </IntegerParameterType>"#
        ),
        "L",
    )
}

#[test]
fn a_partial_least_significant_bit_first_value_is_rejected_by_default() {
    for order in ["mostSignificantByteFirst", "leastSignificantByteFirst"] {
        let text = lsb12(order);
        assert_rejected(&text, "partial-bit-order:reject");
        let got = resolved(&text, "").unwrap_err();
        assert!(got.contains("undefined 3"), "{got}");
    }
    // Whole bytes, and a byte or less, are laid out as before.
    let fine = lsb12("mostSignificantByteFirst")
        .replace(r#"sizeInBits="12""#, r#"sizeInBits="16""#);
    assert_eq!(resolved(&fine, ""), Ok(()));
}

#[test]
fn a_partial_least_significant_bit_first_value_is_laid_out_as_chosen() {
    // 0x123 is 0001 0010 0011. As one string, least significant bit first,
    // it is 1100 0100 1000. In groups of 8 from the start, most
    // significant first, it is 0x12 reversed, 0100 1000, then 3 reversed,
    // 1100; least significant group first, it is 0x23 reversed, 1100 0100,
    // then 1 reversed, 1000, the same as one string.
    let msb = "mostSignificantByteFirst";
    let lsb = "leastSignificantByteFirst";
    for (order, resolve, want) in [
        (msb, "partial-bit-order:whole-value", [0xc4, 0x80]),
        (lsb, "partial-bit-order:whole-value", [0xc4, 0x80]),
        (msb, "partial-bit-order:octet-groups", [0x48, 0xc0]),
        (lsb, "partial-bit-order:octet-groups", [0xc4, 0x80]),
    ] {
        let m = runtime(&lsb12(order), resolve);
        let why = format!("{order} {resolve}");
        assert_eq!(decoded(&m, &want), Ok("Int(291)".into()), "{why}");
        assert_eq!(encoded(&m, Datum::Int(0x123)), Ok(want.to_vec()), "{why}");
    }
}

/// A mission whose parameter X is a string with a 12-bit size tag, least
/// significant bit first, of up to 4 bytes.
///
/// # Returns
///
/// The document.
fn lsb_tagged() -> String {
    typed(
        r#"<StringParameterType name="S"><StringDataEncoding
             bitOrder="leastSignificantBitFirst">
             <Variable maxSizeInBits="32">
               <LeadingSize sizeInBitsOfSizeTag="12"/></Variable>
           </StringDataEncoding></StringParameterType>"#,
        "S",
    )
}

#[test]
fn a_partial_least_significant_bit_first_size_tag_follows_lsb_partial() {
    let text = lsb_tagged();
    assert_rejected(&text, "partial-bit-order:reject");
    // The tag, 1, is 0000 0000 0001: reversed as a whole, 1000 0000 0000;
    // in groups, 0000 0000 then 1000. "A", 0100 0001, is sent reversed,
    // 1000 0010.
    for (resolve, want) in [
        ("partial-bit-order:whole-value", [0x80, 0x08, 0x20]),
        ("partial-bit-order:octet-groups", [0x00, 0x88, 0x20]),
    ] {
        let m = runtime(&text, resolve);
        assert_eq!(decoded(&m, &want), Ok(r#"Str("A")"#.into()), "{resolve}");
        assert_eq!(encoded(&m, Datum::Str("A")), Ok(want.to_vec()));
    }
}

/// A mission whose parameter X is a 16-bit string or binary data, least
/// significant bit first.
///
/// # Arguments
///
/// * `kind` - `String` or `Binary`.
///
/// # Returns
///
/// The document.
fn lsb_bytes(kind: &str) -> String {
    let size = if kind == "String" {
        "<SizeInBits><Fixed><FixedValue>16</FixedValue></Fixed></SizeInBits>"
    } else {
        "<SizeInBits><FixedValue>16</FixedValue></SizeInBits>"
    };
    typed(
        &format!(
            r#"<{kind}ParameterType name="B"><{kind}DataEncoding
                 bitOrder="leastSignificantBitFirst">{size}
               </{kind}DataEncoding></{kind}ParameterType>"#
        ),
        "B",
    )
}

#[test]
fn least_significant_bit_first_bytes_are_each_reversed() {
    // Undefined 4, settled but for a string's size tag by the Element
    // Description (4.3.2.2.5.4, p. 4-26: bitOrder is in every encoding,
    // and orders the bits within each byte): a string's or binary data's
    // bytes are each least significant bit first, with no option.
    for kind in ["String", "Binary"] {
        assert!(xtce::try_compile(&lsb_bytes(kind)).is_ok(), "{kind}");
    }
    // "AC", 0100 0001 0100 0011, is 1000 0010 1100 0010.
    let m = runtime(&lsb_bytes("String"), "");
    assert_eq!(decoded(&m, &[0x82, 0xc2]), Ok(r#"Str("AC")"#.into()));
    assert_eq!(encoded(&m, Datum::Str("AC")), Ok(vec![0x82, 0xc2]));
    let m = runtime(&lsb_bytes("Binary"), "");
    assert_eq!(decoded(&m, &[0x80, 0x40]), Ok("Binary([1, 2])".into()));
    assert_eq!(encoded(&m, Datum::Binary(&[1, 2])), Ok(vec![0x80, 0x40]));
}

#[test]
fn an_lsb_first_string_with_a_size_tag_follows_string_bit_order() {
    // Whether a string's bitOrder lays out its size tag too is open
    // (undefined 4): string-bit-order:reject refuses such a string, and
    // string-bit-order:per-byte reads the tag as an integer in the
    // string's bit order.
    let text = lsb_tagged()
        .replace(r#"sizeInBitsOfSizeTag="12""#, r#"sizeInBitsOfSizeTag="8""#);
    assert_rejected(&text, "string-bit-order:reject");
    let got = resolved(&text, "string-bit-order:reject").unwrap_err();
    assert!(got.contains("lays out its size tag too"), "{got}");
    assert!(got.contains("(undefined 4)"), "{got}");
    let msb = text.replace(r#"bitOrder="leastSignificantBitFirst""#, "");
    assert_eq!(resolved(&msb, "string-bit-order:reject"), Ok(()));
    // The tag, 1, reversed is 1000 0000; "A", 0100 0001, 1000 0010.
    let m = runtime(&text, "string-bit-order:per-byte");
    assert_eq!(decoded(&m, &[0x80, 0x82]), Ok(r#"Str("A")"#.into()));
    assert_eq!(encoded(&m, Datum::Str("A")), Ok(vec![0x80, 0x82]));
}
#[test]
fn a_least_significant_bit_first_value_of_bytes_reverses_each_byte() {
    // Ambiguous 2, settled by the Element Description (4.3.2.2.5.4, p.
    // 4-26): each byte's bits reversed, the bytes in byteOrder's order.
    let sized = |order: &str, bits: &str| {
        lsb12(order)
            .replace(r#"sizeInBits="12""#, &format!(r#"sizeInBits="{bits}""#))
    };
    // 0x1234 is 0001 0010 0011 0100. Each byte reversed, most significant
    // first, it is 0100 1000 then 0010 1100; little endian, 0010 1100
    // then 0100 1000.
    for (order, want) in [
        ("mostSignificantByteFirst", [0x48, 0x2c]),
        ("leastSignificantByteFirst", [0x2c, 0x48]),
    ] {
        assert!(xtce::try_compile(&sized(order, "16")).is_ok(), "{order}");
        let m = runtime(&sized(order, "16"), "");
        assert_eq!(decoded(&m, &want), Ok("Int(4660)".into()), "{order}");
        assert_eq!(
            encoded(&m, Datum::Int(0x1234)),
            Ok(want.to_vec()),
            "{order}"
        );
    }
}

#[test]
fn a_least_significant_bit_first_size_tag_reverses_each_byte() {
    // A string's 16-bit size tag is an integer in the string's bit order,
    // its bytes most significant first, each byte reversed (ambiguous 2).
    // Whether the tag takes the string's bit order at all is still open
    // (undefined 4), and string-bit-order:per-byte reads it so.
    let text = lsb_tagged()
        .replace(r#"sizeInBitsOfSizeTag="12""#, r#"sizeInBitsOfSizeTag="16""#);
    // The tag, 1, is 0000 0000 0000 0001: each byte reversed, 0000 0000
    // then 1000 0000. "A", 0100 0001, is sent reversed, 1000 0010.
    let want = [0x00, 0x80, 0x82];
    let m = runtime(&text, "string-bit-order:per-byte");
    assert_eq!(decoded(&m, &want), Ok(r#"Str("A")"#.into()));
    assert_eq!(encoded(&m, Datum::Str("A")), Ok(want.to_vec()));
    // Read byte by byte, a tag of whole bytes may be any size.
    let wide = lsb_tagged()
        .replace(
            r#"sizeInBitsOfSizeTag="12""#,
            r#"sizeInBitsOfSizeTag="136""#,
        )
        .replace(r#"maxSizeInBits="32""#, r#"maxSizeInBits="200""#);
    assert_eq!(resolved(&wide, "string-bit-order:per-byte"), Ok(()));
}

/// A mission whose container P has A, an unsigned integer most
/// significant bit first, then some entries, then X, an unsigned integer
/// least significant bit first, at a location.
///
/// # Arguments
///
/// * `a`       - A's size in bits.
/// * `between` - The entries between them.
/// * `gap`     - The bits between the entry before X and X.
/// * `x`       - X's size in bits.
///
/// # Returns
///
/// The document.
fn mixed(a: u32, between: &str, gap: u32, x: u32) -> String {
    xtce::mission(
        &format!(
            r#"<ParameterTypeSet>
             <IntegerParameterType name="M" signed="false">
               <IntegerDataEncoding sizeInBits="{a}"/></IntegerParameterType>
             <IntegerParameterType name="L" signed="false">
               <IntegerDataEncoding sizeInBits="{x}"
                 bitOrder="leastSignificantBitFirst"/></IntegerParameterType>
           </ParameterTypeSet>
           <ParameterSet><Parameter name="A" parameterTypeRef="M"/>
             <Parameter name="X" parameterTypeRef="L"/></ParameterSet>
           <ContainerSet><SequenceContainer name="P"><EntryList>
             <ParameterRefEntry parameterRef="A"/>{between}
             <ParameterRefEntry parameterRef="X"><LocationInContainerInBits
               referenceLocation="previousEntry"><FixedValue>{gap}
               </FixedValue></LocationInContainerInBits></ParameterRefEntry>
           </EntryList></SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

#[test]
fn fields_of_different_bit_order_share_a_byte_numbered_one_way() {
    // Undefined 2, settled by the Element Description (4.3.2.2.5.2, p.
    // 4-24: bitOrder says which of a value's bits is first in the stream;
    // 4.3.4.8.10.2.2, pp. 4-147 and 4-148: entries back to back): A and X
    // share a byte, each taking the next of its bits in the stream, with
    // no option. A, 5, is 0101, then X, 3, least significant bit first,
    // 1100.
    assert!(xtce::try_compile(&mixed(4, "", 0, 4)).is_ok());
    let m = runtime(&mixed(4, "", 0, 4), "");
    assert_eq!(decoded(&m, &[0x5c]), Ok("Int(3)".into()));
    // Across a gap, or with an entry between them that may be absent.
    let m = runtime(&mixed(2, "", 2, 4), "");
    assert_eq!(decoded(&m, &[0x0c]), Ok("Int(3)".into()));
    let opt = r#"<ParameterRefEntry parameterRef="A"><IncludeCondition>
        <Comparison parameterRef="A" value="1"/></IncludeCondition>
        </ParameterRefEntry>"#;
    let m = runtime(&mixed(4, opt, 0, 4), "");
    assert_eq!(decoded(&m, &[0x5c]), Ok("Int(3)".into()));
    // The point has no option now.
    let e = Resolutions::parse(["mixed-bit-order:reject"]).unwrap_err();
    assert!(e.to_string().contains("no issue 'mixed-bit-order'"), "{e}");
}

/// A mission whose parameter X is a 70-bit unsigned integer, least
/// significant byte first, held in 128 bits.
///
/// # Arguments
///
/// * `bit_order` - The bitOrder.
///
/// # Returns
///
/// The document.
fn le70(bit_order: &str) -> String {
    typed(
        &format!(
            r#"<IntegerParameterType name="W" sizeInBits="128"
               signed="false"><IntegerDataEncoding sizeInBits="70"
               byteOrder="leastSignificantByteFirst"
               bitOrder="{bit_order}"/></IntegerParameterType>"#
        ),
        "W",
    )
}

/// Reads a mission into the run-time codec as [`runtime`] does, copying
/// a departure too.
///
/// # Arguments
///
/// * `text`     - The document.
/// * `flags`    - A `--resolve-open` value; empty for none.
/// * `matching` - A `--match-implementation` value.
///
/// # Returns
///
/// The mission.
///
/// # Panics
///
/// If a value is invalid, or the codec refuses the document.
fn runtime_matching(
    text: &str,
    flags: &str,
    matching: &str,
) -> tcsxtce_parse::dynxtce::Mission {
    use tcsxtce_parse::dynxtce::{numbered, Mission};
    let given = Some(flags).filter(|f| !f.is_empty());
    let mut r =
        Resolutions::parse([xtce::TCSXTCE_0].into_iter().chain(given)).unwrap();
    r.match_implementations([matching]).unwrap();
    Mission::read_from_with(numbered([text.as_bytes()]), &r)
        .unwrap_or_else(|e| panic!("{flags} {matching}: {e}"))
}

/// Compiles a document as [`resolved`] does, copying a departure too.
///
/// # Arguments
///
/// * `text`     - The document.
/// * `flags`    - A `--resolve-open` value; empty for none.
/// * `matching` - A `--match-implementation` value.
///
/// # Returns
///
/// Nothing.
///
/// # Errors
///
/// The text of the error that refused the document, as the command line
/// spells it.
fn resolved_matching(
    text: &str,
    flags: &'static str,
    matching: &'static str,
) -> Result<(), String> {
    let o = xtce::Options {
        resolve: vec![flags],
        matching: vec![matching],
        ..xtce::Options::default()
    };
    xtce::try_compile_with(&[text], &o)
        .map(|_| ())
        .map_err(|e| e.render(Spelling::CommandLine))
}

#[test]
fn space_packet_parsers_layout_takes_more_than_64_bits() {
    // Read big endian, the 70 bits are 0x01020304050607083f; space_packet_
    // parser reverses their 9 bytes, padded at the most significant end,
    // as --match-implementation partial-byte-order:spp copies.
    let m = runtime_matching(
        &le70("mostSignificantBitFirst"),
        "",
        "partial-byte-order:spp",
    );
    let want = [0x04, 0x08, 0x0c, 0x10, 0x14, 0x18, 0x1c, 0x20, 0xfc];
    let v: i128 = 0x3f_0807_0605_0403_0201;
    assert_eq!(decoded(&m, &want), Ok(format!("Int({v})")));
    assert_eq!(encoded(&m, Datum::Int(v)), Ok(want.to_vec()));
    // A value whose reversed bytes don't fit 70 bits isn't one.
    assert!(encoded(&m, Datum::Int(0x40)).is_err());
    // It is no reading of undefined 3: the schema's sizeInBits is the
    // bits of the raw value, and the layout may give it more.
    let e = Resolutions::parse(["partial-byte-order:padded-bytes-reversed"])
        .unwrap_err();
    assert!(e.to_string().contains("no resolution"), "{e}");
}

#[test]
fn space_packet_parsers_layout_skips_least_significant_bit_first() {
    // space_packet_parser ignores bitOrder, so its layout is not copied
    // for a least significant bit first value, which partial-bit-order
    // alone lays out (Q-175-A): refused under its reject, saying the
    // departure doesn't read it, and laid out by its other readings as
    // without the departure.
    let text = le70("leastSignificantBitFirst");
    let got =
        resolved_matching(&text, "", "partial-byte-order:spp").unwrap_err();
    assert!(got.contains("partial-bit-order"), "{got}");
    assert!(
        got.contains("partial-byte-order:spp doesn't read it"),
        "{got}"
    );
    let both = runtime_matching(
        &text,
        "partial-bit-order:octet-groups",
        "partial-byte-order:spp",
    );
    let alone = runtime(&text, "partial-bit-order:octet-groups");
    let v: i128 = 0x3f_0807_0605_0403_0201;
    assert_eq!(
        encoded(&both, Datum::Int(v)),
        encoded(&alone, Datum::Int(v))
    );
}

/// A mission whose parameter X is an unsigned integer, least significant
/// byte first, of a size and bitOrder.
///
/// # Arguments
///
/// * `bits`      - Its size in bits.
/// * `bit_order` - The bitOrder attribute, as written, or "" for none.
///
/// # Returns
///
/// The document.
fn le_sized(bits: u32, bit_order: &str) -> String {
    typed(
        &format!(
            r#"<IntegerParameterType name="W" sizeInBits="128"
               signed="false"><IntegerDataEncoding sizeInBits="{bits}"
               byteOrder="leastSignificantByteFirst"{bit_order}/>
               </IntegerParameterType>"#
        ),
        "W",
    )
}

/// The bitOrder attribute giving least significant bit first.
const LSB_ATTR: &str = r#" bitOrder="leastSignificantBitFirst""#;

/// The bitOrder attribute giving most significant bit first.
const MSB_ATTR: &str = r#" bitOrder="mostSignificantBitFirst""#;

#[test]
fn yamcs_layout_lays_out_c_bit_fields() {
    // Each octet's bits numbered from its least significant end, the
    // value's filling them from its least significant bit up: 0xABC is
    // BC, then A in the low half of the next octet, as
    // --match-implementation partial-byte-order:yamcs copies. It is no
    // reading of undefined 3: the value's bits aren't contiguous in the
    // stream, or its first bit sent is its least significant.
    let m = runtime_matching(&le_sized(12, ""), "", "partial-byte-order:yamcs");
    assert_eq!(encoded(&m, Datum::Int(0xabc)), Ok(vec![0xbc, 0x0a]));
    assert_eq!(decoded(&m, &[0xbc, 0x0a]), Ok("Int(2748)".into()));
    let e =
        Resolutions::parse(["partial-byte-order:lsb-first-fill"]).unwrap_err();
    assert!(e.to_string().contains("no resolution"), "{e}");
}

/// A mission whose packet P holds H, a byte, then X and Y, 12-bit
/// little-endian integers, and then Z, a byte, so that Y starts half way
/// through an octet and Z follows it.
///
/// # Returns
///
/// The document.
fn bit_fields() -> String {
    xtce::mission(
        r#"<ParameterTypeSet>
             <IntegerParameterType name="U8" signed="false">
               <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
             <IntegerParameterType name="U12" signed="false">
               <IntegerDataEncoding sizeInBits="12"
                 byteOrder="leastSignificantByteFirst"/>
             </IntegerParameterType></ParameterTypeSet>
           <ParameterSet>
             <Parameter name="H" parameterTypeRef="U8"/>
             <Parameter name="X" parameterTypeRef="U12"/>
             <Parameter name="Y" parameterTypeRef="U12"/>
             <Parameter name="Z" parameterTypeRef="U8"/></ParameterSet>
           <ContainerSet><SequenceContainer name="P"><EntryList>
             <ParameterRefEntry parameterRef="H"/>
             <ParameterRefEntry parameterRef="X"/>
             <ParameterRefEntry parameterRef="Y"/>
             <ParameterRefEntry parameterRef="Z"/>
           </EntryList></SequenceContainer></ContainerSet>"#,
        "",
    )
}

#[test]
fn yamcs_layout_fills_on_from_a_bit_offset() {
    // As struct { uint32_t h:8, x:12, y:12; } then a byte z on a
    // little-endian machine: H 0x11, X 0xABC, Y 0xDEF, Z 0x22.
    let m = runtime_matching(&bit_fields(), "", "partial-byte-order:yamcs");
    let p = [0x11, 0xbc, 0xfa, 0xde, 0x22];
    assert_eq!(round_trip(&m, "/Sat/P", false, &p), Ok(p.to_vec()));
    let node = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    m.unpack(node, &p, &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let got: Vec<String> = ["H", "X", "Y", "Z"]
        .iter()
        .map(|n| {
            let id = m.parameter(m.top(), &format!("/Sat/{n}")).unwrap();
            format!("{:?}", store.get(id).unwrap())
        })
        .collect();
    assert_eq!(got, ["Int(17)", "Int(2748)", "Int(3567)", "Int(34)"]);
}

#[test]
fn partial_bit_order_alone_lays_out_least_significant_bit_first() {
    // A little-endian value of 12 bits, leastSignificantBitFirst, is laid
    // out by partial-bit-order alone, which every reading of
    // partial-byte-order leaves to it (the user's decision of 2026-12-27,
    // Q-175-A): under its reject it is refused, whatever
    // partial-byte-order says, and its other readings lay it out as they
    // do with partial-byte-order left at reject.
    let text = le_sized(12, LSB_ATTR);
    for (byte, flags) in [
        (
            "partial-byte-order:reject",
            "partial-byte-order:reject,partial-bit-order:reject",
        ),
        (
            "partial-byte-order:octet-groups",
            "partial-byte-order:octet-groups,partial-bit-order:reject",
        ),
    ] {
        let got = resolved(&text, flags).unwrap_err();
        assert!(got.contains("partial-bit-order"), "{byte}: {got}");
        assert!(got.contains("(undefined 3)"), "{byte}: {got}");
        if byte != "partial-byte-order:reject" {
            assert!(got.contains(&format!("{byte} doesn't read it")), "{got}");
        }
        for bit in ["whole-value", "octet-groups"] {
            let flags = format!("{byte},partial-bit-order:{bit}");
            let both = runtime(&text, &flags);
            let alone = runtime(&text, &format!("partial-bit-order:{bit}"));
            let got = encoded(&both, Datum::Int(0xabc));
            assert_eq!(got, encoded(&alone, Datum::Int(0xabc)), "{flags}");
            // Its least significant bit first, at the most significant end
            // of the first octet, not Yamcs's BC 0A.
            assert_eq!(got, Ok(vec![0x3d, 0x50]), "{flags}");
        }
    }
}

#[test]
fn yamcs_layout_takes_at_most_64_bits() {
    let got =
        resolved_matching(&le_sized(70, ""), "", "partial-byte-order:yamcs")
            .unwrap_err();
    assert!(got.contains("takes at most 64 bits"), "{got}");
    let m = runtime_matching(&le_sized(60, ""), "", "partial-byte-order:yamcs");
    let v: i128 = 0x0abc_def0_1234_5678;
    let want = [0x78, 0x56, 0x34, 0x12, 0xf0, 0xde, 0xbc, 0x0a];
    assert_eq!(encoded(&m, Datum::Int(v)), Ok(want.to_vec()));
}

#[test]
fn partial_byte_order_reject_still_refuses() {
    for attr in ["", LSB_ATTR, MSB_ATTR] {
        let got = resolved(&le_sized(12, attr), "partial-byte-order:reject");
        let got = got.unwrap_err();
        assert!(got.contains("(undefined 3)"), "{attr}: {got}");
        if attr != LSB_ATTR {
            assert!(got.contains("octet-groups"), "{got}");
        }
    }
}

#[test]
fn transformed_binary_data_must_be_most_significant_bit_first_and_bytes() {
    // Undefined 30: whether an algorithm takes bytes as sent or reversed,
    // and what it takes of bits that aren't whole bytes.
    for (attrs, bits) in
        [(r#" bitOrder="leastSignificantBitFirst""#, 16), ("", 12)]
    {
        let text = typed(
            &format!(
                r#"<BinaryParameterType name="B"><BinaryDataEncoding{attrs}>
                 <SizeInBits><FixedValue>{bits}</FixedValue></SizeInBits>
                 <FromBinaryTransformAlgorithm name="Id">
                   <AlgorithmText language="Python">x</AlgorithmText>
                 </FromBinaryTransformAlgorithm>
               </BinaryDataEncoding></BinaryParameterType>"#
            ),
            "B",
        );
        let got = resolved(&text, "").unwrap_err();
        assert!(got.contains("(undefined 30)"), "{bits}: {got}");
    }
}

/// A mission whose parameter X is a 12-bit string or binary data.
///
/// # Arguments
///
/// * `kind` - `String` or `Binary`.
///
/// # Returns
///
/// The document.
fn bits12(kind: &str) -> String {
    typed(
        &format!(
            r#"<{kind}ParameterType name="S"><BinaryDataEncoding>
                 <SizeInBits><FixedValue>12</FixedValue></SizeInBits>
               </BinaryDataEncoding></{kind}ParameterType>"#
        ),
        "S",
    )
}

#[test]
fn partial_binary_data_follows_binary_partial() {
    // Undefined 5: XTCE doesn't say how bits that don't fill a byte map to
    // the bytes of the value.
    let text = bits12("Binary");
    let whole = text.replace(">12<", ">16<");
    xtce::assert_rejects(&text, &whole, "binary-partial:reject");
    let got = resolved(&text, "binary-partial:reject").unwrap_err();
    assert!(got.contains("(undefined 5)"), "{got}");
    // right-aligned: the bits ABC are 0A BC, as a number's are.
    let m = runtime(&text, "binary-partial:right-aligned");
    let sent = [0xab, 0xc0];
    assert_eq!(decoded(&m, &sent), Ok("Binary([10, 188])".into()));
    assert_eq!(encoded(&m, Datum::Binary(&[0x0a, 0xbc])), Ok(sent.to_vec()));
}

/// A mission whose packet P holds N, an 8-bit unsigned integer, then X,
/// binary data whose size in bits N gives, with encoding attributes.
///
/// # Arguments
///
/// * `attrs` - The BinaryDataEncoding's attributes, as written.
///
/// # Returns
///
/// The document.
fn sized_by_n(attrs: &str) -> String {
    xtce::mission(
        &format!(
            r#"<ParameterTypeSet>
             <IntegerParameterType name="U8" signed="false">
               <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
             <BinaryParameterType name="B"><BinaryDataEncoding{attrs}>
               <SizeInBits><DynamicValue>
                 <ParameterInstanceRef parameterRef="N"/>
               </DynamicValue></SizeInBits>
             </BinaryDataEncoding></BinaryParameterType></ParameterTypeSet>
           <ParameterSet>
             <Parameter name="N" parameterTypeRef="U8"/>
             <Parameter name="X" parameterTypeRef="B"/></ParameterSet>
           <ContainerSet><SequenceContainer name="P"><EntryList>
             <ParameterRefEntry parameterRef="N"/>
             <ParameterRefEntry parameterRef="X"/>
           </EntryList></SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

#[test]
fn run_time_binary_size_not_whole_bytes_refuses_the_packet() {
    // The user's decision of 2026-12-27 (Q-175-F): binary-partial and
    // partial-bit-order-binary apply as the packet is read where another
    // value gives the size. Under binary-partial:reject, and for 12 bits
    // least significant bit first under every reading, the packet is
    // refused as input; whole bytes are read.
    let m = runtime(&sized_by_n(""), "binary-partial:reject");
    assert_eq!(
        decoded(&m, &[16, 0xab, 0xcd]),
        Ok("Binary([171, 205])".into())
    );
    assert_eq!(decoded(&m, &[12, 0xab, 0xc0]), Err("BadSize"));
    assert_eq!(decoded(&m, &[4, 0xa0]), Err("BadSize"));
    let lsb = sized_by_n(
        r#" byteOrder="leastSignificantByteFirst"
            bitOrder="leastSignificantBitFirst""#,
    );
    for flags in ["binary-partial:reject", "binary-partial:right-aligned"] {
        let m = runtime(&lsb, flags);
        assert_eq!(decoded(&m, &[12, 0xab, 0xc0]), Err("BadSize"), "{flags}");
    }
}

#[test]
fn a_lone_partial_binary_value_agrees_with_binary_partial() {
    // Undefined 9: a value encoded outside any container is laid from bit
    // 0 and padded with zeros at the end, tcs-xtce's own API convention.
    // Under binary-partial:right-aligned the 12 bits ABC, held as 0A BC,
    // must give the same bytes alone as they do as the only field of a
    // container, and decode back to the same value.
    let m = runtime(&bits12("Binary"), "binary-partial:right-aligned");
    let ty = m.parameter_type(m.top(), "/Sat/S").unwrap();
    let mut space = m.value_space(&ty);
    let mut out = [0u8; 4];
    let n = m
        .encode(&ty, &[Datum::Binary(&[0x0a, 0xbc])], &mut space, &mut out)
        .unwrap();
    assert_eq!(&out[..n], &[0xab, 0xc0]);
    assert_eq!(
        encoded(&m, Datum::Binary(&[0x0a, 0xbc])),
        Ok(out[..n].to_vec())
    );
    let mut space = m.value_space(&ty);
    let mut got = [Datum::Int(0)];
    let used = m.decode(&ty, &out[..n], &mut space, &mut got).unwrap();
    assert_eq!(used, 2);
    assert_eq!(format!("{:?}", got[0]), "Binary([10, 188])");
}

/// A mission whose packet P holds X, binary data of 12 bits, then, where
/// `after` is true, Y, an 8-bit unsigned integer.
///
/// # Arguments
///
/// * `after`  - Whether Y follows X.
/// * `binary` - P's BinaryEncoding, or "".
///
/// # Returns
///
/// The document.
fn spanned(after: bool, binary: &str) -> String {
    let y = if after {
        r#"<ParameterRefEntry parameterRef="Y"/>"#
    } else {
        ""
    };
    xtce::mission(
        &format!(
            r#"<ParameterTypeSet><BinaryParameterType name="B">
                 <BinaryDataEncoding><SizeInBits><FixedValue>12</FixedValue>
                 </SizeInBits></BinaryDataEncoding></BinaryParameterType>
               <IntegerParameterType name="U8" signed="false">
                 <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
               </ParameterTypeSet><ParameterSet>
               <Parameter name="X" parameterTypeRef="B"/>
               <Parameter name="Y" parameterTypeRef="U8"/></ParameterSet>
               <ContainerSet><SequenceContainer name="P">{binary}<EntryList>
               <ParameterRefEntry parameterRef="X"/>{y}</EntryList>
               </SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

/// Decodes packet P of a mission [`spanned`] builds, with Y after X,
/// with the run-time codec.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `data` - The packet.
///
/// # Returns
///
/// X's and Y's values as Debug text.
///
/// # Errors
///
/// What decoding says, as text.
fn unpacked_xy(
    m: &tcsxtce_parse::dynxtce::Mission,
    data: &[u8],
) -> Result<(String, String), String> {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, data, &mut scratch).map_err(|e| e.to_string())?;
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let get = |n: &str| {
        let v = m.parameter(m.top(), n).unwrap();
        format!("{:?}", store.get(v).unwrap())
    };
    Ok((get("/Sat/X"), get("/Sat/Y")))
}

/// Encodes packet P of a mission [`spanned`] builds, with Y after X, with
/// the run-time codec.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `x` - X's bytes.
/// * `y` - Y's value.
///
/// # Returns
///
/// The packet.
fn packed_xy(m: &tcsxtce_parse::dynxtce::Mission, x: &[u8], y: i64) -> Vec<u8> {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut store = m.store();
    store
        .set(m.parameter(m.top(), "/Sat/X").unwrap(), Datum::Binary(x))
        .unwrap();
    store
        .set(
            m.parameter(m.top(), "/Sat/Y").unwrap(),
            Datum::Int(y.into()),
        )
        .unwrap();
    let mut out = tcsxtce_parse::buffer::Buffer::with_capacity(16);
    m.pack(p, &store, &mut out).unwrap().to_vec()
}

#[test]
fn binary_data_of_a_fixed_size_occupies_its_bits_with_no_option() {
    // Incomplete 6, settled by the schema: a BinaryDataEncoding's
    // SizeInBits is the number of bits the value occupies on the stream,
    // so Y, 5D, follows X's bits, ABC, at once, whether or not a
    // container's SizeInBits covers X; where X ends the packet, the rest
    // of its byte is bits no entry occupies.
    let got = Resolutions::parse(["binary-span:reject"])
        .unwrap_err()
        .to_string();
    assert!(got.contains("no issue 'binary-span'"), "{got}");
    let sized = spanned(
        false,
        "<BinaryEncoding><SizeInBits><FixedValue>16</FixedValue>\
         </SizeInBits></BinaryEncoding>",
    );
    assert_eq!(resolved(&sized, ""), Ok(()));
    let m = runtime(&spanned(false, ""), "");
    assert_eq!(decoded(&m, &[0xab, 0xc0]), Ok("Binary([10, 188])".into()));
    let got = encoded(&m, Datum::Binary(&[0x0a, 0xbc]));
    assert_eq!(got, Ok(vec![0xab, 0xc0]));
    let m = runtime(&spanned(true, ""), "");
    let sent = [0xab, 0xc5, 0xd0];
    let want = ("Binary([10, 188])".to_string(), "Int(93)".to_string());
    assert_eq!(unpacked_xy(&m, &sent), Ok(want));
    assert_eq!(packed_xy(&m, &[0x0a, 0xbc], 0x5d), sent.to_vec());
}

/// A SizeInBits from N's value, in bits.
const BY_N: &str = r#"<DynamicValue><ParameterInstanceRef parameterRef="N"/>
    </DynamicValue>"#;

/// A SizeInBits that a DiscreteLookupList on N gives: 4 bits where N is
/// 1, 12 where it is 2, and 8 otherwise.
const LOOKED_UP: &str = r#"<DiscreteLookupList defaultValue="8">
    <DiscreteLookup value="4"><Comparison parameterRef="N" value="1"/>
    </DiscreteLookup><DiscreteLookup value="12"><Comparison
    parameterRef="N" value="2"/></DiscreteLookup></DiscreteLookupList>"#;

/// A mission whose packet P holds N, an 8-bit unsigned integer, then X,
/// binary data whose size in bits `size` gives, then the entries `after`
/// lists: of Y, binary data of the same size, and Z, a 4-bit unsigned
/// integer.
///
/// # Arguments
///
/// * `size`  - The SizeInBits's content, as written.
/// * `after` - The names of the parameters after X, in order.
///
/// # Returns
///
/// The document.
fn bits_by_n(size: &str, after: &[&str]) -> String {
    let after: String = after
        .iter()
        .map(|p| format!(r#"<ParameterRefEntry parameterRef="{p}"/>"#))
        .collect();
    xtce::mission(
        &format!(
            r#"<ParameterTypeSet>
             <IntegerParameterType name="U8" signed="false">
               <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
             <IntegerParameterType name="U4" signed="false">
               <IntegerDataEncoding sizeInBits="4"/></IntegerParameterType>
             <BinaryParameterType name="T"><BinaryDataEncoding>
               <SizeInBits>{size}</SizeInBits>
             </BinaryDataEncoding></BinaryParameterType></ParameterTypeSet>
           <ParameterSet>
             <Parameter name="N" parameterTypeRef="U8"/>
             <Parameter name="X" parameterTypeRef="T"/>
             <Parameter name="Y" parameterTypeRef="T"/>
             <Parameter name="Z" parameterTypeRef="U4"/></ParameterSet>
           <ContainerSet><SequenceContainer name="P"><EntryList>
             <ParameterRefEntry parameterRef="N"/>
             <ParameterRefEntry parameterRef="X"/>{after}
           </EntryList></SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

/// Decodes packet P with the run-time codec.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `data`  - The packet.
/// * `names` - The parameters whose values to give, by name.
///
/// # Returns
///
/// Their values as Debug text.
///
/// # Errors
///
/// The kind of error decoding gives.
fn unpacked_p(
    m: &tcsxtce_parse::dynxtce::Mission,
    data: &[u8],
    names: &[&str],
) -> Result<Vec<String>, &'static str> {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, data, &mut scratch).map_err(|e| match e {
        tcsxtce_parse::dynxtce::RunError::Packet(p) => p.error.kind(),
        e => panic!("{e}"),
    })?;
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    Ok(names
        .iter()
        .map(|n| {
            let v = m.parameter(m.top(), &format!("/Sat/{n}")).unwrap();
            format!("{:?}", store.get(v).unwrap())
        })
        .collect())
}

/// Encodes packet P with the run-time codec.
///
/// # Arguments
///
/// * `m`      - The mission.
/// * `values` - The parameters' values, by name.
///
/// # Returns
///
/// The packet.
///
/// # Errors
///
/// What encoding says, as text.
fn packed_p(
    m: &tcsxtce_parse::dynxtce::Mission,
    values: &[(&str, Datum<'_>)],
) -> Result<Vec<u8>, String> {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut store = m.store();
    for (n, v) in values {
        let at = m.parameter(m.top(), &format!("/Sat/{n}")).unwrap();
        store.set(at, *v).unwrap();
    }
    let mut out = tcsxtce_parse::buffer::Buffer::with_capacity(16);
    m.pack(p, &store, &mut out)
        .map(|b| b.to_vec())
        .map_err(|e| e.to_string())
}

#[test]
fn run_time_binary_data_occupies_its_bits() {
    // The user's decision of 2026-12-30 (Q-175-F2): where another value
    // gives the size, it applies as the packet is read, and the data
    // occupies its bits alone (incomplete 6). N is 4, X the 4 bits A, and
    // Z, 3, follows X at once.
    let text = bits_by_n(BY_N, &["Z"]);
    let names = ["N", "X", "Z"];
    let want = vec!["Int(4)".into(), "Binary([10])".into(), "Int(3)".into()];
    let values = [
        ("N", Datum::Int(4)),
        ("X", Datum::Binary(&[0x0a])),
        ("Z", Datum::Int(3)),
    ];
    let m = runtime(&text, "");
    assert_eq!(unpacked_p(&m, &[0x04, 0xa3], &names), Ok(want));
    assert_eq!(packed_p(&m, &values), Ok(vec![0x04, 0xa3]));
    // X ends the packet: the rest of its byte is bits no entry occupies.
    let m = runtime(&bits_by_n(BY_N, &[]), "");
    let want = vec!["Binary([10])".to_string()];
    assert_eq!(unpacked_p(&m, &[0x04, 0xa0], &["X"]), Ok(want));
    let values = [("N", Datum::Int(4)), ("X", Datum::Binary(&[0x0a]))];
    assert_eq!(packed_p(&m, &values), Ok(vec![0x04, 0xa0]));
}

#[test]
fn run_time_binary_data_follows_a_discrete_lookup_size() {
    // N 1 gives X 4 bits; N 3 the default, 8.
    let text = bits_by_n(LOOKED_UP, &["Z"]);
    let names = ["X", "Z"];
    let m = runtime(&text, "");
    let want = vec!["Binary([10])".into(), "Int(3)".into()];
    assert_eq!(unpacked_p(&m, &[0x01, 0xa3], &names), Ok(want));
    let values = [
        ("N", Datum::Int(1)),
        ("X", Datum::Binary(&[0x0a])),
        ("Z", Datum::Int(3)),
    ];
    assert_eq!(packed_p(&m, &values), Ok(vec![0x01, 0xa3]));
    let want = vec!["Binary([171])".into(), "Int(3)".into()];
    assert_eq!(unpacked_p(&m, &[0x03, 0xab, 0x30], &names), Ok(want));
}

#[test]
fn run_time_binary_data_of_one_size_packs_back_to_back() {
    // X and Y, both N bits, back to back: A and B.
    let text = bits_by_n(BY_N, &["Y"]);
    let names = ["X", "Y"];
    let want = vec!["Binary([10])".into(), "Binary([11])".into()];
    let values = [
        ("N", Datum::Int(4)),
        ("X", Datum::Binary(&[0x0a])),
        ("Y", Datum::Binary(&[0x0b])),
    ];
    let m = runtime(&text, "");
    assert_eq!(unpacked_p(&m, &[0x04, 0xab], &names), Ok(want));
    assert_eq!(packed_p(&m, &values), Ok(vec![0x04, 0xab]));
}

#[test]
fn run_time_binary_data_in_a_sized_container_or_a_member() {
    // P's SizeInBits, 16, covers X, which ends 4 bits short of it.
    let text = bits_by_n(BY_N, &[]).replace(
        r#"<SequenceContainer name="P">"#,
        r#"<SequenceContainer name="P"><BinaryEncoding><SizeInBits>
           <FixedValue>16</FixedValue></SizeInBits></BinaryEncoding>"#,
    );
    let m = runtime(&text, "");
    let want = vec!["Binary([10])".into()];
    assert_eq!(unpacked_p(&m, &[0x04, 0xa0], &["X"]), Ok(want));
    // X is a member of aggregate G, with C after it in G.
    let text = bits_by_n(BY_N, &[])
        .replace(
            r#"<Parameter name="X" parameterTypeRef="T"/>"#,
            r#"<Parameter name="X" parameterTypeRef="G"/>"#,
        )
        .replace(
            "</ParameterTypeSet>",
            r#"<AggregateParameterType name="G"><MemberList>
               <Member name="B" typeRef="T"/><Member name="C" typeRef="U4"/>
               </MemberList></AggregateParameterType></ParameterTypeSet>"#,
        );
    let m = runtime(&text, "");
    let names = ["X.B", "X.C"];
    let want = vec!["Binary([10])".into(), "Int(3)".into()];
    assert_eq!(unpacked_p(&m, &[0x04, 0xa3], &names), Ok(want));
}

#[test]
fn a_string_held_as_partial_binary_data_is_refused() {
    // Undefined 5: under reject, as binary data that isn't whole bytes;
    // under right-aligned, as tcs-xtce reads a string only from whole
    // bytes.
    let text = bits12("String");
    let got = resolved(&text, "binary-partial:reject").unwrap_err();
    assert!(got.contains("binary-partial:reject rejects it"), "{got}");
    assert!(got.contains("(undefined 5)"), "{got}");
    let got = resolved(&text, "binary-partial:right-aligned").unwrap_err();
    assert!(got.contains("a limitation of its own"), "{got}");
}

/// A mission whose packet P holds X, a 12-bit little-endian integer, with
/// something before and after it.
///
/// # Arguments
///
/// * `before` - The entries before X.
/// * `after`  - The entries after X.
///
/// # Returns
///
/// The document.
fn shared(before: &str, after: &str) -> String {
    xtce::mission(
        &format!(
            r#"<ParameterTypeSet>
             <IntegerParameterType name="U4" signed="false">
               <IntegerDataEncoding sizeInBits="4"/></IntegerParameterType>
             <IntegerParameterType name="U12" signed="false">
               <IntegerDataEncoding sizeInBits="12"
                 byteOrder="leastSignificantByteFirst"/>
             </IntegerParameterType></ParameterTypeSet>
           <ParameterSet>
             <Parameter name="B" parameterTypeRef="U4"/>
             <Parameter name="X" parameterTypeRef="U12"/></ParameterSet>
           <ContainerSet><SequenceContainer name="P"><EntryList>
             {before}<ParameterRefEntry parameterRef="X"/>{after}
           </EntryList></SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

#[test]
fn yamcs_layout_shares_octets_only_with_its_own() {
    // X's bits fill its octets from their least significant end, where
    // anything else is placed from the most significant: X 0xABC and a
    // 4-bit B 5 after it would both be in the low half of the second
    // octet, and so are refused, as is anything else sharing an octet.
    let b = r#"<ParameterRefEntry parameterRef="B"/>"#;
    for (before, after, names) in [("", b, "X and B"), (b, "", "B and X")] {
        let text = shared(before, after);
        let got = resolved_matching(&text, "", "partial-byte-order:yamcs")
            .unwrap_err();
        assert!(
            got.contains(&format!("{names} may share an octet")),
            "{got}"
        );
        assert!(got.contains("may overwrite"), "{got}");
    }
    // A gap a location leaves in X's last octet is checked where the
    // stream places it under unused-bits:must-be-zero, which may be where
    // X's bits are, and so is refused. The bits after the packet's last
    // entry are checked where the layout leaves them: the four most
    // significant of X's second octet, X's being the four least
    // significant. Unchecked, both are left alone.
    let gap = r#"<ParameterRefEntry parameterRef="B">
                 <LocationInContainerInBits referenceLocation="previousEntry">
                   <FixedValue>4</FixedValue></LocationInContainerInBits>
               </ParameterRefEntry>"#;
    let zero = "unused-bits:must-be-zero";
    let unchecked = "unused-bits:unchecked";
    let yamcs = "partial-byte-order:yamcs";
    let got = resolved_matching(&shared("", gap), zero, yamcs).unwrap_err();
    assert!(got.contains("bits checked may be X's"), "{got}");
    let m = runtime_matching(&shared("", ""), zero, yamcs);
    let p = [0xbc, 0x0a];
    assert_eq!(round_trip(&m, "/Sat/P", false, &p), Ok(p.to_vec()));
    let node = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    let e = m.unpack(node, &[0xbc, 0x1a], &mut scratch).unwrap_err();
    assert!(m.describe(&e).contains("aren't zero"), "{}", m.describe(&e));
    for after in ["", gap] {
        let text = shared("", after);
        let m = runtime_matching(&text, unchecked, yamcs);
        let p = [0xbc, 0x0a, 0x50];
        let p = &p[..if after.is_empty() { 2 } else { 3 }];
        assert_eq!(round_trip(&m, "/Sat/P", false, p), Ok(p.to_vec()));
    }
}

/// A mission whose parameter X is a float held in a signed byte, through
/// a spline from (0, 0) to (10, 20), y = 2x, that doesn't extrapolate.
///
/// # Arguments
///
/// * `extrapolate` - The spline's extrapolate attribute, as written.
///
/// # Returns
///
/// The document.
fn spline(extrapolate: &str) -> String {
    typed(
        &format!(
            r#"<FloatParameterType name="F">
             <IntegerDataEncoding sizeInBits="8" encoding="twosComplement">
               <DefaultCalibrator><SplineCalibrator{extrapolate}>
                 <SplinePoint raw="0" calibrated="0"/>
                 <SplinePoint raw="10" calibrated="20"/>
               </SplineCalibrator></DefaultCalibrator>
             </IntegerDataEncoding></FloatParameterType>"#
        ),
        "F",
    )
}

#[test]
fn a_value_outside_a_spline_is_an_error_or_clamped() {
    // Inside the points every reading agrees: 5 gives 10.
    for r in ["", "spline-outside:runtime-error", "spline-outside:clamp"] {
        let m = runtime(&spline(""), r);
        assert_eq!(decoded(&m, &[5]), Ok("Float(10.0)".into()), "{r}");
    }
    // Outside them, refused at run time by default, as tcs-xtce always
    // has, decoding and encoding alike; the document is taken. Encoding
    // inverts the spline (undefined 158).
    for r in [
        "calibrator-inverse:invert",
        "spline-outside:runtime-error,calibrator-inverse:invert",
    ] {
        let m = runtime(&spline(""), r);
        assert_eq!(decoded(&m, &[0xfb]), Err("Calibration"), "{r}");
        assert_eq!(decoded(&m, &[15]), Err("Calibration"), "{r}");
        assert!(encoded(&m, Datum::Float(30.0)).is_err(), "{r}");
    }
    // clamp: the nearer end point's value.
    let m = runtime(
        &spline(""),
        "spline-outside:clamp,calibrator-inverse:invert",
    );
    assert_eq!(decoded(&m, &[0xfb]), Ok("Float(0.0)".into()));
    assert_eq!(decoded(&m, &[15]), Ok("Float(20.0)".into()));
    assert_eq!(encoded(&m, Datum::Float(20.0)), Ok(vec![10]));
    // A spline that extrapolates is the same under either reading.
    for r in ["spline-outside:runtime-error", "spline-outside:clamp"] {
        let m = runtime(&spline(r#" extrapolate="true""#), r);
        assert_eq!(decoded(&m, &[15]), Ok("Float(30.0)".into()), "{r}");
    }
    // Refusing the document isn't offered.
    let got = Resolutions::parse(["spline-outside:reject"]).unwrap_err();
    let got = got.to_string();
    assert!(
        got.contains("its resolutions are runtime-error, clamp"),
        "{got}"
    );
}
