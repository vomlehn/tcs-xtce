//! The run-time codec's resolved metadata: a SpaceSystem's Header
//! classification, systemType and assetType (`Mission::space_system_info`);
//! any named item's AncillaryData (`Mission::item`,
//! `Mission::ancillary_data`); a parameter's ParameterProperties; an
//! algorithm's thread and AlgorithmText; an integer type's own sizeInBits
//! and a string type's characterWidth, all of Unicode where it is left
//! out, as the Green Book says (incomplete 32). Each attribute left out
//! takes the schemas' default; one with none is told apart from one
//! given.

use tcsxtce_parse::dynxtce::{
    numbered, AncillaryData, CharacterWidth, CharacterWidthError, DataSource,
    ItemKind, Mission, Resolutions, SystemType,
};

/// A mission with an item of each kind the metadata covers, each with
/// its attributes left out in one place and given in another.
const DOC: &str = r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
    name="Demo" systemType="asset" assetType="spacecraft">
  <AncillaryDataSet>
    <AncillaryData name="owner">ops</AncillaryData>
  </AncillaryDataSet>
  <Header validationStatus="Working" classification="Secret"/>
  <TelemetryMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="Plain">
        <AncillaryDataSet>
          <AncillaryData name="first"> a b </AncillaryData>
          <AncillaryData name="second" mimeType="text/html"
              href="http://example.com/x">&lt;p/&gt;</AncillaryData>
        </AncillaryDataSet>
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType>
      <IntegerParameterType name="Wide" sizeInBits="64">
        <IntegerDataEncoding sizeInBits="16"/>
      </IntegerParameterType>
      <IntegerParameterType name="Derived" baseType="Wide">
        <AncillaryDataSet>
          <AncillaryData name="own">d</AncillaryData>
        </AncillaryDataSet>
      </IntegerParameterType>
      <StringParameterType name="Narrow" characterWidth="16">
        <StringDataEncoding encoding="UTF-16BE">
          <Variable maxSizeInBits="64">
            <TerminationChar>00</TerminationChar>
          </Variable>
        </StringDataEncoding>
      </StringParameterType>
      <StringParameterType name="Open">
        <StringDataEncoding encoding="UTF-8">
          <Variable maxSizeInBits="64">
            <TerminationChar>00</TerminationChar>
          </Variable>
        </StringDataEncoding>
      </StringParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="PlainP" parameterTypeRef="Plain">
        <AncillaryDataSet>
          <AncillaryData name="p">q</AncillaryData>
        </AncillaryDataSet>
        <ParameterProperties/>
      </Parameter>
      <Parameter name="WideP" parameterTypeRef="Wide">
        <ParameterProperties dataSource="derived" readOnly="true"
            persistence="false"/>
      </Parameter>
      <Parameter name="DerivedP" parameterTypeRef="Derived"/>
      <Parameter name="NarrowP" parameterTypeRef="Narrow"/>
      <Parameter name="OpenP" parameterTypeRef="Open"/>
    </ParameterSet>
    <ContainerSet>
      <SequenceContainer name="P">
        <AncillaryDataSet>
          <AncillaryData name="c">container</AncillaryData>
        </AncillaryDataSet>
        <EntryList>
          <ParameterRefEntry parameterRef="PlainP"/>
          <ParameterRefEntry parameterRef="WideP"/>
          <ParameterRefEntry parameterRef="DerivedP"/>
          <ParameterRefEntry parameterRef="NarrowP"/>
          <ParameterRefEntry parameterRef="OpenP"/>
        </EntryList>
      </SequenceContainer>
    </ContainerSet>
    <AlgorithmSet>
      <CustomAlgorithm name="Plain">
        <AlgorithmText>x + 1</AlgorithmText>
      </CustomAlgorithm>
      <CustomAlgorithm name="Given" thread="true">
        <AncillaryDataSet>
          <AncillaryData name="a">alg</AncillaryData>
        </AncillaryDataSet>
        <AlgorithmText language="python">return 1</AlgorithmText>
      </CustomAlgorithm>
      <CustomAlgorithm name="Bare"/>
    </AlgorithmSet>
  </TelemetryMetaData>
  <SpaceSystem name="Sub"/>
  <SpaceSystem name="Bare">
    <Header validationStatus="Working"/>
  </SpaceSystem>
