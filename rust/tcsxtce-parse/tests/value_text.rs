//! Tests of values as text, in the form of a document's initialValue,
//! both ways, for every kind of value, and of giving and getting a
//! packet's fields by name.

mod xtce;

use num_bigint::BigInt;
use tcsxtce_parse::dynxtce::{
    from_big, numbered, Datum, Form, Mission, Resolutions, SetError, Type,
    ValueError,
};
use tcsxtce_parse::setting::Spelling;
use xtce::{dim, dynamic_with, fixed, mission};

/// The types the tests use, one of each kind, and arrays and an
/// aggregate of them.
const TYPES: &str = r#"
    <IntegerParameterType name="I8" signed="true">
      <IntegerDataEncoding sizeInBits="8" encoding="twosComplement"/>
    </IntegerParameterType>
    <IntegerParameterType name="I64" signed="true">
      <IntegerDataEncoding sizeInBits="64" encoding="twosComplement"/>
    </IntegerParameterType>
    <IntegerParameterType name="U64" signed="false">
      <IntegerDataEncoding sizeInBits="64"/>
    </IntegerParameterType>
    <IntegerParameterType name="I128" signed="true" sizeInBits="128">
      <IntegerDataEncoding sizeInBits="128" encoding="twosComplement"/>
    </IntegerParameterType>
    <IntegerParameterType name="U128" signed="false" sizeInBits="128">
      <IntegerDataEncoding sizeInBits="128"/>
    </IntegerParameterType>
    <FloatParameterType name="F64" sizeInBits="64">
      <FloatDataEncoding sizeInBits="64"/>
    </FloatParameterType>
    <EnumeratedParameterType name="E">
      <IntegerDataEncoding sizeInBits="8"/>
      <EnumerationList>
        <Enumeration value="0" label="OFF"/>
        <Enumeration value="1" label="ON"/>
        <Enumeration value="3" label="7"/>
      </EnumerationList>
    </EnumeratedParameterType>
    <BooleanParameterType name="B" oneStringValue="yes"
        zeroStringValue="no">
      <IntegerDataEncoding sizeInBits="8"/>
    </BooleanParameterType>
    <StringParameterType name="S">
      <StringDataEncoding><Variable maxSizeInBits="256">
        <TerminationChar>00</TerminationChar></Variable>
      </StringDataEncoding>
    </StringParameterType>
    <BinaryParameterType name="Bin4">
      <BinaryDataEncoding><SizeInBits><FixedValue>32</FixedValue>
      </SizeInBits></BinaryDataEncoding>
    </BinaryParameterType>
    <RelativeTimeParameterType name="Rel">
      <Encoding><FloatDataEncoding sizeInBits="64"/></Encoding>
    </RelativeTimeParameterType>
    <AbsoluteTimeParameterType name="Unix">
      <Encoding><FloatDataEncoding sizeInBits="64"/></Encoding>
      <ReferenceTime><Epoch>UNIX</Epoch></ReferenceTime>
    </AbsoluteTimeParameterType>
    <AbsoluteTimeParameterType name="Tai">
      <Encoding><FloatDataEncoding sizeInBits="64"/></Encoding>
      <ReferenceTime><Epoch>TAI</Epoch></ReferenceTime>
    </AbsoluteTimeParameterType>
    <ArrayParameterType name="A3" arrayTypeRef="I8">
      <DimensionList>DIM3</DimensionList>
    </ArrayParameterType>
    <ArrayParameterType name="A23" arrayTypeRef="I8">
      <DimensionList>DIM2DIM3</DimensionList>
    </ArrayParameterType>
    <ArrayParameterType name="AW" arrayTypeRef="I128">
      <DimensionList>DIM3</DimensionList>
    </ArrayParameterType>
    <ArrayParameterType name="AF" arrayTypeRef="F64">
      <DimensionList>DIM3</DimensionList>
    </ArrayParameterType>
    <AggregateParameterType name="Agg"><MemberList>
      <Member name="n" typeRef="I8"/>
      <Member name="f" typeRef="F64"/>
      <Member name="s" typeRef="S"/>
      <Member name="a" typeRef="A3"/>
    </MemberList></AggregateParameterType>
    <IntegerParameterType name="U8" signed="false">
      <IntegerDataEncoding sizeInBits="8"/>
    </IntegerParameterType>
    <BinaryParameterType name="BinN">
      <BinaryDataEncoding><SizeInBits>DYNBIN</SizeInBits>
      </BinaryDataEncoding>
    </BinaryParameterType>
    <ArrayParameterType name="AN" arrayTypeRef="I8">
      <DimensionList>DIMN</DimensionList>
    </ArrayParameterType>"#;

