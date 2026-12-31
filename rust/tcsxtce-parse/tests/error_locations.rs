//! Each kind of error that reading a mission gives says where each of its
//! issues is as fields: the document, by its place and its name, and the
//! line and column, counted in characters; and nothing, where an issue
//! has no place.

use std::io::Write;

use tcsxtce_parse::compile::compile_documents;
use tcsxtce_parse::dynxtce::{
    numbered, DocumentName, Error, Issue, Mission, Position,
};
use tcsxtce_parse::resolve::Resolutions;
use tcsxtce_parse::Document;

/// A document with an issue in each of two containers: each holds a
/// parameter that doesn't exist. The containers start at lines 4 and 7,
/// column 3.
const TWO_ISSUES: &str = r#"<SpaceSystem
    xmlns="http://www.omg.org/spec/XTCE/20250214" name="Sat">
  <TelemetryMetaData><ContainerSet>
  <SequenceContainer name="P"><EntryList>
  <ParameterRefEntry parameterRef="Nope"/></EntryList>
  </SequenceContainer>
  <SequenceContainer name="Q"><EntryList>
  <ParameterRefEntry parameterRef="Gone"/></EntryList>
  </SequenceContainer>
</ContainerSet></TelemetryMetaData></SpaceSystem>
"#;

/// A document that isn't well-formed XML: its second line's start tag is
/// never closed, which the reader finds where the tag starts, at line 2,
/// column 1.
const NOT_XML: &str = "<SpaceSystem \
    xmlns=\"http://www.omg.org/spec/XTCE/20250214\" name=\"Sat\">\n\
    <TelemetryMetaData\n";

/// Gives an issue's place.
///
/// # Arguments
///
/// * `i` - The issue.
///
/// # Returns
///
/// Its document's place and name, and its line and column, if it has
/// them.
fn place(i: &Issue) -> (usize, String, Option<(usize, usize)>) {
    let at = i.location.as_ref().unwrap_or_else(|| panic!("{i}"));
    (
        at.document,
        at.name.to_string(),
        at.position.map(|p| (p.line, p.column)),
    )
}

#[test]
fn a_read_error_gives_the_name_a_caller_chose() {
    let e = Mission::read_from([("mine", NOT_XML.as_bytes())]).unwrap_err();
    assert!(matches!(e, Error::Read(_)), "{e:?}");
    assert_eq!(e.issues().len(), 1);
    assert_eq!(
        place(&e.issues()[0]),
        (0, "mine".into(), Some((2, 1))),
        "{e}"
    );
    assert!(e.to_string().starts_with("mine: 2:1: "), "{e}");
}

#[test]
fn a_read_error_gives_the_path_of_a_file() {
    let mut f = tempfile::NamedTempFile::new().unwrap();
    f.write_all(NOT_XML.as_bytes()).unwrap();
    let path = f.path().to_path_buf();
    let e = Mission::read_from([(
        DocumentName::file(&path),
        std::fs::File::open(&path).unwrap(),
    )])
    .unwrap_err();
    let name = path.display().to_string();
    assert_eq!(place(&e.issues()[0]), (0, name.clone(), Some((2, 1))));
    assert!(e.to_string().starts_with(&format!("{name}: 2:1: ")), "{e}");
}

#[test]
fn a_read_error_without_a_line_still_names_its_document() {
    // A reader that fails has read no line.
    struct Failing;
    impl std::io::Read for Failing {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("the disk is gone"))
        }
    }
    let e = Mission::read_from([
        (
            DocumentName::new("first"),
            &mut TWO_ISSUES.as_bytes() as &mut dyn std::io::Read,
        ),
        (DocumentName::standard_input(), &mut Failing),
    ])
    .unwrap_err();
    assert_eq!(
        place(&e.issues()[0]),
        (1, "standard input".into(), None),
        "{e}"
    );
    assert!(
        e.to_string().starts_with("standard input: read failed"),
        "{e}"
    );
}

#[test]
fn readers_alone_are_numbered() {
    let e = Mission::read_from(numbered([TWO_ISSUES.as_bytes(), b"<x"]))
        .unwrap_err();
    assert_eq!(place(&e.issues()[0]).0, 1, "{e}");
    assert_eq!(place(&e.issues()[0]).1, "document 2", "{e}");
}

#[test]
fn an_invalid_error_lists_each_issue_and_its_place() {
    let e =
        Mission::read_from([("sat.xtce", TWO_ISSUES.as_bytes())]).unwrap_err();
    let Error::Invalid(r) = &e else {
        panic!("not refused as an issue: {e:?}");
    };
    assert_eq!(r.heading(), Some("issues in the XTCE documents:"));
    let issues = e.issues();
    assert_eq!(issues.len(), 2, "{e}");
    assert_eq!(place(&issues[0]), (0, "sat.xtce".into(), Some((4, 3))));
    assert_eq!(place(&issues[1]), (0, "sat.xtce".into(), Some((7, 3))));
    assert!(issues[0].message.contains("'Nope'"), "{e}");
    assert!(issues[1].message.contains("'Gone'"), "{e}");
    assert!(!issues[0].message.contains("sat.xtce"), "{e}");
    assert_eq!(
        e.to_string(),
        format!(
            "issues in the XTCE documents:\n  sat.xtce: 4:3: {}\n  \
             sat.xtce: 7:3: {}",
            issues[0].message, issues[1].message
        )
    );
}

