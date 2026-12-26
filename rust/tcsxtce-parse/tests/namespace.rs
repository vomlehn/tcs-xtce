//! Tests of the namespace check: elements outside XTCE 1.3's namespace
//! are refused unless `--match-implementation element-namespace:yamcs`
//! reads them by their names alone, as Yamcs does.

use tcsxtce_parse::dynxtce::numbered;
use tcsxtce_parse::dynxtce::{Mission, Resolutions};
use tcsxtce_parse::setting::{Mention, Role, Setting, Spelling};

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
/// * `matched` - A `--match-implementation` value, or None for none.
///
/// # Returns
///
/// Nothing, if it is read.
///
/// # Errors
///
/// What reading it says is wrong, naming settings as the tcs-xtce
/// program's options.
fn read(text: &str, matched: Option<&str>) -> Result<(), String> {
    let mut r = Resolutions::default();
    if let Some(m) = matched {
        r.match_implementations([m]).unwrap();
    }
    Mission::read_from_with(numbered([text.as_bytes()]), &r)
        .map(|_| ())
        .map_err(|e| e.render(Spelling::CommandLine))
}

#[test]
fn xtce_1_3_is_read() {
    assert_eq!(
        read(&doc(&format!(r#"xmlns="{NS13}" name="S""#), ""), None),
        Ok(())
    );
    // A prefix bound to it is the same namespace.
    let prefixed = doc(&format!(r#"xmlns:x="{NS13}" name="S""#), "x:");
    assert_eq!(read(&prefixed, None), Ok(()));
}

#[test]
fn no_namespace_is_refused() {
    let e = read(&doc(r#"name="S""#, ""), None).unwrap_err();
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
        read(&doc(r#"name="S""#, ""), Some("element-namespace:yamcs")),
        Ok(())
    );
}

#[test]
fn xtce_1_2_names_its_version_and_the_tools_that_read_it() {
    let ns = "http://www.omg.org/spec/XTCE/20180204";
    let text = doc(&format!(r#"xmlns="{ns}" name="S""#), "");
    let e = read(&text, None).unwrap_err();
    assert!(e.contains("in XTCE 1.2's namespace"), "{e}");
    assert!(e.contains("this library reads XTCE 1.3 alone"), "{e}");
    assert!(e.contains("tcs-xtce command"), "{e}");
    assert!(e.contains("tcs-xtcee convert FILE --to 1.3"), "{e}");
    assert_eq!(read(&text, Some("element-namespace:yamcs")), Ok(()));
    // The tree reader refuses it too.
    let e = tcsxtce_parse::Document::from_bytes(text.as_bytes())
        .unwrap_err()
        .to_string();
    assert!(e.contains("tcs-xtcee convert FILE --to 1.3"), "{e}");
}

#[test]
fn xtce_1_1_is_refused_as_a_version_not_read() {
    let ns = "http://www.omg.org/space/xtce";
    let text = doc(&format!(r#"xmlns="{ns}" name="S""#), "");
    let e = read(&text, None).unwrap_err();
    assert!(e.contains("in XTCE 1.1's namespace"), "{e}");
    assert!(e.contains("tcs-xtce reads XTCE 1.2 and 1.3 only"), "{e}");
    assert!(!e.contains("tcs-xtcee convert"), "{e}");
    // Yamcs reads elements by their names alone, whatever the namespace.
    assert_eq!(read(&text, Some("element-namespace:yamcs")), Ok(()));
    let e = tcsxtce_parse::Document::from_bytes(text.as_bytes())
        .unwrap_err()
        .to_string();
    assert!(e.contains("tcs-xtce reads XTCE 1.2 and 1.3 only"), "{e}");
}

#[test]
fn a_foreign_element_inside_is_named_where_it_is() {
    // The root is in XTCE 1.3's namespace, but a child declares another.
    let text = doc(&format!(r#"xmlns="{NS13}" name="S""#), "").replace(
        "<TelemetryMetaData>",
        r#"<TelemetryMetaData xmlns="urn:other">"#,
    );
    let e = read(&text, None).unwrap_err();
    assert!(
        e.contains(
            "document 1: 2:1: <TelemetryMetaData> is in the namespace \
             urn:other"
        ),
        "{e}"
    );
}

#[test]
fn a_library_caller_is_told_of_the_library_setting() {
    let text = doc(r#"name="S""#, "");
    let e = Mission::read_from_with(
        numbered([text.as_bytes()]),
        &Resolutions::default(),
    )
    .unwrap_err();
    // What the library says names its own setting, which a program using
    // it can give, and not the tcs-xtce program's option.
    let lib = e.to_string();
    let want =
        r#"Resolutions::match_implementations(["element-namespace:yamcs"])"#;
    assert!(lib.contains(want), "{lib}");
    assert!(!lib.contains("--match-implementation"), "{lib}");
    assert!(e.issues()[0].message_as(Spelling::Library).contains(want));
    // The setting is there as a value too, which needs no text.
    let got: Vec<Mention> = e.issues()[0].settings().collect();
    assert_eq!(
        got,
        [Mention {
            role: Role::Relaxes,
            setting: Setting::MatchImplementation {
                departure: Some("element-namespace"),
                implementation: Some("yamcs"),
            },
        }]
    );
    // Each front end has its own words for it.
    for (spelling, want) in [
        (
            Spelling::CommandLine,
            "--match-implementation element-namespace:yamcs",
        ),
        (
            Spelling::C,
            r#"the matched argument "element-namespace:yamcs""#,
        ),
        (
            Spelling::Python,
            r#"match_implementation=["element-namespace:yamcs"]"#,
        ),
    ] {
        let text = e.render(spelling);
        assert!(text.contains(want), "{spelling:?}: {text}");
        assert_eq!(got[0].setting.spell(spelling), want);
    }
}
