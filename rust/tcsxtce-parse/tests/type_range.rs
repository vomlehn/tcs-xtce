//! Checks that setting a calibrated integer's value outside the range its
//! type holds, by its own sizeInBits and signed attribute, is refused when
//! it is set, rather than encoded as a raw value that decodes to another
//! value.

mod xtce;

use tcsxtce_parse::dynxtce::{Datum, Mission, SetError};
use xtce::{decoded, encoded, runtime, typed};

/// A mission whose parameter X is an integer type of its own size and
/// signedness, held as an 8-bit unsigned integer through y = x - 10.
///
/// # Arguments
///
/// * `attrs` - The type's sizeInBits and signed attributes, as XML.
///
/// # Returns
///
/// The document.
fn shifted(attrs: &str) -> String {
    typed(
        &format!(
            r#"<IntegerParameterType name="I" {attrs}>
                 <IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
                   <PolynomialCalibrator>
                     <Term coefficient="-10" exponent="0"/>
                     <Term coefficient="1" exponent="1"/>
                   </PolynomialCalibrator>
                 </DefaultCalibrator></IntegerDataEncoding>
               </IntegerParameterType>"#
        ),
        "I",
    )
}

/// Reads a document under each rounding a calibrated integer may have,
/// with `calibrator-inverse:invert`, as the tests pack values from their
/// engineering values, through their calibrators inverted (undefined
/// 158).
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Returns
///
/// The missions, with the rounding each was read with.
fn roundings(text: &str) -> Vec<(&'static str, Mission)> {
    [
        "calibrated-rounding:half-up",
        "calibrated-rounding:half-away",
        "calibrated-rounding:half-even",
        "calibrated-rounding:toward-zero",
    ]
    .into_iter()
    .map(|r| {
        let flags = format!("{r},calibrator-inverse:invert");
        (r, runtime(text, &flags))
    })
    .collect()
}

