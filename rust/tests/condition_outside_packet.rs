//! Tests of a condition that tests a parameter its packet doesn't carry
//! -- no entry of the packet, of a container it includes or of a base
//! container holds it (undefined 168). The Green Book (660.1-G-2, 3.4.4,
//! 4.3.2.3.6, 5.8.3 and 5.8.4) reads such a reference as the parameter's
//! last recorded value, which needs values kept across packets, so each
//! such condition -- a telemetry entry's IncludeCondition, a container's
//! RestrictionCriteria, an alarm's condition or context, a
//! ValidityCondition -- is refused as not yet supported, the document
//! being valid, with no `--resolve-open` point.
//! `--match-implementation include-condition-outside-packet:yamcs` reads
//! a telemetry entry's IncludeCondition as Yamcs does, each comparison on
//! such a parameter false, with a warning for each where Yamcs says
//! nothing: in the run-time codec, and in the generated C and Python,
//! which are made from the condition left once those comparisons are
//! taken out.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

use support::{run_c, run_python};
use tcs_xtce::emit::{c, python};
use tcsxtce_parse::dynxtce::{self, numbered, Resolutions};
use tcsxtce_parse::model::Error;
use tcsxtce_parse::setting::Spelling;
use xtce::{compile_with, mission, try_compile_with, Options};

/// The tag the point had before it was withdrawn, for `--resolve-open`
/// and `--match-implementation`, which now take it as no setting.
const WITHDRAWN: &str = "condition-outside-packet";

/// The value of `--match-implementation` that reads an IncludeCondition
/// as Yamcs does.
const YAMCS: &str = "include-condition-outside-packet:yamcs";

/// What every refusal and warning of the point says of the parameter.
const NOT_CARRIED: &str = "which this packet doesn't carry";

/// Where the refusal of a condition on such a parameter cites the Green
/// Book's reading.
const GREEN_BOOK: &str = "CCSDS 660.1-G-2, 3.4.4, p. 3-18, and 5.8.3 and \
                          5.8.4, p. 5-29";

/// Checks that a refusal says the document is valid, that the Green
/// Book's reading is not yet supported, and offers no `--resolve-open`
/// point.
///
/// # Arguments
///
/// * `got` - The refusal.
fn assert_not_yet_supported(got: &str) {
    for part in [
        "not yet supported",
        "the document is valid",
        GREEN_BOOK,
        "(undefined 168;",
    ] {
        assert!(got.contains(part), "{part}: {got}");
    }
    assert!(!got.contains("--resolve-open"), "{got}");
}

/// A document whose packet P holds what `entries` gives, of the unsigned
/// bytes A, B, C, D and E; Z, an unsigned byte that only another packet,
/// Other, holds; N, an unsigned byte with no encoding, which no packet can
/// hold; and Inner, a container of D.
///
/// # Arguments
///
/// * `entries` - P's EntryList content.
///
/// # Returns
///
/// The document.
fn doc(entries: &str) -> String {
    mission(
        &format!(
            r#"<ParameterTypeSet>
                 <IntegerParameterType name="U8" signed="false">
                   <IntegerDataEncoding sizeInBits="8"/>
                 </IntegerParameterType>
                 <IntegerParameterType name="Bare" signed="false"/>
               </ParameterTypeSet>
               <ParameterSet>
                 <Parameter name="A" parameterTypeRef="U8"/>
                 <Parameter name="B" parameterTypeRef="U8"/>
                 <Parameter name="C" parameterTypeRef="U8"/>
                 <Parameter name="D" parameterTypeRef="U8"/>
                 <Parameter name="E" parameterTypeRef="U8"/>
                 <Parameter name="Z" parameterTypeRef="U8"/>
                 <Parameter name="N" parameterTypeRef="Bare"/>
               </ParameterSet>
               <ContainerSet>
                 <SequenceContainer name="Other"><EntryList>
                   <ParameterRefEntry parameterRef="Z"/></EntryList>
                 </SequenceContainer>
                 <SequenceContainer name="Inner"><EntryList>
                   <ParameterRefEntry parameterRef="D"/></EntryList>
                 </SequenceContainer>
                 <SequenceContainer name="P"><EntryList>{entries}
                 </EntryList></SequenceContainer>
               </ContainerSet>"#
        ),
        "",
    )
}

