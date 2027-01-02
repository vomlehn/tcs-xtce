//! Tests of constructs that XTCE's texts say can't be meant but that no
//! validation rule of the schema (an `appinfo`) forbids: the document is
//! valid, so tcs-xtce refuses each as unsupported, and
//! `--skip-unsupported` leaves out what holds it (see "References that
//! name nothing" in the manual). They are a time type's baseType naming
//! another kind of type (only a `documentation` annotation, XTCE 1.3
//! schema lines 3311 and 3337), an IndirectParameterRefEntry chosen by a
//! value that can't be a parameter's name (only documentation, line 574,
//! and the Element Description, CCSDS 660.1-G-2, 4.3.4.8.8), and an index
//! outside an array's indexes (nothing at all). The like constructs that
//! an appinfo does forbid stay invalid, with `--skip-unsupported` too:
//! the baseType of a type other than a time type naming another kind of
//! type ("Must be derived from a like type", lines 3240 and 3284).

mod assign;
mod xtce;

use assign::{assign, derived, WHOLE};
use xtce::{
    assert_invalid, compile_skipping, dim, fixed, mission, unsupported,
};

/// What every refusal of such a construct says, in part.
const VALID_BUT: &str = "No validation rule of XTCE forbids it";

/// What every refusal of such a construct says of the document, in part.
const VALID: &str = "so the document is valid, but tcs-xtce can't";

/// Checks that a document is refused as unsupported, saying that it is
/// valid and why, and that under `--skip-unsupported` it compiles, the
/// refusal listed with what is left out.
///
/// # Arguments
///
/// * `text` - The document.
/// * `want` - What the refusal must say, in part, such as what it cites
///            and how to fix it; each is checked.
///
/// # Panics
///
/// If it isn't refused as unsupported, or doesn't say so, or is refused
/// under `--skip-unsupported`.
fn assert_valid_but_unusable(text: &str, want: &[&str]) {
    let got = unsupported(text);
    for w in want.iter().chain(&[VALID_BUT, VALID]) {
        assert!(got.contains(w), "{got:?} does not say {w:?}");
    }
    let m = compile_skipping(text);
    assert!(
        m.skipped.iter().any(|s| s.contains(want[0])),
        "{:?} is not skipped: {:?}",
        want[0],
        m.skipped
    );
}

/// Builds telemetry whose ParameterTypeSet holds U8, an 8-bit unsigned
/// integer, and `types`.
///
/// # Arguments
///
/// * `types` - More types' XML.
///
/// # Returns
///
/// The XTCE document.
fn types_mission(types: &str) -> String {
    mission(
        &format!(
            r#"<ParameterTypeSet>
              <IntegerParameterType name="U8" signed="false">
              <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
              {types}
            </ParameterTypeSet>"#
        ),
        "",
    )
}

/// A relative time type R, in seconds held in an 8-bit integer.
const RELATIVE: &str = r#"<RelativeTimeParameterType name="R">
    <Encoding><IntegerDataEncoding sizeInBits="8"/></Encoding>
    </RelativeTimeParameterType>"#;

