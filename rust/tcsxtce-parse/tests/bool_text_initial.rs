//! A boolean's initialValue, and a boolean read from text, under
//! `--resolve-open boolean-value:string`, where a boolean's engineering
//! value is the text of its oneStringValue or zeroStringValue (ambiguous
//! 22): the value read from the document's literal is that text, as a
//! value set through the API is, so a store starts with it rather than
//! panicking, and text sets the value rather than being refused.

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{numbered, Datum, Form, Mission, Resolutions};

/// A boolean parameter and a boolean argument, each with an
/// initialValue of its type, false, and a seven-bit argument to fill
/// the command's byte.
const DOC: &str = r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
    name="Demo">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <BooleanParameterType name="P" oneStringValue="true"
          zeroStringValue="false" initialValue="false">
        <IntegerDataEncoding sizeInBits="1"/>
      </BooleanParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="Flag" parameterTypeRef="P"/>
    </ParameterSet>
  </TelemetryMetaData>
  <CommandMetaData>
    <ArgumentTypeSet>
      <BooleanArgumentType name="T" oneStringValue="true"
          zeroStringValue="false" initialValue="false">
        <IntegerDataEncoding sizeInBits="1" encoding="unsigned"/>
      </BooleanArgumentType>
      <IntegerArgumentType name="U7" signed="false" sizeInBits="7">
        <IntegerDataEncoding sizeInBits="7" encoding="unsigned"/>
      </IntegerArgumentType>
    </ArgumentTypeSet>
    <MetaCommandSet>
      <MetaCommand name="Set">
        <ArgumentList>
          <Argument name="v" argumentTypeRef="T"/>
          <Argument name="pad" argumentTypeRef="U7" initialValue="0"/>
        </ArgumentList>
        <CommandContainer name="SetPacket">
          <EntryList>
            <ArgumentRefEntry argumentRef="v"/>
            <ArgumentRefEntry argumentRef="pad"/>
          </EntryList>
        </CommandContainer>
      </MetaCommand>
    </MetaCommandSet>
  </CommandMetaData>
</SpaceSystem>"#;

/// Reads the mission under `boolean-value:string`.
///
/// # Arguments
///
/// * `initial` - Whether the boolean types keep their initialValue, so
///               that a test of text alone doesn't rest on the store
///               starting with one.
///
/// # Returns
///
/// The mission.
fn mission(initial: bool) -> Mission {
    // An argument with no initialValue is sent as zero (undefined 37).
    let (doc, opts) = if initial {
        (DOC.to_string(), vec!["boolean-value:string"])
    } else {
        (
            DOC.replace(r#" initialValue="false">"#, ">"),
            vec!["boolean-value:string", "argument-no-value:zero"],
        )
    };
    let r = Resolutions::parse(opts).unwrap();
    Mission::read_from_with(numbered([doc.as_bytes()]), &r).unwrap()
}

/// Gives a datum's debugging text, for comparing a datum `read_text`
/// passes, which borrows from it, after it returns.
///
/// # Arguments
///
/// * `d` - The datum, or `None`.
///
/// # Returns
///
/// Its text.
fn shown(d: Option<Datum<'_>>) -> String {
    format!("{d:?}")
}

#[test]
fn an_arguments_boolean_initial_value_starts_the_store_as_its_text() {
    let m = mission(true);
    let cmd = m.meta_command(m.top(), "/Demo/Set").unwrap();
    let v = m.argument(cmd, "v").unwrap();
    let store = m.store();
    assert_eq!(store.get(v), Some(Datum::Str("false")));
    let mut out = Buffer::with_capacity(8);
    let got = m.pack(cmd, &store, &mut out).map(|b| b.to_vec());
    assert_eq!(got.unwrap(), [0x00]);
}

#[test]
fn a_value_given_replaces_an_arguments_boolean_initial_value() {
    // The conformance suite's arg-initial-boolean: 1 then 0010101.
    let m = mission(true);
    let cmd = m.meta_command(m.top(), "/Demo/Set").unwrap();
    let mut store = m.store();
    store
        .set(m.argument(cmd, "v").unwrap(), Datum::Str("true"))
        .unwrap();
    store
        .set(m.argument(cmd, "pad").unwrap(), Datum::Int(21))
        .unwrap();
    let mut out = Buffer::with_capacity(8);
    let got = m.pack(cmd, &store, &mut out).map(|b| b.to_vec());
    assert_eq!(got.unwrap(), [0x95]);
}

#[test]
fn a_parameters_boolean_initial_value_starts_the_store_as_its_text() {
    let m = mission(true);
    let flag = m.parameter(m.top(), "/Demo/Flag").unwrap();
    let store = m.store();
    assert_eq!(store.get(flag), Some(Datum::Str("false")));
}

#[test]
fn a_boolean_set_from_text_is_its_text() {
    let m = mission(false);
    let cmd = m.meta_command(m.top(), "/Demo/Set").unwrap();
    let v = m.argument(cmd, "v").unwrap();
    let mut store = m.store();
    m.set_field_text(&mut store, cmd, "v", Form::Engineering, "true")
        .unwrap();
    assert_eq!(store.get(v), Some(Datum::Str("true")));
}

#[test]
fn a_boolean_read_from_text_is_its_text() {
    let m = mission(false);
    let t = m.parameter_type(m.top(), "/Demo/P").unwrap();
    let mut got = Vec::new();
    let n = m
        .read_text(&t, "true", &mut |_, d| got.push(shown(d)))
        .unwrap();
    assert_eq!(n, 1);
    assert_eq!(got, [shown(Some(Datum::Str("true")))]);
}

#[test]
fn a_booleans_text_is_given_as_text() {
    let m = mission(false);
    let cmd = m.meta_command(m.top(), "/Demo/Set").unwrap();
    let v = m.argument(cmd, "v").unwrap();
    let mut store = m.store();
    store.set(v, Datum::Str("true")).unwrap();
    let mut s = String::new();
    let had = m
        .get_field_text(&store, cmd, "v", Form::Engineering, &mut s)
        .unwrap();
    assert!(had, "v has a value");
    assert_eq!(s, "true");
}

#[test]
fn a_booleans_text_value_is_written_and_others_refused() {
    let m = mission(false);
    let t = m.parameter_type(m.top(), "/Demo/P").unwrap();
    let mut s = String::new();
    m.value_text(&t, &[Some(Datum::Str("false"))], &mut s)
        .unwrap();
    assert_eq!(s, "false");
    // Neither of its strings: out of range, as setting a slot says.
    let e = m.value_text(&t, &[Some(Datum::Str("maybe"))], &mut s);
    let e = e.unwrap_err().to_string();
    assert!(e.contains("out of range"), "{e}");
    // A boolean is of another kind than the string the slot takes.
    let e = m.value_text(&t, &[Some(Datum::Bool(true))], &mut s);
    let e = e.unwrap_err().to_string();
    assert!(e.contains("string"), "{e}");
}
