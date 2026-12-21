//! Tests of how the parser compiles values of the larger shapes: integers
//! of more than 64 bits, calibrated integers, `tcs-xtce.max-field-bytes`,
//! binary values that take the rest of the packet, arrays and aggregates.
//! Ported from the `WideIntegerTests`, `CalibratedIntegerTests`,
//! `MaxFieldBytesTests`, `RestTests`, `ArrayTests` and `AggregateTests` of
//! the Python parser's `python/tests/compiler/test_compile.py`.

mod xtce;

use tcsxtce_parse::compile::types::{eng_limits, item_bits, value_range};
use tcsxtce_parse::model::{
    Count, DynSize, Encoding, Error, Int, Local, Mission, Num, MAX_FIELD_BITS,
};
use xtce::{
    aggregate, aggregate_mission, array, array_mission, assert_default_rejects,
    assert_loop, assert_refused_as, assert_rejected, assert_rejects, command,
    compile, compile_with, dim, dynamic_with, field_vt, first, fixed, invalid,
    last_vt, mission, try_compile_with, unsupported, Options, COUNT_THEN_ARRAY,
};

/// Gives a field of a mission's first node by its name.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `name` - The field's value's name.
///
/// # Returns
///
/// The field's value.
///
/// # Panics
///
/// If the node has no such field.
fn field_named<'m>(m: &'m Mission, name: &str) -> &'m Local {
    first(m)
        .fields
        .iter()
        .map(|(_, l)| l.get(&m.recs))
        .find(|l| l.name == name)
        .unwrap_or_else(|| panic!("no field {name}"))
}

/// Gives the size that another value gives a count.
///
/// # Arguments
///
/// * `c` - The count.
///
/// # Returns
///
/// The size.
///
/// # Panics
///
/// If the count is a number.
fn dyn_count(c: &Count) -> &DynSize {
    match c {
        Count::Dyn(d) => d,
        Count::Int(i) => panic!("a fixed count, {i}"),
    }
}

/// Checks that a count is a number.
///
/// # Arguments
///
/// * `c`    - The count.
/// * `want` - The number.
///
/// # Panics
///
/// If it is not that number.
fn assert_count(c: &Count, want: i64) {
    match c {
        Count::Int(i) => assert_eq!(*i, want),
        Count::Dyn(d) => panic!("another value gives the count: {d:?}"),
    }
}

// --- integers of more than 64 bits --------------------------------------

/// Builds telemetry with wide integers: a container Status of integers W
/// (72 bits, unsigned), S (128 bits, signed) and N (16 bits), then
/// `entries`.
///
/// # Arguments
///
/// * `types`   - More parameter types' XML.
/// * `entries` - More of Status's entries' XML, after N.
/// * `params`  - More parameters' XML.
///
/// # Returns
///
/// The XTCE document.
fn wide_mission(types: &str, entries: &str, params: &str) -> String {
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="W72" signed="false">
            <IntegerDataEncoding sizeInBits="72"/>
          </IntegerParameterType>
          <IntegerParameterType name="S128">
            <IntegerDataEncoding sizeInBits="128"
              encoding="twosComplement"/>
          </IntegerParameterType>
          <IntegerParameterType name="U16" signed="false">
            <IntegerDataEncoding sizeInBits="16"/>
          </IntegerParameterType>
          {types}
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="W" parameterTypeRef="W72"/>
          <Parameter name="S" parameterTypeRef="S128"/>
          <Parameter name="N" parameterTypeRef="U16"/>
          {params}
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="Status">
            <EntryList>
              <ParameterRefEntry parameterRef="W"/>
              <ParameterRefEntry parameterRef="S"/>
              <ParameterRefEntry parameterRef="N"/>
              {entries}
            </EntryList>
          </SequenceContainer>
        </ContainerSet>"#
        ),
        "",
    )
}

/// Builds the wide integers' telemetry with a parameter X of type T last.
///
/// # Arguments
///
/// * `types` - More parameter types' XML, which must define T.
///
/// # Returns
///
/// The XTCE document.
fn wide_with_x(types: &str) -> String {
    wide_mission(
        types,
        r#"<ParameterRefEntry parameterRef="X"/>"#,
        r#"<Parameter name="X" parameterTypeRef="T"/>"#,
    )
}

#[test]
fn wide_fields() {
    let m = compile(&wide_mission("", "", ""));
    let w = field_named(&m, "W").vt();
    let s = field_named(&m, "S").vt();
    assert_eq!((w.width(), w.signed(), w.wide()), (128, false, true));
    assert_eq!((s.width(), s.signed()), (128, true));
    assert!(!field_named(&m, "N").vt().wide());
    assert_eq!(item_bits(s), 128);
}

