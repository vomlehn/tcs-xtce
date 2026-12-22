//! Tests of finding what XTCE says a mission's data does, beside how it
//! is laid out, and of a build without the `behaviour` feature refusing
//! it unless `--allow-behaviour` allows it.

use tcsxtce_parse::behaviour::{find, Allowed, Kind, ELEMENTS, KINDS};
use tcsxtce_parse::dynxtce::{Mission, Options, Resolutions};
use tcsxtce_parse::setting::{Setting, Spelling};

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
    let err = Allowed::parse(["alarm"]).unwrap_err();
    let e = err.to_string();
    assert!(
        e.contains("Options::allow_behaviour: 'alarm' is not a kind"),
        "{e}"
    );
    let cli = err.render(Spelling::CommandLine);
    assert!(
        cli.contains("--allow-behaviour: 'alarm' is not a kind"),
        "{cli}"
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
        // The integer type's calibrated value is rounded, and its CustomAlarm's
        // algorithm returns the level (undefined 42).
        resolve: Resolutions::parse([
            "calibrated-rounding:half-up",
            "custom-alarm-level:hook-level",
        ])
        .unwrap(),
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
    use tcsxtce_parse::setting::{Mention, Role};

    let e = read(&["alarms"]).unwrap_err();
    let got: Vec<(String, usize, usize)> = e
        .issues()
        .iter()
        .map(|i| {
            let at = i.location.as_ref().expect("a location");
            let p = at.position.expect("a line and column");
            let m = i.message_as(Spelling::Library);
            (format!("{}: {m}", at.name), p.line, p.column)
        })
        .collect();
    assert_eq!(got.len(), 2, "{got:?}");
    assert!(got[0]
        .0
        .starts_with("b.xtce: <DefaultCalibrator> holds calibrators"));
    assert_eq!((got[0].1, got[0].2), (8, 11));
    // A program using the library is told of the library's setting, not
    // of the command line's option, which it doesn't have.
    assert!(
        got[0].0.contains(
            "Give Options::allow_behaviour = \
             Allowed::parse([\"calibrators\"]) (or all)"
        ),
        "{}",
        got[0].0
    );
    assert!(!got[0].0.contains("--allow-behaviour"), "{}", got[0].0);
    // The setting that relaxes it is there as a value, too.
    let relaxes: Vec<Mention> = e.issues()[0].settings().collect();
    assert_eq!(
        relaxes,
        [Mention {
            role: Role::Relaxes,
            setting: Setting::AllowBehaviour {
                kind: Some(Kind::Calibrators)
            },
        }]
    );
    // The tcs-xtce program names its option.
    assert!(e
        .render(Spelling::CommandLine)
        .contains("Give --allow-behaviour calibrators (or all)"));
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

#[test]
fn a_refusal_names_the_setting_in_the_callers_terms() {
    let f = find(DOC.as_bytes())[0];
    assert_eq!(f.kind(), Kind::Calibrators);
    assert_eq!(
        f.relaxed_by(),
        Setting::AllowBehaviour {
            kind: Some(Kind::Calibrators)
        }
    );
    let lib = f.refusal();
    assert!(
        lib.contains(
            "Give Options::allow_behaviour = \
             Allowed::parse([\"calibrators\"]) (or all)"
        ),
        "{lib}"
    );
    assert!(!lib.contains("--allow-behaviour"), "{lib}");
    let cli = f.refusal_as(Spelling::CommandLine);
    assert!(
        cli.contains("Give --allow-behaviour calibrators (or all)"),
        "{cli}"
    );
}