</SpaceSystem>"#;

/// Reads a mission, with tcs-xtce 0's readings of the issues the
/// documents' strings meet (`all:tcsxtce-0`, which gives the points
/// added since their defaults) and then the settings given.
///
/// # Arguments
///
/// * `doc`  - The document.
/// * `opts` - The `--resolve-open` settings.
///
/// # Returns
///
/// The mission.
///
/// # Errors
///
/// Why the mission was refused, as text.
fn read(doc: &str, opts: &[&str]) -> Result<Mission, String> {
    let all = std::iter::once("all:tcsxtce-0").chain(opts.iter().copied());
    let r = Resolutions::parse(all).unwrap();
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

/// Gives the parts of an AncillaryData that tests compare, as a tuple.
///
/// # Arguments
///
/// * `a` - The AncillaryData.
///
/// # Returns
///
/// Its name, value, mimeType and href.
fn parts(a: &AncillaryData) -> (&str, &str, &str, Option<&str>) {
    (&a.name, &a.value, &a.mime_type, a.href.as_deref())
}

/// Gives an item's AncillaryData, as tuples.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `kind` - The item's kind.
/// * `path` - Its absolute path.
///
/// # Returns
///
/// Its AncillaryData's parts.
fn ancillary<'m>(
    m: &'m Mission,
    kind: ItemKind,
    path: &str,
) -> Vec<(&'m str, &'m str, &'m str, Option<&'m str>)> {
    let i = m.item(m.top(), kind, path).unwrap();
    m.ancillary_data(i).iter().map(parts).collect()
}

#[test]
fn a_space_systems_given_attributes_are_kept() {
    let m = mission();
    let ss = m.space_system(m.top(), "/Demo").unwrap();
    let i = m.space_system_info(ss).unwrap();
    assert_eq!(i.classification.as_deref(), Some("Secret"));
    assert_eq!(i.system_type, SystemType::Asset);
    assert_eq!(i.asset_type, "spacecraft");
}

#[test]
fn a_header_without_a_classification_is_not_classified() {
    let m = mission();
    let ss = m.space_system(m.top(), "/Demo/Bare").unwrap();
    let i = m.space_system_info(ss).unwrap();
    assert_eq!(i.classification.as_deref(), Some("NotClassified"));
}

#[test]
fn no_header_gives_no_classification_and_the_types_default() {
    let m = mission();
    let ss = m.space_system(m.top(), "/Demo/Sub").unwrap();
    let i = m.space_system_info(ss).unwrap();
    assert_eq!(i.classification, None);
    assert_eq!(i.system_type, SystemType::Unknown);
    assert_eq!(i.asset_type, "unknown");
}

#[test]
fn the_top_is_no_space_system() {
    let m = mission();
    assert!(m.space_system_info(m.top()).is_none());
}

#[test]
fn ancillary_data_keep_document_order_and_take_the_default_mime_type() {
    let m = mission();
    assert_eq!(
        ancillary(&m, ItemKind::ParameterType, "/Demo/Plain"),
        [
            ("first", " a b ", "text/plain", None),
            ("second", "<p/>", "text/html", Some("http://example.com/x")),
        ]
    );
}

#[test]
fn each_kind_of_item_has_its_own_ancillary_data() {
    let m = mission();
    let one = |kind, path, name, value| {
        assert_eq!(
            ancillary(&m, kind, path),
            [(name, value, "text/plain", None)],
            "{path}"
        );
    };
    one(ItemKind::SpaceSystem, "/Demo", "owner", "ops");
    one(ItemKind::Parameter, "/Demo/PlainP", "p", "q");
    one(ItemKind::Container, "/Demo/P", "c", "container");
    one(ItemKind::Algorithm, "/Demo/Given", "a", "alg");
}

#[test]
fn a_derived_type_has_its_own_then_its_base_types_ancillary_data() {
    let m = mission();
    assert_eq!(
        ancillary(&m, ItemKind::ParameterType, "/Demo/Derived"),
        [("own", "d", "text/plain", None)]
    );
}

