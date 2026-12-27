//! Tests of reading XTCE 1.2 documents: each is converted to XTCE 1.3 and
//! read, a 1.2 document giving what its 1.3 equivalent gives;
//! a point where the older version is open is refused under `reject` and
//! read by its reading otherwise; messages name the lines of the document
//! as it was written; and `--match-implementation
//! element-namespace:yamcs` still reads one by its elements' names alone.
//! An XTCE 1.1 document is refused: tcs-xtce reads 1.2 and 1.3 only.
//!
//! The conversion needs OMG's XTCE schemas, which `make test-rust` fetches
//! into references/ first.

mod support;

use support::{cli, doc, NS11, NS12, NS13};
use tcs_xtce::cli::run;

/// A mission whose binary field's size a count gives, plus 8 bits.
///
/// # Arguments
///
/// * `ns`    - The XTCE namespace.
/// * `slope` - The LinearAdjustment's slope attribute, written out, or ""
///             for none.
///
/// # Returns
///
/// The document.
fn sized(ns: &str, slope: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<SpaceSystem xmlns="{ns}" name="Demo">
 <TelemetryMetaData>
  <ParameterTypeSet>
   <IntegerParameterType name="U8" signed="false" sizeInBits="8">
    <IntegerDataEncoding sizeInBits="8"/>
   </IntegerParameterType>
   <BinaryParameterType name="Blob">
    <BinaryDataEncoding>
     <SizeInBits>
      <DynamicValue>
       <ParameterInstanceRef parameterRef="n"/>
       <LinearAdjustment intercept="8"{slope}/>
      </DynamicValue>
     </SizeInBits>
    </BinaryDataEncoding>
   </BinaryParameterType>
  </ParameterTypeSet>
  <ParameterSet>
   <Parameter name="n" parameterTypeRef="U8"/>
   <Parameter name="b" parameterTypeRef="Blob"/>
  </ParameterSet>
  <ContainerSet>
   <SequenceContainer name="Packet">
    <EntryList>
     <ParameterRefEntry parameterRef="n"/>
     <ParameterRefEntry parameterRef="b"/>
    </EntryList>
   </SequenceContainer>
  </ContainerSet>
 </TelemetryMetaData>
</SpaceSystem>
"#
    )
}

/// Runs the command line on a document, dumping its containers.
///
/// # Arguments
///
/// * `text` - The document.
/// * `opts` - Options before the file.
///
/// # Returns
///
/// The exit status, standard output and standard error.
fn dump(text: &str, opts: &[&str]) -> (i32, String, String) {
    let mut opts = opts.to_vec();
    opts.push("--dump-containers");
    cli(text, &opts)
}