#[test]
fn an_unsupported_error_gives_its_place() {
    // Importing a BlockMetaCommand isn't implemented.
    let text = r#"<SpaceSystem name="Sat"
    xmlns="http://www.omg.org/spec/XTCE/20250214">
  <CommandMetaData><MetaCommandSet>
    <MetaCommandRef>Far/B</MetaCommandRef>
  </MetaCommandSet></CommandMetaData>
  <SpaceSystem name="Far"><CommandMetaData><MetaCommandSet>
    <MetaCommand name="Noop"/>
    <BlockMetaCommand name="B"><MetaCommandStepList>
      <MetaCommandStep metaCommandRef="Noop"/>
    </MetaCommandStepList></BlockMetaCommand>
  </MetaCommandSet></CommandMetaData></SpaceSystem>
</SpaceSystem>
"#;
    let e = Mission::read_from([("blocks", text.as_bytes())]).unwrap_err();
    assert!(matches!(e, Error::Unsupported(_)), "{e:?}");
    let i = e
        .issues()
        .iter()
        .find(|i| i.message.contains("importing a block"))
        .unwrap_or_else(|| panic!("{e}"));
    let (doc, name, at) = place(i);
    assert_eq!((doc, name.as_str()), (0, "blocks"), "{e}");
    assert!(at.is_some(), "{e}");
}

#[test]
fn a_cycle_gives_the_document_and_line_that_closes_it() {
    // B's reference closes the loop, so the error is placed at its
    // MetaCommandSet: in b.xtce, line 3.
    let space = |name: &str, other: &str, gap: usize| {
        format!(
            r#"<SpaceSystem name="{name}"
    xmlns="http://www.omg.org/spec/XTCE/20250214">{}
  <CommandMetaData><MetaCommandSet>
    <MetaCommandRef>/{other}/X</MetaCommandRef>
  </MetaCommandSet></CommandMetaData>
</SpaceSystem>"#,
            "\n".repeat(gap)
        )
    };
    let (a, b) = (space("A", "B", 4), space("B", "A", 0));
    // Each names the other's root by an absolute path (undefined 101).
    let e = Mission::read_from_with(
        [("a.xtce", a.as_bytes()), ("b.xtce", b.as_bytes())],
        &Resolutions::parse(["absolute-path:root-named"]).unwrap(),
    )
    .unwrap_err();
    assert!(matches!(e, Error::Cycle(_)), "{e:?}");
    let (doc, name, at) = place(&e.issues()[0]);
    assert_eq!((doc, name.as_str()), (1, "b.xtce"), "{e}");
    assert_eq!(at.map(|a| a.0), Some(3), "{e}");
    assert!(e.to_string().starts_with("b.xtce: 3:"), "{e}");
}

#[test]
fn an_issue_with_no_document_has_no_place() {
    // Compiled with no documents' names or lines, nothing says where.
    let doc = Document::from_bytes(TWO_ISSUES.as_bytes()).unwrap();
    let e = compile_documents(vec![&doc.root], false, Resolutions::default())
        .unwrap_err();
    assert_eq!(e.issues().len(), 2, "{e}");
    assert!(e.issues().iter().all(|i| i.location.is_none()), "{e}");
}

#[test]
fn a_position_counts_characters_not_bytes() {
    // The comment's two-byte characters come before the issue on its
    // line: its column counts each as one.
    let text = TWO_ISSUES.replace(
        "  <SequenceContainer name=\"P\">",
        "<!--éé--><SequenceContainer name=\"P\">",
    );
    let e = Mission::read_from([("utf8", text.as_bytes())]).unwrap_err();
    let at = e.issues()[0].location.as_ref().unwrap().position;
    assert_eq!(
        at,
        Some(Position {
            line: 4,
            column: 10
        }),
        "{e}"
    );
}

#[test]
fn a_place_known_by_its_line_alone_is_given_with_no_column() {
    // The schema refuses the bogus attribute on line 3; the DOCTYPE
    // stops tcs-xtce's own reader from finding its column, so the issue
    // is at line 3 with column 0, written as `NAME: 3: `.
    let text = "<!DOCTYPE SpaceSystem>\n\
        <SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20250214\"\n \
        name=\"Sat\" bogus=\"1\"/>\n";
    let e = Mission::read_from([("mine", text.as_bytes())]).unwrap_err();
    assert_eq!(
        place(&e.issues()[0]),
        (0, "mine".into(), Some((3, 0))),
        "{e}"
    );
    assert!(e.to_string().starts_with("mine: 3: "), "{e}");
}
