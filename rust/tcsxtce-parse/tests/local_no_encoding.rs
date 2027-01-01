//! A local parameter whose type has no data encoding, which no packet
//! lays out, needs none: XTCE 1.3's BaseDataType says an encoding is
//! needed only for a value telemetered in some form, and 660.1-G-2 5.10
//! calls such a parameter a session variable. A meta-command's
//! ParameterToSet, or a verifier's comparison, may name one, and the
//! values the type's own attributes give are its values. Laid out in a
//! packet, one is still refused under `--resolve-open no-encoding`
//! (incomplete 3); read raw, under `--resolve-open raw-no-encoding`
//! (incomplete 31).

use std::collections::BTreeMap;

use tcsxtce_parse::dynxtce::{
    numbered, CvtError, Datum, Mission, Options, Origin, SetValue, Time,
};
use tcsxtce_parse::model::Condition;
use tcsxtce_parse::resolve::Resolutions;
use tcsxtce_parse::setting::Spelling;

/// Makes a document: SpaceSystem `Sat`, with local parameters of types
/// without a data encoding, `Count` (an unsigned integer), `Level` (a
/// float), `Ready` (a boolean), `Mode` (an enumeration), `Name` (a string
/// of printable ASCII characters), `Free` (a string of any characters),
/// `Blob`
/// (binary data), `Span` (a relative time), `At` (an absolute time),
/// `Rec` (an aggregate of a CountType `n` and a NameType `s`) and `Arr`
/// (an array of three CountTypes), `Coded` (an aggregate of a CountType
/// `n` and an 8-bit integer with an encoding, `e`), and a meta-command
/// `Cmd` of one 8-bit argument.
///
/// # Arguments
///
/// * `entries` - The entries of a container `Tlm`, or empty for none.
/// * `cmd`     - What `Cmd` gives after its CommandContainer.
///
/// # Returns
///
/// The document's XML.
fn doc(entries: &str, cmd: &str) -> String {
    let container = if entries.is_empty() {
        String::new()
    } else {
        format!(
            r#"<ContainerSet><SequenceContainer name="Tlm">
            <EntryList>{entries}</EntryList></SequenceContainer>
            </ContainerSet>"#
        )
    };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<SpaceSystem name="Sat" xmlns="http://www.omg.org/spec/XTCE/20250214">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="CountType" signed="false"
          sizeInBits="8"/>
      <FloatParameterType name="LevelType"/>
      <BooleanParameterType name="ReadyType" oneStringValue="true"
          zeroStringValue="false"/>
      <EnumeratedParameterType name="ModeType">
        <EnumerationList>
          <Enumeration value="0" label="Off"/>
          <Enumeration value="1" label="On"/>
        </EnumerationList></EnumeratedParameterType>
      <StringParameterType name="NameType">
        <SizeRangeInCharacters minInclusive="32" maxInclusive="126"/>
      </StringParameterType>
      <StringParameterType name="FreeType"/>
      <BinaryParameterType name="BlobType"/>
      <RelativeTimeParameterType name="SpanType"/>
      <AbsoluteTimeParameterType name="AtType">
        <ReferenceTime><Epoch>TAI</Epoch></ReferenceTime>
      </AbsoluteTimeParameterType>
      <IntegerParameterType name="E8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
      <AggregateParameterType name="RecType"><MemberList>
        <Member name="n" typeRef="CountType"/>
        <Member name="s" typeRef="NameType"/>
      </MemberList></AggregateParameterType>
      <AggregateParameterType name="CodedType"><MemberList>
        <Member name="n" typeRef="CountType"/>
        <Member name="e" typeRef="E8"/>
      </MemberList></AggregateParameterType>
      <ArrayParameterType name="ArrType" arrayTypeRef="CountType">
        <DimensionList><Dimension>
          <StartingIndex><FixedValue>0</FixedValue></StartingIndex>
          <EndingIndex><FixedValue>2</FixedValue></EndingIndex>
        </Dimension></DimensionList></ArrayParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="Count" parameterTypeRef="CountType">
        <ParameterProperties dataSource="local"/></Parameter>
      <Parameter name="Level" parameterTypeRef="LevelType">
        <ParameterProperties dataSource="local"/></Parameter>
      <Parameter name="Ready" parameterTypeRef="ReadyType">
        <ParameterProperties dataSource="local"/></Parameter>
      <Parameter name="Mode" parameterTypeRef="ModeType">
        <ParameterProperties dataSource="local"/></Parameter>
      <Parameter name="Name" parameterTypeRef="NameType">
        <ParameterProperties dataSource="local"/></Parameter>
      <Parameter name="Free" parameterTypeRef="FreeType">
        <ParameterProperties dataSource="local"/></Parameter>
      <Parameter name="Blob" parameterTypeRef="BlobType">
        <ParameterProperties dataSource="local"/></Parameter>
      <Parameter name="Span" parameterTypeRef="SpanType">
        <ParameterProperties dataSource="local"/></Parameter>
      <Parameter name="At" parameterTypeRef="AtType">
        <ParameterProperties dataSource="local"/></Parameter>
      <Parameter name="Rec" parameterTypeRef="RecType">
        <ParameterProperties dataSource="local"/></Parameter>
      <Parameter name="Coded" parameterTypeRef="CodedType">
        <ParameterProperties dataSource="local"/></Parameter>
      <Parameter name="Arr" parameterTypeRef="ArrType">
        <ParameterProperties dataSource="local"/></Parameter>
    </ParameterSet>
    {container}
  </TelemetryMetaData>
  <CommandMetaData>
    <ArgumentTypeSet>
      <IntegerArgumentType name="A8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
    </ArgumentTypeSet>
    <MetaCommandSet>
      <MetaCommand name="Cmd">
        <ArgumentList><Argument name="Op" argumentTypeRef="A8"
            initialValue="0"/>
        </ArgumentList>
        <CommandContainer name="CmdC"><EntryList>
          <ArgumentRefEntry argumentRef="Op"/>
        </EntryList></CommandContainer>
        {cmd}
      </MetaCommand>
    </MetaCommandSet>
  </CommandMetaData>
</SpaceSystem>
"#
    )
}