#[test]
fn a_1_2_document_reads_as_its_1_3_equivalent() {
    let older = dump(&sized(NS12, r#" slope="2""#), &[]);
    let newer = dump(&sized(NS13, r#" slope="2""#), &[]);
    assert_eq!(older.0, 0, "{}", older.2);
    assert_eq!(older, newer);
}

#[test]
fn a_1_2_slope_left_out_is_refused_by_default() {
    let (status, _, err) = dump(&sized(NS12, ""), &[]);
    assert_eq!(status, 1, "{err}");
    assert!(err.contains("v12-linear-slope"), "{err}");
    assert!(err.contains("slope-1"), "{err}");
    // The LinearAdjustment is on line 13 of the document as written.
    assert!(err.contains("13:8: "), "{err}");
    assert!(err.contains("Reading XTCE 1.2"), "{err}");
    // Each refusal ends its sentence before the advice after the list.
    assert!(err.contains(".\nEach refusal names"), "{err}");
}

#[test]
fn a_1_2_slope_left_out_reads_as_1_under_slope_1() {
    let older = dump(
        &sized(NS12, ""),
        &["--resolve-open", "v12-linear-slope:slope-1"],
    );
    let newer = dump(
        &sized(NS13, r#" slope="1""#),
        &["--resolve-open", "v12-linear-slope:slope-1"],
    );
    assert_eq!(older.0, 0, "{}", older.2);
    assert_eq!(older, newer);
}

#[test]
fn messages_name_the_line_as_written() {
    // A reference that names nothing is reported at the line of its
    // container in the 1.2 document.
    let text = sized(NS12, r#" slope="1""#).replace(
        r#"<ParameterRefEntry parameterRef="b"/>"#,
        r#"<ParameterRefEntry parameterRef="missing"/>"#,
    );
    let line = text
        .lines()
        .position(|l| l.contains(r#"SequenceContainer name="Packet""#))
        .unwrap()
        + 1;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("mission.xtce");
    std::fs::write(&path, &text).unwrap();
    let argv: Vec<String> = vec![
        "--lang".into(),
        "rust".into(),
        path.to_string_lossy().into_owned(),
        "-".into(),
    ];
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let status = run(&argv, &mut out, &mut err);
    let err = String::from_utf8(err).unwrap();
    assert_eq!(status, 1, "{err}");
    assert!(err.contains("'missing'"), "{err}");
    assert!(err.contains(&format!(": {line}:4: ")), "{err}");
}

#[test]
fn a_1_1_document_is_refused_naming_the_versions_read() {
    let (status, _, err) = dump(&sized(NS11, r#" slope="2""#), &[]);
    assert_eq!(status, 1, "{err}");
    assert!(err.contains("in XTCE 1.1's namespace"), "{err}");
    assert!(
        err.contains("tcs-xtce reads XTCE 1.2 and 1.3 only"),
        "{err}"
    );
}

#[test]
fn yamcs_element_namespace_still_reads_by_names_alone() {
    // Read by its elements' names, as before, the 1.2 document isn't
    // converted, so its slope left out is 1.3's default, not refused.
    let (status, _, err) = dump(
        &sized(NS12, ""),
        &["--match-implementation", "element-namespace:yamcs"],
    );
    assert_eq!(status, 0, "{err}");
}

/// A packet of one parameter of an aggregate type of two 8-bit members,
/// each with an initial value.
///
/// # Arguments
///
/// * `ns` - The XTCE namespace.
/// * `y`  - The initialValue of the member y, as written.
///
/// # Returns
///
/// The document.
fn pair(ns: &str, y: &str) -> String {
    doc(
        ns,
        &format!(
            r#"<TelemetryMetaData>
 <ParameterTypeSet>
  <IntegerParameterType name="U8" signed="false" sizeInBits="8">
   <IntegerDataEncoding sizeInBits="8"/>
  </IntegerParameterType>
  <AggregateParameterType name="Pair">
   <MemberList>
    <Member name="x" typeRef="U8" initialValue="1"/>
    <Member name="y" typeRef="U8" initialValue="{y}"/>
   </MemberList>
  </AggregateParameterType>
 </ParameterTypeSet>
 <ParameterSet>
  <Parameter name="p" parameterTypeRef="Pair"/>
 </ParameterSet>
 <ContainerSet>
  <SequenceContainer name="Packet">
   <EntryList>
    <ParameterRefEntry parameterRef="p"/>
   </EntryList>
  </SequenceContainer>
 </ContainerSet>
</TelemetryMetaData>"#
        ),
    )
}

#[test]
fn a_1_2_members_hexadecimal_initial_value_reads_as_its_value() {
    // XTCE 1.2 allows 0x, 0o and 0b in an integer member's initialValue
    // (1213-055), which XTCE 1.3's schema refuses.
    let older = cli(&pair(NS12, "0x02"), &["--dump-model"]);
    let newer = cli(&pair(NS13, "2"), &["--dump-model"]);
    assert_eq!(older.0, 0, "{}", older.2);
    assert_eq!(older, newer);
}

/// A relative time of seconds as a 64-bit float, with a warning range
/// in the units given.
///
/// # Arguments
///
/// * `ns`    - The XTCE namespace.
/// * `units` - The timeUnits of its StaticAlarmRanges.
///
/// # Returns
///
/// The document.
fn time_alarm(ns: &str, units: &str) -> String {
    doc(
        ns,
        &format!(
            r#"<TelemetryMetaData>
 <ParameterTypeSet>
  <RelativeTimeParameterType name="Ps">
   <Encoding>
    <FloatDataEncoding sizeInBits="64"/>
   </Encoding>
   <DefaultAlarm>
    <StaticAlarmRanges rangeForm="inside" timeUnits="{units}">
     <WarningRange minInclusive="1" maxInclusive="2"/>
    </StaticAlarmRanges>
   </DefaultAlarm>
  </RelativeTimeParameterType>
 </ParameterTypeSet>
 <ParameterSet>
  <Parameter name="ps" parameterTypeRef="Ps"/>
 </ParameterSet>
 <ContainerSet>
  <SequenceContainer name="Packet">
   <EntryList>
    <ParameterRefEntry parameterRef="ps"/>
   </EntryList>
  </SequenceContainer>
 </ContainerSet>
</TelemetryMetaData>"#
        ),
    )
}

#[test]
fn a_1_2_static_time_alarms_picoseconds_reads() {
    // XTCE 1.2 spells picoseconds picoSeconds in a time alarm's static
    // ranges as in its change-per-second ones.
    let older = dump(&time_alarm(NS12, "picoSeconds"), &[]);
    let newer = dump(&time_alarm(NS13, "picoseconds"), &[]);
    assert_eq!(older.0, 0, "{}", older.2);
    assert_eq!(older, newer);
}