#[test]
fn a_negative_value_of_an_unsigned_type_is_refused_when_set() {
    let text = shifted(r#"sizeInBits="8" signed="false""#);
    for (r, m) in roundings(&text) {
        // Raw 9 would decode to 0, or be refused, never to -1.
        let got = encoded(&m, Datum::Int(-1)).unwrap_err();
        assert!(got.starts_with("set: Range"), "{r}: {got}");
        let x = m.parameter(m.top(), "/Sat/X").unwrap();
        let mut store = m.store();
        let e = store.set(x, Datum::Int(-1)).unwrap_err();
        let said = e.to_string();
        for want in ["-1", "0 to 255", "an unsigned 8-bit", "signed=\"false\""]
        {
            assert!(said.contains(want), "{r}: {said:?} lacks {want:?}");
        }
        let named = m.describe_set(&e, x);
        assert!(named.starts_with("/Sat/X: "), "{r}: {named}");
        // The smallest and largest values it holds are taken.
        let low = encoded(&m, Datum::Int(0)).unwrap();
        assert_eq!(low, [10], "{r}");
        assert_eq!(decoded(&m, &low), Ok("Int(0)".into()), "{r}");
        let high = encoded(&m, Datum::Int(245)).unwrap();
        assert_eq!(decoded(&m, &high), Ok("Int(245)".into()), "{r}");
    }
}

#[test]
fn a_value_past_the_type_size_is_refused_when_set() {
    // A signed 4-bit type holds -8 to 7, whatever its encoding holds.
    let text = shifted(r#"sizeInBits="4" signed="true""#);
    for (r, m) in roundings(&text) {
        for v in [8, -9] {
            let got = encoded(&m, Datum::Int(v)).unwrap_err();
            assert!(got.starts_with("set: Range"), "{r} {v}: {got}");
        }
        let x = m.parameter(m.top(), "/Sat/X").unwrap();
        let said = m.store().set(x, Datum::Int(8)).unwrap_err().to_string();
        assert!(said.contains("-8 to 7"), "{r}: {said}");
        assert!(said.contains("4-bit"), "{r}: {said}");
        for v in [-8, 7] {
            let b = encoded(&m, Datum::Int(v)).unwrap();
            assert_eq!(decoded(&m, &b), Ok(format!("Int({v})")), "{r}");
        }
    }
}

#[test]
fn the_same_value_of_a_signed_type_is_taken() {
    // XTCE's default: a signed 32-bit integer.
    let text = shifted("");
    for (r, m) in roundings(&text) {
        let b = encoded(&m, Datum::Int(-1)).unwrap();
        assert_eq!(b, [9], "{r}");
        assert_eq!(decoded(&m, &b), Ok("Int(-1)".into()), "{r}");
    }
}

#[test]
fn a_value_out_of_range_is_refused_by_encode_too() {
    let text = shifted(r#"sizeInBits="8" signed="false""#);
    let m = runtime(&text, "calibrated-rounding:half-up");
    let x = m.parameter(m.top(), "/Sat/X").unwrap();
    let t = m.slot_type(x);
    let mut space = m.value_space(&t);
    let mut out = [0u8; 4];
    let got = m.encode(&t, &[Datum::Int(-1)], &mut space, &mut out);
    assert!(matches!(got, Err(SetError::Range { .. })), "{got:?}");
}

/// A mission whose parameter X is an uncalibrated integer type held in
/// an IntegerDataEncoding.
///
/// # Arguments
///
/// * `encoding` - The encoding's `encoding` attribute.
/// * `bits`     - Its `sizeInBits`.
///
/// # Returns
///
/// The document.
fn plain(encoding: &str, bits: u32) -> String {
    typed(
        &format!(
            r#"<IntegerParameterType name="I" sizeInBits="64">
                 <IntegerDataEncoding sizeInBits="{bits}"
                   encoding="{encoding}"/>
               </IntegerParameterType>"#
        ),
        "I",
    )
}

#[test]
fn a_value_its_encoding_does_not_hold_is_refused_when_set() {
    // Each encoding's smallest and largest values, and those just past.
    for (encoding, bits, lo, hi, says) in [
        ("unsigned", 8, 0, 255, "0 to 255"),
        ("twosComplement", 8, -128, 127, "-128 to 127"),
        ("signMagnitude", 8, -127, 127, "-127 to 127"),
        ("onesComplement", 8, -127, 127, "-127 to 127"),
        ("BCD", 16, 0, 99, "0 to 99"),
        ("packedBCD", 8, 0, 99, "0 to 99"),
    ] {
        let m = runtime(&plain(encoding, bits), "");
        let x = m.parameter(m.top(), "/Sat/X").unwrap();
        for v in [lo - 1, hi + 1] {
            let e = m.store().set(x, Datum::Int(v)).unwrap_err();
            assert!(matches!(e, SetError::Range { .. }), "{encoding}: {e:?}");
            let said = m.describe_set(&e, x);
            assert!(said.starts_with(&format!("/Sat/X: {v} is ")), "{said}");
            assert!(said.contains(says), "{encoding}: {said}");
            assert!(
                said.contains(&format!(r#"encoding="{encoding}""#)),
                "{said}"
            );
        }
        for v in [lo, hi] {
            let b = encoded(&m, Datum::Int(v)).unwrap();
            assert_eq!(decoded(&m, &b), Ok(format!("Int({v})")), "{encoding}");
        }
    }
}

#[test]
fn a_value_past_64_bits_is_refused_not_cut_short() {
    // An i128 given for a 64-bit field is refused, not cut to its low 64
    // bits.
    let m = runtime(&plain("unsigned", 64), "");
    let x = m.parameter(m.top(), "/Sat/X").unwrap();
    let e = m.store().set(x, Datum::Int((1 << 64) + 5)).unwrap_err();
    assert!(matches!(e, SetError::Range { .. }), "{e:?}");
}

#[test]
fn a_decoded_value_past_the_type_size_is_refused() {
    // A signed 4-bit type holds -8 to 7: raw 18 and 28 calibrate to 8 and
    // 18, which its 8-bit field holds and the type doesn't; raw 1 to -9.
    let text = shifted(r#"sizeInBits="4" signed="true""#);
    for (r, m) in roundings(&text) {
        for raw in [1u8, 18, 28] {
            assert_eq!(decoded(&m, &[raw]), Err("OutOfRange"), "{r} {raw}");
        }
        assert_eq!(decoded(&m, &[2]), Ok("Int(-8)".into()), "{r}");
        assert_eq!(decoded(&m, &[17]), Ok("Int(7)".into()), "{r}");
    }
    // An unsigned 4-bit type holds 0 to 15.
    let text = shifted(r#"sizeInBits="4" signed="false""#);
    for (r, m) in roundings(&text) {
        // Below 0 is refused under every rounding, half-up too, where
        // Java's Math.round would make it 0 (see undefined 14 in the
        // manual).
        for raw in [9u8, 26] {
            assert_eq!(decoded(&m, &[raw]), Err("OutOfRange"), "{r} {raw}");
        }
        assert_eq!(decoded(&m, &[25]), Ok("Int(15)".into()), "{r}");
    }
}

#[test]
fn an_uncalibrated_value_is_bounded_by_its_encoding_only() {
    // An uncalibrated type's sizeInBits is only a hint (see the manual):
    // a 4-bit type in an 8-bit encoding holds what the encoding holds.
    let text = typed(
        r#"<IntegerParameterType name="I" sizeInBits="4" signed="false">
             <IntegerDataEncoding sizeInBits="8"/>
           </IntegerParameterType>"#,
        "I",
    );
    let m = runtime(&text, "");
    assert_eq!(decoded(&m, &[200]), Ok("Int(200)".into()));
    assert_eq!(decoded(&m, &[255]), Ok("Int(255)".into()));
}

#[test]
fn a_raw_value_its_encoding_does_not_hold_is_refused_when_set() {
    // set_raw checks the raw value against the IntegerDataEncoding as set
    // checks a value, rather than leaving it for packing to refuse.
    for (encoding, bits, lo, hi, says) in [
        ("unsigned", 8, 0, 255, "0 to 255"),
        ("twosComplement", 8, -128, 127, "-128 to 127"),
        ("signMagnitude", 8, -127, 127, "-127 to 127"),
        ("onesComplement", 8, -127, 127, "-127 to 127"),
        ("BCD", 16, 0, 99, "0 to 99"),
        ("packedBCD", 8, 0, 99, "0 to 99"),
    ] {
        let m = runtime(&plain(encoding, bits), "");
        let x = m.parameter(m.top(), "/Sat/X").unwrap();
        let mut store = m.store();
        for v in [lo - 1, hi + 1] {
            let e = store.set_raw(x, Datum::Int(v)).unwrap_err();
            assert!(matches!(e, SetError::Range { .. }), "{encoding}: {e:?}");
            let said = m.describe_set(&e, x);
            assert!(said.starts_with(&format!("/Sat/X: {v} is ")), "{said}");
            assert!(said.contains(says), "{encoding}: {said}");
            // The slot is left as it was.
            assert_eq!(store.get_raw(x).value(), None, "{encoding}");
        }
        for v in [lo, hi] {
            store.set_raw(x, Datum::Int(v)).unwrap();
            let p = m.container(m.top(), "/Sat/P").unwrap();
            let mut out = tcsxtce_parse::buffer::Buffer::with_capacity(8);
            let b = m.pack(p, &store, &mut out).unwrap().to_vec();
            assert_eq!(decoded(&m, &b), Ok(format!("Int({v})")), "{encoding}");
        }
    }
}

#[test]
fn a_calibrated_raw_value_is_bounded_by_its_encoding() {
    // X's type holds 0 to 255 by its own size; its raw value, before the
    // calibrator, what its 8-bit unsigned encoding holds.
    let text = shifted(r#"sizeInBits="8" signed="false""#);
    let m = runtime(&text, "calibrated-rounding:half-up");
    let x = m.parameter(m.top(), "/Sat/X").unwrap();
    let mut store = m.store();
    for v in [-1, 256] {
        let e = store.set_raw(x, Datum::Int(v)).unwrap_err();
        assert!(matches!(e, SetError::Range { .. }), "{v}: {e:?}");
        assert!(e.to_string().contains("0 to 255"), "{e}");
    }
    store.set_raw(x, Datum::Int(0)).unwrap();
    store.set_raw(x, Datum::Int(255)).unwrap();
}

/// A mission whose parameter X is an enumeration of one label in an
/// 8-bit unsigned encoding.
///
/// # Returns
///
/// The document.
fn enumerated() -> String {
    typed(
        r#"<EnumeratedParameterType name="E">
             <IntegerDataEncoding sizeInBits="8"/>
             <EnumerationList><Enumeration value="1" label="One"/>
             </EnumerationList></EnumeratedParameterType>"#,
        "E",
    )
}

#[test]
fn an_unlisted_value_must_fit_the_encoding_when_set() {
    // unlisted-enum:accept keeps a value no label lists, as its encoding
    // holds it: one the encoding doesn't hold is refused when set, as
    // packing would refuse it.
    let m = runtime(&enumerated(), "unlisted-enum:accept");
    let x = m.parameter(m.top(), "/Sat/X").unwrap();
    let mut store = m.store();
    for v in [-1, 256] {
        let e = store.set(x, Datum::Enum(v)).unwrap_err();
        assert!(matches!(e, SetError::Range { .. }), "{v}: {e:?}");
        assert!(e.to_string().contains("0 to 255"), "{e}");
        let e = store.set_raw(x, Datum::Int(v)).unwrap_err();
        assert!(matches!(e, SetError::Range { .. }), "raw {v}: {e:?}");
    }
    let b = encoded(&m, Datum::Enum(200)).unwrap();
    assert_eq!(b, [200]);
    // Under the default a value no label lists is refused as before.
    let m = runtime(&enumerated(), "unlisted-enum:runtime-error");
    let x = m.parameter(m.top(), "/Sat/X").unwrap();
    let e = m.store().set(x, Datum::Enum(256)).unwrap_err();
    assert!(matches!(e, SetError::OutOfRange), "{e:?}");
}
