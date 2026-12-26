//! Tests that a container's ErrorDetectCorrect check with no parameterRef,
//! which names no field to hold its value (undefined 104), is refused as
//! unsupported by default, wherever the container is used, and is left out
//! with a warning under `--resolve-open check-location:ignore`, rather
//! than skipped without a word.

mod xtce;

use tcsxtce_parse::model::{Error, Mission};
use tcsxtce_parse::setting::{render, Spelling};
use xtce::{
    assert_default_rejects, command, compile, mission, round_trip, runtime,
    try_compile_with, Options,
};

/// What every refusal and warning says, in part.
const SAYS: &str = "with no parameterRef, so nothing says which field holds";

/// Checks that a document is refused as unsupported under this version's
/// defaults, and gives why.
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Returns
///
/// What the refusal says, naming settings as the command line does.
///
/// # Panics
///
/// If it compiles, or fails otherwise.
fn refused(text: &str) -> String {
    match try_compile_with(&[text], &Options::current("")) {
        Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("compiled, but should be unsupported"),
    }
}

/// Checks that a document is refused as unsupported by default, saying
/// something.
///
/// # Arguments
///
/// * `text` - The document.
/// * `want` - What the refusal must say.
fn assert_unsupported(text: &str, want: &str) {
    let got = refused(text);
    assert!(got.contains(want), "{got:?} does not say {want:?}");
}

/// Compiles a document under `--resolve-open check-location:ignore`,
/// given alone or through `all:tcsxtce-0`.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - The `--resolve-open` value, over this version's defaults.
///
/// # Returns
///
/// The mission.
fn ignored(text: &str, flags: &'static str) -> Mission {
    try_compile_with(&[text], &Options::current(flags))
        .unwrap_or_else(|e| panic!("{flags}: {}: {e}", e.class()))
}

/// Checks that a mission warns that a check is neither computed nor
/// verified, naming the reading that left it out in the library's and
/// the command line's terms.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `named` - How the warning names the check.
fn assert_warned(m: &Mission, named: &str) {
    let w = m
        .warnings
        .iter()
        .find(|w| w.contains(named))
        .unwrap_or_else(|| panic!("no warning of {named}: {:?}", m.warnings));
    let cli = render(w, Spelling::CommandLine);
    assert!(cli.contains(SAYS), "{cli}");
    assert!(cli.contains("neither computed nor verified"), "{cli}");
    assert!(
        cli.contains("under --resolve-open check-location:ignore"),
        "{cli}"
    );
    let lib = render(w, Spelling::Library);
    assert!(!lib.contains("--resolve-open"), "{lib}");
    assert!(lib.contains("check-location:ignore"), "{lib}");
}

