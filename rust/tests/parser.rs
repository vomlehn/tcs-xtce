//! Tests of the tcs-xtce parser's command line, its size report and its
//! Rust, C and Python generators: ported from the Python's
//! `python/tests/compiler/` (`test_cli.py`, `test_report.py`, `test_emit.py`
//! and `test_compile.py`), where they test what the command does rather
//! than how the Python does it.

use std::path::{Path, PathBuf};

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

use support::{assert_compiles, demo, demo_readings, have_cc, run_python};
use tcs_xtce::cli::run;
use tcs_xtce::emit::c;
use tcs_xtce::emit::python;
use tcs_xtce::emit::rust::emit;
use tcs_xtce::report::{report, rows, Row};
use tcsxtce_parse::model::Mission;
use xtce::{command, compile, space, NS};

/// Runs the command line. A run that reads the demo mission is given the
/// demo's readings first, as the Makefile gives them, so that the test's
/// own `--resolve-open` items, given later, win.
///
/// # Arguments
///
/// * `args` - The arguments.
///
/// # Returns
///
/// The exit status, standard output and standard error.
fn tcs_xtce(args: &[&str]) -> (i32, String, String) {
    let mut argv: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    if args.contains(&demo().as_str()) {
        argv.insert(0, format!("--resolve-open={}", demo_readings()));
    }
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let status = run(&argv, &mut out, &mut err);
    (
        status,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

/// Runs the command line on the demo mission and reads what it wrote.
///
/// # Arguments
///
/// * `args` - The arguments after the input and output.
///
/// # Returns
///
/// The generated code.
///
/// # Panics
///
/// If the command fails.
fn generate(args: &[&str]) -> String {
    let d = tempfile::tempdir().unwrap();
    let out = d.path().join("out");
    let o = out.to_string_lossy().into_owned();
    let demo = demo();
    let mut all = vec![demo.as_str(), o.as_str()];
    all.extend(args);
    let (status, _, err) = tcs_xtce(&all);
    assert_eq!(status, 0, "{err}");
    std::fs::read_to_string(out).unwrap()
}

/// Says whether a word is in text, at word boundaries, as the Python's
/// `\b` regular expressions find it.
///
/// # Arguments
///
/// * `text` - The text.
/// * `word` - The word.
///
/// # Returns
///
/// Whether it is there.
fn has_word(text: &str, word: &str) -> bool {
    let w =
        |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    text.match_indices(word).any(|(i, _)| {
        !w(text[..i].chars().next_back())
            && !w(text[i + word.len()..].chars().next())
    })
}

/// Says whether tcs-xtce-format is still placeholders that leave text
/// as it is, so that what depends on layout can't be tested yet.
///
/// # Returns
///
/// Whether it is.
fn placeholder_layout() -> bool {
    tcs_xtce_format::textwrap::wrap("a b", 1, "", "").len() == 1
}

/// Writes the three documents of a mission split as Yamcs's PUS example
/// is: data types, a packet header and command that build on them, and an
/// application's packets that build on both.
///
/// # Arguments
///
/// * `dir` - The directory to write them into.
///
/// # Returns
///
/// Their paths: `dt.xtce`, `hdr.xtce` and `app.xtce`.
fn split_mission(dir: &Path) -> Vec<String> {
    let types = space(
        "dt",
        r#"<ParameterTypeSet>
             <IntegerParameterType name="U8" signed="false">
               <IntegerDataEncoding sizeInBits="8"/>
             </IntegerParameterType></ParameterTypeSet>"#,
        r#"<ArgumentTypeSet>
             <IntegerArgumentType name="U8" signed="false">
               <IntegerDataEncoding sizeInBits="8"/>
             </IntegerArgumentType></ArgumentTypeSet>"#,
    );
    let cmd = command(
        "Cmd",
        r#"<Argument name="Op" argumentTypeRef="/dt/U8"/>"#,
        r#"<ArgumentRefEntry argumentRef="Op"/>"#,
    )
    .replace("<MetaCommand ", r#"<MetaCommand abstract="true" "#);
    let header = space(
        "hdr",
        r#"<ParameterSet>
             <Parameter name="Id" parameterTypeRef="/dt/U8"/>
           </ParameterSet>
           <ContainerSet>
             <SequenceContainer name="Packet" abstract="true">
               <EntryList><ParameterRefEntry parameterRef="Id"/></EntryList>
             </SequenceContainer>
           </ContainerSet>"#,
        &format!("<MetaCommandSet>{cmd}</MetaCommandSet>"),
    );
    // The application's references: an absolute path, and relative paths
    // that climb with ..
    let app = space(
        "app",
        r#"<ParameterSet>
             <Parameter name="Temp" parameterTypeRef="../dt/U8"/>
           </ParameterSet>
           <ContainerSet>
             <SequenceContainer name="Status">
               <EntryList><ParameterRefEntry parameterRef="Temp"/>
               </EntryList>
               <BaseContainer containerRef="../hdr/Packet">
                 <RestrictionCriteria>
                   <Comparison parameterRef="/hdr/Id" value="5"/>
                 </RestrictionCriteria>
               </BaseContainer>
             </SequenceContainer>
           </ContainerSet>"#,
        r#"<MetaCommandSet>
             <MetaCommand name="Ping">
               <BaseMetaCommand metaCommandRef="/hdr/Cmd">
                 <ArgumentAssignmentList>
                   <ArgumentAssignment argumentName="Op" argumentValue="1"/>
                 </ArgumentAssignmentList>
               </BaseMetaCommand>
             </MetaCommand>
           </MetaCommandSet>"#,
    );
    let mut names = Vec::new();
    for (name, text) in [("dt", types), ("hdr", header), ("app", app)] {
        let p: PathBuf = dir.join(format!("{name}.xtce"));
        std::fs::write(&p, text).unwrap();
        names.push(p.to_string_lossy().into_owned());
    }
    names
}

#[test]
fn rust_without_dynamic_allocation() {
    let text = generate(&["--lang", "rust", "--dynamic-allocations", "false"]);
    for t in [
        "pk::FixedVec<",
        "pk::FixedString<",
        "pk::FixedBytes<",
        "read_fixed_string::<",
    ] {
        assert!(text.contains(t), "{t}");
    }
    // Nothing that allocates: the heap-backed types and text building.
    for w in ["Vec", "String", "to_string", "to_vec", "Box"] {
        assert!(!has_word(&text, w), "{w}");
    }
    assert!(!text.contains("format!"));
}

#[test]
fn rust_defaults_to_dynamic_allocation() {
    let text = generate(&["--lang", "rust"]);
    assert_eq!(
        text,
        generate(&["--lang", "rust", "--dynamic-allocations", "true"])
    );
    assert!(text.contains("Vec<"));
    assert!(!text.contains("pk::Fixed"));
}

#[test]
fn python_needs_dynamic_allocation() {
    let demo = demo();
    let (status, _, err) = tcs_xtce(&[
        &demo,
        "-",
        "--lang",
        "python",
        "--dynamic-allocations",
        "false",
    ]);
    assert_eq!(status, 2);
    assert!(err.contains("not available for --lang python"), "{err}");
}

#[test]
fn allocations_are_true_or_false() {
    let demo = demo();
    let (status, _, err) = tcs_xtce(&[
        &demo,
        "-",
        "--lang",
        "rust",
        "--dynamic-allocations",
        "no",
    ]);
    assert_eq!(status, 2);
    assert!(err.contains("invalid choice: 'no'"), "{err}");
}

#[test]
fn several_documents() {
    let d = tempfile::tempdir().unwrap();
    let names = split_mission(d.path());
    let mut args: Vec<&str> = names.iter().map(String::as_str).collect();
    // Its documents name each other's items by absolute paths starting
    // with a root's name (undefined 101).
    args.extend(["--resolve-open", "absolute-path:root-named"]);
    args.extend(["-", "--lang", "rust"]);
    let (status, out, err) = tcs_xtce(&args);
    assert_eq!((status, err.as_str()), (0, ""));
    let head = "// @generated automatically by tcs-xtce from dt.xtce, \
                hdr.xtce, app.xtce\n// (SpaceSystems 'dt', 'hdr', 'app').\n";
    assert!(placeholder_layout() || out.starts_with(head), "{out}");
    assert!(out.contains("change the XTCE documents instead"));
    assert!(out.contains("pub struct Status"));
    assert!(out.contains("pub struct Ping"));
    // Without the document of types, references fail, and the error names
    // no one file.
    let mut args: Vec<&str> = names[1..].iter().map(String::as_str).collect();
    args.extend(["-", "--lang", "rust"]);
    let (status, _, err) = tcs_xtce(&args);
    assert_eq!(status, 1);
    assert!(err.starts_with("tcs-xtce: issues in the XTCE"), "{err}");
    // Each issue says where in which file its definition is.
    let hdr = format!("{}: 2:14: unresolved parameter type", names[1]);
    assert!(err.contains(&hdr), "{err}");
}

#[test]
fn resolve_open() {
    // Given more than once, a later resolution winning, and named in the
    // generated header.
    let demo = demo();
    for lang in ["rust", "python"] {
        let (status, out, _) = tcs_xtce(&[
            &demo,
            "-",
            "--lang",
            lang,
            "--resolve-open=overlap:runtime-error",
            "--resolve-open",
            "unused-bits:must-be-zero,overlap:overwrite",
        ]);
        assert_eq!(status, 0);
        // The header's lines joined, as it wraps the list where it can.
        let head: String = out.chars().take(4000).collect();
        let head = head.replace("\n// ", "").replace("\n# ", "");
        assert!(head.contains("unused-bits:must-be-zero"), "{head}");
        assert!(head.contains("overlap:overwrite"), "{head}");
        assert!(!head.contains("overlap:runtime-error"), "{head}");
        let (status, _, err) = tcs_xtce(&[
            &demo,
            "-",
            "--lang",
            lang,
            "--resolve-open=overlap=reject",
        ]);
        assert_eq!(status, 2);
        assert!(err.contains("is not issue:resolution"), "{err}");
    }
    // An empty value, and an empty item anywhere in one, are refused.
    for (bad, says) in [
        (
            "--resolve-open=overlap:overwrite,,unused-bits:unchecked",
            "item 2",
        ),
        ("--resolve-open=,overlap:overwrite", "item 1"),
        ("--resolve-open=overlap:overwrite,", "item 2"),
        ("--resolve-open=", "a value is empty"),
    ] {
        let (status, _, err) = tcs_xtce(&[&demo, "-", "--lang", "rust", bad]);
        assert_eq!(status, 2, "{bad}");
        assert!(err.contains("--resolve-open"), "{bad}: {err}");
        assert!(err.contains(says), "{bad}: {err}");
    }
}

#[test]
fn allow_behaviour() {
    // Kinds, given more than once, and all; in a build with the
    // behaviour feature, the demo's calibrators are read either way.
    let demo = demo();
    for given in [
        &["--allow-behaviour=calibrators,alarms"][..],
        &["--allow-behaviour", "verifiers", "--allow-behaviour=all"],
    ] {
        let mut args = vec![demo.as_str(), "-", "--lang", "rust"];
        args.extend(given);
        let (status, _, err) = tcs_xtce(&args);
        assert_eq!(status, 0, "{err}");
    }
    let arg = "--allow-behaviour=alarm";
    let (status, _, err) = tcs_xtce(&[&demo, "-", "--lang", "rust", arg]);
    assert_eq!(status, 2);
    assert!(err.contains("is not a kind of behaviour"), "{err}");
    assert!(err.contains("alarms, algorithms, calibrators"), "{err}");
    // Items separated by a comma and one space are accepted.
    let arg = "--allow-behaviour=alarms, verifiers";
    let (status, _, err) = tcs_xtce(&[&demo, "-", "--lang", "rust", arg]);
    assert_eq!(status, 0, "{err}");
    // An empty value, and an empty item anywhere in one, are refused.
    for (bad, says) in [
        ("--allow-behaviour=alarms,,verifiers", "item 2"),
        ("--allow-behaviour=,alarms", "item 1"),
        ("--allow-behaviour=alarms,", "item 2"),
        ("--allow-behaviour=", "a value is empty"),
    ] {
        let (status, _, err) = tcs_xtce(&[&demo, "-", "--lang", "rust", bad]);
        assert_eq!(status, 2, "{bad}");
        assert!(err.contains("--allow-behaviour"), "{bad}: {err}");
        assert!(err.contains(says), "{bad}: {err}");
    }
}

#[test]
fn match_implementation_refuses_empty_values_and_items() {
    let demo = demo();
    for (bad, says) in [
        (
            "--match-implementation=aggregate-array:yamcs,,json-initial:yamcs",
            "item 2",
        ),
        ("--match-implementation=,aggregate-array:yamcs", "item 1"),
        ("--match-implementation=aggregate-array:yamcs,", "item 2"),
        ("--match-implementation=", "a value is empty"),
    ] {
        let (status, _, err) = tcs_xtce(&[&demo, "-", "--lang", "rust", bad]);
        assert_eq!(status, 2, "{bad}");
        assert!(err.contains("--match-implementation"), "{bad}: {err}");
        assert!(err.contains(says), "{bad}: {err}");
    }
}

#[test]
fn refusals_name_the_option_that_relaxes_them() {
    // The library names its own settings; the command line names its
    // options instead, for a refusal of the documents and of a value
    // given to an option.
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("none.xtce");
    std::fs::write(
        &path,
        "<SpaceSystem name=\"S\"><TelemetryMetaData/></SpaceSystem>",
    )
    .unwrap();
    let doc = path.to_string_lossy().into_owned();
    let (status, _, err) = tcs_xtce(&[&doc, "-", "--lang", "rust"]);
    assert_eq!(status, 1, "{err}");
    assert!(
        err.contains("or give --match-implementation element-namespace:yamcs"),
        "{err}"
    );
    assert!(!err.contains("Resolutions::"), "{err}");
    let demo = demo();
    let bad = [
        ("--allow-behaviour=alarm", "--allow-behaviour: 'alarm'"),
        ("--resolve-open=nothing:x", "--resolve-open: "),
        (
            "--match-implementation=nothing:x",
            "--match-implementation: ",
        ),
    ];
    for (arg, want) in bad {
        let (status, _, err) = tcs_xtce(&[&demo, "-", "--lang", "rust", arg]);
        assert_eq!(status, 2, "{arg}: {err}");
        assert!(err.contains(want), "{arg}: {err}");
        assert!(!err.contains("::"), "{arg}: {err}");
    }
}

#[test]
fn output_is_not_a_document() {
    // Forgetting OUTPUT must not overwrite the last document.
    let demo = demo();
    assert_eq!(tcs_xtce(&[&demo, &demo, "--lang", "rust"]).0, 2);
    // Nor one spelled the older way.
    assert_eq!(tcs_xtce(&[&demo, "mission.xml", "--lang", "rust"]).0, 2);
}

#[test]
fn size_report_output() {
    let demo = demo();
    let (status, out, _) = tcs_xtce(&[&demo, "--size-report"]);
    assert_eq!(status, 0);
    assert!(
        out.starts_with("Size report for SpaceSystem 'Demo'"),
        "{out}"
    );
    let d = tempfile::tempdir().unwrap();
    let file = d.path().join("report.txt");
    let f = file.to_string_lossy();
    let (status, written, _) = tcs_xtce(&[&demo, &f, "--size-report"]);
    assert_eq!((status, written.as_str()), (0, ""));
    assert_eq!(std::fs::read_to_string(&file).unwrap(), out);
}

#[test]
fn size_report_refuses_what_generating_code_refuses() {
    // A 16-bit sum in an 8-bit field, which check-size:reject, the
    // default, refuses: the report refused it too, unless
    // --skip-unsupported was given, as generating code does.
    let d = tempfile::tempdir().unwrap();
    let file = d.path().join("wide.xtce");
    let doc = xtce::mission(
        r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="A" parameterTypeRef="U8"/>
          <Parameter name="K" parameterTypeRef="U8"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P"><BinaryEncoding><ErrorDetectCorrect>
            <Checksum name="sum16" parameterRef="K"/>
            </ErrorDetectCorrect></BinaryEncoding><EntryList>
            <ParameterRefEntry parameterRef="A"/>
            <ParameterRefEntry parameterRef="K"/>
          </EntryList></SequenceContainer>
        </ContainerSet>"#,
        "",
    );
    std::fs::write(&file, doc).unwrap();
    let f = file.to_string_lossy();
    // The sum is read as octets (incomplete 24), so that check-size's
    // refusal is the one reached.
    let octets = ["--resolve-open", "checksum-sum:octets"];
    for args in [vec!["-", "--lang", "c"], vec!["--size-report"]] {
        let mut all = vec![f.as_ref()];
        all.extend(args);
        all.extend(octets);
        let (status, _, err) = tcs_xtce(&all);
        assert_eq!(status, 1, "{all:?}: {err}");
        assert!(err.contains("check-size:reject rejects it"), "{err}");
    }
    let (status, out, err) = tcs_xtce(&[
        &f,
        "--size-report",
        "--skip-unsupported",
        octets[0],
        octets[1],
    ]);
    assert_eq!(status, 0, "{err}");
    assert!(out.contains("check-size:reject rejects it"), "{out}");
}

#[test]
fn dump_model_output() {
    let demo = demo();
    let (status, out, _) = tcs_xtce(&[&demo, "--dump-model"]);
    assert_eq!(status, 0);
    assert!(out.starts_with("Mission {\n  name: \"Demo\"\n"), "{out}");
    let d = tempfile::tempdir().unwrap();
    let file = d.path().join("demo.model");
    let f = file.to_string_lossy();
    let (status, written, _) = tcs_xtce(&[&demo, &f, "--dump-model"]);
    assert_eq!((status, written.as_str()), (0, ""));
    assert_eq!(std::fs::read_to_string(&file).unwrap(), out);
    // It writes no code, and is not a size report too.
    assert_eq!(tcs_xtce(&[&demo, "--dump-model", "--lang", "c"]).0, 2);
    assert_eq!(tcs_xtce(&[&demo, "--dump-model", "--size-report"]).0, 2);
}

#[test]
fn unchanged_files_are_not_rewritten() {
    let demo = demo();
    let d = tempfile::tempdir().unwrap();
    let file = d.path().join("deeper").join("demo.model");
    let f = file.to_string_lossy();
    assert_eq!(tcs_xtce(&[&demo, &f, "--dump-model"]).0, 0);
    let before = std::fs::metadata(&file).unwrap().modified().unwrap();
    std::thread::sleep(std::time::Duration::from_millis(20));
    assert_eq!(tcs_xtce(&[&demo, &f, "--dump-model"]).0, 0);
    let after = std::fs::metadata(&file).unwrap().modified().unwrap();
    assert_eq!(before, after);
}

#[test]
fn unbounded_binary_is_warned_of() {
    let doc = demo().replace("demo.xtce", "unbounded.xtce");
    let d = tempfile::tempdir().unwrap();
    let file = d.path().join("out.rs");
    let f = file.to_string_lossy();
    let (status, _, err) = tcs_xtce(&[&doc, &f, "--lang", "rust"]);
    assert_eq!(status, 0);
    // The code is written all the same.
    assert!(file.exists());
    // Sized by a 32-bit value with no ValidRange.
    assert!(err.contains("BlobType is binary data with no maximum size"));
    assert!(err.contains("give the size a ValidRange"));
    // Each once, however many packets use the type.
    let lines: Vec<&str> = err.lines().collect();
    let unique: std::collections::HashSet<&&str> = lines.iter().collect();
    assert_eq!(lines.len(), unique.len());
    assert!(lines.iter().all(|x| x.starts_with("tcs-xtce: warning: ")));
}

#[test]
fn fatal_warnings_fail_and_write_nothing() {
    // A document that warns of a value with no maximum size.
    let doc = demo().replace("demo.xtce", "unbounded.xtce");
    let d = tempfile::tempdir().unwrap();
    let file = d.path().join("out.rs");
    let f = file.to_string_lossy();
    let (status, _, err) =
        tcs_xtce(&[&doc, &f, "--lang", "rust", "--fatal-warnings"]);
    assert_eq!(status, 1);
    assert!(!file.exists());
    assert!(err.contains("tcs-xtce: warning: "));
    assert!(err.contains("--fatal-warnings was given: nothing written"));
}

#[test]
fn fatal_warnings_without_warnings() {
    let d = tempfile::tempdir().unwrap();
    let names = split_mission(d.path());
    let mut args: Vec<&str> = names.iter().map(String::as_str).collect();
    args.extend(["--resolve-open", "absolute-path:root-named"]);
    args.extend(["-", "--lang", "rust", "--fatal-warnings"]);
    let (status, out, err) = tcs_xtce(&args);
    assert_eq!((status, err.as_str()), (0, ""));
    assert!(out.contains("pub struct Ping"));
}

#[test]
fn c_never_allocates() {
    assert_eq!(
        generate(&["--lang", "c"]),
        generate(&["--lang", "c", "--dynamic-allocations", "false"])
    );
}

/// The document of the size report's tests: integers with and without a
/// ValidRange, little endian, an enumeration, a boolean, a fixed-size
/// string placed by LocationInContainerInBits, and a command whose
/// argument has a ValidRangeSet.
///
/// # Returns
///
/// The compiled mission.
fn report_mission() -> Mission {
    let tm = r#"
    <ParameterTypeSet>
      <IntegerParameterType name="Count" signed="false">
        <IntegerDataEncoding sizeInBits="32"/>
        <ValidRange minInclusive="0" maxInclusive="1000"/>
      </IntegerParameterType>
      <IntegerParameterType name="Delta">
        <IntegerDataEncoding sizeInBits="16" encoding="twosComplement"/>
        <ValidRange minInclusive="-100" maxInclusive="100"/>
      </IntegerParameterType>
      <IntegerParameterType name="Level">
        <IntegerDataEncoding sizeInBits="16" encoding="twosComplement"/>
        <ValidRange minInclusive="0" maxInclusive="100"/>
      </IntegerParameterType>
      <IntegerParameterType name="Little" signed="false">
        <IntegerDataEncoding sizeInBits="32"
          byteOrder="leastSignificantByteFirst"/>
        <ValidRange minInclusive="0" maxInclusive="300"/>
      </IntegerParameterType>
      <IntegerParameterType name="Open" signed="false">
        <IntegerDataEncoding sizeInBits="16"/>
      </IntegerParameterType>
      <EnumeratedParameterType name="Mode">
        <IntegerDataEncoding sizeInBits="8"/>
        <EnumerationList>
          <Enumeration value="0" label="Off"/>
          <Enumeration value="5" label="On"/>
        </EnumerationList>
      </EnumeratedParameterType>
      <BooleanParameterType name="Flag">
        <IntegerDataEncoding sizeInBits="8"/>
      </BooleanParameterType>
      <StringParameterType name="Name">
        <StringDataEncoding>
          <SizeInBits><Fixed><FixedValue>64</FixedValue></Fixed>
          <TerminationChar>00</TerminationChar></SizeInBits>
        </StringDataEncoding>
      </StringParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="C" parameterTypeRef="Count"/>
      <Parameter name="D" parameterTypeRef="Delta"/>
      <Parameter name="L" parameterTypeRef="Level"/>
      <Parameter name="LE" parameterTypeRef="Little"/>
      <Parameter name="O" parameterTypeRef="Open"/>
      <Parameter name="M" parameterTypeRef="Mode"/>
      <Parameter name="F" parameterTypeRef="Flag"/>
      <Parameter name="N" parameterTypeRef="Name"/>
    </ParameterSet>
    <ContainerSet>
      <SequenceContainer name="Status">
        <EntryList>
          <ParameterRefEntry parameterRef="C"/>
          <ParameterRefEntry parameterRef="D"/>
          <ParameterRefEntry parameterRef="L"/>
          <ParameterRefEntry parameterRef="LE"/>
          <ParameterRefEntry parameterRef="O"/>
          <ParameterRefEntry parameterRef="M"/>
          <ParameterRefEntry parameterRef="F"/>
          <ParameterRefEntry parameterRef="N">
            <LocationInContainerInBits referenceLocation="previousEntry">
              <FixedValue>4</FixedValue>
            </LocationInContainerInBits>
          </ParameterRefEntry>
        </EntryList>
      </SequenceContainer>
    </ContainerSet>"#;
    let tc = format!(
        r#"
    <ArgumentTypeSet>
      <IntegerArgumentType name="Arg" signed="false">
        <IntegerDataEncoding sizeInBits="16"/>
        <ValidRangeSet>
          <ValidRange minInclusive="1" maxInclusive="10"/>
          <ValidRange minInclusive="20" maxInclusive="40"/>
        </ValidRangeSet>
      </IntegerArgumentType>
    </ArgumentTypeSet>
    <MetaCommandSet>{}</MetaCommandSet>"#,
        command(
            "Go",
            r#"<Argument name="A" argumentTypeRef="Arg"/>"#,
            r#"<ArgumentRefEntry argumentRef="A"/>"#
        )
    );
    compile(&space("Sat", tm, &tc))
}

/// Makes the size report's rows for one of a mission's packets.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `ident` - The packet's generated name.
///
/// # Returns
///
/// Its rows.
fn rows_of(m: &Mission, ident: &str) -> Vec<Row> {
    let n = m
        .nodes
        .iter()
        .find(|n| n.get(&m.recs).ident == ident)
        .unwrap();
    rows(n, &m.recs)
}

#[test]
fn report_fields() {
    let m = report_mission();
    let got: Vec<(String, i64, Option<i64>)> = rows_of(&m, "Status")
        .into_iter()
        .map(|r| (r.name, r.bits, r.need))
        .collect();
    let want = [
        ("C", 32, Some(10)), // 0..1000
        ("D", 16, Some(8)),  // -100..100, two's complement
        ("L", 16, Some(7)),  // 0..100: unsigned would do
        // 0..300 needs 9 bits, little endian or not
        ("LE", 32, Some(9)),
        ("O", 16, None),   // no ValidRange
        ("M", 8, Some(3)), // values 0..5
        ("F", 8, Some(1)), // boolean
        ("N", 64, None),   // fixed-size string: flagged, no figure
    ];
    let want: Vec<(String, i64, Option<i64>)> = want
        .iter()
        .map(|(n, b, w)| (n.to_string(), *b, *w))
        .collect();
    assert_eq!(got, want);
    let rs = rows_of(&m, "Status");
    let note = |name: &str| &rs.iter().find(|r| r.name == name).unwrap().note;
    assert!(note("L").contains("as unsigned"));
    assert!(note("N").contains("padded"));
}

#[test]
fn report_argument_range_set() {
    let m = report_mission();
    let rs = rows_of(&m, "Go");
    assert_eq!(rs.len(), 1);
    assert_eq!((rs[0].bits, rs[0].need), (16, Some(6))); // 1..40
}

#[test]
fn report_text() {
    let text = report(&report_mission());
    assert!(text.contains("4 bits are skipped by location offsets or padding"));
    // 32+16+16+32+16+8+8 = 128 bits of integers etc. save
    // 22+8+9+23+5+7 = 74.
    assert!(text.contains("right-sized fields save 74 bits"));
    assert!(text.contains("/Sat/Status: 25 -> 16 bytes"));
    assert!(text.contains("/Sat/Go: 2 -> 1 byte"));
    assert!(text.contains("1 integer types have no ValidRange"));
}

/// A packet whose Data, 8193 blocks of the largest field, 64 KiB, takes
/// more than 512 MiB: too much to count in bits in a 32-bit usize.
fn huge() -> String {
    format!(
        r#"<SpaceSystem xmlns="{NS}" name="Sat">
<TelemetryMetaData>
  <ParameterTypeSet>
    <BinaryParameterType name="Block"><BinaryDataEncoding><SizeInBits>
      <FixedValue>524288</FixedValue>
    </SizeInBits></BinaryDataEncoding></BinaryParameterType>
    <ArrayParameterType name="Blocks" arrayTypeRef="Block"><DimensionList>
      <Dimension><StartingIndex><FixedValue>0</FixedValue></StartingIndex>
      <EndingIndex><FixedValue>8192</FixedValue></EndingIndex></Dimension>
    </DimensionList></ArrayParameterType>
  </ParameterTypeSet>
  <ParameterSet>
    <Parameter name="Data" parameterTypeRef="Blocks"/>
  </ParameterSet>
  <ContainerSet>
    <SequenceContainer name="Big"><EntryList>
      <ParameterRefEntry parameterRef="Data"/>
    </EntryList></SequenceContainer>
  </ContainerSet>
</TelemetryMetaData></SpaceSystem>"#
    )
}

/// A meta-command with arguments but no command container, which has
/// nothing to read or write.
fn no_entries() -> String {
    format!(
        r#"<SpaceSystem xmlns="{NS}" name="Sat"><CommandMetaData>
  <ArgumentTypeSet>
    <IntegerArgumentType name="U8"><IntegerDataEncoding sizeInBits="8"/>
    </IntegerArgumentType>
  </ArgumentTypeSet>
  <MetaCommandSet>
    <MetaCommand name="Base">
      <ArgumentList><Argument name="Op" argumentTypeRef="U8"/></ArgumentList>
    </MetaCommand>
    <MetaCommand name="Child">
      <BaseMetaCommand metaCommandRef="Base">
        <ArgumentAssignmentList>
          <ArgumentAssignment argumentName="Op" argumentValue="1"/>
        </ArgumentAssignmentList>
      </BaseMetaCommand>
      <ArgumentList><Argument name="A" argumentTypeRef="U8"/></ArgumentList>
      <CommandContainer name="ChildC">
        <EntryList><ArgumentRefEntry argumentRef="A"/></EntryList>
      </CommandContainer>
    </MetaCommand>
  </MetaCommandSet>
</CommandMetaData></SpaceSystem>"#
    )
}

#[test]
fn rust_refuses_a_narrow_usize() {
    let code = emit(&compile(&huge()), "test.xtce", true);
    assert!(code.contains(
        "const _: () = assert!(536936448u64 <= usize::MAX as u64 / 8, \
         \"/Sat/Big is too large for this usize\");"
    ));
}

#[test]
fn small_packets_have_no_check() {
    let code = emit(&compile(&no_entries()), "test.xtce", true);
    assert!(!code.contains("usize::MAX as u64 / 8"));
    // A packet without entries reads and writes nothing.
    assert!(code.contains("let _ = data;"));
    assert!(code.contains("let _ = w;"));
}

#[test]
fn c_compiles_without_warnings() {
    if !have_cc() {
        return;
    }
    let code = c::emit(&compile(&no_entries()), "test.xtce", None).unwrap();
    assert_compiles(&code, &["c", "c++"]);
}

#[test]
fn c_refuses_a_narrow_size_t() {
    let code = c::emit(&compile(&huge()), "test.xtce", None).unwrap();
    assert!(code.contains(
        "#if SIZE_MAX / 8 < sat_Big_MAX_BYTES\n\
         #error \"/Sat/Big is too large for this size_t\"\n\
         #endif"
    ));
}

#[test]
fn c_compiles_with_a_wide_size_t() {
    if !have_cc() {
        return;
    }
    let code = c::emit(&compile(&huge()), "test.xtce", None).unwrap();
    assert_compiles(&code, &["c"]);
}

#[test]
fn small_c_packets_have_no_check() {
    let code = c::emit(&compile(&no_entries()), "test.xtce", None).unwrap();
    assert!(!code.contains("SIZE_MAX / 8"));
}

#[test]
fn c_storage() {
    // An array whose count, N - 1 + 1, N's ValidRange bounds to 5.
    let tm = r#"
        <ParameterTypeSet>
          <IntegerParameterType name="Small" signed="false">
            <IntegerDataEncoding sizeInBits="8"/>
            <ValidRange minInclusive="0" maxInclusive="5"/>
          </IntegerParameterType>
          <IntegerParameterType name="U16" signed="false">
            <IntegerDataEncoding sizeInBits="16"/>
          </IntegerParameterType>
          <ArrayParameterType name="A" arrayTypeRef="U16">
            <DimensionList><Dimension>
              <StartingIndex><FixedValue>0</FixedValue></StartingIndex>
              <EndingIndex><DynamicValue>
                <ParameterInstanceRef parameterRef="N"/>
                <LinearAdjustment slope="1" intercept="-1"/>
              </DynamicValue></EndingIndex>
            </Dimension></DimensionList>
          </ArrayParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="N" parameterTypeRef="Small"/>
          <Parameter name="Arr" parameterTypeRef="A"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P"><EntryList>
            <ParameterRefEntry parameterRef="N"/>
            <ArrayParameterRefEntry parameterRef="Arr"/>
          </EntryList></SequenceContainer>
        </ContainerSet>"#;
    let m = compile(&space("Sat", tm, ""));
    let header = c::emit(&m, "t.xtce", None).unwrap();
    assert!(header.contains("typedef struct sat_uint16_list5 {"));
    assert!(header.contains("uint16_t data[5];"));
}

#[test]
fn python_compiles() {
    // A meta-command with arguments but no command container once left
    // an empty Python function body.
    let code = python::emit(&compile(&no_entries()), "test.xtce").unwrap();
    assert!(code.contains("def encode_into(self, w: pk.BitWriter) -> None:"));
    run_python(
        &code,
        "compile(open(sys.path[1] + '/sat.py').read(), 'sat.py', 'exec')",
    );
}

#[test]
fn a_yamcs_initial_value_is_the_default() {
    // Yamcs's PUS document: <Argument name="ackflags"
    // argumentTypeRef="/dt/uint4" initialValue="7"/>.
    let tc = r#"<ArgumentTypeSet><IntegerArgumentType name="uint4"
        signed="false"><IntegerDataEncoding sizeInBits="4"/>
      </IntegerArgumentType></ArgumentTypeSet><MetaCommandSet>"#
        .to_string()
        + &command(
            "pus-tc",
            r#"<Argument name="ackflags" argumentTypeRef="uint4"
               initialValue="7"/>"#,
            r#"<ArgumentRefEntry argumentRef="ackflags"/>"#,
        )
        + "</MetaCommandSet>";
    let code =
        python::emit(&compile(&space("Sat", "", &tc)), "sat.xtce").unwrap();
    assert!(code.contains("ackflags: int = 7"), "{code}");
    if let Some(out) =
        run_python(&code, "import sat; print(sat.PusTc().ackflags)")
    {
        assert_eq!(out.trim(), "7");
    }
}

#[test]
fn python_round_trips_the_demo_mission() {
    // The generated module runs: each packet that encodes with its
    // defaults decodes, and encodes again to the same bytes.
    let code = generate(&["--lang", "python"]);
    let script = "import sat\n\
        for c in sat.__all__:\n\
        \x20   k = getattr(sat, c)\n\
        \x20   if isinstance(k, type) and issubclass(k, sat.pk.Packet):\n\
        \x20       p = k()\n\
        \x20       try:\n\
        \x20           data = p.to_bytes()\n\
        \x20       except sat.pk.PacketError:\n\
        \x20           continue\n\
        \x20       q, n = k.decode_prefix(data)\n\
        \x20       assert n == len(data), c\n\
        \x20       assert q.to_bytes() == data, c\n\
        \x20       q.describe()\n\
        \x20       print(c)\n";
    if let Some(out) = run_python(&code, script) {
        assert!(!out.is_empty(), "no packet round-tripped");
    }
}

/// The start tag of a test document's root SpaceSystem, named Sat.
const SAT: &str =
    r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214" name="Sat">"#;

/// Runs the command line on documents it can't compile.
///
/// # Arguments
///
/// * `dir`  - Where to write the documents.
/// * `docs` - Each document's file name and text.
///
/// # Returns
///
/// Each document's path, and what the command wrote to standard error.
///
/// # Panics
///
/// If the command doesn't fail as for an issue or something unsupported.
fn refused(dir: &Path, docs: &[(&str, &str)]) -> (Vec<String>, String) {
    let mut paths = Vec::new();
    for (name, text) in docs {
        let p = dir.join(name);
        std::fs::write(&p, text).unwrap();
        paths.push(p.to_string_lossy().into_owned());
    }
    let mut args: Vec<&str> = paths.iter().map(String::as_str).collect();
    // tcs-xtce 0's defaults, which these tests were written for.
    args.extend(["-", "--lang", "rust", "--resolve-open=all:tcsxtce-0"]);
    let (status, _, err) = tcs_xtce(&args);
    assert_eq!(status, 1, "{err}");
    (paths, err)
}

#[test]
fn a_name_given_twice_says_where_both_are() {
    // A MetaCommand's CommandContainer is in the namespace of the
    // ContainerSet: the second definition is placed, and the first named.
    let doc = [
        SAT,
        "<TelemetryMetaData><ContainerSet>",
        r#"  <SequenceContainer name="CCSDSPacket"><EntryList/>"#,
        "  </SequenceContainer></ContainerSet></TelemetryMetaData>",
        "<CommandMetaData><MetaCommandSet>",
        r#"  <MetaCommand name="Go"><ArgumentList>"#,
        r#"    <Argument name="A" argumentTypeRef="T"/>"#,
        r#"    <Argument name="B" argumentTypeRef="T"/></ArgumentList>"#,
        r#"    <CommandContainer name="CCSDSPacket"><EntryList/>"#,
        "    </CommandContainer></MetaCommand>",
        "</MetaCommandSet></CommandMetaData></SpaceSystem>",
    ]
    .join("\n");
    let d = tempfile::tempdir().unwrap();
    let (p, err) = refused(d.path(), &[("sat.xtce", &doc)]);
    let want = format!(
        "{0}: 9:5: SpaceSystem /Sat: two containers are named \
         'CCSDSPacket' (the other at {0}: 3:3)",
        p[0]
    );
    assert!(err.contains(&want), "{err}");
    // Two arguments of a meta-command: the check against the schema,
    // whose key ArgumentNameKey refuses the second, comes first.
    let doc = doc.replace(r#""B""#, r#""A""#).replace("CCSDSPacket", "C");
    let (p, err) = refused(d.path(), &[("go.xtce", &doc)]);
    let want = format!(
        "{0}: 8: <Argument> is identified by 'A', as an earlier one is",
        p[0]
    );
    assert!(err.contains(&want), "{err}");
}

#[test]
fn two_roots_of_one_name_say_where_both_are() {
    let doc = format!("{SAT}</SpaceSystem>");
    let d = tempfile::tempdir().unwrap();
    let (p, err) = refused(d.path(), &[("a.xtce", &doc), ("b.xtce", &doc)]);
    let want = format!(
        "{}: 1:1: two documents have the root SpaceSystem 'Sat' (the other \
         at {}: 1:1)",
        p[1], p[0]
    );
    assert!(err.contains(&want), "{err}");
}

#[test]
fn issues_and_refusals_say_where_they_are() {
    // Each document, and where in it its message must say it is.
    let cases = [
        (
            vec![
                SAT,
                "<TelemetryMetaData><ParameterTypeSet>",
                r#"  <IntegerParameterType name="a.b"/>"#,
                "</ParameterTypeSet></TelemetryMetaData></SpaceSystem>",
            ],
            // The check against the schema refuses it as the document is
            // read, and a reading error gives its line alone.
            "3: attribute name of <IntegerParameterType> is \"a.b\", \
             which isn't a name",
        ),
        (
            vec![
                SAT,
                "<TelemetryMetaData><ContainerSet>",
                r#"  <SequenceContainer name="P"><EntryList/>"#,
                r#"  <BaseContainer containerRef="Q"/></SequenceContainer>"#,
                r#"  <SequenceContainer name="Q"><EntryList/>"#,
                r#"  <BaseContainer containerRef="P"/></SequenceContainer>"#,
                "</ContainerSet></TelemetryMetaData></SpaceSystem>",
            ],
            "3:3: container inheritance loop through /Sat/P",
        ),
        (
            vec![
                SAT,
                "<TelemetryMetaData><ParameterTypeSet>",
                r#"<IntegerParameterType name="AT" signed="false">"#,
                r#"<IntegerDataEncoding sizeInBits="8"/><DefaultAlarm>"#,
                r#"<ChangeAlarmRanges spanOfInterestInSeconds="10">"#,
                r#"<WarningRange maxInclusive="3"/></ChangeAlarmRanges>"#,
                "</DefaultAlarm></IntegerParameterType></ParameterTypeSet>",
                "<ParameterSet>",
                r#"<Parameter name="A" parameterTypeRef="AT"/>"#,
                "</ParameterSet><ContainerSet>",
                r#"  <SequenceContainer name="P"><EntryList>"#,
                r#"<ParameterRefEntry parameterRef="A"/></EntryList>"#,
                "</SequenceContainer></ContainerSet></TelemetryMetaData>",
                "</SpaceSystem>",
            ],
            "11:3: /Sat/P: alarm of A: type /Sat/AT: its \
             ChangeAlarmRanges of a change per second has a \
             spanOfInterestInSeconds other than 0",
        ),
    ];
    let d = tempfile::tempdir().unwrap();
    for (lines, want) in cases {
        let (p, err) = refused(d.path(), &[("sat.xtce", &lines.join("\n"))]);
        assert!(err.contains(&format!("{}: {want}", p[0])), "{err}");
    }
}