/// Makes a ParameterToSetList of one ParameterToSet with a NewValue.
///
/// # Arguments
///
/// * `parameter` - The parameter's name.
/// * `value`     - The NewValue.
///
/// # Returns
///
/// The XML.
fn to_set(parameter: &str, value: &str) -> String {
    format!(
        r#"<ParameterToSetList><ParameterToSet parameterRef="{parameter}">
        <NewValue>{value}</NewValue></ParameterToSet></ParameterToSetList>"#
    )
}

/// Reads a document with every open point at its default but those
/// given: every type is checked, used or not. `Name`, `Free`, `Blob` and
/// `Rec`, which hold strings or binary data that nothing else bounds, are
/// given 16 bytes of room each (`Options::session_room`).
///
/// # Arguments
///
/// * `text`    - The document.
/// * `resolve` - `issue:resolution` entries, as `--resolve-open` takes.
///
/// # Returns
///
/// The mission.
///
/// # Errors
///
/// The error's text, if the document is refused.
fn read(text: &str, resolve: &[&str]) -> Result<Mission, String> {
    read_opts(text, resolve, rooms(&ROOMS))
}

/// The room, in bytes, [`read`] gives each parameter that holds a string
/// or binary data.
const ROOMS: [(&str, usize); 4] = [
    ("/Sat/Name", 16),
    ("/Sat/Free", 16),
    ("/Sat/Blob", 16),
    ("/Sat/Rec", 16),
];