#[test]
fn an_item_without_an_ancillary_data_set_has_none() {
    let m = mission();
    assert!(ancillary(&m, ItemKind::Parameter, "/Demo/WideP").is_empty());
}

#[test]
fn an_item_is_looked_up_by_its_kind() {
    let m = mission();
    // Plain is both a parameter type and an algorithm.
    let t = m.item(m.top(), ItemKind::ParameterType, "/Demo/Plain");
    let a = m.item(m.top(), ItemKind::Algorithm, "/Demo/Plain");
    let (t, a) = (t.unwrap(), a.unwrap());
    assert_ne!(t, a);
    assert_eq!(m.item_kind(t), ItemKind::ParameterType);
    assert_eq!(m.item_kind(a), ItemKind::Algorithm);
    assert_eq!(m.path_of_item(a), "/Demo/Plain");
    let e = m.item(m.top(), ItemKind::Parameter, "/Demo/Plain");
    assert_eq!(e.unwrap_err().what, "parameter");
}

#[test]
fn parameter_properties_left_out_take_the_schema_defaults() {
    let m = mission();
    let i = m
        .item(m.top(), ItemKind::Parameter, "/Demo/PlainP")
        .unwrap();
    let p = m.parameter_properties(i).unwrap();
    assert_eq!(
        (p.data_source, p.read_only, p.persistence),
        (None, false, true)
    );
}

#[test]
fn parameter_properties_given_are_kept() {
    let m = mission();
    let i = m.item(m.top(), ItemKind::Parameter, "/Demo/WideP").unwrap();
    let p = m.parameter_properties(i).unwrap();
    assert_eq!(
        (p.data_source, p.read_only, p.persistence),
        (Some(DataSource::Derived), true, false)
    );
}

#[test]
fn a_parameter_without_parameter_properties_has_none() {
    let m = mission();
    let i = m.item(m.top(), ItemKind::Parameter, "/Demo/DerivedP");
    assert!(m.parameter_properties(i.unwrap()).is_none());
    let t = m.item(m.top(), ItemKind::ParameterType, "/Demo/Plain");
    assert!(m.parameter_properties(t.unwrap()).is_none());
}

#[test]
fn an_algorithms_left_out_attributes_take_the_schema_defaults() {
    let m = mission();
    let i = m.item(m.top(), ItemKind::Algorithm, "/Demo/Plain").unwrap();
    let a = m.algorithm_info(i).unwrap();
    assert_eq!(a.thread, Some(false));
    let t = a.text.as_ref().unwrap();
    assert_eq!((t.language.as_str(), t.text.as_str()), ("pseudo", "x + 1"));
}

#[test]
fn an_algorithms_given_attributes_are_kept() {
    let m = mission();
    let i = m.item(m.top(), ItemKind::Algorithm, "/Demo/Given").unwrap();
    let a = m.algorithm_info(i).unwrap();
    assert_eq!(a.thread, Some(true));
    let t = a.text.as_ref().unwrap();
    assert_eq!(
        (t.language.as_str(), t.text.as_str()),
        ("python", "return 1")
    );
}

#[test]
fn an_algorithm_without_algorithm_text_has_none() {
    let m = mission();
    let i = m.item(m.top(), ItemKind::Algorithm, "/Demo/Bare").unwrap();
    assert!(m.algorithm_info(i).unwrap().text.is_none());
    let p = m
        .item(m.top(), ItemKind::Parameter, "/Demo/PlainP")
        .unwrap();
    assert!(m.algorithm_info(p).is_none());
}

#[test]
fn an_integer_types_size_is_its_own_not_its_encodings() {
    let m = mission();
    let size = |p: &str| {
        let s = m.parameter(m.top(), &format!("/Demo/{p}")).unwrap();
        m.integer_size_in_bits(s)
    };
    assert_eq!(size("PlainP"), Some(32), "the schema's default");
    assert_eq!(size("WideP"), Some(64));
    assert_eq!(size("DerivedP"), Some(64), "inherited");
    assert_eq!(size("NarrowP"), None, "not an integer type");
}

