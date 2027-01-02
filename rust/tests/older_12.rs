//! Tests of the points where XTCE 1.2 is open or means something XTCE 1.3
//! says otherwise, met in reading a 1.2 document: each open point is
//! refused under `reject`, its default, where its readings differ, and
//! read by each reading as the hand-written 1.3 equivalent is; each
//! difference with a 1.3 equivalent reads as that equivalent does.
//!
//! The conversion needs OMG's XTCE schemas, which `make test-rust` fetches
//! into references/ first.

mod support;

use support::{cli, container_order, doc, refused, same, NS12, NS13};

/// A telemetry algorithm with one input constant.
///
/// # Arguments
///
/// * `constant` - The Constant's attributes, written out.
///
/// # Returns
///
/// What the SpaceSystem holds.
fn algorithm(constant: &str) -> String {
    format!(
        r#" <TelemetryMetaData>
  <ParameterTypeSet>
   <IntegerParameterType name="U8" signed="false">
    <IntegerDataEncoding sizeInBits="8"/>
   </IntegerParameterType>
  </ParameterTypeSet>
  <ParameterSet>
   <Parameter name="n" parameterTypeRef="U8"/>
  </ParameterSet>
  <AlgorithmSet>
   <CustomAlgorithm name="Alg">
    <AlgorithmText language="python">pass</AlgorithmText>
    <InputSet>
     <Constant{constant}/>
    </InputSet>
   </CustomAlgorithm>
  </AlgorithmSet>
 </TelemetryMetaData>"#
    )
}

