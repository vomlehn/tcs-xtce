//! A float type in an integer encoding without a calibrator: its raw
//! value is the integer the encoding holds (XTCE 1.3 schema,
//! IntegerDataEncoding's annotation; 660.1-G-2 4.3.2.4.6.5, a "raw
//! count"), whether a packet was unpacked or the value was set, and a
//! value the encoding can't hold is refused when it is set.

mod xtce;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{Datum, Mission, SetError};
use xtce::{runtime, typed};

/// A mission whose container P holds X, a float type in an 8-bit integer
/// encoding.
///
/// # Arguments
///
/// * `encoding` - The IntegerDataEncoding's `encoding` attribute.
///
/// # Returns
///
/// The mission.
fn mission(encoding: &str) -> Mission {
    runtime(
        &typed(
            &format!(
                r#"<FloatParameterType name="F">
                     <IntegerDataEncoding sizeInBits="8"
                         encoding="{encoding}"/>
                   </FloatParameterType>"#
            ),
            "F",
        ),
        "",
    )
}

/// Packs container P from X's engineering value.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `x` - X's value.
///
/// # Returns
///
/// X's raw value as Debug text, and the packet.
fn set_and_pack(m: &Mission, x: f64) -> (String, Vec<u8>) {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let slot = m.parameter(m.top(), "/Sat/X").unwrap();
    let mut store = m.store();
    store.set(slot, Datum::Float(x)).unwrap();
    let raw = format!("{:?}", store.get_raw(slot).value());
    let mut out = Buffer::with_capacity(8);
    let bytes = m.pack(p, &store, &mut out).unwrap().to_vec();
    (raw, bytes)
}

#[test]
fn an_unpacked_raw_value_is_the_integer() {
    let m = mission("unsigned");
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let x = m.parameter(m.top(), "/Sat/X").unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, &[42], &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    assert_eq!(store.get_raw(x).value(), Some(Datum::Int(42)));
    assert_eq!(store.get(x), Some(Datum::Float(42.0)));
}

#[test]
fn a_set_value_has_the_integer_as_its_raw_value() {
    let m = mission("unsigned");
    assert_eq!(set_and_pack(&m, 42.0), ("Some(Int(42))".into(), vec![42]));
    // Rounded as packing rounds it: the raw value is what is sent.
    let (raw, bytes) = set_and_pack(&m, 42.75);
    assert_eq!(raw, format!("Some(Int({}))", bytes[0]));
    let m = mission("twosComplement");
    assert_eq!(set_and_pack(&m, -3.0), ("Some(Int(-3))".into(), vec![0xfd]));
}

#[test]
fn a_value_the_encoding_cant_hold_is_refused_when_set() {
    let m = mission("unsigned");
    let x = m.parameter(m.top(), "/Sat/X").unwrap();
    let mut store = m.store();
    // Rounded as packing rounds it, towards zero without a calibrator:
    // the integer is the one named.
    for (v, says) in [
        (256.5, "256 is more than its encoding holds"),
        (
            -1.0,
            "-1 is negative, but its encoding holds no negative values",
        ),
    ] {
        let e = store.set(x, Datum::Float(v)).unwrap_err();
        assert!(matches!(e, SetError::Range { .. }), "{v}: {e:?}");
        let text = e.to_string();
        assert!(text.starts_with(says), "{v}: {text}");
        assert!(text.contains("holds 0 to 255"), "{v}: {text}");
        assert_eq!(store.get(x), None, "{v}");
    }
    let e = store.set(x, Datum::Float(f64::NAN)).unwrap_err();
    assert!(matches!(e, SetError::Encode(_)), "{e:?}");
    // 255.5 rounds to 255, which it holds.
    store.set(x, Datum::Float(255.5)).unwrap();
    assert_eq!(store.get_raw(x).value(), Some(Datum::Int(255)));
}
