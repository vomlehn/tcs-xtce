//! `Mission::units` gives the Units of a slot's type's UnitSet in
//! document order, with the defaults the XTCE schemas give a Unit's
//! attributes (power 1, factor "1", form calibrated) filled in, and the
//! UnitSet inherited from a base type where the type's own is absent or
//! empty.

use tcsxtce_parse::dynxtce::{numbered, Mission, Resolutions, Unit, UnitForm};

/// A mission whose parameters' types show each way a UnitSet is given:
/// with attributes left out, with all of them given, with several Units,
/// inherited, overridden and absent; and an aggregate whose member's type
/// has one. Each reads the same under every reading of `--resolve-open
/// base-type-merge`.
const DOC: &str = r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
    name="Demo">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="Plain">
        <UnitSet><Unit>m</Unit></UnitSet>
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType>
      <FloatParameterType name="Given">
        <UnitSet>
          <Unit power="-2" factor="1E3" description="per square metre"
              form="raw">m</Unit>
        </UnitSet>
        <FloatDataEncoding sizeInBits="32"/>
      </FloatParameterType>
      <FloatParameterType name="Accel">
        <UnitSet>
          <Unit>m</Unit>
          <Unit power="-2" form="uncalibrated">s</Unit>
          <Unit factor="0.5">kg</Unit>
        </UnitSet>
        <FloatDataEncoding sizeInBits="32"/>
      </FloatParameterType>
      <IntegerParameterType name="Base">
        <UnitSet><Unit>V</Unit></UnitSet>
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType>
      <IntegerParameterType name="NoSet" baseType="Base"/>
      <IntegerParameterType name="Override" baseType="Base">
        <UnitSet><Unit>A</Unit></UnitSet>
      </IntegerParameterType>
      <IntegerParameterType name="None">
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType>
      <AggregateParameterType name="Pair">
        <MemberList>
          <Member name="Volts" typeRef="Base"/>
          <Member name="Count" typeRef="None"/>
        </MemberList>
      </AggregateParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="PlainP" parameterTypeRef="Plain"/>
      <Parameter name="GivenP" parameterTypeRef="Given"/>
      <Parameter name="AccelP" parameterTypeRef="Accel"/>
      <Parameter name="NoSetP" parameterTypeRef="NoSet"/>
      <Parameter name="OverrideP" parameterTypeRef="Override"/>
      <Parameter name="NoneP" parameterTypeRef="None"/>
      <Parameter name="PairP" parameterTypeRef="Pair"/>
    </ParameterSet>
    <ContainerSet>
      <SequenceContainer name="P">
        <EntryList>
          <ParameterRefEntry parameterRef="PlainP"/>
          <ParameterRefEntry parameterRef="GivenP"/>
          <ParameterRefEntry parameterRef="AccelP"/>
          <ParameterRefEntry parameterRef="NoSetP"/>
          <ParameterRefEntry parameterRef="OverrideP"/>
          <ParameterRefEntry parameterRef="NoneP"/>
          <ParameterRefEntry parameterRef="PairP"/>
        </EntryList>
      </SequenceContainer>
    </ContainerSet>
  </TelemetryMetaData>
</SpaceSystem>"#;

/// A mission with a type whose empty UnitSet is over its base type's,
/// which the readings of `--resolve-open base-type-merge` (contradictory
/// 9) inherit differently: the Element Description's rule (Green Book
/// 660.1-G-2, 4.3.2.2.4), `table-rules`, keeps the base type's; the
/// schema's, `replace-or-merge`, the empty one.
const EMPTY_DOC: &str = r#"<SpaceSystem
    xmlns="http://www.omg.org/spec/XTCE/20250214" name="Demo">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="Base">
        <UnitSet><Unit>V</Unit></UnitSet>
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType>
      <IntegerParameterType name="EmptySet" baseType="Base">
        <UnitSet/>
      </IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="EmptySetP" parameterTypeRef="EmptySet"/>
    </ParameterSet>
    <ContainerSet>
      <SequenceContainer name="P">
        <EntryList>
          <ParameterRefEntry parameterRef="EmptySetP"/>
        </EntryList>
      </SequenceContainer>
    </ContainerSet>
  </TelemetryMetaData>