/// Gives session rooms by path.
///
/// # Arguments
///
/// * `given` - Each parameter's path and room in bytes.
///
/// # Returns
///
/// The rooms, as `Options::session_room` takes them.
fn rooms(given: &[(&str, usize)]) -> BTreeMap<String, usize> {
    given.iter().map(|(p, n)| (p.to_string(), *n)).collect()
}

/// Reads a document as [`read`] does, with the session rooms given.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `resolve` - `issue:resolution` entries, as `--resolve-open` takes.
/// * `room`    - The session rooms.
///
/// # Returns
///
/// The mission.
///
/// # Errors
///
/// The error's text, if the document is refused.
fn read_opts(
    text: &str,
    resolve: &[&str],
    room: BTreeMap<String, usize>,
) -> Result<Mission, String> {
    let opts = Options {
        resolve: Resolutions::parse(resolve.iter().copied()).unwrap(),
        session_room: room,
        ..Options::default()
    };
    Mission::read_from_opts(numbered([text.as_bytes()]), &opts)
        .map_err(|e| e.render(Spelling::CommandLine))
}

/// Says whether a refusal is the one `--resolve-open no-encoding` makes
/// of a type without a data encoding laid out in a packet.
///
/// # Arguments
///
/// * `e` - The refusal's text.
///
/// # Returns
///
/// Whether it is.
fn laid_out_refusal(e: &str) -> bool {
    e.contains("a type without a data encoding, laid out in a packet")
        && e.contains("(incomplete 3)")
}

#[test]
fn a_parameter_to_set_may_set_a_local_parameter_without_an_encoding() {
    // A boolean's engineering value is open (ambiguous 22) whether it has
    // an encoding or not: boolean-value:boolean reads it as true or false.
    for (parameter, value, resolve) in [
        ("Count", "4", None),
        ("Level", "2.5", None),
        ("Ready", "true", Some("boolean-value:boolean")),
        ("Mode", "On", None),
    ] {
        let given: Vec<&str> = resolve.into_iter().collect();
        let m = read(&doc("", &to_set(parameter, value)), &given)
            .unwrap_or_else(|e| panic!("{parameter}: {e}"));
        let c = m.meta_command(m.top(), "/Sat/Cmd").unwrap();
        let set = &m.parameters_to_set(c)[0];
        assert_eq!(set.parameter.parameter, format!("/Sat/{parameter}"));
        assert_eq!(set.value, SetValue::Value(value.into()));
    }
}

#[test]
fn a_new_value_outside_the_types_own_values_is_refused() {
    // CountType is 8 bits, unsigned: its own attributes bound it, with no
    // encoding to.
    for value in ["256", "-1"] {
        let e = read(&doc("", &to_set("Count", value)), &[]).unwrap_err();
        assert!(e.contains("NewValue"), "{value}: {e}");
        assert!(!laid_out_refusal(&e), "{value}: {e}");
    }
    let e = read(&doc("", &to_set("Mode", "Standby")), &[]).unwrap_err();
    assert!(e.contains("NewValue"), "{e}");
}

#[test]
fn a_verifier_may_compare_a_local_parameter_without_an_encoding() {
    let cmd = r#"<VerifierSet><CompleteVerifier name="Done">
        <Comparison parameterRef="Count" value="6"/>
        <CheckWindow timeToStartChecking="PT0S"
        timeToStopChecking="PT10S"/></CompleteVerifier>
        </VerifierSet>"#;
    let m = read(&doc("", cmd), &[]).unwrap();
    let c = m.meta_command(m.top(), "/Sat/Cmd").unwrap();
    assert_eq!(m.verifiers(c).len(), 1);
}

#[test]
fn a_local_parameter_without_an_encoding_laid_out_is_still_refused() {
    // Set by a command and laid out in a packet as well: the packet's
    // entry needs an encoding, whichever is compiled first.
    let entry = r#"<ParameterRefEntry parameterRef="Count"/>"#;
    let e = read(&doc(entry, &to_set("Count", "4")), &[]).unwrap_err();
    assert!(laid_out_refusal(&e), "{e}");
    assert!(e.contains("no-encoding"), "{e}");
}

