//! Tests that AncillaryData kept for tcs-xtce, and Yamcs's extensions to
//! XTCE, are refused, each as unsupported and naming the construct, and
//! that `--skip-unsupported` skips what it can.

mod xtce;

use xtce::{
    assert_unsupported, command, compile, compile_skipping, mission,
    try_compile_with, Options,
};

/// What every refusal of AncillaryData kept for tcs-xtce says.
const OWN: &str = "is not supported (names starting tcs-xtce. are kept for \
                   tcs-xtce, which defines none)";

/// What every refusal of a Yamcs extension says.
const YAMCS: &str = "is not supported (a Yamcs extension to XTCE; see \
                     Extensions to XTCE in other implementations)";

/// A U8 parameter type.
const U8: &str = r#"<IntegerParameterType name="U8" signed="false">
    <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>"#;

/// Builds an AncillaryDataSet of one AncillaryData.
///
/// # Arguments
///
/// * `name`  - The AncillaryData's name.
/// * `value` - Its value.
///
/// # Returns
///
/// The AncillaryDataSet's XML.
fn ancillary(name: &str, value: &str) -> String {
    format!(r#"<AncillaryDataSet><AncillaryData name="{name}">{value}"#)
        + "</AncillaryData></AncillaryDataSet>"
}

/// Builds telemetry of two containers: P, of parameter L and then X, and
/// Q, of X alone.
///
/// # Arguments
///
/// * `l_ads` - The XML inside parameter L; nothing for none.
///
/// # Returns
///
/// The XTCE document.
fn two_containers(l_ads: &str) -> String {
    mission(
        &format!(
            r#"<ParameterTypeSet>{U8}</ParameterTypeSet>
            <ParameterSet>
              <Parameter name="L" parameterTypeRef="U8">{l_ads}</Parameter>
              <Parameter name="X" parameterTypeRef="U8"/>
            </ParameterSet>
            <ContainerSet>
              <SequenceContainer name="P"><EntryList>
                <ParameterRefEntry parameterRef="L"/>
                <ParameterRefEntry parameterRef="X"/>
              </EntryList></SequenceContainer>
              <SequenceContainer name="Q"><EntryList>
                <ParameterRefEntry parameterRef="X"/>
              </EntryList></SequenceContainer>
            </ContainerSet>"#
        ),
        "",
    )
}

/// Puts AncillaryData on a document's root SpaceSystem.
///
/// # Arguments
///
/// * `text`  - The XTCE document.
/// * `name`  - The AncillaryData's name.
/// * `value` - Its value.
///
/// # Returns
///
/// `text` with the ancillary data added.
fn on_root(text: &str, name: &str, value: &str) -> String {
    let at = text.find('>').expect("an element") + 1;
    text[..at].to_string() + &ancillary(name, value) + &text[at..]
}

// --- AncillaryData named tcs-xtce.* -------------------------------------

#[test]
fn own_ancillary_on_a_parameter() {
    assert_unsupported(
        &two_containers(&ancillary("tcs-xtce.size", "0")),
        &format!("parameter /Sat/L: AncillaryData tcs-xtce.size {OWN}"),
    );
}

#[test]
fn own_ancillary_skipped() {
    // P, which holds L, is skipped; Q is not.
    let m = compile_skipping(&two_containers(&ancillary("tcs-xtce.size", "0")));
    let names: Vec<_> = m
        .nodes
        .iter()
        .map(|n| n.get(&m.recs).name.clone())
        .collect();
    assert_eq!(names, ["Q"]);
    assert!(
        m.skipped.iter().any(|s| s.contains("tcs-xtce.size")),
        "{:?}",
        m.skipped
    );
}

#[test]
fn own_ancillary_on_an_argument() {
    let text = mission(
        "",
        &format!(
            r#"<ArgumentTypeSet><IntegerArgumentType name="U8A"
            signed="false"><IntegerDataEncoding sizeInBits="8"/>
            </IntegerArgumentType></ArgumentTypeSet><MetaCommandSet>{}
            </MetaCommandSet>"#,
            command(
                "C",
                &format!(
                    r#"<Argument name="Len" argumentTypeRef="U8A">{}
                    </Argument>"#,
                    ancillary("tcs-xtce.size", "-1")
                ),
                r#"<ArgumentRefEntry argumentRef="Len"/>"#,
            )
        ),
    );
    assert_unsupported(&text, &format!("AncillaryData tcs-xtce.size {OWN}"));
}

#[test]
fn own_ancillary_on_a_type() {
    let text = two_containers("").replace(
        r#"<IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>"#,
        &(r#"<IntegerDataEncoding sizeInBits="8"/>"#.to_string()
            + &ancillary("tcs-xtce.size", "0")
            + "</IntegerParameterType>"),
    );
    // The schema puts AncillaryDataSet first in a type.
    let text = text.replace(
        &(r#"<IntegerDataEncoding sizeInBits="8"/>"#.to_string()
            + &ancillary("tcs-xtce.size", "0")),
        &(ancillary("tcs-xtce.size", "0")
            + r#"<IntegerDataEncoding sizeInBits="8"/>"#),
    );
    assert_unsupported(&text, &format!("AncillaryData tcs-xtce.size {OWN}"));
}

#[test]
fn own_ancillary_on_a_container() {
    let text = two_containers("").replace(
        r#"<SequenceContainer name="P">"#,
        &(r#"<SequenceContainer name="P">"#.to_string()
            + &ancillary("tcs-xtce.size", "0")),
    );
    assert_unsupported(
        &text,
        &format!("container /Sat/P: AncillaryData tcs-xtce.size {OWN}"),
    );
}

#[test]
fn own_ancillary_on_a_meta_command() {
    let text = mission(
        "",
        &format!(
            "<MetaCommandSet>{}</MetaCommandSet>",
            command("C", "", "").replace(
                r#"<MetaCommand name="C">"#,
                &(r#"<MetaCommand name="C">"#.to_string()
                    + &ancillary("tcs-xtce.anything", "")),
            )
        ),
    );
    assert_unsupported(
        &text,
        &format!("AncillaryData tcs-xtce.anything {OWN}"),
    );
}

#[test]
fn own_ancillary_on_a_space_system() {
    assert_unsupported(
        &on_root(&two_containers(""), "tcs-xtce.limit", "100"),
        &format!(
            "SpaceSystem /Sat: AncillaryData tcs-xtce.limit \
             {OWN}"
        ),
    );
}

#[test]
fn own_ancillary_on_a_space_system_is_not_skipped() {
    let text = on_root(&two_containers(""), "tcs-xtce.mode", "yamcs");
    let want = format!("SpaceSystem /Sat: AncillaryData tcs-xtce.mode {OWN}");
    assert_unsupported(&text, &want);
    // A SpaceSystem's can't be skipped: it would change every packet.
    let got = try_compile_with(&[&text], &Options::skipping())
        .expect_err("refused, even when skipping");
    assert!(got.to_string().contains(&want), "{got}");
}

#[test]
fn other_ancillary_data_is_ignored() {
    // Only names starting tcs-xtce. are refused.
    let text = on_root(&two_containers(""), "Yamcs:Something", "1");
    let text = text.replace(
        r#"<Parameter name="L" parameterTypeRef="U8">"#,
        &(r#"<Parameter name="L" parameterTypeRef="U8">"#.to_string()
            + &ancillary("tcs-xtce-size", "0")),
    );
    assert_eq!(compile(&text).nodes.len(), 2);
}

// --- Yamcs's extensions --------------------------------------------------

#[test]
fn rest_of_the_packet() {
    let text = two_containers("").replace(
        U8,
        &(U8.to_string()
            + r#"<BinaryParameterType name="R"><BinaryDataEncoding>
            <SizeInBits><FixedValue>-1</FixedValue></SizeInBits>
            </BinaryDataEncoding></BinaryParameterType>"#),
    );
    let text = text.replace(
        r#"<Parameter name="L" parameterTypeRef="U8">"#,
        r#"<Parameter name="L" parameterTypeRef="R">"#,
    );
    // Undefined 52, which --resolve-open negative-size:rest-of-packet reads as
    // Yamcs does (tests/negative_size.rs).
    assert_unsupported(
        &text,
        "a binary SizeInBits of -1, which XTCE gives no meaning (undefined \
         52): give it a size, or give --resolve-open \
         negative-size:rest-of-packet",
    );
}

#[test]
fn embedded_tc() {
    // Yamcs:EmbeddedTc is unknown AncillaryData, so ignored; its size of
    // -1 is refused, and with --resolve-open negative-size:rest-of-packet the
    // embedded command is (tests/negative_size.rs).
    assert_unsupported(
        &embedded(),
        "a binary SizeInBits of -1, which XTCE gives no meaning (undefined \
         52)",
    );
}

#[test]
fn yamcs_ignore() {
    assert_unsupported(
        &mission(LABEL, ""),
        &format!(
            "a string size from _yamcs_ignore, which names no parameter, \
             {YAMCS}; leave the DynamicValue out"
        ),
    );
}

#[test]
fn member_after_slash() {
    assert_unsupported(
        &mission(SLASH, ""),
        &format!(
            "parameter reference 'Hdr/A' in /Sat, a member named after /, \
             {YAMCS}; name it as 'Hdr.A'"
        ),
    );
}

#[test]
fn array_member() {
    let text = mission(
        &format!(
            r#"<ParameterTypeSet>{U8}
            <ArrayParameterType name="Pair" arrayTypeRef="U8"><DimensionList>
              <Dimension><StartingIndex><FixedValue>0</FixedValue>
              </StartingIndex><EndingIndex><FixedValue>1</FixedValue>
              </EndingIndex></Dimension></DimensionList>
            </ArrayParameterType>
            <AggregateParameterType name="H"><MemberList>
              <Member name="V" typeRef="Pair"/>
            </MemberList></AggregateParameterType>
            </ParameterTypeSet>
            <ParameterSet><Parameter name="Hdr" parameterTypeRef="H"/>
            </ParameterSet>
            <ContainerSet><SequenceContainer name="P"><EntryList>
              <ParameterRefEntry parameterRef="Hdr"/>
            </EntryList></SequenceContainer></ContainerSet>"#
        ),
        "",
    );
    assert_unsupported(
        &text,
        "member V is of array type /Sat/Pair, which the schema allows \
         but MemberType's documentation says is \"not supported\" \
         (contradictory 77): make the member not an array, or give \
         --resolve-open aggregate-array:allow or --match-implementation \
         aggregate-array:yamcs",
    );
}

/// P, of a string S whose size names `_yamcs_ignore`, which Yamcs is told
/// to ignore.
const LABEL: &str = r#"
        <ParameterTypeSet>
          <StringParameterType name="Label"><StringDataEncoding>
            <Variable maxSizeInBits="64"><DynamicValue>
              <ParameterInstanceRef parameterRef="_yamcs_ignore"/>
            </DynamicValue><LeadingSize sizeInBitsOfSizeTag="8"/>
            </Variable></StringDataEncoding></StringParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="S" parameterTypeRef="Label"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P"><EntryList>
            <ParameterRefEntry parameterRef="S"/>
          </EntryList></SequenceContainer>
        </ContainerSet>"#;

/// P, derived from Base, chosen by a member of Base's aggregate Hdr
/// written after a slash.
const SLASH: &str = r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <AggregateParameterType name="H"><MemberList>
            <Member name="V" typeRef="U8"/><Member name="A" typeRef="U8"/>
          </MemberList></AggregateParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="Hdr" parameterTypeRef="H"/>
          <Parameter name="X" parameterTypeRef="U8"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="Base" abstract="true"><EntryList>
            <ParameterRefEntry parameterRef="Hdr"/>
          </EntryList></SequenceContainer>
          <SequenceContainer name="P"><EntryList>
            <ParameterRefEntry parameterRef="X"/></EntryList>
            <BaseContainer containerRef="Base"><RestrictionCriteria>
              <Comparison parameterRef="Hdr/A" value="5"/>
            </RestrictionCriteria></BaseContainer></SequenceContainer>
        </ContainerSet>"#;

/// Builds commanding with command C of an embedded command T, then Y.
///
/// # Returns
///
/// The XTCE document.
fn embedded() -> String {
    mission(
        "",
        &(r#"
        <ArgumentTypeSet>
          <BinaryArgumentType name="Tc"><AncillaryDataSet>
            <AncillaryData name="Yamcs:EmbeddedTc"/></AncillaryDataSet>
            <BinaryDataEncoding><SizeInBits><FixedValue>-1</FixedValue>
            </SizeInBits></BinaryDataEncoding></BinaryArgumentType>
          <IntegerArgumentType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
        </ArgumentTypeSet>
        <MetaCommandSet>"#
            .to_string()
            + &command(
                "C",
                concat!(
                    r#"<Argument name="T" argumentTypeRef="Tc"/>"#,
                    r#"<Argument name="Y" argumentTypeRef="U8"/>"#
                ),
                concat!(
                    r#"<ArgumentRefEntry argumentRef="T"/>"#,
                    r#"<ArgumentRefEntry argumentRef="Y"/>"#
                ),
            )
            + "</MetaCommandSet>"),
    )
}
