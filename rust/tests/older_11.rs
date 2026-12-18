//! Tests of the points where XTCE 1.1 is open or means something XTCE 1.2
//! and 1.3 say otherwise, met in reading a 1.1 document: each open point
//! is refused under `reject`, its default, where its readings differ, and
//! read by each reading as the hand-written 1.3 equivalent is; each
//! difference with a 1.3 equivalent reads as that equivalent does.
//!
//! Every 1.1 Parameter meets v11-persistence, so the documents with
//! parameters are read with one of its readings, [`KEEP`], unless the
//! test is of that point.
//!
//! The conversion needs OMG's XTCE schemas, which `make test-rust` fetches
//! into references/ first.

mod support;

use support::{cli, container_order, doc, refused, same, NS11, NS13};

/// The reading of v11-persistence the documents are read with where
/// another point is tested.
const KEEP: &str = "v11-persistence:persist";

/// Gives `--resolve-open` with the readings a 1.1 document is read with
/// in a test: [`KEEP`] and those given.
///
/// # Arguments
///
/// * `dump`     - The dump option, such as `--dump-model`.
/// * `readings` - More readings, `tag:reading` each.
///
/// # Returns
///
/// The options.
fn opts(dump: &'static str, readings: &[&str]) -> Vec<String> {
    let mut all = vec![KEEP.to_string()];
    all.extend(readings.iter().map(|r| r.to_string()));
    vec![dump.to_string(), "--resolve-open".into(), all.join(",")]
}

/// Checks a 1.1 document is refused at a point, read with [`KEEP`].
///
/// # Arguments
///
/// * `text`    - The 1.1 document.
/// * `tag`     - The point's tag.
/// * `offered` - The readings the refusal must offer; none for a point
///               tcs-xtce has no reading of.
fn refused11(text: &str, tag: &str, offered: &[&str]) {
    let o = opts("--dump-model", &[]);
    refused(text, &o, tag, offered);
}

/// Checks a 1.1 document reads as its 1.3 equivalent, with [`KEEP`].
///
/// # Arguments
///
/// * `older`    - The 1.1 document.
/// * `newer`    - The 1.3 equivalent.
/// * `readings` - The readings both are read with.
fn same11(older: &str, newer: &str, readings: &[&str]) {
    let o = opts("--dump-model", readings);
    same(older, newer, &o);
}

/// A telemetry packet of one parameter of a type, with other parameters.
///
/// # Arguments
///
/// * `types`   - More of the ParameterTypeSet.
/// * `t`       - The packet's parameter's type, written out in full.
/// * `params`  - More of the ParameterSet.
/// * `entries` - More of the packet's EntryList, after its parameter's.
///
/// # Returns
///
/// What the SpaceSystem holds.
fn packet(types: &str, t: &str, params: &str, entries: &str) -> String {
    format!(
        r#" <TelemetryMetaData>
  <ParameterTypeSet>
   {t}
{types}
  </ParameterTypeSet>
  <ParameterSet>
   <Parameter name="p" parameterTypeRef="T"/>
{params}
  </ParameterSet>
  <ContainerSet>
   <SequenceContainer name="Packet">
    <EntryList>
     <ParameterRefEntry parameterRef="p"/>
{entries}
    </EntryList>
   </SequenceContainer>
  </ContainerSet>
 </TelemetryMetaData>"#
    )
}

/// An 8-bit unsigned integer type named T, in XTCE 1.1's form: a UnitSet,
/// which 1.1 requires, and its encoding.
///
/// # Arguments
///
/// * `more` - What follows the encoding in the type.
///
/// # Returns
///
/// The type.
fn u8_type(more: &str) -> String {
    format!(
        r#"<IntegerParameterType name="T" signed="false">
    <UnitSet/>
    <IntegerDataEncoding sizeInBits="8"/>{more}
   </IntegerParameterType>"#
    )
}

#[test]
fn a_1_1_parameter_is_refused_by_default() {
    let text = doc(NS11, &packet("", &u8_type(""), "", ""));
    refused(
        &text,
        &["--dump-model"],
        "v11-persistence",
        &["persist", "not-persist"],
    );
}

#[test]
fn a_1_1_parameter_keeps_its_value_under_persist() {
    let t = u8_type("");
    same(
        &doc(NS11, &packet("", &t, "", "")),
        &doc(NS13, &packet("", &t, "", "")),
        &["--dump-model", "--resolve-open", "v11-persistence:persist"],
    );
}

#[test]
fn a_1_1_parameter_does_not_keep_it_under_not_persist() {
    let t = u8_type("");
    let newer = doc(NS13, &packet("", &t, "", "")).replace(
        r#"<Parameter name="p" parameterTypeRef="T"/>"#,
        r#"<Parameter name="p" parameterTypeRef="T">
    <ParameterProperties persistence="false"/>
   </Parameter>"#,
    );
    same(
        &doc(NS11, &packet("", &t, "", "")),
        &newer,
        &[
            "--dump-model",
            "--resolve-open",
            "v11-persistence:not-persist",
        ],
    );
}

/// A packet whose binary field's size is a count's, through a
/// LinearAdjustment.
///
/// # Arguments
///
/// * `ns`    - The XTCE namespace.
/// * `slope` - The LinearAdjustment's slope attribute, written out, or ""
///             for none.
///
/// # Returns
///
/// The document.
fn sized(ns: &str, slope: &str) -> String {
    let blob = format!(
        r#"   <BinaryParameterType name="Blob">
    <UnitSet/>
    <BinaryDataEncoding>
     <SizeInBits>
      <DynamicValue>
       <ParameterInstanceRef parameterRef="p"/>
       <LinearAdjustment intercept="8"{slope}/>
      </DynamicValue>
     </SizeInBits>
    </BinaryDataEncoding>
   </BinaryParameterType>"#
    );
    doc(
        ns,
        &packet(
            &blob,
            &u8_type(""),
            r#"   <Parameter name="b" parameterTypeRef="Blob"/>"#,
            r#"     <ParameterRefEntry parameterRef="b"/>"#,
        ),
    )
}

#[test]
fn a_1_1_slope_left_out_is_refused_by_default() {
    refused11(
        &sized(NS11, ""),
        "v11-linear-slope",
        &["literal-zero", "identity"],
    );
}

