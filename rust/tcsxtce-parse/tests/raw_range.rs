//! Checks that a raw value given with `Store::set_raw` is checked against
//! its type's valid ranges by default, as encoding checks an engineering
//! value, that `Store::skip_raw_range_check` is the only way to send one
//! outside them, and that the check against the encoding is made whatever
//! that setting says.

mod xtce;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{Datum, Mission, RunError, SetError};
use xtce::{runtime, typed};

/// A mission whose parameter X is an integer type valid from 0 to 100,
/// in an 8-bit unsigned encoding, with a calibrator if one is given.
///
/// # Arguments
///
/// * `calibrator` - The DefaultCalibrator's XML, or empty for none.
///
/// # Returns
///
/// The document.
fn ranged(calibrator: &str) -> String {
    typed(
        &format!(
            r#"<IntegerParameterType name="I" signed="true">
                 <IntegerDataEncoding sizeInBits="8">{calibrator}
                 </IntegerDataEncoding>
                 <ValidRange minInclusive="0" maxInclusive="100"/>
               </IntegerParameterType>"#
        ),
        "I",
    )
}

/// The calibrator y = x - 10, which ranged() takes.
const SHIFT: &str = r#"<DefaultCalibrator><PolynomialCalibrator>
    <Term coefficient="-10" exponent="0"/>
    <Term coefficient="1" exponent="1"/>
  </PolynomialCalibrator></DefaultCalibrator>"#;

/// Packs container P from a store.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `store` - The store.
///
/// # Returns
///
/// The bytes.
///
/// # Errors
///
/// The error's kind, or its text if it isn't a packet's.
fn pack(
    m: &Mission,
    store: &tcsxtce_parse::dynxtce::Store,
) -> Result<Vec<u8>, String> {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut out = Buffer::with_capacity(8);
    m.pack(p, store, &mut out)
        .map(|b| b.to_vec())
        .map_err(|e| match e {
            RunError::Packet(p) => p.error.kind().to_string(),
            e => e.to_string(),
        })
}

#[test]
fn an_uncalibrated_raw_value_outside_its_range_is_refused_when_set() {
    let m = runtime(&ranged(""), "");
    let x = m.parameter(m.top(), "/Sat/X").unwrap();
    let mut store = m.store();
    assert!(!store.skips_raw_range_check());
    for v in [101, 127, 255] {
        let e = store.set_raw(x, Datum::Int(v)).unwrap_err();
        assert!(matches!(e, SetError::OutOfRange), "{v}: {e:?}");
        assert_eq!(store.get_raw(x).value(), None, "{v}");
    }
    store.set_raw(x, Datum::Int(100)).unwrap();
    assert_eq!(pack(&m, &store), Ok(vec![100]));
}

#[test]
fn a_raw_value_its_range_refuses_leaves_the_one_set_before() {
    // A refused set leaves the value set before, the range's refusal as
    // much as the encoding's.
    let m = runtime(&ranged(""), "");
    let x = m.parameter(m.top(), "/Sat/X").unwrap();
    let mut store = m.store();
    store.set_raw(x, Datum::Int(50)).unwrap();
    let e = store.set_raw(x, Datum::Int(101)).unwrap_err();
    assert!(matches!(e, SetError::OutOfRange), "{e:?}");
    assert_eq!(store.get_raw(x).value(), Some(Datum::Int(50)));
    assert_eq!(pack(&m, &store), Ok(vec![50]));
}

#[test]
fn skipping_the_check_sends_a_raw_value_outside_its_range() {
    let m = runtime(&ranged(""), "");
    let x = m.parameter(m.top(), "/Sat/X").unwrap();
    let mut store = m.store();
    store.skip_raw_range_check(true);
    assert!(store.skips_raw_range_check());
    store.set_raw(x, Datum::Int(127)).unwrap();
    assert_eq!(pack(&m, &store), Ok(vec![127]));
    // Turned on again, packing refuses the value set while it was off.
    store.skip_raw_range_check(false);
    assert_eq!(pack(&m, &store), Err("OutOfRange".into()));
}

#[test]
fn the_encoding_check_is_made_whether_or_not_the_range_is() {
    let m = runtime(&ranged(""), "");
    let x = m.parameter(m.top(), "/Sat/X").unwrap();
    for skip in [false, true] {
        let mut store = m.store();
        store.skip_raw_range_check(skip);
        for v in [-1, 256] {
            let e = store.set_raw(x, Datum::Int(v)).unwrap_err();
            assert!(matches!(e, SetError::Range { .. }), "{skip} {v}: {e:?}");
        }
    }
}

#[test]
fn a_raw_range_applies_to_the_raw_value_when_set() {
    // With validRangeAppliesToCalibrated="false" the range is the raw
    // value's, so raw 101 is refused although its calibrated value, 91,
    // is in it.
    let raw = ranged(SHIFT).replace(
        "<ValidRange ",
        r#"<ValidRange validRangeAppliesToCalibrated="false" "#,
    );
    let m = runtime(&raw, "");
    let x = m.parameter(m.top(), "/Sat/X").unwrap();
    let mut store = m.store();
    let e = store.set_raw(x, Datum::Int(101)).unwrap_err();
    assert!(matches!(e, SetError::OutOfRange), "{e:?}");
    store.set_raw(x, Datum::Int(5)).unwrap();
    assert_eq!(pack(&m, &store), Ok(vec![5]));
    store.skip_raw_range_check(true);
    store.set_raw(x, Datum::Int(101)).unwrap();
    assert_eq!(pack(&m, &store), Ok(vec![101]));
}

#[test]
fn a_calibrated_range_checks_the_raw_values_calibrated_value_when_packed() {
    // By default the range is the calibrated value's: raw 5 calibrates to
    // -5, outside it, which packing refuses; raw 110 calibrates to 100,
    // inside it.
    let m = runtime(&ranged(SHIFT), "");
    let x = m.parameter(m.top(), "/Sat/X").unwrap();
    let mut store = m.store();
    store.set_raw(x, Datum::Int(5)).unwrap();
    assert_eq!(pack(&m, &store), Err("OutOfRange".into()));
    store.set_raw(x, Datum::Int(110)).unwrap();
    assert_eq!(pack(&m, &store), Ok(vec![110]));
    store.set_raw(x, Datum::Int(111)).unwrap();
    assert_eq!(pack(&m, &store), Err("OutOfRange".into()));
    store.skip_raw_range_check(true);
    store.set_raw(x, Datum::Int(5)).unwrap();
    assert_eq!(pack(&m, &store), Ok(vec![5]));
}

#[test]
fn a_float_types_raw_integer_is_checked_as_a_float() {
    // A float type in an integer encoding, valid from 0.5 to 2.5: raw 3
    // is outside, raw 2 inside.
    let text = typed(
        r#"<FloatParameterType name="F">
             <IntegerDataEncoding sizeInBits="8"/>
             <ValidRange minInclusive="0.5" maxInclusive="2.5"/>
           </FloatParameterType>"#,
        "F",
    );
    let m = runtime(&text, "");
    let x = m.parameter(m.top(), "/Sat/X").unwrap();
    let mut store = m.store();
    for v in [0, 3] {
        let e = store.set_raw(x, Datum::Int(v)).unwrap_err();
        assert!(matches!(e, SetError::OutOfRange), "{v}: {e:?}");
    }
    store.set_raw(x, Datum::Int(2)).unwrap();
    assert_eq!(pack(&m, &store), Ok(vec![2]));
}