/// The four checks, each with no parameterRef, and how the refusal names
/// it.
const CHECKS: [(&str, &str); 4] = [
    (
        r#"<CRC width="16"><Polynomial>1021</Polynomial></CRC>"#,
        "a 16-bit CRC with",
    ),
    (r#"<Checksum name="sum8"/>"#, "a Checksum sum8 with"),
    (r#"<XOR/>"#, "a XOR with"),
    (r#"<Parity type="Even"/>"#, "a Parity with"),
];

/// The parameter types and parameters of the tests: 8-bit X and S.
const PARAMS: &str = r#"<ParameterTypeSet>
      <IntegerParameterType name="U8" signed="false">
      <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet><Parameter name="X" parameterTypeRef="U8"/>
      <Parameter name="S" parameterTypeRef="U8"/></ParameterSet>"#;

/// Wraps a check in a BinaryEncoding.
///
/// # Arguments
///
/// * `check` - The XML of the check.
///
/// # Returns
///
/// The BinaryEncoding's XML.
fn encoding(check: &str) -> String {
    format!(
        "<BinaryEncoding><ErrorDetectCorrect>{check}</ErrorDetectCorrect>\
         </BinaryEncoding>"
    )
}

/// Gives a mission whose packet P holds X and S, with the BinaryEncoding
/// given.
///
/// # Arguments
///
/// * `encoding` - P's BinaryEncoding.
///
/// # Returns
///
/// The XTCE document.
fn packet(encoding: &str) -> String {
    mission(
        &format!(
            r#"{PARAMS}<ContainerSet><SequenceContainer name="P">
            {encoding}<EntryList><ParameterRefEntry parameterRef="X"/>
            <ParameterRefEntry parameterRef="S"/></EntryList>
            </SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

#[test]
fn a_packet_check_with_no_parameter_is_refused() {
    for (check, named) in CHECKS {
        let text = packet(&encoding(check));
        assert_unsupported(&text, SAYS);
        assert_unsupported(&text, named);
        assert_unsupported(&text, "container /Sat/P");
        assert_unsupported(&text, "add a parameterRef");
        assert_unsupported(&text, "(undefined 104)");
        assert_unsupported(
            &text,
            "--resolve-open check-location:reject rejects it",
        );
        assert_unsupported(
            &text,
            "give check-location its other resolution, ignore",
        );
        assert_default_rejects(&text, "check-location");
    }
}

#[test]
fn a_packet_check_with_no_parameter_is_left_out_under_ignore() {
    for flags in ["check-location:ignore", "all:tcsxtce-0"] {
        for (check, named) in CHECKS {
            let m = ignored(&packet(&encoding(check)), flags);
            let n = m.nodes[0].get(&m.recs);
            assert!(n.checks.is_empty(), "{flags}: {check}");
            assert_warned(&m, named);
            assert!(
                m.warnings.iter().any(|w| w.contains("container /Sat/P")),
                "{:?}",
                m.warnings
            );
        }
    }
}

#[test]
fn the_run_time_codec_leaves_the_check_out_under_ignore() {
    // Any value of S is read and written again as it was: nothing computes
    // or verifies a check. The codec's own warnings say so.
    for flags in ["check-location:ignore", ""] {
        for (check, named) in CHECKS {
            let m = runtime(&packet(&encoding(check)), flags);
            for data in [[0x12, 0x00], [0x12, 0xff], [0x00, 0x5a]] {
                let got = round_trip(&m, "/Sat/P", false, &data);
                assert_eq!(got, Ok(data.to_vec()), "{flags}: {check}");
            }
            let w = m
                .warnings()
                .iter()
                .find(|w| w.contains(named))
                .unwrap_or_else(|| panic!("{flags}: {:?}", m.warnings()));
            assert!(w.contains("neither computed nor verified"), "{w}");
        }
    }
}

#[test]
fn a_packet_check_with_a_parameter_still_compiles() {
    let check = r#"<Checksum name="sum8" parameterRef="S"/>"#;
    let m = compile(&packet(&encoding(check)));
    assert_eq!(m.nodes.len(), 1);
}

#[test]
fn a_check_with_no_parameter_beside_one_with_is_refused() {
    let checks = r#"<Checksum name="sum8" parameterRef="S"/><XOR/>"#;
    let text = packet(&encoding(checks));
    assert_unsupported(&text, "a XOR with");
    // Under ignore, the check that names its field is still made.
    let m = ignored(&text, "check-location:ignore,checksum-sum:octets");
    assert_eq!(m.nodes[0].get(&m.recs).checks.len(), 1);
    assert_warned(&m, "a XOR with");
}

#[test]
fn a_base_container_check_with_no_parameter_is_refused() {
    let text = mission(
        &format!(
            r#"{PARAMS}<ContainerSet>
            <SequenceContainer name="B" abstract="true">{}
              <EntryList><ParameterRefEntry parameterRef="X"/></EntryList>
            </SequenceContainer>
            <SequenceContainer name="P"><EntryList>
              <ParameterRefEntry parameterRef="S"/></EntryList>
              <BaseContainer containerRef="B"/></SequenceContainer>
            </ContainerSet>"#,
            encoding(r#"<Checksum name="sum8"/>"#)
        ),
        "",
    );
    assert_unsupported(&text, SAYS);
    assert_unsupported(&text, "container /Sat/B");
    assert_warned(
        &ignored(&text, "check-location:ignore"),
        "a Checksum sum8 with",
    );
}

#[test]
fn an_included_container_check_with_no_parameter_is_refused() {
    let text = mission(
        &format!(
            r#"{PARAMS}<ContainerSet>
            <SequenceContainer name="I" abstract="true">{}
              <EntryList><ParameterRefEntry parameterRef="X"/></EntryList>
            </SequenceContainer>
            <SequenceContainer name="P"><EntryList>
              <ParameterRefEntry parameterRef="S"/>
              <ContainerRefEntry containerRef="I"/></EntryList>
            </SequenceContainer></ContainerSet>"#,
            encoding(r#"<CRC width="8"><Polynomial>07</Polynomial></CRC>"#)
        ),
        "",
    );
    assert_unsupported(&text, SAYS);
    assert_unsupported(&text, "container /Sat/I");
    assert_warned(&ignored(&text, "check-location:ignore"), "a 8-bit CRC with");
}

#[test]
fn a_command_container_check_with_no_parameter_is_refused() {
    let args = r#"<ArgumentTypeSet>
        <IntegerArgumentType name="A8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
      </ArgumentTypeSet><MetaCommandSet>"#;
    let cmd = command(
        "Go",
        r#"<Argument name="V" argumentTypeRef="A8"/>"#,
        r#"<ArgumentRefEntry argumentRef="V"/>"#,
    )
    .replace(
        "<EntryList>",
        &(encoding(r#"<Checksum name="sum8"/>"#) + "<EntryList>"),
    );
    let text = mission("", &format!("{args}{cmd}</MetaCommandSet>"));
    assert_unsupported(&text, SAYS);
    assert_unsupported(&text, "command container GoC");
    // V has no value of its own, which argument-no-value reads.
    let flags = "check-location:ignore,argument-no-value:zero";
    assert_warned(&ignored(&text, flags), "a Checksum sum8 with");
}
