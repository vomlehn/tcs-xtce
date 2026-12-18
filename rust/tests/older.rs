//! Tests of reading XTCE 1.2 and 1.1 documents: each is converted to XTCE
//! 1.3 and read, an older document giving what its 1.3 equivalent gives;
//! a point where the older version is open is refused under `reject` and
//! read by its reading otherwise; messages name the lines of the document
//! as it was written; and `--match-implementation
//! element-namespace:yamcs` still reads one by its elements' names alone.
//!
//! The conversion needs OMG's XTCE schemas, which `make test-rust` fetches
//! into references/ first.

use tcs_xtce::cli::run;

/// The namespace of XTCE 1.2.
const NS12: &str = "http://www.omg.org/spec/XTCE/20180204";

/// The namespace of XTCE 1.3.
const NS13: &str = "http://www.omg.org/spec/XTCE/20250214";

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
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("mission.xtce");
    std::fs::write(&path, text).unwrap();
    let mut argv: Vec<String> = opts.iter().map(|o| o.to_string()).collect();
    argv.push("--dump-containers".to_string());
    argv.push(path.to_string_lossy().into_owned());
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let status = run(&argv, &mut out, &mut err);
    (
        status,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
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
    assert!(err.contains("Reading XTCE 1.2 and 1.1"), "{err}");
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
fn yamcs_element_namespace_still_reads_by_names_alone() {
    // Read by its elements' names, as before, the 1.2 document isn't
    // converted, so its slope left out is 1.3's default, not refused.
    let (status, _, err) = dump(
        &sized(NS12, ""),
        &["--match-implementation", "element-namespace:yamcs"],
    );
    assert_eq!(status, 0, "{err}");
}
