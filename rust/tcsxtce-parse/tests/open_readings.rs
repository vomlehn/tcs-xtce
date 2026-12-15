//! Checks the readings of points XTCE leaves open that `--resolve-open`
//! chooses for a date and time from an OffsetFrom (`offset-from-value`),
//! a string type's restrictionPattern (`restriction-pattern`), a string
//! alarm's pattern (`alarm-pattern`), BCD that isn't whole bytes
//! (`bcd-size`), a 1-bit signed integer (`signed-one-bit`) and a
//! calibrated integer of more than 64 bits (`wide-calibration`), a float
//! size the schema gives only other formats (`float-size`), a number held
//! as text (`number-text`), a least significant bit first value that isn't
//! whole bytes (`lsb-partial`), what bitOrder reverses in one that is
//! (`bit-order-scope`), a least significant bit first string or binary
//! data (`string-bit-order`), binary data that isn't whole bytes
//! (`binary-partial`), fields of different bitOrder in one byte
//! (`mixed-bit-order`) and a little-endian value of more than 64
//! bits read as space_packet_parser does (`little-endian:spp`): each
//! default refusal, and each other reading's effect on the run-time codec.
//! Points with no reading to choose are checked to be refused, naming
//! their issue.

mod xtce;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{Datum, Mission, SetError};
use tcsxtce_parse::regex::{compile_pattern, compile_restriction};
use xtce::{assert_reject_only, assert_rejected, resolved, runtime, typed};

/// Decodes container P with the run-time codec and gives X's value.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `data` - The packet.
///
/// # Returns
///
/// X's value as Debug text.
///
/// # Errors
///
/// The kind of error decoding gives.
fn decoded(m: &Mission, data: &[u8]) -> Result<String, &'static str> {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let x = m.parameter(m.top(), "/Sat/X").unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, data, &mut scratch).map_err(|e| match e {
        tcsxtce_parse::dynxtce::RunError::Packet(p) => p.error.kind(),
        e => panic!("{e}"),
    })?;
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    Ok(format!("{:?}", store.get(x).unwrap()))
}

/// Encodes container P with the run-time codec, X set to a value.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `v` - X's value.
///
/// # Returns
///
/// The packet's bytes.
///
/// # Errors
///
/// Why X or the packet was refused, as text.
fn encoded(m: &Mission, v: Datum<'_>) -> Result<Vec<u8>, String> {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let x = m.parameter(m.top(), "/Sat/X").unwrap();
    let mut store = m.store();
    store.set(x, v).map_err(|e| format!("set: {e:?}"))?;
    let mut out = Buffer::with_capacity(64);
    m.pack(p, &store, &mut out)
        .map(|b| b.to_vec())
        .map_err(|e| format!("pack: {e}"))
}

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
fn a_restriction_pattern_is_rejected_by_default() {
    let text = restricted("^PSU-B:");
    assert_rejected(&text, "restriction-pattern:reject");
    let got = resolved(&text, "").unwrap_err();
    assert!(got.contains("undefined 18"), "{got}");
    assert!(got.contains("whole, search"), "{got}");
}