#[test]
fn a_time_type_based_on_an_integer_type_is_valid_but_unsupported() {
    let text =
        types_mission(r#"<RelativeTimeParameterType name="T" baseType="U8"/>"#);
    assert_valid_but_unusable(
        &text,
        &[
            "type /Sat/T: its baseType /Sat/U8 is another kind of type, \
             IntegerParameterType",
            "XTCE 1.3 schema lines 3311 and 3337; XTCE 1.2 lines 3158 and \
             3184",
            "name a type of its own kind, RelativeTimeParameterType,",
        ],
    );
}

#[test]
fn an_absolute_time_type_based_on_a_relative_one_is_valid_but_unsupported() {
    let text = types_mission(&format!(
        r#"{RELATIVE}<AbsoluteTimeParameterType name="T" baseType="R"/>"#
    ));
    assert_valid_but_unusable(
        &text,
        &[
            "type /Sat/T: its baseType /Sat/R is another kind of type, \
             RelativeTimeParameterType",
            "name a type of its own kind, AbsoluteTimeParameterType,",
        ],
    );
}

#[test]
fn an_integer_type_based_on_a_time_type_is_invalid() {
    // The appinfo covers every data type but the time types, whatever
    // the kind of its baseType.
    let text = types_mission(&format!(
        r#"{RELATIVE}<IntegerParameterType name="T" baseType="R"/>"#
    ));
    assert_invalid(
        &text,
        "type /Sat/T: its baseType /Sat/R is another kind of type, \
         RelativeTimeParameterType. A validation rule of XTCE forbids it",
    );
    assert_invalid(&text, "XTCE 1.3 schema lines 3240 and 3284");
    assert_invalid(&text, "name a type of its own kind, IntegerParameterType,");
}

/// Builds telemetry whose container P has an IndirectParameterRefEntry
/// chosen by S, of the type `ty` defines as T.
///
/// # Arguments
///
/// * `ty` - The XML of type T, with U8 to build on.
///
/// # Returns
///
/// The XTCE document.
fn indirect_mission(ty: &str) -> String {
    mission(
        &format!(
            r#"<ParameterTypeSet>
              <IntegerParameterType name="U8" signed="false">
              <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
              {ty}
            </ParameterTypeSet>
            <ParameterSet>
              <Parameter name="A" parameterTypeRef="U8"/>
              <Parameter name="S" parameterTypeRef="T"/>
            </ParameterSet>
            <ContainerSet>
              <SequenceContainer name="P"><EntryList>
                <ParameterRefEntry parameterRef="S"/>
                <IndirectParameterRefEntry>
                <ParameterInstance parameterRef="S"/>
                </IndirectParameterRefEntry>
              </EntryList></SequenceContainer>
            </ContainerSet>"#
        ),
        "",
    )
}

#[test]
fn an_indirect_entry_chosen_by_a_value_that_is_no_name_is_unsupported() {
    for (kind, ty) in [
        (
            "float",
            r#"<FloatParameterType name="T">
               <FloatDataEncoding sizeInBits="32"/></FloatParameterType>"#,
        ),
        (
            "binary",
            r#"<BinaryParameterType name="T"><BinaryDataEncoding>
               <SizeInBits><FixedValue>8</FixedValue></SizeInBits>
               </BinaryDataEncoding></BinaryParameterType>"#,
        ),
        (
            "time",
            r#"<RelativeTimeParameterType name="T"><Encoding>
               <IntegerDataEncoding sizeInBits="8"/></Encoding>
               </RelativeTimeParameterType>"#,
        ),
        (
            "array",
            r#"<ArrayParameterType name="T" arrayTypeRef="U8">
               <DimensionList><Dimension>
               <StartingIndex><FixedValue>0</FixedValue></StartingIndex>
               <EndingIndex><FixedValue>1</FixedValue></EndingIndex>
               </Dimension></DimensionList></ArrayParameterType>"#,
        ),
        (
            "aggregate",
            r#"<AggregateParameterType name="T"><MemberList>
               <Member name="m" typeRef="U8"/>
               </MemberList></AggregateParameterType>"#,
        ),
    ] {
        let found = format!(
            "container /Sat/P: an IndirectParameterRefEntry chosen by \
             {kind} value /Sat/S, which can't be a parameter's name or alias"
        );
        assert_valid_but_unusable(
            &indirect_mission(ty),
            &[
                &found,
                "XTCE 1.3 schema line 574; XTCE 1.2 line 537",
                "CCSDS 660.1-G-2, 4.3.4.8.8",
                "choose it by an integer, a string, an enumeration or a \
                 boolean",
            ],
        );
    }
}

/// Builds telemetry whose container C holds array Arr, of U8 with
/// `dims`, and then B, included when `ref_` is 1.
///
/// # Arguments
///
/// * `dims` - The XML of Arr's type's Dimensions.
/// * `ref_` - The parameterRef of B's IncludeCondition, such as `Arr[3]`.
///
/// # Returns
///
/// The XTCE document.
fn indexed_mission(dims: &str, ref_: &str) -> String {
    mission(
        &format!(
            r#"<ParameterTypeSet>
              <IntegerParameterType name="U8" signed="false">
              <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
              <ArrayParameterType name="AT" arrayTypeRef="U8">
              <DimensionList>{dims}</DimensionList></ArrayParameterType>
            </ParameterTypeSet>
            <ParameterSet>
              <Parameter name="Arr" parameterTypeRef="AT"/>
              <Parameter name="B" parameterTypeRef="U8"/>
            </ParameterSet>
            <ContainerSet><SequenceContainer name="C"><EntryList>
              <ParameterRefEntry parameterRef="Arr"/>
              <ParameterRefEntry parameterRef="B">
                <IncludeCondition>
                <Comparison parameterRef="{ref_}" value="1"/>
                </IncludeCondition>
              </ParameterRefEntry>
            </EntryList></SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

#[test]
fn an_index_past_an_arrays_last_is_valid_but_unsupported() {
    let text = indexed_mission(&dim(&fixed(0), &fixed(2)), "Arr[3]");
    assert_valid_but_unusable(
        &text,
        &[
            "index 3 is outside the array's indexes, 0 to 2",
            "no appinfo of the schema requires an index",
            "refer to an element the array hasn't",
            "give an index from 0 to 2",
        ],
    );
}

#[test]
fn an_index_before_an_arrays_first_is_valid_but_unsupported() {
    let text = indexed_mission(&dim(&fixed(1), &fixed(2)), "Arr[0]");
    assert_valid_but_unusable(
        &text,
        &[
            "index 0 is outside the array's indexes, 1 to 2",
            "give an index from 1 to 2",
        ],
    );
}

/// Builds telemetry whose container C holds array Arr, of U8 with
/// indexes 1 to 4, through an ArrayParameterRefEntry whose DimensionList
/// is `subset`.
///
/// # Arguments
///
/// * `subset` - The XML of the entry's Dimensions.
///
/// # Returns
///
/// The XTCE document.
fn subset_mission(subset: &str) -> String {
    let dims = dim(&fixed(1), &fixed(4));
    mission(
        &format!(
            r#"<ParameterTypeSet>
              <IntegerParameterType name="U8" signed="false">
              <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
              <ArrayParameterType name="AT" arrayTypeRef="U8">
              <DimensionList>{dims}</DimensionList></ArrayParameterType>
            </ParameterTypeSet>
            <ParameterSet>
              <Parameter name="Arr" parameterTypeRef="AT"/>
            </ParameterSet>
            <ContainerSet><SequenceContainer name="C"><EntryList>
              <ArrayParameterRefEntry parameterRef="Arr">
              <DimensionList>{subset}</DimensionList>
              </ArrayParameterRefEntry>
            </EntryList></SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

#[test]
fn a_subset_starting_before_an_arrays_first_index_is_unsupported() {
    let text = subset_mission(&dim(&fixed(0), &fixed(2)));
    assert_valid_but_unusable(
        &text,
        &[
            "subset of Arr starts before its first index, 1",
            "or a subset's StartingIndex and EndingIndex",
            "start the subset at or after the array's first index",
        ],
    );
}

#[test]
fn a_subset_ending_after_an_arrays_last_index_is_unsupported() {
    let text = subset_mission(&dim(&fixed(2), &fixed(5)));
    assert_valid_but_unusable(
        &text,
        &[
            "subset of Arr ends after its last index, 4",
            "end the subset at or before the array's last index",
        ],
    );
}

#[test]
fn an_argument_index_outside_its_array_is_valid_but_unsupported() {
    // AB is an array of two booleans, indexes 0 and 1.
    let text = derived("AB", &assign("x[2]", "true"), WHOLE);
    assert_valid_but_unusable(
        &text,
        &[
            "index 2 of 'x' is outside its type /Sat/AB's indexes, 0 to 1",
            "give an index inside them",
        ],
    );
}