</SpaceSystem>"#;

/// Reads a mission.
///
/// # Arguments
///
/// * `doc`  - The document.
/// * `opts` - The `--resolve-open` settings.
///
/// # Returns
///
/// The mission, or why it was refused.
fn read(doc: &str, opts: &[&str]) -> Result<Mission, String> {
    let r = Resolutions::parse(opts.iter().copied()).unwrap();
    Mission::read_from_with(numbered([doc.as_bytes()]), &r)
        .map_err(|e| e.to_string())
}

/// Reads the mission of [`DOC`], with no `--resolve-open` settings.
///
/// # Returns
///
/// The mission.
fn mission() -> Mission {
    read(DOC, &[]).unwrap()
}

/// Gives a parameter's Units.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `path` - The parameter's path in the SpaceSystem Demo, with any
///            member steps.
///
/// # Returns
///
/// Its Units.
fn units<'m>(m: &'m Mission, path: &str) -> &'m [Unit] {
    m.units(m.parameter(m.top(), &format!("/Demo/{path}")).unwrap())
}

/// Gives the parts of a Unit that tests compare, as a tuple.
///
/// # Arguments
///
/// * `u` - The Unit.
///
/// # Returns
///
/// Its text, power, factor, form and description.
fn parts(u: &Unit) -> (&str, f64, &str, UnitForm, Option<&str>) {
    (
        &u.text,
        u.power,
        &u.factor,
        u.form,
        u.description.as_deref(),
    )
}

#[test]
fn absent_attributes_take_the_schema_defaults() {
    let m = mission();
    let got: Vec<_> = units(&m, "PlainP").iter().map(parts).collect();
    assert_eq!(got, [("m", 1.0, "1", UnitForm::Calibrated, None)]);
}

#[test]
fn given_attributes_are_kept() {
    let m = mission();
    let got: Vec<_> = units(&m, "GivenP").iter().map(parts).collect();
    assert_eq!(
        got,
        [("m", -2.0, "1E3", UnitForm::Raw, Some("per square metre"))]
    );
}

#[test]
fn several_units_keep_document_order() {
    let m = mission();
    let got: Vec<_> = units(&m, "AccelP").iter().map(parts).collect();
    assert_eq!(
        got,
        [
            ("m", 1.0, "1", UnitForm::Calibrated, None),
            ("s", -2.0, "1", UnitForm::Uncalibrated, None),
            ("kg", 1.0, "0.5", UnitForm::Calibrated, None),
        ]
    );
}

#[test]
fn a_type_without_a_unit_set_inherits_its_base_types() {
    let m = mission();
    let got: Vec<_> = units(&m, "NoSetP").iter().map(parts).collect();
    assert_eq!(got, [("V", 1.0, "1", UnitForm::Calibrated, None)]);
}

#[test]
fn an_empty_unit_set_takes_the_base_types_under_table_rules() {
    let m = read(EMPTY_DOC, &["base-type-merge:table-rules"]).unwrap();
    let got: Vec<_> = units(&m, "EmptySetP").iter().map(parts).collect();
    assert_eq!(got, [("V", 1.0, "1", UnitForm::Calibrated, None)]);
}

#[test]
fn an_empty_unit_set_is_kept_under_replace_or_merge() {
    let m = read(EMPTY_DOC, &["base-type-merge:replace-or-merge"]).unwrap();
    assert!(units(&m, "EmptySetP").is_empty());
}

#[test]
fn an_empty_unit_set_over_a_base_types_is_refused_by_default() {
    let e = read(EMPTY_DOC, &[]).unwrap_err();
    assert!(e.contains("base-type-merge"), "{e}");
}