/// The mission's parameters, one of each type, and a packet P of them.
const PARAMS: &str = r#"
    <ParameterSet>
      <Parameter name="Num" parameterTypeRef="I8"/>
      <Parameter name="Mode" parameterTypeRef="E"/>
      <Parameter name="Name" parameterTypeRef="S"/>
      <Parameter name="Vec" parameterTypeRef="A3"/>
      <Parameter name="Rec" parameterTypeRef="Agg"/>
      <Parameter name="N" parameterTypeRef="U8"/>
      <Parameter name="Blob" parameterTypeRef="BinN"/>
      <Parameter name="List" parameterTypeRef="AN"/>
      <Parameter name="Grid" parameterTypeRef="A23"/>
    </ParameterSet>
    <ContainerSet><SequenceContainer name="P"><EntryList>
      <ParameterRefEntry parameterRef="Num"/>
      <ParameterRefEntry parameterRef="Mode"/>
      <ParameterRefEntry parameterRef="Name"/>
      <ParameterRefEntry parameterRef="Vec"/>
      <ParameterRefEntry parameterRef="Rec"/>
      <ParameterRefEntry parameterRef="N"/>
      <ParameterRefEntry parameterRef="Blob"/>
      <ParameterRefEntry parameterRef="List"/>
      <ParameterRefEntry parameterRef="Grid"/>
    </EntryList></SequenceContainer></ContainerSet>"#;

/// The readings the tests read the mission with, unless they say others:
/// tcs-xtce 0's, which take every form the tests write.
const OLD: &str = "all:tcsxtce-0,json-dimensions:nested";

/// Reads the test mission with readings of `--resolve-open`, and
/// `aggregate-array:allow`.
///
/// # Arguments
///
/// * `readings` - The readings, as `--resolve-open` takes them.
///
/// # Returns
///
/// The mission.
fn read(readings: &str) -> Mission {
    let types = TYPES
        .replace(
            "DIM2DIM3",
            &(dim(&fixed(0), &fixed(1)) + &dim(&fixed(0), &fixed(2))),
        )
        .replace("DIM3", &dim(&fixed(0), &fixed(2)))
        .replace("DYNBIN", &dynamic_with("N", "8", "0"))
        .replace("DIMN", &dim(&fixed(0), &dynamic_with("N", "1", "-1")));
    let doc = mission(
        &format!("<ParameterTypeSet>{types}</ParameterTypeSet>{PARAMS}"),
        "",
    );
    // The aggregate holds an array, which needs a reading of its own.
    let r = Resolutions::parse([readings, "aggregate-array:allow"]).unwrap();
    Mission::read_from_with(numbered([doc.as_bytes()]), &r).unwrap()
}

/// Looks one of the test mission's types up.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `name` - The type's name.
///
/// # Returns
///
/// The type.
fn ty(m: &Mission, name: &str) -> Type {
    m.parameter_type(m.top(), &format!("/Sat/{name}")).unwrap()
}

/// Says whether two values are the same, floats bit for bit and any NaN
/// the same as any other.
///
/// # Arguments
///
/// * `a` - One value.
/// * `b` - The other.
///
/// # Returns
///
/// Whether they are the same.
fn same(a: Option<Datum<'_>>, b: Option<Datum<'_>>) -> bool {
    match (a, b) {
        (Some(Datum::Float(x)), Some(Datum::Float(y)))
        | (Some(Datum::Time(x)), Some(Datum::Time(y))) => {
            x.to_bits() == y.to_bits() || (x.is_nan() && y.is_nan())
        }
        _ => a == b,
    }
}

