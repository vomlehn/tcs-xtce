//! Tests of how the parser compiles types, and of the bad documents it
//! refuses as unsupported, or as a loop, rather than crashing. Ported from
//! the `TypeTests` and `ErrorTests` of the Python parser's
//! `python/tests/compiler/test_compile.py`.

mod xtce;

use tcsxtce_parse::compile::criteria::{literal, BoolForm, ValueRules};
use tcsxtce_parse::compile::{Compiler, TypeTable};
use tcsxtce_parse::dynxtce::numbered;
use tcsxtce_parse::leap::LeapTable;
use tcsxtce_parse::model::{Count, Fixed, Int, Item, Lit, Mission};
use tcsxtce_parse::resolve::Resolutions;
use tcsxtce_parse::setting::Spelling;
use tcsxtce_parse::Document;
use xtce::{
    assert_default_rejects, assert_invalid, assert_loop, assert_reject_only,
    command, compile, compile_skipping, compile_with, field_vt, invalid,
    mission, node, try_compile_with, unsupported, Options, U8_ARG,
};

/// Checks that a document is refused as unsupported, saying something.
///
/// # Arguments
///
/// * `text` - The document.
/// * `want` - What the error must say, in part.
/// * `case` - The case, for the message if it fails.
///
/// # Panics
///
/// If the document compiles, or the error says something else.
fn refused(text: &str, want: &str, case: &str) {
    let got = unsupported(text);
    assert!(got.contains(want), "{case}: {got:?} does not say {want:?}");
}

/// Checks that a document is refused, saying something: as an issue in
/// it, with and without `--skip-unsupported`, or, where an issue's
/// `reject` refuses it, as unsupported.
///
/// # Arguments
///
/// * `text` - The document.
/// * `want` - What the error must say, in part.
/// * `case` - The case, for the message if it fails.
///
/// # Panics
///
/// If the document compiles, fails otherwise, or the error says
/// something else.
fn wrong(text: &str, want: &str, case: &str) {
    let got = if want.contains(":reject rejects it") {
        unsupported(text)
    } else {
        invalid(text)
    };
    assert!(got.contains(want), "{case}: {got:?} does not say {want:?}");
}

