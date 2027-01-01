//! Checks the readings of which container a packet is where a container
//! that isn't abstract has a derived container whose criteria match it
//! too (`non-abstract-base`, ambiguous 24): the default refusal, and the
//! other readings' effect on the run-time codec.

mod xtce;

use xtce::{assert_rejected, mission, resolved, runtime};

/// A mission whose container Header, not abstract, holds an 8-bit kind,
/// and whose container Body, derived from it where kind is 1, adds an
/// 8-bit x, as the conformance suite's non-abstract-base test has them.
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
              <SequenceContainer name="Header"{abstract_}><EntryList>
                <ParameterRefEntry parameterRef="kind"/></EntryList>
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

/// The containers the run-time codec finds a packet of Header to be.
///
/// # Arguments
///
/// * `resolve` - The `--resolve-open` value.
/// * `data`    - The packet.
///
/// # Returns
///
/// What [`Mission::unpack`] gives from Header, what
/// [`Mission::classify`] gives from it, and the containers the latter
/// also is, each by its path.
///
/// [`Mission::unpack`]: tcsxtce_parse::dynxtce::Mission::unpack
/// [`Mission::classify`]: tcsxtce_parse::dynxtce::Mission::classify
fn which(resolve: &str, data: &[u8]) -> (String, String, Vec<String>) {
    let m = runtime(&header(""), resolve);
    let h = m.container(m.top(), "/Sat/Header").unwrap();
    let b = m.container(m.top(), "/Sat/Body").unwrap();
    let name = |n| {
        if n == b {
            "/Sat/Body".to_string()
        } else if n == h {
            "/Sat/Header".to_string()
        } else {
            "another".to_string()
        }
    };
    let mut scratch = m.scratch();
    let exact = m.unpack(h, data, &mut scratch).unwrap();
    let got = m.classify(h, data, &mut scratch).unwrap();
    (name(exact), name(got), m.also(got).map(name).collect())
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
fn a_packet_is_the_derived_container_the_base_or_both() {
    let (h, b) = ("/Sat/Header", "/Sat/Body");
    // unpack decodes as the container it is given, classify recognises.
    let r = "non-abstract-base:derived";
    assert_eq!(which(r, &[1, 0xaa]), (h.into(), b.into(), vec![]));
    assert_eq!(which(r, &[2]), (h.into(), h.into(), vec![]));
    let r = "non-abstract-base:base";
    assert_eq!(which(r, &[1, 0xaa]).1, h);
    assert_eq!(which(r, &[2]).1, h);
    // Body, which is Header too.
    let r = "non-abstract-base:both";
    assert_eq!(which(r, &[1, 0xaa]), (h.into(), b.into(), vec![h.into()]));
    assert_eq!(which(r, &[2]), (h.into(), h.into(), vec![]));
}

#[test]
fn base_refuses_a_hierarchy_a_stream_carries() {
    // A stream's ContainerRef includes all its container's child
    // containers (660.1-G-2, 4.3.6, p. 4-156), which base never decodes:
    // refused under base, taken under derived.
    let stream = r#"</ContainerSet><StreamSet>
        <FixedFrameStream name="S" frameLengthInBits="64">
          <ContainerRef containerRef="Header"/>
          <SyncStrategy><SyncPattern pattern="1ACFFC1D"
            patternLengthInBits="32"/></SyncStrategy>
        </FixedFrameStream></StreamSet>"#;
    let text = header("").replace("</ContainerSet>", stream);
    let got = resolved(&text, "non-abstract-base:base").unwrap_err();
    assert!(got.contains("container /Sat/Header"), "{got}");
    assert!(got.contains("stream /Sat/S carries them"), "{got}");
    assert_eq!(resolved(&text, "non-abstract-base:derived"), Ok(()));
    // Without the stream, base takes it.
    assert_eq!(resolved(&header(""), "non-abstract-base:base"), Ok(()));
}
