//! The raw value of a calibrated value or a time that the program set
//! with `Store::set`, or that holds its initialValue: encoding works it
//! out, and a calibrator may read other values, so `Store::get_raw` gives
//! `RawValue::NotYetEncoded`, not the engineering value, until a packet
//! holding it is unpacked into the store or `set_raw` gives it one.

mod xtce;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{
    Datum, Form, Mission, RawValue, SlotId, ValueError,
};
use xtce::{runtime, typed};

/// A float type with a polynomial calibrator, 2x + 1, in an 8-bit
/// unsigned integer encoding.
const CALIBRATED: &str = r#"<FloatParameterType name="T">
      <IntegerDataEncoding sizeInBits="8">
        <DefaultCalibrator>
          <PolynomialCalibrator>
            <Term coefficient="1" exponent="0"/>
            <Term coefficient="2" exponent="1"/>
          </PolynomialCalibrator>
        </DefaultCalibrator>
      </IntegerDataEncoding>
    </FloatParameterType>"#;

/// A relative time held in a 16-bit integer encoding of half seconds.
const TIME: &str = r#"<RelativeTimeParameterType name="T">
      <Encoding scale="0.5">
        <IntegerDataEncoding sizeInBits="16"/>
      </Encoding>
    </RelativeTimeParameterType>"#;

/// An integer type without a calibrator, whose raw value is its value.
const PLAIN: &str = r#"<IntegerParameterType name="T">
      <IntegerDataEncoding sizeInBits="8"/>
    </IntegerParameterType>"#;

/// Makes the mission [`typed`] builds, whose container P holds X, of type
/// T, read with `calibrator-inverse:invert`.
///
/// # Arguments
///
/// * `t` - Type T's XML.
///
/// # Returns
///
/// The mission, P and X.
fn mission(t: &str) -> (Mission, tcsxtce_parse::dynxtce::NodeId, SlotId) {
    // The tests pack X from its engineering value, through its calibrator
    // inverted (undefined 158).
    let m = runtime(&typed(t, "T"), "calibrator-inverse:invert");
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let x = m.parameter(m.top(), "/Sat/X").unwrap();
    (m, p, x)
}

#[test]
fn a_set_calibrated_value_has_no_raw_value_until_unpacked() {
    let (m, p, x) = mission(CALIBRATED);
    let mut store = m.store();
    assert_eq!(store.get_raw(x), RawValue::Unset);
    store.set(x, Datum::Float(7.0)).unwrap();
    // Not the engineering value, 7.0, as tcs-xtce 0.8.2 and earlier gave.
    assert_eq!(store.get_raw(x), RawValue::NotYetEncoded);
    assert_eq!(store.get_raw(x).value(), None);
    // Packing still encodes it: (7 - 1) / 2 = 3.
    let mut out = Buffer::with_capacity(8);
    let bytes = m.pack(p, &store, &mut out).unwrap().to_vec();
    assert_eq!(bytes, vec![3]);
    let mut scratch = m.scratch();
    m.unpack(p, &bytes, &mut scratch).unwrap();
    store.commit(&scratch).unwrap();
    assert_eq!(store.get_raw(x), RawValue::Value(Datum::Int(3)));
}

#[test]
fn a_set_time_has_no_raw_value_until_unpacked() {
    let (m, p, x) = mission(TIME);
    let mut store = m.store();
    store.set(x, Datum::Time(4.0)).unwrap();
    // Not its seconds, 4.0.
    assert_eq!(store.get_raw(x), RawValue::NotYetEncoded);
    let mut out = Buffer::with_capacity(8);
    let bytes = m.pack(p, &store, &mut out).unwrap().to_vec();
    let mut scratch = m.scratch();
    m.unpack(p, &bytes, &mut scratch).unwrap();
    store.commit(&scratch).unwrap();
    assert_eq!(store.get_raw(x), RawValue::Value(Datum::Int(8)));
}

#[test]
fn a_raw_value_set_is_given_and_clearing_unsets_it() {
    let (m, _, x) = mission(CALIBRATED);
    let mut store = m.store();
    store.set(x, Datum::Float(7.0)).unwrap();
    store.set_raw(x, Datum::Int(3)).unwrap();
    assert_eq!(store.get_raw(x), RawValue::Value(Datum::Int(3)));
    // Setting the engineering value again takes the raw value away.
    store.set(x, Datum::Float(9.0)).unwrap();
    assert_eq!(store.get_raw(x), RawValue::NotYetEncoded);
    store.clear(x);
    assert_eq!(store.get_raw(x), RawValue::Unset);
}

#[test]
fn an_uncalibrated_value_set_is_its_raw_value() {
    let (m, _, x) = mission(PLAIN);
    let mut store = m.store();
    store.set(x, Datum::Int(5)).unwrap();
    assert_eq!(store.get_raw(x), RawValue::Value(Datum::Int(5)));
}

#[test]
fn a_field_without_a_raw_value_says_so() {
    let (m, p, x) = mission(CALIBRATED);
    let mut store = m.store();
    store.set(x, Datum::Float(7.0)).unwrap();
    let e = m.get_field(&store, p, "X", Form::Raw).unwrap_err();
    assert!(matches!(e, ValueError::NotYetEncoded { .. }), "{e:?}");
    let text = e.to_string();
    assert!(
        text.starts_with("X of /Sat/P has no raw value yet"),
        "{text}"
    );
    let mut s = String::new();
    let e = m
        .get_field_text(&store, p, "X", Form::Raw, &mut s)
        .unwrap_err();
    assert!(matches!(e, ValueError::NotYetEncoded { .. }), "{e:?}");
    // The engineering value is still there.
    let got = m.get_field(&store, p, "X", Form::Engineering).unwrap();
    assert_eq!(got, Some(Datum::Float(7.0)));
}

#[test]
fn an_initial_calibrated_value_has_no_raw_value() {
    let t = CALIBRATED.replace(r#"name="T""#, r#"name="T" initialValue="7""#);
    let (m, _, x) = mission(&t);
    let store = m.store();
    assert_eq!(store.get(x), Some(Datum::Float(7.0)));
    assert_eq!(store.get_raw(x), RawValue::NotYetEncoded);
}
