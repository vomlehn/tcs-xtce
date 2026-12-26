//! Tests that the run-time codec's NotInvertible message names the value
//! whose calibrator can't be inverted. The message has the name in its
//! text, so the codec gives it the value's own name; before, it gave the
//! runtime's placeholder, "field", after the name, as in "S: the
//! calibrator of field cannot be inverted".

mod xtce;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::numbered;
use tcsxtce_parse::dynxtce::{Datum, Mission, Resolutions, RunError};
use xtce::{mission, TCSXTCE_0};

/// Builds telemetry whose container P holds S, one byte calibrated by
/// x squared, which tcs-xtce doesn't invert.
///
/// # Returns
///
/// The XTCE document.
fn doc() -> String {
    mission(
        r#"<ParameterTypeSet><FloatParameterType name="Sq">
        <IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
        <PolynomialCalibrator><Term coefficient="1" exponent="2"/>
        </PolynomialCalibrator></DefaultCalibrator></IntegerDataEncoding>
        </FloatParameterType></ParameterTypeSet>
        <ParameterSet><Parameter name="S" parameterTypeRef="Sq"/>
        </ParameterSet><ContainerSet><SequenceContainer name="P">
        <EntryList><ParameterRefEntry parameterRef="S"/></EntryList>
        </SequenceContainer></ContainerSet>"#,
        "",
    )
}

#[test]
fn not_invertible_names_the_value() {
    let r = Resolutions::parse([TCSXTCE_0]).unwrap();
    let m = Mission::read_from_with(numbered([doc().as_bytes()]), &r).unwrap();
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut store = m.store();
    store
        .set(m.parameter(m.top(), "/Sat/S").unwrap(), Datum::Float(4.0))
        .unwrap();
    let mut out = Buffer::with_capacity(8);
    let e = m.pack(p, &store, &mut out).unwrap_err();
    let RunError::Packet(c) = &e else {
        panic!("not a packet error: {e}");
    };
    assert_eq!(c.error.kind(), "NotInvertible");
    let got = m.describe(&e);
    assert!(
        got.starts_with("the engineering value of S can't be packed"),
        "{got}"
    );
    assert!(!got.contains("field"), "{got}");
}
