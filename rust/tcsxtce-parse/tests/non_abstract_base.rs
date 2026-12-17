//! Checks the readings of which container a packet is where a container
//! that isn't abstract has a derived container whose criteria match it
//! too (`non-abstract-base`, ambiguous 24): the default refusal, and the
//! other readings' effect on the run-time codec.

mod xtce;

use xtce::{assert_rejected, mission, resolved, runtime};

/// A mission whose container Header, not abstract, holds an 8-bit kind,
/// and whose container Body, derived from it where kind is 1, adds an
/// 8-bit x, as the conformance suite's non-abstract-base test has them;
/// Header derives from an abstract, empty Root, from which a packet is
/// recognised.
///
/// # Arguments
///
/// * `abstract_` - Header's abstract attribute, as written.
///
/// # Returns
///
/// The document.
fn header(abstract_: &str) -> String {
    mission(
        &format!(
            r#"<ParameterTypeSet><IntegerParameterType name="U8"
              signed="false"><IntegerDataEncoding sizeInBits="8"/>
            </IntegerParameterType></ParameterTypeSet>
            <ParameterSet><Parameter name="kind" parameterTypeRef="U8"/>
              <Parameter name="x" parameterTypeRef="U8"/></ParameterSet>
            <ContainerSet>
              <SequenceContainer name="Root" abstract="true"><EntryList/>
              </SequenceContainer>
              <SequenceContainer name="Header"{abstract_}><EntryList>
                <ParameterRefEntry parameterRef="kind"/></EntryList>
                <BaseContainer containerRef="Root"/>
              </SequenceContainer>
              <SequenceContainer name="Body"><EntryList>
                <ParameterRefEntry parameterRef="x"/></EntryList>
                <BaseContainer containerRef="Header"><RestrictionCriteria>
                  <Comparison parameterRef="kind" value="1"/>
                </RestrictionCriteria></BaseContainer>
              </SequenceContainer>
            </ContainerSet>"#
        ),
        "",
    )
}

/// Recognises and decodes a packet from Root with the run-time codec.
///
/// # Arguments
///
/// * `resolve` - The `--resolve-open` value.
/// * `data`    - The packet.
///
/// # Returns
///
/// The container the packet is, by its path.
fn which(resolve: &str, data: &[u8]) -> &'static str {
    let m = runtime(&header(""), resolve);
    let root = m.container(m.top(), "/Sat/Root").unwrap();
    let h = m.container(m.top(), "/Sat/Header").unwrap();
    let b = m.container(m.top(), "/Sat/Body").unwrap();
    let mut scratch = m.scratch();
    let got = m.unpack(root, data, &mut scratch).unwrap();
    if got == b {
        "/Sat/Body"
    } else if got == h {
        "/Sat/Header"
    } else {
        "another"
    }
}

#[test]
fn a_base_that_is_not_abstract_is_rejected_by_default() {
    let text = header("");
    assert_rejected(&text, "non-abstract-base:reject");
    let got = resolved(&text, "non-abstract-base:reject").unwrap_err();
    assert!(got.contains("container /Sat/Header"), "{got}");
    assert!(got.contains("ambiguous 24"), "{got}");
    assert!(got.contains("derived, base"), "{got}");
    // An abstract base is no packet of its own, and is taken.
    let r = "non-abstract-base:reject";
    assert_eq!(resolved(&header(r#" abstract="true""#), r), Ok(()));
}

#[test]
fn a_packet_is_the_derived_container_or_the_base() {
    let r = "non-abstract-base:derived";
    assert_eq!(which(r, &[1, 0xaa]), "/Sat/Body");
    assert_eq!(which(r, &[2]), "/Sat/Header");
    let r = "non-abstract-base:base";
    assert_eq!(which(r, &[1, 0xaa]), "/Sat/Header");
    assert_eq!(which(r, &[2]), "/Sat/Header");
}
