//! Tests of what each issue's `--resolve-open` resolution `reject`
//! rejects: a document only where the issue's readings would give it
//! different results. The alarm issues' are in `parse_alarms.rs`.

mod xtce;

use xtce::{mission, try_compile_with, Options};

/// Builds a mission whose container P holds a parameter X of type T.
///
/// # Arguments
///
/// * `types` - The XML of the parameter types, T among them.
/// * `more`  - More containers.
///
/// # Returns
///
/// The XTCE document.
fn one_param(types: &str, more: &str) -> String {
    mission(
        &format!(
            r#"
            <ParameterTypeSet>{types}</ParameterTypeSet>
            <ParameterSet><Parameter name="X" parameterTypeRef="T"/>
            </ParameterSet>
            <ContainerSet><SequenceContainer name="P"><EntryList>
              <ParameterRefEntry parameterRef="X"/>
            </EntryList></SequenceContainer>{more}</ContainerSet>"#
        ),
        "",
    )
}

/// Compiles a document with `--resolve-open` values.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `resolve` - The `--resolve-open` values.
///
/// # Returns
///
/// Nothing, or the error's text.
fn resolved(text: &str, resolve: &'static str) -> Result<(), String> {
    try_compile_with(&[text], &Options::resolving(resolve))
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Asserts that an issue's `reject` rejects a type, naming the issue,
/// and that another, `fine`, is taken.
///
/// # Arguments
///
/// * `bad`    - Types, T among them, that the readings differ on.
/// * `fine`   - Types, T among them, that they agree on.
/// * `reject` - The issue's `reject`, as `issue:reject`.
fn assert_rejects(bad: &str, fine: &str, reject: &'static str) {
    let got = resolved(&one_param(bad, ""), reject).unwrap_err();
    assert!(got.contains(&format!("{reject} rejects it")), "{got}");
    assert_eq!(resolved(&one_param(fine, ""), reject), Ok(()), "{fine}");
}

/// A string type T of 8-bit size tag.
///
/// # Arguments
///
/// * `attrs` - The StringDataEncoding's attributes.
///
/// # Returns
///
/// The type's XML.
fn string_t(attrs: &str) -> String {
    format!(
        r#"<StringParameterType name="T"><StringDataEncoding {attrs}>
        <Variable maxSizeInBits="128"><LeadingSize sizeInBitsOfSizeTag="8"/>
        </Variable></StringDataEncoding></StringParameterType>"#
    )
}

#[test]
fn byte_order_mark_rejects_a_little_endian_marked_string() {
    // Big endian, both readings write it so (contradictory 1).
    assert_rejects(
        &string_t(r#"encoding="UTF-16" byteOrder="leastSignificantByteFirst""#),
        &string_t(r#"encoding="UTF-16" byteOrder="mostSignificantByteFirst""#),
        "byte-order-mark:reject",
    );
}

#[test]
fn fixed_string_rejects_a_string_with_no_end_marked() {
    // Its whole field, or to a zero byte (contradictory 73).
    let fixed = |term: &str| {
        format!(
            r#"<StringParameterType name="T"><StringDataEncoding
            encoding="UTF-8"><SizeInBits><Fixed><FixedValue>32</FixedValue>
            </Fixed>{term}</SizeInBits></StringDataEncoding>
            </StringParameterType>"#
        )
    };
    assert_rejects(
        &fixed(""),
        &fixed("<TerminationChar>00</TerminationChar>"),
        "fixed-string:reject",
    );
}

#[test]
fn boolean_strings_rejects_where_a_default_string_is_needed() {
    // True and False, or true and false (contradictory 39).
    let held = |attrs: &str| {
        format!(
            r#"<BooleanParameterType name="T"{attrs}><StringDataEncoding
            encoding="UTF-8"><Variable maxSizeInBits="64"><LeadingSize
            sizeInBitsOfSizeTag="8"/></Variable></StringDataEncoding>
            </BooleanParameterType>"#
        )
    };
    assert_rejects(
        &held(""),
        &held(r#" oneStringValue="on" zeroStringValue="off""#),
        "boolean-strings:reject",
    );
    // Held as an integer, a value written True is read both ways.
    let int = r#"<BooleanParameterType name="T"><IntegerDataEncoding
        sizeInBits="8"/></BooleanParameterType>"#;
    let when = |v: &str| {
        format!(
            r#"<SequenceContainer name="Q"><EntryList><ParameterRefEntry
            parameterRef="X"/></EntryList><BaseContainer containerRef="P">
            <RestrictionCriteria><Comparison parameterRef="X" value="{v}"/>
            </RestrictionCriteria></BaseContainer></SequenceContainer>"#
        )
    };
    let reject = "boolean-strings:reject";
    let got = resolved(&one_param(int, &when("True")), reject).unwrap_err();
    assert!(got.contains("boolean-strings:reject rejects it"), "{got}");
    assert_eq!(resolved(&one_param(int, &when("true")), reject), Ok(()));
}

#[test]
fn base_type_rejects_what_the_two_inheritances_differ_on() {
    // A data encoding restated in part: replaced whole by the Element
    // Description's tables, attribute by attribute by the schema's
    // reading (contradictory 9).
    let base = r#"<IntegerParameterType name="B" signed="true">
        <IntegerDataEncoding sizeInBits="8" encoding="twosComplement"/>
        </IntegerParameterType>"#;
    let partial = format!(
        r#"{base}<IntegerParameterType name="T" baseType="B">
        <IntegerDataEncoding sizeInBits="16"/></IntegerParameterType>"#
    );
    let whole = format!(
        r#"{base}<IntegerParameterType name="T" baseType="B"
        initialValue="1"/>"#
    );
    assert_rejects(&partial, &whole, "base-type:reject");
}

#[test]
fn valid_range_rejects_what_the_encoding_can_put_outside() {
    // Refused or taken when decoding (contradictory 34).
    let int = |max: u32| {
        format!(
            r#"<IntegerParameterType name="T" signed="false">
            <IntegerDataEncoding sizeInBits="8"/>
            <ValidRange minInclusive="0" maxInclusive="{max}"/>
            </IntegerParameterType>"#
        )
    };
    assert_rejects(&int(100), &int(255), "valid-range:reject");
    // A float encoding holds NaN, in no range.
    let float = r#"<FloatParameterType name="T"><FloatDataEncoding
        sizeInBits="32"/><ValidRange minInclusive="-1e300"
        maxInclusive="1e300"/></FloatParameterType>"#;
    let got = resolved(&one_param(float, ""), "valid-range:reject");
    assert!(got.is_err(), "{got:?}");
}

#[test]
fn unlisted_enum_rejects_what_no_label_lists() {
    // Nothing says what an unlisted value is (undefined 13).
    let one_bit = |labels: &str| {
        format!(
            r#"<EnumeratedParameterType name="T"><IntegerDataEncoding
            sizeInBits="1"/><EnumerationList>{labels}</EnumerationList>
            </EnumeratedParameterType>"#
        )
    };
    let off = r#"<Enumeration value="0" label="OFF"/>"#;
    let on = r#"<Enumeration value="1" label="ON"/>"#;
    assert_rejects(
        &one_bit(off),
        &one_bit(&format!("{off}{on}")),
        "unlisted-enum:reject",
    );
}

/// An 8-bit integer type T, unsigned raw, through a polynomial.
///
/// # Arguments
///
/// * `terms` - Each term's coefficient and exponent.
///
/// # Returns
///
/// The type's XML.
fn calibrated(terms: &[(f64, u32)]) -> String {
    let terms: String = terms
        .iter()
        .map(|(c, e)| format!(r#"<Term coefficient="{c}" exponent="{e}"/>"#))
        .collect();
    format!(
        r#"<IntegerParameterType name="T" signed="true" sizeInBits="32">
        <IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
        <PolynomialCalibrator>{terms}</PolynomialCalibrator>
        </DefaultCalibrator></IntegerDataEncoding></IntegerParameterType>"#
    )
}

#[test]
fn rounding_rejects_only_values_the_readings_round_apart() {
    // Half up, or half away from zero (undefined 14): alike but for
    // negative values.
    let reject = "rounding:reject";
    assert_rejects(
        &calibrated(&[(-10.0, 0), (1.0, 1)]),
        &calibrated(&[(10.0, 0), (1.0, 1)]),
        reject,
    );
    // (x - 100)^2 - 1 is -1 at 100, within the raw values; without the
    // -1 it is never negative.
    assert_rejects(
        &calibrated(&[(9999.0, 0), (-200.0, 1), (1.0, 2)]),
        &calibrated(&[(10000.0, 0), (-200.0, 1), (1.0, 2)]),
        reject,
    );
    // A float held as an integer is truncated, or rounded.
    let float = r#"<FloatParameterType name="T"><IntegerDataEncoding
        sizeInBits="8"/></FloatParameterType>"#;
    assert!(resolved(&one_param(float, ""), reject).is_err());
}
