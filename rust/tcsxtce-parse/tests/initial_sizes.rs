//! Tests of an initialValue of binary data or of an array whose size or
//! count another value gives: refused by default (`--resolve-open
//! initial-binary-size:reject`, incomplete 1, and
//! `initial-array-count:reject`, undefined 62), and fitted to the value
//! that gives the size, as it is when the initial values are set, with
//! `current`; kept whole where encoding computes the size from the data.

mod xtce;

use tcsxtce_parse::model::{Error, Int, Lit, Mission};
use tcsxtce_parse::setting::Spelling;
use xtce::{dim, dynamic_with, fixed, mission, try_compile_with, Options};

/// An 8-bit unsigned type U8 and one E with an initialValue of 9.
const INTS: &str = r#"
    <IntegerParameterType name="U8" signed="false">
      <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
    <IntegerParameterType name="E" signed="false" initialValue="9">
      <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>"#;

/// Builds a packet P of a parameter N, of type U8, and a parameter D of a
/// type whose size or count N gives.
///
/// # Arguments
///
/// * `dtype`  - The XML of D's type, named T, beside [`INTS`].
/// * `n_init` - N's attributes after its type, such as its initialValue.
/// * `d_init` - D's attributes after its type.
/// * `cond`   - Whether D is included only when N isn't 0, so that N is
///              a field of P rather than computed from D's length.
///
/// # Returns
///
/// The XTCE document.
fn sized(dtype: &str, n_init: &str, d_init: &str, cond: bool) -> String {
    let when = if cond {
        r#"<IncludeCondition><Comparison parameterRef="N" value="0"
           comparisonOperator="!="/></IncludeCondition>"#
    } else {
        ""
    };
    mission(
        &format!(
            r#"<ParameterTypeSet>{INTS}{dtype}</ParameterTypeSet>
            <ParameterSet>
              <Parameter name="N" parameterTypeRef="U8"{n_init}/>
              <Parameter name="D" parameterTypeRef="T"{d_init}/>
            </ParameterSet>
            <ContainerSet><SequenceContainer name="P"><EntryList>
              <ParameterRefEntry parameterRef="N"/>
              <ParameterRefEntry parameterRef="D">{when}</ParameterRefEntry>
            </EntryList></SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

/// Binary data T whose size is N bytes.
///
/// # Returns
///
/// The type's XML.
fn binary() -> String {
    format!(
        r#"<BinaryParameterType name="T"><BinaryDataEncoding><SizeInBits>
        {}</SizeInBits></BinaryDataEncoding></BinaryParameterType>"#,
        dynamic_with("N", "8", "0")
    )
}

/// An array T of N elements of a type.
///
/// # Arguments
///
/// * `elem` - The elements' type.
///
/// # Returns
///
/// The type's XML.
fn array(elem: &str) -> String {
    format!(
        r#"<ArrayParameterType name="T" arrayTypeRef="{elem}">
        <DimensionList>{}</DimensionList></ArrayParameterType>"#,
        dim(&fixed(0), &dynamic_with("N", "1", "-1"))
    )
}

/// Compiles a document.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `resolve` - The `--resolve-open` value; empty for none.
///
/// # Returns
///
/// The mission.
///
/// # Errors
///
/// The text of the error, if the document doesn't compile.
fn compiled(text: &str, resolve: &'static str) -> Result<Mission, String> {
    let opts = if resolve.is_empty() {
        Options::default()
    } else {
        Options::resolving(resolve)
    };
    try_compile_with(&[text], &opts)
        .map_err(|e| e.render(Spelling::CommandLine))
}

/// Gives the initial value of the parameter D of packet P.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `resolve` - The `--resolve-open` value.
///
/// # Returns
///
/// The value, if D has one.
///
/// # Panics
///
/// If the document doesn't compile, or P has no field D.
fn d_initial(text: &str, resolve: &'static str) -> Option<Lit> {
    let m = compiled(text, resolve).unwrap_or_else(|e| panic!("{e}"));
    let n = m.nodes[0].get(&m.recs);
    n.fields
        .iter()
        .map(|f| f.1.get(&m.recs))
        .find(|l| l.name == "D")
        .expect("a field D")
        .initial
        .clone()
}

/// Gives the error a document draws.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `resolve` - The `--resolve-open` value.
///
/// # Returns
///
/// The error's text.
///
/// # Panics
///
/// If the document compiles.
fn refusal(text: &str, resolve: &'static str) -> String {
    match compiled(text, resolve) {
        Ok(_) => panic!("compiled, but should be refused"),
        Err(e) => e,
    }
}

/// Makes an array value of integers.
///
/// # Arguments
///
/// * `v` - The integers.
///
/// # Returns
///
/// The value.
fn ints(v: &[i64]) -> Lit {
    Lit::Array(v.iter().map(|i| Lit::Int(Int::from(*i))).collect())
}

/// The `--resolve-open` value that fits binary data.
const BIN: &str = "initial-binary-size:current";

/// The `--resolve-open` value that fits arrays.
const ARR: &str = "initial-array-count:current";

#[test]
fn a_binary_initial_value_whose_size_varies_is_rejected_by_default() {
    let text = sized(
        &binary(),
        r#" initialValue="2""#,
        r#" initialValue="AB""#,
        true,
    );
    let got = refusal(&text, "");
    for want in [
        "(incomplete 1)",
        "initial-binary-size:reject rejects it",
        "its other resolution, current",
        "parameter /Sat/D's initialValue",
    ] {
        assert!(got.contains(want), "{got:?} does not say {want:?}");
    }
}

#[test]
fn a_binary_initial_value_is_fitted_to_its_size_fields_initial_value() {
    // "Extra bits are truncated from the MSB (leftmost)" (XTCE 1.3 schema, line
    // 3351): the last N bytes are kept.
    let n2 = r#" initialValue="2""#;
    for (d, want) in [("ABCDEF", vec![0xcd, 0xef]), ("ABCD", vec![0xab, 0xcd])]
    {
        let text =
            sized(&binary(), n2, &format!(r#" initialValue="{d}""#), true);
        assert_eq!(d_initial(&text, BIN), Some(Lit::Bytes(want)), "{d}");
    }
    // A shorter value is refused (incomplete 2), or padded with zeros at
    // the front with initial-binary-short:pad.
    let text = sized(&binary(), n2, r#" initialValue="0A""#, true);
    let got = refusal(&text, BIN);
    for want in [
        "(incomplete 2)",
        "initial-binary-short:reject rejects it",
        "its other resolution, pad",
    ] {
        assert!(got.contains(want), "{got:?} does not say {want:?}");
    }
    let both = "initial-binary-size:current,initial-binary-short:pad";
    assert_eq!(d_initial(&text, both), Some(Lit::Bytes(vec![0x00, 0x0a])));
}

/// Binary data T whose size a DiscreteLookupList on N gives: 2 bytes
/// when N is 1, 3 when it is 2, and its defaultValue, 1, otherwise.
///
/// # Returns
///
/// The type's XML.
fn looked_up() -> String {
    r#"<BinaryParameterType name="T"><BinaryDataEncoding><SizeInBits>
    <DiscreteLookupList defaultValue="8">
      <DiscreteLookup value="16"><Comparison parameterRef="N" value="1"/>
      </DiscreteLookup>
      <DiscreteLookup value="24"><Comparison parameterRef="N" value="2"/>
      </DiscreteLookup>
    </DiscreteLookupList></SizeInBits></BinaryDataEncoding>
    </BinaryParameterType>"#
        .to_string()
}

#[test]
fn a_binary_initial_value_is_fitted_to_a_lookups_first_match() {
    let d = r#" initialValue="ABCDEF01""#;
    for (n, want) in [("1", vec![0xef, 0x01]), ("2", vec![0xcd, 0xef, 0x01])] {
        let text =
            sized(&looked_up(), &format!(r#" initialValue="{n}""#), d, true);
        assert_eq!(d_initial(&text, BIN), Some(Lit::Bytes(want)), "{n}");
    }
    // No entry matches N's initial value 3: "In the event that no
    // lookup condition evaluates to true, then this value will be used" (XTCE
    // 1.3 schema, line 1481), the defaultValue, 1 byte.
    let text = sized(&looked_up(), r#" initialValue="3""#, d, true);
    assert_eq!(d_initial(&text, BIN), Some(Lit::Bytes(vec![0x01])));
    // N has no initial value to compare.
    let text = sized(&looked_up(), "", d, true);
    let got = refusal(&text, BIN);
    assert!(got.contains("give N an initialValue"), "{got}");
}

#[test]
fn a_short_binary_initial_value_of_a_fixed_size_is_padded_on_request() {
    // A fixed size of 2 bytes, and a value of 1.
    let fixed2 = r#"<BinaryParameterType name="T" initialValue="0A">
        <BinaryDataEncoding><SizeInBits><FixedValue>16</FixedValue>
        </SizeInBits></BinaryDataEncoding></BinaryParameterType>"#;
    let text = sized(fixed2, "", "", false);
    let got = refusal(&text, "");
    assert!(
        got.contains("initial-binary-short:reject rejects it"),
        "{got}"
    );
    assert!(got.contains("a value of 1 byte for binary type"), "{got}");
    assert_eq!(
        d_initial(&text, "initial-binary-short:pad"),
        Some(Lit::Bytes(vec![0x00, 0x0a]))
    );
    // A whole value needs neither.
    let whole = fixed2.replace(r#""0A""#, r#""000A""#);
    let text = sized(&whole, "", "", false);
    assert_eq!(d_initial(&text, ""), Some(Lit::Bytes(vec![0x00, 0x0a])));
}

#[test]
fn a_binary_initial_value_is_whole_where_its_size_is_computed() {
    // N gives only D's size, so encoding computes it from D's length.
    let text = sized(
        &binary(),
        r#" initialValue="1""#,
        r#" initialValue="ABCDEF""#,
        false,
    );
    assert_eq!(
        d_initial(&text, BIN),
        Some(Lit::Bytes(vec![0xab, 0xcd, 0xef]))
    );
    // N need have no initialValue then.
    let text = sized(&binary(), "", r#" initialValue="ABCDEF""#, false);
    assert_eq!(
        d_initial(&text, BIN),
        Some(Lit::Bytes(vec![0xab, 0xcd, 0xef]))
    );
}

#[test]
fn a_binary_initial_value_needs_its_size_fields_initial_value() {
    let text = sized(&binary(), "", r#" initialValue="AB""#, true);
    let got = refusal(&text, BIN);
    for want in ["/Sat/P: parameter /Sat/D's initialValue", "no initialValue"] {
        assert!(got.contains(want), "{got:?} does not say {want:?}");
    }
}

#[test]
fn a_binary_initial_value_is_fitted_only_to_whole_bytes() {
    // N counts bits here: 4 bits is half a byte.
    let bits = binary()
        .replace(&dynamic_with("N", "8", "0"), &dynamic_with("N", "1", "0"));
    let text =
        sized(&bits, r#" initialValue="4""#, r#" initialValue="AB""#, true);
    let reject = "initial-binary-size:current,binary-partial:reject";
    let got = refusal(&text, reject);
    assert!(got.contains("isn't a whole number of bytes"), "{got}");
    // Under binary-partial:right-aligned (undefined 5) the 4 bits are
    // held right-aligned in a byte: AB's last 4 bits, B (the user's
    // decision Q-175-F2, 2026-12-30).
    let right = "initial-binary-size:current,binary-partial:right-aligned";
    assert_eq!(d_initial(&text, right), Some(Lit::Bytes(vec![0x0b])));
    let text = sized(
        &bits,
        r#" initialValue="8""#,
        r#" initialValue="ABCD""#,
        true,
    );
    assert_eq!(d_initial(&text, BIN), Some(Lit::Bytes(vec![0xcd])));
}

/// Builds a packet P of a parameter D of an aggregate type T of a U8
/// member L and binary data V whose size, in bytes, L gives.
///
/// # Arguments
///
/// * `t_init` - T's attributes, such as its initialValue.
/// * `d_init` - D's attributes after its type.
///
/// # Returns
///
/// The XTCE document.
fn member_sized(t_init: &str, d_init: &str) -> String {
    let types = format!(
        r#"<BinaryParameterType name="V"><BinaryDataEncoding><SizeInBits>
        {}</SizeInBits></BinaryDataEncoding></BinaryParameterType>
        <AggregateParameterType name="T"{t_init}><MemberList>
          <Member name="L" typeRef="U8"/><Member name="V" typeRef="V"/>
        </MemberList></AggregateParameterType>"#,
        dynamic_with("L", "8", "0")
    );
    sized(&types, "", d_init, false)
}

#[test]
fn a_types_initial_value_sized_from_outside_its_aggregate_is_refused() {
    // V's size comes from the parameter N, which only a packet holds.
    let types = format!(
        r#"<BinaryParameterType name="V"><BinaryDataEncoding><SizeInBits>
        {}</SizeInBits></BinaryDataEncoding></BinaryParameterType>
        <AggregateParameterType name="T"
          initialValue='{{"V": "ABCD"}}'><MemberList>
          <Member name="V" typeRef="V"/>
        </MemberList></AggregateParameterType>"#,
        dynamic_with("N", "8", "0")
    );
    let got = refusal(&sized(&types, r#" initialValue="1""#, "", false), BIN);
    assert!(got.contains("outside the aggregate it is in"), "{got}");
    assert!(
        got.contains("give the initialValue to the parameter or argument"),
        "{got}"
    );
}

#[test]
fn a_size_from_an_array_varying_after_its_first_dimension_is_refused() {
    // M[1][0] is at 1 + 1 * d, d the size of M's second dimension.
    let text = mission(
        r#"<ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
            <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <ArrayParameterType name="MA" arrayTypeRef="U8"><DimensionList>
            <Dimension><StartingIndex><FixedValue>0</FixedValue>
              </StartingIndex><EndingIndex><FixedValue>1</FixedValue>
              </EndingIndex></Dimension>
            <Dimension><StartingIndex><FixedValue>0</FixedValue>
              </StartingIndex><EndingIndex><DynamicValue>
              <ParameterInstanceRef parameterRef="K"/></DynamicValue>
              </EndingIndex></Dimension>
          </DimensionList></ArrayParameterType>
          <BinaryParameterType name="T"><BinaryDataEncoding><SizeInBits>
            <DynamicValue><ParameterInstanceRef parameterRef="M[1][0]"/>
            <LinearAdjustment slope="8"/></DynamicValue></SizeInBits>
          </BinaryDataEncoding></BinaryParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="K" parameterTypeRef="U8" initialValue="0"/>
          <Parameter name="M" parameterTypeRef="MA"
            initialValue="[[1], [2]]"/>
          <Parameter name="D" parameterTypeRef="T" initialValue="ABCD"/>
        </ParameterSet>
        <ContainerSet><SequenceContainer name="P"><EntryList>
          <ParameterRefEntry parameterRef="K"/>
          <ParameterRefEntry parameterRef="M"/>
          <ParameterRefEntry parameterRef="D"/>
        </EntryList></SequenceContainer></ContainerSet>"#,
        "",
    );
    let resolve = "initial-binary-size:current,initial-array-count:current,\
                   json-dimensions:nested";
    let got = refusal(&text, resolve);
    assert!(
        got.contains("varies in a dimension after the first"),
        "{got}"
    );
    assert!(got.contains("take the size from a value outside"), "{got}");
}

#[test]
fn a_binary_member_sized_by_an_earlier_member_is_refused() {
    // XTCE's DynamicValue names a parameter, not a member of the
    // aggregate, so the size of V names a parameter L that isn't defined,
    // whatever the initial values; member-reference:yamcs reads member
    // references only for a command's array counts, as Yamcs does.
    for (t_init, d_init) in [
        ("", r#" initialValue='{"L": 1, "V": "ABCD"}'"#),
        (r#" initialValue='{"L": 1, "V": "ABCD"}'"#, ""),
    ] {
        let text = member_sized(t_init, d_init);
        for resolve in [BIN, ""] {
            let got = refusal(&text, resolve);
            assert!(
                got.contains("unresolved parameter reference 'L'"),
                "{got}"
            );
        }
    }
}

#[test]
fn an_array_initial_value_whose_count_varies_is_rejected_by_default() {
    let text = sized(
        &array("U8"),
        r#" initialValue="2""#,
        r#" initialValue="[1, 2, 3]""#,
        true,
    );
    let got = refusal(&text, "");
    for want in [
        "(undefined 62)",
        "initial-array-count:reject rejects it",
        "its other resolution, current",
    ] {
        assert!(got.contains(want), "{got:?} does not say {want:?}");
    }
}

#[test]
fn an_array_initial_value_is_cut_or_filled_to_its_count() {
    let d = r#" initialValue="[1, 2, 3]""#;
    let text = sized(&array("U8"), r#" initialValue="2""#, d, true);
    assert_eq!(d_initial(&text, ARR), Some(ints(&[1, 2])));
    // Filled out with the element type's initialValue.
    let text = sized(&array("E"), r#" initialValue="5""#, d, true);
    assert_eq!(d_initial(&text, ARR), Some(ints(&[1, 2, 3, 9, 9])));
    // An element type without one has nothing to fill out with.
    let text = sized(&array("U8"), r#" initialValue="5""#, d, true);
    let got = refusal(&text, ARR);
    assert!(
        got.contains("element type /Sat/U8 has no initialValue"),
        "{got}"
    );
    // Nor has a count without an initial value.
    let text = sized(&array("U8"), "", d, true);
    let got = refusal(&text, ARR);
    assert!(got.contains("no initialValue"), "{got}");
}

#[test]
fn an_array_initial_value_is_whole_where_its_count_is_computed() {
    let d = r#" initialValue="[1, 2, 3]""#;
    let text = sized(&array("U8"), r#" initialValue="1""#, d, false);
    assert_eq!(d_initial(&text, ARR), Some(ints(&[1, 2, 3])));
}

#[test]
fn an_array_of_several_dimensions_is_cut_in_the_one_that_varies() {
    // Two rows of N: [[1, 2, 3], [4, 5, 6]] cut to N = 2.
    let t = format!(
        r#"<ArrayParameterType name="T" arrayTypeRef="U8"><DimensionList>
        {}{}</DimensionList></ArrayParameterType>"#,
        dim(&fixed(0), &fixed(1)),
        dim(&fixed(0), &dynamic_with("N", "1", "-1"))
    );
    let d = r#" initialValue="[[1, 2, 3], [4, 5, 6]]""#;
    let text = sized(&t, r#" initialValue="2""#, d, true);
    let both = "initial-array-count:current,json-dimensions:nested";
    assert_eq!(d_initial(&text, both), Some(ints(&[1, 2, 4, 5])));
    let got = refusal(&text, ARR);
    assert!(got.contains("json-dimensions:reject rejects it"), "{got}");
    // Rows of different lengths are refused.
    let d = r#" initialValue="[[1, 2, 3], [4, 5]]""#;
    let text = sized(&t, r#" initialValue="2""#, d, true);
    let got = refusal(&text, both);
    assert!(got.contains("element [1]: an array of 2 elements"), "{got}");
}

#[test]
fn an_unfitted_value_is_never_left_in_the_model() {
    // A size from outside an aggregate, given in the type, which no packet
    // can fit for every use of the type.
    let types = format!(
        r#"<BinaryParameterType name="V"><BinaryDataEncoding><SizeInBits>
        {}</SizeInBits></BinaryDataEncoding></BinaryParameterType>
        <AggregateParameterType name="T"><MemberList>
          <Member name="V" typeRef="V" initialValue="AB"/>
        </MemberList></AggregateParameterType>"#,
        dynamic_with("N", "8", "0")
    );
    let text = sized(&types, r#" initialValue="1""#, "", true);
    match try_compile_with(&[&text], &Options::resolving(BIN)) {
        Err(Error::Unsupported(m)) => {
            let m: String = m.render(Spelling::CommandLine);
            assert!(m.contains("give the initialValue to the"), "{m}");
        }
        other => panic!("not refused as unsupported: {other:?}"),
    }
}

/// A command Go of argument A, of aggregate type Agg: its member N, then
/// its member Cells, an array counted by ArgumentInstanceRef N, which
/// names no argument but, as Yamcs reads it, the member N.
///
/// # Arguments
///
/// * `a_init` - A's attributes after its type, such as its initialValue.
///
/// # Returns
///
/// The XTCE document.
fn member_counted(a_init: &str) -> String {
    mission(
        "",
        &format!(
            r#"<ArgumentTypeSet>
            <IntegerArgumentType name="U8"><IntegerDataEncoding
            sizeInBits="8"/></IntegerArgumentType>
            <IntegerArgumentType name="E" initialValue="9">
            <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
            <ArrayArgumentType name="Cells" arrayTypeRef="E">
            <DimensionList><Dimension><StartingIndex><FixedValue>0
            </FixedValue></StartingIndex><EndingIndex><DynamicValue>
            <ArgumentInstanceRef argumentRef="N"/>
            <LinearAdjustment intercept="-1"/></DynamicValue></EndingIndex>
            </Dimension></DimensionList></ArrayArgumentType>
            <AggregateArgumentType name="Agg"><MemberList>
            <Member name="N" typeRef="U8"/>
            <Member name="Cells" typeRef="Cells"/></MemberList>
            </AggregateArgumentType>
            </ArgumentTypeSet><MetaCommandSet><MetaCommand name="Go">
            <ArgumentList><Argument name="A" argumentTypeRef="Agg"{a_init}/>
            </ArgumentList><CommandContainer name="GoContainer"><EntryList>
            <ArgumentRefEntry argumentRef="A"/></EntryList>
            </CommandContainer></MetaCommand></MetaCommandSet>"#
        ),
    )
}

/// The departures that read a member as an array's count, as Yamcs does.
const YAMCS: &str = "aggregate-array:yamcs,member-reference:yamcs";

/// Gives the initial value of the argument A of the command Go.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `resolve` - The `--resolve-open` value.
///
/// # Returns
///
/// The value, if A has one.
///
/// # Panics
///
/// If the document doesn't compile, or no command has an argument A.
fn a_initial(text: &str, resolve: &'static str) -> Option<Lit> {
    let opts = Options {
        resolve: vec![resolve],
        ..Options::matching(YAMCS)
    };
    let m = try_compile_with(&[text], &opts).unwrap_or_else(|e| panic!("{e}"));
    m.nodes
        .iter()
        .flat_map(|n| n.get(&m.recs).fields.clone())
        .map(|f| f.1.get(&m.recs))
        .find(|l| l.name == "A")
        .expect("an argument A")
        .initial
        .clone()
}

#[test]
fn an_array_member_counted_by_an_earlier_member_is_fitted_under_yamcs() {
    // member-reference:yamcs reads N as Cells' count, so Cells is cut,
    // or filled out with E's initialValue, to N's initialValue.
    for (cells, want) in [("[1, 2, 3]", vec![1, 2]), ("[1]", vec![1, 9])] {
        let init = format!(r#" initialValue='{{"N": 2, "Cells": {cells}}}'"#);
        let text = member_counted(&init);
        let got = a_initial(&text, ARR);
        let want = Lit::Aggregate(vec![
            Some(Lit::Int(Int::from(2))),
            Some(ints(&want)),
        ]);
        assert_eq!(got, Some(want), "{cells}");
    }
}
