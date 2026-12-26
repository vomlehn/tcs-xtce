//! Tests that every document is checked against OMG's XTCE 1.3 schema,
//! with libxml2, before it is read: each kind of problem libxml2 reports
//! is put into plain words, at its place, every place refused is listed,
//! the schema is looked for first where `--schema-dir` says, and a
//! reference to a one-character name's index or member is accepted, as
//! the schema's description of the type says (contradictory 92).

mod xtce;

use tcsxtce_parse::resolve::Resolutions;
use tcsxtce_parse::xml::Error;
use tcsxtce_parse::Document;
use xtce::{mission, NS};

/// A parameter type U8 and parameters P and Q of it, and a container S
/// of them, for the documents below.
const BASE: &str = r#"<ParameterTypeSet>
      <IntegerParameterType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="P" parameterTypeRef="U8"/>
      <Parameter name="Q" parameterTypeRef="U8"/>
    </ParameterSet>
    <ContainerSet>
      <SequenceContainer name="S">
        <EntryList>
          <ParameterRefEntry parameterRef="P"/>
        </EntryList>
      </SequenceContainer>
    </ContainerSet>"#;

/// Makes the base document with one thing in it changed.
///
/// # Arguments
///
/// * `from` - What to change, which must be in [`BASE`].
/// * `to`   - What it becomes.
///
/// # Returns
///
/// The document.
fn with(from: &str, to: &str) -> String {
    assert!(BASE.contains(from), "{from} isn't in the base document");
    mission(&BASE.replacen(from, to, 1), "")
}

/// Reads a document that must be refused.
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Returns
///
/// The error.
fn refused(text: &str) -> Error {
    match Document::read_at(text.as_bytes(), None, &Resolutions::default()) {
        Ok(_) => panic!("read, though it breaks the schema:\n{text}"),
        Err(e) => e,
    }
}

/// Finds the line a piece of a document starts on.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `piece` - What to find in it.
///
/// # Returns
///
/// The line, from 1.
fn line_of(text: &str, piece: &str) -> usize {
    let at = text.find(piece).expect("the piece is in the document");
    text[..at].matches('\n').count() + 1
}

#[test]
fn the_base_document_is_valid() {
    let read = Document::read_at(
        mission(BASE, "").as_bytes(),
        None,
        &Default::default(),
    );
    assert!(read.is_ok(), "{:?}", read.err());
}

#[test]
fn each_kind_of_problem_is_put_in_plain_words_at_its_place() {
    // Each case: what to change, what it becomes, where the refusal is
    // (the start of the element named), and what it must say.
    let cases: &[(&str, &str, &str, &[&str])] = &[
        // XML_SCHEMAV_ELEMENT_CONTENT: an element out of place.
        (
            "<ContainerSet>",
            "<Foo/><ContainerSet>",
            "<Foo/>",
            &[
                "<Foo> isn't allowed here, in <TelemetryMetaData>",
                "expects one of <ContainerSet>",
                "move <Foo> to where the schema allows it",
            ],
        ),
        // XML_SCHEMAV_ELEMENT_CONTENT: a required element missing.
        (
            r#"<SequenceContainer name="S">"#,
            r#"<SequenceContainer name="E"></SequenceContainer>
      <SequenceContainer name="S">"#,
            r#"<SequenceContainer name="E">"#,
            &["<SequenceContainer> ends too soon", "<EntryList> next"],
        ),
        // XML_SCHEMAV_CVC_COMPLEX_TYPE_3_2_1: an attribute not allowed.
        (
            r#"<Parameter name="Q""#,
            r#"<Parameter bogus="1" name="Q""#,
            r#"<Parameter bogus"#,
            &[
                "<Parameter> has an attribute bogus",
                "doesn't allow on <Parameter>: remove it",
            ],
        ),
        // XML_SCHEMAV_CVC_COMPLEX_TYPE_4: a required attribute missing.
        (
            r#"name="Q" parameterTypeRef="U8""#,
            r#"name="Q""#,
            r#"<Parameter name="Q""#,
            &[
                "<Parameter> has no parameterTypeRef attribute",
                "add parameterTypeRef=\"...\"",
            ],
        ),
        // XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_1: not a value of the type.
        (
            r#"signed="false""#,
            r#"signed="yes""#,
            "<IntegerParameterType",
            &[
                "attribute signed of <IntegerParameterType> is \"yes\"",
                "which isn't true, false, 1 or 0",
                "correct the value",
            ],
        ),
        (
            r#"sizeInBits="8""#,
            r#"sizeInBits="x""#,
            "<IntegerDataEncoding",
            &["is \"x\", which isn't a whole number from 1 to"],
        ),
        // XML_SCHEMAV_CVC_MININCLUSIVE_VALID.
        (
            r#"sizeInBits="8""#,
            r#"sizeInBits="0""#,
            "<IntegerDataEncoding",
            &[
                "attribute sizeInBits of <IntegerDataEncoding> is 0",
                "less than 1",
                "write 1 or more",
            ],
        ),
        // XML_SCHEMAV_CVC_ENUMERATION_VALID.
        (
            r#"sizeInBits="8""#,
            r#"sizeInBits="8" encoding="foo""#,
            "<IntegerDataEncoding",
            &[
                "attribute encoding of <IntegerDataEncoding> is \"foo\"",
                "unsigned, signMagnitude, twosComplement",
                "write one of those",
            ],
        ),
        // XML_SCHEMAV_CVC_PATTERN_VALID.
        (
            r#"<Parameter name="Q""#,
            r#"<Parameter name="a b""#,
            r#"<Parameter name="a b""#,
            &[
                "attribute name of <Parameter> is \"a b\"",
                "which isn't a name: one or more characters",
            ],
        ),
        // XML_SCHEMAV_CVC_COMPLEX_TYPE_2_3: text among elements.
        (
            "<ParameterSet>",
            "<ParameterSet>hello",
            "<ParameterSet>",
            &["<ParameterSet> holds text", "remove the text"],
        ),
        // XML_SCHEMAV_CVC_IDC: a key broken.
        (
            r#"<Parameter name="Q""#,
            r#"<Parameter name="P""#,
            r#"<Parameter name="P" parameterTypeRef="U8"/>
    </ParameterSet>"#,
            &[
                "<Parameter> is identified by 'P', as an earlier one is",
                "give it a name of its own",
            ],
        ),
    ];
    for (from, to, at, says) in cases {
        let text = with(from, to);
        let e = refused(&text);
        for s in *says {
            assert!(e.message.contains(s), "{to}: wants {s:?} in {e}");
        }
        assert_eq!(e.line, line_of(&text, at), "{to}: {e}");
        assert!(!e.message.contains("libxml2 says"), "{to}: {e}");
    }
}