/// Makes a VerifierSet of one CompleteVerifier with one Comparison.
///
/// # Arguments
///
/// * `parameter` - The Comparison's parameterRef.
/// * `value`     - Its value.
/// * `raw`       - Whether it compares the raw value
///                 (`useCalibratedValue="false"`).
///
/// # Returns
///
/// The XML.
fn compared(parameter: &str, value: &str, raw: bool) -> String {
    let raw = if raw {
        r#" useCalibratedValue="false""#
    } else {
        ""
    };
    format!(
        r#"<VerifierSet><CompleteVerifier name="Done">
        <Comparison parameterRef="{parameter}" value="{value}"{raw}/>
        <CheckWindow timeToStartChecking="PT0S"
        timeToStopChecking="PT10S"/></CompleteVerifier>
        </VerifierSet>"#
    )
}

/// Says whether a refusal is the one `--resolve-open raw-no-encoding`
/// makes of a raw comparison of a value without a data encoding.
///
/// # Arguments
///
/// * `e` - The refusal's text.
///
/// # Returns
///
/// Whether it is.
fn raw_refusal(e: &str) -> bool {
    e.contains("a raw comparison (useCalibratedValue=\"false\")")
        && e.contains("has no data encoding, and so no raw value")
        && e.contains("(incomplete 31)")
        && e.contains("--resolve-open raw-no-encoding:reject")
        && e.contains("its other resolution, calibrated-as-raw")
}

/// Gives whether the one comparison of `Cmd`'s one verifier reads its
/// parameter's calibrated value, and the parameter's path.
///
/// # Arguments
///
/// * `m` - The mission.
///
/// # Returns
///
/// The comparison's `calibrated` and its parameter's member path.
fn compared_calibrated(m: &Mission) -> (bool, String) {
    let c = m.meta_command(m.top(), "/Sat/Cmd").unwrap();
    match &m.verifiers(c)[0].condition {
        Condition::Compare { left, .. } => (left.calibrated, left.path.clone()),
        other => panic!("not a comparison: {other:?}"),
    }
}

#[test]
fn calibrated_as_raw_compares_the_calibrated_value() {
    // With no encoding nothing converts between the raw and the
    // calibrated value, and so the raw comparison compares the
    // calibrated one, for a whole value and for an unencoded member.
    let given = ["raw-no-encoding:calibrated-as-raw"];
    for (parameter, value, path) in [
        ("Count", "6", ""),
        ("Level", "2.5", ""),
        ("Coded.n", "6", ".n"),
    ] {
        let m = read(&doc("", &compared(parameter, value, true)), &given)
            .unwrap_or_else(|e| panic!("{parameter}: {e}"));
        assert_eq!(compared_calibrated(&m), (true, path.into()), "{parameter}");
    }
    // A member with an encoding keeps its raw value.
    let m = read(&doc("", &compared("Coded.e", "6", true)), &given).unwrap();
    assert_eq!(compared_calibrated(&m), (false, ".e".into()));
}

#[test]
fn calibrated_as_raw_reads_the_value_as_a_calibrated_one() {
    // The comparison's value is checked as a calibrated comparison's is:
    // CountType is 8 bits, unsigned, and ModeType's values are labels.
    let given = ["raw-no-encoding:calibrated-as-raw"];
    let e =
        read(&doc("", &compared("Count", "256", true)), &given).unwrap_err();
    assert!(!raw_refusal(&e), "{e}");
    let m = read(&doc("", &compared("Mode", "On", true)), &given).unwrap();
    assert_eq!(compared_calibrated(&m), (true, String::new()));
}

