//! Tests of what the run-time codec gives a custom algorithm's function:
//! each input as the packet holds it, through [`Inputs`], whatever its
//! kind.

mod xtce;

use std::sync::{Arc, Mutex};
use tcsxtce_parse::dynxtce::numbered;

use tcsxtce_parse::dynxtce::{
    Algorithm, InputView, Inputs, Mission, Resolutions,
};
use xtce::mission;

/// A mission whose container P holds X, a U8; T, a boolean held as the
/// text `up` or `dn`; R, an array of three U8s; A, an aggregate of U8s M
/// and N; S, a two-character string; Z, a two-character string held as
/// binary data; and Y, a U8 included when X is 1. The CustomAlgorithm
/// Look takes each, the raw values of T, S and Z, and the Constant k, and
/// gives O. R is given as `r_`, since `r` is reserved.
const DOC: &str = r#"
  <ParameterTypeSet>
    <IntegerParameterType name="U8" signed="false">
      <IntegerDataEncoding sizeInBits="8"/>
    </IntegerParameterType>
    <BooleanParameterType name="Txt" oneStringValue="up"
        zeroStringValue="dn">
      <StringDataEncoding><SizeInBits><Fixed><FixedValue>16</FixedValue>
      </Fixed></SizeInBits></StringDataEncoding>
    </BooleanParameterType>
    <ArrayParameterType name="Arr" arrayTypeRef="U8"><DimensionList>
      <Dimension><StartingIndex><FixedValue>0</FixedValue></StartingIndex>
      <EndingIndex><FixedValue>2</FixedValue></EndingIndex></Dimension>
    </DimensionList></ArrayParameterType>
    <AggregateParameterType name="Pair"><MemberList>
      <Member name="M" typeRef="U8"/><Member name="N" typeRef="U8"/>
    </MemberList></AggregateParameterType>
    <StringParameterType name="Str">
      <StringDataEncoding><SizeInBits><Fixed><FixedValue>16</FixedValue>
      </Fixed></SizeInBits></StringDataEncoding>
    </StringParameterType>
    <StringParameterType name="BStr">
      <BinaryDataEncoding><SizeInBits><FixedValue>16</FixedValue>
      </SizeInBits></BinaryDataEncoding>
    </StringParameterType>
    <FloatParameterType name="F"><FloatDataEncoding sizeInBits="32"/>
    </FloatParameterType>
  </ParameterTypeSet>
  <ParameterSet>
    <Parameter name="X" parameterTypeRef="U8"/>
    <Parameter name="T" parameterTypeRef="Txt"/>
    <Parameter name="R" parameterTypeRef="Arr"/>
    <Parameter name="A" parameterTypeRef="Pair"/>
    <Parameter name="S" parameterTypeRef="Str"/>
    <Parameter name="Z" parameterTypeRef="BStr"/>
    <Parameter name="Y" parameterTypeRef="U8"/>
    <Parameter name="O" parameterTypeRef="F"/>
  </ParameterSet>
  <ContainerSet>
    <SequenceContainer name="P"><EntryList>
      <ParameterRefEntry parameterRef="X"/>
      <ParameterRefEntry parameterRef="T"/>
      <ParameterRefEntry parameterRef="R"/>
      <ParameterRefEntry parameterRef="A"/>
      <ParameterRefEntry parameterRef="S"/>
      <ParameterRefEntry parameterRef="Z"/>
      <ParameterRefEntry parameterRef="Y"><IncludeCondition>
        <Comparison parameterRef="X" value="1"/>
      </IncludeCondition></ParameterRefEntry>
    </EntryList></SequenceContainer>
  </ContainerSet>
  <AlgorithmSet><CustomAlgorithm name="Look"><InputSet>
    <InputParameterInstanceRef parameterRef="X"/>
    <InputParameterInstanceRef parameterRef="Y"/>
    <InputParameterInstanceRef parameterRef="R"/>
    <InputParameterInstanceRef parameterRef="A"/>
    <InputParameterInstanceRef parameterRef="T" inputName="t_raw"
        useCalibratedValue="false"/>
    <InputParameterInstanceRef parameterRef="S" inputName="s_raw"
        useCalibratedValue="false"/>
    <InputParameterInstanceRef parameterRef="Z" inputName="z_raw"
        useCalibratedValue="false"/>
    <Constant constantName="k" value="up"/>
  </InputSet><OutputSet>
    <OutputParameterRef parameterRef="O" outputName="o"/>
  </OutputSet><TriggerSet>
    <OnContainerUpdateTrigger containerRef="P"/>
  </TriggerSet></CustomAlgorithm></AlgorithmSet>"#;

