//! Tests of the messages for common issues in a document's structure,
//! which the XML binding finds as it reads it: an empty set, XTCE 1.1's
//! string size, a section given twice, and a variable string with no way
//! to find its end, attributes with a namespace prefix the XTCE schema
//! doesn't allow, a block's step in XTCE 1.1's form, and an
//! unexpected child that ends a required run.

use tcsxtce_parse::Document;

/// Reads a document whose root SpaceSystem holds `tm` as its
/// TelemetryMetaData, expecting it to be refused.
///
/// # Arguments
///
/// * `tm` - The TelemetryMetaData's content.
///
/// # Returns
///
/// What the error says.
///
/// # Panics
///
/// If the document is read.
fn refused(tm: &str) -> String {
    let text = format!(
        r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
             name="S"><TelemetryMetaData>{tm}</TelemetryMetaData>
             </SpaceSystem>"#
    );
    match Document::from_bytes(text.as_bytes()) {
        Ok(_) => panic!("read, but should be refused: {tm}"),
        Err(e) => e.to_string(),
    }
}

/// A string parameter type whose StringDataEncoding holds `size`.
///
/// # Arguments
///
/// * `size` - What the StringDataEncoding holds.
///
/// # Returns
///
/// The ParameterTypeSet.
fn string_type(size: &str) -> String {
    format!(
        r#"<ParameterTypeSet><StringParameterType name="T">
           <StringDataEncoding>{size}</StringDataEncoding>
           </StringParameterType></ParameterTypeSet>"#
    )
}

#[test]
fn an_empty_set_says_so() {
    for set in [
        "<ParameterTypeSet/>",
        "<ParameterTypeSet></ParameterTypeSet>",
    ] {
        let e = refused(set);
        assert!(
            e.contains(
                "<ParameterTypeSet> is empty; XTCE requires at least one \
                 element in it: remove it or add one"
            ),
            "{e}"
        );
    }
}

