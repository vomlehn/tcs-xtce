//! Tests that every document is checked against OMG's XTCE 1.3 schema,
//! with libxml2, before it is read: each kind of problem libxml2 reports
//! is put into plain words, at its place, every place refused is listed,
//! the schema is looked for first where `--schema-dir` says, and a
//! reference to a one-character name's index or member is left by the
//! check to `--resolve-open path-short-name` (contradictory 89).

mod xtce;

use tcsxtce_parse::resolve::Resolutions;
use tcsxtce_parse::validate::{self, Version};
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

/// Checks a document that the schema must refuse against it, as reading
/// it does first.
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Returns
///
/// The refusal, in the schema's words.
fn refused(text: &str) -> Error {
    let doc = tcsxtce_parse::xml::decode(text.as_bytes()).unwrap();
    match validate::check(&doc, Version::V1_3, &Resolutions::default(), None) {
        Ok(()) => panic!("checked, though it breaks the schema:\n{text}"),
        Err(validate::Refusal::Invalid(i)) => i.error(),
        Err(
            validate::Refusal::Unreadable(e) | validate::Refusal::Refused(e),
        ) => e,
    }
}

/// Reads a document that must be refused, as a program does.
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Returns
///
/// The error.
fn read_refused(text: &str) -> Error {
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
    // The second is at its attribute, on the line of its element.
    let second = line_of(&text, "<IntegerDataEncoding");
    let line = text.lines().nth(second - 1).unwrap();
    let column = line.find("sizeInBits").unwrap() + 1;
    assert!(
        e.message.contains(&format!(
            "line {second}, column {column}: attribute sizeInBits"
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
    let e = read_refused(&text);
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
fn a_one_character_name_with_an_index_or_a_member_is_left_to_a_reading() {
    // Contradictory 89: ExpandedNameReferenceWithPathType's pattern, read
    // literally, refuses these, and its description allows them. libxml2
    // accepts them, so the check does, and path-short-name decides.
    let text = |value: &str| {
        with(r#"parameterRef="P""#, &format!(r#"parameterRef="{value}""#))
    };
    let check = |value: &str| {
        let t = text(value);
        let doc = tcsxtce_parse::xml::decode(t.as_bytes()).unwrap();
        validate::check(&doc, Version::V1_3, &Resolutions::default(), None)
            .is_ok()
    };
    let any_name = Resolutions::parse(["path-short-name:any-name"]).unwrap();
    for short in ["T[2]", "T.m", "T[2].m", "T[2][3]"] {
        assert!(check(short), "{short} was refused by the check");
        let e = read_refused(&text(short));
        assert!(e.message.contains("path-short-name"), "{short}: {e}");
        let read = Document::read_at(text(short).as_bytes(), None, &any_name);
        assert!(read.is_ok(), "{short}: {:?}", read.err());
    }
    for bad in ["T[x]", "a:b"] {
        assert!(!check(bad), "{bad} was accepted by the check");
    }
}

#[test]
fn the_callback_reader_checks_too() {
    let text = with(r#"signed="false""#, r#"signed="yes""#);
    let mut tree = tcsxtce_parse::handler::Tree;
    let e = tcsxtce_parse::handler::parse(text.as_bytes(), &mut tree)
        .expect_err("refused");
    assert!(e.message.contains("attribute signed"), "{e}");
}

#[test]
fn an_included_files_problem_is_given_in_that_file() {
    let dir = tempfile::tempdir().unwrap();
    let inner = format!(
        "<SpaceSystem xmlns=\"{NS}\" name=\"Inner\">\n\
         <TelemetryMetaData><ParameterTypeSet>\n\
         <IntegerParameterType name=\"T\"><IntegerDataEncoding \
         sizeInBits=\"0\"/>\n</IntegerParameterType></ParameterTypeSet>\n\
         </TelemetryMetaData></SpaceSystem>\n"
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
    assert!(e.message.contains("inner.xtce at 3:"), "{e}");
    assert!(
        e.message.contains("sizeInBits of <IntegerDataEncoding>"),
        "{e}"
    );
    assert_eq!(e.line, 2, "{e}");
}

#[test]
fn the_readers_own_words_lead_where_it_refuses_the_same_element() {
    // The reader refuses <Foo> as the schema does, in its own words; the
    // schema's other refusal follows.
    let text = with("<ContainerSet>", "<Foo/><ContainerSet>")
        .replace(r#"sizeInBits="8""#, r#"sizeInBits="0""#);
    let e = read_refused(&text);
    assert!(e.message.starts_with("unexpected element <Foo>"), "{e}");
    assert_eq!(e.line, line_of(&text, "<Foo/>"), "{e}");
    assert!(e.message.contains("and 1 more place the XTCE 1.3"), "{e}");
    assert!(e.message.contains("attribute sizeInBits"), "{e}");
    assert!(!e.message.contains("<Foo> isn't allowed here"), "{e}");
}

#[test]
fn the_schemas_words_stand_where_the_reader_refuses_elsewhere_or_not() {
    // The reader takes sizeInBits="0" (a later check refuses it), so the
    // schema's words are given.
    let e = read_refused(&with(r#"sizeInBits="8""#, r#"sizeInBits="0""#));
    assert!(e.message.contains("attribute sizeInBits of"), "{e}");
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

/// Encodes text as UTF-16, little-endian, with its byte order mark.
///
/// # Arguments
///
/// * `text` - The text.
///
/// # Returns
///
/// Its bytes.
fn utf16(text: &str) -> Vec<u8> {
    let mut b = vec![0xFF, 0xFE];
    for u in text.encode_utf16() {
        b.extend(u.to_le_bytes());
    }
    b
}

#[test]
fn a_utf16_document_is_checked_as_its_utf8_twin_is() {
    let decl = "<?xml version='1.0' encoding='UTF-16'?>";
    let good = format!("{decl}{}", mission(BASE, ""));
    let r = Resolutions::default();
    let read = Document::read_at(&utf16(&good), None, &r);
    assert!(read.is_ok(), "{:?}", read.err());
    let bad = good.replace(r#"sizeInBits="8""#, r#"sizeInBits="0""#);
    let e = Document::read_at(&utf16(&bad), None, &r).unwrap_err();
    assert!(e.message.contains("is 0, less than 1"), "{e}");
    // A document in no namespace isn't checked, whatever its encoding,
    // as no schema says what it may hold.
    let plain = format!("{decl}<SpaceSystem name='a'/>");
    let read = Document::read_at(&utf16(&plain), None, &r);
    assert!(read.is_ok(), "{:?}", read.err());
}

/// XTCE 1.2's namespace, which an XTCE 1.2 document's elements are in.
const NS_1_2: &str = "http://www.omg.org/spec/XTCE/20180204";

/// Makes a prefixed document of one parameter type, in a version's
/// namespace, its type's element at column 4 of line 6.
///
/// # Arguments
///
/// * `ns`    - The namespace its elements are in.
/// * `attrs` - What goes after the type's `signed` attribute.
/// * `child` - What goes in the type after its encoding.
///
/// # Returns
///
/// The document.
fn prefixed(ns: &str, attrs: &str, child: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<xtce:SpaceSystem xmlns:xtce="{ns}"
    name="Demo">
 <xtce:TelemetryMetaData>
  <xtce:ParameterTypeSet>
   <xtce:IntegerParameterType name="U8" signed="false"{attrs}>
    <xtce:IntegerDataEncoding sizeInBits="8"/>{child}
   </xtce:IntegerParameterType>
  </xtce:ParameterTypeSet>
 </xtce:TelemetryMetaData>
</xtce:SpaceSystem>
"#
    )
}

/// Checks a document that a version's schema must refuse against it.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `version` - The version whose schema it is checked against.
///
/// # Returns
///
/// The refusal, in the schema's words.
fn refused_by(text: &str, version: Version) -> Error {
    let doc = tcsxtce_parse::xml::decode(text.as_bytes()).unwrap();
    match validate::check(&doc, version, &Resolutions::default(), None) {
        Ok(()) => panic!("checked, though it breaks the schema:\n{text}"),
        Err(validate::Refusal::Invalid(i)) => i.error(),
        Err(
            validate::Refusal::Unreadable(e) | validate::Refusal::Refused(e),
        ) => e,
    }
}

#[test]
fn an_attribute_refused_is_placed_at_its_column_in_either_version() {
    // libxml2 gives a schema error a line and no column: the column is
    // found from the node it names, in an XTCE 1.2 document as in an
    // XTCE 1.3 one (it was column 1 in XTCE 1.2's).
    for (ns, version) in [(NS_1_2, Version::V1_2), (NS, Version::V1_3)] {
        let text = prefixed(ns, r#" bogus="1""#, "");
        let e = refused_by(&text, version);
        let line = text.lines().nth(5).unwrap();
        let column = line.find("bogus").unwrap() + 1;
        assert_eq!((e.line, e.column), (6, column), "{e}");
        assert!(
            e.message
                .contains("<xtce:IntegerParameterType> has an attribute bogus"),
            "{e}"
        );
    }
}

#[test]
fn an_element_refused_is_placed_at_its_column_in_either_version() {
    for (ns, version) in [(NS_1_2, Version::V1_2), (NS, Version::V1_3)] {
        let text = prefixed(ns, "", "\n    <xtce:Bogus/>");
        let e = refused_by(&text, version);
        assert_eq!((e.line, e.column), (8, 5), "{e}");
        assert!(e.message.contains("<xtce:Bogus> isn't allowed"), "{e}");
    }
}

#[test]
fn a_place_whose_element_cant_be_found_is_given_by_its_line_alone() {
    // A DOCTYPE stops tcs-xtce's own reader, so the element libxml2
    // names can't be found to give its column: each place is given by
    // the line libxml2 gives, with no column (it was given column 1, a
    // column guessed at).
    let text = prefixed(NS, r#" bogus="1""#, "")
        .replacen(
            "<xtce:SpaceSystem",
            "<!DOCTYPE xtce:SpaceSystem>\n<xtce:SpaceSystem",
            1,
        )
        .replacen(r#"sizeInBits="8"/>"#, r#"sizeInBits="8" other="2"/>"#, 1);
    let e = refused_by(&text, Version::V1_3);
    assert_eq!((e.line, e.column), (7, 0), "{e}");
    assert!(e.to_string().starts_with("7: <"), "{e}");
    assert!(e.message.contains("has an attribute bogus"), "{e}");
    assert!(e.message.contains("\n  line 8: <"), "{e}");
    assert!(e.message.contains("has an attribute other"), "{e}");
}

#[test]
fn a_line_alone_is_moved_to_the_file_it_is_in_with_no_column() {
    // A place known by its line alone, in an included file, is given at
    // that file's line with no column, and at the include's line and
    // column in the top file.
    let dir = tempfile::tempdir().unwrap();
    let inner = format!(
        "<SpaceSystem xmlns=\"{NS}\" name=\"Inner\">\n\
         \x20 <TelemetryMetaData/>\n</SpaceSystem>\n"
    );
    std::fs::write(dir.path().join("inner.xtce"), inner).unwrap();
    let top = format!(
        "<SpaceSystem xmlns=\"{NS}\" name=\"Top\" \
         xmlns:xi=\"http://www.w3.org/2001/XInclude\">\n\
         \x20 <xi:include href=\"inner.xtce\"/>\n</SpaceSystem>\n"
    );
    let path = dir.path().join("top.xtce");
    let r = Resolutions::parse(["xinclude:xml"]).unwrap();
    let doc = tcsxtce_parse::xml::decode(top.as_bytes()).unwrap();
    let x = tcsxtce_parse::xinclude::expand(&doc, Some(&path), &r)
        .unwrap()
        .expect("an include");
    // The included root's second line, <TelemetryMetaData/>.
    let line = x
        .text
        .lines()
        .position(|l| l.contains("<TelemetryMetaData/>"))
        .unwrap()
        + 1;
    let e = Error {
        message: "here".into(),
        line,
        column: 0,
    };
    let moved = x.origins.relocate(&x.text, e);
    assert!(moved.message.contains("inner.xtce at line 2 ("), "{moved}");
    assert_eq!((moved.line, moved.column), (2, 3), "{moved}");
}