#[test]
fn a_raw_comparison_of_one_without_an_encoding_is_refused_as_such() {
    // Its raw value would be what an encoding holds, and it has none; the
    // refusal says so, not that a packet lays it out.
    let e = read(&doc("", &compared("Count", "6", true)), &[]).unwrap_err();
    assert!(raw_refusal(&e), "{e}");
    assert!(e.contains("Count, whose type /Sat/CountType"), "{e}");
    assert!(!laid_out_refusal(&e), "{e}");
}

#[test]
fn a_raw_comparison_of_an_unencoded_member_is_refused() {
    let e = read(&doc("", &compared("Coded.n", "6", true)), &[]).unwrap_err();
    assert!(raw_refusal(&e), "{e}");
    assert!(!laid_out_refusal(&e), "{e}");
    // Its other member has an encoding, and so a raw value.
    read(&doc("", &compared("Coded.e", "6", true)), &[]).unwrap();
}

#[test]
fn strings_times_arrays_and_aggregates_without_encodings_may_be_compared() {
    // A string has the room read states for it; a time holds its seconds;
    // an array's or an aggregate's parts are bounded as they would be
    // alone.
    for (parameter, value, resolve) in [
        ("Name", "abc", None),
        ("Span", "PT5S", None),
        ("At", "2026-01-01T00:00:00Z", None),
        ("Rec.n", "3", None),
        ("Rec.s", "abc", None),
        ("Arr[1]", "3", None),
    ] {
        let given: Vec<&str> = resolve.into_iter().collect();
        let m = read(&doc("", &compared(parameter, value, false)), &given)
            .unwrap_or_else(|e| panic!("{parameter}: {e}"));
        let c = m.meta_command(m.top(), "/Sat/Cmd").unwrap();
        assert_eq!(m.verifiers(c).len(), 1, "{parameter}");
    }
}

#[test]
fn a_parameter_to_set_may_set_a_string_or_a_time_without_an_encoding() {
    for (parameter, value, resolve) in
        [("Name", "abc", None), ("Span", "PT5S", None)]
    {
        let given: Vec<&str> = resolve.into_iter().collect();
        let m = read(&doc("", &to_set(parameter, value)), &given)
            .unwrap_or_else(|e| panic!("{parameter}: {e}"));
        let c = m.meta_command(m.top(), "/Sat/Cmd").unwrap();
        let set = &m.parameters_to_set(c)[0];
        assert_eq!(set.value, SetValue::Value(value.into()), "{parameter}");
    }
}

#[test]
fn an_unbounded_string_or_binary_without_an_encoding_is_refused() {
    // Nothing but an encoding bounds them, and tcs-xtce gives every value
    // its room before it runs: the refusal says what to give the type.
    for (parameter, value, add) in [
        ("Free", "abc", "give the type a data encoding"),
        ("Blob", "0102", "a BinaryDataEncoding with a SizeInBits"),
    ] {
        let text = doc("", &compared(parameter, value, false));
        let e = read_opts(&text, &[], BTreeMap::new()).unwrap_err();
        assert!(e.contains("without a data encoding, whose values"), "{e}");
        assert!(e.contains("nothing bounds"), "{e}");
        assert!(e.contains(add), "{parameter}: {e}");
        assert!(e.contains("session_room"), "{parameter}: {e}");
        assert!(e.contains("dynamic_allocations"), "{parameter}: {e}");
        assert!(!laid_out_refusal(&e), "{e}");
        // A room stated for it bounds it (Q-D5-room).
        read(&text, &[]).unwrap_or_else(|e| panic!("{parameter}: {e}"));
    }
}

