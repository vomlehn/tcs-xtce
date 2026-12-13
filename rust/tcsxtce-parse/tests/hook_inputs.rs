//! Tests that an InputSet with inputs is refused, for now, on the
//! algorithms whose hooks tcs-xtce calls without inputs: a Checksum's
//! InputAlgorithm, a From/ToBinaryTransformAlgorithm of a parameter,
//! argument, time type or container, an AutoInvert's InvertAlgorithm and
//! a CustomStream's DecodingAlgorithm.  Without an InputSet each is
//! read as before.

mod xtce;

use xtce::{assert_unsupported, command, compile, mission};

/// An InputSet with one input, a parameter's value.
const INPUTS: &str =
    r#"<InputSet><InputParameterInstanceRef parameterRef="A"/></InputSet>"#;

/// What the refusal says after naming the algorithm.
const SAYS: &str = "has an InputSet, and tcs-xtce doesn't yet pass an \
                    InputSet to that kind of algorithm";

/// Builds telemetry with U8 parameter A, `types` and `params` beside it,
/// container P holding A and then `entries`, with `encoding`, and
/// `streams`.
///
/// # Arguments
///
/// * `types`    - More parameter types.
/// * `params`   - More parameters.
/// * `encoding` - P's BinaryEncoding, or nothing for none.
/// * `entries`  - More entries of P.
/// * `streams`  - The StreamSet's content, or nothing for none.
///
/// # Returns
///
/// The XTCE document.
fn tm(
    types: &str,
    params: &str,
    encoding: &str,
    entries: &str,
    streams: &str,
) -> String {
    let streams = if streams.is_empty() {
        String::new()
    } else {
        format!("<StreamSet>{streams}</StreamSet>")
    };
    mission(
        &format!(
            r#"<ParameterTypeSet>
              <IntegerParameterType name="U8" signed="false">
              <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
              {types}</ParameterTypeSet>
            <ParameterSet><Parameter name="A" parameterTypeRef="U8"/>
              {params}</ParameterSet>
            <ContainerSet><SequenceContainer name="P">{encoding}<EntryList>
              <ParameterRefEntry parameterRef="A"/>{entries}</EntryList>
            </SequenceContainer></ContainerSet>{streams}"#
        ),
        "",
    )
}

/// Checks a document compiles without `inputs` and is refused with them.
///
/// # Arguments
///
/// * `doc`     - Builds the document from what goes in the algorithm.
/// * `element` - The algorithm's element, as the refusal names it.
/// * `name`    - The algorithm's name.
///
/// # Panics
///
/// If it isn't so.
fn refused_with_inputs(
    doc: &dyn Fn(&str) -> String,
    element: &str,
    name: &str,
) {
    compile(&doc(""));
    assert_unsupported(&doc(INPUTS), &format!("its {element} {name} {SAYS}"));
}

#[test]
fn on_a_checksum() {
    refused_with_inputs(
        &|inputs| {
            tm(
                "",
                r#"<Parameter name="B" parameterTypeRef="U8"/>"#,
                &format!(
                    r#"<BinaryEncoding><ErrorDetectCorrect><Checksum
                    name="custom" parameterRef="B"><InputAlgorithm
                    name="Sum">{inputs}</InputAlgorithm></Checksum>
                    </ErrorDetectCorrect></BinaryEncoding>"#
                ),
                r#"<ParameterRefEntry parameterRef="B"/>"#,
                "",
            )
        },
        "InputAlgorithm",
        "Sum",
    );
}