#[test]
fn a_1_1_slope_left_out_is_0_under_literal_zero() {
    same11(
        &sized(NS11, ""),
        &sized(NS13, r#" slope="0""#),
        &["v11-linear-slope:literal-zero"],
    );
}

#[test]
fn a_1_1_slope_left_out_is_1_under_identity() {
    same11(
        &sized(NS11, ""),
        &sized(NS13, r#" slope="1""#),
        &["v11-linear-slope:identity"],
    );
}

#[test]
fn a_1_1_slope_given_reads_by_default() {
    same11(
        &sized(NS11, r#" slope="2""#),
        &sized(NS13, r#" slope="2""#),
        &[],
    );
}

/// An enumerated type T of two labels, 0 OFF and 1 ON, in one bit, with an
/// alarm on a label.
///
/// # Arguments
///
/// * `alarm` - The EnumerationAlarm's attributes, written out.
///
/// # Returns
///
/// The type.
fn enum_type(alarm: &str) -> String {
    format!(
        r#"<EnumeratedParameterType name="T">
    <UnitSet/>
    <IntegerDataEncoding sizeInBits="1"/>
    <EnumerationList>
     <Enumeration value="0" label="OFF"/>
     <Enumeration value="1" label="ON"/>
    </EnumerationList>
    <DefaultAlarm>
     <EnumerationAlarmList>
      <EnumerationAlarm alarmLevel="warning"{alarm}/>
     </EnumerationAlarmList>
    </DefaultAlarm>
   </EnumeratedParameterType>"#
    )
}

#[test]
fn a_1_1_enumeration_alarm_is_refused_by_default() {
    let t = enum_type(r#" enumerationValue="ON""#);
    refused11(
        &doc(NS11, &packet("", &t, "", "")),
        "v11-enum-alarm",
        &["label", "raw-value"],
    );
}

#[test]
fn a_1_1_enumeration_alarm_names_a_label_under_label() {
    same11(
        &doc(
            NS11,
            &packet("", &enum_type(r#" enumerationValue="ON""#), "", ""),
        ),
        &doc(
            NS13,
            &packet("", &enum_type(r#" enumerationLabel="ON""#), "", ""),
        ),
        &["v11-enum-alarm:label", "unused-bits:unchecked"],
    );
}

#[test]
fn a_1_1_enumeration_alarm_gives_a_value_under_raw_value() {
    same11(
        &doc(
            NS11,
            &packet("", &enum_type(r#" enumerationValue="1""#), "", ""),
        ),
        &doc(
            NS13,
            &packet("", &enum_type(r#" enumerationLabel="ON""#), "", ""),
        ),
        &["v11-enum-alarm:raw-value", "unused-bits:unchecked"],
    );
}

#[test]
fn a_1_1_enumeration_alarm_of_no_value_is_refused_under_raw_value() {
    let text = doc(
        NS11,
        &packet("", &enum_type(r#" enumerationValue="ON""#), "", ""),
    );
    let o = opts("--dump-model", &["v11-enum-alarm:raw-value"]);
    let (status, _, err) = cli(&text, &o);
    assert_eq!(status, 1, "{err}");
    assert!(err.contains("doesn't give one label for it"), "{err}");
}

#[test]
fn a_1_1_enumeration_giving_a_value_twice_is_refused() {
    let t = enum_type(r#" enumerationValue="ON""#)
        .replace(r#"value="1" label="ON""#, r#"value="0" label="ON""#);
    refused11(
        &doc(NS11, &packet("", &t, "", "")),
        "v11-enum-duplicate",
        &[],
    );
}

/// A string type T of 8 bits, with a DefaultAlarm of string alarms.
///
/// # Arguments
///
/// * `encoding` - The StringDataEncoding's attributes, written out.
/// * `alarms`   - The StringAlarms, or "" for no DefaultAlarm.
///
/// # Returns
///
/// The type.
fn string_type(encoding: &str, alarms: &str) -> String {
    let alarm = if alarms.is_empty() {
        String::new()
    } else {
        format!(
            "\n    <DefaultAlarm><StringAlarmList>{alarms}</StringAlarmList>\
             </DefaultAlarm>"
        )
    };
    format!(
        r#"<StringParameterType name="T">
    <UnitSet/>
    <StringDataEncoding{encoding}>
     <SizeInBits><Fixed><FixedValue>16</FixedValue></Fixed></SizeInBits>
    </StringDataEncoding>{alarm}
   </StringParameterType>"#
    )
}

#[test]
fn a_1_1_utf16_string_is_refused_by_default() {
    let t = string_type(r#" encoding="UTF-16""#, "");
    refused11(
        &doc(NS11, &packet("", &t, "", "")),
        "v11-utf16",
        &["mark-required"],
    );
}

#[test]
fn a_1_1_utf16_string_needs_a_mark_under_mark_required() {
    same11(
        &doc(
            NS11,
            &packet("", &string_type(r#" encoding="UTF-16""#, ""), "", ""),
        ),
        &doc(
            NS13,
            &packet("", &string_type(r#" encoding="UTF-16""#, ""), "", ""),
        ),
        &["v11-utf16:mark-required", PAD],
    );
}

/// The reading of contradictory 73 the strings are read with, as a 1.1
/// fixed size is the whole field (1112-206).
const PAD: &str = "string-fixed-padding:keep-padding";

/// Two string alarms.
const TWO_ALARMS: &str = r#"<StringAlarm alarmLevel="watch"
    matchPattern="^A$"/><StringAlarm alarmLevel="critical"
    matchPattern="^B$"/>"#;

#[test]
fn a_1_1_string_alarms_are_refused_by_default() {
    let t = string_type("", TWO_ALARMS);
    refused11(
        &doc(NS11, &packet("", &t, "", "")),
        "v11-string-alarm-order",
        &["first-match"],
    );
}

#[test]
fn a_1_1_string_alarms_take_the_first_match_under_first_match() {
    same11(
        &doc(NS11, &packet("", &string_type("", TWO_ALARMS), "", "")),
        &doc(NS13, &packet("", &string_type("", TWO_ALARMS), "", "")),
        &[
            "v11-string-alarm-order:first-match",
            PAD,
            "alarm-match:whole",
        ],
    );
}

/// A packet with a string parameter with an initialValue, of a 128-bit
/// type that may give an encoding.
///
/// # Arguments
///
/// * `ns`       - The namespace of the document's version.
/// * `encoding` - The StringDataEncoding's encoding attribute, written
///                out; `None` for a type with no StringDataEncoding.
/// * `value`    - The initialValue, as written.
///
/// # Returns
///
/// The document.
fn escaped(ns: &str, encoding: Option<&str>, value: &str) -> String {
    let unit = if ns == NS11 { "<UnitSet/>" } else { "" };
    let enc = encoding.map_or(String::new(), |e| {
        format!(
            "<StringDataEncoding{e}><SizeInBits><Fixed><FixedValue>128\
             </FixedValue></Fixed></SizeInBits></StringDataEncoding>"
        )
    });
    // A type without an encoding has no layout, so its string is left
    // out of the packet, and only refusals can be seen.
    let t = format!(
        r#"<StringParameterType name="S">{unit}{enc}</StringParameterType>"#
    );
    let p = format!(
        r#"   <Parameter name="s" parameterTypeRef="S"
    initialValue="{value}"/>"#
    );
    let entry = if encoding.is_some() {
        r#"     <ParameterRefEntry parameterRef="s"/>"#
    } else {
        ""
    };
    doc(ns, &packet(&t, &u8_type(""), &p, entry))
}

/// The readings the escape tests read with: the 1.1 points they meet.
const ESCAPE_READINGS: [&str; 2] = [PAD, "v11-utf16:mark-required"];

/// Checks a 1.1 string initialValue reads as a 1.3 one does.
///
/// # Arguments
///
/// * `encoding` - The encoding attribute, written out, or `None`.
/// * `older`    - The 1.1 initialValue.
/// * `newer`    - The 1.3 initialValue that means the same.
fn escape_reads(encoding: Option<&str>, older: &str, newer: &str) {
    same11(
        &escaped(NS11, encoding, older),
        &escaped(NS13, encoding, newer),
        &ESCAPE_READINGS,
    );
}

/// Checks a 1.1 string initialValue is refused, naming the escape.
///
/// # Arguments
///
/// * `encoding` - The encoding attribute, written out, or `None`.
/// * `value`    - The 1.1 initialValue.
/// * `says`     - What the message must say.
fn escape_refused(encoding: Option<&str>, value: &str, says: &str) {
    let o = opts("--dump-model", &ESCAPE_READINGS);
    let (status, _, err) = cli(&escaped(NS11, encoding, value), &o);
    assert_eq!(status, 1, "{err}");
    assert!(err.contains(says), "{err}");
}

/// UTF-8, as a 1.1 StringDataEncoding gives it.
const UTF8: Option<&str> = Some(r#" encoding="UTF-8""#);

/// UTF-16, as a 1.1 StringDataEncoding gives it.
const UTF16: Option<&str> = Some(r#" encoding="UTF-16""#);

#[test]
fn a_1_1_string_reads_each_of_cs_simple_escapes() {
    for e in [UTF8, UTF16] {
        for x in [
            r"\'", r"\&quot;", r"\?", r"\\", r"\a", r"\b", r"\f", r"\n", r"\r",
            r"\t", r"\v",
        ] {
            escape_reads(e, &format!("a{x}b"), &format!("a{x}b"));
        }
    }
}

#[test]
fn a_1_1_string_reads_octal_and_hex_escapes_as_code_units() {
    for e in [UTF8, UTF16] {
        escape_reads(e, r"\101\x42", "AB");
    }
    // Two UTF-8 bytes in a row are one character.
    escape_reads(UTF8, r"\xC3\xA9", "é");
    escape_reads(UTF8, r"\303\251", "é");
    // A UTF-16 unit is one character, and a surrogate pair is too.
    escape_reads(UTF16, r"\xE9", "é");
    escape_reads(UTF16, r"\xD83D\xDE00", "\u{1F600}");
    // A hexadecimal escape takes every hex digit after it.
    escape_refused(UTF8, r"\x41B", r"\x41B");
}

#[test]
fn a_1_1_string_reads_universal_character_names() {
    for e in [UTF8, UTF16] {
        escape_reads(e, r"é\U0001F600", "é\u{1F600}");
    }
}

#[test]
fn a_1_1_string_refuses_what_c_and_the_encoding_dont_allow() {
    // Not one of C's escapes: invalid 1.1.
    escape_refused(UTF8, r"a\qb", "isn't one of C's escapes");
    // A unit too big for the encoding's.
    escape_refused(UTF8, r"\x100", "isn't one 8-bit UTF-8 code unit");
    escape_refused(UTF16, r"\x10000", "isn't one 16-bit UTF-16 code unit");
    // Units that aren't text in the encoding.
    escape_refused(UTF8, r"\xE9", "aren't UTF-8 text");
    escape_refused(UTF16, r"\xD800", "aren't UTF-16 text");
    // A surrogate, or a value above 10FFFF.
    escape_refused(UTF8, r"\uD800", "naming a character");
    escape_refused(UTF16, r"\U00110000", "naming a character");
    // No encoding: a code unit above 0x7F means nothing.
    escape_refused(None, r"\xE9", "its string type gives none");
}

#[test]
fn a_1_1_empty_name_is_refused() {
    let p = r#"   <Parameter name="" parameterTypeRef="T"/>"#;
    refused11(
        &doc(NS11, &packet("", &u8_type(""), p, "")),
        "v11-empty-name",
        &[],
    );
}

/// A float type T of a MILSTD_1750A encoding.
///
/// # Arguments
///
/// * `bits` - Its size.
///
/// # Returns
///
/// The type.
fn mil_float(bits: u32) -> String {
    format!(
        r#"<FloatParameterType name="T">
    <UnitSet/>
    <FloatDataEncoding encoding="MILSTD_1750A" sizeInBits="{bits}"/>
   </FloatParameterType>"#
    )
}

#[test]
fn a_1_1_64_bit_milstd_float_is_refused() {
    refused11(
        &doc(NS11, &packet("", &mil_float(64), "", "")),
        "v11-float-size",
        &[],
    );
}

#[test]
fn a_1_1_32_bit_milstd_float_reads() {
    same11(
        &doc(NS11, &packet("", &mil_float(32), "", "")),
        &doc(NS13, &packet("", &mil_float(32), "", "")),
        &[],
    );
}

#[test]
fn a_1_1_read_only_parameter_is_refused_by_default() {
    let p = r#"   <Parameter name="r" parameterTypeRef="T">
     <ParameterProperties readOnly="true"/></Parameter>"#;
    refused11(
        &doc(NS11, &packet("", &u8_type(""), p, "")),
        "v11-read-only",
        &["not-settable"],
    );
}

#[test]
fn a_1_1_read_only_parameter_reads_under_not_settable() {
    let p = r#"   <Parameter name="r" parameterTypeRef="T">
     <ParameterProperties readOnly="true"/></Parameter>"#;
    same11(
        &doc(NS11, &packet("", &u8_type(""), p, "")),
        &doc(NS13, &packet("", &u8_type(""), p, "")),
        &["v11-read-only:not-settable"],
    );
}

#[test]
fn a_1_1_time_association_offset_is_refused() {
    let p = r#"   <Parameter name="r" parameterTypeRef="T">
     <ParameterProperties>
     <TimeAssociation parameterRef="p" offset="2001-01-01"/>
     </ParameterProperties></Parameter>"#;
    refused11(
        &doc(NS11, &packet("", &u8_type(""), p, "")),
        "v11-time-offset",
        &[],
    );
}

/// Commands: an abstract base of one 8-bit argument, and a command
/// derived from it.
///
/// # Arguments
///
/// * `base`    - More of the base MetaCommand, after its CommandContainer.
/// * `derived` - The derived MetaCommand's content, after its
///               BaseMetaCommand.
/// * `assign`  - The derived command's ArgumentAssignmentList, or "".
/// * `entries` - More of the base's EntryList.
///
/// # Returns
///
/// What the SpaceSystem holds.
fn commands(base: &str, derived: &str, assign: &str, entries: &str) -> String {
    format!(
        r#" <TelemetryMetaData>
  <ParameterTypeSet>
   {t}
  </ParameterTypeSet>
  <ParameterSet>
   <Parameter name="p" parameterTypeRef="T"/>
  </ParameterSet>
 </TelemetryMetaData>
 <CommandMetaData>
  <ArgumentTypeSet>
   <IntegerArgumentType name="A" signed="false">
    <UnitSet/>
    <IntegerDataEncoding sizeInBits="8"/>
   </IntegerArgumentType>
  </ArgumentTypeSet>
  <MetaCommandSet>
   <MetaCommand name="Base" abstract="true">
    <ArgumentList>
     <Argument name="x" argumentTypeRef="A"/>
    </ArgumentList>
    <CommandContainer name="BaseC">
     <EntryList>
      <ArgumentRefEntry argumentRef="x"/>
{entries}
     </EntryList>
    </CommandContainer>
{base}
   </MetaCommand>
   <MetaCommand name="Cmd">
    <BaseMetaCommand metaCommandRef="Base">{assign}</BaseMetaCommand>
{derived}
   </MetaCommand>
  </MetaCommandSet>
 </CommandMetaData>"#,
        t = u8_type("")
    )
}

/// An assignment of 3 to the base's argument.
const ASSIGN: &str = r#"<ArgumentAssignmentList>
 <ArgumentAssignment argumentName="x" argumentValue="3"/>
 </ArgumentAssignmentList>"#;

#[test]
fn a_1_1_argument_assignment_is_refused_by_default() {
    refused11(
        &doc(NS11, &commands("", "", ASSIGN, "")),
        "v11-argument-value",
        &["engineering"],
    );
}

#[test]
fn a_1_1_argument_assignment_is_calibrated_under_engineering() {
    let o = opts("--dump-commands", &["v11-argument-value:engineering"]);
    same(
        &doc(NS11, &commands("", "", ASSIGN, "")),
        &doc(NS13, &commands("", "", ASSIGN, "")),
        &o,
    );
}

/// A significance, in 1.1's levels or 1.3's.
///
/// # Arguments
///
/// * `name`  - The element: DefaultSignificance or Significance.
/// * `level` - Its consequenceLevel.
///
/// # Returns
///
/// The element.
fn significance(name: &str, level: &str) -> String {
    format!(r#"<{name} consequenceLevel="{level}"/>"#)
}

#[test]
fn a_1_1_consequence_level_is_refused_by_default() {
    let d = significance("DefaultSignificance", "none");
    refused11(
        &doc(NS11, &commands(&d, "", "", "")),
        "v11-consequence-level",
        &["map-names"],
    );
}

#[test]
fn a_1_1_consequence_level_none_is_normal_under_map_names() {
    let o = opts("--dump-commands", &["v11-consequence-level:map-names"]);
    same(
        &doc(
            NS11,
            &commands(&significance("DefaultSignificance", "none"), "", "", ""),
        ),
        &doc(
            NS13,
            &commands(
                &significance("DefaultSignificance", "normal"),
                "",
                "",
                "",
            ),
        ),
        &o,
    );
}

#[test]
fn a_1_1_consequence_level_watch_is_refused_under_map_names() {
    let d = significance("DefaultSignificance", "watch");
    let o = opts("--dump-commands", &["v11-consequence-level:map-names"]);
    let (status, _, err) = cli(&doc(NS11, &commands(&d, "", "", "")), &o);
    assert_eq!(status, 1, "{err}");
    assert!(err.contains("reads only none and critical"), "{err}");
}

/// A ContextSignificanceList of two contexts.
const CONTEXTS: &str = r#"<ContextSignificanceList>
     <ContextSignificance><ContextMatch>
      <Comparison parameterRef="p" value="1"/></ContextMatch>
      <Significance consequenceLevel="critical"/></ContextSignificance>
     <ContextSignificance><ContextMatch>
      <Comparison parameterRef="p" value="2"/></ContextMatch>
      <Significance consequenceLevel="critical"/></ContextSignificance>
    </ContextSignificanceList>"#;

#[test]
fn a_1_1_context_significances_are_refused_by_default() {
    let readings = &["v11-consequence-level:map-names"];
    let o = opts("--dump-commands", readings);
    refused(
        &doc(NS11, &commands(CONTEXTS, "", "", "")),
        &o,
        "v11-context-significance",
        &["first-match"],
    );
}

#[test]
fn a_1_1_context_significances_take_the_first_under_first_match() {
    let readings = &[
        "v11-consequence-level:map-names",
        "v11-context-significance:first-match",
    ];
    let o = opts("--dump-commands", readings);
    same(
        &doc(NS11, &commands(CONTEXTS, "", "", "")),
        &doc(NS13, &commands(CONTEXTS, "", "", "")),
        &o,
    );
}

/// A VerifierSet of one CompleteVerifier.
const COMPLETE: &str = r#"<VerifierSet><CompleteVerifier>
 <Comparison parameterRef="p" value="1"/>
 <CheckWindow timeToStopChecking="PT1S"/></CompleteVerifier></VerifierSet>"#;

#[test]
fn a_1_1_complete_verifier_of_the_derived_alone_reads() {
    let o = opts("--dump-commands", &[]);
    same(
        &doc(NS11, &commands("", COMPLETE, "", "")),
        &doc(NS13, &commands("", COMPLETE, "", "")),
        &o,
    );
}

/// A FixedValueEntry of 0x5A.
///
/// # Arguments
///
/// * `size` - Its sizeInBits attribute, written out, or "".
///
/// # Returns
///
/// The entry.
fn fixed(size: &str) -> String {
    format!(r#"      <FixedValueEntry binaryValue="5A"{size}/>"#)
}

#[test]
fn a_1_1_fixed_value_without_a_size_is_refused_by_default() {
    refused11(
        &doc(NS11, &commands("", "", "", &fixed(""))),
        "v11-fixed-size",
        &["hex-digits"],
    );
}

#[test]
fn a_1_1_fixed_value_without_a_size_has_4_bits_a_digit_under_hex_digits() {
    let o = opts("--dump-commands", &["v11-fixed-size:hex-digits"]);
    same(
        &doc(NS11, &commands("", "", "", &fixed(""))),
        &doc(NS13, &commands("", "", "", &fixed(r#" sizeInBits="8""#))),
        &o,
    );
}

#[test]
fn a_1_1_empty_fixed_value_without_a_size_is_refused_under_hex_digits() {
    let o = opts("--dump-commands", &["v11-fixed-size:hex-digits"]);
    let entry = r#"      <FixedValueEntry binaryValue=""/>"#;
    let (status, _, err) = cli(&doc(NS11, &commands("", "", "", entry)), &o);
    assert_eq!(status, 1, "{err}");
    assert!(
        err.contains("v11-fixed-size:hex-digits can't size it")
            && err.contains("no hexadecimal digits"),
        "{err}"
    );
}

#[test]
fn a_1_1_fixed_value_of_size_0_is_refused() {
    refused11(
        &doc(NS11, &commands("", "", "", &fixed(r#" sizeInBits="0""#))),
        "v11-fixed-size-range",
        &[],
    );
}

/// An ExecutionVerifier with a fixed percent complete.
///
/// # Arguments
///
/// * `percent` - The percentage.
///
/// # Returns
///
/// The VerifierSet.
fn percent(percent: &str) -> String {
    format!(
        r#"<VerifierSet><ExecutionVerifier>
         <Comparison parameterRef="p" value="1"/>
         <CheckWindow timeToStopChecking="PT1S"/><PercentComplete>
         <FixedValue>{percent}</FixedValue></PercentComplete>
         </ExecutionVerifier></VerifierSet>"#
    )
}

#[test]
fn a_1_1_percent_complete_above_100_is_refused() {
    refused11(
        &doc(NS11, &commands(&percent("150"), "", "", "")),
        "v11-percent-complete",
        &[],
    );
}

#[test]
fn a_1_1_percent_complete_of_50_reads() {
    let o = opts("--dump-commands", &[]);
    same(
        &doc(NS11, &commands(&percent("50"), "", "", "")),
        &doc(NS13, &commands(&percent("50"), "", "", "")),
        &o,
    );
}

/// A dimension list of one dimension, indexed 0 to 3.
const DIMS: &str = "<DimensionList><Dimension><StartingIndex><FixedValue>0\
    </FixedValue></StartingIndex><EndingIndex><FixedValue>3</FixedValue>\
    </EndingIndex></Dimension></DimensionList>";

/// A packet of an array of four integers.
///
/// # Arguments
///
/// * `ns`    - The XTCE namespace: 1.1's gives the array type its
///             number of dimensions, 1.3's its DimensionList.
/// * `entry` - More attributes of the array's entry, written out.
///
/// # Returns
///
/// The document.
fn array(ns: &str, entry: &str) -> String {
    let t = if ns == NS11 {
        r#"<ArrayParameterType name="Arr" arrayTypeRef="T"
            numberOfDimensions="1"/>"#
            .to_string()
    } else {
        format!(
            r#"<ArrayParameterType name="Arr"
                arrayTypeRef="T">{DIMS}</ArrayParameterType>"#
        )
    };
    doc(
        ns,
        &packet(
            &format!("   {t}"),
            &u8_type(""),
            r#"   <Parameter name="a" parameterTypeRef="Arr"/>"#,
            &format!(
                r#"     <ArrayParameterRefEntry
                    parameterRef="a"{entry}>{DIMS}</ArrayParameterRefEntry>"#
            ),
        ),
    )
}

#[test]
fn a_1_1_array_type_is_refused_by_default() {
    refused11(&array(NS11, ""), "v11-array-sizes", &["sizes-from-entries"]);
}

#[test]
fn a_1_1_array_type_takes_its_entries_sizes_under_sizes_from_entries() {
    same11(
        &array(NS11, ""),
        &array(NS13, ""),
        &["v11-array-sizes:sizes-from-entries"],
    );
}

#[test]
fn a_1_1_array_type_of_entries_that_differ_is_refused_under_sizes_from_entries()
{
    let two = array(NS11, "").replace(
        "</EntryList>",
        "<ArrayParameterRefEntry parameterRef=\"a\"><DimensionList>\
         <Dimension><StartingIndex><FixedValue>0</FixedValue>\
         </StartingIndex><EndingIndex><FixedValue>1</FixedValue>\
         </EndingIndex></Dimension></DimensionList>\
         </ArrayParameterRefEntry></EntryList>",
    );
    let o = opts("--dump-model", &["v11-array-sizes:sizes-from-entries"]);
    let (status, _, err) = cli(&two, &o);
    assert_eq!(status, 1, "{err}");
    assert!(err.contains("give different sizes"), "{err}");
}

#[test]
fn a_1_1_last_entry_for_an_array_instance_is_refused() {
    let text = array(NS11, r#" lastEntryForThisArrayInstance="true""#);
    let o = opts("--dump-model", &["v11-array-sizes:sizes-from-entries"]);
    refused(&text, &o, "last-array-entry", &[]);
}

#[test]
fn a_1_1_last_entry_false_reads() {
    same11(
        &array(NS11, r#" lastEntryForThisArrayInstance="false""#),
        &array(NS13, ""),
        &["v11-array-sizes:sizes-from-entries"],
    );
}

/// A packet whose second entry repeats, with an offset between repeats.
///
/// # Arguments
///
/// * `ns`     - The XTCE namespace.
/// * `offset` - The Offset's attributes, written out.
///
/// # Returns
///
/// The document.
fn repeated(ns: &str, offset: &str) -> String {
    doc(
        ns,
        &packet(
            "",
            &u8_type(""),
            r#"   <Parameter name="q" parameterTypeRef="T"/>"#,
            &format!(
                r#"     <ParameterRefEntry parameterRef="q"><RepeatEntry>
                 <Count><FixedValue>2</FixedValue></Count><Offset{offset}>
                 <FixedValue>8</FixedValue></Offset></RepeatEntry>
                 </ParameterRefEntry>"#
            ),
        ),
    )
}

#[test]
fn a_1_1_offset_size_other_than_1_is_refused() {
    refused11(
        &repeated(NS11, r#" offsetSizeInBits="8""#),
        "v11-offset-size",
        &[],
    );
}

#[test]
fn a_1_1_offset_size_1_reads_as_bits() {
    same11(
        &repeated(NS11, r#" offsetSizeInBits="1""#),
        &repeated(NS13, ""),
        &["repeat-count:count-all"],
    );
}

/// A packet derived from a base of one parameter, its own parameter
/// placed from the container's start.
///
/// # Arguments
///
/// * `ns` - The XTCE namespace.
///
/// # Returns
///
/// The document.
fn derived(ns: &str) -> String {
    let text = doc(
        ns,
        &packet(
            "",
            &u8_type(""),
            r#"   <Parameter name="q" parameterTypeRef="T"/>"#,
            "",
        ),
    );
    text.replace(
        "  </ContainerSet>",
        r#"   <SequenceContainer name="Derived">
    <EntryList>
     <ParameterRefEntry parameterRef="q">
      <LocationInContainerInBits referenceLocation="containerStart">
      <FixedValue>8</FixedValue></LocationInContainerInBits></ParameterRefEntry>
    </EntryList>
    <BaseContainer containerRef="Packet"><RestrictionCriteria>
     <Comparison parameterRef="p" value="1"/></RestrictionCriteria>
     </BaseContainer>
   </SequenceContainer>
  </ContainerSet>"#,
    )
}

#[test]
fn a_1_1_derived_location_from_the_start_is_refused_by_default() {
    refused11(&derived(NS11), "v11-base-location", &["from-base-start"]);
}

#[test]
fn a_1_1_derived_location_counts_from_the_base_under_from_base_start() {
    same11(
        &derived(NS11),
        &derived(NS13),
        &[
            "v11-base-location:from-base-start",
            "unused-bits:unchecked",
            "non-abstract-base:derived",
        ],
    );
}

/// A packet with a CRC-16 over it in its container's encoding.
///
/// # Arguments
///
/// * `ns` - The XTCE namespace: 1.1's gives the polynomial as terms,
///          1.3's in hexadecimal with its width.
///
/// # Returns
///
/// The document.
fn crc(ns: &str) -> String {
    crc_at(ns, r#" bitsFromReference="0""#)
}

/// A packet with a CRC of CCITT's polynomial, in a version's form, at a
/// place.
///
/// # Arguments
///
/// * `ns` - The namespace of the document's version.
/// * `at` - The CRC's bitsFromReference attribute, written out, or "".
///
/// # Returns
///
/// The document.
fn crc_at(ns: &str, at: &str) -> String {
    let crc = if ns == NS11 {
        r#"<CRC{at}><Polynomial>
         <Term coefficient="1" exponent="16"/>
         <Term coefficient="1" exponent="12"/>
         <Term coefficient="1" exponent="5"/>
         <Term coefficient="1" exponent="0"/></Polynomial></CRC>"#
    } else {
        r#"<CRC{at} width="16">
         <Polynomial>1021</Polynomial></CRC>"#
    };
    let crc = crc.replace("{at}", at);
    let text = doc(
        ns,
        &packet(
            "",
            &u8_type(""),
            r#"   <Parameter name="c" parameterTypeRef="T"/>"#,
            r#"     <ParameterRefEntry parameterRef="c"/>"#,
        ),
    );
    text.replace(
        r#"<SequenceContainer name="Packet">"#,
        &format!(
            r#"<SequenceContainer name="Packet">
    <BinaryEncoding>
     <ErrorDetectCorrect>{crc}</ErrorDetectCorrect>
     <SizeInBits><FixedValue>32</FixedValue></SizeInBits>
    </BinaryEncoding>"#
        ),
    )
}

#[test]
fn a_1_1_crc_is_refused_by_default() {
    refused11(&crc(NS11), "v11-crc", &["plain-crc"]);
}

#[test]
fn a_1_1_crc_without_an_offset_is_refused_by_default() {
    let o = opts("--dump-model", &["v11-crc:plain-crc"]);
    refused(&crc_at(NS11, ""), &o, "v12-crc-offset", &["zero-offset"]);
}

#[test]
fn a_1_1_crc_without_an_offset_reads_as_offset_0_under_zero_offset() {
    same11(
        &crc_at(NS11, ""),
        &crc(NS13),
        &[
            "v11-crc:plain-crc",
            "unused-bits:unchecked",
            "v12-crc-offset:zero-offset",
        ],
    );
}

#[test]
fn a_1_1_crc_has_no_initial_remainder_under_plain_crc() {
    same11(
        &crc(NS11),
        &crc(NS13),
        &["v11-crc:plain-crc", "unused-bits:unchecked"],
    );
}

/// A telemetry algorithm, with its type and parameter.
///
/// # Arguments
///
/// * `algorithms` - The AlgorithmSet's content.
///
/// # Returns
///
/// What the SpaceSystem holds.
fn algorithms(algorithms: &str) -> String {
    format!(
        r#" <TelemetryMetaData>
  <ParameterTypeSet>
   {t}
  </ParameterTypeSet>
  <ParameterSet>
   <Parameter name="p" parameterTypeRef="T"/>
   <Parameter name="o" parameterTypeRef="T"/>
  </ParameterSet>
  <AlgorithmSet>
{algorithms}
  </AlgorithmSet>
 </TelemetryMetaData>"#,
        t = u8_type("")
    )
}

/// A CustomAlgorithm named `name`, of p into o.
///
/// # Arguments
///
/// * `name`    - Its name.
/// * `attrs`   - More of its attributes, written out.
/// * `trigger` - Its TriggerSet, or "".
///
/// # Returns
///
/// The algorithm.
fn custom(name: &str, attrs: &str, trigger: &str) -> String {
    format!(
        r#"   <CustomAlgorithm name="{name}"{attrs}>
    <AlgorithmText language="python">pass</AlgorithmText>
    <InputSet><ParameterInstanceRef parameterRef="p"/></InputSet>
    <OutputSet><OutputParameterRef parameterRef="o"/></OutputSet>{trigger}
   </CustomAlgorithm>"#
    )
}

/// [`custom`]'s 1.3 form, where 1.2 renamed the input.
///
/// # Arguments
///
/// * `name`    - Its name.
/// * `attrs`   - More of its attributes, written out.
/// * `trigger` - Its TriggerSet, or "".
///
/// # Returns
///
/// The algorithm.
fn custom13(name: &str, attrs: &str, trigger: &str) -> String {
    custom(name, attrs, trigger).replace(
        "<ParameterInstanceRef parameterRef=\"p\"/>",
        "<InputParameterInstanceRef parameterRef=\"p\"/>",
    )
}

#[test]
fn a_1_1_priority_beyond_32_bits_is_refused() {
    let a = custom("A", r#" priority="4294967296""#, "");
    refused11(&doc(NS11, &algorithms(&a)), "v11-algorithm-priority", &[]);
}

#[test]
fn a_1_1_priorities_that_differ_are_refused_by_default() {
    let a = custom("A", r#" priority="1""#, "")
        + &custom("B", r#" priority="2""#, "");
    refused11(
        &doc(NS11, &algorithms(&a)),
        "v11-algorithm-order",
        &["lowest-number-first"],
    );
}

#[test]
fn a_1_1_priorities_run_lowest_first_under_lowest_number_first() {
    let a = custom("A", r#" priority="1""#, "")
        + &custom("B", r#" priority="2""#, "");
    let b = custom13("A", r#" priority="1""#, "")
        + &custom13("B", r#" priority="2""#, "");
    same11(
        &doc(NS11, &algorithms(&a)),
        &doc(NS13, &algorithms(&b)),
        &["v11-algorithm-order:lowest-number-first"],
    );
}

#[test]
fn a_1_1_priorities_that_agree_read_by_default() {
    let a = custom("A", r#" priority="1""#, "")
        + &custom("B", r#" priority="1""#, "");
    let b = custom13("A", r#" priority="1""#, "")
        + &custom13("B", r#" priority="1""#, "");
    same11(
        &doc(NS11, &algorithms(&a)),
        &doc(NS13, &algorithms(&b)),
        &[],
    );
}

/// A TriggerSet firing on p's updates.
///
/// # Arguments
///
/// * `rate` - Its triggerRate attribute, written out, or "".
///
/// # Returns
///
/// The TriggerSet.
fn on_update(rate: &str) -> String {
    format!(
        r#"
    <TriggerSet{rate}><OnParameterUpdateTrigger parameterRef="p"/>
     </TriggerSet>"#
    )
}

#[test]
fn a_1_1_update_trigger_is_refused_by_default() {
    let a = custom("A", "", &on_update(""));
    refused11(
        &doc(NS11, &algorithms(&a)),
        "v11-update-trigger",
        &["on-every-update"],
    );
}

#[test]
fn a_1_1_update_trigger_fires_on_every_update_under_on_every_update() {
    same11(
        &doc(NS11, &algorithms(&custom("A", "", &on_update("")))),
        &doc(NS13, &algorithms(&custom13("A", "", &on_update("")))),
        &["v11-update-trigger:on-every-update"],
    );
}

#[test]
fn a_1_1_trigger_rate_other_than_1_is_refused_by_default() {
    let a = custom("A", "", &on_update(r#" triggerRate="5""#));
    let o = opts("--dump-model", &["v11-update-trigger:on-every-update"]);
    refused(
        &doc(NS11, &algorithms(&a)),
        &o,
        "v11-trigger-rate",
        &["max-per-second"],
    );
}

#[test]
fn a_1_1_trigger_rate_is_a_maximum_rate_under_max_per_second() {
    let r = r#" triggerRate="5""#;
    same11(
        &doc(NS11, &algorithms(&custom("A", "", &on_update(r)))),
        &doc(NS13, &algorithms(&custom13("A", "", &on_update(r)))),
        &[
            "v11-update-trigger:on-every-update",
            "v11-trigger-rate:max-per-second",
        ],
    );
}

#[test]
fn a_1_1_trigger_rate_of_1_reads_by_default() {
    let r = r#" triggerRate="1""#;
    same11(
        &doc(NS11, &algorithms(&custom("A", "", &on_update(r)))),
        &doc(NS13, &algorithms(&custom13("A", "", &on_update(r)))),
        &["v11-update-trigger:on-every-update"],
    );
}

/// A float type T calibrated by a math operation.
///
/// # Arguments
///
/// * `ops` - The operation's operands and operators.
///
/// # Returns
///
/// The type.
fn math(ops: &str) -> String {
    format!(
        r#"<FloatParameterType name="T">
    <UnitSet/>
    <IntegerDataEncoding sizeInBits="8">
     <DefaultCalibrator>
      <MathOperationCalibrator>{ops}</MathOperationCalibrator>
      </DefaultCalibrator>
    </IntegerDataEncoding>
   </FloatParameterType>"#
    )
}

#[test]
fn a_1_1_power_is_refused_by_default() {
    let t = math(
        "<ThisParameterOperand/><ValueOperand>2</ValueOperand>\
        <Operator>^</Operator>",
    );
    refused11(
        &doc(NS11, &packet("", &t, "", "")),
        "v11-math-operator",
        &["as-1.2"],
    );
}

#[test]
fn a_1_1_power_reads_as_1_2_gives_it_under_as_1_2() {
    let t = math(
        "<ThisParameterOperand/><ValueOperand>2</ValueOperand>\
        <Operator>^</Operator>",
    );
    same11(
        &doc(NS11, &packet("", &t, "", "")),
        &doc(NS13, &packet("", &t, "", "")),
        &[
            "v11-math-operator:as-1.2",
            "calibrator-this:raw",
            "calibration-precision:libm",
            "calibrated-rounding:half-up",
        ],
    );
}

#[test]
fn a_1_1_trigonometry_works_in_degrees() {
    let older = math(
        "<ThisParameterOperand/><Operator>sin</Operator>\
            <Operator>asin</Operator>",
    );
    let newer = math(&format!(
        "<ThisParameterOperand/><ValueOperand>{}</ValueOperand>\
         <Operator>*</Operator><Operator>sin</Operator>\
         <Operator>asin</Operator><ValueOperand>{}</ValueOperand>\
         <Operator>*</Operator>",
        std::f64::consts::PI / 180.0,
        180.0 / std::f64::consts::PI
    ));
    same11(
        &doc(NS11, &packet("", &older, "", "")),
        &doc(NS13, &packet("", &newer, "", "")),
        &[
            "calibrator-this:raw",
            "calibration-precision:libm",
            "calibrated-rounding:half-up",
        ],
    );
}

#[test]
fn a_1_1_operand_with_content_is_refused() {
    let t = math("<ThisParameterOperand>raw</ThisParameterOperand>");
    refused11(&doc(NS11, &packet("", &t, "", "")), "v11-this-operand", &[]);
}

/// [`commands`] with its argument type given valid ranges.
///
/// # Arguments
///
/// * `ns`     - The XTCE namespace.
/// * `ranges` - The ranges, after the argument type's encoding.
///
/// # Returns
///
/// The document.
fn ranged(ns: &str, ranges: &str) -> String {
    doc(ns, &commands("", "", "", "")).replace(
        "<IntegerDataEncoding sizeInBits=\"8\"/>\n   </IntegerArgumentType>",
        &format!(
            "<IntegerDataEncoding sizeInBits=\"8\"/>{ranges}\n   \
             </IntegerArgumentType>"
        ),
    )
}

#[test]
fn a_1_1_argument_valid_range_narrows_its_valid_range_set() {
    let o = opts("--dump-commands", &[]);
    same(
        &ranged(
            NS11,
            r#"<ValidRange minInclusive="10" maxInclusive="100"/>
             <ValidRangeSet><ValidRange minInclusive="0" maxInclusive="50"/>
             <ValidRange minInclusive="90" maxInclusive="200"/>
             </ValidRangeSet>"#,
        ),
        &ranged(
            NS13,
            r#"<ValidRangeSet>
             <ValidRange minInclusive="10" maxInclusive="50"/>
             <ValidRange minInclusive="90" maxInclusive="100"/>
             </ValidRangeSet>"#,
        ),
        &o,
    );
}

#[test]
fn a_1_1_argument_valid_ranges_with_no_value_in_common_are_refused() {
    let text = ranged(
        NS11,
        r#"<ValidRange minInclusive="10" maxInclusive="20"/><ValidRangeSet>
         <ValidRange minInclusive="30" maxInclusive="40"/></ValidRangeSet>"#,
    );
    let o = opts("--dump-commands", &[]);
    let (status, _, err) = cli(&text, &o);
    assert_eq!(status, 1, "{err}");
    assert!(err.contains("no value lies in both"), "{err}");
}

#[test]
fn a_1_1_argument_valid_range_alone_reads_as_a_set() {
    let o = opts("--dump-commands", &[]);
    same(
        &ranged(
            NS11,
            r#"<ValidRange minInclusive="10" maxInclusive="100"/>"#,
        ),
        &ranged(
            NS13,
            r#"<ValidRangeSet>
             <ValidRange minInclusive="10" maxInclusive="100"/>
             </ValidRangeSet>"#,
        ),
        &o,
    );
}

/// [`derived`] with its restriction's value written another way.
///
/// # Arguments
///
/// * `ns`    - The XTCE namespace.
/// * `value` - The value.
///
/// # Returns
///
/// The document.
fn restricted(ns: &str, value: &str) -> String {
    derived(ns).replace(
        r#"<Comparison parameterRef="p" value="1"/>"#,
        &format!(r#"<Comparison parameterRef="p" value="{value}"/>"#),
    )
}

#[test]
fn a_1_1_prefixed_comparison_value_is_refused_by_default() {
    let readings = &[
        "v11-base-location:from-base-start",
        "unused-bits:unchecked",
        "non-abstract-base:derived",
    ];
    let o = opts("--dump-model", readings);
    refused(
        &restricted(NS11, "0x10"),
        &o,
        "integer-prefix",
        &["prefixed"],
    );
}

#[test]
fn a_1_1_prefixed_comparison_value_reads_in_its_base_under_prefixed() {
    same11(
        &restricted(NS11, "0x10"),
        &restricted(NS13, "0x10"),
        &[
            "v11-base-location:from-base-start",
            "unused-bits:unchecked",
            "non-abstract-base:derived",
            "integer-prefix:prefixed",
        ],
    );
}

#[test]
fn a_1_1_verifier_inheritance_offers_base_first_complete() {
    refused11(
        &doc(NS11, &commands(COMPLETE, COMPLETE, "", "")),
        "v11-verifier-inheritance",
        &["base-first-complete"],
    );
}

#[test]
fn a_1_1_base_first_complete_needs_the_same_reading_of_1_3() {
    let o = opts(
        "--dump-commands",
        &["v11-verifier-inheritance:base-first-complete"],
    );
    let (status, _, err) =
        cli(&doc(NS11, &commands(COMPLETE, COMPLETE, "", "")), &o);
    assert_ne!(status, 0, "{err}");
    assert!(
        err.contains("verifier-inheritance:base-first-complete as well"),
        "{err}"
    );
}

#[test]
fn a_1_1_base_first_complete_reads_as_1_3_does_under_it() {
    let o = opts(
        "--dump-commands",
        &[
            "v11-verifier-inheritance:base-first-complete",
            "verifier-inheritance:base-first-complete",
        ],
    );
    same(
        &doc(NS11, &commands(COMPLETE, COMPLETE, "", "")),
        &doc(NS13, &commands(COMPLETE, COMPLETE, "", "")),
        &o,
    );
}

/// Two SpaceSystems that each define a MetaCommand named Base: B's has no
/// verifiers, and the Cmd beside it, derived from it, has a
/// CompleteVerifier; A's, written after B, has a CompleteVerifier too.
///
/// # Returns
///
/// What the root SpaceSystem holds.
fn two_bases() -> String {
    let other = r#"<VerifierSet><CompleteVerifier>
 <Comparison parameterRef="/Demo/B/p" value="1"/>
 <CheckWindow timeToStopChecking="PT1S"/></CompleteVerifier></VerifierSet>"#;
    format!(
        r#"<SpaceSystem name="B">{b}</SpaceSystem>
<SpaceSystem name="A"><CommandMetaData><MetaCommandSet>
<MetaCommand name="Base" abstract="true">{other}</MetaCommand>
</MetaCommandSet></CommandMetaData></SpaceSystem>"#,
        b = commands("", COMPLETE, "", "")
    )
}

#[test]
fn a_1_1_base_is_looked_up_in_its_own_space_system() {
    // Matched by name alone, Cmd's base would be A's Base, the last
    // defined, and its verifiers refused as combining with A's.
    let o = opts("--dump-commands", &[]);
    same(&doc(NS11, &two_bases()), &doc(NS13, &two_bases()), &o);
}

#[test]
fn a_1_1_containers_own_bit_order_is_refused_or_ignored() {
    container_order(NS11, &["v11-persistence:persist"]);
}