#[test]
fn a_non_empty_unit_set_overrides_the_base_types() {
    let m = mission();
    let got: Vec<_> = units(&m, "OverrideP").iter().map(parts).collect();
    assert_eq!(got, [("A", 1.0, "1", UnitForm::Calibrated, None)]);
}

#[test]
fn no_unit_set_gives_no_units() {
    let m = mission();
    assert!(units(&m, "NoneP").is_empty());
}

#[test]
fn a_member_has_its_own_types_units() {
    let m = mission();
    let got: Vec<_> = units(&m, "PairP.Volts").iter().map(parts).collect();
    assert_eq!(got, [("V", 1.0, "1", UnitForm::Calibrated, None)]);
    assert!(units(&m, "PairP.Count").is_empty());
}

/// A mission whose Unit's text has white space at each end, which
/// `--resolve-open unit-text-space` reads.
const SPACED_DOC: &str = r#"<SpaceSystem
    xmlns="http://www.omg.org/spec/XTCE/20250214" name="Demo">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="Spaced">
        <UnitSet><Unit>&#10;&#9;m/s </Unit></UnitSet>
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="SpacedP" parameterTypeRef="Spaced"/>
    </ParameterSet>
    <ContainerSet>
      <SequenceContainer name="P">
        <EntryList>
          <ParameterRefEntry parameterRef="SpacedP"/>
        </EntryList>
      </SequenceContainer>
    </ContainerSet>
  </TelemetryMetaData>
</SpaceSystem>"#;

#[test]
fn a_unit_with_white_space_at_an_end_is_refused_by_default() {
    let e = read(SPACED_DOC, &[]).unwrap_err();
    assert!(e.contains("unit-text-space"), "{e}");
    assert!(e.contains("type /Demo/Spaced"), "{e}");
}

#[test]
fn a_units_white_space_is_kept_under_as_written() {
    let m = read(SPACED_DOC, &["unit-text-space:as-written"]).unwrap();
    assert_eq!(units(&m, "SpacedP")[0].text, "\n\tm/s ");
}

#[test]
fn a_units_white_space_at_its_ends_is_dropped_under_trim() {
    let m = read(SPACED_DOC, &["unit-text-space:trim"]).unwrap();
    assert_eq!(units(&m, "SpacedP")[0].text, "m/s");
}

#[test]
fn white_space_within_a_unit_is_no_concern() {
    let doc = SPACED_DOC.replace("&#10;&#9;m/s ", "m / s");
    let m = read(&doc, &[]).unwrap();
    assert_eq!(units(&m, "SpacedP")[0].text, "m / s");
}

/// Reads [`DOC`] with `--match-implementation unit-inheritance:yamcs`.
///
/// # Returns
///
/// The mission.
fn yamcs() -> Mission {
    let mut r = Resolutions::default();
    r.match_implementations(["unit-inheritance:yamcs"]).unwrap();
    Mission::read_from_with(numbered([DOC.as_bytes()]), &r).unwrap()
}

#[test]
fn a_derived_type_never_inherits_units_as_yamcs_reads_it() {
    let m = yamcs();
    assert!(units(&m, "NoSetP").is_empty());
    let got: Vec<_> = units(&m, "OverrideP").iter().map(parts).collect();
    assert_eq!(got, [("A", 1.0, "1", UnitForm::Calibrated, None)]);
    let got: Vec<_> = units(&m, "PlainP").iter().map(parts).collect();
    assert_eq!(got, [("m", 1.0, "1", UnitForm::Calibrated, None)]);
}

#[test]
fn an_empty_unit_set_gives_none_as_yamcs_reads_it() {
    let mut r = Resolutions::parse(["base-type-merge:table-rules"]).unwrap();
    r.match_implementations(["unit-inheritance:yamcs"]).unwrap();
    let m =
        Mission::read_from_with(numbered([EMPTY_DOC.as_bytes()]), &r).unwrap();
    assert!(units(&m, "EmptySetP").is_empty());
}
