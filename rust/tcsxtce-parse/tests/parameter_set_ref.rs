//! Tests of a ParameterSet's `ParameterRef`, which includes a parameter
//! defined in another SpaceSystem without XTCE saying how a name finds it
//! there (undefined 69): refused by default (`--resolve-open
//! parameter-set-ref:reject`) where a name would find a parameter only by
//! way of one, under `also-here` found under its own name in the
//! ParameterRef's SpaceSystem, as one declared there would be, and under
//! `ignore`, tcs-xtce 0's reading, of no effect on names.

mod xtce;

use tcsxtce_parse::model::{Error, Mission};
use tcsxtce_parse::setting::Spelling;
use xtce::{node, try_compile_with, Options, NS};

/// The reading that includes the parameter under its own name.
const ALIAS: &str = "parameter-set-ref:also-here";

/// The default reading, which refuses only where the others differ.
const REJECT: &str = "parameter-set-ref:reject";

/// The reading under which a ParameterRef has no effect on names.
const IGNORE: &str = "parameter-set-ref:ignore";

/// Builds a mission whose root Sat declares an 8-bit X, and holds
/// SpaceSystem B, which declares a 16-bit X, and SpaceSystem A, whose
/// container P holds one entry.
///
/// # Arguments
///
/// * `a_tm`  - What A's TelemetryMetaData holds besides P: its
///             ParameterSet, say.
/// * `entry` - The parameter reference of P's entry.
/// * `a_end` - What A holds after its TelemetryMetaData: its
///             CommandMetaData, SpaceSystems nested in it.
/// * `extra` - SpaceSystems beside A and B.
///
/// # Returns
///
/// The XTCE document.
fn doc(a_tm: &str, entry: &str, a_end: &str, extra: &str) -> String {
    format!(
        r#"<SpaceSystem xmlns="{NS}" name="Sat">
          <TelemetryMetaData><ParameterTypeSet>
            <IntegerParameterType name="U8" signed="false">
              <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          </ParameterTypeSet><ParameterSet>
            <Parameter name="X" parameterTypeRef="U8"/>
          </ParameterSet></TelemetryMetaData>
          <SpaceSystem name="B"><TelemetryMetaData><ParameterTypeSet>
            <IntegerParameterType name="U16" signed="false">
              <IntegerDataEncoding sizeInBits="16"/></IntegerParameterType>
          </ParameterTypeSet><ParameterSet>
            <Parameter name="X" parameterTypeRef="U16"/>
          </ParameterSet></TelemetryMetaData></SpaceSystem>
          <SpaceSystem name="A"><TelemetryMetaData>{a_tm}
            <ContainerSet><SequenceContainer name="P"><EntryList>
              <ParameterRefEntry parameterRef="{entry}"/>
            </EntryList></SequenceContainer></ContainerSet>
          </TelemetryMetaData>{a_end}</SpaceSystem>
          {extra}
        </SpaceSystem>"#
    )
}