/// Writes a value of a type as text, reads it back, and checks that it
/// reads back as the same value.
///
/// # Arguments
///
/// * `m`      - The mission.
/// * `name`   - The type's name.
/// * `values` - The value's scalars.
///
/// # Returns
///
/// The text.
fn round(m: &Mission, name: &str, values: &[Option<Datum<'_>>]) -> String {
    let t = ty(m, name);
    let mut text = String::new();
    m.value_text(&t, values, &mut text)
        .unwrap_or_else(|e| panic!("{name} {values:?}: {e}"));
    let mut n = 0;
    let got = m
        .read_text(&t, &text, &mut |i, d| {
            assert!(same(d, values[i]), "{name} {text:?}: [{i}] {d:?}");
            n += 1;
        })
        .unwrap_or_else(|e| panic!("{name} {text:?}: {e}"));
    assert_eq!((got, n), (values.len(), values.len()));
    text
}

/// Writes a scalar value as text, reads it back, and checks that it reads
/// back as the same value.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `name` - The type's name.
/// * `d`    - The value.
///
/// # Returns
///
/// The text.
fn one(m: &Mission, name: &str, d: Datum<'_>) -> String {
    round(m, name, &[Some(d)])
}

/// Writes a value of a type as text, expecting a refusal.
///
/// # Arguments
///
/// * `m`      - The mission.
/// * `name`   - The type's name.
/// * `values` - The value's scalars.
///
/// # Returns
///
/// The refusal's message.
fn unwritable(m: &Mission, name: &str, values: &[Option<Datum<'_>>]) -> String {
    let mut text = String::new();
    match m.value_text(&ty(m, name), values, &mut text) {
        Ok(()) => panic!("{name} {values:?} was written as {text:?}"),
        Err(e) => e.to_string(),
    }
}

/// Reads a value of a type from text, expecting a refusal.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `name` - The type's name.
/// * `text` - The text.
///
/// # Returns
///
/// The refusal's message.
fn unreadable(m: &Mission, name: &str, text: &str) -> String {
    match m.read_text(&ty(m, name), text, &mut |_, _| ()) {
        Ok(_) => panic!("{name}: {text:?} was read"),
        Err(e) => e.to_string(),
    }
}

#[test]
fn integers_of_every_size_round_trip() {
    let m = read(OLD);
    assert_eq!(one(&m, "I8", Datum::Int(-128)), "-128");
    assert_eq!(one(&m, "I8", Datum::Int(127)), "127");
    assert_eq!(one(&m, "I8", Datum::Int(0)), "0");
    one(&m, "I64", Datum::Int(i64::MIN.into()));
    one(&m, "I64", Datum::Int(i64::MAX.into()));
    assert_eq!(
        one(&m, "U64", Datum::Int(u64::MAX.into())),
        "18446744073709551615"
    );
    one(&m, "I128", Datum::Int(i128::MIN));
    one(&m, "I128", Datum::Int(i128::MAX));
    // Past i128, an unsigned 128-bit value is a wide one, or a UInt.
    let top = BigInt::from(u128::MAX);
    let wide = from_big(&top).unwrap();
    assert_eq!(one(&m, "U128", Datum::Big(&wide)), top.to_string());
    let t = ty(&m, "U128");
    let mut s = String::new();
    m.value_text(&t, &[Some(Datum::UInt(u128::MAX))], &mut s)
        .unwrap();
    assert_eq!(s, top.to_string());
    one(&m, "U128", Datum::Int(0));
    // What the type can't hold reads as an error naming it.
    let e = unreadable(&m, "I8", "128");
    assert!(e.contains("a value of type /Sat/I8"), "{e}");
}

#[test]
fn floats_round_trip_with_their_edge_cases() {
    let m = read(OLD);
    assert_eq!(one(&m, "F64", Datum::Float(0.1)), "1.0E-1");
    assert_eq!(one(&m, "F64", Datum::Float(-0.0)), "-0.0E0");
    assert_eq!(one(&m, "F64", Datum::Float(0.0)), "0.0E0");
    assert_eq!(one(&m, "F64", Datum::Float(f64::INFINITY)), "INF");
    assert_eq!(one(&m, "F64", Datum::Float(f64::NEG_INFINITY)), "-INF");
    assert_eq!(one(&m, "F64", Datum::Float(f64::NAN)), "NaN");
    for x in [f64::MAX, f64::MIN, f64::MIN_POSITIVE, 5e-324, -1.5, 1e300] {
        one(&m, "F64", Datum::Float(x));
    }
}

#[test]
fn enumerations_are_written_as_their_labels() {
    let m = read(OLD);
    assert_eq!(one(&m, "E", Datum::Enum(1)), "ON");
    assert_eq!(one(&m, "E", Datum::Enum(0)), "OFF");
    // A label that spells another number is still its own value, as
    // enum-number:label-first reads it.
    assert_eq!(one(&m, "E", Datum::Enum(3)), "7");
    let e = unwritable(&m, "E", &[Some(Datum::Enum(9))]);
    assert!(e.contains("a value of type /Sat/E can't be written"), "{e}");
    // A value of another kind is refused, saying what the type takes.
    let e = unwritable(&m, "E", &[Some(Datum::Int(1))]);
    assert!(
        e.contains("holds enum values, and an integer was given"),
        "{e}"
    );
}

#[test]
fn booleans_follow_the_boolean_readings() {
    let m = read(OLD);
    assert_eq!(one(&m, "B", Datum::Bool(true)), "yes");
    assert_eq!(one(&m, "B", Datum::Bool(false)), "no");
    // Under the default reading, a boolean written as either form is
    // refused, as a document's initialValue is: its type's strings aren't
    // true and false (ambiguous 8).
    let m = read(&format!("{OLD},boolean-values:reject"));
    let e = unwritable(&m, "B", &[Some(Datum::Bool(true))]);
    assert!(e.contains("boolean-values"), "{e}");
}

#[test]
fn strings_round_trip_with_backslashes_and_empty() {
    let m = read(OLD);
    assert_eq!(one(&m, "S", Datum::Str("")), "");
    assert_eq!(one(&m, "S", Datum::Str("a\\n")), "a\\\\n");
    assert_eq!(one(&m, "S", Datum::Str("  two\nlines  ")), "  two\nlines  ");
    one(&m, "S", Datum::Str("\u{e9}t\u{e9}"));
    // A string longer than its field is refused.
    let long = "x".repeat(40);
    let e = unwritable(&m, "S", &[Some(Datum::Str(&long))]);
    assert!(e.contains("does not fit"), "{e}");
}

#[test]
fn binary_data_round_trips_as_hex() {
    let m = read(OLD);
    let b = [0u8, 1, 0xab, 0xff];
    assert_eq!(one(&m, "Bin4", Datum::Binary(&b)), "0001ABFF");
    let e = unwritable(&m, "Bin4", &[Some(Datum::Binary(&b[..2]))]);
    assert!(e.contains("can't be written"), "{e}");
}

#[test]
fn times_round_trip_as_durations_and_dates() {
    let m = read(OLD);
    assert_eq!(one(&m, "Rel", Datum::Time(1.5)), "PT1.5S");
    assert_eq!(one(&m, "Rel", Datum::Time(-2.25)), "-PT2.25S");
    assert_eq!(one(&m, "Rel", Datum::Time(-0.0)), "-PT0S");
    one(&m, "Rel", Datum::Time(1e-9));
    one(&m, "Rel", Datum::Time(1e15 + 0.5));
    // A float is taken as a time's seconds, as setting the slot takes it.
    let t = ty(&m, "Rel");
    let mut s = String::new();
    m.value_text(&t, &[Some(Datum::Float(3.0))], &mut s)
        .unwrap();
    assert_eq!(s, "PT3S");
    let e = unwritable(&m, "Rel", &[Some(Datum::Time(f64::NAN))]);
    assert!(e.contains("xs:duration"), "{e}");
    assert_eq!(one(&m, "Unix", Datum::Time(0.0)), "1970-01-01T00:00:00Z");
    assert_eq!(
        one(&m, "Unix", Datum::Time(-0.75)),
        "1969-12-31T23:59:59.25Z"
    );
    one(&m, "Unix", Datum::Time(1_700_000_000.125));
    // TAI counts leap seconds, which the date and time leaves out.
    let tai_2020 = 1_956_528_037.0;
    assert_eq!(
        one(&m, "Tai", Datum::Time(tai_2020)),
        "2020-01-01T00:00:00Z"
    );
    one(&m, "Tai", Datum::Time(tai_2020 + 0.5));
    // 2016-12-31T23:59:60Z, a leap second, has no xs:dateTime.
    let e = unwritable(&m, "Tai", &[Some(Datum::Time(1_861_920_036.0))]);
    assert!(e.contains("leap second"), "{e}");
    let e = unwritable(&m, "Tai", &[Some(Datum::Time(0.0))]);
    assert!(e.contains("before 1972"), "{e}");
}

#[test]
fn arrays_round_trip_as_json() {
    let m = read(OLD);
    let v = |x: i128| Some(Datum::Int(x));
    assert_eq!(round(&m, "A3", &[v(1), v(-2), v(3)]), "[1, -2, 3]");
    assert_eq!(
        round(&m, "A23", &[v(1), v(2), v(3), v(4), v(5), v(6)]),
        "[[1, 2, 3], [4, 5, 6]]"
    );
    let f = |x: f64| Some(Datum::Float(x));
    round(&m, "AF", &[f(-0.0), f(f64::MAX), f(1e-300)]);
    let e = unwritable(&m, "AF", &[f(0.0), f(f64::NAN), f(1.0)]);
    assert!(e.contains("no form for NaN or an infinity"), "{e}");
    // JSON, as the reader takes it, holds integers of at most 64 bits.
    round(&m, "AW", &[v(i64::MIN.into()), v(u64::MAX.into()), v(0)]);
    let e = unwritable(&m, "AW", &[v(i128::MAX), v(0), v(0)]);
    assert!(e.contains("outside 64 bits"), "{e}");
    let e = unwritable(&m, "A3", &[v(1), None, v(3)]);
    assert!(e.contains("element [2] has a value"), "{e}");
    let e = unwritable(&m, "A3", &[v(1), v(2), None]);
    assert!(e.contains("element [2] has no value"), "{e}");
    let e = unwritable(&m, "A3", &[v(1), v(2)]);
    assert!(e.contains("the type has 3 values"), "{e}");
    let e = unreadable(&m, "A3", "[1, 2]");
    assert!(e.contains("has 3"), "{e}");
}

#[test]
fn arrays_of_two_dimensions_follow_the_json_readings() {
    let v = |x: i128| Some(Datum::Int(x));
    let six = [v(1), v(2), v(3), v(4), v(5), v(6)];
    // The default refuses them, as it does a document's.
    let m = read("all:tcsxtce-0");
    let e = unwritable(&m, "A23", &six);
    assert!(e.contains("json-dimensions:nested"), "{e}");
    let e = unreadable(&m, "A23", "[[1, 2, 3], [4, 5, 6]]");
    assert!(e.contains("json-dimensions"), "{e}");
    // Laid out first dimension fastest, the JSON still nests them in the
    // document's order.
    let m = read(&format!("{OLD},array-order:column-major"));
    let text = round(&m, "A23", &six);
    let mut slots = Vec::new();
    m.read_text(&ty(&m, "A23"), "[[1, 2, 3], [4, 5, 6]]", &mut |_, d| {
        slots.push(d.map(|d| format!("{d:?}")))
    })
    .unwrap();
    assert_eq!(text, "[[1, 3, 5], [2, 4, 6]]");
    assert_eq!(slots[1].as_deref(), Some("Int(4)"));
}

#[test]
fn aggregates_round_trip_as_json() {
    let m = read(OLD);
    let v = |x: i128| Some(Datum::Int(x));
    let rec = [
        v(-1),
        Some(Datum::Float(2.5)),
        Some(Datum::Str("say \"hi\"")),
        v(1),
        v(2),
        v(3),
    ];
    assert_eq!(
        round(&m, "Agg", &rec),
        r#"{"n": -1, "f": 2.5E0, "s": "say \"hi\"", "a": [1, 2, 3]}"#
    );
    // A member with no value is left out.
    let some = [v(4), None, None, None, None, None];
    assert_eq!(round(&m, "Agg", &some), r#"{"n": 4}"#);
    let e = unwritable(&m, "Agg", &[None; 6]);
    assert!(e.contains("it has no value"), "{e}");
    let e = unreadable(&m, "Agg", r#"{"n": 1, "z": 2}"#);
    assert!(e.contains("has no member 'z'"), "{e}");
}

#[test]
fn fields_are_given_and_got_by_name() {
    let m = read(OLD);
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut store = m.store();
    let eng = Form::Engineering;
    m.set_field(&mut store, p, "Num", eng, Datum::Int(-5))
        .unwrap();
    assert_eq!(m.get_field(&store, p, "Num", eng), Ok(Some(Datum::Int(-5))));
    m.set_field_text(&mut store, p, "Mode", eng, "ON").unwrap();
    assert_eq!(
        m.get_field(&store, p, "Mode", eng),
        Ok(Some(Datum::Enum(1)))
    );
    let mut s = String::new();
    assert_eq!(m.get_field_text(&store, p, "Mode", eng, &mut s), Ok(true));
    assert_eq!(s, "ON");
    // A whole aggregate, and a member of it.
    let rec = r#"{"n": 1, "f": 2.5E0, "s": "x", "a": [1, 2, 3]}"#;
    m.set_field_text(&mut store, p, "Rec", eng, rec).unwrap();
    let mut s = String::new();
    m.get_field_text(&store, p, "Rec", eng, &mut s).unwrap();
    assert_eq!(s, rec);
    m.set_field_text(&mut store, p, "Rec.a[1]", eng, "-7")
        .unwrap();
    let mut s = String::new();
    m.get_field_text(&store, p, "Rec.a", eng, &mut s).unwrap();
    assert_eq!(s, "[1, -7, 3]");
    // A field with no value writes nothing.
    let mut s = String::new();
    assert_eq!(m.get_field_text(&store, p, "Name", eng, &mut s), Ok(false));
    assert_eq!(s, "");
    // The raw value of a scalar.
    m.set_field_text(&mut store, p, "Num", Form::Raw, "9")
        .unwrap();
    assert_eq!(
        m.get_field(&store, p, "Num", Form::Raw),
        Ok(Some(Datum::Int(9)))
    );
}

#[test]
fn field_errors_name_the_field_and_what_it_takes() {
    let m = read(OLD);
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut store = m.store();
    let eng = Form::Engineering;
    let e = m
        .set_field(&mut store, p, "Num", eng, Datum::Str("x"))
        .unwrap_err();
    assert_eq!(
        e,
        ValueError::Kind {
            field: "Num of /Sat/P".into(),
            want: "int",
            given: "a string"
        }
    );
    assert!(e.to_string().starts_with("Num of /Sat/P holds int values"));
    let e = m
        .set_field(&mut store, p, "Mode", eng, Datum::Enum(9))
        .unwrap_err();
    assert_eq!(
        e,
        ValueError::Set {
            field: "Mode of /Sat/P".into(),
            error: SetError::OutOfRange
        }
    );
    let e = m
        .set_field_text(&mut store, p, "Num", eng, "12x")
        .unwrap_err()
        .to_string();
    assert!(e.starts_with("Num of /Sat/P: value '12x'"), "{e}");
    let e = m
        .set_field_text(&mut store, p, "Nope", eng, "1")
        .unwrap_err();
    assert!(matches!(e, ValueError::Lookup(_)), "{e:?}");
    let e = m
        .set_field_text(&mut store, p, "Rec", Form::Raw, "{}")
        .unwrap_err();
    assert_eq!(
        e,
        ValueError::Whole {
            field: "Rec of /Sat/P".into()
        }
    );
    // A refused whole value changes none of its slots.
    m.set_field_text(&mut store, p, "Vec", eng, "[1, 2, 3]")
        .unwrap();
    let e = m
        .set_field_text(&mut store, p, "Vec", eng, "[4, 5, 999]")
        .unwrap_err();
    assert!(matches!(e, ValueError::Read(_)), "{e:?}");
    let mut s = String::new();
    m.get_field_text(&store, p, "Vec", eng, &mut s).unwrap();
    assert_eq!(s, "[1, 2, 3]");
}

#[test]
fn sized_values_set_from_text_take_the_size_the_text_gives() {
    // A binary value whose size, and an array whose count, another value
    // gives are read whole from text, whatever initial-binary-size and
    // initial-array-count say of a document's initialValue: the text
    // gives its own size.
    for readings in [
        format!("{OLD},initial-array-count:reject,initial-binary-size:reject"),
        format!(
            "{OLD},initial-array-count:current,initial-binary-size:current"
        ),
    ] {
        let m = read(&readings);
        let p = m.container(m.top(), "/Sat/P").unwrap();
        let mut store = m.store();
        let eng = Form::Engineering;
        for (name, text, count) in [
            ("List", "[]", 0),
            ("List", "[5, -6, 7]", 3),
            ("List", "[1]", 1),
            ("Blob", "", 0),
            ("Blob", "010203", 3),
            ("Blob", "FF", 1),
        ] {
            m.set_field_text(&mut store, p, name, eng, text)
                .unwrap_or_else(|e| panic!("{readings}: {name}: {e}"));
            let mut s = String::new();
            m.get_field_text(&store, p, name, eng, &mut s).unwrap();
            assert_eq!(s, text, "{readings}: {name}");
            let slots = m.entry_slots(p, name).unwrap();
            let held = slots.iter().filter(|s| store.get(*s).is_some());
            match name {
                "List" => assert_eq!(held.count(), count, "{name} {text}"),
                _ => match store.get(slots.get(0).unwrap()) {
                    Some(Datum::Binary(b)) => assert_eq!(b.len(), count),
                    d => panic!("{name}: {d:?}"),
                },
            }
        }
    }
}

#[test]
fn a_json_refusal_names_the_setting_in_the_callers_terms() {
    let v = |x: i128| Some(Datum::Int(x));
    let six = [v(1), v(2), v(3), v(4), v(5), v(6)];
    let m = read("all:tcsxtce-0");
    let t = ty(&m, "A23");
    let eng = Form::Engineering;
    for (spelling, setting) in [
        (
            Spelling::Library,
            "Resolutions::parse([\"json-dimensions:nested\"])",
        ),
        (
            Spelling::C,
            "the resolve argument \"json-dimensions:nested\"",
        ),
        (
            Spelling::Python,
            "resolve_open=[\"json-dimensions:nested\"]",
        ),
        (
            Spelling::CommandLine,
            "--resolve-open json-dimensions:nested",
        ),
    ] {
        let mut text = String::new();
        let e = m
            .value_text_as(&t, &six, &mut text, spelling)
            .unwrap_err()
            .to_string();
        assert!(e.contains(setting), "{spelling:?}: {e}");
        assert!(!e.contains(['\u{1}', '\u{2}']), "{e}");
    }
    // Getting a field's text says the same.
    let mut store = m.store();
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let grid = m.entry_slots(p, "Grid").unwrap();
    for i in 0..grid.len() {
        store
            .set(grid.get(i).unwrap(), Datum::Int(i as i128))
            .unwrap();
    }
    for (spelling, setting) in [
        (
            Spelling::C,
            "the resolve argument \"json-dimensions:nested\"",
        ),
        (
            Spelling::Python,
            "resolve_open=[\"json-dimensions:nested\"]",
        ),
    ] {
        let mut text = String::new();
        let e = m
            .get_field_text_as(&store, p, "Grid", eng, &mut text, spelling)
            .unwrap_err()
            .to_string();
        assert!(e.contains(setting), "{spelling:?}: {e}");
    }
}
