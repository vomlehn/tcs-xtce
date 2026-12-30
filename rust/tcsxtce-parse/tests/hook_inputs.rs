//! Tests of the InputSets of the algorithms whose hooks are given their
//! inputs only where an algorithm has them: a Checksum's InputAlgorithm,
//! a From/ToBinaryTransformAlgorithm of a parameter, argument, time type
//! or container, an AutoInvert's InvertAlgorithm and a CustomStream's
//! DecodingAlgorithm.  Inputs decoded before the algorithm runs, and
//! Constants, are taken; the cases XTCE leaves no value for, and those
//! tcs-xtce doesn't pass yet, are refused.  Before, every InputSet with
//! inputs on these algorithms was refused.

mod xtce;

use std::sync::{Arc, Mutex};
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::numbered;
use tcsxtce_parse::dynxtce::{
    Algorithm, Datum, Mission, Resolutions, RunError,
};
use xtce::{
    assert_invalid, assert_reject_only, assert_rejected, assert_unsupported,
    command, compile, mission, resolved,
};

/// An InputSet with one input, parameter A's value.
const INPUTS: &str =
    r#"<InputSet><InputParameterInstanceRef parameterRef="A"/></InputSet>"#;

/// An InputSet with one input, parameter B's value.
const LATER: &str =
    r#"<InputSet><InputParameterInstanceRef parameterRef="B"/></InputSet>"#;

/// An InputSet with one Constant.
const CONSTANT: &str =
    r#"<InputSet><Constant constantName="k" value="3"/></InputSet>"#;

/// What a refusal of an input decoded after the algorithm runs says.
const AFTER: &str = "which the packet decodes after that, so it has no \
                     value yet when the algorithm runs (undefined 85)";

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

/// Checks a document compiles both without and with `inputs`.
///
/// # Arguments
///
/// * `doc`    - Builds the document from what goes in the algorithm.
/// * `inputs` - The algorithm's InputSet.
///
/// # Panics
///
/// If either doesn't compile.
fn taken(doc: &dyn Fn(&str) -> String, inputs: &str) {
    compile(&doc(""));
    compile(&doc(inputs));
}

/// Builds telemetry whose container P holds A, checksum field B and C,
/// B checked by custom checksum Sum, given `inputs`.
///
/// # Arguments
///
/// * `inputs` - What goes in Sum.
///
/// # Returns
///
/// The XTCE document.
fn checksummed(inputs: &str) -> String {
    tm(
        "",
        r#"<Parameter name="B" parameterTypeRef="U8"/>
        <Parameter name="C" parameterTypeRef="U8"/>"#,
        &format!(
            r#"<BinaryEncoding><ErrorDetectCorrect><Checksum
            name="custom" parameterRef="B"><InputAlgorithm
            name="Sum">{inputs}</InputAlgorithm></Checksum>
            </ErrorDetectCorrect></BinaryEncoding>"#
        ),
        r#"<ParameterRefEntry parameterRef="B"/>
        <ParameterRefEntry parameterRef="C"/>"#,
        "",
    )
}

#[test]
fn on_a_checksum() {
    // The check is made once the packet is decoded, so A, before the
    // field, and C, after it, are both decoded by then.
    let doc = checksummed;
    taken(&doc, INPUTS);
    taken(&doc, CONSTANT);
    compile(&doc(
        r#"<InputSet><InputParameterInstanceRef parameterRef="C"/>
        </InputSet>"#,
    ));
    // B, the checksum field itself, is computed only after the algorithm
    // has run when encoding (undefined 88).
    let got = resolved(&doc(LATER), "checksum-input:reject").unwrap_err();
    assert!(
        got.contains("is a checksum field, whose value encoding computes")
            && got.contains("(undefined 88)")
            && got.contains("--resolve-open checksum-input:reject"),
        "{got}"
    );
    assert_rejected(&doc(LATER), "checksum-input:reject");
    assert_eq!(resolved(&doc(LATER), "checksum-input:received"), Ok(()));
}

