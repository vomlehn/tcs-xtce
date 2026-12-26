//! Tests that a name reference holding white space is refused as it is
//! read, for each of XTCE 1.3's name reference types, in an attribute
//! and in an element's text, and that a reference without any is read.
//!
//! XTCE 1.3's schema restricts each name reference type, an
//! `xs:normalizedString`, by a pattern none of whose parts matches a
//! space or a tab; `xs:normalizedString` turns a tab or a line break into
//! a space before the pattern is applied.

use tcsxtce_parse::Document;

/// The references of the test document, one of each kind it uses.
#[derive(Clone, Copy)]
struct Refs<'a> {
    /// The Parameter's `parameterTypeRef`, a `NameReferenceWithPathType`.
    parameter_type_ref: &'a str,
    /// The ParameterRefEntry's `parameterRef`, an
    /// `ExpandedNameReferenceWithPathType`.
    parameter_ref: &'a str,
    /// The ArgumentRefEntry's `argumentRef`, an
    /// `ExpandedNameReferenceNoPathType`.
    argument_ref: &'a str,
    /// The text of the MetaCommandSet's `<MetaCommandRef>`, a
    /// `NameReferenceWithPathType`.
    meta_command_ref: &'a str,
}

/// References with no white space, each to an item the document has.
const VALID: Refs<'static> = Refs {
    parameter_type_ref: "T",
    parameter_ref: "/S/P",
    argument_ref: "A",
    meta_command_ref: "/S/M",
};

/// Makes the test document, with `r`'s references.
///
/// # Arguments
///
/// * `r` - The references, each as written in the document.
///
/// # Returns
///
/// The document; the `parameterTypeRef` attribute's name starts on line
/// 5, column 21.
fn document(r: Refs<'_>) -> String {
    format!(
        r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214" name="S">
<TelemetryMetaData>
<ParameterTypeSet><IntegerParameterType name="T"/></ParameterTypeSet>
<ParameterSet>
<Parameter name="P" parameterTypeRef="{}"/>
</ParameterSet>
<ContainerSet><SequenceContainer name="C"><EntryList>
<ParameterRefEntry parameterRef="{}"/>
</EntryList></SequenceContainer></ContainerSet>
</TelemetryMetaData>
<CommandMetaData>
<ArgumentTypeSet><IntegerArgumentType name="AT"/></ArgumentTypeSet>
<MetaCommandSet>
<MetaCommand name="M">
<ArgumentList><Argument name="A" argumentTypeRef="AT"/></ArgumentList>
<CommandContainer name="MC"><EntryList>
<ArgumentRefEntry argumentRef="{}"/>
</EntryList></CommandContainer>
</MetaCommand>
<MetaCommandRef>{}</MetaCommandRef>
</MetaCommandSet>
</CommandMetaData>
</SpaceSystem>"#,
        r.parameter_type_ref,
        r.parameter_ref,
        r.argument_ref,
        r.meta_command_ref
    )
}

/// Reads the test document with `r`'s references, expecting it to be
/// refused.
///
/// # Arguments
///
/// * `r` - The references; one of them holds white space.
///
/// # Returns
///
/// What the error says, with its line and column.
///
/// # Panics
///
/// If the document is read.
fn refused(r: Refs<'_>) -> String {
    match Document::from_bytes(document(r).as_bytes()) {
        Ok(_) => panic!("read, but should be refused:\n{}", document(r)),
        Err(e) => e.to_string(),
    }
}

/// Checks that an error is the one for a reference holding white space,
/// naming what holds it and the reference as written.
///
/// # Arguments
///
/// * `e`       - The error's text.
/// * `where_`  - Its line and column, and what holds the reference.
/// * `written` - The reference as written, quoted as the error quotes
///               it.
///
/// # Panics
///
/// If the error isn't that one.
fn says_white_space(e: &str, where_: &str, written: &str) {
    let want = format!(
        "{where_}: the reference {written} holds white space (a space, a \
         tab or a line break), which XTCE 1.3 allows in no reference"
    );
    assert!(e.starts_with(&want), "expected {want}\nfound {e}");
    assert!(e.ends_with("remove the white space"), "{e}");
}

#[test]
fn references_without_white_space_are_read() {
    let mut doc = Document::from_bytes(document(VALID).as_bytes())
        .expect("the document is valid");
    let out = String::from_utf8(doc.serialize().unwrap().to_vec()).unwrap();
    for kept in [
        r#"parameterTypeRef="T""#,
        r#"parameterRef="/S/P""#,
        r#"argumentRef="A""#,
        "<MetaCommandRef>/S/M</MetaCommandRef>",
    ] {
        assert!(out.contains(kept), "{kept} not in\n{out}");
    }
}

#[test]
fn a_leading_space_is_refused() {
    let e = refused(Refs {
        parameter_type_ref: " T",
        ..VALID
    });
    says_white_space(
        &e,
        "5:21: attribute parameterTypeRef on <Parameter>",
        "' T'",
    );
}

#[test]
fn a_trailing_space_is_refused() {
    let e = refused(Refs {
        parameter_type_ref: "T ",
        ..VALID
    });
    says_white_space(
        &e,
        "5:21: attribute parameterTypeRef on <Parameter>",
        "'T '",
    );
}

#[test]
fn an_inner_space_is_refused() {
    let e = refused(Refs {
        parameter_ref: "/S/P Q",
        ..VALID
    });
    says_white_space(
        &e,
        "8:20: attribute parameterRef on <ParameterRefEntry>",
        "'/S/P Q'",
    );
}

#[test]
fn a_tab_is_refused() {
    let e = refused(Refs {
        argument_ref: "A&#9;",
        ..VALID
    });
    says_white_space(
        &e,
        "17:19: attribute argumentRef on <ArgumentRefEntry>",
        "'A&#9;'",
    );
}

#[test]
fn a_tab_written_as_itself_is_refused() {
    // XML turns a tab written in an attribute's value into a space.
    let e = refused(Refs {
        argument_ref: "A\t",
        ..VALID
    });
    says_white_space(
        &e,
        "17:19: attribute argumentRef on <ArgumentRefEntry>",
        "'A\\t'",
    );
}

#[test]
fn a_line_feed_is_refused() {
    let e = refused(Refs {
        parameter_type_ref: "T&#10;",
        ..VALID
    });
    says_white_space(
        &e,
        "5:21: attribute parameterTypeRef on <Parameter>",
        "'T&#10;'",
    );
}

#[test]
fn white_space_in_an_elements_reference_is_refused() {
    let e = refused(Refs {
        meta_command_ref: "/S/M ",
        ..VALID
    });
    says_white_space(&e, "20:1: <MetaCommandRef>", "'/S/M '");
}

#[test]
fn a_line_break_around_an_elements_reference_is_refused() {
    let e = refused(Refs {
        meta_command_ref: "\n/S/M\n",
        ..VALID
    });
    says_white_space(&e, "20:1: <MetaCommandRef>", "'\\n/S/M\\n'");
}
