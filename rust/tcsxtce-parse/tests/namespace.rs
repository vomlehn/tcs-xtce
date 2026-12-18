//! Tests of the namespace check: elements outside XTCE 1.3's namespace
//! are refused unless `--match-implementation element-namespace:yamcs`
//! reads them by their names alone, as Yamcs does.

use tcsxtce_parse::dynxtce::numbered;
use tcsxtce_parse::dynxtce::{Mission, Resolutions};

/// XTCE 1.3's namespace.
const NS13: &str = "http://www.omg.org/spec/XTCE/20250214";

/// Makes a document with one parameter type, its root SpaceSystem's
/// start tag as given.
///
/// # Arguments
///
/// * `root` - The attributes of the root SpaceSystem, its name included.
/// * `pre`  - The prefix of every element, with its colon, or "".
///
/// # Returns
///
/// The document.
fn doc(root: &str, pre: &str) -> String {
    format!(
        "<{pre}SpaceSystem {root}>\n<{pre}TelemetryMetaData>\
         <{pre}ParameterTypeSet><{pre}IntegerParameterType name=\"U8\">\
         <{pre}IntegerDataEncoding sizeInBits=\"8\"/>\
         </{pre}IntegerParameterType></{pre}ParameterTypeSet>\
         </{pre}TelemetryMetaData></{pre}SpaceSystem>"
    )
}

/// Reads a document, copying the departures `matched` names.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `matched` - A `--match-implementation` value, or "".
///
/// # Returns
///
/// Nothing, if it is read.
///
/// # Errors
///
/// What reading it says is wrong.
fn read(text: &str, matched: &str) -> Result<(), String> {
    let mut r = Resolutions::default();
    r.match_implementations([matched]).unwrap();
    Mission::read_from_with(numbered([text.as_bytes()]), &r)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[test]
fn xtce_1_3_is_read() {
    assert_eq!(
        read(&doc(&format!(r#"xmlns="{NS13}" name="S""#), ""), ""),
        Ok(())
    );
    // A prefix bound to it is the same namespace.
    let prefixed = doc(&format!(r#"xmlns:x="{NS13}" name="S""#), "x:");
    assert_eq!(read(&prefixed, ""), Ok(()));
}

#[test]
fn no_namespace_is_refused() {
    let e = read(&doc(r#"name="S""#, ""), "").unwrap_err();
    assert!(
        e.contains("document 1: 1:1: <SpaceSystem> is in no namespace"),
        "{e}"
    );
    assert!(e.contains(&format!(r#"xmlns="{NS13}""#)), "{e}");
    assert!(
        e.contains("--match-implementation element-namespace:yamcs"),
        "{e}"
    );
    assert_eq!(
        read(&doc(r#"name="S""#, ""), "element-namespace:yamcs"),
        Ok(())
    );
}

#[test]
fn earlier_xtce_names_its_version_and_the_tools_that_read_it() {
    for (ns, v) in [
        ("http://www.omg.org/space/xtce", "1.1"),
        ("http://www.omg.org/spec/XTCE/20180204", "1.2"),
    ] {
        let text = doc(&format!(r#"xmlns="{ns}" name="S""#), "");
        let e = read(&text, "").unwrap_err();
        assert!(e.contains(&format!("in XTCE {v}'s namespace")), "{e}");
        assert!(e.contains("this library reads XTCE 1.3 alone"), "{e}");
        assert!(e.contains("tcs-xtce command"), "{e}");
        assert!(e.contains("tcs-xtcee convert FILE --to 1.3"), "{e}");
        assert_eq!(read(&text, "element-namespace:yamcs"), Ok(()));
        // The tree reader refuses it too.
        let e = tcsxtce_parse::Document::from_bytes(text.as_bytes())
            .unwrap_err()
            .to_string();
        assert!(e.contains("tcs-xtcee convert FILE --to 1.3"), "{e}");
    }
}

#[test]
fn a_foreign_element_inside_is_named_where_it_is() {
    // The root is in XTCE 1.3's namespace, but a child declares another.
    let text = doc(&format!(r#"xmlns="{NS13}" name="S""#), "").replace(
        "<TelemetryMetaData>",
        r#"<TelemetryMetaData xmlns="urn:other">"#,
    );
    let e = read(&text, "").unwrap_err();
    assert!(
        e.contains(
            "document 1: 2:1: <TelemetryMetaData> is in the namespace \
             urn:other"
        ),
        "{e}"
    );
}