#[test]
fn a_given_character_width_is_given() {
    let m = mission();
    let s = m.parameter(m.top(), "/Demo/NarrowP").unwrap();
    assert_eq!(m.character_width(s), Ok(CharacterWidth::Bits(16)));
}

#[test]
fn an_absent_character_width_is_all_of_unicode() {
    let m = mission();
    let s = m.parameter(m.top(), "/Demo/OpenP").unwrap();
    assert_eq!(m.character_width(s), Ok(CharacterWidth::Unicode));
}

#[test]
fn a_non_string_has_no_character_width() {
    let m = mission();
    let s = m.parameter(m.top(), "/Demo/PlainP").unwrap();
    assert_eq!(m.character_width(s), Err(CharacterWidthError::NotString));
}

/// A mission whose derived type gives AncillaryData over its base type's,
/// which the readings of `--resolve-open base-type-merge` inherit
/// differently: `table-rules` gives its own and then its base type's, as
/// the Element Description says; `replace-or-merge` its own alone.
const DERIVED_DOC: &str = r#"<SpaceSystem
    xmlns="http://www.omg.org/spec/XTCE/20250214" name="Demo">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="Base">
        <AncillaryDataSet>
          <AncillaryData name="base">b</AncillaryData>
        </AncillaryDataSet>
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType>
      <IntegerParameterType name="Derived" baseType="Base">
        <AncillaryDataSet>
          <AncillaryData name="own">d</AncillaryData>
        </AncillaryDataSet>
      </IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="DerivedP" parameterTypeRef="Derived"/>
    </ParameterSet>
    <ContainerSet>
      <SequenceContainer name="P">
        <EntryList>
          <ParameterRefEntry parameterRef="DerivedP"/>
        </EntryList>
      </SequenceContainer>
    </ContainerSet>
  </TelemetryMetaData>
</SpaceSystem>"#;

#[test]
fn a_derived_types_ancillary_data_follow_base_type_merge() {
    let m = read(DERIVED_DOC, &["base-type-merge:table-rules"]).unwrap();
    assert_eq!(
        ancillary(&m, ItemKind::ParameterType, "/Demo/Derived"),
        [
            ("own", "d", "text/plain", None),
            ("base", "b", "text/plain", None)
        ]
    );
    let m = read(DERIVED_DOC, &["base-type-merge:replace-or-merge"]).unwrap();
    assert_eq!(
        ancillary(&m, ItemKind::ParameterType, "/Demo/Derived"),
        [("own", "d", "text/plain", None)]
    );
}

