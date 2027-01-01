//! Tests of where an absolute path starts, which XTCE leaves open
//! (undefined 101): refused by default (`--resolve-open
//! absolute-path:reject`) wherever it names something; under
//! `root-named`, tcs-xtce 0's reading, its first name is a root's; under
//! `root-implied`, a SpaceSystem's within the root of the reference's own
//! document.

mod xtce;

use tcsxtce_parse::model::{Error, Mission};
use tcsxtce_parse::setting::Spelling;
use xtce::{node, try_compile_with, Options, NS};

/// The reading that takes the first name as a root's.
const NAMED: &str = "absolute-path:root-named";

/// The reading that takes `/` as the root of the reference's document.
const IMPLIED: &str = "absolute-path:root-implied";

/// The default reading, which refuses an absolute path that names
/// something.
const REJECT: &str = "absolute-path:reject";

/// Builds a document whose root Sat holds SpaceSystem Bus, with an 8-bit
/// V, and SpaceSystem Sat, named as the root is, holding a Bus with a
/// 16-bit V; the root's container P holds one entry.
///
/// # Arguments
///
/// * `entry` - The parameter reference of P's entry.
///
/// # Returns
///
/// The XTCE document.
fn sat(entry: &str) -> String {
    format!(
        r#"<SpaceSystem xmlns="{NS}" name="Sat">
          <TelemetryMetaData><ParameterTypeSet>
            <IntegerParameterType name="U8" signed="false">
              <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
            <IntegerParameterType name="U16" signed="false">
              <IntegerDataEncoding sizeInBits="16"/></IntegerParameterType>
          </ParameterTypeSet>
          <ContainerSet><SequenceContainer name="P"><EntryList>
            <ParameterRefEntry parameterRef="{entry}"/>
          </EntryList></SequenceContainer></ContainerSet>
          </TelemetryMetaData>
          <SpaceSystem name="Bus"><TelemetryMetaData><ParameterSet>
            <Parameter name="V" parameterTypeRef="../U8"/>
          </ParameterSet></TelemetryMetaData></SpaceSystem>
          <SpaceSystem name="Sat"><SpaceSystem name="Bus">
            <TelemetryMetaData><ParameterSet>
              <Parameter name="V" parameterTypeRef="../../U16"/>
            </ParameterSet></TelemetryMetaData>
          </SpaceSystem></SpaceSystem>
        </SpaceSystem>"#
    )
}

/// Builds a second document, whose root Other has a container Q holding
/// one entry.
///
/// # Arguments
///
/// * `entry` - The parameter reference of Q's entry.
///
/// # Returns
///
/// The XTCE document.
fn other(entry: &str) -> String {
    format!(
        r#"<SpaceSystem xmlns="{NS}" name="Other">
          <TelemetryMetaData><ContainerSet>
            <SequenceContainer name="Q"><EntryList>
              <ParameterRefEntry parameterRef="{entry}"/>
            </EntryList></SequenceContainer>
          </ContainerSet></TelemetryMetaData>
        </SpaceSystem>"#
    )
}

