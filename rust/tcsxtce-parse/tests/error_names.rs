//! Tests that the run-time codec's error messages name the item as the
//! document does, and never say the runtime's placeholder, "field", in
//! its place, as they did before: "T: packet too short for field" and
//! "S: value of field is outside its valid range".

mod xtce;

use tcsxtce_parse::dynxtce::numbered;
use tcsxtce_parse::dynxtce::{Mission, Resolutions};
use xtce::{command, mission, TCSXTCE_0};

/// Builds the command C, whose argument S is an unsigned byte that must
/// be 1 to 5, followed by T, a 16-bit unsigned integer.
///
/// # Returns
///
/// The XTCE document.
fn doc() -> String {
    let c = command(
        "C",
        r#"<Argument name="S" argumentTypeRef="U8"/>
        <Argument name="T" argumentTypeRef="U16"/>"#,
        r#"<ArgumentRefEntry argumentRef="S"/>
        <ArgumentRefEntry argumentRef="T"/>"#,
    );
    mission(
        "",
        &format!(
            r#"<ArgumentTypeSet><IntegerArgumentType name="U8"
            signed="false"><IntegerDataEncoding sizeInBits="8"/>
            <ValidRangeSet><ValidRange minInclusive="1" maxInclusive="5"/>
            </ValidRangeSet></IntegerArgumentType>
            <IntegerArgumentType name="U16" signed="false">
            <IntegerDataEncoding sizeInBits="16"/></IntegerArgumentType>
            </ArgumentTypeSet><MetaCommandSet>{c}</MetaCommandSet>"#
        ),
    )
}

/// Reads the mission the document makes.
///
/// # Returns
///
/// The mission.
fn read() -> Mission {
    let r = Resolutions::parse([TCSXTCE_0]).unwrap();
    Mission::read_from_with(numbered([doc().as_bytes()]), &r).unwrap()
}

/// Decodes the command with the bytes given.
///
/// # Arguments
///
/// * `data` - The command's bytes.
///
/// # Returns
///
/// What the run-time codec says is wrong with them.
fn refused(data: &[u8]) -> String {
    let m = read();
    let c = m.meta_command(m.top(), "/Sat/C").unwrap();
    let mut scratch = m.scratch();
    let e = m.unpack(c, data, &mut scratch).unwrap_err();
    m.describe(&e)
}

#[test]
fn too_short_packet_names_the_value() {
    assert_eq!(refused(&[1, 2]), "packet too short for T");
}

#[test]
fn out_of_range_value_names_the_value() {
    let got = refused(&[9, 0, 1]);
    assert!(got.starts_with("value of S is outside"), "{got}");
    assert!(!got.contains("field"), "{got}");
}
