//! Tests of finding what XTCE says a mission's data does, beside how it
//! is laid out, and of a build without the `behaviour` feature refusing
//! it unless `--allow-behaviour` allows it.

use tcsxtce_parse::behaviour::{find, Allowed, Kind, ELEMENTS, KINDS};
use tcsxtce_parse::dynxtce::{Mission, Options, Resolutions};

/// A mission with a calibrator on line 8, an alarm on line 14 whose
/// CustomAlarm holds an InputAlgorithm, and an AlgorithmSet on line 31.
const DOC: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214" name="B">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="T" signed="false">
        <UnitSet/>
        <IntegerDataEncoding sizeInBits="8" encoding="unsigned">
          <DefaultCalibrator>
            <PolynomialCalibrator>
              <Term coefficient="1" exponent="1"/>
            </PolynomialCalibrator>
          </DefaultCalibrator>
        </IntegerDataEncoding>
        <DefaultAlarm>
          <CustomAlarm>
            <InputAlgorithm name="Check"/>
          </CustomAlarm>
        </DefaultAlarm>
      </IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="P" parameterTypeRef="T"/>
    </ParameterSet>
    <ContainerSet>
      <SequenceContainer name="C">
        <EntryList>
          <ParameterRefEntry parameterRef="P"/>
        </EntryList>
      </SequenceContainer>
    </ContainerSet>
    <AlgorithmSet>
      <CustomAlgorithm name="Check"/>
    </AlgorithmSet>
  </TelemetryMetaData>
</SpaceSystem>
"#;

/// Gives the line, from 1, of a byte offset into [`DOC`].
///
/// # Arguments
///
/// * `offset` - The offset.
///
/// # Returns
///
/// The line.
fn line_of(offset: usize) -> usize {
    DOC[..offset].matches('\n').count() + 1
}

#[test]
fn find_gives_each_outermost_element_holding_behaviour_in_order() {
    let found: Vec<(&str, Kind, usize)> = find(DOC.as_bytes())
        .into_iter()
        .map(|f| (f.name(), f.kind(), line_of(f.offset)))
        .collect();
    // The InputAlgorithm inside the DefaultAlarm, and the CustomAlgorithm
    // inside the AlgorithmSet, are left out.
    assert_eq!(
        found,
        vec![
            ("DefaultCalibrator", Kind::Calibrators, 8),
            ("DefaultAlarm", Kind::Alarms, 14),
            ("AlgorithmSet", Kind::Algorithms, 31),
        ]
    );
}

#[test]
fn find_gives_nothing_for_text_that_is_not_xml() {
    assert!(find(b"not XML <DefaultAlarm>").is_empty());
}

#[test]
fn the_tables_are_in_alphabetical_order() {
    let kinds: Vec<&str> = KINDS.iter().map(|k| k.0).collect();
    let mut sorted = kinds.clone();
    sorted.sort_unstable();
    assert_eq!(kinds, sorted);
    let elements: Vec<&str> = ELEMENTS.iter().map(|e| e.0).collect();
    let mut sorted = elements.clone();
    sorted.sort_unstable();
    assert_eq!(elements, sorted);
}

#[test]
fn allowed_parses_kinds_and_all() {
    let a = Allowed::parse(["alarms,verifiers", "calibrators"]).unwrap();
    assert!(a.allows(Kind::Alarms));
    assert!(a.allows(Kind::Calibrators));
    assert!(a.allows(Kind::Verifiers));
    assert!(!a.allows(Kind::Algorithms));
    assert_eq!(Allowed::parse(["all"]).unwrap(), Allowed::ALL);
    assert_eq!(Allowed::parse([]).unwrap(), Allowed::NONE);
    assert_eq!(Allowed::default(), Allowed::NONE);
}

#[test]
fn allowed_refuses_an_unknown_kind_naming_the_kinds() {
    let e = Allowed::parse(["alarm"]).unwrap_err().to_string();
    assert!(
        e.contains("--allow-behaviour: 'alarm' is not a kind"),
        "{e}"
    );
    assert!(
        e.contains("alarms, algorithms, calibrators, verifiers"),
        "{e}"
    );
}

#[test]
fn allowed_refuses_an_empty_item_or_stray_space() {
    for bad in ["", "alarms,", "alarms, verifiers", " all"] {
        assert!(Allowed::parse([bad]).is_err(), "{bad:?}");
    }
}

/// Reads [`DOC`], allowing some kinds of behaviour.
///
/// # Arguments
///
/// * `allowed` - The `--allow-behaviour` values.
///
/// # Returns
///
/// The mission.
///
/// # Errors
///
/// As [`Mission::read_from_opts`]'s: in a build without the behaviour
/// feature, Unsupported for each kind of behaviour not allowed.
fn read(allowed: &[&str]) -> Result<Mission, tcsxtce_parse::dynxtce::Error> {
    let opts = Options {
        allow_behaviour: Allowed::parse(allowed.iter().copied()).unwrap(),
        // The integer type's calibrated value is rounded.
        resolve: Resolutions::parse(["calibrated-rounding:half-up"]).unwrap(),
        ..Options::default()
    };
    Mission::read_from_opts([("b.xtce", DOC.as_bytes())], &opts)
}

#[cfg(feature = "behaviour")]
#[test]
fn a_build_with_behaviour_reads_it_whatever_is_allowed() {
    // The algorithm has no implementation, which reading allows.
    if let Err(e) = read(&[]) {
        panic!("{e}");
    }
}

#[cfg(not(feature = "behaviour"))]
#[test]
fn a_build_without_behaviour_refuses_each_kind_not_allowed_naming_where() {
    let e = read(&["alarms"]).unwrap_err();
    let got: Vec<(String, usize, usize)> = e
        .issues()
        .iter()
        .map(|i| {
            let at = i.location.as_ref().expect("a location");
            let p = at.position.expect("a line and column");
            (format!("{}: {}", at.name, i.message), p.line, p.column)
        })
        .collect();
    assert_eq!(got.len(), 2, "{got:?}");
    assert!(got[0]
        .0
        .starts_with("b.xtce: <DefaultCalibrator> holds calibrators"));
    assert_eq!((got[0].1, got[0].2), (8, 11));
    assert!(got[0].0.contains("--allow-behaviour calibrators (or all)"));
    assert!(got[1]
        .0
        .starts_with("b.xtce: <AlgorithmSet> holds algorithms"));
    assert_eq!((got[1].1, got[1].2), (31, 5));
}

#[cfg(not(feature = "behaviour"))]
#[test]
fn a_build_without_behaviour_reads_it_with_every_kind_allowed() {
    assert!(read(&["all"]).is_ok());
    assert!(read(&["alarms,algorithms", "calibrators"]).is_ok());
}