/// Builds telemetry whose parameter B, in P, has a binary type with
/// transform algorithms F and T, or a time type whose binary encoding has
/// them.
///
/// # Arguments
///
/// * `time`       - Whether B's type is an absolute time.
/// * `from`       - What goes in F.
/// * `to`         - What goes in T.
///
/// # Returns
///
/// The XTCE document.
fn transformed(time: bool, from: &str, to: &str) -> String {
    let enc = format!(
        r#"<BinaryDataEncoding><SizeInBits><FixedValue>16</FixedValue>
        </SizeInBits><FromBinaryTransformAlgorithm name="F">{from}
        </FromBinaryTransformAlgorithm><ToBinaryTransformAlgorithm
        name="T">{to}</ToBinaryTransformAlgorithm></BinaryDataEncoding>"#
    );
    let ty = if time {
        format!(
            r#"<AbsoluteTimeParameterType name="X"><Encoding>{enc}
            </Encoding><ReferenceTime><Epoch>UNIX</Epoch></ReferenceTime>
            </AbsoluteTimeParameterType>"#
        )
    } else {
        format!(r#"<BinaryParameterType name="X">{enc}</BinaryParameterType>"#)
    };
    tm(
        &ty,
        r#"<Parameter name="B" parameterTypeRef="X"/>"#,
        "",
        r#"<ParameterRefEntry parameterRef="B"/>"#,
        "",
    )
}

#[test]
fn on_a_parameter_types_transforms() {
    for time in [false, true] {
        refused_with_inputs(
            &|i| transformed(time, i, ""),
            "FromBinaryTransformAlgorithm",
            "F",
        );
        refused_with_inputs(
            &|i| transformed(time, "", i),
            "ToBinaryTransformAlgorithm",
            "T",
        );
    }
}

#[test]
fn on_an_argument_types_transform() {
    refused_with_inputs(
        &|inputs| {
            let types = format!(
                r#"<ArgumentTypeSet><BinaryArgumentType name="X">
                <BinaryDataEncoding><SizeInBits><FixedValue>16</FixedValue>
                </SizeInBits><ToBinaryTransformAlgorithm name="T">{inputs}
                </ToBinaryTransformAlgorithm></BinaryDataEncoding>
                </BinaryArgumentType></ArgumentTypeSet>"#
            );
            let cmd = command(
                "C",
                r#"<Argument name="Q" argumentTypeRef="X"/>"#,
                r#"<ArgumentRefEntry argumentRef="Q"/>"#,
            );
            tm("", "", "", "", "").replace(
                "</SpaceSystem>",
                &format!(
                    "<CommandMetaData>{types}<MetaCommandSet>{cmd}\
                     </MetaCommandSet></CommandMetaData></SpaceSystem>"
                ),
            )
        },
        "ToBinaryTransformAlgorithm",
        "T",
    );
}

#[test]
fn on_a_containers_transform() {
    refused_with_inputs(
        &|inputs| {
            tm(
                "",
                "",
                &format!(
                    r#"<BinaryEncoding><FromBinaryTransformAlgorithm
                    name="F">{inputs}</FromBinaryTransformAlgorithm>
                    </BinaryEncoding>"#
                ),
                "",
                "",
            )
        },
        "FromBinaryTransformAlgorithm",
        "F",
    );
}

#[test]
fn on_a_streams_algorithms() {
    refused_with_inputs(
        &|inputs| {
            let stream = format!(
                r#"<FixedFrameStream name="S" frameLengthInBits="64">
                <ContainerRef containerRef="P"/><SyncStrategy><AutoInvert>
                <InvertAlgorithm name="I">{inputs}</InvertAlgorithm>
                </AutoInvert><SyncPattern pattern="1ACF"
                patternLengthInBits="16"/></SyncStrategy>
                </FixedFrameStream>"#
            );
            tm("", "", "", "", &stream)
        },
        "InvertAlgorithm",
        "I",
    );
    refused_with_inputs(
        &|inputs| {
            let stream = format!(
                r#"<FixedFrameStream name="S" frameLengthInBits="64">
                <ContainerRef containerRef="P"/><StreamRef streamRef="C"/>
                <SyncStrategy><SyncPattern pattern="1ACF"
                patternLengthInBits="16"/></SyncStrategy>
                </FixedFrameStream><CustomStream name="C"
                encodedStreamRef="C" decodedStreamRef="S"><EncodingAlgorithm
                name="E"/><DecodingAlgorithm name="D">{inputs}
                </DecodingAlgorithm></CustomStream>"#
            );
            tm("", "", "", "", &stream)
        },
        "DecodingAlgorithm",
        "D",
    );
}
