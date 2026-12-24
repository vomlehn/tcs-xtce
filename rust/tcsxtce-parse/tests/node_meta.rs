//! The run-time codec's resolved data of containers and meta-commands: a
//! container's checks as the document writes them, with the schema's
//! defaults filled in (`Mission::container_checks`), kept under
//! `--resolve-open check-location:ignore` though they are then neither
//! computed nor verified (undefined 104); and the values the
//! ArgumentAssignments of a meta-command's included containers assign
//! (`Mission::included_assignments`), set by the application or by the
//! codec as `--resolve-open included-assignment` reads them (undefined
//! 39).

mod demo;

use std::fs::File;
use std::path::PathBuf;
use tcsxtce_parse::dynxtce::{
    numbered, CheckAlgorithm, CheckInfo, IncludedAssignment, Mission,
    ReferencePoint, Resolutions, SetBy,
};

/// Containers whose checks name no field (Crc, Par), and one whose
/// checks do (Placed), each with its attributes left out in one place
/// and given in another.
const CHECKS: &str = r#"<SpaceSystem name="Demo"
    xmlns="http://www.omg.org/spec/XTCE/20250214"><TelemetryMetaData>
  <ParameterTypeSet>
    <IntegerParameterType name="U32" signed="false" sizeInBits="32">
      <IntegerDataEncoding sizeInBits="32"/></IntegerParameterType>
    <IntegerParameterType name="U8" signed="false" sizeInBits="8">
      <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
  </ParameterTypeSet>
  <ParameterSet>
    <Parameter name="d" parameterTypeRef="U32"/>
    <Parameter name="s" parameterTypeRef="U8"/>
    <Parameter name="t" parameterTypeRef="U8"/>
  </ParameterSet>
  <ContainerSet>
    <SequenceContainer name="Crc">
      <BinaryEncoding><ErrorDetectCorrect>
        <CRC width="8"><Polynomial>07</Polynomial></CRC>
      </ErrorDetectCorrect></BinaryEncoding>
      <EntryList><ParameterRefEntry parameterRef="d"/></EntryList>
    </SequenceContainer>
    <SequenceContainer name="Par">
      <BinaryEncoding><ErrorDetectCorrect>
        <Parity type="Even" reference="end"/>
        <CRC width="8" reflectData="true" reflectRemainder="true">
          <Polynomial>07</Polynomial></CRC>
      </ErrorDetectCorrect></BinaryEncoding>
      <EntryList><ParameterRefEntry parameterRef="d"/></EntryList>
    </SequenceContainer>
    PLACED
  </ContainerSet></TelemetryMetaData></SpaceSystem>"#;

/// A container whose two checks name their fields.
const PLACED: &str = r#"<SequenceContainer name="Placed">
      <BinaryEncoding><ErrorDetectCorrect>
        <Checksum name="sum8" parameterRef="s"/>
        <XOR parameterRef="t"/>
      </ErrorDetectCorrect></BinaryEncoding>
      <EntryList><ParameterRefEntry parameterRef="d"/>
        <ParameterRefEntry parameterRef="s"/>
        <ParameterRefEntry parameterRef="t"/></EntryList>
    </SequenceContainer>"#;

/// Reads a mission from one document, with `--resolve-open` readings.
///
/// # Arguments
///
/// * `doc`      - The document.
/// * `readings` - The readings, as `--resolve-open` takes them.
///
/// # Returns
///
/// The mission, or why it was refused.
fn read(doc: &str, readings: &str) -> Result<Mission, String> {
    let r = Resolutions::parse([readings]).unwrap();
    Mission::read_from_with(numbered([doc.as_bytes()]), &r)
        .map_err(|e| e.to_string())
}

/// Gives a container's checks.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `path` - The container's path.
///
/// # Returns
///
/// Its checks.
fn checks<'m>(m: &'m Mission, path: &str) -> &'m [CheckInfo] {
    m.container_checks(m.container(m.top(), path).unwrap())
}

#[test]
fn an_unplaced_check_is_given_as_written_under_ignore() {
    let doc = CHECKS.replace("PLACED", "");
    let m = read(&doc, "check-location:ignore").unwrap();
    assert_eq!(
        checks(&m, "/Demo/Crc"),
        [CheckInfo {
            algorithm: CheckAlgorithm::Crc,
            reference: ReferencePoint::Start,
            reflect_data: Some(false),
            reflect_remainder: Some(false),
            parameter: None,
        }]
    );
    assert_eq!(
        checks(&m, "/Demo/Par"),
        [
            CheckInfo {
                algorithm: CheckAlgorithm::Parity,
                reference: ReferencePoint::End,
                reflect_data: None,
                reflect_remainder: None,
                parameter: None,
            },
            CheckInfo {
                algorithm: CheckAlgorithm::Crc,
                reference: ReferencePoint::Start,
                reflect_data: Some(true),
                reflect_remainder: Some(true),
                parameter: None,
            }
        ]
    );
    assert_eq!(CheckAlgorithm::Crc.element(), "CRC");
    assert_eq!(ReferencePoint::End.as_str(), "end");
}