/// An IncludeCondition, of a Comparison of a parameter with 1.
///
/// # Arguments
///
/// * `param` - The parameter, as written.
///
/// # Returns
///
/// The IncludeCondition's XML.
fn when(param: &str) -> String {
    format!(
        r#"<IncludeCondition><Comparison parameterRef="{param}"
             value="1"/></IncludeCondition>"#
    )
}

/// A Condition of a BooleanExpression, of a parameter equal to 1.
///
/// # Arguments
///
/// * `param` - The parameter, as written.
///
/// # Returns
///
/// The Condition's XML.
fn is_one(param: &str) -> String {
    format!(
        r#"<Condition><ParameterInstanceRef parameterRef="{param}"/>
             <ComparisonOperator>==</ComparisonOperator><Value>1</Value>
           </Condition>"#
    )
}

/// P's entries that the readings of IncludeConditions are tested on: A;
/// B, only when Z, which P doesn't carry, is 1; C, when A or Z is 1; Inner,
/// when A and Z are both 1; and E.
///
/// # Returns
///
/// The entries' XML.
fn mixed() -> String {
    format!(
        r#"<ParameterRefEntry parameterRef="A"/>
           <ParameterRefEntry parameterRef="B">{}</ParameterRefEntry>
           <ParameterRefEntry parameterRef="C"><IncludeCondition>
             <BooleanExpression><ORedConditions>{}{}</ORedConditions>
             </BooleanExpression></IncludeCondition></ParameterRefEntry>
           <ContainerRefEntry containerRef="Inner"><IncludeCondition>
             <ComparisonList><Comparison parameterRef="A" value="1"/>
             <Comparison parameterRef="Z" value="1"/></ComparisonList>
             </IncludeCondition></ContainerRefEntry>
           <ParameterRefEntry parameterRef="E"/>"#,
        when("Z"),
        is_one("A"),
        is_one("Z"),
    )
}

/// Reads a document with this version's defaults.
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Returns
///
/// Why it is refused, as the command line words it.
///
/// # Panics
///
/// If it is read, or refused otherwise than as unsupported.
fn refused(text: &str) -> String {
    match try_compile_with(&[text], &Options::current("")) {
        Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("read, but should be refused"),
    }
}

/// The options that read IncludeConditions as Yamcs does.
///
/// # Returns
///
/// The options.
fn yamcs() -> Options {
    Options {
        matching: vec![YAMCS],
        current: true,
        ..Options::default()
    }
}

/// Reads [`mixed`] into the run-time codec as Yamcs reads its conditions.
///
/// # Returns
///
/// The mission.
fn runtime() -> dynxtce::Mission {
    let mut r = Resolutions::default();
    r.match_implementations([YAMCS]).unwrap();
    let text = doc(&mixed());
    dynxtce::Mission::read_from_with(numbered([text.as_bytes()]), &r)
        .unwrap_or_else(|e| panic!("{e}"))
}