/// A container P of A, checksum field B, whose custom checksum Echo is
/// given B as its input `b`, and C.
const ECHO: &str = r#"
    <ParameterTypeSet><IntegerParameterType name="U8" signed="false">
      <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet><Parameter name="A" parameterTypeRef="U8"/>
      <Parameter name="B" parameterTypeRef="U8"/>
      <Parameter name="C" parameterTypeRef="U8"/></ParameterSet>
    <ContainerSet><SequenceContainer name="P">
      <BinaryEncoding><ErrorDetectCorrect>
        <Checksum name="custom" parameterRef="B">
          <InputAlgorithm name="Echo"><InputSet>
            <InputParameterInstanceRef parameterRef="B" inputName="b"/>
          </InputSet></InputAlgorithm></Checksum>
      </ErrorDetectCorrect></BinaryEncoding>
      <EntryList><ParameterRefEntry parameterRef="A"/>
        <ParameterRefEntry parameterRef="B"/>
        <ParameterRefEntry parameterRef="C"/></EntryList>
    </SequenceContainer></ContainerSet>"#;

#[test]
fn a_checksum_field_input_is_the_value_received() {
    // Under checksum-input:received, the run-time codec gives Echo the
    // checksum received, and refuses to encode the packet, whose checksum
    // has no value until it is written.
    let text = mission(ECHO, "");
    let r = Resolutions::parse([xtce::TCSXTCE_0, "checksum-input:received"])
        .unwrap();
    let mut m =
        Mission::read_from_with(numbered([text.as_bytes()]), &r).unwrap();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let keep = seen.clone();
    m.set_algorithm(
        "Echo",
        Algorithm::checksum_in(move |i, _, _, _| {
            let b = i.named("b");
            keep.lock().unwrap().push(format!("{b:?}"));
            match b {
                Some(Datum::Int(v)) => Some(v as u64),
                _ => Some(0),
            }
        }),
    )
    .unwrap();
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    let got = m.unpack(p, &[5, 9, 1], &mut scratch);
    assert_eq!(*seen.lock().unwrap(), ["Some(Int(9))"]);
    assert_eq!(got.unwrap(), p);
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let b = m.parameter(m.top(), "/Sat/B").unwrap();
    assert_eq!(store.get(b), Some(Datum::Int(9)));
    let mut out = Buffer::with_capacity(8);
    let e = m.pack(p, &store, &mut out).unwrap_err();
    let RunError::Packet(e) = e else {
        panic!("{e}");
    };
    assert_eq!(e.error.kind(), "Missing");
    assert_eq!(m.field_name(&e), "B");
}

#[test]
fn on_a_checksum_checked_where_its_container_ends() {
    // Q, included when A is 1, holds its own check: made where Q ends,
    // where its inputs aren't passed.
    let doc = |inputs: &str| {
        let types = r#"<IntegerParameterType name="U8" signed="false">
            <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>"#;
        mission(
            &format!(
                r#"<ParameterTypeSet>{types}</ParameterTypeSet>
                <ParameterSet><Parameter name="A" parameterTypeRef="U8"/>
                <Parameter name="B" parameterTypeRef="U8"/></ParameterSet>
                <ContainerSet><SequenceContainer name="Q" abstract="true">
                <BinaryEncoding><ErrorDetectCorrect><Checksum
                name="custom" parameterRef="B"><InputAlgorithm
                name="Sum">{inputs}</InputAlgorithm></Checksum>
                </ErrorDetectCorrect></BinaryEncoding><EntryList>
                <ParameterRefEntry parameterRef="B"/></EntryList>
                </SequenceContainer><SequenceContainer name="P"><EntryList>
                <ParameterRefEntry parameterRef="A"/><ContainerRefEntry
                containerRef="Q"><IncludeCondition><Comparison
                parameterRef="A" value="1"/></IncludeCondition>
                </ContainerRefEntry></EntryList></SequenceContainer>
                </ContainerSet>"#
            ),
            "",
        )
    };
    compile(&doc(""));
    assert_unsupported(
        &doc(INPUTS),
        "the InputAlgorithm Sum of its Checksum has an InputSet, and the \
         check is made where its container ends",
    );
}