/// Builds a mission whose container P holds a parameter X of a type.
///
/// # Arguments
///
/// * `types` - The XML of the parameter types, among them X's.
/// * `xtype` - The name of X's type.
///
/// # Returns
///
/// The XTCE document.
fn one_param(types: &str, xtype: &str) -> String {
    mission(
        &format!(
            r#"
            <ParameterTypeSet>{types}</ParameterTypeSet>
            <ParameterSet><Parameter name="X" parameterTypeRef="{xtype}"/>
            </ParameterSet>
            <ContainerSet><SequenceContainer name="P"><EntryList>
              <ParameterRefEntry parameterRef="X"/>
            </EntryList></SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

#[test]
fn parameter_and_argument_types_with_one_name_stay_apart() {
    let text = mission(
        r#"
            <ParameterTypeSet>
              <IntegerParameterType name="ModeType" signed="false">
                <IntegerDataEncoding sizeInBits="8"/>
              </IntegerParameterType>
            </ParameterTypeSet>
            <ParameterSet><Parameter name="Mode" parameterTypeRef="ModeType"/>
            </ParameterSet>
            <ContainerSet>
              <SequenceContainer name="Status">
                <EntryList><ParameterRefEntry parameterRef="Mode"/></EntryList>
              </SequenceContainer>
            </ContainerSet>"#,
        &(r#"
            <ArgumentTypeSet>
              <IntegerArgumentType name="ModeType">
                <IntegerDataEncoding sizeInBits="16"
                  encoding="twosComplement"/>
              </IntegerArgumentType>
            </ArgumentTypeSet>
            <MetaCommandSet>"#
            .to_string()
            + &command(
                "SetMode",
                r#"<Argument name="Mode" argumentTypeRef="ModeType"/>"#,
                r#"<ArgumentRefEntry argumentRef="Mode"/>"#,
            )
            + "</MetaCommandSet>"),
    );
    let m = compile(&text);
    let param = node(&m, "Status").fields[0].1.get(&m.recs).vt();
    let arg = node(&m, "SetMode").fields[0].1.get(&m.recs).vt();
    assert_eq!((param.enc.bits(), param.signed()), (8, false));
    assert_eq!((arg.enc.bits(), arg.signed()), (16, true));
    assert_eq!(node(&m, "SetMode").max_bytes, 2);
}

#[test]
fn two_minimums_or_maximums_are_refused() {
    // XTCE: "It would not make sense to set two mins or maxes" (XTCE 1.3
    // schema, line 6108).
    let float_type = |inner: &str| {
        one_param(
            &format!(
                r#"<FloatParameterType name="F">
                  <FloatDataEncoding sizeInBits="32"/>{inner}
                </FloatParameterType>"#
            ),
            "F",
        )
    };
    for (inner, why) in [
        (
            r#"<ValidRange minInclusive="10" minExclusive="12"/>"#,
            "type /Sat/F: its ValidRange has both minInclusive and \
             minExclusive",
        ),
        (
            r#"<DefaultAlarm><StaticAlarmRanges><WarningRange
                 maxInclusive="5" maxExclusive="6"/></StaticAlarmRanges>
               </DefaultAlarm>"#,
            "the WarningRange of its DefaultAlarm's StaticAlarmRanges has \
             both maxInclusive and maxExclusive",
        ),
        (
            r#"<DefaultAlarm><AlarmMultiRanges><Range minInclusive="1"
                 minExclusive="2" level="watch"/></AlarmMultiRanges>
               </DefaultAlarm>"#,
            "range 1 of its DefaultAlarm's AlarmMultiRanges",
        ),
    ] {
        assert_invalid(&float_type(inner), why);
    }
    // One of each is fine.
    compile(&float_type(
        r#"<ValidRange minExclusive="10" maxInclusive="12"/>"#,
    ));
}

/// Builds a SequenceContainer.
///
/// # Arguments
///
/// * `name`    - The container's name.
/// * `entries` - The XML of its entries.
/// * `base`    - The name of the container it extends; nothing for none.
///
/// # Returns
///
/// The container's XML.
fn container(name: &str, entries: &str, base: &str) -> String {
    let base = if base.is_empty() {
        String::new()
    } else {
        format!(r#"<BaseContainer containerRef="{base}"/>"#)
    };
    format!(r#"<SequenceContainer name="{name}"><EntryList>{entries}"#)
        + &format!("</EntryList>{base}</SequenceContainer>")
}

#[test]
fn container_loops() {
    let tm = |containers: &str| {
        mission(&format!("<ContainerSet>{containers}</ContainerSet>"), "")
    };
    assert_loop(
        &tm(&container(
            "P",
            r#"<ContainerRefEntry containerRef="P"/>"#,
            "",
        )),
        "container includes itself, a loop",
    );
    assert_loop(
        &tm(&(container("P", "", "Q") + &container("Q", "", "P"))),
        "container inheritance loop through",
    );
}

#[test]
fn meta_command_inheritance_loop() {
    let text = mission(
        "",
        &(U8_ARG.to_string()
            + "<MetaCommandSet>"
            + &xtce::command_with(
                "A",
                r#"<Argument name="X" argumentTypeRef="U8"/>"#,
                r#"<ArgumentRefEntry argumentRef="X"/>"#,
                "B",
                true,
            )
            + &xtce::command_with("B", "", "", "A", true)
            + "</MetaCommandSet>"),
    );
    assert_loop(&text, "meta-command inheritance loop through");
}

/// Builds a mission with a command Ping of one FixedValueEntry.
///
/// # Arguments
///
/// * `value` - The entry's binaryValue.
/// * `bits`  - Its sizeInBits.
///
/// # Returns
///
/// The XTCE document.
fn ping(value: &str, bits: i64) -> String {
    mission(
        "",
        &("<MetaCommandSet>".to_string()
            + &command(
                "Ping",
                "",
                &(format!(r#"<FixedValueEntry binaryValue="{value}" "#)
                    + &format!(r#"sizeInBits="{bits}"/>"#)),
            )
            + "</MetaCommandSet>"),
    )
}

#[test]
fn malformed_fixed_value() {
    for value in ["0xZZ", "0x10", "1_0", "zz"] {
        let text = ping(value, 8);
        wrong(
            &text,
            "which isn't an even number of hexadecimal digits",
            value,
        );
    }
}

#[test]
fn fixed_values() {
    // XTCE: "If the value is larger, the most significant unnecessary
    // bits are dropped" (XTCE 1.3 schema, line 346).
    for (value, bits, expect) in [
        ("A5", 8, 0xA5),
        ("03", 2, 3),
        ("", 4, 0),
        ("0102", 16, 0x102),
        ("A5", 4, 5),
        ("FF", 3, 7),
        ("5A", 7, 0x5A),
        ("1234", 12, 0x234),
    ] {
        let m = compile(&ping(value, bits));
        let Item::Fixed(fixed) = &m.nodes[0].get(&m.recs).items[0] else {
            panic!("{value}: not a Fixed");
        };
        assert_eq!(
            (fixed.bits, fixed.value.clone()),
            (bits, Int::from(expect)),
            "{value}"
        );
    }
}

#[test]
fn fixed_value_from_the_container_end() {
    // A5 ends a byte before the end of Ping's container, whose size
    // varies: 16 bits back from the end, then 8 zero bits.
    let m = compile(&mission(
        "",
        &("<MetaCommandSet>".to_string()
            + &command(
                "Ping",
                "",
                r#"<FixedValueEntry binaryValue="A5" sizeInBits="8">
                <LocationInContainerInBits referenceLocation="containerEnd">
                <FixedValue>8</FixedValue></LocationInContainerInBits>
                </FixedValueEntry>"#,
            )
            + "</MetaCommandSet>"),
    ));
    let items = &m.nodes[0].get(&m.recs).items;
    match &items[..] {
        [Item::TailSeek(t), Item::Fixed(_), Item::TailPad(p)] => {
            assert_eq!(t.back, 16);
            assert!(matches!(p.bits, Count::Int(8)), "{:?}", p.bits);
        }
        _ => panic!("{items:?}"),
    }
}

/// Builds a mission with a command Beat of a 4-bit argument N and an
/// 8-bit FixedValueEntry A5 with a RepeatEntry.
///
/// # Arguments
///
/// * `count` - The XML inside its RepeatEntry's Count.
///
/// # Returns
///
/// The XTCE document.
fn beat(count: &str) -> String {
    mission(
        "",
        &(r#"<ArgumentTypeSet><IntegerArgumentType name="U4A"
            signed="false"><IntegerDataEncoding sizeInBits="4"/>
            </IntegerArgumentType></ArgumentTypeSet><MetaCommandSet>"#
            .to_string()
            + &command(
                "Beat",
                r#"<Argument name="N" argumentTypeRef="U4A"/>"#,
                &format!(
                    r#"<ArgumentRefEntry argumentRef="N"/>
                    <FixedValueEntry binaryValue="A5" sizeInBits="8">
                    <RepeatEntry><Count>{count}</Count></RepeatEntry>
                    </FixedValueEntry>"#
                ),
            )
            + "</MetaCommandSet>"),
    )
}

#[test]
fn fixed_value_repeated_as_an_argument_says() {
    // One Fixed, as many times as N says, which must be positive.
    let text = beat(
        "<DynamicValue><ArgumentInstanceRef argumentRef=\"N\"/>\
         </DynamicValue>",
    );
    let m = compile(&text);
    let fixed: Vec<&Fixed> = m.nodes[0]
        .get(&m.recs)
        .items
        .iter()
        .filter_map(|it| match it {
            Item::Fixed(f) => Some(f),
            _ => None,
        })
        .collect();
    let [f] = &fixed[..] else {
        panic!("not one Fixed: {fixed:?}");
    };
    let Count::Dyn(d) = &f.count else {
        panic!("a fixed count: {:?}", f.count);
    };
    assert!(d.positive);
    assert_eq!((f.bits, d.max, f.max_bits()), (8, 15, 120));
}

#[test]
fn fixed_value_repeated_counts_its_entries() {
    // A RepeatEntry's Count is the number of entries, as XTCE 1.3 says
    // (contradictory 15), for a FixedValueEntry as for any entry, by this
    // version's defaults, which used to refuse it, given how decoding
    // treats a FixedValueEntry (undefined 10), the bits after N
    // (undefined 6) and N with no value (undefined 37), and tcs-xtce 0's.
    let count = |opts: &Options| {
        let m = compile_with(&[&beat("<FixedValue>2</FixedValue>")], opts);
        let n = m.nodes[0].get(&m.recs);
        n.items
            .iter()
            .filter(|it| matches!(it, Item::Fixed(_)))
            .count()
    };
    assert_eq!(count(&Options::default()), 2);
    let others = "fixed-value-check:ignore,unused-bits:unchecked,\
                  argument-no-value:zero";
    assert_eq!(count(&Options::current(others)), 2);
}

#[test]
fn malformed_termination_char() {
    let text = mission(
        r#"
            <ParameterTypeSet>
              <StringParameterType name="S">
                <StringDataEncoding>
                  <Variable maxSizeInBits="64">
                  <TerminationChar>GG</TerminationChar></Variable>
                </StringDataEncoding>
              </StringParameterType>
            </ParameterTypeSet>
            <ParameterSet><Parameter name="Name" parameterTypeRef="S"/>
            </ParameterSet>
            <ContainerSet>
              <SequenceContainer name="Status">
                <EntryList><ParameterRefEntry parameterRef="Name"/></EntryList>
              </SequenceContainer>
            </ContainerSet>"#,
        "",
    );
    wrong(
        &text,
        "which isn't an even number of hexadecimal digits",
        "GG",
    );
}

#[test]
fn reports_root_causes() {
    let derived: String = (0..3)
        .map(|i| {
            format!(
                r#"<SequenceContainer name="D{i}">
                  <EntryList/>
                  <BaseContainer containerRef="Base"/>
                </SequenceContainer>"#
            )
        })
        .collect();
    let text = mission(
        &format!(
            r#"
            <ParameterTypeSet>
              <EnumeratedParameterType name="EC">
                <IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
                <PolynomialCalibrator><Term coefficient="2" exponent="1"/>
                </PolynomialCalibrator></DefaultCalibrator>
                </IntegerDataEncoding>
                <EnumerationList><Enumeration value="0" label="A"/>
                </EnumerationList>
              </EnumeratedParameterType>
            </ParameterTypeSet>
            <ParameterSet><Parameter name="X" parameterTypeRef="EC"/>
            </ParameterSet>
            <ContainerSet>
              <SequenceContainer name="Base" abstract="true">
                <EntryList><ParameterRefEntry parameterRef="X"/></EntryList>
              </SequenceContainer>
              {derived}
            </ContainerSet>"#
        ),
        "",
    );
    let msg = unsupported(&text);
    let why = "calibrator on an enumeration type";
    assert_eq!(msg.matches(why).count(), 1, "{msg}");
    assert!(!msg.contains("/Sat/D0"), "{msg}");
    assert!(
        msg.contains("3 containers or meta-commands derived from them"),
        "{msg}"
    );
    // Skipping still names every node left out.
    let skipped = compile_skipping(&text).skipped;
    assert_eq!(skipped.len(), 4, "{skipped:?}");
    assert!(skipped[0].contains(why), "{skipped:?}");
}

#[test]
fn negative_sizes() {
    // -1 is a Yamcs convention for binary values (RestTests); other
    // negative sizes are errors, which the check against the schema
    // refuses first.
    for (ptype, why) in [
        (
            "<BinaryParameterType name='T'><BinaryDataEncoding>\
             <SizeInBits><FixedValue>-8</FixedValue></SizeInBits>\
             </BinaryDataEncoding></BinaryParameterType>",
            "binary size -8 is negative",
        ),
        (
            "<StringParameterType name='T'><StringDataEncoding>\
             <SizeInBits><Fixed><FixedValue>-8</FixedValue></Fixed>\
             <TerminationChar>00</TerminationChar></SizeInBits>\
             </StringDataEncoding></StringParameterType>",
            "is -8, less than 1",
        ),
        (
            "<StringParameterType name='T'><StringDataEncoding><Variable \
             maxSizeInBits='-8'><TerminationChar>00</TerminationChar>\
             </Variable></StringDataEncoding></StringParameterType>",
            "is -8, less than 1",
        ),
    ] {
        wrong(&one_param(ptype, "T"), why, ptype);
    }
}

#[test]
fn binary_data_not_whole_bytes() {
    // Held right-aligned (undefined 5), so a plain binary value of any
    // size is supported, but not where bytes are needed.
    let bin = |attrs: &str, bits: &str, kind: &str| {
        format!(
            "<{kind}ParameterType name='T'><BinaryDataEncoding{attrs}>\
             <SizeInBits><FixedValue>{bits}</FixedValue></SizeInBits>\
             </BinaryDataEncoding></{kind}ParameterType>"
        )
    };
    let lsb = " bitOrder='leastSignificantBitFirst'";
    for (attrs, bits) in [("", "12"), ("", "1"), (lsb, "3"), (lsb, "16")] {
        compile(&one_param(&bin(attrs, bits, "Binary"), "T"));
    }
    for (ptype, why) in [
        (
            bin(lsb, "12", "Binary"),
            "binary data of 12 bits, more than a byte but not whole bytes, \
             with bitOrder leastSignificantBitFirst",
        ),
        (
            bin("", "12", "String"),
            "a string held as binary data of 12 bits, not whole bytes",
        ),
    ] {
        refused(&one_param(&ptype, "T"), why, &ptype);
    }
    assert_reject_only(
        &unsupported(&one_param(&bin(lsb, "12", "Binary"), "T")),
        "partial-bit-order-binary",
    );
}

#[test]
fn duplicate_enumeration_values_are_refused() {
    // XTCE: "label/value pairs where values cannot be duplicated" (XTCE 1.3
    // schema, line 3482).
    let enum_type = |labels: &str| {
        one_param(
            &format!(
                r#"<EnumeratedParameterType name="E">
                  <IntegerDataEncoding sizeInBits="8"/>
                  <EnumerationList>{labels}</EnumerationList>
                </EnumeratedParameterType>"#
            ),
            "E",
        )
    };
    for (labels, why) in [
        (
            r#"<Enumeration value="1" label="A"/>
               <Enumeration value="1" label="B"/>"#,
            "type /Sat/E: labels 'A' and 'B' both have value 1",
        ),
        (
            r#"<Enumeration value="7" label="A"/>
               <Enumeration value="0" maxValue="9" label="C"/>"#,
            "labels 'C' and 'A' both have value 7",
        ),
        (
            r#"<Enumeration value="0" maxValue="4" label="C"/>
               <Enumeration value="4" maxValue="6" label="D"/>"#,
            "labels 'C' and 'D' both have value 4",
        ),
    ] {
        wrong(&enum_type(labels), why, why);
    }
    // Ranges that touch but don't overlap, and one label of two values,
    // are fine.
    compile(&enum_type(
        r#"<Enumeration value="0" maxValue="4" label="C"/>
           <Enumeration value="5" maxValue="6" label="D"/>
           <Enumeration value="9" label="D"/>"#,
    ));
}

/// Gives an EnumerationAlarmList with a warning on a label.
///
/// # Arguments
///
/// * `label` - The label.
///
/// # Returns
///
/// The list's XML.
fn label_alarm(label: &str) -> String {
    r#"<EnumerationAlarmList><EnumerationAlarm alarmLevel="warning" "#
        .to_string()
        + &format!(r#"enumerationLabel="{label}"/></EnumerationAlarmList>"#)
}

#[test]
fn an_alarm_on_an_unknown_label_is_refused() {
    // XTCE: "ensure that the enumeration values in the alarms are valid
    // enumeration values for the Parameter" (XTCE 1.3 schema, line 6080).
    let alarmed = |alarms: &str| {
        one_param(
            &format!(
                r#"<EnumeratedParameterType name="E">
                  <IntegerDataEncoding sizeInBits="8"/>
                  <EnumerationList><Enumeration value="0" label="A"/>
                    <Enumeration value="1" label="B"/></EnumerationList>
                  {alarms}
                </EnumeratedParameterType>"#
            ),
            "E",
        )
    };
    let default_b =
        format!("<DefaultAlarm>{}</DefaultAlarm>", label_alarm("B"));
    wrong(
        &alarmed(&format!(
            "<DefaultAlarm>{}</DefaultAlarm>",
            label_alarm("NOPE")
        )),
        "type /Sat/E: its DefaultAlarm has an alarm on 'NOPE', which is \
         not one of its labels",
        "NOPE",
    );
    let context =
        format!("<ContextAlarmList><ContextAlarm>{}", label_alarm("C"))
            + r#"<ContextMatch><Comparison parameterRef="X" value="A"/>"#
            + "</ContextMatch></ContextAlarm></ContextAlarmList>";
    wrong(
        &alarmed(&(default_b.clone() + &context)),
        "its ContextAlarm 1 has an alarm on 'C'",
        "C",
    );
    compile(&alarmed(&default_b));
}

#[test]
fn a_restriction_pattern_outside_the_syntax_read_is_refused() {
    // By restriction-pattern:reject, the only reading, as XTCE gives it
    // no syntax (undefined 18) and a lookaround is outside string
    // alarms' matchPattern; --skip-unsupported skips what uses it.
    let text =
        one_param(&sized_string(r#" restrictionPattern="a(?=b)""#, ""), "S");
    let why = "type /Sat/S: restrictionPattern 'a(?=b)': it has a \
               lookaround";
    refused(&text, why, "restrictionPattern");
    let m = compile_skipping(&text);
    assert!(m.nodes.is_empty());
    assert!(
        m.skipped
            .iter()
            .any(|s| s.starts_with(&format!("/Sat/P: {why}"))),
        "{:?}",
        m.skipped
    );
}

/// A string type S of up to 4 bytes ending at a zero byte.
///
/// # Arguments
///
/// * `attrs` - XML attributes after its name.
/// * `inner` - XML after its encoding, such as a SizeRangeInCharacters.
///
/// # Returns
///
/// The type's XML.
fn sized_string(attrs: &str, inner: &str) -> String {
    format!(
        r#"<StringParameterType name="S"{attrs}>
          <StringDataEncoding><SizeInBits><Fixed>
            <FixedValue>32</FixedValue></Fixed>
            <TerminationChar>00</TerminationChar></SizeInBits>
          </StringDataEncoding>{inner}
        </StringParameterType>"#
    )
}

/// A mission whose parameter X is of type S, with a SizeRangeInCharacters.
///
/// # Arguments
///
/// * `range` - The SizeRangeInCharacters' attributes.
/// * `attrs` - More XML attributes of S, such as an initialValue.
///
/// # Returns
///
/// The document.
fn size_ranged(range: &str, attrs: &str) -> String {
    let inner = format!("<SizeRangeInCharacters {range}/>");
    one_param(&sized_string(attrs, &inner), "S")
}

#[test]
fn a_size_range_in_characters_gives_the_code_points_allowed() {
    // Contradictory 8: it restricts the character set, each character's
    // code point lying in its range, with no option.
    for (range, want) in [
        (r#"minInclusive="32" maxInclusive="126""#, (32, 126)),
        (r#"maxInclusive="127""#, (0, 127)),
        (r#"minInclusive="2""#, (2, i64::MAX)),
    ] {
        let m = compile(&size_ranged(range, ""));
        assert_eq!(field_vt(&m, 0).code_points, Some(want), "{range}");
    }
    let e = Resolutions::parse(["size-range:characters"]).unwrap_err();
    assert!(e.to_string().contains("no issue 'size-range'"), "{e}");
}

#[test]
fn a_size_range_in_characters_that_allows_nothing_is_refused() {
    for (range, want) in [
        (
            r#"minInclusive="-1""#,
            "minInclusive -1, but it gives the range of the Unicode code \
             points",
        ),
        (
            r#"minInclusive="3" maxInclusive="2""#,
            "minInclusive 3 above maxInclusive 2, so no character's code \
             point",
        ),
    ] {
        let text = size_ranged(range, "");
        let got = try_compile_with(&[&text], &Options::default())
            .expect_err("refused")
            .render(Spelling::CommandLine);
        assert!(got.contains(want), "{range}: {got}");
    }
}

#[test]
fn an_initial_value_outside_the_size_range_is_refused() {
    // ASCII only: "ab" is taken, whatever its length; "é" is refused.
    let range = r#"minInclusive="0" maxInclusive="127""#;
    compile(&size_ranged(range, r#" initialValue="ab""#));
    let text = size_ranged(range, r#" initialValue="é""#);
    let got = try_compile_with(&[&text], &Options::default())
        .expect_err("refused")
        .render(Spelling::CommandLine);
    assert!(
        got.contains(
            "(U+00E9, code point 233), outside the code points 0 to \
             127"
        ),
        "{got}"
    );
}

/// A mission's parameter types for `values_in_xtces_forms`: an integer, an
/// enumeration, a boolean, a relative time and absolute times of six
/// epochs.
const FORMS: &str = r#"
    <ParameterTypeSet>
      <IntegerParameterType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
        <ValidRange minInclusive="0" maxInclusive="100"/>
      </IntegerParameterType>
      <EnumeratedParameterType name="E">
        <IntegerDataEncoding sizeInBits="8"/><EnumerationList>
        <Enumeration value="0" label="OFF"/>
        <Enumeration value="1" label="ON"/></EnumerationList>
      </EnumeratedParameterType>
      <BooleanParameterType name="B">
        <IntegerDataEncoding sizeInBits="8"/></BooleanParameterType>
      <RelativeTimeParameterType name="R"><Encoding>
        <FloatDataEncoding sizeInBits="32"/>
      </Encoding></RelativeTimeParameterType>
      <AbsoluteTimeParameterType name="Unix"><Encoding>
        <FloatDataEncoding sizeInBits="32"/>
      </Encoding><ReferenceTime><Epoch>UNIX</Epoch></ReferenceTime>
      </AbsoluteTimeParameterType>
      <AbsoluteTimeParameterType name="Day"><Encoding>
        <FloatDataEncoding sizeInBits="32"/>
      </Encoding><ReferenceTime><Epoch>2020-01-01</Epoch>
      </ReferenceTime></AbsoluteTimeParameterType>
      <AbsoluteTimeParameterType name="Tai"><Encoding>
        <FloatDataEncoding sizeInBits="64"/>
      </Encoding><ReferenceTime><Epoch>TAI</Epoch></ReferenceTime>
      </AbsoluteTimeParameterType>
      <AbsoluteTimeParameterType name="Gps"><Encoding>
        <FloatDataEncoding sizeInBits="64"/>
      </Encoding><ReferenceTime><Epoch>GPS</Epoch></ReferenceTime>
      </AbsoluteTimeParameterType>
      <AbsoluteTimeParameterType name="J2000"><Encoding>
        <FloatDataEncoding sizeInBits="64"/>
      </Encoding><ReferenceTime><Epoch>J2000</Epoch></ReferenceTime>
      </AbsoluteTimeParameterType>
    </ParameterTypeSet>"#;

#[test]
fn a_time_without_a_zone_is_utc_under_time_zone_utc() {
    // Undefined 17: time-zone:utc reads a date and time without a zone,
    // for a TAI, GPS or J2000 epoch, as the same time with Z.
    let text = mission(FORMS, "");
    let doc = Document::from_bytes(text.as_bytes()).unwrap();
    let mut c = Compiler::new(vec![&doc.root], false).unwrap();
    c.resolve = Resolutions::parse(["time-zone:utc"]).unwrap();
    let mut value = |t: &str, v: &str| {
        let key = vec!["Sat".to_string(), t.to_string()];
        let vt = c.vtype(&key, TypeTable::Param).unwrap();
        let vx = ValueRules {
            leap: &c.leap,
            resolve: &c.resolve,
            bools: BoolForm::XsBoolean,
        };
        literal(&vt, v, false, "here", vx).unwrap()
    };
    for t in ["Tai", "Gps", "J2000"] {
        let zoned = value(t, "2020-01-01T00:00:00Z");
        assert_eq!(value(t, "2020-01-01T00:00:00"), zoned, "{t}");
    }
}

#[test]
fn a_time_without_a_zone_is_of_the_epochs_scale_under_epoch_scale() {
    // Undefined 17: time-zone:epoch-scale reads a date and time without a
    // zone as a time of the epoch's own scale, with no leap seconds: TAI
    // for TAI, GPS time for GPS, TT for J2000. So the epoch itself is 0,
    // and a day later is 86400 seconds, even before 1972, which UTC with
    // leap seconds can't give.
    let text = mission(FORMS, "");
    let doc = Document::from_bytes(text.as_bytes()).unwrap();
    let mut c = Compiler::new(vec![&doc.root], false).unwrap();
    c.resolve = Resolutions::parse(["time-zone:epoch-scale"]).unwrap();
    let mut value = |t: &str, v: &str| {
        let key = vec!["Sat".to_string(), t.to_string()];
        let vt = c.vtype(&key, TypeTable::Param).unwrap();
        let vx = ValueRules {
            leap: &c.leap,
            resolve: &c.resolve,
            bools: BoolForm::XsBoolean,
        };
        match literal(&vt, v, false, "here", vx).unwrap() {
            Lit::Float(x) => x,
            l => panic!("{t} {v}: {l:?}, not a float"),
        }
    };
    for (t, epoch, later) in [
        ("Tai", "1958-01-01T00:00:00", "1958-01-02T00:00:00.5"),
        ("Gps", "1980-01-06T00:00:00", "1980-01-07T00:00:00.5"),
        ("J2000", "2000-01-01T12:00:00", "2000-01-02T12:00:00.5"),
    ] {
        assert_eq!(value(t, epoch), 0.0, "{t}");
        assert_eq!(value(t, later), 86_400.5, "{t}");
    }
    // UTC's 2016-12-31 ends in a leap second; TAI's has none, so the
    // same two dates differ by a second less without a zone than with Z.
    let day = |z: &str, value: &mut dyn FnMut(&str, &str) -> f64| {
        value("Tai", &format!("2017-01-01T00:00:00{z}"))
            - value("Tai", &format!("2016-12-31T00:00:00{z}"))
    };
    assert_eq!(day("", &mut value), 86_400.0);
    assert_eq!(day("Z", &mut value), 86_401.0);
}

#[test]
fn a_boolean_takes_the_form_where_it_is_written_gives() {
    // Ambiguous 8: a comparison, an assignment and a Parameter's or
    // Argument's initialValue write a boolean as an xs:boolean; a boolean
    // type's own initialValue as one of its strings, which it must match;
    // a Member's initialValue gives no form, and boolean-values reads it.
    let text = mission(FORMS, "");
    let doc = Document::from_bytes(text.as_bytes()).unwrap();
    let mut c = Compiler::new(vec![&doc.root], false).unwrap();
    c.resolve = Resolutions::parse(["all:tcsxtce-0"]).unwrap();
    let key = vec!["Sat".to_string(), "B".to_string()];
    let vt = c.vtype(&key, TypeTable::Param).unwrap();
    let read = |bools: BoolForm, v: &str, flags: &str| {
        let r = Resolutions::parse([flags]).unwrap();
        let vx = ValueRules {
            leap: &c.leap,
            resolve: &r,
            bools,
        };
        literal(&vt, v, false, "here", vx).map_err(|e| e.to_string())
    };
    let reject = "boolean-values:reject";
    for (v, want) in [("true", true), ("1", true), ("false", false)] {
        assert_eq!(read(BoolForm::XsBoolean, v, reject), Ok(Lit::Bool(want)));
    }
    let why = read(BoolForm::XsBoolean, "True", reject).unwrap_err();
    assert!(why.contains("is no xs:boolean"), "{why}");
    assert_eq!(
        read(BoolForm::TypeStrings, "True", reject),
        Ok(Lit::Bool(true))
    );
    let why = read(BoolForm::TypeStrings, "true", reject).unwrap_err();
    assert!(why.contains("initialValue must match"), "{why}");
    // A Member's: refused where the forms differ, or either taken.
    let why = read(BoolForm::Open, "true", reject).unwrap_err();
    assert!(why.contains("boolean-values:reject"), "{why}");
    let either = "boolean-values:either";
    assert_eq!(read(BoolForm::Open, "true", either), Ok(Lit::Bool(true)));
    assert_eq!(read(BoolForm::Open, "True", either), Ok(Lit::Bool(true)));
}

#[test]
fn values_in_xtces_forms() {
    // A Comparison's or ArgumentAssignment's value is "a string compliant
    // with the XML schema (xs) type specified for each XTCE type ...
    // Supplied value must be within the ValidRange specified for the
    // type" (XTCE 1.3 schema, line 1364). (XTCE 1.3 schema, line 1364)
    let text = mission(FORMS, "");
    let doc = Document::from_bytes(text.as_bytes()).unwrap();
    let mut c = Compiler::new(vec![&doc.root], false).unwrap();
    c.resolve = Resolutions::parse(["all:tcsxtce-0"]).unwrap();
    // Reads a value of a type as a comparison would.
    let mut value = |t: &str, v: &str, raw: bool| {
        let key = vec!["Sat".to_string(), t.to_string()];
        let vt = c.vtype(&key, TypeTable::Param).unwrap();
        let vx = ValueRules {
            leap: &c.leap,
            resolve: &c.resolve,
            bools: BoolForm::XsBoolean,
        };
        literal(&vt, v, raw, "here", vx)
    };
    let int = |i: i64| Lit::Int(Int::from(i));
    let fine = [
        ("U8", "+07", false, int(7)),
        ("U8", "200", true, int(200)),
        // An enumeration's value is a label (contradictory 10).
        ("E", "ON", false, int(1)),
        ("B", "true", false, Lit::Bool(true)),
        ("B", "0", false, Lit::Bool(false)),
        ("R", "PT5S", false, Lit::Float(5.0)),
        ("R", "PT1M30.5S", false, Lit::Float(90.5)),
        ("R", "-P1D", false, Lit::Float(-86400.0)),
        ("R", "P1Y", false, Lit::Float(31556952.0)),
        ("Unix", "1970-01-01T00:01:00.5Z", false, Lit::Float(60.5)),
        ("Unix", "1970-01-01T01:00:00+01:00", false, Lit::Float(0.0)),
        ("Day", "2019-12-31T00:00:00", false, Lit::Float(-86400.0)),
        // Seconds of TAI from 1958, of GPS from 1980-01-06T00:00:00 UTC,
        // and of TT from 2000-01-01T12:00:00 TT, across the leap seconds
        // between (undefined 15).
        (
            "Tai",
            "1972-01-01T00:00:00Z",
            false,
            Lit::Float(441763210.0),
        ),
        ("Gps", "1980-01-06T00:00:00Z", false, Lit::Float(0.0)),
        ("Gps", "1980-01-06T01:00:00+01:00", false, Lit::Float(0.0)),
        (
            "Gps",
            "2017-01-01T00:00:00Z",
            false,
            Lit::Float(1167264018.0),
        ),
        ("J2000", "2000-01-01T11:58:55.816Z", false, Lit::Float(0.0)),
        (
            "J2000",
            "2025-01-01T00:00:00Z",
            false,
            Lit::Float(788961669.184),
        ),
    ];
    for (t, v, raw, want) in fine {
        match value(t, v, raw) {
            Ok(got) => assert_eq!(got, want, "{t} {v}"),
            Err(e) => panic!("{t} {v}: {e}"),
        }
    }
    // A comparison's boolean is an xs:boolean, not one of the type's
    // strings (ambiguous 8).
    let why = value("B", "True", false).unwrap_err().to_string();
    assert!(why.contains("is no xs:boolean"), "{why}");
    let bad = [
        // XTCE 1.3's integers are base 10 (contradictory 46): the forms
        // of a FixedIntegerValueType are invalid, as
        // prefixed_integers_are_invalid_in_xtce_1_3 checks, and text that
        // is neither isn't an integer at all.
        (
            "E",
            "0x1",
            false,
            "names no label of enumerated type /Sat/E",
        ),
        ("U8", "-0x07", false, "does not fit int type /Sat/U8"),
        ("U8", "0x", false, "does not fit int type /Sat/U8"),
        ("U8", "0o8", false, "does not fit int type /Sat/U8"),
        ("U8", "0b12", false, "does not fit int type /Sat/U8"),
        ("U8", "1_0", false, "does not fit int type /Sat/U8"),
        // A time is an xs:duration or an xs:dateTime, never a number.
        ("R", "2.5", false, "does not fit float type /Sat/R"),
        (
            "U8",
            "200",
            false,
            "is outside the ValidRange of type /Sat/U8",
        ),
        (
            "U8",
            "300",
            false,
            "is outside what the encoding of type /Sat/U8 holds",
        ),
        ("U8", "256", true, "is outside what the encoding"),
        ("E", "5", false, "names no label of enumerated type /Sat/E"),
        ("E", "1", false, "names no label of enumerated type /Sat/E"),
        (
            "E",
            "0xG",
            false,
            "names no label of enumerated type /Sat/E",
        ),
        ("R", "PT", false, "does not fit float type /Sat/R"),
        (
            "R",
            "2020-01-01T00:00:00Z",
            false,
            "does not fit float type",
        ),
        (
            "Day",
            "2019-02-29T00:00:00",
            false,
            "does not fit float type",
        ),
        (
            "Tai",
            "2020-01-01T00:00:00",
            false,
            "is a date and time without a time zone, which a time counted \
             from epoch TAI needs",
        ),
        (
            "Gps",
            "1971-12-31T23:59:59Z",
            false,
            "is a date and time before 1972-01-01, when UTC took its \
             present form",
        ),
        (
            "J2000",
            "2027-06-28T00:00:00Z",
            false,
            "is a date and time on or after 2027-06-28, when the \
             leap-second table expires",
        ),
        ("Unix", "PT5S", false, "does not fit float type"),
    ];
    // A date and time without a zone, for a TAI epoch, is refused by
    // default, naming time-zone:utc, which reads it as UTC.
    match value("Tai", "2020-01-01T00:00:00", false) {
        Ok(got) => panic!("gave {got:?}"),
        Err(e) => assert!(
            e.render(Spelling::CommandLine)
                .contains("--resolve-open time-zone:reject")
                && e.render(Spelling::CommandLine)
                    .contains("its other resolutions, utc, epoch-scale"),
            "{e}"
        ),
    }
    for (t, v, raw, why) in bad {
        let want = format!("here: value '{v}' {why}");
        match value(t, v, raw) {
            Ok(got) => panic!("{t} {v}: gave {got:?}"),
            Err(e) => assert!(
                e.render(Spelling::CommandLine).contains(&want),
                "{t} {v}: {e} does not say {want:?}"
            ),
        }
    }
}

#[test]
fn times_too_large_say_so() {
    // tcs-xtce holds a time's whole seconds below 2^63, a limitation of
    // its own; a duration or date and time past that is refused as too
    // large, naming the limit, not as a value that doesn't fit its type.
    // A duration's seconds count too: a long run of them once read as an
    // infinity.
    let text = mission(FORMS, "");
    let doc = Document::from_bytes(text.as_bytes()).unwrap();
    let mut c = Compiler::new(vec![&doc.root], false).unwrap();
    c.resolve = Resolutions::parse(["all:tcsxtce-0"]).unwrap();
    let mut value = |t: &str, v: &str| {
        let key = vec!["Sat".to_string(), t.to_string()];
        let vt = c.vtype(&key, TypeTable::Param).unwrap();
        let vx = ValueRules {
            leap: &c.leap,
            resolve: &c.resolve,
            bools: BoolForm::XsBoolean,
        };
        literal(&vt, v, false, "here", vx)
    };
    let most = "PT9223372036854775807S";
    assert_eq!(value("R", most).unwrap(), Lit::Float(9223372036854775807.0));
    let nines = format!("PT{}S", "9".repeat(400));
    let big = [
        (
            "R",
            "PT9223372036854775808S".to_string(),
            "a duration of 9223372036854775808 seconds",
        ),
        (
            "R",
            "-PT9223372036854775808.5S".to_string(),
            "a duration of -9223372036854775808 seconds",
        ),
        (
            "R",
            "P100000000000000000000000Y".to_string(),
            "a duration of 3155695200000000000000000000000 seconds",
        ),
        (
            "R",
            "P292277024627Y".to_string(),
            "a duration of 9223372036857056904 seconds",
        ),
        ("R", nines.clone(), "a duration of 999"),
        (
            "Unix",
            "300000000000-01-01T00:00:00Z".to_string(),
            "a date and time 9467085537832780800 seconds from the epoch \
             of type /Sat/Unix",
        ),
        (
            "Unix",
            format!("-{}-01-01T00:00:00Z", "1".repeat(31)),
            "a date and time whose year has more than 30 digits",
        ),
    ];
    for (t, v, found) in big {
        let want = format!("here: value '{v}' is {found}");
        let limit = "which is too large: tcs-xtce takes a time's value only \
                     within 9223372036854775807 seconds (2^63 - 1, about 292 \
                     billion years) of zero or of its epoch, a limitation of \
                     its own; write ";
        match value(t, &v) {
            Ok(got) => panic!("{v}: gave {got:?}"),
            Err(e) => assert!(
                e.render(Spelling::CommandLine).starts_with(&want)
                    && e.render(Spelling::CommandLine).contains(limit),
                "{v}: {e} does not say {want:?} and {limit:?}"
            ),
        }
    }
}

#[test]
fn prefixed_integers_are_invalid_in_xtce_1_3() {
    // Contradictory 46: XTCE 1.3 says an integer "is base 10 form", so
    // a 0x, 0o or 0b prefix, which XTCE 1.2 allowed, is invalid in an
    // XTCE 1.3 document, as a value or a raw value, under every reading:
    // all:tcsxtce-0 reads it no more than the defaults do. The message
    // gives the value in base 10.
    let text = mission(FORMS, "");
    let doc = Document::from_bytes(text.as_bytes()).unwrap();
    for flags in ["all:tcsxtce-0", "integer-prefix-12:reject"] {
        let mut c = Compiler::new(vec![&doc.root], false).unwrap();
        c.resolve = Resolutions::parse(["all:tcsxtce-0", flags]).unwrap();
        let mut value = |t: &str, v: &str, raw: bool| {
            let key = vec!["Sat".to_string(), t.to_string()];
            let vt = c.vtype(&key, TypeTable::Param).unwrap();
            let vx = ValueRules {
                leap: &c.leap,
                resolve: &c.resolve,
                bools: BoolForm::XsBoolean,
            };
            literal(&vt, v, raw, "here", vx)
        };
        for (v, raw, base, ten) in [
            ("0x07", false, "hexadecimal", "7"),
            ("0XaB", true, "hexadecimal", "171"),
            ("0o17", false, "octal", "15"),
            ("0B101", false, "binary", "5"),
        ] {
            let Err(e) = value("U8", v, raw) else {
                panic!("{flags} {v}: read");
            };
            assert_eq!(e.class(), "Invalid", "{flags} {v}: {e}");
            let got = e.render(Spelling::CommandLine);
            let want = format!(
                "here: integer '{v}' has a {} prefix, which makes it {base}",
                &v[..2]
            );
            assert!(got.contains(&want), "{flags} {v}: {got}");
            assert!(got.contains("\"is base 10 form\""), "{got}");
            assert!(got.contains(&format!("as {ten}")), "{got}");
            assert!(!got.contains("--resolve-open"), "{got}");
        }
        // An enumeration's value is a label (contradictory 10), and 0x1
        // is none.
        let got = value("E", "0x1", false).unwrap_err();
        assert!(got.message().contains("names no label"), "{got}");
        // Base 10, and text that isn't an integer at all, are read alike.
        assert_eq!(value("U8", "+07", false), Ok(Lit::Int(Int::from(7))));
        assert!(value("U8", "0o8", false)
            .unwrap_err()
            .message()
            .contains("does not fit int type"));
    }
    // The issue integer-prefix that read it is gone.
    let got = Resolutions::parse(["integer-prefix:prefixed"]).unwrap_err();
    let got = got.render(Spelling::CommandLine);
    assert!(got.contains("no issue 'integer-prefix'"), "{got}");
}

/// A mission with an integer type U8, an aggregate type Ag of one member
/// M of U8, parameters X of Ag and Y of U8 in packet P, and a command C of
/// an argument A of an integer type A8, with an initialValue where `at`
/// says.
///
/// # Arguments
///
/// * `at`    - Where the initialValue is: `type` (both integer types),
///             `member` (M), `parameter` (Y, a parameter of U8, after X in
///             P) or `argument` (A).
/// * `value` - The initialValue.
///
/// # Returns
///
/// The document.
fn initial_at(at: &str, value: &str) -> String {
    let iv = |here: &str| {
        if here == at {
            format!(r#" initialValue="{value}""#)
        } else {
            String::new()
        }
    };
    let (t, m, p, a) =
        (iv("type"), iv("member"), iv("parameter"), iv("argument"));
    mission(
        &format!(
            r#"<ParameterTypeSet><IntegerParameterType name="U8"
                signed="false"{t}><IntegerDataEncoding sizeInBits="8"/>
              </IntegerParameterType><AggregateParameterType name="Ag">
              <MemberList><Member name="M" typeRef="U8"{m}/></MemberList>
              </AggregateParameterType></ParameterTypeSet><ParameterSet>
              <Parameter name="X" parameterTypeRef="Ag"/>
              <Parameter name="Y" parameterTypeRef="U8"{p}/></ParameterSet>
              <ContainerSet><SequenceContainer name="P"><EntryList>
              <ParameterRefEntry parameterRef="X"/>
              <ParameterRefEntry parameterRef="Y"/></EntryList>
              </SequenceContainer></ContainerSet>"#
        ),
        &format!(
            r#"<ArgumentTypeSet><IntegerArgumentType name="A8"
                signed="false"{t}><IntegerDataEncoding sizeInBits="8"/>
              </IntegerArgumentType></ArgumentTypeSet><MetaCommandSet>
              <MetaCommand name="C"><ArgumentList><Argument name="A"
                argumentTypeRef="A8"{a}/></ArgumentList><CommandContainer
                name="CC"><EntryList><ArgumentRefEntry argumentRef="A"/>
              </EntryList></CommandContainer></MetaCommand>
              </MetaCommandSet>"#
        ),
    )
}

#[test]
fn prefixed_initial_values_are_invalid_in_xtce_1_3() {
    // Contradictory 46: a parameter's, an argument's and a member's
    // initialValue, xs:string in XTCE 1.3, are "base 10 form", as a
    // comparison's value is, so a prefix is invalid there under every
    // reading; an integer type's own is an xs:long, which the reader
    // refuses first.
    for at in ["member", "parameter", "argument"] {
        let text = initial_at(at, "0x1F");
        for flags in ["all:tcsxtce-0", "all:tcsxtce-0,integer-prefix-12:reject"]
        {
            let e =
                xtce::try_compile_with(&[&text], &Options::resolving(flags))
                    .unwrap_err();
            assert_eq!(e.class(), "Invalid", "{at} {flags}: {e}");
            let got = e.render(Spelling::CommandLine);
            assert!(
                got.contains("integer '0x1F' has a 0x prefix"),
                "{at}: {got}"
            );
            assert!(got.contains("as 31"), "{at}: {got}");
        }
    }
    // The reader refuses it before any reading applies.
    let text = initial_at("type", "0x1F");
    let got = Document::from_bytes(text.as_bytes()).unwrap_err();
    assert!(
        got.to_string()
            .contains("\"0x1F\" is not an integer in XML Schema"),
        "{got}"
    );
    assert_eq!(xtce::resolved(&initial_at("type", "31"), ""), Ok(()));
}

/// Compiles a container P whose second entry, B, has a location.
///
/// # Arguments
///
/// * `reference` - The location's referenceLocation.
/// * `off`       - Its FixedValue.
///
/// # Returns
///
/// The warnings.
fn located(reference: &str, off: i64) -> Vec<String> {
    compile(&mission(
        &format!(
            r#"
            <ParameterTypeSet><IntegerParameterType name="U8"
              signed="false"><IntegerDataEncoding sizeInBits="8"/>
            </IntegerParameterType></ParameterTypeSet>
            <ParameterSet><Parameter name="A" parameterTypeRef="U8"/>
              <Parameter name="B" parameterTypeRef="U8"/></ParameterSet>
            <ContainerSet><SequenceContainer name="P"><EntryList>
              <ParameterRefEntry parameterRef="A"/>
              <ParameterRefEntry parameterRef="B">
                <LocationInContainerInBits referenceLocation="{reference}">
                  <FixedValue>{off}</FixedValue>
                </LocationInContainerInBits></ParameterRefEntry>
            </EntryList></SequenceContainer></ContainerSet>"#
        ),
        "",
    ))
    .warnings
}

#[test]
fn negative_locations_draw_a_warning() {
    // XTCE: negative containerStart and containerEnd locations "should be
    // flagged as likely errors"; a negative previousEntry one is an
    // overlap, which it allows.
    assert_eq!(
        located("containerStart", -8),
        ["container /Sat/P: an entry located -8 bits from its \
             containerStart, before the container, which XTCE says is \
             likely an error"]
    );
    assert_eq!(located("containerStart", 8), Vec::<String>::new());
    assert_eq!(located("previousEntry", -4), Vec::<String>::new());
}

/// Builds a command Go with one argument A of a type T.
///
/// # Arguments
///
/// * `atype` - The XML of the argument type T.
/// * `arg`   - The argument's extra attributes.
///
/// # Returns
///
/// The XTCE document.
fn go(atype: &str, arg: &str) -> String {
    mission(
        "",
        &(format!("<ArgumentTypeSet>{atype}</ArgumentTypeSet>")
            + "<MetaCommandSet>"
            + &command(
                "Go",
                &format!(r#"<Argument name="A" argumentTypeRef="T"{arg}/>"#),
                r#"<ArgumentRefEntry argumentRef="A"/>"#,
            )
            + "</MetaCommandSet>"),
    )
}

/// Gives the initial value of Go's argument A, as [`go`] builds it.
///
/// # Arguments
///
/// * `atype` - The XML of the argument type T.
/// * `arg`   - The argument's extra attributes.
///
/// # Returns
///
/// The initial value, if it has one.
fn initial(atype: &str, arg: &str) -> Option<Lit> {
    let m = compile(&go(atype, arg));
    assert_eq!(m.nodes.len(), 1);
    let n = m.nodes[0].get(&m.recs);
    n.fields[0].1.get(&m.recs).initial.clone()
}

/// An 8-bit unsigned argument type T, its attributes after `{}`.
const U8_T: &str = r#"<IntegerArgumentType name="T" signed="false"{}>
    <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>"#;

/// A 32-bit string argument type T, its attributes after `{}`.
const STRING_T: &str = r#"<StringArgumentType name="T"{}><StringDataEncoding>
    <SizeInBits><Fixed><FixedValue>32</FixedValue></Fixed>
    <TerminationChar>00</TerminationChar></SizeInBits>
    </StringDataEncoding></StringArgumentType>"#;

/// A 16-bit binary argument type T, its attributes after `{}`.
const BINARY_T: &str = r#"<BinaryArgumentType name="T"{}><BinaryDataEncoding>
    <SizeInBits><FixedValue>16</FixedValue></SizeInBits>
    </BinaryDataEncoding></BinaryArgumentType>"#;

/// Gives an argument type with attributes.
///
/// # Arguments
///
/// * `form`  - The type, with `{}` where its attributes go.
/// * `attrs` - The attributes, with a space before.
///
/// # Returns
///
/// The type's XML.
fn with(form: &str, attrs: &str) -> String {
    form.replace("{}", attrs)
}

#[test]
fn initial_values() {
    // XTCE's initialValue is the value a field starts with: the
    // parameter's or argument's own, else its type's.
    let five = with(U8_T, r#" initialValue="5""#);
    assert_eq!(initial(&five, ""), Some(Lit::Int(Int::from(5))));
    assert_eq!(
        initial(&five, r#" initialValue="6""#),
        Some(Lit::Int(Int::from(6)))
    );
    assert_eq!(initial(&with(U8_T, ""), ""), None);
    assert_eq!(
        initial(&with(STRING_T, r#" initialValue="a\tb""#), ""),
        Some(Lit::Str("a\tb".into()))
    );
    // "Extra bits are truncated from the MSB (leftmost)" (XTCE 1.3 schema,
    // line 3351).
    assert_eq!(
        initial(&with(BINARY_T, r#" initialValue="ABCDEF""#), ""),
        Some(Lit::Bytes(vec![0xcd, 0xef]))
    );
    // A shorter value is padded with zeros at the front, which leave its
    // number unchanged, as the same annotation aligns it (incomplete 2).
    let short = go(&with(BINARY_T, r#" initialValue="0A""#), "");
    let m = compile_with(&[&short], &Options::current(""));
    assert_eq!(
        m.nodes[0].get(&m.recs).fields[0].1.get(&m.recs).initial,
        Some(Lit::Bytes(vec![0x00, 0x0a]))
    );
    // Not whole bytes: right-aligned, truncated to the field's 12 bits.
    let bits12 = BINARY_T.replace(">16<", ">12<");
    assert_eq!(
        initial(&with(&bits12, r#" initialValue="ABCDEF""#), ""),
        Some(Lit::Bytes(vec![0x0d, 0xef]))
    );
    for (atype, arg, why) in [
        (
            with(U8_T, r#" initialValue="300""#),
            "",
            "type /Sat/T's initialValue: value '300' is outside what the \
             encoding",
        ),
        (
            with(U8_T, ""),
            r#" initialValue="-0x5""#,
            "argument /Sat/Go#A's initialValue: value '-0x5' does not fit",
        ),
        (
            with(STRING_T, r#" initialValue="abcde""#),
            "",
            "value 'abcde' does not fit the field of type /Sat/T",
        ),
    ] {
        wrong(&go(&atype, arg), why, why);
    }
    let why = r"has an escape, \x, that tcs-xtce doesn't read";
    refused(
        &go(&with(STRING_T, r#" initialValue="a\x41""#), ""),
        why,
        why,
    );
}

#[test]
fn duplicate_names_are_refused() {
    // XTCE's xs:keys on SpaceSystem: names are unique in a SpaceSystem,
    // across its TelemetryMetaData and CommandMetaData. The check against
    // the schema refuses a name given twice, as the document is read.
    let i8 = r#"<IntegerDataEncoding sizeInBits="8"/>"#;
    let ptype = format!(r#"<IntegerParameterType name="T">{i8}"#)
        + "</IntegerParameterType>";
    let atype = format!(r#"<IntegerArgumentType name="T">{i8}"#)
        + "</IntegerArgumentType>";
    let param = r#"<Parameter name="X" parameterTypeRef="T"/>"#;
    let tm = r#"<SequenceContainer name="P"><EntryList><ParameterRefEntry
        parameterRef="X"/></EntryList></SequenceContainer>"#;
    let tc = r#"<CommandContainer name="P"><EntryList/></CommandContainer>"#;
    let base = format!(
        "<ParameterTypeSet>{ptype}</ParameterTypeSet>\
         <ParameterSet>{param}</ParameterSet><ContainerSet>{tm}\
         </ContainerSet>"
    );
    let atypes = format!("<ArgumentTypeSet>{atype}</ArgumentTypeSet>");
    let two_args = r#"<Argument name="A" argumentTypeRef="T"/>"#.repeat(2);
    for (text, why) in [
        (
            mission(
                &base,
                &format!("<ParameterTypeSet>{ptype}</ParameterTypeSet>"),
            ),
            "is identified by 'T', as an earlier one is",
        ),
        (
            mission(&base, &format!("<ParameterSet>{param}</ParameterSet>")),
            "is identified by 'X', as an earlier one is",
        ),
        (
            mission(&base.replace(tm, &tm.repeat(2)), ""),
            "is identified by 'P', as an earlier one is",
        ),
        (
            mission(
                &base,
                &format!("<CommandContainerSet>{tc}</CommandContainerSet>"),
            ),
            "is identified by 'P', as an earlier one is",
        ),
        (
            mission(
                "",
                &format!("<ArgumentTypeSet>{atype}{atype}</ArgumentTypeSet>"),
            ),
            "is identified by 'T', as an earlier one is",
        ),
        (
            mission(
                "",
                &(atypes.clone()
                    + "<MetaCommandSet>"
                    + &command("Go", "", "")
                    + &command("Go", "", "")
                    + "</MetaCommandSet>"),
            ),
            "is identified by 'Go', as an earlier one is",
        ),
        (
            mission(
                "",
                &(atypes.clone()
                    + "<MetaCommandSet>"
                    + &command("Go", &two_args, "")
                    + "</MetaCommandSet>"),
            ),
            "is identified by 'A', as an earlier one is",
        ),
    ] {
        wrong(&text, why, why);
    }
    // A parameter type and an argument type may share a name, as may two
    // definitions in different SpaceSystems (TypeTests).
    compile(&mission(&base, &atypes));
}

#[test]
fn issues_in_what_nothing_uses_are_refused() {
    let u8 = "<IntegerParameterType name='U8' signed='false'>\
              <IntegerDataEncoding sizeInBits='8'/></IntegerParameterType>";
    // A type no parameter has, with two labels of one value.
    let dup = "<EnumeratedParameterType name='E'><IntegerDataEncoding \
               sizeInBits='8'/><EnumerationList>\
               <Enumeration value='1' label='A'/>\
               <Enumeration value='1' label='B'/>\
               </EnumerationList></EnumeratedParameterType>";
    wrong(
        &one_param(&format!("{u8}{dup}"), "U8"),
        "values cannot be duplicated",
        "an unused type",
    );
    // A parameter no container holds, of a type that doesn't exist.
    let text = one_param(u8, "U8").replace(
        "</ParameterSet>",
        "<Parameter name='Y' parameterTypeRef='Nope'/></ParameterSet>",
    );
    wrong(
        &text,
        "unresolved parameter type reference 'Nope'",
        "a param",
    );
    // An algorithm no packet triggers, whose output names nothing.
    let text = one_param(u8, "U8").replace(
        "</ContainerSet>",
        "</ContainerSet><AlgorithmSet><MathAlgorithm name='M'>\
         <MathOperation outputParameterRef='Nope'>\
         <ValueOperand>1</ValueOperand><TriggerSet>\
         <OnPeriodicRateTrigger fireRateInSeconds='1'/>\
         </TriggerSet></MathOperation>\
         </MathAlgorithm></AlgorithmSet>",
    );
    // No validation rule requires the parameter it names to exist:
    // unsupported, and under --skip-unsupported listed with what is
    // skipped.
    let got = unsupported(&text);
    assert!(
        got.contains("unresolved parameter reference 'Nope'"),
        "{got}"
    );
    let m = compile_skipping(&text);
    assert!(
        m.skipped.iter().any(|s| s.contains("reference 'Nope'")),
        "{:?}",
        m.skipped
    );
    // What tcs-xtce refuses in a type, a 1-bit signed integer that the
    // readings of undefined 21 hold differently, is refused in an unused
    // type too, as in a used one.
    let wide = one_param(
        &format!(
            "{u8}<IntegerParameterType name='Wide' signed='true'>\
             <IntegerDataEncoding sizeInBits='1' \
             encoding='twosComplement'/></IntegerParameterType>"
        ),
        "U8",
    );
    let got = unsupported(&wide);
    assert!(got.contains("type /Sat/Wide: a 1-bit"), "{got}");
    // --skip-unsupported leaves it out, listing it with what it skipped.
    let m = compile_skipping(&wide);
    assert!(
        m.skipped.iter().any(|s| s.contains("/Sat/Wide")),
        "{:?}",
        m.skipped
    );
}

#[test]
fn integers_of_no_bits_are_issues() {
    let zero = "<IntegerParameterType name='Z' signed='false'>\
                <IntegerDataEncoding sizeInBits='0'/></IntegerParameterType>";
    // The schema's sizeInBits is at least 1, as the check against it,
    // first, says.
    wrong(&one_param(zero, "Z"), "is 0, less than 1", "an encoding");
    let cal = "<IntegerParameterType name='Z' signed='false' \
               sizeInBits='0'><IntegerDataEncoding sizeInBits='8'>\
               <DefaultCalibrator><PolynomialCalibrator>\
               <Term coefficient='2' exponent='1'/>\
               </PolynomialCalibrator></DefaultCalibrator>\
               </IntegerDataEncoding></IntegerParameterType>";
    wrong(
        &one_param(cal, "Z"),
        "is 0, less than 1",
        "a calibrated type",
    );
}

/// Makes a leap-seconds.list in the published form, with its hash.
///
/// # Arguments
///
/// * `expires` - When it expires, in seconds since 1900.
/// * `changes` - Each leap second: seconds since 1900 and TAI - UTC.
///
/// # Returns
///
/// The file's text.
fn leap_list(expires: u64, changes: &[(u64, u32)]) -> String {
    use sha1::{Digest, Sha1};
    let mut hashed = format!("3992312697{expires}");
    let mut text = format!("#$\t3992312697\n#@\t{expires}\n");
    for (t, o) in changes {
        hashed += &format!("{t}{o}");
        text += &format!("{t}\t{o}\t# a change\n");
    }
    let d = Sha1::digest(hashed.as_bytes());
    let words: Vec<String> = d
        .chunks(4)
        .map(|c| {
            format!("{:08x}", u32::from_be_bytes([c[0], c[1], c[2], c[3]]))
        })
        .collect();
    text + &format!("#h\t{}\n", words.join(" "))
}

/// A parameter T of a TAI time, whose initialValue is `initial`, in a
/// packet P.
///
/// # Arguments
///
/// * `initial` - T's initialValue.
///
/// # Returns
///
/// The XTCE document.
fn tai_initial(initial: &str) -> String {
    mission(
        &format!(
            r#"<ParameterTypeSet>
              <AbsoluteTimeParameterType name="Tai"><Encoding>
                <FloatDataEncoding sizeInBits="64"/>
              </Encoding><ReferenceTime><Epoch>TAI</Epoch></ReferenceTime>
              </AbsoluteTimeParameterType></ParameterTypeSet>
            <ParameterSet><Parameter name="T" parameterTypeRef="Tai"
              initialValue="{initial}"/></ParameterSet>
            <ContainerSet><SequenceContainer name="P"><EntryList>
              <ParameterRefEntry parameterRef="T"/>
            </EntryList></SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

/// Compiles a document with a leap-seconds.list.
///
/// # Arguments
///
/// * `text` - The document.
/// * `list` - The list's text.
///
/// # Returns
///
/// The mission.
///
/// # Errors
///
/// What the parser says is wrong with the document.
///
/// # Panics
///
/// If the list isn't a usable leap-seconds.list.
fn with_leap(
    text: &str,
    list: &str,
) -> Result<Mission, tcsxtce_parse::model::Error> {
    let doc = Document::from_bytes(text.as_bytes()).unwrap();
    let mut c = Compiler::new(vec![&doc.root], false).unwrap();
    c.leap = LeapTable::from_list(list).expect("a good list");
    c.compile()
}

/// Gives T's initial value in a compiled mission.
///
/// # Arguments
///
/// * `m` - The mission.
///
/// # Returns
///
/// The value.
fn t_initial(m: &Mission) -> Lit {
    let p = node(m, "P");
    let Some(Item::Value(v)) = p.items.first() else {
        panic!("P doesn't start with a Value")
    };
    v.local
        .get(&m.recs)
        .initial
        .clone()
        .expect("an initial value")
}

#[test]
fn a_newer_leap_seconds_list() {
    // A list expiring 2030-01-01, with a leap second invented for
    // 2028-01-01, gives a time the built-in table can't.
    let list = leap_list(
        4_102_444_800,
        &[
            (2_272_060_800, 10),
            (3_692_217_600, 37),
            (4_039_286_400, 38),
        ],
    );
    let text = tai_initial("2029-01-01T00:00:00Z");
    let why = unsupported(&text);
    assert!(why.contains("when the leap-second table expires"), "{why}");
    let m = with_leap(&text, &list).unwrap();
    assert_eq!(t_initial(&m), Lit::Float(2240611238.0));
    assert!(m.warnings.is_empty(), "{:?}", m.warnings);
}

#[test]
fn an_expired_leap_seconds_list_is_warned_of() {
    // A list that expired on 1990-01-01 still converts times before
    // then, with a warning that it may miss a newer leap second.
    let list =
        leap_list(2_840_140_800, &[(2_272_060_800, 10), (2_698_012_800, 23)]);
    let m = with_leap(&tai_initial("1986-01-01T00:00:00Z"), &list).unwrap();
    assert_eq!(t_initial(&m), Lit::Float(883612823.0));
    let said = |spelling| {
        m.warnings
            .iter()
            .map(|w| tcsxtce_parse::setting::render(w, spelling))
            .collect::<Vec<_>>()
    };
    let text = "the leap-second table expired on 1990-01-01, so a leap \
                second announced since may be missing from the times \
                converted with it; give a newer leap-seconds.list, from the \
                IERS, NIST or IANA, with ";
    // The warning names the setting that gives a newer list in each front
    // end's terms.
    assert_eq!(
        said(tcsxtce_parse::setting::Spelling::CommandLine),
        [format!("{text}--leap-seconds")]
    );
    assert_eq!(
        said(tcsxtce_parse::setting::Spelling::Library),
        [format!("{text}Options::leap_seconds")]
    );
    // Unused, it isn't.
    let m = with_leap(
        &tai_initial("PT0S").replace(r#" initialValue="PT0S""#, ""),
        &list,
    )
    .unwrap();
    assert!(m.warnings.is_empty(), "{:?}", m.warnings);
}

/// A relative time type whose initial value is a duration.
///
/// # Arguments
///
/// * `d` - The duration.
///
/// # Returns
///
/// The document.
fn relative_initial(d: &str) -> String {
    xtce::typed(
        &format!(
            r#"<RelativeTimeParameterType name="R" initialValue="{d}">
            <Encoding units="seconds"><FloatDataEncoding sizeInBits="64"/>
            </Encoding></RelativeTimeParameterType>"#
        ),
        "R",
    )
}

#[test]
fn duration_seconds_too_large_for_a_double_are_refused() {
    // An xs:duration's seconds are an xs:decimal, which is exact and has
    // no infinity; written with 400 digits they are beyond any double,
    // and were read as an infinity. They are past tcs-xtce's limit on a
    // time, 2^63 seconds, too, which refused them before libxml2 checked
    // documents.
    let big = format!("1{}", "0".repeat(400));
    for secs in [big.clone(), format!("{big}.5"), format!("{big}.")] {
        // libxml2 holds a duration's seconds in a double, and refuses one
        // beyond it as the document is checked against the schema, first.
        for d in [format!("PT{secs}S"), format!("-PT{secs}S")] {
            let why = invalid(&relative_initial(&d));
            assert!(
                why.contains(&format!(
                    "is \"{d}\", a duration too long for libxml2"
                )) && why.contains("tcs-xtce takes only times below 2^63"),
                "{why}"
            );
        }
    }
    // Ordinary seconds still read, the most the limit allows among them.
    for (d, want) in [
        ("PT1.5S", 1.5),
        ("PT.25S", 0.25),
        ("PT5.S", 5.0),
        ("-PT1M2.5S", -62.5),
        ("PT9223372036854775807.5S", 9223372036854775807.5),
    ] {
        let m = compile(&relative_initial(d));
        assert_eq!(field_vt(&m, 0).initial, Some(Lit::Float(want)), "{d}");
    }
}

#[test]
fn a_long_fraction_of_a_second_reads() {
    // A time's fraction of a second is less than one however many digits
    // it has, so it is never too large for a double.
    let long = format!(".5{}1", "0".repeat(400));
    let m = compile(&tai_initial(&format!("2020-01-01T00:00:00{long}Z")));
    let short = compile(&tai_initial("2020-01-01T00:00:00.5Z"));
    assert_eq!(t_initial(&m), t_initial(&short));
    let d = format!("PT0{long}S");
    let m = compile(&relative_initial(&d));
    assert_eq!(field_vt(&m, 0).initial, Some(Lit::Float(0.5)));
}

#[test]
fn the_published_list_is_the_built_in_table() {
    // tests/leap-seconds.list is the IERS's, as published through
    // Bulletin C; the table built in must be the same.
    let path =
        concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/leap-seconds.list");
    let text = std::fs::read_to_string(path).expect("the published list");
    let read = LeapTable::from_list(&text).expect("a good list");
    assert_eq!(read.table(), tcsccsds::utc::LEAP_SECONDS);
}

#[test]
fn more_than_one_string_size_is_refused_on_request() {
    // The schema lets a size tag win over a terminator; the Element
    // Description calls more than one an error (contradictory 7).
    // string-sizes:reject refuses. In XTCE 1.3 a Variable string's
    // DynamicValue is its allocation, and the terminator ends it within
    // that: the schema says so, and nothing is refused.
    let fixed = one_param(
        "<StringParameterType name='T'><StringDataEncoding>\
         <SizeInBits><Fixed><FixedValue>32</FixedValue></Fixed>\
         <TerminationChar>00</TerminationChar><LeadingSize/>\
         </SizeInBits></StringDataEncoding></StringParameterType>",
        "T",
    );
    let refuse = Options::resolving("string-sizes:reject");
    compile(&fixed);
    let got = try_compile_with(&[&fixed], &refuse)
        .unwrap_err()
        .render(Spelling::CommandLine);
    assert!(
        got.contains("both a LeadingSize and a TerminationChar"),
        "{got}"
    );
    assert_default_rejects(&fixed, "string-sizes");
    let variable = one_param(
        "<StringParameterType name='T'><StringDataEncoding>\
         <Variable maxSizeInBits='64'><DynamicValue>\
         <ParameterInstanceRef parameterRef='X'/></DynamicValue>\
         <TerminationChar>00</TerminationChar></Variable>\
         </StringDataEncoding></StringParameterType>",
        "T",
    );
    // The mission is refused for another reason, its X being no entry of
    // its container, which is reached only once the string's sizes are
    // taken.
    let got = try_compile_with(&[&variable], &refuse)
        .unwrap_err()
        .render(Spelling::CommandLine);
    assert!(!got.contains("string-sizes"), "{got}");
    assert!(got.contains("not decoded before it"), "{got}");
}

#[test]
fn an_enumerations_value_is_a_label() {
    // The schema gives a label; one of the Element Description's
    // examples a value (contradictory 10). Label "1" has value 5.
    let text = mission(
        r#"<ParameterTypeSet><EnumeratedParameterType name="E">
        <IntegerDataEncoding sizeInBits="8"/><EnumerationList>
        <Enumeration value="5" label="1"/>
        <Enumeration value="1" label="ON"/></EnumerationList>
        </EnumeratedParameterType></ParameterTypeSet>"#,
        "",
    );
    let doc = Document::from_bytes(text.as_bytes()).unwrap();
    let mut c = Compiler::new(vec![&doc.root], false).unwrap();
    c.resolve = Resolutions::parse(["unlisted-enum:runtime-error"]).unwrap();
    let key = vec!["Sat".to_string(), "E".to_string()];
    let vt = c.vtype(&key, TypeTable::Param).unwrap();
    let read = |v: &str| {
        let resolve = Resolutions::parse(std::iter::empty::<&str>()).unwrap();
        let vx = ValueRules {
            leap: &c.leap,
            resolve: &resolve,
            bools: BoolForm::XsBoolean,
        };
        literal(&vt, v, false, "here", vx)
            .map_err(|e| e.render(Spelling::CommandLine))
    };
    let int = |i: i64| Ok(Lit::Int(Int::from(i)));
    // A label, though one that is a number, as the schema says; a value
    // written as a number is refused, by this version's defaults and
    // tcs-xtce 0's alike, though tcs-xtce 0 took it (contradictory 10).
    assert_eq!(read("1"), int(5));
    assert_eq!(read("ON"), int(1));
    let got = read("5").unwrap_err();
    assert!(got.contains("names no label of enumerated type"), "{got}");
    assert!(got.contains("(contradictory 10)"), "{got}");
    // 5 is the value of the label "1": the message says to write it.
    assert!(got.contains("write its label '1'"), "{got}");
}

/// Reads the initialValue of a string argument type of 64 bits, a
/// terminating zero among them.
///
/// # Arguments
///
/// * `value`   - The initialValue, as written in the document.
/// * `charset` - The type's character set, such as UTF-8.
/// * `resolve` - The `--resolve-open` readings, comma-separated, or "".
///
/// # Returns
///
/// The value read.
///
/// # Errors
///
/// The message of the error reading the document or its value.
fn string_value(
    value: &str,
    charset: &str,
    resolve: &'static str,
) -> Result<Option<Lit>, String> {
    let t = STRING_T
        .replace(
            "<StringDataEncoding>",
            &format!(r#"<StringDataEncoding encoding="{charset}">"#),
        )
        .replace("32<", "64<");
    let text = go(&with(&t, &format!(r#" initialValue="{value}""#)), "");
    let opts = if resolve.is_empty() {
        Options::default()
    } else {
        Options::resolving(resolve)
    };
    try_compile_with(&[&text], &opts)
        .map(|m| {
            let n = m.nodes[0].get(&m.recs);
            n.fields[0].1.get(&m.recs).initial.clone()
        })
        .map_err(|e| e.render(Spelling::CommandLine))
}

#[test]
fn all_of_cs_escapes_are_read_on_request() {
    // XTCE's "etc." leaves open which escapes a string value may have
    // (undefined 23); string-escapes:full-escapes reads all of C's, an octal or
    // hexadecimal one a code unit of the string's character set.
    let got = |value: &str, charset: &str| {
        string_value(value, charset, "string-escapes:full-escapes")
    };
    let s = |v: &str| Ok(Some(Lit::Str(v.into())));
    // Code units: UTF-8 bytes C3 A9 are é; in ISO-8859-1 each is a
    // character.
    assert_eq!(got(r"\xC3\xA9", "UTF-8"), s("é"));
    assert_eq!(got(r"\303\251", "UTF-8"), s("é"));
    assert_eq!(got(r"\xC3\xA9", "ISO-8859-1"), s("Ã©"));
    assert_eq!(got(r"\101\x42", "UTF-8"), s("AB"));
    assert_eq!(got(r"é\U0001F600", "UTF-8"), s("é😀"));
    // Half a UTF-8 sequence, and a unit too big, are refused.
    let e = got(r"\xC3!", "UTF-8").unwrap_err();
    assert!(e.contains("aren't UTF-8 text"), "{e}");
    let e = got(r"\x141", "UTF-8").unwrap_err();
    assert!(e.contains("isn't one 8-bit UTF-8 code unit"), "{e}");
}

#[test]
fn a_u_escape_is_read_as_cs_universal_character_name() {
    // The Green Book says \u gives a Unicode character in a string's
    // initialValue (undefined 23, contradictory 41); its form is C's
    // universal character name (ISO/IEC 9899:2024, 6.4.3): exactly four
    // hexadecimal digits, of either case, naming any code point but a
    // surrogate. Inside a string literal C allows control characters and
    // the basic character set too. It is read with no option, and under
    // string-escapes:full-escapes the same.
    let s = |v: &str| Ok(Some(Lit::Str(v.into())));
    for resolve in ["", "string-escapes:reject", "string-escapes:full-escapes"]
    {
        let got = |value: &str| string_value(value, "UTF-8", resolve);
        assert_eq!(got(r"\u00e9"), s("é"), "{resolve}");
        assert_eq!(got(r"\u00E9"), s("é"), "{resolve}");
        assert_eq!(got(r"a\u0041\u0024"), s("aA$"), "{resolve}");
        assert_eq!(got(r"\u000a"), s("\n"), "{resolve}");
        // Exactly four digits: a fifth is a character of its own.
        assert_eq!(got(r"\u00e9f"), s("éf"), "{resolve}");
        // Each side of the surrogates, and the last of the 16-bit ones.
        assert_eq!(got(r"\uD7FF"), s("\u{d7ff}"), "{resolve}");
        assert_eq!(got(r"\uE000"), s("\u{e000}"), "{resolve}");
        assert_eq!(got(r"\uFFFF"), s("\u{ffff}"), "{resolve}");
        // With the other escapes read by default.
        assert_eq!(got(r"\t\u00e9\n"), s("\té\n"), "{resolve}");
    }
    // In a character set that has the character.
    assert_eq!(string_value(r"\u00e9", "ISO-8859-1", ""), s("é"));
    assert_eq!(string_value(r"\u00e9", "UTF-16", ""), s("é"));
}

#[test]
fn a_u_escape_c_refuses_is_refused() {
    // Each refusal says what was found and what C allows; one invalid
    // escape a case.
    for resolve in ["", "string-escapes:full-escapes"] {
        let bad = |value: &str, want: &str| {
            let e = string_value(value, "UTF-8", resolve).unwrap_err();
            assert!(e.contains(want), "{value} under {resolve:?}: {e}");
            assert!(e.contains("ISO/IEC 9899:2024, 6.4.3"), "{e}");
        };
        // Too few digits: at the end, before something not a digit, and
        // none at all.
        bad(
            r"\u12",
            concat!(
                r"\u12, with 2 hexadecimal digits at the end of the value, ",
                r"where \u takes exactly four"
            ),
        );
        bad(r"\u12g4", r"\u12, with 2 hexadecimal digits before 'g'");
        bad(r"\u", r"\u, with 0 hexadecimal digits at the end");
        bad(r"\u0", r"\u0, with 1 hexadecimal digit at the end");
        bad(r"\u00 e9", r"\u00, with 2 hexadecimal digits before ' '");
        // A sign isn't a digit, though Rust's number parser takes one.
        bad(r"\u+0e9", r"\u, with 0 hexadecimal digits before '+'");
        // Surrogates, each end of their range.
        bad(r"\uD800", r"\uD800, naming D800, a surrogate code point");
        bad(r"\udfff", r"\udfff, naming DFFF, a surrogate code point");
    }
    // Under reject the message offers \U through full-escapes.
    let e = string_value(r"\uD83D\uDE00", "UTF-8", "").unwrap_err();
    assert!(
        e.contains(
            "--resolve-open string-escapes:full-escapes, its \\U escape"
        ),
        "{e}"
    );
    // A character the string's set can't hold is refused, naming it.
    let e = string_value(r"\u00e9", "US-ASCII", "").unwrap_err();
    assert!(
        e.contains(
            "has a character, 'é' (U+00E9), that type /Sat/T's character \
             set, US-ASCII, can't hold"
        ),
        "{e}"
    );
    // \U is still refused by default, naming the option that reads it.
    let e = string_value(r"\U0001F600", "UTF-8", "").unwrap_err();
    assert!(
        e.contains(
            "has an escape, \\U, that tcs-xtce doesn't read; --resolve-open \
             string-escapes:full-escapes reads"
        ),
        "{e}"
    );
    // So are octal and hexadecimal escapes.
    for value in [r"\101", r"\x41"] {
        let e = string_value(value, "UTF-8", "").unwrap_err();
        assert!(e.contains("that tcs-xtce doesn't read"), "{value}: {e}");
    }
}

#[test]
fn a_big_u_escape_is_read_as_cs_universal_character_name() {
    // Under string-escapes:full-escapes, \U takes exactly eight
    // hexadecimal digits naming a code point up to 10FFFF but a surrogate
    // (ISO/IEC 9899:2024, 6.4.3).
    let full = "string-escapes:full-escapes";
    let got = |value: &str| string_value(value, "UTF-8", full);
    let s = |v: &str| Ok(Some(Lit::Str(v.into())));
    assert_eq!(got(r"\U0010FFFF"), s("\u{10ffff}"));
    assert_eq!(got(r"\U000000e9"), s("é"));
    assert_eq!(got(r"\U0001F600a"), s("😀a"));
    let bad = |value: &str, want: &str| {
        let e = got(value).unwrap_err();
        assert!(e.contains(want), "{value}: {e}");
        assert!(e.contains("ISO/IEC 9899:2024, 6.4.3"), "{e}");
    };
    bad(
        r"\U1F600",
        concat!(
            r"\U1F600, with 5 hexadecimal digits at the end of the value, ",
            r"where \U takes exactly eight"
        ),
    );
    bad(
        r"\U0001F60g",
        r"\U0001F60, with 7 hexadecimal digits before 'g'",
    );
    bad(
        r"\U0000D800",
        r"\U0000D800, naming D800, a surrogate code point",
    );
    bad(r"\U00110000", r"\U00110000, naming 110000, above 10FFFF");
    bad(r"\UFFFFFFFF", r"\UFFFFFFFF, naming FFFFFFFF, above 10FFFF");
}

/// Argument types for JSON initialValues: an 8-bit unsigned E, a float
/// F, a boolean B, a 32-bit string S, an enumeration N, 16-bit binary
/// data Y, an absolute time W, and an aggregate R of an E, an S and a B.
const JSON_TYPES: &str = r#"
    <IntegerArgumentType name="E" signed="false">
      <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
    <FloatArgumentType name="F"><FloatDataEncoding sizeInBits="32"/>
      </FloatArgumentType>
    <BooleanArgumentType name="B"><IntegerDataEncoding sizeInBits="8"/>
      </BooleanArgumentType>
    <StringArgumentType name="S"><StringDataEncoding><SizeInBits><Fixed>
      <FixedValue>32</FixedValue></Fixed><TerminationChar>00
      </TerminationChar></SizeInBits></StringDataEncoding>
      </StringArgumentType>
    <EnumeratedArgumentType name="N"><IntegerDataEncoding sizeInBits="8"/>
      <EnumerationList><Enumeration value="0" label="Off"/>
      <Enumeration value="1" label="On"/></EnumerationList>
      </EnumeratedArgumentType>
    <BinaryArgumentType name="Y"><BinaryDataEncoding><SizeInBits>
      <FixedValue>16</FixedValue></SizeInBits></BinaryDataEncoding>
      </BinaryArgumentType>
    <AbsoluteTimeArgumentType name="W"><Encoding>
      <IntegerDataEncoding sizeInBits="32"/></Encoding><ReferenceTime>
      <Epoch>TAI</Epoch></ReferenceTime></AbsoluteTimeArgumentType>
    <AggregateArgumentType name="R"><MemberList>
      <Member name="M" typeRef="E"/><Member name="Q" typeRef="S"/>
      <Member name="K" typeRef="B"/></MemberList></AggregateArgumentType>"#;

/// Gives an array argument type T of a type's elements.
///
/// # Arguments
///
/// * `elem`  - The elements' type.
/// * `dims`  - Each dimension's last index; each starts at 0.
/// * `attrs` - T's attributes, with a space before.
///
/// # Returns
///
/// The types' XML: [`JSON_TYPES`] and T.
fn json_array(elem: &str, dims: &[i64], attrs: &str) -> String {
    let dims: String = dims
        .iter()
        .map(|d| {
            format!(
                "<Dimension><StartingIndex><FixedValue>0</FixedValue>\
                 </StartingIndex><EndingIndex><FixedValue>{d}</FixedValue>\
                 </EndingIndex></Dimension>"
            )
        })
        .collect();
    format!(
        r#"{JSON_TYPES}<ArrayArgumentType name="T" arrayTypeRef="{elem}"{attrs}>
        <DimensionList>{dims}</DimensionList></ArrayArgumentType>"#
    )
}

/// Gives the initial value of an array argument of three elements.
///
/// # Arguments
///
/// * `elem` - The elements' type.
/// * `json` - The array's initialValue.
///
/// # Returns
///
/// The initial value.
fn three(elem: &str, json: &str) -> Option<Lit> {
    initial(
        &json_array(elem, &[2], ""),
        &format!(" initialValue='{json}'"),
    )
}

#[test]
fn json_values_take_json_forms() {
    // Numbers as JSON numbers, booleans as true and false, and the rest
    // as strings in the forms XTCE gives each kind's value (undefined
    // 53).
    let ints = |v: &[i64]| {
        Some(Lit::Array(
            v.iter().map(|i| Lit::Int(Int::from(*i))).collect(),
        ))
    };
    assert_eq!(three("E", "[1, 2, 255]"), ints(&[1, 2, 255]));
    assert_eq!(
        three("F", "[1, 2.5, -1e2]"),
        Some(Lit::Array(vec![
            Lit::Float(1.0),
            Lit::Float(2.5),
            Lit::Float(-100.0)
        ]))
    );
    assert_eq!(
        three("B", "[true, false, true]"),
        Some(Lit::Array(vec![
            Lit::Bool(true),
            Lit::Bool(false),
            Lit::Bool(true)
        ]))
    );
    // JSON's escapes, not C's: \t is a tab, and \\x41 a backslash, x, 4
    // and 1.
    assert_eq!(
        three("S", r#"["a\tb", "é", "\\x41"]"#),
        Some(Lit::Array(vec![
            Lit::Str("a\tb".into()),
            Lit::Str("é".into()),
            Lit::Str("\\x41".into())
        ]))
    );
    assert_eq!(three("N", r#"["On", "Off", "On"]"#), ints(&[1, 0, 1]));
    assert_eq!(
        three("Y", r#"["BEEF", "000A", "ABCDEF"]"#),
        Some(Lit::Array(vec![
            Lit::Bytes(vec![0xbe, 0xef]),
            Lit::Bytes(vec![0x00, 0x0a]),
            Lit::Bytes(vec![0xcd, 0xef])
        ]))
    );
    let Some(Lit::Array(w)) = three(
        "W",
        r#"["2000-01-01T00:00:00Z", "2000-01-01T00:00:10Z",
            "2000-01-01T00:01:00Z"]"#,
    ) else {
        panic!("an array")
    };
    let secs: Vec<f64> = w
        .iter()
        .map(|x| match x {
            Lit::Float(x) => *x,
            _ => panic!("seconds, not {x:?}"),
        })
        .collect();
    assert_eq!((secs[1] - secs[0], secs[2] - secs[0]), (10.0, 60.0));
    for (elem, json, why) in [
        (
            "E",
            "[1, 2.5, 3]",
            "initialValue, element [1]: found a number \
          where int type /Sat/E takes a number without a fraction or \
          exponent",
        ),
        ("E", "[1, 2, 256]", "value '256' is outside"),
        (
            "E",
            r#"[1, 2, "3"]"#,
            "found a string where int type /Sat/E",
        ),
        (
            "B",
            r#"[true, false, "yes"]"#,
            "found a string where bool type \
          /Sat/B takes true or false",
        ),
        (
            "N",
            "[1, 0, 1]",
            "found a number where enum type /Sat/N takes a \
          string, one of its labels",
        ),
        ("S", r#"["a", "b", "abcde"]"#, "value 'abcde' does not fit"),
        (
            "W",
            "[1, 2, 3]",
            "takes a string, in XTCE's form for a time",
        ),
    ] {
        let text = go(
            &json_array(elem, &[2], ""),
            &format!(" initialValue='{json}'"),
        );
        wrong(&text, why, json);
    }
}

#[test]
fn json_is_read_strictly() {
    // RFC 8259 and nothing looser: no single quotes, trailing commas,
    // comments or text after the value (undefined 53).
    for json in [
        "[1, 2, 3,]",
        "[1, 2, 3] x",
        "[1, 2, /* c */ 3]",
        "[1, 2, 03]",
        r#"{"M": 1}"#,
    ] {
        let text = go(
            &json_array("E", &[2], ""),
            &format!(" initialValue='{json}'"),
        );
        wrong(&text, "argument /Sat/Go#A's initialValue", json);
    }
    let text = go(&json_array("E", &[2], ""), r#" initialValue="['1', 2, 3]""#);
    wrong(&text, "is not JSON as RFC 8259 defines it", "single quotes");
}

#[test]
fn a_json_array_has_one_value_for_each_element() {
    // XTCE: values "must not exceed the characteristics for the data
    // type" (XTCE 1.3 schema, line 1106; undefined 53).
    for json in ["[1, 2]", "[1, 2, 3, 4]"] {
        let text = go(
            &json_array("E", &[2], ""),
            &format!(" initialValue='{json}'"),
        );
        wrong(&text, "where the array's dimension has 3", json);
    }
    // An array whose size another value gives has no size to fill: XTCE
    // doesn't say what count to fit it to (undefined 62).
    let varying = format!(
        r#"{JSON_TYPES}<ArrayArgumentType name="T" arrayTypeRef="E"
        initialValue="[1]"><DimensionList><Dimension><StartingIndex>
        <FixedValue>0</FixedValue></StartingIndex><EndingIndex>
        <DynamicValue><ArgumentInstanceRef argumentRef="L"/></DynamicValue>
        </EndingIndex></Dimension></DimensionList></ArrayArgumentType>"#
    );
    let text = mission(
        "",
        &(format!("<ArgumentTypeSet>{varying}</ArgumentTypeSet>")
            + "<MetaCommandSet>"
            + &command(
                "Go",
                r#"<Argument name="L" argumentTypeRef="E"/>
                   <Argument name="A" argumentTypeRef="T"/>"#,
                r#"<ArgumentRefEntry argumentRef="L"/>
                   <ArgumentRefEntry argumentRef="A"/>"#,
            )
            + "</MetaCommandSet>"),
    );
    wrong(&text, "initial-array-count:reject rejects it", "dyn");
}

#[test]
fn yamcs_json_forms_are_refused_or_read_on_request() {
    // Yamcs reads a boolean as one of its type's strings, a number as the
    // label its digits spell, and an array of any length; a strict reading
    // of "JSON syntax" refuses each (undefined 53).
    // An enumeration's 8 bits hold values no label lists; booleans are
    // true or false (ambiguous 22); and the types no argument has, a
    // string with a fixed size and a terminator and a time held as an
    // integer, are read as tcs-xtce 0 read them, as they are checked too.
    const LABELS: &str = "unlisted-enum:accept,boolean-value:boolean,\
                          string-size-includes:counted-in,\
                          calibrated-rounding:half-up";
    // The strict JSON reading and tcs-xtce 0's, with the same.
    const STRICT: &str = "json-initial:strict,unlisted-enum:accept,\
                          boolean-value:boolean,\
                          string-size-includes:counted-in,\
                          calibrated-rounding:half-up";
    const TCSXTCE_0: &str = "json-initial:tcsxtce-0,unlisted-enum:accept,\
                             boolean-value:boolean,\
                             string-size-includes:counted-in,\
                             calibrated-rounding:half-up";
    let seven = JSON_TYPES.replace(r#"label="On""#, r#"label="7""#);
    let types = |t: &str, elem: &str, dims: &[i64]| {
        json_array(elem, dims, "").replace(JSON_TYPES, t)
    };
    let bools = |v: &[bool]| {
        Some(Lit::Array(v.iter().map(|b| Lit::Bool(*b)).collect()))
    };
    let ints = |v: &[i64]| {
        Some(Lit::Array(
            v.iter().map(|i| Lit::Int(Int::from(*i))).collect(),
        ))
    };
    let opts = Options {
        matching: vec!["json-initial:yamcs"],
        resolve: vec![LABELS],
        current: true,
        ..Options::default()
    };
    for (t, json, strict, yamcs) in [
        (
            types(JSON_TYPES, "B", &[2]),
            r#"[true, "False", "True"]"#,
            "found a string where bool type /Sat/B takes true or false",
            bools(&[true, false, true]),
        ),
        (
            types(&seven, "N", &[2]),
            r#"["Off", 7, "Off"]"#,
            "found a number where enum type /Sat/N takes a string",
            ints(&[0, 1, 0]),
        ),
        // An array of another size starts empty, which encoding refuses,
        // as Yamcs refuses to send it.
        (
            types(JSON_TYPES, "E", &[2]),
            "[1, 2]",
            "an array of 2 elements where the array's dimension has 3",
            Some(Lit::Array(Vec::new())),
        ),
        (
            types(JSON_TYPES, "E", &[2]),
            "[1, 2, 3, 4]",
            "an array of 4 elements where the array's dimension has 3",
            Some(Lit::Array(Vec::new())),
        ),
    ] {
        let text = go(&t, &format!(" initialValue='{json}'"));
        match try_compile_with(&[&text], &Options::current(LABELS)) {
            Err(e @ tcsxtce_parse::model::Error::Unsupported(_)) => {
                let m = e.render(Spelling::CommandLine);
                for want in [
                    "json-initial:reject rejects it",
                    "(undefined 53)",
                    "--match-implementation json-initial:yamcs",
                    "its other resolution, strict",
                ] {
                    assert!(m.contains(want), "{json}: {m:?} lacks {want:?}");
                }
            }
            other => panic!("{json}: {other:?}"),
        }
        for opts in [
            Options::current(STRICT),
            Options::current(TCSXTCE_0),
            Options::resolving(""),
        ] {
            match try_compile_with(&[&text], &opts) {
                Err(e @ tcsxtce_parse::model::Error::Invalid(_)) => {
                    let m = e.render(Spelling::CommandLine);
                    assert!(m.contains(strict), "{json}: {m:?}");
                }
                other => panic!("{json}: {opts:?}: {other:?}"),
            }
        }
        let m = compile_with(&[&text], &opts);
        let got = m.nodes[0].get(&m.recs).fields[0]
            .1
            .get(&m.recs)
            .initial
            .clone();
        assert_eq!(got, yamcs, "{json}");
    }
    // The run-time codec's store starts with the array's elements unset,
    // and refuses to pack them, as Yamcs refuses to send an array of
    // another size, until the program sets them.
    let text = go(&types(JSON_TYPES, "E", &[2]), " initialValue='[1, 2]'");
    let mut r = opts.resolutions();
    r.match_implementations(["json-initial:yamcs"]).unwrap();
    let rt = tcsxtce_parse::dynxtce::Mission::read_from_with(
        numbered([text.as_bytes()]),
        &r,
    )
    .unwrap();
    let cmd = rt.meta_command(rt.top(), "/Sat/Go").unwrap();
    let mut store = rt.store();
    let mut out = tcsxtce_parse::buffer::Buffer::with_capacity(16);
    let e = rt.pack(cmd, &store, &mut out).unwrap_err().to_string();
    assert!(e.contains("has no value"), "{e}");
    for i in 0..3 {
        let slot = rt.entry(cmd, &format!("A[{i}]")).unwrap();
        store
            .set(slot, tcsxtce_parse::dynxtce::Datum::Int(i.into()))
            .unwrap();
    }
    assert_eq!(rt.pack(cmd, &store, &mut out).unwrap(), [0, 1, 2]);
    // Yamcs ignores case.
    let text = go(
        &types(JSON_TYPES, "B", &[2]),
        r#" initialValue='["tRUE", "false", "FALSE"]'"#,
    );
    let m = compile_with(&[&text], &opts);
    let got = m.nodes[0].get(&m.recs).fields[0]
        .1
        .get(&m.recs)
        .initial
        .clone();
    assert_eq!(got, bools(&[true, false, false]));
    // A string that isn't one of the type's strings, and a number that
    // spells no label, are refused by every reading.
    for (t, json) in [
        (types(JSON_TYPES, "B", &[2]), r#"[true, "yes", true]"#),
        (types(&seven, "N", &[2]), r#"["Off", 1, "Off"]"#),
    ] {
        let text = go(&t, &format!(" initialValue='{json}'"));
        assert!(
            matches!(
                try_compile_with(&[&text], &opts),
                Err(tcsxtce_parse::model::Error::Invalid(_))
            ),
            "{json}"
        );
    }
}

#[test]
fn a_json_array_of_several_dimensions_is_read_on_request() {
    // XTCE: "the sequence matches the sequence of the Dimension
    // elements" (XTCE 1.3 schema, line 3197), which doesn't say whether as
    // arrays inside arrays or as one array (ambiguous 18).
    let types = json_array("E", &[1, 2], "");
    let nested = " initialValue='[[1, 2, 3], [4, 5, 6]]'";
    let got = unsupported(&go(&types, nested));
    for want in [
        "(ambiguous 18)",
        "json-dimensions:reject rejects it",
        "its other resolution, nested",
    ] {
        assert!(got.contains(want), "{got:?} does not say {want:?}");
    }
    let m = compile_with(
        &[&go(&types, nested)],
        &Options::resolving("json-dimensions:nested"),
    );
    let n = m.nodes[0].get(&m.recs);
    let got = n.fields[0].1.get(&m.recs).initial.clone();
    let want: Vec<Lit> = (1..=6).map(|i| Lit::Int(Int::from(i))).collect();
    // The last index fastest, as XTCE lays an array out.
    assert_eq!(got, Some(Lit::Array(want)));
    for (json, why) in [
        (
            "[1, 2, 3, 4, 5, 6]",
            "an array of 6 elements where the array's \
          dimension has 2",
        ),
        ("[[1, 2, 3], [4, 5]]", "element [1]: an array of 2 elements"),
        (
            "[[1, 2, 3], 4]",
            "element [1]: found a number where an array of \
          3 elements",
        ),
        (
            "[[1, 2, 3], [4, 5, true]]",
            "element [1][2]: found true or false \
          where int type /Sat/E",
        ),
        (
            "[[1, 2, 3]]",
            "an array of 1 element where the array's dimension \
          has 2",
        ),
        (
            "[[1, 2], [3, 4]]",
            "an array of 2 elements where the array's \
          dimension has 3",
        ),
    ] {
        let text = go(&types, &format!(" initialValue='{json}'"));
        let got = try_compile_with(
            &[&text],
            &Options::resolving("json-dimensions:nested"),
        )
        .unwrap_err()
        .render(Spelling::CommandLine);
        assert!(got.contains(why), "{json}: {got:?} does not say {why:?}");
    }
}

#[test]
fn a_json_object_gives_members_and_leaves_the_rest_theirs() {
    // Members the JSON leaves out start with their own; a name the type
    // hasn't, or one given twice, is refused (undefined 53).
    let member = |m: &str| {
        JSON_TYPES.replace(
            r#"<Member name="M" typeRef="E"/>"#,
            &format!(r#"<Member name="M" typeRef="E"{m}/>"#),
        )
    };
    let r = |types: &str, rtype: &str, arg: &str| {
        let types =
            types.replace(r#"name="R""#, &format!(r#"name="T"{rtype}"#));
        initial(&types, arg)
    };
    let agg = |m: Option<i64>, q: Option<&str>, k: Option<bool>| {
        Some(Lit::Aggregate(vec![
            m.map(|i| Lit::Int(Int::from(i))),
            q.map(|s| Lit::Str(s.into())),
            k.map(Lit::Bool),
        ]))
    };
    assert_eq!(
        r(JSON_TYPES, r#" initialValue='{"M": 1, "K": true}'"#, ""),
        agg(Some(1), None, Some(true))
    );
    // A Member's own takes precedence over its type's JSON, and an
    // argument's own over both for what it gives.
    let with_m = member(r#" initialValue="5""#);
    assert_eq!(
        r(&with_m, r#" initialValue='{"M": 1, "Q": "ab"}'"#, ""),
        agg(Some(5), Some("ab"), None)
    );
    assert_eq!(
        r(
            &with_m,
            r#" initialValue='{"M": 1, "Q": "ab"}'"#,
            r#" initialValue='{"M": 2, "K": false}'"#
        ),
        agg(Some(2), Some("ab"), Some(false))
    );
    for (json, why) in [
        (
            r#"{"M": 1, "X": 2}"#,
            "aggregate type /Sat/T has no member 'X'; \
          its members are M, Q, K",
        ),
        (r#"{"M": 1, "M": 2}"#, "member 'M' is given twice"),
        (
            r#"{"M": "1"}"#,
            "member M: found a string where int type /Sat/E",
        ),
        (
            "[1]",
            "found an array where aggregate type /Sat/T takes an object",
        ),
    ] {
        let types = JSON_TYPES.replace(r#"name="R""#, r#"name="T""#);
        wrong(&go(&types, &format!(" initialValue='{json}'")), why, json);
    }
}

#[test]
fn calendar_units_rejects_days_months_and_years() {
    // XTCE leaves the length of a day, a month and a year to the system,
    // warning of leap seconds and leap days (incomplete 4):
    // calendar-units:mean takes a day of 86,400 seconds and the Gregorian
    // calendar's mean month and year.
    let time = |units: &str, extra: &str| {
        xtce::typed(
            &format!(
                r#"<RelativeTimeParameterType name="R" {extra}><Encoding
                units="{units}"><IntegerDataEncoding sizeInBits="8"/>
                </Encoding></RelativeTimeParameterType>"#
            ),
            "R",
        )
    };
    for units in ["days", "months", "years"] {
        xtce::assert_rejects(
            &time(units, ""),
            &time("hours", ""),
            "calendar-units:reject",
        );
        let got = xtce::resolved(&time(units, ""), "calendar-units:reject")
            .unwrap_err();
        assert!(got.contains("(incomplete 4)"), "{got}");
        assert!(got.contains("its other resolution, mean"), "{got}");
    }
    // An xs:duration's years or months.
    for d in ["P1Y", "P2M", "P1Y2M3DT10H30M", "-P1M", "P3D", "-P1DT1S"] {
        let extra = format!(r#"initialValue="{d}""#);
        xtce::assert_rejects(
            &time("seconds", &extra),
            &time("seconds", r#"initialValue="PT10H30M""#),
            "calendar-units:reject",
        );
    }
    // An alarm's ranges in months.
    let alarm = xtce::typed(
        r#"<RelativeTimeParameterType name="R"><Encoding>
        <IntegerDataEncoding sizeInBits="8"/></Encoding>
        <DefaultAlarm><StaticAlarmRanges timeUnits="months"><WarningRange
        maxInclusive="3"/></StaticAlarmRanges></DefaultAlarm>
        </RelativeTimeParameterType>"#,
        "R",
    );
    xtce::assert_rejected(&alarm, "calendar-units:reject");
    // Under mean a month is 2,629,746 seconds, a year 365.2425 days, and
    // a day 86,400 seconds.
    let m = compile_with(
        &[&time("months", r#"initialValue="P1Y1M1D""#)],
        &Options::resolving("calendar-units:mean"),
    );
    let vt = xtce::field_vt(&m, 0);
    let want = 31556952.0 + 2629746.0 + 86400.0;
    assert_eq!(vt.initial, Some(Lit::Float(want)));
    let got =
        xtce::resolved(&time("days", ""), "calendar-units:reject").unwrap_err();
    assert!(
        got.contains("a day of a leap second, 86,401 seconds"),
        "{got}"
    );
}

#[test]
fn a_types_initial_value_issue_is_listed_once() {
    // The type, the parameter of that type and the entry that holds it
    // each meet the type's initialValue, which strict JSON refuses: one
    // issue, listed once, where the type is.
    let text = mission(
        r#"<ParameterTypeSet>
          <BooleanParameterType name="Flag">
            <IntegerDataEncoding sizeInBits="8"/></BooleanParameterType>
          <AggregateParameterType name="Switch"
              initialValue='{"on": "True"}'><MemberList>
            <Member name="on" typeRef="Flag"/></MemberList>
          </AggregateParameterType></ParameterTypeSet>
        <ParameterSet><Parameter name="S" parameterTypeRef="Switch"/>
        </ParameterSet>
        <ContainerSet><SequenceContainer name="P"><EntryList>
          <ParameterRefEntry parameterRef="S"/></EntryList>
        </SequenceContainer></ContainerSet>"#,
        "",
    );
    let r = Resolutions::parse([
        "all:tcsxtce-0",
        "json-initial:strict,boolean-value:boolean,unlisted-enum:accept",
    ])
    .unwrap();
    let Err(e) = tcsxtce_parse::dynxtce::Mission::read_from_with(
        numbered([text.as_bytes()]),
        &r,
    ) else {
        panic!("read, where it should be refused");
    };
    let m = e.to_string();
    let want = "found a string where bool type /Sat/Flag takes true or false";
    assert_eq!(m.matches(want).count(), 1, "{m}");
    assert!(m.contains("also at"), "{m}");
}

/// The integer encodings' other spellings, which the Green Book or the
/// XTCE specification's text give and the XTCE 1.3 schema refuses, are
/// refused, saying where each comes from and what the schema calls it
/// (contradictory 47): refusal is the only choice, as reading one would
/// accept a document every XTCE schema refuses.
#[test]
fn integer_encoding_spellings_the_schema_refuses_say_where_from() {
    for (spelling, from, schema) in [
        (
            "signedMagnitude",
            "Tables 4-6 and 4-15",
            "\"signMagnitude\"",
        ),
        ("signed", "Table 4-18", "\"twosComplement\""),
        ("twosCompliment", "XTCE 1.1 schema", "\"twosComplement\""),
        ("onesCompliment", "XTCE 1.1 schema", "\"onesComplement\""),
    ] {
        let text = xtce::typed(
            &format!(
                r#"<IntegerParameterType name="I" signed="true">
                <IntegerDataEncoding sizeInBits="8" encoding="{spelling}"/>
                </IntegerParameterType>"#
            ),
            "I",
        );
        let resolve = Options::default().resolutions();
        let got = match Document::read_at(text.as_bytes(), None, &resolve) {
            Ok(_) => panic!("{spelling}: read, but the schema refuses it"),
            Err(e) => e.to_string(),
        };
        assert!(got.contains(&format!("\"{spelling}\" is not one")), "{got}");
        assert!(got.contains(from), "{got}");
        assert!(got.contains(schema), "{got}");
        assert!(got.contains("(contradictory 47 in xtce-issues)"), "{got}");
    }
}