#[test]
fn an_unplaced_check_is_refused_under_reject() {
    let doc = CHECKS.replace("PLACED", "");
    let e = read(&doc, "check-location:reject").unwrap_err();
    assert!(e.contains("check-location"), "{e}");
}

#[test]
fn a_placed_check_gives_its_field() {
    let doc = CHECKS.replace("PLACED", PLACED);
    let m = read(
        &doc,
        "check-location:ignore,checksum-sum:octets,check-span:to-field",
    )
    .unwrap();
    let placed = m.container(m.top(), "/Demo/Placed").unwrap();
    let got = m.container_checks(placed);
    assert_eq!(got.len(), 2, "{got:?}");
    assert_eq!(got[0].algorithm, CheckAlgorithm::Checksum("sum8"));
    assert_eq!(got[0].algorithm.element(), "Checksum");
    assert_eq!(got[0].reflect_data, None);
    assert_eq!(got[0].parameter, Some(m.entry(placed, "s").unwrap()));
    assert_eq!(got[1].algorithm, CheckAlgorithm::Xor);
    assert_eq!(got[1].parameter, Some(m.entry(placed, "t").unwrap()));
    // A container with no BinaryEncoding has none.
    let doc = CHECKS.replace("PLACED", "").replace(
        "<BinaryEncoding><ErrorDetectCorrect>
        <CRC width=\"8\"><Polynomial>07</Polynomial></CRC>
      </ErrorDetectCorrect></BinaryEncoding>",
        "",
    );
    let m = read(&doc, "check-location:ignore").unwrap();
    assert_eq!(checks(&m, "/Demo/Crc"), []);
}

/// A command Base of one argument, op; a command Set that extends it,
/// assigning op 5; and a command Maybe, of an argument go, whose
/// container includes Set's where go is 1, then Set's again plainly,
/// then COUNT copies of it.
const INCLUDE: &str = r#"<SpaceSystem name="Demo"
    xmlns="http://www.omg.org/spec/XTCE/20250214"><CommandMetaData>
  <ArgumentTypeSet><IntegerArgumentType name="U8" signed="false">
    <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
  </ArgumentTypeSet>
  <MetaCommandSet>
    <MetaCommand name="Base" abstract="true">
      <ArgumentList><Argument name="op" argumentTypeRef="U8"
        initialValue="5"/></ArgumentList>
      <CommandContainer name="BasePacket"><EntryList>
        <ArgumentRefEntry argumentRef="op"/></EntryList></CommandContainer>
    </MetaCommand>
    <MetaCommand name="Set">
      <BaseMetaCommand metaCommandRef="Base"><ArgumentAssignmentList>
        <ArgumentAssignment argumentName="op" argumentValue="05"/>
      </ArgumentAssignmentList></BaseMetaCommand>
      <CommandContainer name="SetPacket"><EntryList/>
        <BaseContainer containerRef="BasePacket"/></CommandContainer>
    </MetaCommand>
    <MetaCommand name="Maybe">
      <ArgumentList><Argument name="go" argumentTypeRef="U8"
        initialValue="0"/></ArgumentList>
      <CommandContainer name="MaybePacket"><EntryList>
        <ArgumentRefEntry argumentRef="go"/>
        <ContainerRefEntry containerRef="SetPacket"><IncludeCondition>
          <Comparison value="1"><ArgumentInstanceRef argumentRef="go"/>
          </Comparison></IncludeCondition></ContainerRefEntry>
        MORE
      </EntryList></CommandContainer>
    </MetaCommand>
  </MetaCommandSet></CommandMetaData></SpaceSystem>"#;

/// A plain copy of Set's container, then a command Many, of two
/// repeated copies of it, which, in a command of their own, have names
/// of their own.
const MORE: &str = r#"<ContainerRefEntry containerRef="SetPacket"/>
      </EntryList></CommandContainer>
    </MetaCommand>
    <MetaCommand name="Many">
      <CommandContainer name="ManyPacket"><EntryList>
        <ContainerRefEntry containerRef="SetPacket"><RepeatEntry>
          <Count><FixedValue>2</FixedValue></Count></RepeatEntry>
        </ContainerRefEntry>"#;

/// Gives a meta-command's included assignments.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `path` - The meta-command's path.
///
/// # Returns
///
/// Its included assignments.
fn included<'m>(m: &'m Mission, path: &str) -> &'m [IncludedAssignment] {
    m.included_assignments(m.meta_command(m.top(), path).unwrap())
}

