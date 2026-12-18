//! Tests of the points where XTCE 1.2 is open or means something XTCE 1.3
//! says otherwise, met in reading a 1.2 document: each open point is
//! refused under `reject`, its default, where its readings differ, and
//! read by each reading as the hand-written 1.3 equivalent is; each
//! difference with a 1.3 equivalent reads as that equivalent does.
//!
//! The conversion needs OMG's XTCE schemas, which `make test-rust` fetches
//! into references/ first.

use tcs_xtce::cli::run;

/// The namespace of XTCE 1.2.
const NS12: &str = "http://www.omg.org/spec/XTCE/20180204";

/// The namespace of XTCE 1.3.
const NS13: &str = "http://www.omg.org/spec/XTCE/20250214";

/// A document: a SpaceSystem in a namespace, holding some XTCE.
///
/// # Arguments
///
/// * `ns`     - The XTCE namespace.
/// * `inside` - What the SpaceSystem holds.
///
/// # Returns
///
/// The document.
fn doc(ns: &str, inside: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <SpaceSystem xmlns=\"{ns}\" name=\"Demo\">\n{inside}\n\
         </SpaceSystem>\n"
    )
}

/// Runs the command line on a document, dumping something.
///
/// # Arguments
///
/// * `text` - The document.
/// * `opts` - Options before the file, the dump option among them.
///
/// # Returns
///
/// The exit status, standard output and standard error.
fn cli(text: &str, opts: &[&str]) -> (i32, String, String) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("mission.xtce");
    std::fs::write(&path, text).unwrap();
    let mut argv: Vec<String> = opts.iter().map(|o| o.to_string()).collect();
    argv.push(path.to_string_lossy().into_owned());
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let status = run(&argv, &mut out, &mut err);
    (
        status,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

/// Checks that a 1.2 document is refused by default, naming a point.
///
/// # Arguments
///
/// * `text`    - The 1.2 document.
/// * `opts`    - Options before the file.
/// * `tag`     - The point's tag, which the refusal must name.
/// * `offered` - The readings the refusal must offer; none for a point
///               tcs-xtce has no reading of, which it must say.
fn refused(text: &str, opts: &[&str], tag: &str, offered: &[&str]) {
    let (status, _, err) = cli(text, opts);
    assert_eq!(status, 1, "{err}");
    assert!(err.contains(&format!("{tag}:reject")), "{err}");
    if offered.is_empty() {
        assert!(err.contains("tcs-xtce has no reading of it"), "{err}");
    }
    for r in offered {
        assert!(err.contains(r), "{err}");
    }
}

/// Checks that a 1.2 document reads as its 1.3 equivalent does.
///
/// # Arguments
///
/// * `older` - The 1.2 document.
/// * `newer` - The 1.3 equivalent.
/// * `opts`  - Options before the file, for both.
fn same(older: &str, newer: &str, opts: &[&str]) {
    let a = cli(older, opts);
    let b = cli(newer, opts);
    assert_eq!(a.0, 0, "{}", a.2);
    assert_eq!(a, b);
}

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
            "v12-crc-offset:zero-offset",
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
                "v12-crc-width:from-polynomial",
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
    same(
        &doc(NS12, &string(BY_COUNT, "")),
        &doc(NS13, &string(BY_COUNT, TERMINATOR)),
        &[
            "--dump-containers",
            "--resolve-open",
            "v12-variable-string:terminator-00",
        ],
    );
}

#[test]
fn a_1_2_string_with_both_ends_reads_by_its_leading_size() {
    // 1.2 says the terminator has no function beside a size tag, so
    // reject reads it.
    same(
        &doc(
            NS12,
            &string(BY_COUNT, &format!("{LEADING}\n      {TERMINATOR}")),
        ),
        &doc(NS13, &string(BY_COUNT, LEADING)),
        &["--dump-containers"],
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