#[test]
fn a_1_2_constant_without_a_name_is_refused() {
    let text = doc(NS12, &algorithm(r#" value="3""#));
    refused(&text, &["--dump-model"], "v12-constant-name", &[]);
}

#[test]
fn a_1_2_constant_with_a_name_reads_as_1_3() {
    let c = r#" constantName="k" value="3""#;
    same(
        &doc(NS12, &algorithm(c)),
        &doc(NS13, &algorithm(c)),
        &["--dump-model"],
    );
}

/// A packet with a CRC over it in its container's encoding.
///
/// # Arguments
///
/// * `crc`  - The CRC's attributes, written out.
/// * `poly` - Its polynomial's hexadecimal digits.
///
/// # Returns
///
/// What the SpaceSystem holds.
fn crc(crc: &str, poly: &str) -> String {
    format!(
        r#" <TelemetryMetaData>
  <ParameterTypeSet>
   <IntegerParameterType name="U16" signed="false">
    <IntegerDataEncoding sizeInBits="16"/>
   </IntegerParameterType>
  </ParameterTypeSet>
  <ParameterSet>
   <Parameter name="a" parameterTypeRef="U16"/>
   <Parameter name="c" parameterTypeRef="U16"/>
  </ParameterSet>
  <ContainerSet>
   <SequenceContainer name="Packet">
    <BinaryEncoding>
     <ErrorDetectCorrect>
      <CRC{crc}>
       <Polynomial>{poly}</Polynomial>
      </CRC>
     </ErrorDetectCorrect>
     <SizeInBits><FixedValue>32</FixedValue></SizeInBits>
    </BinaryEncoding>
    <EntryList>
     <ParameterRefEntry parameterRef="a"/>
     <ParameterRefEntry parameterRef="c"/>
    </EntryList>
   </SequenceContainer>
  </ContainerSet>
 </TelemetryMetaData>"#
    )
}

#[test]
fn a_1_2_crc_without_an_offset_is_refused_by_default() {
    let text = doc(NS12, &crc(r#" width="16""#, "1021"));
    refused(&text, &["--dump-model"], "v12-crc-offset", &["zero-offset"]);
}

#[test]
fn a_1_2_crc_without_an_offset_reads_as_offset_0_under_zero_offset() {
    same(
        &doc(NS12, &crc(r#" width="16""#, "1021")),
        &doc(NS13, &crc(r#" width="16" bitsFromReference="0""#, "1021")),
        &[
            "--dump-model",
            "--resolve-open",
            "v12-crc-offset:zero-offset,check-location:ignore",
        ],
    );
}

#[test]
fn a_1_2_crc_without_a_width_is_refused_by_default() {
    let text = doc(NS12, &crc(r#" bitsFromReference="0""#, "1021"));
    refused(
        &text,
        &["--dump-model"],
        "v12-crc-width",
        &["from-polynomial"],
    );
}

#[test]
fn a_1_2_crc_without_a_width_has_8_bits_a_byte_under_from_polynomial() {
    for (poly, width) in [("1021", "16"), ("07", "8"), ("04C11DB7", "32")] {
        same(
            &doc(NS12, &crc(r#" bitsFromReference="0""#, poly)),
            &doc(
                NS13,
                &crc(
                    &format!(r#" width="{width}" bitsFromReference="0""#),
                    poly,
                ),
            ),
            &[
                "--dump-model",
                "--resolve-open",
                "v12-crc-width:from-polynomial,check-location:ignore",
            ],
        );
    }
}

#[test]
fn a_1_2_polynomial_of_an_odd_number_of_digits_is_invalid() {
    // hexBinary holds whole bytes, so the 1.2 schema refuses the document
    // before a width could be worked out from it.
    let text = doc(NS12, &crc(r#" bitsFromReference="0""#, "107"));
    let (status, _, err) = cli(
        &text,
        &[
            "--dump-model",
            "--resolve-open",
            "v12-crc-width:from-polynomial",
        ],
    );
    assert_eq!(status, 1, "{err}");
    assert!(err.contains("isn't valid against the XTCE 1.2"), "{err}");
}

/// A packet with a variable-size string whose size a count gives.
///
/// # Arguments
///
/// * `size` - The Variable's size source.
/// * `ends` - What ends it: a LeadingSize, a TerminationChar, both or
///            neither.
///
/// # Returns
///
/// What the SpaceSystem holds.
fn string(size: &str, ends: &str) -> String {
    format!(
        r#" <TelemetryMetaData>
  <ParameterTypeSet>
   <IntegerParameterType name="U8" signed="false">
    <IntegerDataEncoding sizeInBits="8"/>
   </IntegerParameterType>
   <StringParameterType name="S">
    <StringDataEncoding>
     <Variable maxSizeInBits="64">
      {size}
      {ends}
     </Variable>
    </StringDataEncoding>
   </StringParameterType>
  </ParameterTypeSet>
  <ParameterSet>
   <Parameter name="n" parameterTypeRef="U8"/>
   <Parameter name="s" parameterTypeRef="S"/>
  </ParameterSet>
  <ContainerSet>
   <SequenceContainer name="Packet">
    <EntryList>
     <ParameterRefEntry parameterRef="n"/>
     <ParameterRefEntry parameterRef="s"/>
    </EntryList>
   </SequenceContainer>
  </ContainerSet>
 </TelemetryMetaData>"#
    )
}

/// A size source that the count gives.
const BY_COUNT: &str =
    r#"<DynamicValue><ParameterInstanceRef parameterRef="n"/></DynamicValue>"#;

/// A size source that a lookup on the count gives, as 1.2 writes one:
/// with no defaultValue, which 1.2 doesn't have.
const BY_LOOKUP: &str = r#"<DiscreteLookupList>
       <DiscreteLookup value="16">
        <Comparison parameterRef="n" value="1"/>
       </DiscreteLookup>
      </DiscreteLookupList>"#;

/// A leading size, to end a string by.
const LEADING: &str = r#"<LeadingSize sizeInBitsOfSizeTag="8"/>"#;

/// A terminator, to end a string by.
const TERMINATOR: &str = "<TerminationChar>00</TerminationChar>";

#[test]
fn a_1_2_lookup_without_a_default_is_refused() {
    let text = doc(NS12, &string(BY_LOOKUP, LEADING));
    refused(&text, &["--dump-containers"], "v12-lookup-default", &[]);
    let (_, _, err) = cli(&text, &["--dump-containers"]);
    assert!(err.contains("isn't available yet"), "{err}");
    // The editor's question for a value isn't what tcs-xtce asks.
    assert!(!err.contains("Give a whole number"), "{err}");
}

#[test]
fn a_1_2_string_with_no_end_is_refused_by_default() {
    let text = doc(NS12, &string(BY_COUNT, ""));
    refused(
        &text,
        &["--dump-containers"],
        "v12-variable-string",
        &["terminator-00"],
    );
}

#[test]
fn a_1_2_string_with_no_end_ends_at_00_under_terminator_00() {
    // The 00 terminator beside the string's DynamicValue is string-sizes'
    // question too (contradictory 7), so tag-or-terminator is given.
    same(
        &doc(NS12, &string(BY_COUNT, "")),
        &doc(NS13, &string(BY_COUNT, TERMINATOR)),
        &[
            "--dump-containers",
            "--resolve-open",
            "v12-variable-string:terminator-00,\
             string-sizes:tag-or-terminator",
        ],
    );
}

#[test]
fn a_1_2_string_ended_by_terminator_00_is_refused_by_string_sizes() {
    // The 00 terminator-00 supplies gives the string a size and a
    // terminator, as a written TerminationChar does, and string-sizes
    // asks how the two combine (contradictory 7) whichever gave it.
    let text = doc(NS12, &string(BY_COUNT, ""));
    for sizes in ["", ",string-sizes:reject"] {
        let opts = [
            "--dump-containers".to_string(),
            "--resolve-open".to_string(),
            format!("v12-variable-string:terminator-00{sizes}"),
        ];
        refused(&text, &opts, "string-sizes", &["tag-or-terminator"]);
        let (_, _, err) = cli(&text, &opts);
        assert!(
            err.contains("v12-variable-string:terminator-00 supplies"),
            "{err}"
        );
    }
}

#[test]
fn a_1_2_string_filling_its_size_is_not_built() {
    // fills-size, the Element Description's reading (4.3.2.2.5.5.7), is
    // offered, but XTCE 1.3 can't say it (undefined 166).
    let (status, _, err) = cli(
        &doc(NS12, &string(BY_COUNT, "")),
        &[
            "--dump-containers",
            "--resolve-open",
            "v12-variable-string:fills-size",
        ],
    );
    assert_ne!(status, 0, "{err}");
    assert!(err.contains("v12-variable-string:fills-size"), "{err}");
    assert!(err.contains("is not implemented yet"), "{err}");
    assert!(err.contains("undefined 166"), "{err}");
}

#[test]
fn a_1_2_string_sized_and_ended_is_refused_by_default() {
    // XTCE 1.2's schema doesn't say that a LeadingSize or TerminationChar
    // ends a string within the size a DynamicValue gives, as 1.3's does,
    // and the Element Description calls the two together an error
    // (contradictory 7).
    for ends in [LEADING, TERMINATOR] {
        let text = doc(NS12, &string(BY_COUNT, ends));
        refused(
            &text,
            &["--dump-containers"],
            "string-sizes",
            &["tag-or-terminator"],
        );
    }
}

#[test]
fn a_1_2_string_sized_and_ended_reads_as_1_3_under_tag_or_terminator() {
    for ends in [LEADING, TERMINATOR] {
        same(
            &doc(NS12, &string(BY_COUNT, ends)),
            &doc(NS13, &string(BY_COUNT, ends)),
            &[
                "--dump-containers",
                "--resolve-open",
                "string-sizes:tag-or-terminator",
            ],
        );
    }
}

#[test]
fn a_1_2_string_with_both_ends_reads_by_its_leading_size() {
    // 1.2 says the terminator has no function beside a size tag, so it
    // goes; the size tag within the DynamicValue's size is string-sizes'
    // reading.
    same(
        &doc(
            NS12,
            &string(BY_COUNT, &format!("{LEADING}\n      {TERMINATOR}")),
        ),
        &doc(NS13, &string(BY_COUNT, LEADING)),
        &[
            "--dump-containers",
            "--resolve-open",
            "string-sizes:tag-or-terminator",
        ],
    );
}

/// A command whose container has an argument, and a command based on it
/// that assigns the argument.
///
/// # Arguments
///
/// * `entry`  - The ArgumentRefEntry's or ArrayArgumentRefEntry's
///              reference.
/// * `assign` - The ArgumentAssignment's argumentName.
///
/// # Returns
///
/// What the SpaceSystem holds.
fn command(entry: &str, assign: &str) -> String {
    format!(
        r#" <CommandMetaData>
  <ArgumentTypeSet>
   <IntegerArgumentType name="A8" signed="false">
    <IntegerDataEncoding sizeInBits="8"/>
   </IntegerArgumentType>
  </ArgumentTypeSet>
  <MetaCommandSet>
   <MetaCommand name="Cmd" abstract="true">
    <ArgumentList>
     <Argument name="x" argumentTypeRef="A8"/>
    </ArgumentList>
    <CommandContainer name="CmdC">
     <EntryList>
      <ArgumentRefEntry argumentRef="{entry}"/>
     </EntryList>
    </CommandContainer>
   </MetaCommand>
   <MetaCommand name="Sub">
    <BaseMetaCommand metaCommandRef="Cmd">
     <ArgumentAssignmentList>
      <ArgumentAssignment argumentName="{assign}" argumentValue="1"/>
     </ArgumentAssignmentList>
    </BaseMetaCommand>
   </MetaCommand>
  </MetaCommandSet>
 </CommandMetaData>"#
    )
}

#[test]
fn a_1_2_argument_reference_by_path_is_refused() {
    for (entry, assign) in [("Cmd/x", "x"), ("x", "Cmd/x")] {
        let text = doc(NS12, &command(entry, assign));
        refused(&text, &["--dump-commands"], "v12-argument-path", &[]);
    }
}

#[test]
fn a_1_2_argument_reference_by_name_reads_as_1_3() {
    same(
        &doc(NS12, &command("x", "x")),
        &doc(NS13, &command("x", "x")),
        &["--dump-commands"],
    );
}

/// A command with an argument that has an initial value.
///
/// # Arguments
///
/// * `type_` - The argument's type: `A8`, an integer, or `Pair`, an
///             array of two of them.
/// * `value` - Its initialValue.
///
/// # Returns
///
/// What the SpaceSystem holds.
fn initial(type_: &str, value: &str) -> String {
    format!(
        r#" <CommandMetaData>
  <ArgumentTypeSet>
   <IntegerArgumentType name="A8" signed="false">
    <IntegerDataEncoding sizeInBits="8"/>
   </IntegerArgumentType>
   <ArrayArgumentType name="Pair" arrayTypeRef="A8">
    <DimensionList>
     <Dimension>
      <StartingIndex><FixedValue>0</FixedValue></StartingIndex>
      <EndingIndex><FixedValue>1</FixedValue></EndingIndex>
     </Dimension>
    </DimensionList>
   </ArrayArgumentType>
  </ArgumentTypeSet>
  <MetaCommandSet>
   <MetaCommand name="Cmd">
    <ArgumentList>
     <Argument name="x" argumentTypeRef="{type_}" initialValue="{value}"/>
    </ArgumentList>
    <CommandContainer name="CmdC">
     <EntryList>
      <ArgumentRefEntry argumentRef="x"/>
     </EntryList>
    </CommandContainer>
   </MetaCommand>
  </MetaCommandSet>
 </CommandMetaData>"#
    )
}

#[test]
fn a_1_2_array_argument_initial_value_is_refused_by_default() {
    let text = doc(NS12, &initial("Pair", "[1, 2]"));
    refused(
        &text,
        &["--dump-commands"],
        "v12-argument-initial-value",
        &["json"],
    );
}

#[test]
fn a_1_2_array_argument_initial_value_reads_as_json_under_json() {
    same(
        &doc(NS12, &initial("Pair", "[1, 2]")),
        &doc(NS13, &initial("Pair", "[1, 2]")),
        &[
            "--dump-commands",
            "--resolve-open",
            "v12-argument-initial-value:json",
        ],
    );
}

#[test]
fn a_1_2_scalar_argument_initial_value_reads_by_default() {
    same(
        &doc(NS12, &initial("A8", "7")),
        &doc(NS13, &initial("A8", "7")),
        &["--dump-commands"],
    );
}

/// A parameter whose alarm has a context that defines no alarm.
///
/// # Arguments
///
/// * `default` - The DefaultAlarm, or "" for none.
/// * `attrs`   - The ContextAlarm's attributes, written out.
/// * `context` - What the ContextAlarm has before its ContextMatch.
///
/// # Returns
///
/// What the SpaceSystem holds.
fn alarmed(default: &str, attrs: &str, context: &str) -> String {
    format!(
        r#" <TelemetryMetaData>
  <ParameterTypeSet>
   <IntegerParameterType name="U8" signed="false">
    <IntegerDataEncoding sizeInBits="8"/>
   </IntegerParameterType>
   <IntegerParameterType name="T" signed="false">
    <IntegerDataEncoding sizeInBits="8"/>
    {default}
    <ContextAlarmList>
     <ContextAlarm{attrs}>
      {context}
      <ContextMatch>
       <Comparison parameterRef="m" value="1"/>
      </ContextMatch>
     </ContextAlarm>
    </ContextAlarmList>
   </IntegerParameterType>
  </ParameterTypeSet>
  <ParameterSet>
   <Parameter name="m" parameterTypeRef="U8"/>
   <Parameter name="t" parameterTypeRef="T"/>
  </ParameterSet>
  <ContainerSet>
   <SequenceContainer name="Packet">
    <EntryList>
     <ParameterRefEntry parameterRef="m"/>
     <ParameterRefEntry parameterRef="t"/>
    </EntryList>
   </SequenceContainer>
  </ContainerSet>
 </TelemetryMetaData>"#
    )
}

/// Alarm conditions: a warning above 10.
const RANGES: &str = r#"<StaticAlarmRanges rangeForm="outside">
       <WarningRange minInclusive="0" maxInclusive="10"/>
      </StaticAlarmRanges>"#;

/// A DefaultAlarm with those conditions, raised after two violations and
/// cleared after two conforming samples.
///
/// # Returns
///
/// The DefaultAlarm.
fn default_alarm() -> String {
    format!(
        r#"<DefaultAlarm minViolations="2" minConformance="2">
      {RANGES}
    </DefaultAlarm>"#
    )
}

/// The readings of the open points the alarm tests meet.
const ALARM_READINGS: &str = "alarm-context-count:one-count";

#[test]
fn a_1_2_empty_context_alarm_is_no_alarm() {
    // A 1.2 ContextAlarm that defines no alarm is kept as it is, with no
    // option: the 1.3 document is the same (the user, Q-eca-1,
    // 2026-12-31; contradictory 82 settled first-active).
    let text = alarmed(&default_alarm(), "", "");
    same(
        &doc(NS12, &text),
        &doc(NS13, &text),
        &["--dump-model", "--resolve-open", ALARM_READINGS],
    );
}

/// Gives the level of `t` in each of some packets of an [`alarmed`]
/// document with a second context after the first, a critical where `t`
/// is above 20 when `m` is 1, read with the run-time codec, a 1.2
/// document converted to 1.3 first as the `tcs-xtce` command does.
///
/// # Arguments
///
/// * `ns`       - The XTCE namespace.
/// * `readings` - The readings of the open points, as `--resolve-open`
///                takes them.
/// * `packets`  - Each packet's `m` and `t`.
///
/// # Returns
///
/// Each level, as text.
fn levels(ns: &str, readings: &str, packets: &[[u8; 2]]) -> Vec<String> {
    use std::path::Path;
    use tcsxtce_parse::dynxtce::{self, Resolutions};
    use tcsxtce_parse::model::DocumentName;
    use tcsxtce_parse::Document;
    let critical = r#"<ContextAlarm>
      <StaticAlarmRanges rangeForm="outside">
       <CriticalRange minInclusive="0" maxInclusive="20"/>
      </StaticAlarmRanges>
      <ContextMatch>
       <Comparison parameterRef="m" value="1"/>
      </ContextMatch>
     </ContextAlarm>
    </ContextAlarmList>"#;
    let text = doc(ns, &alarmed(&default_alarm(), "", ""))
        .replace("</ContextAlarmList>", critical);
    let r = Resolutions::parse([readings]).unwrap();
    let file = Path::new("d.xtce");
    let read = tcs_xtce::older::read(text.as_bytes(), file, &r, false)
        .unwrap_or_else(|e| panic!("{readings}: {e}"));
    let d = match read {
        Some(o) => o.doc,
        None => Document::read_at(text.as_bytes(), Some(file), &r).unwrap(),
    };
    let m = dynxtce::Mission::from_documents_with(
        &[(DocumentName::file(file), d)],
        &r,
    )
    .unwrap_or_else(|e| panic!("{readings}: {e:?}"));
    let p = m.container(m.top(), "/Demo/Packet").unwrap();
    let mut out = Vec::new();
    for data in packets {
        let mut scratch = m.scratch();
        m.unpack(p, data, &mut scratch).unwrap();
        m.alarms(&scratch, |_: &str, _: &[u32], l| out.push(format!("{l:?}")))
            .unwrap();
    }
    out
}

#[test]
fn a_1_2_empty_context_alarm_gives_no_alarm_where_it_holds() {
    // Q-eca-1 (the user, 2026-12-31): a 1.2 ContextAlarm that defines no
    // alarm gives what an empty 1.3 one gives. Its context holds where
    // m is 1, and, as the first context whose criteria hold judges the
    // value (contradictory 82), it gives no alarm: neither the next
    // context, which gives a critical above 20, nor the DefaultAlarm, a
    // warning above 10, is tried. Where m isn't 1 the default judges.
    let packets = [[1, 12], [1, 25], [0, 12]];
    let want = ["Some(Normal)", "Some(Normal)", "Some(Warning)"];
    assert_eq!(levels(NS12, ALARM_READINGS, &packets), want);
    assert_eq!(levels(NS13, ALARM_READINGS, &packets), want);
}

#[test]
fn a_1_2_empty_context_alarm_without_a_default_reads_by_default() {
    // A 1.2 ContextAlarm that defines no alarm, with no default: its
    // one context and no default meet context-none-active (incomplete
    // 42), which is given a reading so that the document is read.
    let text = alarmed("", "", "");
    same(
        &doc(NS12, &text),
        &doc(NS13, &text),
        &[
            "--dump-model",
            "--resolve-open",
            "context-none-active:normal",
        ],
    );
}

#[test]
fn a_1_2_julian_year_offset_reads_as_seconds() {
    let assoc = |ns: &str, attrs: &str| {
        doc(
            ns,
            &format!(
                r#" <TelemetryMetaData>
  <ParameterTypeSet>
   <IntegerParameterType name="U8" signed="false">
    <IntegerDataEncoding sizeInBits="8"/>
   </IntegerParameterType>
  </ParameterTypeSet>
  <ParameterSet>
   <Parameter name="t" parameterTypeRef="U8"/>
   <Parameter name="n" parameterTypeRef="U8"/>
  </ParameterSet>
  <ContainerSet>
   <SequenceContainer name="Packet">
    <EntryList>
     <ParameterRefEntry parameterRef="t"/>
     <ParameterRefEntry parameterRef="n">
      <TimeAssociation parameterRef="t"{attrs}/>
     </ParameterRefEntry>
    </EntryList>
   </SequenceContainer>
  </ContainerSet>
 </TelemetryMetaData>"#
            ),
        )
    };
    same(
        &assoc(NS12, r#" offset="0.5" unit="julianYear""#),
        &assoc(NS13, r#" offset="15778800" unit="seconds""#),
        &["--dump-model"],
    );
}

#[test]
fn a_1_2_picoseconds_change_rate_reads_as_1_3() {
    let time = |ns: &str, units: &str| {
        doc(
            ns,
            &format!(
                r#" <TelemetryMetaData>
  <ParameterTypeSet>
   <RelativeTimeParameterType name="D">
    <Encoding>
     <FloatDataEncoding sizeInBits="32"/>
    </Encoding>
    <DefaultAlarm>
     <ChangePerSecondAlarmRanges timeUnits="{units}" rangeForm="outside">
      <WarningRange minInclusive="0" maxInclusive="1"/>
     </ChangePerSecondAlarmRanges>
    </DefaultAlarm>
   </RelativeTimeParameterType>
  </ParameterTypeSet>
  <ParameterSet>
   <Parameter name="d" parameterTypeRef="D"/>
  </ParameterSet>
  <ContainerSet>
   <SequenceContainer name="Packet">
    <EntryList>
     <ParameterRefEntry parameterRef="d"/>
    </EntryList>
   </SequenceContainer>
  </ContainerSet>
 </TelemetryMetaData>"#
            ),
        )
    };
    same(
        &time(NS12, "picoSeconds"),
        &time(NS13, "picoseconds"),
        &[
            "--dump-model",
            "--resolve-open",
            "change-too-few:normal,change-sign:signed",
        ],
    );
}

/// A packet of one parameter of an aggregate type of two 8-bit members,
/// each with an initial value.
///
/// # Arguments
///
/// * `ns` - The XTCE namespace.
/// * `y`  - The initialValue of the member y, as written.
///
/// # Returns
///
/// The document.
fn pair(ns: &str, y: &str) -> String {
    doc(
        ns,
        &format!(
            r#"<TelemetryMetaData>
 <ParameterTypeSet>
  <IntegerParameterType name="U8" signed="false" sizeInBits="8">
   <IntegerDataEncoding sizeInBits="8"/>
  </IntegerParameterType>
  <AggregateParameterType name="Pair">
   <MemberList>
    <Member name="x" typeRef="U8" initialValue="1"/>
    <Member name="y" typeRef="U8" initialValue="{y}"/>
   </MemberList>
  </AggregateParameterType>
 </ParameterTypeSet>
 <ParameterSet>
  <Parameter name="p" parameterTypeRef="Pair"/>
 </ParameterSet>
 <ContainerSet>
  <SequenceContainer name="Packet">
   <EntryList>
    <ParameterRefEntry parameterRef="p"/>
   </EntryList>
  </SequenceContainer>
 </ContainerSet>
</TelemetryMetaData>"#
        ),
    )
}

#[test]
fn a_1_2_members_hexadecimal_initial_value_reads_as_its_value() {
    // XTCE 1.2 allows 0x, 0o and 0b in an integer member's initialValue
    // (1213-055), which XTCE 1.3's schema refuses.
    same(&pair(NS12, "0x02"), &pair(NS13, "2"), &["--dump-model"]);
}

/// A relative time of seconds as a 64-bit float, with a warning range
/// in the units given.
///
/// # Arguments
///
/// * `ns`    - The XTCE namespace.
/// * `units` - The timeUnits of its StaticAlarmRanges.
///
/// # Returns
///
/// The document.
fn time_alarm(ns: &str, units: &str) -> String {
    doc(
        ns,
        &format!(
            r#"<TelemetryMetaData>
 <ParameterTypeSet>
  <RelativeTimeParameterType name="Ps">
   <Encoding>
    <FloatDataEncoding sizeInBits="64"/>
   </Encoding>
   <DefaultAlarm>
    <StaticAlarmRanges rangeForm="inside" timeUnits="{units}">
     <WarningRange minInclusive="1" maxInclusive="2"/>
    </StaticAlarmRanges>
   </DefaultAlarm>
  </RelativeTimeParameterType>
 </ParameterTypeSet>
 <ParameterSet>
  <Parameter name="ps" parameterTypeRef="Ps"/>
 </ParameterSet>
 <ContainerSet>
  <SequenceContainer name="Packet">
   <EntryList>
    <ParameterRefEntry parameterRef="ps"/>
   </EntryList>
  </SequenceContainer>
 </ContainerSet>
</TelemetryMetaData>"#
        ),
    )
}

#[test]
fn a_1_2_static_time_alarms_picoseconds_reads() {
    // XTCE 1.2 spells picoseconds picoSeconds in a time alarm's static
    // ranges as in its change-per-second ones.
    same(
        &time_alarm(NS12, "picoSeconds"),
        &time_alarm(NS13, "picoseconds"),
        &["--dump-containers"],
    );
}

#[test]
fn a_1_2_prefixed_integer_reads_as_its_value() {
    // An integer argument type's initial value, which 1.2 lets be written
    // with a prefix, is written in decimal by the conversion.
    let text = |ns: &str, init: &str| {
        doc(
            ns,
            &format!(
                r#" <CommandMetaData>
  <ArgumentTypeSet>
   <IntegerArgumentType name="A8" signed="false" initialValue="{init}">
    <IntegerDataEncoding sizeInBits="8"/>
   </IntegerArgumentType>
  </ArgumentTypeSet>
  <MetaCommandSet>
   <MetaCommand name="Cmd">
    <ArgumentList>
     <Argument name="x" argumentTypeRef="A8"/>
    </ArgumentList>
    <CommandContainer name="CmdC">
     <EntryList>
      <ArgumentRefEntry argumentRef="x"/>
     </EntryList>
    </CommandContainer>
   </MetaCommand>
  </MetaCommandSet>
 </CommandMetaData>"#
            ),
        )
    };
    for (older, newer) in [("0x1F", "31"), ("0o17", "15"), ("0b101", "5")] {
        same(&text(NS12, older), &text(NS13, newer), &["--dump-commands"]);
    }
}

#[test]
fn a_1_2_containers_own_bit_order_is_refused() {
    container_order(NS12, &[]);
}

/// A packet of a field repeated with a Count of 2.
///
/// # Arguments
///
/// * `offset` - The RepeatEntry's Offset, written out, or "" for none.
///
/// # Returns
///
/// What the SpaceSystem holds.
fn repeated(offset: &str) -> String {
    counted("<FixedValue>2</FixedValue>", offset)
}

/// A packet of a field repeated, with an 8-bit parameter n that a count
/// may name.
///
/// # Arguments
///
/// * `count`  - The RepeatEntry's Count's content, written out.
/// * `offset` - The RepeatEntry's Offset, written out, or "" for none.
///
/// # Returns
///
/// What the SpaceSystem holds.
fn counted(count: &str, offset: &str) -> String {
    format!(
        r#" <TelemetryMetaData>
  <ParameterTypeSet>
   <IntegerParameterType name="U8" signed="false">
    <IntegerDataEncoding sizeInBits="8"/>
   </IntegerParameterType>
  </ParameterTypeSet>
  <ParameterSet>
   <Parameter name="n" parameterTypeRef="U8"/>
   <Parameter name="v" parameterTypeRef="U8"/>
  </ParameterSet>
  <ContainerSet>
   <SequenceContainer name="Packet">
    <EntryList>
     <ParameterRefEntry parameterRef="n"/>
     <ParameterRefEntry parameterRef="v">
      <RepeatEntry>
       <Count>{count}</Count>{offset}
      </RepeatEntry>
     </ParameterRefEntry>
    </EntryList>
   </SequenceContainer>
  </ContainerSet>
 </TelemetryMetaData>"#
    )
}

#[test]
fn a_1_2_repeat_without_an_offset_is_refused_by_default() {
    // XTCE 1.2 gives a RepeatEntry's Offset no default (undefined 182).
    let text = doc(NS12, &repeated(""));
    refused(
        &text,
        &["--dump-containers"],
        "repeat-offset-12",
        &["contiguous"],
    );
}

#[test]
fn a_1_2_repeat_without_an_offset_reads_as_contiguous() {
    let opts = [
        "--dump-containers",
        "--resolve-open",
        "repeat-offset-12:contiguous,repeat-count-12:count-all",
    ];
    same(&doc(NS12, &repeated("")), &doc(NS13, &repeated("")), &opts);
}

#[test]
fn a_1_2_repeat_with_an_offset_reads_as_1_3() {
    let offset = "\n       <Offset><FixedValue>8</FixedValue></Offset>";
    same(
        &doc(NS12, &repeated(offset)),
        &doc(NS13, &repeated(offset)),
        &[
            "--dump-containers",
            "--resolve-open",
            "repeat-count-12:count-all",
        ],
    );
}

/// An Offset of 8 bits, written out.
const OFFSET_8: &str = "\n       <Offset><FixedValue>8</FixedValue></Offset>";

#[test]
fn a_1_2_repeat_count_is_refused_by_default() {
    // XTCE 1.2's Count fits the number of entries and the number of
    // repeats after the first (contradictory 15).
    refused(
        &doc(NS12, &repeated(OFFSET_8)),
        &["--dump-containers"],
        "repeat-count-12",
        &["count-all", "count-extra"],
    );
}

#[test]
fn a_1_2_repeat_count_of_repeats_after_the_first_gains_one() {
    // Under count-extra, a 1.2 Count is one more entry than 1.3's: a
    // FixedValue, and a DynamicValue's intercept, with a LinearAdjustment
    // or without one.  A DiscreteLookupList, which needs a defaultValue
    // 1.2 can't give (v12-lookup-default), is tested in tcs-xtce-schema's
    // convert.rs.
    let opts = [
        "--dump-containers",
        "--resolve-open",
        "repeat-count-12:count-extra",
    ];
    let n = r#"<ParameterInstanceRef parameterRef="n"/>"#;
    for (older, newer) in [
        (
            "<FixedValue>2</FixedValue>".to_string(),
            "<FixedValue>3</FixedValue>".to_string(),
        ),
        (
            format!("<DynamicValue>{n}</DynamicValue>"),
            format!(
                r#"<DynamicValue>{n}<LinearAdjustment slope="1"
                intercept="1"/></DynamicValue>"#
            ),
        ),
        (
            format!(
                r#"<DynamicValue>{n}<LinearAdjustment slope="2"
                intercept="0.5"/></DynamicValue>"#
            ),
            format!(
                r#"<DynamicValue>{n}<LinearAdjustment slope="2"
                intercept="1.5"/></DynamicValue>"#
            ),
        ),
    ] {
        same(
            &doc(NS12, &counted(&older, OFFSET_8)),
            &doc(NS13, &counted(&newer, OFFSET_8)),
            &opts,
        );
    }
}

/// A command whose one argument is an aggregate of two 8-bit members.
///
/// # Arguments
///
/// * `init` - The first member's initialValue, written out, or "" for
///            none.
///
/// # Returns
///
/// What the SpaceSystem holds.
fn aggregate_argument(init: &str) -> String {
    format!(
        r#" <CommandMetaData>
  <ArgumentTypeSet>
   <IntegerArgumentType name="A8" signed="false">
    <IntegerDataEncoding sizeInBits="8"/>
   </IntegerArgumentType>
   <AggregateArgumentType name="Pair">
    <MemberList>
     <Member name="x" typeRef="A8"{init}/>
     <Member name="y" typeRef="A8"/>
    </MemberList>
   </AggregateArgumentType>
  </ArgumentTypeSet>
  <MetaCommandSet>
   <MetaCommand name="Cmd">
    <ArgumentList>
     <Argument name="p" argumentTypeRef="Pair"/>
    </ArgumentList>
    <CommandContainer name="CmdC">
     <EntryList>
      <ArgumentRefEntry argumentRef="p"/>
     </EntryList>
    </CommandContainer>
   </MetaCommand>
  </MetaCommandSet>
 </CommandMetaData>"#
    )
}

#[test]
fn a_1_2_argument_members_initial_value_is_refused_by_default() {
    // XTCE 1.2 says a member's initialValue gives parameters' initial
    // values (undefined 181).
    let text = doc(NS12, &aggregate_argument(r#" initialValue="3""#));
    refused(
        &text,
        &["--dump-commands"],
        "member-initial-argument-12",
        &["applied"],
    );
}

#[test]
fn a_1_2_argument_members_initial_value_reads_as_1_3_when_applied() {
    let init = r#" initialValue="3""#;
    let opts = [
        "--dump-commands",
        "--resolve-open",
        "member-initial-argument-12:applied",
    ];
    same(
        &doc(NS12, &aggregate_argument(init)),
        &doc(NS13, &aggregate_argument(init)),
        &opts,
    );
}

#[test]
fn a_1_2_argument_member_without_an_initial_value_reads_as_1_3() {
    same(
        &doc(NS12, &aggregate_argument("")),
        &doc(NS13, &aggregate_argument("")),
        &["--dump-commands"],
    );
}

/// A command that, once complete, sets a local parameter to a
/// Derivation: in XTCE 1.2 the TriggeredMathOperationType it must be,
/// with a trigger on an update of Flag and the output Out; in XTCE 1.3
/// the same expression alone.
///
/// # Arguments
///
/// * `ns`      - The XTCE namespace.
/// * `operand` - The Derivation's first operand, written out.
///
/// # Returns
///
/// The document.
fn set_derivation(ns: &str, operand: &str) -> String {
    let (typed, trigger) = if ns == NS12 {
        (
            concat!(
                r#" xsi:type="TriggeredMathOperationType""#,
                r#" outputParameterRef="Out""#
            ),
            r#"
       <TriggerSet>
        <OnParameterUpdateTrigger parameterRef="Flag"/>
       </TriggerSet>"#,
        )
    } else {
        ("", "")
    };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<SpaceSystem xmlns="{ns}"
    xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" name="Demo">
 <TelemetryMetaData>
  <ParameterTypeSet>
   <IntegerParameterType name="U8" signed="false">
    <IntegerDataEncoding sizeInBits="8"/>
   </IntegerParameterType>
   <FloatParameterType name="R" sizeInBits="64">
    <FloatDataEncoding sizeInBits="64"/>
   </FloatParameterType>
  </ParameterTypeSet>
  <ParameterSet>
   <Parameter name="Flag" parameterTypeRef="U8"/>
   <Parameter name="Mode" parameterTypeRef="R">
    <ParameterProperties dataSource="local"/>
   </Parameter>
   <Parameter name="Out" parameterTypeRef="R">
    <ParameterProperties dataSource="derived"/>
   </Parameter>
  </ParameterSet>
 </TelemetryMetaData>
 <CommandMetaData>
  <ArgumentTypeSet>
   <IntegerArgumentType name="A8" signed="false" initialValue="0">
    <IntegerDataEncoding sizeInBits="8"/>
   </IntegerArgumentType>
  </ArgumentTypeSet>
  <MetaCommandSet>
   <MetaCommand name="Fire">
    <ArgumentList>
     <Argument name="a" argumentTypeRef="A8"/>
    </ArgumentList>
    <CommandContainer name="FirePacket">
     <EntryList>
      <ArgumentRefEntry argumentRef="a"/>
     </EntryList>
    </CommandContainer>
    <ParameterToSetList>
     <ParameterToSet parameterRef="Mode">
      <Derivation{typed}>
       {operand}
       <ValueOperand>3</ValueOperand>
       <Operator>+</Operator>{trigger}
      </Derivation>
     </ParameterToSet>
    </ParameterToSetList>
   </MetaCommand>
  </MetaCommandSet>
 </CommandMetaData>
</SpaceSystem>
"#
    )
}

#[test]
fn a_1_2_set_derivation_reads_as_1_3_without_its_trigger() {
    // The document is valid XTCE 1.2, which gives a Derivation only as
    // a TriggeredMathOperationType through xsi:type (undefined 183): a
    // ParameterToSet's Derivation is evaluated once the command is
    // verified, so its TriggerSet is left out, with no option.
    let op = "<ValueOperand>2</ValueOperand>";
    same(
        &set_derivation(NS12, op),
        &set_derivation(NS13, op),
        &["--dump-model"],
    );
}

#[test]
fn a_1_2_set_derivations_own_operand_is_calibrated() {
    // XTCE 1.2 calls ThisParameterOperand the calibrator's value, which
    // can't be the raw value (1.2 schema, line 2723), and XTCE 1.3 reads
    // it as the target's calibrated value (1213-105; ambiguous 5): the
    // operand is kept, with no option, under the defaults and
    // all:tcsxtce-0, whose raw reading is gone.
    let this = "<ThisParameterOperand/>";
    for opts in [
        &["--dump-model"][..],
        &["--dump-model", "--resolve-open", "all:tcsxtce-0"][..],
    ] {
        same(
            &set_derivation(NS12, this),
            &set_derivation(NS13, this),
            opts,
        );
    }
}

/// A packet of one string of 4 bytes, with a characterWidth.
///
/// # Arguments
///
/// * `width`    - The type's characterWidth.
/// * `encoding` - The StringDataEncoding's encoding.
///
/// # Returns
///
/// What the SpaceSystem holds.
fn wide(width: &str, encoding: &str) -> String {
    format!(
        r#" <TelemetryMetaData>
  <ParameterTypeSet>
   <StringParameterType name="S" characterWidth="{width}">
    <StringDataEncoding encoding="{encoding}">
     <SizeInBits>
      <Fixed><FixedValue>32</FixedValue></Fixed>
      <TerminationChar>00</TerminationChar>
     </SizeInBits>
    </StringDataEncoding>
   </StringParameterType>
  </ParameterTypeSet>
  <ParameterSet>
   <Parameter name="s" parameterTypeRef="S"/>
  </ParameterSet>
  <ContainerSet>
   <SequenceContainer name="Packet">
    <EntryList>
     <ParameterRefEntry parameterRef="s"/>
    </EntryList>
   </SequenceContainer>
  </ContainerSet>
 </TelemetryMetaData>"#
    )
}

#[test]
fn a_1_2_character_width_an_encoding_exceeds_is_refused_by_default() {
    // XTCE 1.2 doesn't say whether characterWidth limits a value's
    // characters (undefined 180); UTF-8 codes characters beyond both
    // widths, and Windows-1252 codes U+20AC, beyond 8 bits.
    for (width, encoding) in [
        ("8", "UTF-8"),
        ("16", "UTF-8"),
        ("16", "UTF-16"),
        ("8", "Windows-1252"),
    ] {
        let text = doc(NS12, &wide(width, encoding));
        refused(
            &text,
            &["--dump-containers"],
            "character-width-12",
            &["hint"],
        );
    }
}

#[test]
fn a_1_2_character_width_an_encoding_fits_reads_as_1_3() {
    for (width, encoding) in [
        ("8", "US-ASCII"),
        ("8", "ISO-8859-1"),
        ("16", "Windows-1252"),
    ] {
        same(
            &doc(NS12, &wide(width, encoding)),
            &doc(NS13, &wide(width, encoding)),
            &["--dump-containers"],
        );
    }
}

#[test]
fn a_1_2_character_width_reads_as_1_3_as_a_hint() {
    let opts = [
        "--dump-containers",
        "--resolve-open",
        "character-width-12:hint",
    ];
    same(
        &doc(NS12, &wide("8", "UTF-8")),
        &doc(NS13, &wide("8", "UTF-8")),
        &opts,
    );
}

#[test]
fn a_1_2_character_width_as_a_limit_is_not_built() {
    let (status, _, err) = cli(
        &doc(NS12, &wide("8", "UTF-8")),
        &[
            "--dump-containers",
            "--resolve-open",
            "character-width-12:limit",
        ],
    );
    assert_ne!(status, 0, "{err}");
    assert!(err.contains("character-width-12:limit"), "{err}");
    assert!(err.contains("is not implemented yet"), "{err}");
    assert!(err.contains("undefined 180"), "{err}");
}

/// A parameter with a DefaultAlarm of the attributes given and a warning
/// above 10.
///
/// # Arguments
///
/// * `attrs` - The DefaultAlarm's attributes, written out.
///
/// # Returns
///
/// What the SpaceSystem holds.
fn with_default_alarm(attrs: &str) -> String {
    format!(
        r#" <TelemetryMetaData>
  <ParameterTypeSet>
   <IntegerParameterType name="T" signed="false">
    <IntegerDataEncoding sizeInBits="8"/>
    <DefaultAlarm{attrs}>
     {RANGES}
    </DefaultAlarm>
   </IntegerParameterType>
  </ParameterTypeSet>
  <ParameterSet>
   <Parameter name="t" parameterTypeRef="T"/>
  </ParameterSet>
  <ContainerSet>
   <SequenceContainer name="Packet">
    <EntryList>
     <ParameterRefEntry parameterRef="t"/>
    </EntryList>
   </SequenceContainer>
  </ContainerSet>
 </TelemetryMetaData>"#
    )
}

#[test]
fn a_1_2_alarm_without_min_conformance_takes_min_violations() {
    // Contradictory 26: XTCE 1.2 gives minConformance no default, and its
    // annotation says an absent one is minViolations (1.2 schema, lines
    // 5421, 5444 and 5446), which nothing in 1.2 contradicts; so a 1.2
    // alarm reads with no option, by default, as the 1.3 alarm that
    // writes minConformance as its minViolations, not refused as
    // min-conformance:reject refuses the 1.3 one.
    same(
        &doc(NS12, &with_default_alarm(r#" minViolations="3""#)),
        &doc(
            NS13,
            &with_default_alarm(r#" minViolations="3" minConformance="3""#),
        ),
        &["--dump-model"],
    );
    refused(
        &doc(NS13, &with_default_alarm(r#" minViolations="3""#)),
        &["--dump-model"],
        "min-conformance",
        &["one", "min-violations"],
    );
}

/// A packet of two 8-bit values, the second included where the first
/// compares as `value` says.
///
/// # Arguments
///
/// * `value` - The Comparison's value.
///
/// # Returns
///
/// What the SpaceSystem holds.
fn compared(value: &str) -> String {
    format!(
        r#" <TelemetryMetaData>
  <ParameterTypeSet>
   <IntegerParameterType name="U8" signed="false">
    <IntegerDataEncoding sizeInBits="8"/>
   </IntegerParameterType>
  </ParameterTypeSet>
  <ParameterSet>
   <Parameter name="a" parameterTypeRef="U8"/>
   <Parameter name="b" parameterTypeRef="U8"/>
  </ParameterSet>
  <ContainerSet>
   <SequenceContainer name="Packet">
    <EntryList>
     <ParameterRefEntry parameterRef="a"/>
     <ParameterRefEntry parameterRef="b">
      <IncludeCondition>
       <Comparison parameterRef="a" value="{value}"/>
      </IncludeCondition>
     </ParameterRefEntry>
    </EntryList>
   </SequenceContainer>
  </ContainerSet>
 </TelemetryMetaData>"#
    )
}

#[test]
fn a_1_2_prefixed_comparison_value_is_refused_by_default() {
    // XTCE 1.2's ComparisonType allows 0x, 0o and 0b while its value is
    // an xs:integer (contradictory 46).
    let text = doc(NS12, &compared("0x1F"));
    refused(
        &text,
        &["--dump-containers"],
        "integer-prefix-12",
        &["prefixed"],
    );
}

#[test]
fn a_1_2_prefixed_comparison_value_reads_in_base_10_under_prefixed() {
    for flag in ["integer-prefix-12:prefixed", "all:tcsxtce-0"] {
        for (older, newer) in [("0x1F", "31"), ("0o17", "15"), ("0B101", "5")] {
            same(
                &doc(NS12, &compared(older)),
                &doc(NS13, &compared(newer)),
                &["--dump-containers", "--resolve-open", flag],
            );
        }
    }
}

#[test]
fn a_1_3_prefixed_comparison_value_is_invalid() {
    // XTCE 1.3 says "base 10 form": no reading reads a prefix. The
    // container holds the error, which is raised where it is used.
    let text = doc(NS13, &compared("0x1F"));
    for flags in [&[][..], &["--resolve-open", "all:tcsxtce-0"][..]] {
        let mut args = vec!["--dump-containers"];
        args.extend_from_slice(flags);
        let (_, out, err) = cli(&text, &args);
        let said = format!("{out}{err}");
        assert!(said.contains("integer '0x1F' has a 0x prefix"), "{said}");
        assert!(said.contains("as 31"), "{said}");
    }
}