/// A ParameterSet holding ParameterRefs.
///
/// # Arguments
///
/// * `refs` - The references.
///
/// # Returns
///
/// The ParameterSet's XML.
fn refs(refs: &[&str]) -> String {
    let items: String = refs
        .iter()
        .map(|r| format!(r#"<ParameterRef parameterRef="{r}"/>"#))
        .collect();
    format!("<ParameterSet>{items}</ParameterSet>")
}

/// Compiles a document with `--resolve-open` values.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `resolve` - The values.
///
/// # Returns
///
/// The mission, or why it was refused.
///
/// # Errors
///
/// What the parser says is wrong.
fn read(text: &str, resolve: &[&'static str]) -> Result<Mission, Error> {
    let opts = Options {
        resolve: resolve.to_vec(),
        ..Options::default()
    };
    try_compile_with(&[text], &opts)
}

/// Gives the qualified name of the parameter a container's only field
/// holds.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `name` - The container's name.
///
/// # Returns
///
/// The parameter's qualified name.
fn field_key(m: &Mission, name: &str) -> String {
    let n = node(m, name);
    assert_eq!(n.fields.len(), 1, "{name}");
    n.fields[0].1.get(&m.recs).key.clone()
}

/// Asserts that a refusal is `parameter-set-ref:reject`'s, offering the
/// other readings.
///
/// # Arguments
///
/// * `got` - The refusal's message.
fn assert_rejected(got: &str) {
    assert!(got.contains("undefined 69"), "{got}");
    assert!(got.contains("parameter-set-ref:reject rejects it"), "{got}");
    assert!(got.contains("also-here, ignore"), "{got}");
}

#[test]
fn reject_refuses_a_name_found_only_through_a_parameter_ref() {
    let text = doc(&refs(&["/Sat/B/X"]), "X", "", "");
    let got = read(&text, &[REJECT])
        .expect_err("refused")
        .render(Spelling::CommandLine);
    assert!(got.contains("parameter reference 'X' in /Sat/A"), "{got}");
    assert!(got.contains("finds /Sat/B/X only by way"), "{got}");
    assert_rejected(&got);
    // So does the default of this version.
    let opts = Options::current("absolute-path:root-named");
    let got = try_compile_with(&[text.as_str()], &opts)
        .expect_err("refused")
        .render(Spelling::CommandLine);
    assert_rejected(&got);
}

#[test]
fn reject_takes_a_parameter_ref_no_name_finds_a_parameter_through() {
    // P names the root's X by its path, which every reading finds.
    let m =
        read(&doc(&refs(&["/Sat/B/X"]), "/Sat/X", "", ""), &[REJECT]).unwrap();
    assert_eq!(field_key(&m, "P"), "/Sat/X");
    assert_eq!(node(&m, "P").max_bytes, 1);
}

#[test]
fn reject_refuses_a_name_a_declared_parameter_has() {
    let ps = r#"<ParameterTypeSet>
          <IntegerParameterType name="U4" signed="false">
            <IntegerDataEncoding sizeInBits="4"/></IntegerParameterType>
        </ParameterTypeSet><ParameterSet>
          <Parameter name="X" parameterTypeRef="U4"/>
          <ParameterRef parameterRef="/Sat/B/X"/>
        </ParameterSet>"#;
    let got = read(&doc(ps, "/Sat/X", "", ""), &[REJECT])
        .expect_err("refused")
        .render(Spelling::CommandLine);
    assert!(
        got.contains("a parameter of that name is declared"),
        "{got}"
    );
    assert_rejected(&got);
    // Under ignore the two don't meet.
    let m = read(&doc(ps, "X", "", ""), &[IGNORE]).unwrap();
    assert_eq!(field_key(&m, "P"), "/Sat/A/X");
}

#[test]
fn reject_refuses_a_parameter_ref_found_through_another() {
    // C includes B's X, and A includes C's.
    let c = r#"<SpaceSystem name="C"><TelemetryMetaData><ParameterSet>
          <ParameterRef parameterRef="/Sat/B/X"/>
        </ParameterSet></TelemetryMetaData></SpaceSystem>"#;
    let got = read(&doc(&refs(&["/Sat/C/X"]), "/Sat/X", "", c), &[REJECT])
        .expect_err("refused")
        .render(Spelling::CommandLine);
    assert!(got.contains("ParameterRef '/Sat/C/X'"), "{got}");
    assert!(got.contains("in SpaceSystem /Sat/C"), "{got}");
    assert_rejected(&got);
}

#[test]
fn ignore_gives_a_parameter_ref_no_effect_on_names() {
    // X from A is the root's 8-bit X, as though A had no ParameterRef.
    let m = read(&doc(&refs(&["/Sat/B/X"]), "X", "", ""), &[IGNORE]).unwrap();
    assert_eq!(field_key(&m, "P"), "/Sat/X");
    assert_eq!(node(&m, "P").max_bytes, 1);
    // A path through A finds nothing.
    let got = read(&doc(&refs(&["/Sat/B/X"]), "/Sat/A/X", "", ""), &[IGNORE])
        .expect_err("refused")
        .render(Spelling::CommandLine);
    assert!(got.contains("unresolved parameter reference"), "{got}");
}

#[test]
fn ignore_refuses_a_reference_that_names_nothing() {
    let got = read(&doc(&refs(&["/Sat/B/Y"]), "/Sat/X", "", ""), &[IGNORE])
        .expect_err("refused")
        .render(Spelling::CommandLine);
    assert!(
        got.contains("unresolved parameter reference '/Sat/B/Y'"),
        "{got}"
    );
}

#[test]
fn tcsxtce_0_ignores_a_parameter_ref() {
    // tcs-xtce 0 skipped a ParameterSet's ParameterRef.
    for pin in [
        "name-scope:upward,absolute-path:root-named,\
         parameter-set-ref:tcsxtce-0",
        "all:tcsxtce-0",
    ] {
        let opts = Options::current(pin);
        let text = doc(&refs(&["/Sat/B/X"]), "X", "", "");
        let m = try_compile_with(&[text.as_str()], &opts)
            .unwrap_or_else(|e| panic!("{pin}: {e}"));
        assert_eq!(field_key(&m, "P"), "/Sat/X", "{pin}");
    }
}

#[test]
fn also_here_finds_the_included_parameter_not_the_enclosing_one() {
    // Without the ParameterRef read, X from A would be the root's 8-bit
    // X, found in the enclosing SpaceSystem.
    for r in ["/Sat/B/X", "../B/X"] {
        let m = read(&doc(&refs(&[r]), "X", "", ""), &[ALIAS])
            .unwrap_or_else(|e| panic!("{r}: {e}"));
        assert_eq!(field_key(&m, "P"), "/Sat/B/X", "{r}");
        assert_eq!(node(&m, "P").max_bytes, 2, "{r}");
    }
}

#[test]
fn also_here_finds_it_by_a_path_through_the_including_space_system() {
    let m =
        read(&doc(&refs(&["/Sat/B/X"]), "/Sat/A/X", "", ""), &[ALIAS]).unwrap();
    assert_eq!(field_key(&m, "P"), "/Sat/B/X");
}

#[test]
fn also_here_finds_it_from_a_nested_space_system() {
    for (r, scope) in [("X", "upward"), ("../X", "upward"), ("../X", "local")] {
        let inner = format!(
            r#"<SpaceSystem name="Sub"><TelemetryMetaData><ContainerSet>
              <SequenceContainer name="Q"><EntryList>
                <ParameterRefEntry parameterRef="{r}"/>
              </EntryList></SequenceContainer>
            </ContainerSet></TelemetryMetaData></SpaceSystem>"#
        );
        let scope: &'static str = if scope == "upward" {
            "name-scope:upward"
        } else {
            "name-scope:local"
        };
        let m =
            read(&doc(&refs(&["/Sat/B/X"]), "X", &inner, ""), &[ALIAS, scope])
                .unwrap_or_else(|e| panic!("{r} {scope}: {e}"));
        assert_eq!(field_key(&m, "Q"), "/Sat/B/X", "{r} {scope}");
    }
}

#[test]
fn also_here_follows_the_rules_of_a_declared_parameter_from_a_nested_one() {
    // Under name-scope:local an unqualified name isn't looked for in an
    // enclosing SpaceSystem, so neither is an included one.
    let inner = r#"<SpaceSystem name="Sub"><TelemetryMetaData><ContainerSet>
          <SequenceContainer name="Q"><EntryList>
            <ParameterRefEntry parameterRef="X"/>
          </EntryList></SequenceContainer>
        </ContainerSet></TelemetryMetaData></SpaceSystem>"#;
    let got = read(
        &doc(&refs(&["/Sat/B/X"]), "X", inner, ""),
        &[ALIAS, "name-scope:local"],
    )
    .expect_err("refused")
    .render(Spelling::CommandLine);
    assert!(got.contains("unresolved parameter reference 'X'"), "{got}");
}

#[test]
fn also_here_refuses_a_name_a_declared_parameter_has() {
    let ps = r#"<ParameterTypeSet>
          <IntegerParameterType name="U4" signed="false">
            <IntegerDataEncoding sizeInBits="4"/></IntegerParameterType>
        </ParameterTypeSet><ParameterSet>
          <Parameter name="X" parameterTypeRef="U4"/>
          <ParameterRef parameterRef="/Sat/B/X"/>
        </ParameterSet>"#;
    match read(&doc(ps, "X", "", ""), &[ALIAS]) {
        Err(Error::Invalid(m)) => {
            let m = m.render(Spelling::CommandLine);
            assert!(m.contains("ParameterRef '/Sat/B/X'"), "{m}");
            assert!(m.contains("a parameter of that name is declared"), "{m}");
        }
        other => panic!("not refused as invalid: {other:?}"),
    }
}

#[test]
fn also_here_refuses_a_name_another_parameter_ref_gives() {
    let c = r#"<SpaceSystem name="C"><TelemetryMetaData><ParameterSet>
          <Parameter name="X" parameterTypeRef="/Sat/U8"/>
        </ParameterSet></TelemetryMetaData></SpaceSystem>"#;
    for two in [["/Sat/B/X", "/Sat/C/X"], ["/Sat/B/X", "/Sat/B/X"]] {
        match read(&doc(&refs(&two), "X", "", c), &[ALIAS]) {
            Err(Error::Invalid(m)) => {
                let m = m.render(Spelling::CommandLine);
                assert!(m.contains("another ParameterRef includes"), "{m}");
            }
            other => panic!("{two:?} not refused as invalid: {other:?}"),
        }
    }
}

#[test]
fn also_here_follows_a_chain_and_refuses_a_loop() {
    // C includes B's X, and A includes C's.
    let c = r#"<SpaceSystem name="C"><TelemetryMetaData><ParameterSet>
          <ParameterRef parameterRef="/Sat/B/X"/>
        </ParameterSet></TelemetryMetaData></SpaceSystem>"#;
    let m = read(&doc(&refs(&["/Sat/C/X"]), "X", "", c), &[ALIAS]).unwrap();
    assert_eq!(field_key(&m, "P"), "/Sat/B/X");
    let c = r#"<SpaceSystem name="C"><TelemetryMetaData><ParameterSet>
          <ParameterRef parameterRef="/Sat/A/X"/>
        </ParameterSet></TelemetryMetaData></SpaceSystem>"#;
    match read(&doc(&refs(&["/Sat/C/X"]), "X", "", c), &[ALIAS]) {
        Err(Error::Cycle(m)) => {
            assert!(m.contains("ParameterRef loop"), "{m}");
            assert!(m.contains("/Sat/A/X names /Sat/C/X"), "{m}");
        }
        other => panic!("loop not refused: {other:?}"),
    }
}

#[test]
fn also_here_refuses_a_reference_that_names_nothing() {
    let got = read(&doc(&refs(&["/Sat/B/Y"]), "X", "", ""), &[ALIAS])
        .expect_err("refused")
        .render(Spelling::CommandLine);
    assert!(
        got.contains("unresolved parameter reference '/Sat/B/Y'"),
        "{got}"
    );
}

#[test]
fn also_here_includes_from_command_meta_data_too() {
    // A's CommandMetaData includes B's X, which a command's container
    // then holds by its name in A.
    let tc = r#"<CommandMetaData><ParameterSet>
          <ParameterRef parameterRef="/Sat/B/X"/>
        </ParameterSet><MetaCommandSet><MetaCommand name="Go">
          <CommandContainer name="GoC"><EntryList>
            <ParameterRefEntry parameterRef="X"/>
          </EntryList></CommandContainer></MetaCommand></MetaCommandSet>
        </CommandMetaData>"#;
    let text = doc("", "/Sat/X", tc, "");
    assert!(text.contains("name=\"Go\""), "{text}");
    let got = read(&text, &[REJECT])
        .expect_err("refused")
        .render(Spelling::CommandLine);
    assert!(got.contains("parameter-set-ref:reject rejects it"), "{got}");
    let m = read(&text, &[ALIAS]).unwrap();
    assert_eq!(field_key(&m, "Go"), "/Sat/B/X");
}
