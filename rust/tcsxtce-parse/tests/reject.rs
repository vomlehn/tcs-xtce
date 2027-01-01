//! Tests of what each issue's `--resolve-open` resolution `reject`
//! rejects: a document only where the issue's readings would give it
//! different results. The alarm issues' are in `parse_alarms.rs`.

mod xtce;

use xtce::{assert_rejected, assert_rejects, mission, resolved};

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

/// Asserts that an issue's `reject` rejects one type and takes another.
///
/// # Arguments
///
/// * `bad`    - Types, T among them, that the readings differ on.
/// * `fine`   - Types, T among them, that they agree on.
/// * `reject` - The issue's `reject`, as `issue:reject`.
fn assert_rejects_types(bad: &str, fine: &str, reject: &'static str) {
    assert_rejects(&one_param(bad, ""), &one_param(fine, ""), reject);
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
    assert_rejects_types(
        &string_t(r#"encoding="UTF-16" byteOrder="leastSignificantByteFirst""#),
        &string_t(r#"encoding="UTF-16" byteOrder="mostSignificantByteFirst""#),
        "utf-byte-order:reject",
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
    assert_rejects_types(
        &fixed(""),
        &fixed("<TerminationChar>00</TerminationChar>"),
        "string-fixed-padding:reject",
    );
}

#[test]
fn size_tag_unit_rejects_a_tag_in_every_character_set() {
    // Bytes or bits, which give different tags in every character set,
    // US-ASCII's too (undefined 12); tcs-xtce once took a tag in a
    // character set of a byte a character under reject.
    let fixed = r#"<StringParameterType name="T"><StringDataEncoding
        encoding="US-ASCII"><SizeInBits><Fixed><FixedValue>32</FixedValue>
        </Fixed></SizeInBits></StringDataEncoding></StringParameterType>"#;
    for cs in ["US-ASCII", "ISO-8859-1", "UTF-8", "UTF-16BE", "UTF-32"] {
        assert_rejects_types(
            &string_t(&format!(r#"encoding="{cs}""#)),
            fixed,
            "size-tag-unit:reject",
        );
    }
}

#[test]
fn size_tag_unit_rejects_a_us_ascii_tag_in_a_fixed_size() {
    // A LeadingSize inside a Fixed SizeInBits has the same question as
    // one in a Variable (undefined 12), US-ASCII's too.
    let fixed = |end: &str| {
        format!(
            r#"<StringParameterType name="T"><StringDataEncoding
            encoding="US-ASCII"><SizeInBits><Fixed><FixedValue>40</FixedValue>
            </Fixed>{end}</SizeInBits></StringDataEncoding>
            </StringParameterType>"#
        )
    };
    assert_rejects_types(
        &fixed(r#"<LeadingSize sizeInBitsOfSizeTag="8"/>"#),
        &fixed(""),
        "size-tag-unit:reject",
    );
}

#[test]
fn size_tag_unit_rejects_a_us_ascii_tag_in_an_argument_type() {
    // An argument's string has the same question as a parameter's
    // (undefined 12), US-ASCII's too.
    let go = |size: &str| {
        mission(
            "",
            &format!(
                r#"<ArgumentTypeSet>
                <StringArgumentType name="T"><StringDataEncoding
                  encoding="US-ASCII">{size}</StringDataEncoding>
                </StringArgumentType></ArgumentTypeSet>
                <MetaCommandSet><MetaCommand name="Go"><ArgumentList>
                  <Argument name="X" argumentTypeRef="T"/></ArgumentList>
                <CommandContainer name="GoC"><EntryList>
                  <ArgumentRefEntry argumentRef="X"/>
                </EntryList></CommandContainer></MetaCommand>
                </MetaCommandSet>"#
            ),
        )
    };
    assert_rejects(
        &go(r#"<Variable maxSizeInBits="128">
            <LeadingSize sizeInBitsOfSizeTag="8"/></Variable>"#),
        &go(r#"<SizeInBits><Fixed><FixedValue>32</FixedValue></Fixed>
            </SizeInBits>"#),
        "size-tag-unit:reject",
    );
}

#[test]
fn string_size_includes_rejects_a_size_with_a_tag_or_terminator() {
    // Whether a string's sizes count its size tag or terminator
    // (undefined 12).
    let fixed = |end: &str| {
        format!(
            r#"<StringParameterType name="T"><StringDataEncoding
            encoding="US-ASCII"><SizeInBits><Fixed><FixedValue>32</FixedValue>
            </Fixed>{end}</SizeInBits></StringDataEncoding>
            </StringParameterType>"#
        )
    };
    let terminated = r#"<StringParameterType name="T"><StringDataEncoding
        encoding="US-ASCII"><Variable maxSizeInBits="64">
        <TerminationChar>00</TerminationChar></Variable>
        </StringDataEncoding></StringParameterType>"#;
    for bad in [
        fixed("<TerminationChar>00</TerminationChar>"),
        fixed(r#"<LeadingSize sizeInBitsOfSizeTag="8"/>"#),
        string_t(r#"encoding="US-ASCII""#),
        terminated.to_string(),
    ] {
        assert_rejects_types(&bad, &fixed(""), "string-size-includes:reject");
    }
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
    assert_rejects_types(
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
    assert_rejects(
        &one_param(int, &when("True")),
        &one_param(int, &when("true")),
        "boolean-strings:reject",
    );
}

#[test]
fn boolean_values_rejects_a_value_the_two_forms_differ_on() {
    // An xs:boolean, or one of the type's strings (ambiguous 8).
    let with = |one: &str, zero: &str, v: &str| {
        let t = format!(
            r#"<BooleanParameterType name="T" oneStringValue="{one}"
            zeroStringValue="{zero}"><IntegerDataEncoding sizeInBits="8"/>
            </BooleanParameterType>"#
        );
        let q = format!(
            r#"<SequenceContainer name="Q"><EntryList><ParameterRefEntry
            parameterRef="X"/></EntryList><BaseContainer containerRef="P">
            <RestrictionCriteria><Comparison parameterRef="X" value="{v}"/>
            </RestrictionCriteria></BaseContainer></SequenceContainer>"#
        );
        one_param(&t, &q)
    };
    let fine = with("true", "false", "false");
    // A string of the type's only, an xs:boolean only, and one that is
    // true as a string and false as an xs:boolean.
    for bad in [
        with("on", "off", "on"),
        with("on", "off", "1"),
        with("true", "false", "0"),
        with("0", "1", "0"),
    ] {
        assert_rejects(&bad, &fine, "boolean-values:reject");
    }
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
    assert_rejects_types(&partial, &whole, "base-type-merge:reject");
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
    assert_rejects_types(&int(100), &int(255), "valid-range:reject");
    // A float encoding holds NaN, in no range.
    let float = r#"<FloatParameterType name="T"><FloatDataEncoding
        sizeInBits="32"/><ValidRange minInclusive="-1e300"
        maxInclusive="1e300"/></FloatParameterType>"#;
    assert_rejected(&one_param(float, ""), "valid-range:reject");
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
    assert_rejects_types(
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
fn rounding_rejects_values_the_readings_round_apart() {
    // Half up, half away from zero, half to even or towards zero
    // (undefined 14): apart for every value that isn't whole, so every
    // type that may have to make one an integer is refused.
    let reject = "calibrated-rounding:reject";
    let plain = r#"<IntegerParameterType name="T" signed="true"
        sizeInBits="32"><IntegerDataEncoding sizeInBits="8"/>
        </IntegerParameterType>"#;
    // Whatever the calibrated value or the raw value can be: the
    // calibrated value 10 + raw, never negative, may come from a raw
    // value encoding rounds.
    for terms in [
        &[(-10.0, 0), (1.0, 1)][..],
        &[(10.0, 0), (1.0, 1)][..],
        &[(9999.0, 0), (-200.0, 1), (1.0, 2)][..],
        &[(0.5, 1)][..],
    ] {
        assert_rejects_types(&calibrated(terms), plain, reject);
    }
    // A float held as an integer is truncated, or rounded.
    let float = r#"<FloatParameterType name="T"><IntegerDataEncoding
        sizeInBits="8"/></FloatParameterType>"#;
    let held = r#"<FloatParameterType name="T"><FloatDataEncoding
        sizeInBits="32"/></FloatParameterType>"#;
    assert_rejects_types(float, held, reject);
}

#[test]
fn rounding_rejects_raw_values_the_readings_round_apart() {
    // Encoding rounds the raw value through the inverse calibrator: one
    // reading makes a negative one 0 for an unsigned encoding, and rounds
    // a negative one that isn't whole half up, which another rounds half
    // away from zero (undefined 14).
    let reject = "calibrated-rounding:reject";
    // The calibrated value, 10 + raw, is never negative, but the raw
    // value of -5 is.
    let shifted = calibrated(&[(10.0, 0), (1.0, 1)]);
    assert_rejected(&one_param(&shifted, ""), reject);
    // Signed, the raw value of an integer isn't whole through 1000 + 2 *
    // raw.
    let signed = calibrated(&[(1000.0, 0), (2.0, 1)]).replace(
        r#"<IntegerDataEncoding sizeInBits="8">"#,
        r#"<IntegerDataEncoding sizeInBits="8"
        encoding="twosComplement">"#,
    );
    assert_rejected(&one_param(&signed, ""), reject);
    // A float held as an integer through a calibrator is rounded into its
    // raw value.
    let float = r#"<FloatParameterType name="T"><IntegerDataEncoding
        sizeInBits="8"><DefaultCalibrator><PolynomialCalibrator>
        <Term coefficient="2" exponent="1"/></PolynomialCalibrator>
        </DefaultCalibrator></IntegerDataEncoding></FloatParameterType>"#;
    let held = r#"<FloatParameterType name="T"><FloatDataEncoding
        sizeInBits="32"><DefaultCalibrator><PolynomialCalibrator>
        <Term coefficient="2" exponent="1"/></PolynomialCalibrator>
        </DefaultCalibrator></FloatDataEncoding></FloatParameterType>"#;
    assert_rejects_types(float, held, reject);
}

#[test]
fn rounding_rejects_a_time_held_as_an_integer() {
    // A time's value is seconds, which need not be whole: an integer
    // encoding rounds it, through its scale, offset, units or calibrator
    // or straight, and the readings round apart (undefined 14).
    let reject = "calibrated-rounding:reject";
    // An absolute time has a ReferenceTime of its own.
    let time = |kind: &str, enc: &str, inner: &str| {
        let rt = if kind.starts_with("Absolute") {
            "<ReferenceTime><Epoch>TAI</Epoch></ReferenceTime>"
        } else {
            ""
        };
        format!(
            r#"<{kind} name="T"><Encoding {enc}>{inner}</Encoding>{rt}
            </{kind}>"#
        )
    };
    let int = r#"<IntegerDataEncoding sizeInBits="16"/>"#;
    let float = r#"<FloatDataEncoding sizeInBits="64"/>"#;
    let cal = r#"<IntegerDataEncoding sizeInBits="16"><DefaultCalibrator>
        <PolynomialCalibrator><Term coefficient="2" exponent="1"/>
        </PolynomialCalibrator></DefaultCalibrator>
        </IntegerDataEncoding>"#;
    for kind in ["RelativeTimeParameterType", "AbsoluteTimeParameterType"] {
        // Held as a float, nothing is rounded.
        let held = time(kind, r#"units="seconds""#, float);
        for (enc, inner) in [
            (r#"units="seconds" scale="0.5""#, int),
            (r#"units="seconds" offset="0.25""#, int),
            (r#"units="milliseconds""#, int),
            (r#"units="seconds""#, cal),
            (r#"units="seconds""#, int),
        ] {
            assert_rejects_types(&time(kind, enc, inner), &held, reject);
        }
    }
    // Without a calibrator, half-up rounds towards zero, and the
    // message says so.
    let plain = time("RelativeTimeParameterType", r#"units="seconds""#, int);
    let got = resolved(&one_param(&plain, ""), reject).unwrap_err();
    assert!(got.contains("a whole number of seconds"), "{got}");
    assert!(
        got.contains("under half-up, which rounds towards zero"),
        "{got}"
    );
}

/// Builds a mission whose container P holds entries.
///
/// # Arguments
///
/// * `types`   - The XML of the parameter types.
/// * `params`  - The XML of the parameters.
/// * `entries` - P's entries.
/// * `enc`     - P's BinaryEncoding, or nothing.
///
/// # Returns
///
/// The XTCE document.
fn packet(types: &str, params: &str, entries: &str, enc: &str) -> String {
    mission(
        &format!(
            r#"
            <ParameterTypeSet>{types}</ParameterTypeSet>
            <ParameterSet>{params}</ParameterSet>
            <ContainerSet><SequenceContainer name="P">{enc}<EntryList>
              {entries}</EntryList></SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

/// Unsigned integer types of 4, 8 and 16 bits: U4, U8 and U16.
const UINTS: &str = r#"
    <IntegerParameterType name="U4" signed="false">
      <IntegerDataEncoding sizeInBits="4"/></IntegerParameterType>
    <IntegerParameterType name="U8" signed="false">
      <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
    <IntegerParameterType name="U16" signed="false">
      <IntegerDataEncoding sizeInBits="16"/></IntegerParameterType>"#;

/// Parameters A and K of type U8, and W of type U16.
const PARAMS: &str = r#"<Parameter name="A" parameterTypeRef="U8"/>
    <Parameter name="K" parameterTypeRef="U8"/>
    <Parameter name="W" parameterTypeRef="U16"/>"#;

/// Builds an entry for a parameter, perhaps with a location.
///
/// # Arguments
///
/// * `name` - The parameter's name.
/// * `from` - The location's referenceLocation, or nothing for none.
/// * `bits` - The location's offset in bits.
///
/// # Returns
///
/// The entry's XML.
fn entry(name: &str, from: &str, bits: i64) -> String {
    let loc = if from.is_empty() {
        String::new()
    } else {
        format!(
            r#"<LocationInContainerInBits referenceLocation="{from}">
            <FixedValue>{bits}</FixedValue></LocationInContainerInBits>"#
        )
    };
    format!(
        r#"<ParameterRefEntry parameterRef="{name}">{loc}</ParameterRefEntry>"#
    )
}

#[test]
fn crc_direction_rejects_a_crc_with_both_given() {
    // A direction and reflectData combine three ways (undefined 51): with
    // reflectData true and either direction the readings differ.
    let crc = |attrs: &str| {
        packet(
            UINTS,
            PARAMS,
            &(entry("A", "", 0) + &entry("K", "", 0)),
            &format!(
                r#"<BinaryEncoding><ErrorDetectCorrect><CRC width="8"
                parameterRef="K"{attrs}><Polynomial>07</Polynomial></CRC>
                </ErrorDetectCorrect></BinaryEncoding>"#
            ),
        )
    };
    let reject = "crc-direction:reject";
    for dir in ["leastSignificantBitFirst", "mostSignificantBitFirst"] {
        assert_rejects(
            &crc(&format!(r#" reflectData="true" direction="{dir}""#)),
            &crc(&format!(r#" direction="{dir}""#)),
            reject,
        );
    }
    assert_eq!(resolved(&crc(r#" reflectData="true""#), reject), Ok(()));
}

#[test]
fn segment_order_rejects_a_value_in_segments() {
    // Which segment is the most significant (contradictory 20).
    let seg = r#"<ParameterSegmentRefEntry parameterRef="W" sizeInBits="8"/>"#;
    assert_rejects(
        &packet(UINTS, PARAMS, &format!("{seg}{seg}"), ""),
        &packet(UINTS, PARAMS, &entry("W", "", 0), ""),
        "segment-order:reject",
    );
}

#[test]
fn segment_order_rejects_a_value_in_repeated_segments() {
    // A segment entry's copies are segments of the value too, however
    // many there are and whether or not they are put together: copies a
    // value counts, copies with an Offset between them, and the segments
    // of entries under IncludeConditions, which stay fields of their own.
    let rep = |count: &str, offset: &str, cond: &str| {
        let offset = if offset.is_empty() {
            String::new()
        } else {
            format!("<Offset><FixedValue>{offset}</FixedValue></Offset>")
        };
        format!(
            r#"<ParameterSegmentRefEntry parameterRef="W" sizeInBits="8">
            <RepeatEntry><Count>{count}</Count>{offset}</RepeatEntry>{cond}
            </ParameterSegmentRefEntry>"#
        )
    };
    let by_k = r#"<DynamicValue><ParameterInstanceRef parameterRef="K"/>
        </DynamicValue>"#;
    let two = "<FixedValue>2</FixedValue>";
    let one = "<FixedValue>1</FixedValue>";
    let cond = r#"<IncludeCondition><Comparison parameterRef="K"
        value="1"/></IncludeCondition>"#;
    let k = entry("K", "", 0);
    // Copies a value counts are refused anyway, as not yet supported,
    // where segment-order has another reading; reject refuses them first.
    let bad = packet(UINTS, PARAMS, &format!("{k}{}", rep(by_k, "", "")), "");
    let got = resolved(&bad, "segment-order:reject").unwrap_err();
    assert!(got.contains("segment-order:reject rejects it"), "{got}");
    for (bad, fine) in [
        (rep(two, "4", ""), rep(one, "4", "")),
        (rep(two, "", ""), rep(one, "", "")),
        (rep(two, "", cond), rep(one, "", cond)),
        (rep(one, "", cond) + &rep(one, "", cond), rep(one, "", cond)),
    ] {
        assert_rejects(
            &packet(UINTS, PARAMS, &format!("{k}{bad}"), ""),
            &packet(UINTS, PARAMS, &format!("{k}{fine}"), ""),
            "segment-order:reject",
        );
    }
}

#[test]
fn enum_number_rejects_a_number_the_readings_read_apart() {
    // A label or a value (contradictory 10): alike for a number that is
    // a label of that value.
    let types = format!(
        r#"{UINTS}<EnumeratedParameterType name="E"><IntegerDataEncoding
        sizeInBits="8"/><EnumerationList>
        <Enumeration value="1" label="ON"/><Enumeration value="5" label="5"/>
        <Enumeration value="6" label="7"/></EnumerationList>
        </EnumeratedParameterType>"#
    );
    let when = |v: &str| {
        mission(
            &format!(
                r#"<ParameterTypeSet>{types}</ParameterTypeSet>
                <ParameterSet><Parameter name="X" parameterTypeRef="E"/>
                </ParameterSet><ContainerSet>
                <SequenceContainer name="P"><EntryList>{}</EntryList>
                </SequenceContainer>
                <SequenceContainer name="Q"><EntryList>{}</EntryList>
                <BaseContainer containerRef="P"><RestrictionCriteria>
                <Comparison parameterRef="X" value="{v}"/>
                </RestrictionCriteria></BaseContainer></SequenceContainer>
                </ContainerSet>"#,
                entry("X", "", 0),
                entry("X", "", 0)
            ),
            "",
        )
    };
    let reject = "enum-number:reject";
    for bad in ["1", "7"] {
        assert_rejected(&when(bad), reject);
    }
    for fine in ["5", "ON"] {
        assert_eq!(resolved(&when(fine), reject), Ok(()), "{fine}");
    }
}

#[test]
fn a_comparison_on_a_calibrated_argument_is_read_by_default() {
    // Contradictory 38, settled by the ArgumentInstanceRefType: a
    // comparison on an argument reads useCalibratedValue as a comparison
    // on a parameter does, with no option, so neither a calibrated
    // argument nor one whose raw value is its value is refused for it.
    let go = |cal: &str| {
        mission(
            "",
            &format!(
                r#"<ArgumentTypeSet>
                <IntegerArgumentType name="T" signed="false">
                  <IntegerDataEncoding sizeInBits="8">{cal}
                  </IntegerDataEncoding></IntegerArgumentType>
                <IntegerArgumentType name="U" signed="false">
                  <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
                </ArgumentTypeSet>
                <MetaCommandSet><MetaCommand name="Go"><ArgumentList>
                  <Argument name="X" argumentTypeRef="T"/>
                  <Argument name="Y" argumentTypeRef="U"/></ArgumentList>
                <CommandContainer name="GoC"><EntryList>
                  <ArgumentRefEntry argumentRef="X"/>
                  <ArgumentRefEntry argumentRef="Y"><IncludeCondition>
                    <Comparison value="50">
                      <ArgumentInstanceRef argumentRef="X"/>
                    </Comparison></IncludeCondition></ArgumentRefEntry>
                </EntryList></CommandContainer></MetaCommand>
                </MetaCommandSet>"#
            ),
        )
    };
    let cal = go(r#"<DefaultCalibrator><PolynomialCalibrator>
            <Term coefficient="10" exponent="1"/></PolynomialCalibrator>
            </DefaultCalibrator>"#);
    for text in [cal, go("")] {
        assert_eq!(resolved(&text, ""), Ok(()));
    }
}

#[test]
fn float_compare_rejects_a_value_the_field_holds_inexactly() {
    // As a double, or at the field's precision (undefined 49): alike for
    // a value the field holds exactly.
    let when = |v: &str| {
        packet(
            r#"<FloatParameterType name="F"><FloatDataEncoding
            sizeInBits="32"/></FloatParameterType>
            <IntegerParameterType name="U8" signed="false">
            <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>"#,
            r#"<Parameter name="X" parameterTypeRef="F"/>
            <Parameter name="Y" parameterTypeRef="U8"/>"#,
            &format!(
                r#"{}<ParameterRefEntry parameterRef="Y"><IncludeCondition>
                <Comparison parameterRef="X" value="{v}"/></IncludeCondition>
                </ParameterRefEntry>"#,
                entry("X", "", 0)
            ),
            "",
        )
    };
    assert_rejects(&when("0.1"), &when("0.5"), "float-compare:reject");
}

#[test]
fn unused_bits_rejects_bits_no_entry_occupies() {
    // Ignored or checked (undefined 6): a gap, padding to a size, or the
    // bits after the last entry in its byte.
    let reject = "unused-bits:reject";
    let whole =
        packet(UINTS, PARAMS, &(entry("A", "", 0) + &entry("K", "", 0)), "");
    assert_eq!(resolved(&whole, reject), Ok(()));
    let gap = entry("A", "", 0) + &entry("K", "previousEntry", 8);
    assert_rejected(&packet(UINTS, PARAMS, &gap, ""), reject);
    let nibble = r#"<Parameter name="N" parameterTypeRef="U4"/>"#;
    assert_rejected(
        &packet(UINTS, &format!("{PARAMS}{nibble}"), &entry("N", "", 0), ""),
        reject,
    );
    let sized = r#"<BinaryEncoding><SizeInBits><FixedValue>32</FixedValue>
        </SizeInBits></BinaryEncoding>"#;
    assert_rejected(&packet(UINTS, PARAMS, &entry("A", "", 0), sized), reject);
}

#[test]
fn overlap_rejects_entries_that_may_overlap() {
    // Overwritten or refused (undefined 8).
    let reject = "overlap:reject";
    let back = entry("A", "", 0) + &entry("K", "previousEntry", -8);
    let ahead = entry("A", "", 0) + &entry("K", "containerStart", 8);
    let over = entry("W", "", 0) + &entry("K", "containerStart", 8);
    assert_rejected(&packet(UINTS, PARAMS, &back, ""), reject);
    assert_rejected(&packet(UINTS, PARAMS, &over, ""), reject);
    assert_eq!(resolved(&packet(UINTS, PARAMS, &ahead, ""), reject), Ok(()));
}

#[test]
fn included_assignment_rejects_a_value_fixed_in_a_conditional_copy() {
    // A field the codec checks, or written by it alone (undefined 39).
    // The demo missions have such copies; a packet without, none.
    let reject = "included-assignment:reject";
    // demo-assigned needs readings of its own besides tcs-xtce 0's, so
    // only the refusal is checked there.
    let assigned = include_str!("../../../tests/mission/demo-assigned.xtce");
    let got = resolved(assigned, reject).unwrap_err();
    assert!(got.contains(&format!("{reject} rejects it")), "{got}");
    // SetLimits fixes a value in a conditional copy, not a repeated one:
    // its refusal once never took effect.
    assert!(
        got.contains("meta-command /Asg/SetLimits: a value"),
        "{got}"
    );
    // demo needs check-field:raw-bits besides tcs-xtce 0's readings, for
    // its checksum fields not of whole bytes, so here too only the
    // refusal is checked.
    let demo = include_str!("../../../tests/mission/demo.xtce");
    let got = resolved(demo, "check-field:raw-bits,included-assignment:reject")
        .unwrap_err();
    assert!(got.contains(&format!("{reject} rejects it")), "{got}");
    let plain = packet(UINTS, PARAMS, &entry("A", "", 0), "");
    assert_eq!(resolved(&plain, reject), Ok(()));
}