#[test]
fn on_a_segmented_checksum() {
    // B in two segments: the check is made where its first segment is,
    // which isn't where the inputs are passed.
    let doc = |inputs: &str| {
        tm(
            "",
            r#"<Parameter name="B" parameterTypeRef="U8"/>"#,
            &format!(
                r#"<BinaryEncoding><ErrorDetectCorrect><Checksum
                name="custom" parameterRef="B"><InputAlgorithm
                name="Sum">{inputs}</InputAlgorithm></Checksum>
                </ErrorDetectCorrect></BinaryEncoding>"#
            ),
            r#"<ParameterSegmentRefEntry parameterRef="B" sizeInBits="4"/>
            <ParameterSegmentRefEntry parameterRef="B" sizeInBits="4"/>"#,
            "",
        )
    };
    let flag = "segmented-check:first-segment";
    resolved(&doc(""), flag).unwrap();
    let e = resolved(&doc(INPUTS), flag).unwrap_err();
    assert!(e.contains("its field B is split into segments"), "{e}");
}
/// Builds telemetry whose parameter B, in P after A and before C, has a
/// binary type with transform algorithms F and T, or a time type whose
/// binary encoding has them.
///
/// # Arguments
///
/// * `time` - Whether B's type is an absolute time.
/// * `from` - What goes in F.
/// * `to`   - What goes in T.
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
        r#"<Parameter name="B" parameterTypeRef="X"/>
        <Parameter name="C" parameterTypeRef="U8"/>"#,
        "",
        r#"<ParameterRefEntry parameterRef="B"/>
        <ParameterRefEntry parameterRef="C"/>"#,
        "",
    )
}

/// An InputSet with one input, parameter C's value.
const AFTER_B: &str =
    r#"<InputSet><InputParameterInstanceRef parameterRef="C"/></InputSet>"#;

#[test]
fn on_a_parameter_types_transforms() {
    // A is decoded before B; C, after it, has no value XTCE gives when
    // B's transforms run.
    for time in [false, true] {
        taken(&|i| transformed(time, i, ""), INPUTS);
        taken(&|i| transformed(time, "", i), INPUTS);
        taken(&|i| transformed(time, i, i), CONSTANT);
        assert_unsupported(
            &transformed(time, AFTER_B, ""),
            &format!("its input /Sat/C is a value {AFTER}"),
        );
        assert_unsupported(
            &transformed(time, "", AFTER_B),
            &format!("its input /Sat/C is a value {AFTER}"),
        );
        // Undefined 85: refused, with no reading.
        let got = resolved(&transformed(time, AFTER_B, ""), "").unwrap_err();
        assert_reject_only(&got, "hook-input-order");
    }
}

/// Builds meta-command C, whose arguments R and then Q, of a binary type
/// with transform algorithm T, are sent.
///
/// # Arguments
///
/// * `inputs` - What goes in T.
///
/// # Returns
///
/// The XTCE document.
fn transformed_argument(inputs: &str) -> String {
    let types = format!(
        r#"<ArgumentTypeSet><IntegerArgumentType name="N" signed="false">
        <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
        <BinaryArgumentType name="X">
        <BinaryDataEncoding><SizeInBits><FixedValue>16</FixedValue>
        </SizeInBits><ToBinaryTransformAlgorithm name="T">{inputs}
        </ToBinaryTransformAlgorithm></BinaryDataEncoding>
        </BinaryArgumentType></ArgumentTypeSet>"#
    );
    let cmd = command(
        "C",
        r#"<Argument name="R" argumentTypeRef="N"/>
        <Argument name="Q" argumentTypeRef="X"/>"#,
        r#"<ArgumentRefEntry argumentRef="R"/>
        <ArgumentRefEntry argumentRef="Q"/>"#,
    );
    tm("", "", "", "", "").replace(
        "</SpaceSystem>",
        &format!(
            "<CommandMetaData>{types}<MetaCommandSet>{cmd}\
             </MetaCommandSet></CommandMetaData></SpaceSystem>"
        ),
    )
}

