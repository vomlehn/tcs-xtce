//! Checks the readings of points XTCE leaves open that `--resolve-open`
//! chooses for a date and time from an OffsetFrom (`offset-from-value`),
//! a string type's restrictionPattern (`restriction-pattern`), a string
//! alarm's pattern (`alarm-pattern`), BCD that isn't whole bytes
//! (`bcd-size`), a 1-bit signed integer (`signed-one-bit`) and a
//! calibrated integer of more than 64 bits (`wide-calibration`): each
//! default refusal, and each other reading's effect on the run-time codec.

mod xtce;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{Datum, Mission, Resolutions, SetError};
use tcsxtce_parse::regex::{compile_pattern, compile_restriction};
use xtce::{assert_rejected, resolved, typed};

/// Reads a mission into the run-time codec with resolutions, which must
/// support everything in it.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `resolve` - The `--resolve-open` value.
///
/// # Returns
///
/// The mission.
fn runtime(text: &str, resolve: &str) -> Mission {
    let r = Resolutions::parse([resolve]).unwrap();
    let m = Mission::read_from_with([text.as_bytes()], &r)
        .unwrap_or_else(|e| panic!("{resolve}: {e}"));
    assert_eq!(m.unsupported(), Vec::<String>::new());
    m
}

/// Decodes container P with the run-time codec and gives X's value.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `data` - The packet.
///
/// # Returns
///
/// X's value as Debug text, or the kind of error decoding gives.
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
/// The packet's bytes, or why X or the packet was refused, as text.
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
        // A size that isn't 4-bit groups is refused under either reading.
        for resolve in ["", "bcd-size:nibbles"] {
            let got = resolved(&bcd(10, encoding), resolve).unwrap_err();
            assert!(got.contains("aren't whole 4-bit groups"), "{got}");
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