#[test]
fn every_unbounded_session_variable_is_refused_when_the_mission_is_read() {
    // None is set or compared: each still needs its room for the table.
    // A SizeRangeInCharacters bounds a string's characters, not its
    // length (contradictory 8), so Name needs room too.
    let e = read_opts(&doc("", ""), &[], BTreeMap::new()).unwrap_err();
    assert!(
        e.contains("parameters /Sat/Name, /Sat/Free, /Sat/Blob, /Sat/Rec have"),
        "{e}"
    );
    assert!(!e.contains("SizeRangeInCharacters"), "{e}");
    assert!(e.contains("session_room"), "{e}");
    assert!(e.contains("dynamic_allocations"), "{e}");
    let e = read_opts(&doc("", ""), &[], rooms(&ROOMS[..3])).unwrap_err();
    assert!(e.contains("parameter /Sat/Rec has"), "{e}");
}

#[test]
fn dynamic_allocations_give_an_unbounded_session_variable_its_room() {
    let opts = Options {
        dynamic_allocations: true,
        ..Options::default()
    };
    let text = doc("", "");
    let m = Mission::read_from_opts(numbered([text.as_bytes()]), &opts)
        .unwrap_or_else(|e| panic!("{}", e.render(Spelling::CommandLine)));
    let cvt = m.cvt().unwrap();
    let free = m.parameter(m.top(), "/Sat/Free").unwrap();
    let long = "x".repeat(100);
    cvt.set(free, Datum::Str(&long), Time(1), Origin::Operator)
        .unwrap();
}

#[test]
fn a_stated_room_bounds_a_session_string_in_bytes() {
    let m = read_opts(
        &doc("", ""),
        &[],
        rooms(&[
            ("/Sat/Name", 4),
            ("/Sat/Free", 4),
            ("/Sat/Blob", 2),
            ("/Sat/Rec", 4),
        ]),
    )
    .unwrap();
    let cvt = m.cvt().unwrap();
    let free = m.parameter(m.top(), "/Sat/Free").unwrap();
    // Four bytes: "ab\u{e9}" is four in UTF-8, "abcde" five.
    cvt.set(free, Datum::Str("ab\u{e9}"), Time(1), Origin::Operator)
        .unwrap();
    let got = cvt.set(free, Datum::Str("abcde"), Time(2), Origin::Operator);
    assert!(matches!(got, Err(CvtError::Set { .. })), "{got:?}");
    let blob = m.parameter(m.top(), "/Sat/Blob").unwrap();
    cvt.set(blob, Datum::Binary(&[1, 2]), Time(3), Origin::Operator)
        .unwrap();
    let got =
        cvt.set(blob, Datum::Binary(&[1, 2, 3]), Time(4), Origin::Operator);
    assert!(matches!(got, Err(CvtError::Set { .. })), "{got:?}");
}

#[test]
fn size_range_in_characters_restricts_the_characters() {
    // Contradictory 8: Name's type allows code points 32 to 126 only.
    let m = read(&doc("", ""), &[]).unwrap();
    let cvt = m.cvt().unwrap();
    let name = m.parameter(m.top(), "/Sat/Name").unwrap();
    cvt.set(name, Datum::Str("Sat 1"), Time(1), Origin::Operator)
        .unwrap();
    for bad in ["\u{e9}", "a\tb"] {
        let got = cvt.set(name, Datum::Str(bad), Time(2), Origin::Operator);
        assert!(matches!(got, Err(CvtError::Set { .. })), "{bad}: {got:?}");
    }
}

#[test]
fn a_stated_room_for_no_parameter_is_refused() {
    let e =
        read_opts(&doc("", ""), &[], rooms(&[("/Sat/Nope", 4)])).unwrap_err();
    assert!(e.contains("session_room names /Sat/Nope"), "{e}");
    assert!(e.contains("no parameter of the mission"), "{e}");
}

#[test]
fn a_stated_room_a_parameter_does_not_take_is_refused() {
    // Count, an integer, takes no room.
    let mut given = ROOMS.to_vec();
    given.push(("/Sat/Count", 4));
    let e = read_opts(&doc("", ""), &[], rooms(&given)).unwrap_err();
    assert!(e.contains("room to parameter /Sat/Count"), "{e}");
    assert!(e.contains("Leave /Sat/Count out"), "{e}");
}