/// Compiles documents with `--resolve-open` values on top of tcs-xtce 0's
/// defaults, as the tests start from.
///
/// # Arguments
///
/// * `texts`   - The documents.
/// * `resolve` - The values.
///
/// # Returns
///
/// The mission, or why it was refused.
///
/// # Errors
///
/// What the parser says is wrong.
fn read(texts: &[&str], resolve: &[&'static str]) -> Result<Mission, Error> {
    let opts = Options {
        resolve: resolve.to_vec(),
        ..Options::default()
    };
    try_compile_with(texts, &opts)
}

/// Gives the qualified name of the parameter a container's only field
/// holds.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `name` - The container's name.
///
/// # Returns
///
/// The parameter's qualified name.
fn field_key(m: &Mission, name: &str) -> String {
    let n = node(m, name);
    assert_eq!(n.fields.len(), 1, "{name}");
    n.fields[0].1.get(&m.recs).key.clone()
}

#[test]
fn root_named_takes_the_first_name_as_a_root_s() {
    let m = read(&[&sat("/Sat/Bus/V")], &[NAMED]).unwrap();
    assert_eq!(field_key(&m, "P"), "/Sat/Bus/V");
    assert_eq!(node(&m, "P").max_bytes, 1);
}

#[test]
fn root_implied_starts_within_the_root_of_the_reference_s_document() {
    let m = read(&[&sat("/Sat/Bus/V")], &[IMPLIED]).unwrap();
    assert_eq!(field_key(&m, "P"), "/Sat/Sat/Bus/V");
    assert_eq!(node(&m, "P").max_bytes, 2);
    let m = read(&[&sat("/Bus/V")], &[IMPLIED]).unwrap();
    assert_eq!(field_key(&m, "P"), "/Sat/Bus/V");
}

#[test]
fn reject_refuses_an_absolute_path_that_names_something() {
    // Each names something under one reading only, or under both.
    for entry in ["/Sat/Bus/V", "/Bus/V", "/Sat/Sat/Bus/V"] {
        let got = match read(&[&sat(entry)], &[REJECT]) {
            Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
            other => panic!("{entry} not refused as unsupported: {other:?}"),
        };
        assert!(
            got.contains(&format!("reference '{entry}' in /Sat")),
            "{got}"
        );
        assert!(got.contains("undefined 101"), "{got}");
        assert!(got.contains("absolute-path:reject rejects it"), "{got}");
        assert!(got.contains("root-named, root-implied"), "{got}");
        assert!(got.contains(&format!("it is {entry}, read")), "{got}");
        assert!(got.contains(&format!("it is /Sat{entry}, and")), "{got}");
    }
    // So does the default of this version.
    let text = sat("/Sat/Bus/V");
    let got = try_compile_with(&[text.as_str()], &Options::current(""))
        .expect_err("refused")
        .render(Spelling::CommandLine);
    assert!(got.contains("absolute-path:reject rejects it"), "{got}");
}

#[test]
fn reject_leaves_a_path_that_names_nothing_unresolved() {
    // No validation rule of XTCE requires a parameter a reference names
    // to exist, so it is unsupported, not an issue.
    match read(&[&sat("/Sat/Nope/V")], &[REJECT]) {
        Err(Error::Unsupported(m)) => {
            let m = m.render(Spelling::CommandLine);
            assert!(m.contains("unresolved parameter reference"), "{m}");
        }
        other => panic!("not refused as unsupported: {other:?}"),
    }
}

#[test]
fn tcsxtce_0_takes_the_first_name_as_a_root_s() {
    for pin in ["absolute-path:tcsxtce-0", "all:tcsxtce-0"] {
        let text = sat("/Sat/Bus/V");
        let m = try_compile_with(&[text.as_str()], &Options::current(pin))
            .unwrap_or_else(|e| panic!("{pin}: {e}"));
        assert_eq!(field_key(&m, "P"), "/Sat/Bus/V", "{pin}");
    }
}

#[test]
fn another_document_is_named_by_root_named_or_a_relative_path() {
    let (one, two) = (sat("Bus/V"), other("/Sat/Bus/V"));
    let m = read(&[&one, &two], &[NAMED]).unwrap();
    assert_eq!(field_key(&m, "Q"), "/Sat/Bus/V");
    // Under root-implied /Sat is a SpaceSystem within Other.
    let got = read(&[&one, &two], &[IMPLIED]).expect_err("refused");
    assert!(
        got.render(Spelling::CommandLine)
            .contains("unresolved parameter reference '/Sat/Bus/V'"),
        "{got}"
    );
    // A relative path climbing above Other's root reaches Sat.
    let two = other("../Sat/Bus/V");
    let m = read(&[&one, &two], &[IMPLIED]).unwrap();
    assert_eq!(field_key(&m, "Q"), "/Sat/Bus/V");
}

#[test]
fn run_time_lookups_take_a_root_s_name_first_under_every_reading() {
    use tcsxtce_parse::dynxtce::{numbered, Mission as Run, Resolutions};
    let text = sat("Bus/V");
    for reading in ["", NAMED, IMPLIED, REJECT] {
        let r = Resolutions::parse(xtce::given([reading])).unwrap();
        let m = Run::read_from_with(numbered([text.as_bytes()]), &r).unwrap();
        let bus = m.space_system(m.top(), "Sat/Sat").unwrap();
        // From anywhere, /Sat/Bus/V is the root Sat's Bus's V.
        let v = m.parameter(m.top(), "Sat/Bus/V").unwrap();
        assert_eq!(m.parameter(bus, "/Sat/Bus/V").unwrap(), v, "{reading}");
        assert_ne!(m.parameter(bus, "/Sat/Sat/Bus/V").unwrap(), v, "{reading}");
    }
}
