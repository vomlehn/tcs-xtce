//! Tests that an XTCE 1.2 document its schema refuses is refused by
//! `tcs_xtce::older::read`, as the `tcs-xtce` command reads one, at the
//! line and column of the place refused: libxml2 gives a schema error a
//! line alone, and the column is found from the node it names, as for an
//! XTCE 1.3 document (it was given as column 1 for XTCE 1.2).

use std::path::Path;
use tcsxtce_parse::resolve::Resolutions;

/// An XTCE 1.2 document of one parameter type, with an attribute its
/// schema doesn't allow at column 56 of line 6.
const V12: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<xtce:SpaceSystem xmlns:xtce="http://www.omg.org/spec/XTCE/20180204"
    name="Demo">
 <xtce:TelemetryMetaData>
  <xtce:ParameterTypeSet>
   <xtce:IntegerParameterType name="U8" signed="false" bogus="1">
    <xtce:IntegerDataEncoding sizeInBits="8"/>
   </xtce:IntegerParameterType>
  </xtce:ParameterTypeSet>
 </xtce:TelemetryMetaData>
</xtce:SpaceSystem>
"#;

#[test]
fn an_xtce_1_2_schema_refusal_names_its_line_and_column() {
    let e = match tcs_xtce::older::read(
        V12.as_bytes(),
        Path::new("d.xtce"),
        &Resolutions::default(),
        false,
    ) {
        Err(e) => e,
        Ok(_) => panic!("read, though its schema refuses it"),
    };
    assert!(e.contains("isn't valid against the XTCE 1.2 schema"), "{e}");
    assert!(
        e.contains(
            "\n  6:56: <xtce:IntegerParameterType> has an attribute bogus"
        ),
        "{e}"
    );
}