#[test]
fn a_root_no_declaration_matches_is_refused() {
    // XML_SCHEMAV_CVC_ELT_1.
    let text = format!(r#"<Foo xmlns="{NS}" name="X"/>"#);
    let e = refused(&text);
    assert!(
        e.message.contains("root element is <Foo>")
            && e.message.contains("only <SpaceSystem>"),
        "{e}"
    );
}

#[test]
fn an_element_that_must_be_empty_is_refused_with_content() {
    // XML_SCHEMAV_CVC_COMPLEX_TYPE_2_1: ValidRange has attributes alone.
    let e = refused(&with(
        r#"<IntegerDataEncoding sizeInBits="8"/>"#,
        r#"<IntegerDataEncoding sizeInBits="8"/>
        <ValidRange minInclusive="0" maxInclusive="9">x</ValidRange>"#,
    ));
    assert!(
        e.message.contains("<ValidRange> has content")
            && e.message.contains("writing it as <ValidRange/>"),
        "{e}"
    );
}

#[test]
fn a_prefixed_document_is_named_as_written() {
    let text = format!(
        r#"<xtce:SpaceSystem xmlns:xtce="{NS}" name="S">
  <xtce:TelemetryMetaData><xtce:Bogus/></xtce:TelemetryMetaData>
</xtce:SpaceSystem>"#
    );
    let e = refused(&text);
    assert!(
        e.message.contains(
            "<xtce:Bogus> isn't allowed here, in \
                            <xtce:TelemetryMetaData>"
        ),
        "{e}"
    );
    assert_eq!((e.line, e.column), (2, 27), "{e}");
}

#[test]
fn every_place_refused_is_listed() {
    let text = with(r#"signed="false""#, r#"signed="yes""#)
        .replace(r#"sizeInBits="8""#, r#"sizeInBits="0""#);
    let e = refused(&text);
    assert!(e.message.contains("signed"), "{e}");
    assert!(e.message.contains("and 1 more place the XTCE 1.3"), "{e}");
    let second = line_of(&text, "<IntegerDataEncoding");
    assert!(
        e.message.contains(&format!(
            "line {second}, column 9: attribute sizeInBits"
        )),
        "{e}"
    );
}

#[test]
fn a_follow_on_complaint_at_a_place_already_refused_is_left_out() {
    // A name the pattern refuses leaves the key over names without a
    // value there, which libxml2 reports again; that says nothing more.
    let e =
        refused(&with(r#"<Parameter name="Q""#, r#"<Parameter name="a b""#));
    assert!(!e.message.contains("more place"), "{e}");
}

#[test]
fn malformed_xml_is_refused_in_the_readers_own_words() {
    // libxml2 can't read it; tcs-xtce's own reader says why, as before.
    let text = mission(BASE, "").replace("</SpaceSystem>", "</SpaceSystm>");
    let e = refused(&text);
    assert!(e.message.contains("does not match"), "{e}");
}

#[test]
fn the_schema_is_looked_for_first_where_schema_dir_says() {
    // A schema there whose only root is <Other> refuses every XTCE
    // document, so a refusal shows that it was the one used.
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("xtce-1.3.xsd"),
        format!(
            r#"<schema xmlns="http://www.w3.org/2001/XMLSchema"
                 targetNamespace="{NS}"><element name="Other"/></schema>"#
        ),
    )
    .unwrap();
    let mut r = Resolutions::default();
    r.set_schema_dir(Some(dir.path().to_path_buf()));
    let text = mission(BASE, "");
    let e = Document::read_at(text.as_bytes(), None, &r).unwrap_err();
    assert!(e.message.contains("root element is <SpaceSystem>"), "{e}");
    // Without it, the checkout's schema is found, which allows it.
    let mut r = Resolutions::default();
    r.set_schema_dir(Some(dir.path().join("none")));
    assert!(Document::read_at(text.as_bytes(), None, &r).is_ok());
}

#[test]
fn a_schema_libxml2_cant_use_is_refused_saying_what_to_do() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("xtce-1.3.xsd"), "<html>Not found").unwrap();
    let mut r = Resolutions::default();
    r.set_schema_dir(Some(dir.path().to_path_buf()));
    let e =
        Document::read_at(mission(BASE, "").as_bytes(), None, &r).unwrap_err();
    assert!(
        e.message.contains("isn't a schema libxml2 can use")
            && e.message.contains("download it again"),
        "{e}"
    );
}

#[test]
fn a_one_character_name_may_have_an_index_or_a_member() {
    // Contradictory 92: ExpandedNameReferenceWithPathType's pattern, read
    // literally, refuses these; its description allows them, and
    // tcs-xtce follows the description, as libxml2 does.
    let check = |value: &str| {
        let text =
            with(r#"parameterRef="P""#, &format!(r#"parameterRef="{value}""#));
        let doc = tcsxtce_parse::xml::decode(text.as_bytes()).unwrap();
        tcsxtce_parse::validate::check(
            &doc,
            tcsxtce_parse::validate::Version::V1_3,
            &Resolutions::default(),
            None,
        )
    };
    for ok in ["T[2]", "T.m", "T[2].m", "T[2][3]"] {
        assert!(check(ok).is_ok(), "{ok}: {:?}", check(ok));
    }
    for bad in ["T[x]", "a:b"] {
        assert!(check(bad).is_err(), "{bad} was accepted");
    }
}

#[test]
fn the_callback_reader_checks_too() {
    let text = with(r#"signed="false""#, r#"signed="yes""#);
    let mut tree = tcsxtce_parse::handler::Tree;
    let e = tcsxtce_parse::handler::parse(text.as_bytes(), &mut tree)
        .err()
        .expect("refused");
    assert!(e.message.contains("attribute signed"), "{e}");
}

#[test]
fn an_included_files_problem_is_given_in_that_file() {
    let dir = tempfile::tempdir().unwrap();
    let inner = format!(
        "<SpaceSystem xmlns=\"{NS}\" name=\"Inner\">\n\
         <TelemetryMetaData>\n<Bogus/>\n</TelemetryMetaData>\n</SpaceSystem>\n"
    );
    std::fs::write(dir.path().join("inner.xtce"), inner).unwrap();
    let top = format!(
        "<SpaceSystem xmlns=\"{NS}\" name=\"Top\" \
         xmlns:xi=\"http://www.w3.org/2001/XInclude\">\n\
         <xi:include href=\"inner.xtce\"/>\n</SpaceSystem>\n"
    );
    let path = dir.path().join("top.xtce");
    std::fs::write(&path, &top).unwrap();
    let r = Resolutions::parse(["xinclude:xml"]).unwrap();
    let e = Document::read_at(top.as_bytes(), Some(&path), &r).unwrap_err();
    assert!(e.message.contains("inner.xtce at 3:1"), "{e}");
    assert!(e.message.contains("<Bogus> isn't allowed here"), "{e}");
    assert_eq!(e.line, 2, "{e}");
}

/// Each document from the ref-pattern branch's tests of the schema's
/// facets, with a value its type refuses, with where the value is.
///
/// # Returns
///
/// The cases, as (document, what the refusal names).
fn facet_cases() -> Vec<(String, &'static str)> {
    let u8_p = r#"<ParameterTypeSet>
      <IntegerParameterType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet><Parameter name="P" parameterTypeRef="U8"/></ParameterSet>"#;
    let command = |args: &str, entry: &str, rest: &str| {
        let args = if args.is_empty() {
            String::new()
        } else {
            format!("<ArgumentList>{args}</ArgumentList>")
        };
        mission(
            u8_p,
            &format!(
                r#"<ArgumentTypeSet><IntegerArgumentType name="A8">
                     <IntegerDataEncoding sizeInBits="8"/>
                   </IntegerArgumentType></ArgumentTypeSet>
                   <MetaCommandSet><MetaCommand name="C">{args}
                     <CommandContainer name="CC"><EntryList>{entry}</EntryList>
                     </CommandContainer>{rest}</MetaCommand></MetaCommandSet>"#
            ),
        )
    };
    let with_p = |more: &str| mission(&format!("{u8_p}{more}"), "");
    vec![
        (
            mission(
                r#"<ParameterTypeSet><IntegerParameterType name="a:b">
                   <IntegerDataEncoding sizeInBits="8"/>
                   </IntegerParameterType></ParameterTypeSet>"#,
                "",
            ),
            "attribute name of <IntegerParameterType> is \"a:b\"",
        ),
        (
            mission(
                &u8_p.replace(
                    "parameterTypeRef=\"U8\"",
                    "parameterTypeRef=\"ops:U8\"",
                ),
                "",
            ),
            "attribute parameterTypeRef of <Parameter> is \"ops:U8\"",
        ),
        (
            with_p(
                r#"<ContainerSet><SequenceContainer name="S"><EntryList>
                   <ParameterRefEntry parameterRef="ops:P"/>
                   </EntryList></SequenceContainer></ContainerSet>"#,
            ),
            "attribute parameterRef of <ParameterRefEntry> is \"ops:P\"",
        ),
        (
            command(
                r#"<Argument name="A" argumentTypeRef="A8"/>"#,
                r#"<ArgumentRefEntry argumentRef="ops:A"/>"#,
                "",
            ),
            "attribute argumentRef of <ArgumentRefEntry> is \"ops:A\"",
        ),
        (
            mission(
                u8_p,
                "<MetaCommandSet><MetaCommandRef>ops:C</MetaCommandRef>\
                 </MetaCommandSet>",
            ),
            "the text of <MetaCommandRef> is \"ops:C\"",
        ),
        (
            mission(
                r#"<ParameterTypeSet><IntegerParameterType name="U8">
                   <IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
                   <PolynomialCalibrator>
                   <Term coefficient="2" exponent="-1"/>
                   </PolynomialCalibrator></DefaultCalibrator>
                   </IntegerDataEncoding></IntegerParameterType>
                   </ParameterTypeSet>"#,
                "",
            ),
            "attribute exponent of <Term> is -1",
        ),
        (
            mission(
                r#"<ParameterTypeSet><IntegerParameterType name="U16">
                   <IntegerDataEncoding sizeInBits="16" byteOrder="0,16"/>
                   </IntegerParameterType></ParameterTypeSet>"#,
                "",
            ),
            "attribute byteOrder of <IntegerDataEncoding> is \"0,16\"",
        ),
        (
            with_p(
                r#"<ContainerSet><SequenceContainer name="S"
                     idlePattern="0xZZ"><EntryList/>
                   </SequenceContainer></ContainerSet>"#,
            ),
            "attribute idlePattern of <SequenceContainer> is \"0xZZ\"",
        ),
        (
            command(
                "",
                "",
                r#"<VerifierSet><ExecutionVerifier name="E">
                     <Comparison parameterRef="P" value="1"/>
                     <CheckWindow timeToStopChecking="PT1S"/>
                     <PercentComplete><FixedValue>101</FixedValue>
                     </PercentComplete></ExecutionVerifier></VerifierSet>"#,
            ),
            "the text of <FixedValue> is 101",
        ),
    ]
}

#[test]
fn each_value_the_facets_refuse_is_refused() {
    for (text, says) in facet_cases() {
        let e = refused(&text);
        assert!(e.message.contains(says), "wants {says:?} in {e}");
    }
}

#[test]
fn each_value_the_facets_allow_is_read() {
    // The same places, with values the facets allow.
    for (text, says) in facet_cases() {
        let fixed = text
            .replace(r#"name="a:b""#, r#"name="ab""#)
            .replace("ops:", "")
            .replace(r#"exponent="-1""#, r#"exponent="1""#)
            .replace(r#"byteOrder="0,16""#, r#"byteOrder="1,0""#)
            .replace("0xZZ", "0x7F")
            .replace(">101<", ">100<");
        let read =
            Document::read_at(fixed.as_bytes(), None, &Resolutions::default());
        assert!(read.is_ok(), "{says}: {:?}", read.err());
    }
}