/// A mission whose containers, command containers and meta-commands
/// derive from others over more than one level, each with AncillaryData,
/// two of the same name.
const CHAIN_DOC: &str = r#"<SpaceSystem
    xmlns="http://www.omg.org/spec/XTCE/20250214" name="Demo">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="U8">
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="A" parameterTypeRef="U8"/>
    </ParameterSet>
    <ContainerSet>
      <SequenceContainer name="Base" abstract="true">
        <AncillaryDataSet>
          <AncillaryData name="same">base</AncillaryData>
        </AncillaryDataSet>
        <EntryList>
          <ParameterRefEntry parameterRef="A"/>
        </EntryList>
      </SequenceContainer>
      <SequenceContainer name="Mid" abstract="true">
        <AncillaryDataSet>
          <AncillaryData name="mid">m</AncillaryData>
          <AncillaryData name="same">mid</AncillaryData>
        </AncillaryDataSet>
        <EntryList/>
        <BaseContainer containerRef="Base"/>
      </SequenceContainer>
      <SequenceContainer name="Leaf">
        <AncillaryDataSet>
          <AncillaryData name="leaf">l</AncillaryData>
        </AncillaryDataSet>
        <EntryList/>
        <BaseContainer containerRef="Mid"/>
      </SequenceContainer>
      <SequenceContainer name="Bare">
        <EntryList/>
        <BaseContainer containerRef="Mid"/>
      </SequenceContainer>
    </ContainerSet>
  </TelemetryMetaData>
  <CommandMetaData>
    <ArgumentTypeSet>
      <IntegerArgumentType name="U8">
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerArgumentType>
    </ArgumentTypeSet>
    <MetaCommandSet>
      <MetaCommand name="BaseC" abstract="true">
        <AncillaryDataSet>
          <AncillaryData name="same">base</AncillaryData>
        </AncillaryDataSet>
        <ArgumentList>
          <Argument name="X" argumentTypeRef="U8"/>
        </ArgumentList>
        <CommandContainer name="BaseCC">
          <EntryList>
            <ArgumentRefEntry argumentRef="X"/>
          </EntryList>
        </CommandContainer>
      </MetaCommand>
      <MetaCommand name="MidC" abstract="true">
        <AncillaryDataSet>
          <AncillaryData name="same">mid</AncillaryData>
        </AncillaryDataSet>
        <BaseMetaCommand metaCommandRef="BaseC"/>
      </MetaCommand>
      <MetaCommand name="LeafC">
        <AncillaryDataSet>
          <AncillaryData name="leaf">l</AncillaryData>
        </AncillaryDataSet>
        <BaseMetaCommand metaCommandRef="MidC"/>
      </MetaCommand>
    </MetaCommandSet>
    <CommandContainerSet>
      <CommandContainer name="CmdBase" abstract="true">
        <AncillaryDataSet>
          <AncillaryData name="cmd">base</AncillaryData>
        </AncillaryDataSet>
        <EntryList/>
        <BaseContainer containerRef="Base"/>
      </CommandContainer>
      <CommandContainer name="CmdLeaf">
        <AncillaryDataSet>
          <AncillaryData name="cmd">leaf</AncillaryData>
        </AncillaryDataSet>
        <EntryList/>
        <BaseContainer containerRef="CmdBase"/>
      </CommandContainer>
    </CommandContainerSet>
  </CommandMetaData>
</SpaceSystem>"#;

/// Gives the names and values of an item's AncillaryData, in order.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `kind` - The item's kind.
/// * `path` - Its path.
///
/// # Returns
///
/// Each AncillaryData's name and value.
fn named(m: &Mission, kind: ItemKind, path: &str) -> Vec<(String, String)> {
    let i = m.item(m.top(), kind, path).unwrap();
    m.ancillary_data(i)
        .iter()
        .map(|a| (a.name.clone(), a.value.clone()))
        .collect()
}

/// Gives pairs of names and values as owned strings.
///
/// # Arguments
///
/// * `pairs` - The pairs.
///
/// # Returns
///
/// Them, owned.
fn pairs(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(n, v)| (n.to_string(), v.to_string()))
        .collect()
}

#[test]
fn a_derived_containers_ancillary_data_are_its_own_then_each_bases() {
    let m = read(CHAIN_DOC, &[]).unwrap();
    assert_eq!(
        named(&m, ItemKind::Container, "/Demo/Leaf"),
        pairs(&[
            ("leaf", "l"),
            ("mid", "m"),
            ("same", "mid"),
            ("same", "base")
        ])
    );
    assert_eq!(
        named(&m, ItemKind::Container, "/Demo/Bare"),
        pairs(&[("mid", "m"), ("same", "mid"), ("same", "base")]),
        "a container with none of its own has its bases'"
    );
    assert_eq!(
        named(&m, ItemKind::Container, "/Demo/Base"),
        pairs(&[("same", "base")])
    );
}

#[test]
fn a_derived_command_containers_ancillary_data_are_its_own_then_each_bases() {
    let m = read(CHAIN_DOC, &[]).unwrap();
    assert_eq!(
        named(&m, ItemKind::CommandContainer, "/Demo/CmdLeaf"),
        pairs(&[("cmd", "leaf"), ("cmd", "base"), ("same", "base")]),
        "through a CommandContainerSet's container to telemetry's"
    );
}

#[test]
fn a_derived_meta_commands_ancillary_data_are_its_own_then_each_bases() {
    let m = read(CHAIN_DOC, &[]).unwrap();
    assert_eq!(
        named(&m, ItemKind::MetaCommand, "/Demo/LeafC"),
        pairs(&[("leaf", "l"), ("same", "mid"), ("same", "base")])
    );
}
