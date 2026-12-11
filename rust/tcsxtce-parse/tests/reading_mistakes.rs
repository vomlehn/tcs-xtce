//! Tests of the messages for common mistakes in a document's structure,
//! which the XML binding finds as it reads it: an empty set, XTCE 1.1's
//! string size, a section given twice, and a variable string with no way
//! to find its end.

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