#[test]
fn xtce_1_1_string_size_names_the_variable_form() {
    for child in ["<TerminationChar>00</TerminationChar>", "<LeadingSize/>"] {
        let e =
            refused(&string_type(&format!("<SizeInBits>{child}</SizeInBits>")));
        assert!(
            e.contains("is XTCE 1.1's form of a string whose size varies"),
            "{e}"
        );
        assert!(e.contains(r#"<Variable maxSizeInBits="N">"#), "{e}");
    }
}

#[test]
fn a_section_given_twice_says_merge_them() {
    let types = r#"<ParameterTypeSet><IntegerParameterType name="A"/>
                   </ParameterTypeSet>"#;
    let params = r#"<ParameterSet><Parameter name="P" parameterTypeRef="A"/>
                    </ParameterSet>"#;
    // Next to each other, and with another section between them.
    for tm in [format!("{types}{types}"), format!("{types}{params}{types}")] {
        let e = refused(&tm);
        assert!(
            e.contains(
                "<ParameterTypeSet> appears more than once in \
                 <TelemetryMetaData>, where XTCE allows one: merge them"
            ),
            "{e}"
        );
    }
    // A section's own children may repeat; a later unexpected element
    // that wasn't there before isn't called a repeat.
    let e = refused(&format!("{params}{types}"));
    assert!(e.contains("unexpected element <ParameterTypeSet>"), "{e}");
}

#[test]
fn a_variable_string_needs_an_end() {
    let e = refused(&string_type(r#"<Variable maxSizeInBits="64"/>"#));
    assert!(
        e.contains(
            "<Variable> in a string encoding needs <LeadingSize> or \
             <TerminationChar> to indicate the string end; XTCE 1.2 allowed \
             neither, XTCE 1.3 requires one"
        ),
        "{e}"
    );
}

/// Reads a document whose root SpaceSystem has `ss_attrs` and holds a
/// ParameterSet whose one Parameter has `p_attrs`.
///
/// # Arguments
///
/// * `ss_attrs` - More attributes of the SpaceSystem.
/// * `p_attrs`  - More attributes of the Parameter.
///
/// # Errors
///
/// What the error says, if it is refused.
fn with_attrs(ss_attrs: &str, p_attrs: &str) -> Result<(), String> {
    let text = format!(
        r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
             xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
             name="S"{ss_attrs}><TelemetryMetaData><ParameterSet>
             <Parameter name="X" parameterTypeRef="T"{p_attrs}/>
             </ParameterSet></TelemetryMetaData></SpaceSystem>"#
    );
    Document::from_bytes(text.as_bytes())
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[test]
fn only_the_allowed_prefixed_attributes_are_read() {
    for (ss, p) in [
        (r#" xml:base="http://example.com/""#, ""),
        (r#" xsi:schemaLocation="a b""#, ""),
        (r#" xsi:noNamespaceSchemaLocation="a""#, ""),
        ("", r#" xmlns:o="http://example.com/o""#),
        ("", r#" xsi:schemaLocation="a b""#),
        // Another prefix bound to XML Schema's namespace, here or above.
        (
            r#" xmlns:s="http://www.w3.org/2001/XMLSchema-instance""#,
            r#" s:schemaLocation="a b""#,
        ),
        (
            "",
            r#" xmlns:s="http://www.w3.org/2001/XMLSchema-instance"
                s:noNamespaceSchemaLocation="a""#,
        ),
    ] {
        if let Err(e) = with_attrs(ss, p) {
            panic!("{ss}{p}: refused: {e}");
        }
    }
    for (ss, p, name) in [
        ("", r#" xml:lang="en""#, "xml:lang"),
        ("", r#" xml:base="http://example.com/""#, "xml:base"),
        ("", r#" xsi:type="x""#, "xsi:type"),
        (r#" xml:space="preserve""#, "", "xml:space"),
        // xsi bound, on the Parameter, to another namespace.
        (
            "",
            r#" xmlns:xsi="urn:other" xsi:schemaLocation="a b""#,
            "xsi:schemaLocation",
        ),
        // A prefix bound to another namespace above.
        (
            r#" xmlns:o="urn:other""#,
            r#" o:schemaLocation="a b""#,
            "o:schemaLocation",
        ),
    ] {
        let got = with_attrs(ss, p).expect_err(name);
        assert!(got.contains(&format!("{name:?}")), "{got}");
        assert!(got.contains("the XTCE schema doesn't allow"), "{got}");
        assert!(got.contains("remove the attribute"), "{got}");
    }
    // A prefix bound to no namespace at all.
    let got = with_attrs("", r#" u:schemaLocation="a""#).expect_err("u");
    assert!(got.contains("no xmlns:u attribute"), "{got}");
}

/// A block's step that gives its values in XTCE 1.1's form, an
/// `ArgumentList` of `Argument` elements, is refused with a message
/// that says the form is XTCE 1.1's, which the Element Description's
/// example uses, what to write instead and that tcs-xtcee converts it
/// (contradictory 76). The message once said no schema allowed it,
/// which XTCE 1.1's does.
#[test]
fn a_step_argument_list_is_xtce_1_1s_form() {
    let text = r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
        name="S"><CommandMetaData><MetaCommandSet>
        <MetaCommand name="M"/>
        <BlockMetaCommand name="B"><MetaCommandStepList>
        <MetaCommandStep metaCommandRef="M"><ArgumentList>
        <Argument name="a" value="1"/></ArgumentList></MetaCommandStep>
        </MetaCommandStepList></BlockMetaCommand>
        </MetaCommandSet></CommandMetaData></SpaceSystem>"#;
    let e = match Document::from_bytes(text.as_bytes()) {
        Ok(_) => panic!("read, but should be refused"),
        Err(e) => e.to_string(),
    };
    assert!(e.contains("unexpected element <ArgumentList>"), "{e}");
    assert!(e.contains("that is XTCE 1.1's form"), "{e}");
    assert!(e.contains("<ArgumentAssignmentList> instead"), "{e}");
    assert!(e.contains("with tcs-xtcee"), "{e}");
    assert!(!e.contains("the XTCE schemas don't allow"), "{e}");
}

/// An element that stops a required run of children is named as
/// unexpected, not reported as leaving its parent empty: a calibrator
/// with an `AliasSet`, which XTCE 1.1 allowed and the XTCE 1.2 and 1.3
/// schemas don't (contradictory 52), was once said to have no `Term`.
#[test]
fn an_unexpected_child_is_not_called_empty() {
    let e = refused(
        r#"<ParameterTypeSet><IntegerParameterType name="C">
           <IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
           <PolynomialCalibrator><AliasSet><Alias nameSpace="x"
           alias="y"/></AliasSet><Term coefficient="1" exponent="1"/>
           </PolynomialCalibrator></DefaultCalibrator>
           </IntegerDataEncoding></IntegerParameterType>
           </ParameterTypeSet>"#,
    );
    assert!(e.contains("unexpected element <AliasSet>"), "{e}");
    assert!(!e.contains("is empty"), "{e}");
}