/// Decodes a packet of P with the run-time codec.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `data` - The packet.
///
/// # Returns
///
/// Each of A, B, C, D and E as `name=value`, or `name=-` where the packet
/// doesn't hold it, separated by spaces.
fn decoded(m: &dynxtce::Mission, data: &[u8]) -> String {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, data, &mut scratch)
        .unwrap_or_else(|e| panic!("{}", m.describe(&e)));
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    ["A", "B", "C", "D", "E"]
        .iter()
        .map(|n| {
            let x = m.parameter(m.top(), &format!("/Sat/{n}")).unwrap();
            match store.get(x) {
                Some(dynxtce::Datum::Int(v)) => format!("{n}={v}"),
                Some(d) => format!("{n}={d:?}"),
                None => format!("{n}=-"),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn an_include_condition_on_another_packets_parameter_is_not_yet_supported() {
    let entries = format!(
        r#"<ParameterRefEntry parameterRef="A"/>
           <ParameterRefEntry parameterRef="B">{}</ParameterRefEntry>"#,
        when("Z")
    );
    let got = refused(&doc(&entries));
    assert!(
        got.contains(
            "container /Sat/P: entry 2, a ParameterRefEntry of B: its \
             IncludeCondition tests parameter Z (/Sat/Z), which this \
             packet doesn't carry"
        ),
        "{got}"
    );
    // Not invalid, and no --resolve-open point: the Green Book settles it,
    // with a reading tcs-xtce doesn't support yet.
    assert_not_yet_supported(&got);
    assert!(
        got.contains(&format!("give --match-implementation {YAMCS}")),
        "{got}"
    );
    // tcs-xtce 0's pin refuses it too, as tcs-xtce 0 did.
    let old = try_compile_with(&[&doc(&entries)], &Options::default());
    assert!(old.is_err(), "tcsxtce-0 read it");
}

#[test]
fn an_include_condition_on_a_parameter_with_no_encoding_is_refused() {
    let entries = format!(
        r#"<ContainerRefEntry containerRef="Inner">{}</ContainerRefEntry>"#,
        when("N")
    );
    let got = refused(&doc(&entries));
    assert!(
        got.contains(
            "entry 1, a ContainerRefEntry of Inner: its IncludeCondition \
             tests parameter N (/Sat/N), which this packet doesn't carry"
        ),
        "{got}"
    );
}

#[test]
fn each_form_of_include_condition_is_refused() {
    let forms = [
        when("Z"),
        r#"<IncludeCondition><ComparisonList>
             <Comparison parameterRef="A" value="1"/>
             <Comparison parameterRef="Z" value="1"/>
           </ComparisonList></IncludeCondition>"#
            .to_string(),
        format!(
            r#"<IncludeCondition><BooleanExpression>{}
               </BooleanExpression></IncludeCondition>"#,
            is_one("Z")
        ),
        format!(
            r#"<IncludeCondition><BooleanExpression><ANDedConditions>{}{}
               </ANDedConditions></BooleanExpression></IncludeCondition>"#,
            is_one("A"),
            is_one("Z")
        ),
        // On the right of a comparison of two parameters.
        r#"<IncludeCondition><BooleanExpression><Condition>
             <ParameterInstanceRef parameterRef="A"/>
             <ComparisonOperator>==</ComparisonOperator>
             <ParameterInstanceRef parameterRef="Z"/></Condition>
           </BooleanExpression></IncludeCondition>"#
            .to_string(),
    ];
    for form in forms {
        let entries = format!(
            r#"<ParameterRefEntry parameterRef="A"/>
               <ParameterRefEntry parameterRef="B">{form}
               </ParameterRefEntry>"#
        );
        let got = refused(&doc(&entries));
        assert!(got.contains("tests parameter Z (/Sat/Z)"), "{form}: {got}");
        assert!(got.contains(NOT_CARRIED), "{form}: {got}");
    }
}

#[test]
fn a_parameter_carried_later_is_still_a_forward_condition() {
    // B comes after the condition on it: contradictory 79, not 168.
    let entries = format!(
        r#"<ParameterRefEntry parameterRef="A">{}</ParameterRefEntry>
           <ParameterRefEntry parameterRef="B"/>"#,
        when("B")
    );
    let got = refused(&doc(&entries));
    assert!(got.contains("forward-condition"), "{got}");
    assert!(!got.contains(NOT_CARRIED), "{got}");
}

#[test]
fn a_parameter_a_base_container_carries_is_carried() {
    let text = doc("").replace(
        r#"<SequenceContainer name="P"><EntryList>"#,
        &format!(
            r#"<SequenceContainer name="Base" abstract="true"><EntryList>
                 <ParameterRefEntry parameterRef="A"/></EntryList>
               </SequenceContainer>
               <SequenceContainer name="P"><EntryList>
                 <ParameterRefEntry parameterRef="B">{}</ParameterRefEntry>"#,
            when("A")
        ),
    );
    let text = text.replace(
        "</EntryList></SequenceContainer>\n               </ContainerSet>",
        r#"</EntryList><BaseContainer containerRef="Base"/>
           </SequenceContainer></ContainerSet>"#,
    );
    compile_with(&[&text], &Options::current(""));
}

/// Refuses a document as unsupported under the given options.
///
/// # Arguments
///
/// * `text` - The document.
/// * `o`    - The options.
///
/// # Returns
///
/// Why it is refused, as the command line words it.
///
/// # Panics
///
/// If it is read, or refused otherwise than as unsupported.
fn refused_with(text: &str, o: &Options) -> String {
    match try_compile_with(&[text], o) {
        Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("read, but should be refused"),
    }
}

#[test]
fn an_alarm_context_on_another_packets_parameter_is_not_yet_supported() {
    let text = doc(r#"<ParameterRefEntry parameterRef="A"/>"#).replace(
        r#"<Parameter name="A" parameterTypeRef="U8"/>"#,
        r#"<Parameter name="A" parameterTypeRef="AT"/>"#,
    );
    let text = text.replace(
        "</ParameterTypeSet>",
        r#"<IntegerParameterType name="AT" signed="false">
             <IntegerDataEncoding sizeInBits="8"/>
             <ContextAlarmList><ContextAlarm>
               <StaticAlarmRanges rangeForm="outside">
               <WatchRange maxInclusive="5"/></StaticAlarmRanges>
               <ContextMatch><Comparison parameterRef="Z" value="1"/>
               </ContextMatch></ContextAlarm></ContextAlarmList>
           </IntegerParameterType></ParameterTypeSet>"#,
    );
    let got = refused(&text);
    assert!(
        got.contains(
            "alarm of A: context 1: the condition tests parameter Z \
             (/Sat/Z), which is not decoded before it in this packet"
        ),
        "{got}"
    );
    assert_not_yet_supported(&got);
    // Yamcs's reading is of IncludeConditions alone.
    assert_not_yet_supported(&refused_with(&text, &yamcs()));
}

#[test]
fn an_alarm_condition_on_another_packets_parameter_is_not_yet_supported() {
    let text = doc(r#"<ParameterRefEntry parameterRef="A"/>"#).replace(
        r#"<Parameter name="A" parameterTypeRef="U8"/>"#,
        r#"<Parameter name="A" parameterTypeRef="AT"/>"#,
    );
    let text = text.replace(
        "</ParameterTypeSet>",
        r#"<IntegerParameterType name="AT" signed="false">
             <IntegerDataEncoding sizeInBits="8"/>
             <DefaultAlarm><AlarmConditions><WarningAlarm>
               <Comparison parameterRef="Z" value="1"/></WarningAlarm>
             </AlarmConditions></DefaultAlarm>
           </IntegerParameterType></ParameterTypeSet>"#,
    );
    let got = refused(&text);
    assert!(
        got.contains(
            "alarm of A: the condition tests parameter Z (/Sat/Z), which \
             is not decoded before it in this packet"
        ),
        "{got}"
    );
    assert_not_yet_supported(&got);
    assert_not_yet_supported(&refused_with(&text, &yamcs()));
}

#[test]
fn a_validity_condition_on_another_packets_parameter_is_not_yet_supported() {
    let text = doc(r#"<ParameterRefEntry parameterRef="A"/>"#).replace(
        r#"<Parameter name="A" parameterTypeRef="U8"/>"#,
        r#"<Parameter name="A" parameterTypeRef="U8"><ParameterProperties>
             <ValidityCondition><Comparison parameterRef="Z" value="1"/>
             </ValidityCondition></ParameterProperties></Parameter>"#,
    );
    let got = refused(&text);
    assert!(
        got.contains(
            "validity condition of A: the condition tests parameter Z \
             (/Sat/Z), which is not decoded before it in this packet"
        ),
        "{got}"
    );
    assert_not_yet_supported(&got);
    assert_not_yet_supported(&refused_with(&text, &yamcs()));
}

#[test]
fn a_context_calibrator_on_another_packets_parameter_is_not_yet_supported() {
    let text = doc(r#"<ParameterRefEntry parameterRef="A"/>"#).replace(
        r#"<Parameter name="A" parameterTypeRef="U8"/>"#,
        r#"<Parameter name="A" parameterTypeRef="CT"/>"#,
    );
    let text = text.replace(
        "</ParameterTypeSet>",
        r#"<FloatParameterType name="CT" sizeInBits="64">
             <IntegerDataEncoding sizeInBits="8">
               <ContextCalibratorList><ContextCalibrator><ContextMatch>
                 <Comparison parameterRef="Z" value="1"/></ContextMatch>
                 <Calibrator><PolynomialCalibrator>
                   <Term coefficient="2" exponent="1"/>
                 </PolynomialCalibrator></Calibrator>
               </ContextCalibrator></ContextCalibratorList>
             </IntegerDataEncoding>
           </FloatParameterType></ParameterTypeSet>"#,
    );
    // The rounding of the raw value is undefined 14's, settled here.
    let round = Options::current("calibrated-rounding:half-even");
    let got = refused_with(&text, &round);
    assert!(
        got.contains(
            "a context calibrator's ContextMatch tests parameter Z \
             (/Sat/Z), which is not decoded before it in this packet"
        ),
        "{got}"
    );
    assert_not_yet_supported(&got);
}

#[test]
fn the_withdrawn_point_is_no_setting() {
    // condition-outside-packet was a --resolve-open point, and the key of
    // the Yamcs departure, before the Green Book settled every condition
    // (2026-12-26).
    let e = Resolutions::parse([format!("{WITHDRAWN}:reject").as_str()])
        .unwrap_err();
    assert!(e.to_string().contains(WITHDRAWN), "{e}");
    let mut r = Resolutions::default();
    let old = format!("{WITHDRAWN}:yamcs");
    let e = r.match_implementations([old.as_str()]).unwrap_err();
    assert!(e.to_string().contains(WITHDRAWN), "{e}");
    r.match_implementations([YAMCS]).unwrap();
}

#[test]
fn yamcs_leaves_the_entries_out_and_warns() {
    let m = compile_with(&[&doc(&mixed())], &yamcs());
    let w = &m.warnings;
    assert_eq!(w.len(), 3, "{w:?}");
    let entries = [
        "entry 2, a ParameterRefEntry of B",
        "entry 3, a ParameterRefEntry of C",
        "entry 4, a ContainerRefEntry of Inner",
    ];
    for (w, entry) in w.iter().zip(entries) {
        assert!(w.starts_with("container /Sat/P: "), "{w}");
        assert!(w.contains(entry), "{w}");
        assert!(w.contains("tests parameter Z, which this packet"), "{w}");
        assert!(w.contains(&format!("--match-implementation {YAMCS}")));
    }
    assert!(w[0].ends_with("so the entry is left out"), "{}", w[0]);
    assert!(w[1].contains("other comparisons alone decide"), "{}", w[1]);
    assert!(w[2].ends_with("so the entry is left out"), "{}", w[2]);
}

#[test]
fn the_run_time_codec_reads_them_as_yamcs_does() {
    let m = runtime();
    assert_eq!(m.warnings().len(), 3, "{:?}", m.warnings());
    // C is there when A is 1, whatever Z; B and Inner never.
    assert_eq!(decoded(&m, &[1, 7, 9]), "A=1 B=- C=7 D=- E=9");
    assert_eq!(decoded(&m, &[0, 9]), "A=0 B=- C=- D=- E=9");
}

#[test]
fn the_generated_python_reads_them_as_yamcs_does() {
    let m = compile_with(&[&doc(&mixed())], &yamcs());
    let code = python::emit(&m, "test.xtce").unwrap();
    let script = r#"import sat
for data in ("010709", "0009"):
    p = sat.P.decode(bytes.fromhex(data))
    print(p.a, getattr(p, "b", "-"), p.c, p.e)
"#;
    let Some(out) = run_python(&code, script) else {
        return;
    };
    assert_eq!(out.lines().collect::<Vec<_>>(), ["1 - 7 9", "0 - None 9"]);
}

#[test]
fn the_generated_c_reads_them_as_yamcs_does() {
    let m = compile_with(&[&doc(&mixed())], &yamcs());
    let code = c::emit(&m, "test.xtce", Some("sat_")).unwrap();
    let main = r#"
static int show(const uint8_t *data, size_t len)
{
	sat_P p;
	if (sat_P_decode(&p, data, len, NULL) != 0)
		return 1;
	printf("%u %d %u %u\n", (unsigned)p.a, (int)p.has_c, (unsigned)p.c,
		(unsigned)p.e);
	return 0;
}

int main(void) {
	static const uint8_t both[3] = {1, 7, 9};
	static const uint8_t neither[2] = {0, 9};
	return show(both, sizeof both) || show(neither, sizeof neither);
}
"#;
    let Some(got) = run_c(&code, main) else {
        return;
    };
    assert_eq!(got.lines().collect::<Vec<_>>(), ["1 1 7 9", "0 0 0 9"]);
}

#[test]
fn restriction_criteria_on_another_packets_parameter_are_not_supported() {
    let text = doc("").replace(
        r#"<SequenceContainer name="P"><EntryList>"#,
        r#"<SequenceContainer name="Base" abstract="true"><EntryList>
             <ParameterRefEntry parameterRef="A"/></EntryList>
           </SequenceContainer>
           <SequenceContainer name="P"><EntryList>
             <ParameterRefEntry parameterRef="B"/>"#,
    );
    let text = text.replace(
        "</EntryList></SequenceContainer>\n               </ContainerSet>",
        r#"</EntryList><BaseContainer containerRef="Base">
             <RestrictionCriteria><Comparison parameterRef="Z" value="1"/>
             </RestrictionCriteria></BaseContainer>
           </SequenceContainer></ContainerSet>"#,
    );
    let got = refused(&text);
    assert!(got.contains("container /Sat/P"), "{got}");
    assert!(
        got.contains(
            "its RestrictionCriteria test parameter Z (/Sat/Z), which this \
             packet doesn't carry"
        ),
        "{got}"
    );
    assert_not_yet_supported(&got);
    // Yamcs's reading is of IncludeConditions alone.
    assert!(!got.contains("--match-implementation"), "{got}");
    assert_not_yet_supported(&refused_with(&text, &yamcs()));
}

#[test]
fn a_parameter_of_an_entry_left_out_is_not_carried_after_it() {
    // B is left out, as its condition tests Z; C's condition on B, which
    // P would otherwise lay out before C, is then on a parameter P
    // doesn't carry, and C is left out too, as Yamcs finds B undefined.
    let entries = format!(
        r#"<ParameterRefEntry parameterRef="A"/>
           <ParameterRefEntry parameterRef="B">{}</ParameterRefEntry>
           <ParameterRefEntry parameterRef="C">{}</ParameterRefEntry>
           <ParameterRefEntry parameterRef="E"/>"#,
        when("Z"),
        when("B")
    );
    let m = compile_with(&[&doc(&entries)], &yamcs());
    assert_eq!(m.warnings.len(), 2, "{:?}", m.warnings);
    assert!(m.warnings[1].contains("entry 3, a ParameterRefEntry of C"));
    assert!(m.warnings[1].contains("tests parameter B, which this packet"));
    let mut r = Resolutions::default();
    r.match_implementations([YAMCS]).unwrap();
    let text = doc(&entries);
    let rt = dynxtce::Mission::read_from_with(numbered([text.as_bytes()]), &r)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(decoded(&rt, &[1, 9]), "A=1 B=- C=- D=- E=9");
}

#[test]
fn a_segment_entry_that_would_be_left_out_is_not_built() {
    let entries = format!(
        r#"<ParameterRefEntry parameterRef="A"/>
           <ParameterSegmentRefEntry parameterRef="B" sizeInBits="4"/>
           <ParameterSegmentRefEntry parameterRef="B" sizeInBits="4">{}
           </ParameterSegmentRefEntry>"#,
        when("Z")
    );
    let got = match try_compile_with(&[&doc(&entries)], &yamcs()) {
        Err(e) => e.render(Spelling::CommandLine),
        Ok(_) => panic!("read under {YAMCS}"),
    };
    assert!(
        got.contains(
            "entry 3, a ParameterSegmentRefEntry of B: its IncludeCondition \
             tests parameter Z"
        ),
        "{got}"
    );
    assert!(got.contains("leaving out a segment entry"), "{got}");
    assert!(got.contains("is not built"), "{got}");
}
