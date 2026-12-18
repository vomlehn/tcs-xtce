//! Tests of the points where XTCE 1.2 is open or means something XTCE 1.3
//! says otherwise, met in reading a 1.2 document: each open point is
//! refused under `reject`, its default, where its readings differ, and
//! read by each reading as the hand-written 1.3 equivalent is; each
//! difference with a 1.3 equivalent reads as that equivalent does.
//!
//! The conversion needs OMG's XTCE schemas, which `make test-rust` fetches
//! into references/ first.

use tcs_xtce::cli::run;

/// The namespace of XTCE 1.2.
const NS12: &str = "http://www.omg.org/spec/XTCE/20180204";

/// The namespace of XTCE 1.3.
const NS13: &str = "http://www.omg.org/spec/XTCE/20250214";

/// A document: a SpaceSystem in a namespace, holding some XTCE.
///
/// # Arguments
///
/// * `ns`     - The XTCE namespace.
/// * `inside` - What the SpaceSystem holds.
///
/// # Returns
///
/// The document.
fn doc(ns: &str, inside: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <SpaceSystem xmlns=\"{ns}\" name=\"Demo\">\n{inside}\n\
         </SpaceSystem>\n"
    )
}

/// Runs the command line on a document, dumping something.
///
/// # Arguments
///
/// * `text` - The document.
/// * `opts` - Options before the file, the dump option among them.
///
/// # Returns
///
/// The exit status, standard output and standard error.
fn cli(text: &str, opts: &[&str]) -> (i32, String, String) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("mission.xtce");
    std::fs::write(&path, text).unwrap();
    let mut argv: Vec<String> = opts.iter().map(|o| o.to_string()).collect();
    argv.push(path.to_string_lossy().into_owned());
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let status = run(&argv, &mut out, &mut err);
    (
        status,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

/// Checks that a 1.2 document is refused by default, naming a point.
///
/// # Arguments
///
/// * `text`    - The 1.2 document.
/// * `opts`    - Options before the file.
/// * `tag`     - The point's tag, which the refusal must name.
/// * `offered` - The readings the refusal must offer; none for a point
///               tcs-xtce has no reading of, which it must say.
fn refused(text: &str, opts: &[&str], tag: &str, offered: &[&str]) {
    let (status, _, err) = cli(text, opts);
    assert_eq!(status, 1, "{err}");
    assert!(err.contains(&format!("{tag}:reject")), "{err}");
    if offered.is_empty() {
        assert!(err.contains("tcs-xtce has no reading of it"), "{err}");
    }
    for r in offered {
        assert!(err.contains(r), "{err}");
    }
}

/// Checks that a 1.2 document reads as its 1.3 equivalent does.
///
/// # Arguments
///
/// * `older` - The 1.2 document.
/// * `newer` - The 1.3 equivalent.
/// * `opts`  - Options before the file, for both.
fn same(older: &str, newer: &str, opts: &[&str]) {
    let a = cli(older, opts);
    let b = cli(newer, opts);
    assert_eq!(a.0, 0, "{}", a.2);
    assert_eq!(a, b);
}

/// A telemetry algorithm with one input constant.
///
/// # Arguments
///
/// * `constant` - The Constant's attributes, written out.
///
/// # Returns
///
/// What the SpaceSystem holds.
fn algorithm(constant: &str) -> String {
    format!(
        r#" <TelemetryMetaData>
  <ParameterTypeSet>
   <IntegerParameterType name="U8" signed="false">
    <IntegerDataEncoding sizeInBits="8"/>
   </IntegerParameterType>
  </ParameterTypeSet>
  <ParameterSet>
   <Parameter name="n" parameterTypeRef="U8"/>
  </ParameterSet>
  <AlgorithmSet>
   <CustomAlgorithm name="Alg">
    <AlgorithmText language="python">pass</AlgorithmText>
    <InputSet>
     <Constant{constant}/>
    </InputSet>
   </CustomAlgorithm>
  </AlgorithmSet>
 </TelemetryMetaData>"#
    )
}

#[test]
fn a_1_2_constant_without_a_name_is_refused() {
    let text = doc(NS12, &algorithm(r#" value="3""#));
    refused(&text, &["--dump-model"], "v12-constant-name", &[]);
}

#[test]
fn a_1_2_constant_with_a_name_reads_as_1_3() {
    let c = r#" constantName="k" value="3""#;
    same(
        &doc(NS12, &algorithm(c)),
        &doc(NS13, &algorithm(c)),
        &["--dump-model"],
    );
}