#[test]
fn on_an_argument_types_transform() {
    // R, sent before Q, is taken; a parameter's value isn't in the
    // command, so the packet doesn't hold one.
    taken(
        &transformed_argument,
        r#"<InputSet><InputArgumentInstanceRef argumentRef="R"/>
        </InputSet>"#,
    );
    taken(&transformed_argument, CONSTANT);
    assert_unsupported(
        &transformed_argument(INPUTS),
        "its input /Sat/A is a value which the packet doesn't hold before \
         then",
    );
}

/// Builds telemetry whose container P holds A and then Q, which holds B
/// and has transform algorithms F and T, once or repeated twice.
///
/// # Arguments
///
/// * `inputs`   - What goes in F and T.
/// * `repeated` - Whether Q is repeated.
///
/// # Returns
///
/// The XTCE document.
fn transformed_container(inputs: &str, repeated: bool) -> String {
    let repeat = if repeated {
        "<RepeatEntry><Count><FixedValue>2</FixedValue></Count>\
         </RepeatEntry>"
    } else {
        ""
    };
    let types = r#"<IntegerParameterType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>"#;
    mission(
        &format!(
            r#"<ParameterTypeSet>{types}</ParameterTypeSet>
            <ParameterSet><Parameter name="A" parameterTypeRef="U8"/>
            <Parameter name="B" parameterTypeRef="U8"/></ParameterSet>
            <ContainerSet><SequenceContainer name="Q" abstract="true">
            <BinaryEncoding><SizeInBits><FixedValue>8</FixedValue>
            </SizeInBits><FromBinaryTransformAlgorithm name="F">{inputs}
            </FromBinaryTransformAlgorithm><ToBinaryTransformAlgorithm
            name="T">{inputs}</ToBinaryTransformAlgorithm></BinaryEncoding>
            <EntryList><ParameterRefEntry parameterRef="B"/></EntryList>
            </SequenceContainer><SequenceContainer name="P"><EntryList>
            <ParameterRefEntry parameterRef="A"/><ContainerRefEntry
            containerRef="Q">{repeat}</ContainerRefEntry></EntryList>
            </SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

#[test]
fn on_a_containers_transform() {
    // A is decoded before Q; B, inside Q, only once F has run.
    taken(&|i| transformed_container(i, false), INPUTS);
    taken(&|i| transformed_container(i, false), CONSTANT);
    assert_unsupported(
        &transformed_container(LATER, false),
        "its FromBinaryTransformAlgorithm F runs as its bytes are decoded, \
         and its input /Sat/B is a value",
    );
    // Repeated, its copies' transforms aren't given inputs.
    compile(&transformed_container("", true));
    assert_unsupported(
        &transformed_container(INPUTS, true),
        "repeated container /Sat/Q: the transform algorithms of the \
         container have an InputSet, and the container is repeated",
    );
}

/// Builds telemetry with stream S, fed by custom stream C, whose
/// algorithms have `invert` and `decode` in them.
///
/// # Arguments
///
/// * `invert` - What goes in S's InvertAlgorithm I.
/// * `decode` - What goes in C's DecodingAlgorithm D.
///
/// # Returns
///
/// The XTCE document.
fn streams(invert: &str, decode: &str) -> String {
    let stream = format!(
        r#"<FixedFrameStream name="S" frameLengthInBits="64">
        <ContainerRef containerRef="P"/><StreamRef streamRef="C"/>
        <SyncStrategy><AutoInvert><InvertAlgorithm name="I">{invert}
        </InvertAlgorithm></AutoInvert><SyncPattern pattern="1ACF"
        patternLengthInBits="16"/></SyncStrategy>
        </FixedFrameStream><CustomStream name="C"
        encodedStreamRef="C" decodedStreamRef="S"><EncodingAlgorithm
        name="E"/><DecodingAlgorithm name="D">{decode}
        </DecodingAlgorithm></CustomStream>"#
    );
    tm("", "", "", "", &stream)
}

#[test]
fn on_a_streams_algorithms() {
    // Constants are taken; a parameter's value, outside any packet, is
    // not there to give.
    taken(&|i| streams(i, ""), CONSTANT);
    taken(&|i| streams("", i), CONSTANT);
    assert_unsupported(
        &streams(INPUTS, ""),
        "its InvertAlgorithm I has input A, a parameter's value, but a \
         stream is decoded outside any packet",
    );
    assert_unsupported(
        &streams("", INPUTS),
        "its DecodingAlgorithm D has input A, a parameter's value, but a \
         stream is decoded outside any packet",
    );
    // Undefined 85: the parameter has no value yet when the algorithm
    // runs; refused, with no reading.
    for doc in [streams(INPUTS, ""), streams("", INPUTS)] {
        let got = resolved(&doc, "").unwrap_err();
        assert!(got.contains("(undefined 85)"), "{got}");
        assert_reject_only(&got, "hook-input-order");
    }
}

/// Two Constants named k.
const TWO_K: &str = r#"<InputSet><Constant constantName="k" value="1"/>
    <Constant constantName="k" value="2"/></InputSet>"#;

/// What the refusal of [`TWO_K`] says, in part.
const TWO_K_SAID: &str = "has two inputs named k: input 1 of its InputSet, \
                          Constant k (value 1), and input 2, Constant k \
                          (value 2)";

/// Two inputs named A: parameter A, and a Constant named A.
const A_TWICE: &str = r#"<InputSet>
    <InputParameterInstanceRef parameterRef="A"/>
    <Constant constantName="A" value="1"/></InputSet>"#;

#[test]
fn a_checksums_inputs_have_names_of_their_own() {
    assert_invalid(
        &checksummed(A_TWICE),
        "custom algorithm Sum has two inputs named A: input 1 of its \
         InputSet, InputParameterInstanceRef A, and input 2, Constant A \
         (value 1)",
    );
    compile(&checksummed(
        r#"<InputSet><InputParameterInstanceRef parameterRef="A"
        inputName="a"/><Constant constantName="A" value="1"/></InputSet>"#,
    ));
}

#[test]
fn a_streams_algorithms_inputs_have_names_of_their_own() {
    assert_invalid(
        &streams(TWO_K, ""),
        &format!("InvertAlgorithm I {TWO_K_SAID}"),
    );
    assert_invalid(
        &streams("", TWO_K),
        &format!("DecodingAlgorithm D {TWO_K_SAID}"),
    );
    compile(&streams(
        r#"<InputSet><Constant constantName="k" value="1"/>
        <Constant constantName="j" value="2"/></InputSet>"#,
        "",
    ));
}

#[test]
fn a_commands_algorithms_inputs_have_names_of_their_own() {
    // Argument R and a Constant named R.
    assert_invalid(
        &transformed_argument(
            r#"<InputSet><InputArgumentInstanceRef argumentRef="R"/>
            <Constant constantName="R" value="1"/></InputSet>"#,
        ),
        "custom algorithm T has two inputs named R: input 1 of its \
         InputSet, InputArgumentInstanceRef R, and input 2, Constant R \
         (value 1)",
    );
    compile(&transformed_argument(
        r#"<InputSet><InputArgumentInstanceRef argumentRef="R"/>
        <Constant constantName="k" value="1"/></InputSet>"#,
    ));
}