#[test]
fn a_conditional_copy_is_the_applications_under_checked() {
    let doc = INCLUDE.replace("MORE", "");
    let m = read(&doc, "included-assignment:checked").unwrap();
    let maybe = m.meta_command(m.top(), "/Demo/Maybe").unwrap();
    let got = m.included_assignments(maybe);
    assert_eq!(
        got,
        [IncludedAssignment {
            argument: "SetPacket[0].op".into(),
            by: "/Demo/Set".into(),
            value: "05".into(),
            set_by: SetBy::Application,
            slot: Some(m.entry(maybe, "SetPacket[0].op").unwrap()),
        }]
    );
    assert_eq!(SetBy::Application.as_str(), "application");
    // Set's own assignment is no included one, nor is Base's argument.
    assert_eq!(included(&m, "/Demo/Set"), []);
    assert_eq!(included(&m, "/Demo/Base"), []);
}

#[test]
fn a_conditional_copy_is_the_codecs_under_fixed() {
    let doc = INCLUDE.replace("MORE", "");
    let m = read(&doc, "included-assignment:fixed").unwrap();
    assert_eq!(
        included(&m, "/Demo/Maybe"),
        [IncludedAssignment {
            argument: "SetPacket[0].op".into(),
            by: "/Demo/Set".into(),
            value: "05".into(),
            set_by: SetBy::Codec,
            slot: None,
        }]
    );
    assert_eq!(SetBy::Codec.as_str(), "codec");
}

#[test]
fn a_conditional_copy_is_refused_under_reject() {
    let doc = INCLUDE.replace("MORE", "");
    let e = read(&doc, "included-assignment:reject").unwrap_err();
    assert!(e.contains("included-assignment"), "{e}");
}

/// Gives a meta-command's included assignments in brief.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `path` - The meta-command's path.
///
/// # Returns
///
/// Each one's argument, value, who sets it and whether it has a slot.
fn brief(m: &Mission, path: &str) -> Vec<(String, String, SetBy, bool)> {
    included(m, path)
        .iter()
        .map(|a| {
            (
                a.argument.clone(),
                a.value.clone(),
                a.set_by,
                a.slot.is_some(),
            )
        })
        .collect()
}

#[test]
fn every_copy_is_given_in_entry_order() {
    let doc = INCLUDE.replace("MORE", MORE);
    for (reading, set_by) in
        [("checked", SetBy::Application), ("fixed", SetBy::Codec)]
    {
        let m = read(
            &doc,
            &format!(
                "included-assignment:{reading},repeat-count:count-all,\
                 repeat-encode:each-copy,repeat-initial:each"
            ),
        )
        .unwrap();
        let app = set_by == SetBy::Application;
        let at = |name: &str, s: SetBy, slot: bool| {
            (name.to_string(), "05".to_string(), s, slot)
        };
        // A plain copy's is the codec's under every reading.
        assert_eq!(
            brief(&m, "/Demo/Maybe"),
            [
                at("SetPacket[0].op", set_by, app),
                at("SetPacket[1].op", SetBy::Codec, false),
            ],
            "{reading}"
        );
        assert_eq!(
            brief(&m, "/Demo/Many"),
            [
                at("SetPacket[0].op", set_by, app),
                at("SetPacket[1].op", set_by, app),
            ],
            "{reading}"
        );
        for path in ["/Demo/Maybe", "/Demo/Many"] {
            let node = m.meta_command(m.top(), path).unwrap();
            for a in m.included_assignments(node) {
                if let Some(slot) = a.slot {
                    assert_eq!(Ok(slot), m.entry(node, &a.argument), "{path}");
                }
            }
        }
    }
}

#[test]
fn the_demo_missions_limits_are_given_under_each_reading() {
    // SetLimits holds Limits' container plainly, then where Both holds;
    // SetManyLimits holds LimitsCount copies of it. Limits assigns
    // LimitKind, which its base container holds, 7.
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/mission/demo.xtce");
    for (reading, set_by) in
        [("checked", SetBy::Application), ("fixed", SetBy::Codec)]
    {
        // The demo's own readings say checked.
        let r = match reading {
            "checked" => demo::resolutions(),
            _ => Resolutions::parse([
                demo::readings().as_str(),
                &format!("included-assignment:{reading}"),
            ])
            .unwrap(),
        };
        let m =
            Mission::read_from_with(numbered([File::open(&path).unwrap()]), &r)
                .unwrap();
        let app = set_by == SetBy::Application;
        let at = |name: &str, s: SetBy, slot: bool| {
            (name.to_string(), "7".to_string(), s, slot)
        };
        assert_eq!(
            brief(&m, "/Demo/SetLimits"),
            [
                at("LimitsContainer[0].LimitKind", SetBy::Codec, false),
                at("LimitsContainer[1].LimitKind", set_by, app),
            ],
            "{reading}"
        );
        let many = brief(&m, "/Demo/SetManyLimits");
        assert!(!many.is_empty(), "{reading}");
        for (i, a) in many.iter().enumerate() {
            let name = format!("LimitsContainer[{i}].LimitKind");
            assert_eq!(*a, at(&name, set_by, app), "{reading}");
        }
        assert!(included(&m, "/Demo/SetLimits")
            .iter()
            .all(|a| a.by == "/Demo/Limits"));
    }
}