#[test]
fn a_restriction_pattern_matches_the_whole_string_or_a_part() {
    // whole: the whole string must match; search: a part may, as the
    // Element Description's anchored examples suggest.
    for (pattern, s, whole, search) in [
        ("[A-Z]{2}\\d", "AB1", true, true),
        ("[A-Z]{2}\\d", "xAB1y", false, true),
        ("[A-Z]{2}\\d", "ab1", false, false),
        ("^PSU-B:", "PSU-B:on", false, true),
        ("^PSU-B:", "x PSU-B:", false, false),
        ("on$", "is on", false, true),
        ("on$", "is on\n", false, true),
        ("on$", "on off", false, false),
        ("", "anything", false, true),
    ] {
        let text = restricted(pattern);
        for (resolve, ok) in [
            ("restriction-pattern:whole", whole),
            ("restriction-pattern:search", search),
        ] {
            let m = runtime(&text, resolve);
            let what = format!("{resolve}: {pattern:?} on {s:?}");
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
}

#[test]
fn a_restriction_pattern_refuses_an_initial_value_that_does_not_match() {
    let text = restricted("[A-Z]{2}\\d").replace(
        r#"restrictionPattern="#,
        r#"initialValue="ab1" restrictionPattern="#,
    );
    let got = resolved(&text, "restriction-pattern:whole").unwrap_err();
    assert!(got.contains("doesn't match type /Sat/S's restrictionPattern"));
    let fine = text.replace("ab1", "AB1");
    assert_eq!(resolved(&fine, "restriction-pattern:whole"), Ok(()));
}

#[test]
fn a_restriction_pattern_takes_only_what_string_alarms_take() {
    for (pattern, what) in [
        ("(a)\\1", "a backreference"),
        ("a(?=b)", "a lookaround"),
        ("[[:alpha:]]", "a POSIX class"),
        ("(?m)a", "flags other than (?i)"),
    ] {
        for search in [false, true] {
            let got = compile_restriction(pattern, search).unwrap_err();
            let got = got.to_string();
            assert!(got.contains(what), "{pattern}: {got}");
            assert!(got.contains("restrictionPattern"), "{got}");
        }
    }
    // A pattern that isn't a regular expression is an issue.
    let got = compile_restriction("a(", false).unwrap_err().to_string();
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
        let got = compile_pattern(pattern).unwrap_err().to_string();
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
fn bcd_that_is_not_whole_bytes_is_rejected_by_default() {
    for encoding in ["BCD", "packedBCD"] {
        let text = bcd(12, encoding);
        assert_rejected(&text, "bcd-size:reject");
        let got = resolved(&text, "").unwrap_err();
        assert!(got.contains("bcd-size its other resolution, nibbles"));
        assert_eq!(resolved(&bcd(16, encoding), ""), Ok(()));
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
    let m = runtime(&wide_calibrated(), "wide-calibration:double");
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
    let m = runtime(&int_text(), "number-text:xsd");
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
    let m = runtime(&float_text(), "number-text:xsd");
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
    }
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
        assert_rejected(&text, "lsb-partial:reject");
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
        (msb, "lsb-partial:whole-value", [0xc4, 0x80]),
        (lsb, "lsb-partial:whole-value", [0xc4, 0x80]),
        (msb, "lsb-partial:groups", [0x48, 0xc0]),
        (lsb, "lsb-partial:groups", [0xc4, 0x80]),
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
    assert_rejected(&text, "lsb-partial:reject");
    // The tag, 1, is 0000 0000 0001: reversed as a whole, 1000 0000 0000;
    // in groups, 0000 0000 then 1000. "A", 0100 0001, is sent reversed,
    // 1000 0010.
    for (resolve, want) in [
        ("lsb-partial:whole-value", [0x80, 0x08, 0x20]),
        ("lsb-partial:groups", [0x00, 0x88, 0x20]),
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
fn least_significant_bit_first_bytes_follow_string_bit_order() {
    // Undefined 4: XTCE describes bitOrder only for numbers.
    for kind in ["String", "Binary"] {
        let text = lsb_bytes(kind);
        assert_rejected(&text, "string-bit-order:reject");
        let got = resolved(&text, "string-bit-order:reject").unwrap_err();
        assert!(got.contains("(undefined 4)"), "{kind}: {got}");
        let msb = text.replace(r#"bitOrder="leastSignificantBitFirst""#, "");
        assert_eq!(resolved(&msb, "string-bit-order:reject"), Ok(()));
    }
    // per-byte reverses each byte's bits: "AC", 0100 0001 0100 0011, is
    // 1000 0010 1100 0010.
    let m = runtime(&lsb_bytes("String"), "string-bit-order:per-byte");
    assert_eq!(decoded(&m, &[0x82, 0xc2]), Ok(r#"Str("AC")"#.into()));
    assert_eq!(encoded(&m, Datum::Str("AC")), Ok(vec![0x82, 0xc2]));
    let m = runtime(&lsb_bytes("Binary"), "string-bit-order:per-byte");
    assert_eq!(decoded(&m, &[0x80, 0x40]), Ok("Binary([1, 2])".into()));
    assert_eq!(encoded(&m, Datum::Binary(&[1, 2])), Ok(vec![0x80, 0x40]));
}

#[test]
fn a_least_significant_bit_first_value_of_bytes_follows_bit_order_scope() {
    // Ambiguous 2: per byte or whole, but only where the bytes aren't
    // least significant first, as reversing a little-endian value's bits
    // within each byte reverses the whole value's.
    let sized = |order: &str, bits: &str| {
        lsb12(order)
            .replace(r#"sizeInBits="12""#, &format!(r#"sizeInBits="{bits}""#))
    };
    let msb = "mostSignificantByteFirst";
    let lsb = "leastSignificantByteFirst";
    xtce::assert_rejects(
        &sized(msb, "16"),
        &sized(lsb, "16"),
        "bit-order-scope:reject",
    );
    let got = resolved(&sized(msb, "16"), "bit-order-scope:reject");
    assert!(got.unwrap_err().contains("(ambiguous 2)"));
    // A byte or less has no bytes to order.
    let one = sized(msb, "8");
    assert_eq!(resolved(&one, "bit-order-scope:reject"), Ok(()));
    // 0x1234 is 0001 0010 0011 0100. Each byte reversed, most significant
    // first, it is 0100 1000 then 0010 1100; reversed whole, it is 0010
    // 1100 then 0100 1000, as it is little endian either way.
    for (order, resolve, want) in [
        (msb, "bit-order-scope:per-byte", [0x48, 0x2c]),
        (msb, "bit-order-scope:whole-value", [0x2c, 0x48]),
        (lsb, "bit-order-scope:per-byte", [0x2c, 0x48]),
        (lsb, "bit-order-scope:whole-value", [0x2c, 0x48]),
    ] {
        let m = runtime(&sized(order, "16"), resolve);
        let why = format!("{order} {resolve}");
        assert_eq!(decoded(&m, &want), Ok("Int(4660)".into()), "{why}");
        assert_eq!(encoded(&m, Datum::Int(0x1234)), Ok(want.to_vec()), "{why}");
    }
}

#[test]
fn a_least_significant_bit_first_size_tag_follows_bit_order_scope() {
    // A string's 16-bit size tag is an integer in the string's bit order,
    // its bytes most significant first.
    let text = lsb_tagged()
        .replace(r#"sizeInBitsOfSizeTag="12""#, r#"sizeInBitsOfSizeTag="16""#);
    assert_rejected(&text, "bit-order-scope:reject");
    // The tag, 1, is 0000 0000 0000 0001: each byte reversed, 0000 0000
    // then 1000 0000; reversed whole, 1000 0000 then 0000 0000. "A",
    // 0100 0001, is sent reversed, 1000 0010.
    for (resolve, want) in [
        ("bit-order-scope:per-byte", [0x00, 0x80, 0x82]),
        ("bit-order-scope:whole-value", [0x80, 0x00, 0x82]),
    ] {
        let m = runtime(&text, resolve);
        assert_eq!(decoded(&m, &want), Ok(r#"Str("A")"#.into()), "{resolve}");
        assert_eq!(encoded(&m, Datum::Str("A")), Ok(want.to_vec()));
    }
    // Read as one value, a tag is at most 128 bits; byte by byte, any size.
    let wide = lsb_tagged()
        .replace(
            r#"sizeInBitsOfSizeTag="12""#,
            r#"sizeInBitsOfSizeTag="136""#,
        )
        .replace(r#"maxSizeInBits="32""#, r#"maxSizeInBits="200""#);
    let got = resolved(&wide, "bit-order-scope:whole-value").unwrap_err();
    assert!(got.contains("at most 128 bits"), "{got}");
    assert_eq!(resolved(&wide, "bit-order-scope:per-byte"), Ok(()));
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
fn fields_of_different_bit_order_in_one_byte_follow_mixed_bit_order() {
    // Undefined 2: A and X share a byte, next to each other, across a gap,
    // or with X more than a byte.
    for (a, gap, x, res) in [
        (4, 0, 4, "mixed-bit-order:reject"),
        (2, 2, 4, "mixed-bit-order:reject"),
        (4, 0, 12, "mixed-bit-order:reject,lsb-partial:groups"),
    ] {
        let text = mixed(a, "", gap, x);
        let got = resolved(&text, res).unwrap_err();
        assert!(got.contains("mixed-bit-order:reject rejects it"), "{got}");
        assert!(got.contains("A and X have different bitOrder"), "{got}");
        assert!(got.contains("(undefined 2)"), "{got}");
    }
    assert_rejected(&mixed(4, "", 0, 4), "mixed-bit-order:reject");
    // Fields that meet at a byte boundary share none, even across a gap.
    for (a, gap, x) in [(8, 0, 8), (4, 4, 8), (16, 0, 4)] {
        let text = mixed(a, "", gap, x);
        assert_eq!(resolved(&text, "mixed-bit-order:reject"), Ok(()));
    }
    // shared numbers the byte's bits one way, from its most significant:
    // A, 5, is 0101, then X, 3, least significant bit first, 1100.
    let m = runtime(&mixed(4, "", 0, 4), "mixed-bit-order:shared");
    assert_eq!(decoded(&m, &[0x5c]), Ok("Int(3)".into()));
}

#[test]
fn fields_of_different_bit_order_that_may_share_a_byte_are_found() {
    // A second A, present when the first is 1, ends the byte, but X shares
    // it with the first A when the second is absent.
    let opt = r#"<ParameterRefEntry parameterRef="A"><IncludeCondition>
        <Comparison parameterRef="A" value="1"/></IncludeCondition>
        </ParameterRefEntry>"#;
    let text = mixed(4, opt, 0, 4);
    let got = resolved(&text, "mixed-bit-order:reject").unwrap_err();
    assert!(got.contains("A and X have different bitOrder"), "{got}");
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

#[test]
fn space_packet_parsers_layout_takes_more_than_64_bits() {
    // Read big endian, the 70 bits are 0x01020304050607083f; space_packet_
    // parser reverses their 9 bytes, padded at the most significant end.
    let m = runtime(&le70("mostSignificantBitFirst"), "little-endian:spp");
    let want = [0x04, 0x08, 0x0c, 0x10, 0x14, 0x18, 0x1c, 0x20, 0xfc];
    let v: i128 = 0x3f_0807_0605_0403_0201;
    assert_eq!(decoded(&m, &want), Ok(format!("Int({v})")));
    assert_eq!(encoded(&m, Datum::Int(v)), Ok(want.to_vec()));
    // A value whose reversed bytes don't fit 70 bits isn't one.
    assert!(encoded(&m, Datum::Int(0x40)).is_err());
}

#[test]
fn space_packet_parsers_layout_needs_its_bit_order() {
    // space_packet_parser ignores bitOrder: a least significant bit first
    // value is read its way only with its departure chosen too.
    let text = le70("leastSignificantBitFirst");
    for resolve in ["little-endian:spp", "little-endian:spp,lsb-partial:groups"]
    {
        let got = resolved(&text, resolve).unwrap_err();
        assert!(
            got.contains("--match-implementation bit-order:spp"),
            "{got}"
        );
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