/// Describes a value among the inputs.
///
/// # Arguments
///
/// * `v` - The value, or `None` if it is absent.
///
/// # Returns
///
/// `none`; a single value's datum; an aggregate's members as
/// `{name: value, ...}`; or an array's elements as `[value, ...]`.
fn describe(v: Option<InputView<'_>>) -> String {
    let Some(v) = v else {
        return "none".into();
    };
    if let Some(d) = v.datum() {
        return format!("{d:?}");
    }
    let parts: Vec<String> = (0..v.len())
        .map(|k| match v.member_name(k) {
            Some(n) => format!("{n}: {}", describe(v.child(k))),
            None => describe(v.child(k)),
        })
        .collect();
    if v.member_name(0).is_some() {
        format!("{{{}}}", parts.join(", "))
    } else {
        format!("[{}]", parts.join(", "))
    }
}

/// Describes every input, as Look's function is given them.
///
/// # Arguments
///
/// * `x` - The inputs.
///
/// # Returns
///
/// Each input's identifier and value, separated by spaces.
fn describe_all(x: &Inputs<'_>) -> String {
    let parts: Vec<String> = (0..x.len())
        .map(|i| format!("{}={}", x.ident(i).unwrap(), describe(x.view(i))))
        .collect();
    parts.join(" ")
}

/// Unpacks a packet of P and evaluates its algorithms.
///
/// # Arguments
///
/// * `hex` - The packet, in hexadecimal.
///
/// # Returns
///
/// What Look's function was given, described.
fn inputs_of(hex: &str) -> String {
    let r = Resolutions::parse([
        "string-fixed-padding:keep-padding,boolean-value:boolean",
    ])
    .unwrap();
    let mut m =
        Mission::read_from_with(numbered([mission(DOC, "").as_bytes()]), &r)
            .unwrap();
    assert_eq!(m.unsupported(), Vec::<String>::new());
    let seen = Arc::new(Mutex::new(String::new()));
    let keep = seen.clone();
    m.set_algorithm(
        "Look",
        Algorithm::outputs(move |x, out| {
            *keep.lock().unwrap() = describe_all(x);
            out[0] = 1.0;
            true
        }),
    )
    .unwrap();
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let data: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect();
    let mut scratch = m.scratch();
    m.unpack(p, &data, &mut scratch).unwrap();
    let mut outputs = Vec::new();
    m.derived(&scratch, |n, v| {
        outputs.push((n.to_string(), v.to_string()))
    })
    .unwrap();
    // O, the output parameter's XTCE name; o, its outputName, names it
    // only inside the algorithm.
    assert_eq!(outputs, [("O".to_string(), "1.0".to_string())]);
    let got = seen.lock().unwrap().clone();
    got
}

#[test]
fn every_kind_of_input_is_given_as_the_packet_holds_it() {
    // X 1, T "up", R [4, 5, 6], A {7, 8}, S "hi", Z "ok", Y 9. A
    // string's raw value is the string, unless it is held as binary data.
    assert_eq!(
        inputs_of("017570040506070868696f6b09"),
        "x=Int(1) y=Int(9) r_=[Int(4), Int(5), Int(6)] \
         a={M: Int(7), N: Int(8)} t_raw=Str(\"up\") s_raw=Str(\"hi\") \
         z_raw=Binary([111, 107]) k=Str(\"up\")"
    );
}

#[test]
fn an_input_that_is_absent_is_none() {
    // X 0, so no Y; T "dn".
    assert_eq!(
        inputs_of("00646e040506070868696f6b"),
        "x=Int(0) y=none r_=[Int(4), Int(5), Int(6)] \
         a={M: Int(7), N: Int(8)} t_raw=Str(\"dn\") s_raw=Str(\"hi\") \
         z_raw=Binary([111, 107]) k=Str(\"up\")"
    );
}