#[test]
fn wide_compared() {
    let cond = r#"<ParameterRefEntry parameterRef="Opt"><IncludeCondition>
        <Comparison parameterRef="W" comparisonOperator="&gt;"
          value="1000000000000000000000"/></IncludeCondition>
        </ParameterRefEntry>"#;
    let m = compile(&wide_mission(
        "",
        cond,
        r#"<Parameter name="Opt" parameterTypeRef="U16"/>"#,
    ));
    assert!(field_named(&m, "Opt").optional);
}

#[test]
fn wide_computed_through_doubles() {
    // A float, a calibrated integer and a time may have an integer
    // encoding of more than 64 bits: their fields are doubles, or the
    // calibrated integer's own size, not wide integers.
    let e65 = r#"<IntegerDataEncoding sizeInBits="65"/>"#;
    for (types, kind) in [
        (
            format!(r#"<FloatParameterType name="T">{e65}"#)
                + "</FloatParameterType>",
            "float",
        ),
        (
            r#"<IntegerParameterType name="T"><IntegerDataEncoding
                 sizeInBits="65"><DefaultCalibrator><PolynomialCalibrator>
                 <Term coefficient="2" exponent="1"/></PolynomialCalibrator>
                 </DefaultCalibrator></IntegerDataEncoding>
               </IntegerParameterType>"#
                .to_string(),
            "int",
        ),
        (
            format!(r#"<AbsoluteTimeParameterType name="T"><Encoding>{e65}"#)
                + "</Encoding><ReferenceTime><Epoch>TAI</Epoch>"
                + "</ReferenceTime></AbsoluteTimeParameterType>",
            "float",
        ),
    ] {
        let m = compile(&wide_with_x(&types));
        let vt = last_vt(&m);
        assert_eq!(
            (vt.kind.as_str(), vt.enc.bits(), vt.wide()),
            (kind, 65, false),
            "{kind}"
        );
    }
}

#[test]
fn wide_size_and_choices() {
    // A size from a wide integer stays a field the application sets; an
    // enumeration and a boolean may have wide encodings.
    let e65 = r#"<IntegerDataEncoding sizeInBits="65"/>"#;
    let sized = r#"<BinaryParameterType name="T"><BinaryDataEncoding>
        <SizeInBits><DynamicValue><ParameterInstanceRef parameterRef="W"/>
        </DynamicValue></SizeInBits></BinaryDataEncoding>
        </BinaryParameterType>"#;
    let m = compile(&wide_mission(
        sized,
        r#"<ParameterRefEntry parameterRef="W"/>
           <ParameterRefEntry parameterRef="X"/>"#,
        r#"<Parameter name="X" parameterTypeRef="T"/>"#,
    ));
    let d = last_vt(&m).dyn_size().expect("a size another value gives");
    assert_eq!(d.wide_type.as_ref().expect("a wide type").enc.bits(), 72);
    assert!(first(&m).derived.0.is_empty());
    for (types, kind) in [
        (
            format!(r#"<EnumeratedParameterType name="T">{e65}"#)
                + r#"<EnumerationList><Enumeration value="0" label="A"/>"#
                + "</EnumerationList></EnumeratedParameterType>",
            "enum",
        ),
        (
            format!(r#"<BooleanParameterType name="T">{e65}"#)
                + "</BooleanParameterType>",
            "bool",
        ),
    ] {
        let m = compile(&wide_with_x(&types));
        assert_eq!(last_vt(&m).kind, kind);
    }
}

/// Builds the wide integers' telemetry with a 72-bit enumeration X.
///
/// # Arguments
///
/// * `enc`   - Its integer encoding.
/// * `value` - Its one label's value.
///
/// # Returns
///
/// The XTCE document.
fn wide_enum(enc: &str, value: &str) -> String {
    wide_with_x(&format!(
        r#"<EnumeratedParameterType name="T">
             <IntegerDataEncoding sizeInBits="72" encoding="{enc}"/>
             <EnumerationList><Enumeration value="{value}" label="A"/>
             </EnumerationList></EnumeratedParameterType>"#
    ))
}

#[test]
fn wide_enumerations() {
    // An enumeration on a wide encoding holds its value as a wide integer
    // of that encoding would; one on an unsigned encoding can't have a
    // negative label. (Labels are xs:long, which the reader checks.)
    for (enc, signed) in [("unsigned", false), ("twosComplement", true)] {
        let m = compile(&wide_enum(enc, if signed { "-1" } else { "5" }));
        let vt = last_vt(&m);
        assert_eq!(
            (vt.wide(), vt.width(), vt.signed()),
            (true, 128, signed),
            "{enc}"
        );
    }
    let msg = invalid(&wide_enum("unsigned", "-1"));
    assert!(msg.contains("unsigned encoding can't hold"), "{msg}");
}

#[test]
fn wide_alarm() {
    // Its range's bounds are whole numbers, compared exactly; the
    // inclusive maximum is in alarm, so the normal values end below it.
    let alarm = r#"<IntegerParameterType name="T" signed="false">
        <IntegerDataEncoding sizeInBits="72"/><DefaultAlarm>
        <StaticAlarmRanges><WarningRange maxInclusive="1e20"/>
        </StaticAlarmRanges></DefaultAlarm></IntegerParameterType>"#;
    let m = compile(&wide_with_x(alarm));
    let n = first(&m);
    let a = n.alarms[0].alarm.default.as_ref().expect("a default alarm");
    assert_eq!(a.bands[0].hi, Some(Num::Int(Int::from(10u128.pow(20) - 1))));
}

// --- calibrated integers ------------------------------------------------

/// The entries of container Status that `calibrated_mission` gives by
/// default: X alone.
const X_ONLY: &str = r#"<ParameterRefEntry parameterRef="X"/>"#;

/// Builds telemetry with parameter X of type T.
///
/// # Arguments
///
/// * `itype`   - The XML of X's type, named T.
/// * `entries` - The XML of container Status's entries.
///
/// # Returns
///
/// The XTCE document.
fn calibrated_mission(itype: &str, entries: &str) -> String {
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          {itype}
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="X" parameterTypeRef="T"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="Status"><EntryList>{entries}</EntryList>
          </SequenceContainer>
        </ContainerSet>"#
        ),
        "",
    )
}

/// The default terms of [`calibrated`]'s polynomial: -4 + 0.5 x.
const TERMS: &str = r#"<Term coefficient="-4" exponent="0"/>
    <Term coefficient="0.5" exponent="1"/>"#;

/// Builds an 8-bit integer type T with a default polynomial calibrator.
///
/// # Arguments
///
/// * `attrs` - More attributes of the IntegerParameterType.
/// * `terms` - The polynomial's Term elements.
///
/// # Returns
///
/// The type's XML.
fn calibrated(attrs: &str, terms: &str) -> String {
    format!(
        r#"<IntegerParameterType name="T" {attrs}><IntegerDataEncoding
             sizeInBits="8"><DefaultCalibrator><PolynomialCalibrator>{terms}
             </PolynomialCalibrator></DefaultCalibrator></IntegerDataEncoding>
           </IntegerParameterType>"#
    )
}

/// Builds the calibrated type T of [`calibrated`]'s default terms, with
/// XML after its encoding.
///
/// # Arguments
///
/// * `after` - The XML after the encoding, such as a ValidRange.
///
/// # Returns
///
/// The type's XML.
fn calibrated_then(after: &str) -> String {
    calibrated("", TERMS).replace(
        "</IntegerDataEncoding>",
        &format!("</IntegerDataEncoding>{after}"),
    )
}

#[test]
fn calibrated_type_size_gives_the_field() {
    let m = compile(&calibrated_mission(&calibrated("", TERMS), X_ONLY));
    let vt = field_vt(&m, 0);
    assert_eq!(
        (vt.kind.as_str(), vt.width(), vt.signed()),
        ("int", 32, true)
    );
    assert_eq!(
        eng_limits(vt),
        (Int::from(-(1i64 << 31)), Int::from(1i64 << 31))
    );
    let m = compile(&calibrated_mission(
        &calibrated(r#"sizeInBits="16" signed="false""#, TERMS),
        X_ONLY,
    ));
    let vt = field_vt(&m, 0);
    assert_eq!((vt.width(), vt.signed()), (16, false));
    assert_eq!(eng_limits(vt), (Int::from(0), Int::from(1i64 << 16)));
}

#[test]
fn calibrated_range_through_the_calibrator() {
    // Raw 0..255 calibrates to -4..123.5, which rounds to at most 124.
    let m = compile(&calibrated_mission(&calibrated("", TERMS), X_ONLY));
    assert_eq!(
        value_range(field_vt(&m, 0)),
        (Int::from(-4), Int::from(124))
    );
    // A ValidRange on the calibrated value takes precedence.
    let m = compile(&calibrated_mission(
        &calibrated_then(r#"<ValidRange minInclusive="0" maxInclusive="9"/>"#),
        X_ONLY,
    ));
    assert_eq!(field_vt(&m, 0).valid_range, Some((0, 9)));
    let m = compile(&calibrated_mission(
        &calibrated_then(
            r#"<ValidRange minInclusive="0" maxInclusive="9"
                 validRangeAppliesToCalibrated="false"/>"#,
        ),
        X_ONLY,
    ));
    assert_eq!(field_vt(&m, 0).valid_range, None);
}

#[test]
fn a_raw_valid_range_set_is_not_applied_calibrated() {
    // validRangeAppliesToCalibrated is on an argument type's
    // ValidRangeSet, not on its ranges.
    for (applies, want) in [
        ("", Some((0, 10))),
        (r#" validRangeAppliesToCalibrated="true""#, Some((0, 10))),
        (r#" validRangeAppliesToCalibrated="false""#, None),
    ] {
        let atype = calibrated_then(&format!(
            r#"<ValidRangeSet{applies}><ValidRange minInclusive="0"
                 maxInclusive="10"/></ValidRangeSet>"#
        ))
        .replace("IntegerParameterType", "IntegerArgumentType");
        let text = mission(
            "",
            &(format!("<ArgumentTypeSet>{atype}</ArgumentTypeSet>")
                + "<MetaCommandSet>"
                + &command(
                    "Go",
                    r#"<Argument name="X" argumentTypeRef="T"/>"#,
                    r#"<ArgumentRefEntry argumentRef="X"/>"#,
                )
                + "</MetaCommandSet>"),
        );
        let m = compile(&text);
        let vt = field_vt(&m, 0);
        assert_eq!(vt.valid_range, want, "{applies}");
        assert_eq!(!vt.valid.is_empty(), want.is_some(), "{applies}");
    }
}

/// A command with an argument of type D, an integer argument type whose
/// base type B has a ValidRangeSet of 1..3.
///
/// # Arguments
///
/// * `own` - D's own ValidRangeSet, or nothing for none.
///
/// # Returns
///
/// The document.
fn inherited_ranges(own: &str) -> String {
    mission(
        "",
        &(format!(
            r#"<ArgumentTypeSet><IntegerArgumentType name="B"
                 signed="false"><IntegerDataEncoding sizeInBits="8"/>
                 <ValidRangeSet><ValidRange minInclusive="1"
                 maxInclusive="3"/></ValidRangeSet></IntegerArgumentType>
               <IntegerArgumentType name="D" baseType="B">{own}
               </IntegerArgumentType></ArgumentTypeSet>"#
        ) + "<MetaCommandSet>"
            + &command(
                "Go",
                r#"<Argument name="X" argumentTypeRef="D"/>"#,
                r#"<ArgumentRefEntry argumentRef="X"/>"#,
            )
            + "</MetaCommandSet>"),
    )
}

#[test]
fn valid_range_inheritance() {
    // Contradictory 81: D's 10..20 replaces B's 1..3, or comes before it.
    let both = inherited_ranges(
        r#"<ValidRangeSet><ValidRange minInclusive="10"
             maxInclusive="20"/></ValidRangeSet>"#,
    );
    let bounds = |flags: &'static str| {
        let m = compile_with(&[&both], &Options::resolving(flags));
        field_vt(&m, 0)
            .valid
            .iter()
            .map(|b| format!("{:?}..{:?}", b.lo, b.hi))
            .collect::<Vec<_>>()
    };
    let band = |lo: i64, hi: i64| {
        let n = |v: i64| Some(Num::Int(v.into()));
        format!("{:?}..{:?}", n(lo), n(hi))
    };
    let (ten, one) = (band(10, 20), band(1, 3));
    assert_eq!(
        bounds("valid-range-inheritance:override"),
        std::slice::from_ref(&ten)
    );
    assert_eq!(bounds("valid-range-inheritance:prepend"), [ten, one]);
    // Only a type and base that both have ranges are refused: without
    // its own, D has B's either way.
    assert_rejects(
        &both,
        &inherited_ranges(""),
        "valid-range-inheritance:reject",
    );
    assert_default_rejects(&both, "valid-range-inheritance");
}

#[test]
fn valid_range_inheritance_intersect() {
    // Contradictory 81, as the XTCE 1.1 schema has it: D's ranges further
    // bound B's 1..3, each of D's cut to the part inside B's.
    let bounds = |own: &str| {
        let text =
            inherited_ranges(&format!("<ValidRangeSet>{own}</ValidRangeSet>"));
        let opts = Options::resolving("valid-range-inheritance:intersect");
        try_compile_with(&[&text], &opts).map(|m| {
            field_vt(&m, 0)
                .valid
                .iter()
                .map(|b| format!("{:?}..{:?}", b.lo, b.hi))
                .collect::<Vec<_>>()
        })
    };
    let band = |lo: i64, hi: i64| {
        let n = |v: i64| Some(Num::Int(v.into()));
        format!("{:?}..{:?}", n(lo), n(hi))
    };
    assert_eq!(
        bounds(
            r#"<ValidRange minInclusive="2" maxInclusive="9"/>
               <ValidRange minInclusive="0" maxInclusive="1"/>
               <ValidRange maxInclusive="0"/>"#
        )
        .unwrap(),
        [band(2, 3), band(1, 1)]
    );
    let got = bounds(r#"<ValidRange minInclusive="10" maxInclusive="20"/>"#)
        .unwrap_err();
    assert!(
        matches!(got, Error::Invalid(_)) && got.to_string().contains(
            "none of its ValidRangeSet's ranges overlaps any of its baseType"
        ),
        "{got}"
    );
    // A float range's exclusive bound holds where it meets an inclusive
    // one: B's 1..3 with D's (3, 5] leaves nothing, with D's (2, 3) the
    // part between.
    let floats = |own: &str| {
        let text =
            inherited_ranges(&format!("<ValidRangeSet>{own}</ValidRangeSet>"))
                .replace("IntegerArgumentType", "FloatArgumentType")
                .replace(r#"signed="false""#, "");
        let opts = Options::resolving("valid-range-inheritance:intersect");
        try_compile_with(&[&text], &opts).map(|m| {
            field_vt(&m, 0)
                .valid
                .iter()
                .map(|b| (b.lo.clone(), b.lo_incl, b.hi.clone(), b.hi_incl))
                .collect::<Vec<_>>()
        })
    };
    let open = floats(r#"<ValidRange minExclusive="3" maxInclusive="5"/>"#);
    assert!(matches!(open, Err(Error::Invalid(_))), "{open:?}");
    let f = |v: f64| Some(Num::Float(v));
    assert_eq!(
        floats(r#"<ValidRange minExclusive="2" maxExclusive="3"/>"#).unwrap(),
        [(f(2.0), false, f(3.0), false)]
    );
}

/// A command with an argument of type D, an integer argument type whose
/// base type B calibrates its raw value tenfold and has a ValidRangeSet
/// of raw values 1..3.
///
/// # Arguments
///
/// * `own` - D's own ValidRangeSet.
///
/// # Returns
///
/// The document.
fn raw_based_ranges(own: &str) -> String {
    inherited_ranges(own)
        .replace(
            r#"<IntegerDataEncoding sizeInBits="8"/>"#,
            r#"<IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
                 <PolynomialCalibrator><Term coefficient="10" exponent="1"/>
                 </PolynomialCalibrator></DefaultCalibrator>
                 </IntegerDataEncoding>"#,
        )
        .replacen(
            "<ValidRangeSet>",
            r#"<ValidRangeSet validRangeAppliesToCalibrated="false">"#,
            1,
        )
}

#[test]
fn a_derived_types_validity_domain_follows_base_type_merge() {
    // Contradictory 9: D says its ranges are on calibrated values, B's on
    // raw ones. table-rules keeps B's, with a warning; replace-or-merge,
    // as the schema lets a derived type redefine an attribute, takes D's;
    // reject refuses D, as the two differ.
    let text = raw_based_ranges(
        r#"<ValidRangeSet validRangeAppliesToCalibrated="true">
             <ValidRange minInclusive="10" maxInclusive="20"/>
           </ValidRangeSet>"#,
    );
    let range = |flags: &'static str| {
        let m = compile_with(&[&text], &Options::resolving(flags));
        field_vt(&m, 0).valid_range
    };
    let table = "base-type-merge:table-rules,valid-range-inheritance:override";
    assert_eq!(range(table), None);
    let schema =
        "base-type-merge:replace-or-merge,valid-range-inheritance:override";
    assert_eq!(range(schema), Some((10, 20)));
    let reject = "base-type-merge:reject,valid-range-inheritance:override";
    let got = try_compile_with(&[&text], &Options::resolving(reject))
        .unwrap_err()
        .to_string();
    // A library caller is told the setting as it gave it, in a call.
    assert!(
        got.contains(r#"["base-type-merge:reject"]) rejects it"#),
        "{got}"
    );
}

#[test]
fn prepend_and_intersect_refuse_ranges_on_another_kind_of_value() {
    // Contradictory 81 with 9: putting D's ranges on calibrated values
    // before B's on raw ones, in one set that applies to one kind of value,
    // or bounding the one by the other, means nothing, so
    // valid-range-inheritance:prepend and intersect refuse it under either
    // base-type-merge reading, naming another resolution. Under prepend it
    // was a silent wrong answer: one set's ranges were checked against the
    // other kind of value.
    let written = raw_based_ranges(
        r#"<ValidRangeSet validRangeAppliesToCalibrated="true">
             <ValidRange minInclusive="10" maxInclusive="20"/>
           </ValidRangeSet>"#,
    );
    // Left out, D's is the schema's default, calibrated, where D's set
    // replaces B's whole, and B's under table-rules.
    let left_out = raw_based_ranges(
        r#"<ValidRangeSet><ValidRange minInclusive="2"
             maxInclusive="20"/></ValidRangeSet>"#,
    );
    for (reading, table, schema) in [
        (
            "prepend",
            "base-type-merge:table-rules,valid-range-inheritance:prepend",
            "base-type-merge:replace-or-merge,\
             valid-range-inheritance:prepend",
        ),
        (
            "intersect",
            "base-type-merge:table-rules,valid-range-inheritance:intersect",
            "base-type-merge:replace-or-merge,\
             valid-range-inheritance:intersect",
        ),
    ] {
        for (text, flags, refused) in [
            (&written, table, true),
            (&written, schema, true),
            (&left_out, table, false),
            (&left_out, schema, true),
        ] {
            let got = try_compile_with(&[text], &Options::resolving(flags));
            if !refused {
                // B's 1..3 and D's 2..20, both raw.
                if let Err(e) = got {
                    panic!("{flags}: {e}");
                }
                continue;
            }
            let got = got.map(|_| ()).unwrap_err();
            let msg = got.to_string();
            assert!(matches!(got, Error::Unsupported(_)), "{flags}: {msg}");
            assert!(
                msg.contains(
                    "its ValidRangeSet applies to calibrated values and its \
                     baseType /Sat/B's to raw values"
                ) && msg
                    .contains(&format!("valid-range-inheritance:{reading}"))
                    && msg
                        .contains("valid-range-inheritance another resolution"),
                "{flags}: {msg}"
            );
        }
    }
}

#[test]
fn calibrated_raw_comparison_reads_the_raw_value() {
    let text = mission(
        &format!(
            r#"
            <ParameterTypeSet>{}</ParameterTypeSet>
            <ParameterSet><Parameter name="X" parameterTypeRef="T"/>
            </ParameterSet>
            <ContainerSet>
              <SequenceContainer name="Base" abstract="true">
                <EntryList><ParameterRefEntry parameterRef="X"/></EntryList>
              </SequenceContainer>
              <SequenceContainer name="Derived"><EntryList/>
                <BaseContainer containerRef="Base"><RestrictionCriteria>
                  <Comparison parameterRef="X" value="3"
                    useCalibratedValue="false"/>
                </RestrictionCriteria></BaseContainer>
              </SequenceContainer>
            </ContainerSet>"#,
            calibrated("", TERMS)
        ),
        "",
    );
    let m = compile(&text);
    let x = field_named(&m, "X");
    let raw = x.raw.as_ref().expect("X keeps its raw value");
    assert_eq!(raw.kind, "int");
    let n = m
        .nodes
        .iter()
        .map(|n| n.get(&m.recs))
        .find(|n| n.name == "Derived")
        .unwrap();
    let raws: Vec<_> = n
        .criteria
        .iter()
        .filter_map(|t| t.raw_read(&m.recs))
        .collect();
    assert_eq!(raws.len(), 1, "{raws:?}");
}

// --- arrays -------------------------------------------------------------

/// Container P's entry for the array Arr alone.
const ARRAY_ONLY: &str = r#"<ArrayParameterRefEntry parameterRef="Arr"/>"#;

#[test]
fn array_fixed_dimensions_multiply() {
    let dims = dim(&fixed(0), &fixed(1)) + &dim(&fixed(2), &fixed(4));
    let m = compile(&array_mission(&dims, ARRAY_ONLY, "U8", "U16"));
    assert_count(&array(field_named(&m, "Arr").vt()).count, 6);
    assert_eq!(first(&m).max_bytes, 12);
}

#[test]
fn array_starting_index_other_than_zero_is_rejected() {
    // Ambiguous 7: 2 to 4 holds 3 elements from index 2, or 5 with the
    // first 2 absent.
    let from = |start: i64| {
        let dims = dim(&fixed(0), &fixed(1)) + &dim(&fixed(start), &fixed(4));
        array_mission(&dims, ARRAY_ONLY, "U8", "U16")
    };
    assert_rejects(&from(2), &from(0), "starting-index:reject");
    let by_n = dim(&dynamic_with("N", "1", "0"), &fixed(4));
    let by_n = array_mission(&by_n, COUNT_THEN_ARRAY, "Small", "U16");
    assert_rejected(&by_n, "starting-index:reject");
}

#[test]
fn array_count_bounded_by_valid_range() {
    let m = compile(&array_mission(
        &dim(&fixed(0), &dynamic_with("N", "1", "-1")),
        COUNT_THEN_ARRAY,
        "Small",
        "U16",
    ));
    let d = dyn_count(&array(field_named(&m, "Arr").vt()).count);
    let local = d.local.expect("a local count").get(&m.recs);
    assert_eq!(
        (d.slope, d.intercept, d.max, local.name.as_str()),
        (1.0, 0.0, 5, "N")
    );
    assert_eq!(first(&m).max_bytes, 1 + 5 * 2);
}

#[test]
fn array_dynamic_dimension_times_fixed_ones() {
    let dims = dim(&fixed(0), &dynamic_with("N", "1", "0"))
        + &dim(&fixed(0), &fixed(2));
    let m = compile(&array_mission(&dims, COUNT_THEN_ARRAY, "Small", "U16"));
    let d = dyn_count(&array(field_named(&m, "Arr").vt()).count);
    // N + 1 rows of 3, with N at most 5: the intercept holds the + 1.
    assert_eq!(
        (d.intercept, d.factor, d.max, d.max_total()),
        (1.0, 3, 6, 18)
    );
}

#[test]
fn array_count_without_range_is_capped() {
    let m = compile(&array_mission(
        &dim(&fixed(0), &dynamic_with("N", "1", "0")),
        COUNT_THEN_ARRAY,
        "U32",
        "U16",
    ));
    let vt = field_named(&m, "Arr").vt();
    assert_eq!(array(vt).max_count(), MAX_FIELD_BITS / 16);
    assert_eq!(item_bits(vt), MAX_FIELD_BITS);
}

#[test]
fn array_rejected() {
    let by_n = dynamic_with("N", "1", "0");
    let cases = [
        (
            dim(&fixed(0), &by_n),
            r#"<ArrayParameterRefEntry parameterRef="Arr"/>
               <ParameterRefEntry parameterRef="N"/>"#,
            "which is not decoded before it",
        ),
        (
            dim(&fixed(0), &dynamic_with("F", "1", "0")),
            r#"<ParameterRefEntry parameterRef="F"/>
               <ArrayParameterRefEntry parameterRef="Arr"/>"#,
            "a float rather than an integer, but XTCE doesn't say what a \
             size that isn't a whole number is (undefined 71)",
        ),
        (
            dim(&fixed(3), &fixed(1)),
            COUNT_THEN_ARRAY,
            "EndingIndex 1 is before StartingIndex 3",
        ),
    ];
    for (dims, entries, message) in cases {
        let wrong = message.starts_with("EndingIndex");
        let text = array_mission(&dims, entries, "U8", "U16");
        assert_refused_as(&text, message, wrong);
    }
}

#[test]
fn array_repeat_entry() {
    let entries = format!(
        r#"<ParameterRefEntry parameterRef="N"/><ParameterRefEntry
             parameterRef="N"><RepeatEntry><Count>{}</Count>
             <Offset>{}</Offset></RepeatEntry></ParameterRefEntry>"#,
        dynamic_with("N", "1", "0"),
        fixed(2)
    );
    let one = dim(&fixed(0), &fixed(0));
    let m = compile(&array_mission(&one, &entries, "Small", "U16"));
    let rep = field_vt(&m, 0);
    let enc = array(rep);
    assert_eq!(rep.kind, "array");
    assert_count(&enc.gap, 2);
    assert_eq!(dyn_count(&enc.count).max, 5);
    assert_eq!(first(&m).max_bytes, (8 + 5 * 8 + 4 * 2 + 7) / 8);
    let once = r#"<ParameterRefEntry parameterRef="N"><RepeatEntry><Count>
        <FixedValue>1</FixedValue></Count></RepeatEntry>
        </ParameterRefEntry>"#;
    let m = compile(&array_mission(&one, once, "U8", "U16"));
    assert_eq!(field_vt(&m, 0).kind, "int");
    // A repeated array is an array of arrays.
    let on_array = r#"<ArrayParameterRefEntry parameterRef="Arr">
        <RepeatEntry><Count><FixedValue>2</FixedValue></Count>
        </RepeatEntry></ArrayParameterRefEntry>"#;
    let m = compile(&array_mission(&one, on_array, "U8", "U16"));
    let vt = field_vt(&m, 0);
    assert_eq!(vt.kind, "array");
    assert_count(&array(vt).count, 2);
    assert_eq!(vt.elem().kind, "array");
}

#[test]
fn array_arrays_of_arrays() {
    let m = compile(&array_mission(
        &dim(&fixed(0), &fixed(1)),
        r#"<ArrayParameterRefEntry parameterRef="Nested"/>"#,
        "U8",
        "U16",
    ));
    let vt = field_vt(&m, 0);
    assert_eq!(
        (vt.kind.as_str(), vt.elem().kind.as_str()),
        ("array", "array")
    );
}

/// Moves container P's entries into an abstract base B, which P extends
/// with a comparison on a value.
///
/// # Arguments
///
/// * `text`  - The document, whose P has `entry` alone.
/// * `entry` - P's one entry.
/// * `value` - The name of the value P's restriction compares.
///
/// # Returns
///
/// The document with the base.
fn compared_in_base(text: &str, entry: &str, value: &str) -> String {
    let p = format!(r#"<SequenceContainer name="P"><EntryList>{entry}"#)
        + "</EntryList>";
    let b = r#"<SequenceContainer name="B" abstract="true">"#.to_string()
        + &format!("<EntryList>{entry}</EntryList></SequenceContainer>")
        + r#"<SequenceContainer name="P"><EntryList/>"#
        + r#"<BaseContainer containerRef="B"><RestrictionCriteria>"#
        + &format!(r#"<Comparison parameterRef="{value}" value="1"/>"#)
        + "</RestrictionCriteria></BaseContainer>";
    // P's own closing tag, which follows, closes the new P.
    text.replace(&p, &b)
}

#[test]
fn array_criterion_on_array() {
    let text =
        array_mission(&dim(&fixed(0), &fixed(0)), ARRAY_ONLY, "U8", "U16");
    let text = compared_in_base(&text, ARRAY_ONLY, "Arr");
    let msg = unsupported(&text);
    assert!(msg.contains("which is a whole array"), "{msg}");
}

// --- aggregates ---------------------------------------------------------

/// Container P's entry for the aggregate Agg alone.
const AGG_ONLY: &str = r#"<ParameterRefEntry parameterRef="Agg"/>"#;

/// Builds a binary type Blob whose size is given by a member or
/// parameter N.
///
/// # Arguments
///
/// * `slope` - The slope from N to the size in bits.
///
/// # Returns
///
/// The type's XML.
fn blob(slope: &str) -> String {
    r#"<BinaryParameterType name="Blob"><BinaryDataEncoding>"#.to_string()
        + "<SizeInBits>"
        + &dynamic_with("N", slope, "0")
        + "</SizeInBits></BinaryDataEncoding></BinaryParameterType>"
}

#[test]
fn aggregate_nested_members() {
    let types =
        aggregate("A", &[("Count", "U8"), ("type", "U8"), ("Inner", "B")])
            + &aggregate("B", &[("X", "U8")]);
    let m = compile(&aggregate_mission(&types, AGG_ONLY));
    let Encoding::Aggregate(a) = &field_vt(&m, 0).enc else {
        panic!("not an aggregate");
    };
    let idents: Vec<&str> =
        a.members.iter().map(|x| x.ident.as_str()).collect();
    assert_eq!(idents, ["count", "type_", "inner"]);
    // Inner aggregates come first, so that each is declared before use.
    let order: Vec<&str> = m
        .aggregates
        .iter()
        .map(|a| a.ident.get().map(String::as_str).unwrap_or(""))
        .collect();
    assert_eq!(order, ["B", "A"]);
    assert_eq!(first(&m).max_bytes, 3);
}

#[test]
fn aggregate_size_from_outside() {
    // A member sized by a value outside the aggregate is bound where the
    // aggregate is used, to the value decoded before it.
    let types = aggregate("A", &[("Bytes", "Blob")]) + &blob("8");
    let m = compile(&aggregate_mission(
        &types,
        &(r#"<ParameterRefEntry parameterRef="N"/>"#.to_string() + AGG_ONLY),
    ));
    let Encoding::Aggregate(a) = &field_vt(&m, 1).enc else {
        panic!("not an aggregate");
    };
    let d = a.members[0].vtype.dyn_size().expect("a size from N");
    assert_eq!((d.member.as_deref(), d.local.is_some()), (None, true));
    // Its storage is the type's, the same wherever the aggregate is used.
    let Encoding::Binary(b) = &a.members[0].vtype.enc else {
        panic!("not binary");
    };
    assert_eq!(b.bits, MAX_FIELD_BITS);
    // A DiscreteLookupList on N, bound the same way.
    let looked = aggregate("A", &[("Bytes", "Blob")])
        + r#"<BinaryParameterType name="Blob"><BinaryDataEncoding>
        <SizeInBits><DiscreteLookupList defaultValue="0">
        <DiscreteLookup value="16"><Comparison parameterRef="N" value="1"/>
        </DiscreteLookup></DiscreteLookupList></SizeInBits>
        </BinaryDataEncoding></BinaryParameterType>"#;
    let m = compile(&aggregate_mission(
        &looked,
        &(r#"<ParameterRefEntry parameterRef="N"/>"#.to_string() + AGG_ONLY),
    ));
    let Encoding::Aggregate(a) = &field_vt(&m, 1).enc else {
        panic!("not an aggregate");
    };
    let d = a.members[0].vtype.dyn_size().expect("a size from a lookup");
    assert!(d.lookup.is_some());
    // Without N before it, there is nothing to size it.
    let msg = unsupported(&aggregate_mission(&types, AGG_ONLY));
    assert!(
        msg.contains(
            "size or count from /Sat/N, which is not decoded \
                          before it"
        ),
        "{msg}"
    );
}

#[test]
fn aggregate_loop() {
    let types = aggregate("A", &[("X", "B")]) + &aggregate("B", &[("Y", "A")]);
    assert_loop(
        &aggregate_mission(&types, AGG_ONLY),
        "aggregate contains itself, a loop",
    );
}

#[test]
fn aggregate_size_names_a_parameter_not_a_member() {
    // XTCE's reference names a parameter, here /Sat/N, which the packet
    // doesn't decode before the aggregate, whether or not a member of the
    // aggregate has that name, before or after the value it sizes.
    for members in [
        [("N", "U8"), ("Data", "Blob")],
        [("Data", "Blob"), ("N", "U8")],
    ] {
        let types = aggregate("A", &members) + &blob("8");
        let msg = unsupported(&aggregate_mission(&types, AGG_ONLY));
        assert!(
            msg.contains("from /Sat/N, which is not decoded before it"),
            "{msg}"
        );
    }
}

#[test]
fn aggregate_criterion_on_aggregate() {
    let text = aggregate_mission(&aggregate("A", &[("X", "U8")]), AGG_ONLY);
    let text = compared_in_base(&text, AGG_ONLY, "Agg");
    let msg = unsupported(&text);
    assert!(msg.contains("which is a whole aggregate"), "{msg}");
}
