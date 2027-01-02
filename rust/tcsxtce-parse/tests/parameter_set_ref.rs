//! Tests of a ParameterSet's `ParameterRef`, which includes a parameter
//! defined in another SpaceSystem without XTCE saying how a name finds it
//! there (undefined 69): found under its own name in the ParameterRef's
//! SpaceSystem, as one declared there would be, as the Element Description
//! says, under every reading; where that name is had already, or the
//! ParameterRef names what another includes, refused by default
//! (`--resolve-open parameter-set-ref:reject`) and read under
//! `also-here`. `ignore`, tcs-xtce 0's reading, of no effect on names, is
//! gone.

mod xtce;

use tcsxtce_parse::model::{Error, Mission};
use tcsxtce_parse::setting::Spelling;
use xtce::{node, try_compile_with, Options, NS};

/// The reading that includes the parameter under its own name.
const ALIAS: &str = "parameter-set-ref:also-here";

/// The default reading, which refuses only where the others differ.
const REJECT: &str = "parameter-set-ref:reject";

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
    assert!(got.contains("its other resolution, also-here"), "{got}");
}

#[test]
fn a_name_found_through_a_parameter_ref_is_taken_by_default() {
    // The Element Description imports the parameter "into this
    // SpaceSystem ParameterSet" (4.3.3.1, p. 4-121): X from A is B's
    // 16-bit X, under reject, the default, and tcs-xtce 0's pin alike.
    let text = doc(&refs(&["/Sat/B/X"]), "X", "", "");
    let m = read(&text, &[REJECT]).unwrap();
    assert_eq!(field_key(&m, "P"), "/Sat/B/X");
    assert_eq!(node(&m, "P").max_bytes, 2);
    for pin in ["absolute-path:root-named", "all:tcsxtce-0"] {
        let opts = Options::current(pin);
        let m = try_compile_with(&[text.as_str()], &opts)
            .unwrap_or_else(|e| panic!("{pin}: {e}"));
        assert_eq!(field_key(&m, "P"), "/Sat/B/X", "{pin}");
    }
    // The old reading is gone.
    let e = tcsxtce_parse::resolve::Resolutions::parse([
        "parameter-set-ref:ignore",
    ]);
    assert!(e.is_err());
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
fn a_parameter_ref_naming_itself_is_a_loop_under_every_reading() {
    // A's ParameterRef names the very name it gives there, by a path and
    // by the bare name: a loop of one link, refused as a loop naming it.
    for name in ["/Sat/A/X", "X"] {
        for reading in [&[][..], &[REJECT], &[ALIAS]] {
            let got = read(&doc(&refs(&[name]), "/Sat/X", "", ""), reading);
            let Err(e @ Error::Cycle(_)) = got else {
                panic!("{name} {reading:?}: not a loop: {got:?}");
            };
            let m = e.render(Spelling::CommandLine);
            assert!(m.contains("ParameterRef loop"), "{m}");
            assert!(
                m.contains(&format!(
                    "the ParameterRef {} in SpaceSystem /Sat/A names \
                     /Sat/A/X, the name it gives the parameter there itself",
                    repr(name)
                )),
                "{m}"
            );
            assert!(m.contains("refers to itself"), "{m}");
            assert!(!m.contains("only by way of"), "{m}");
        }
    }
}

#[test]
fn a_loop_of_parameter_refs_is_a_loop_under_every_reading() {
    // A includes C's X, and C includes A's.
    let c = r#"<SpaceSystem name="C"><TelemetryMetaData><ParameterSet>
          <ParameterRef parameterRef="/Sat/A/X"/>
        </ParameterSet></TelemetryMetaData></SpaceSystem>"#;
    for reading in [&[][..], &[REJECT], &[ALIAS]] {
        let got = read(&doc(&refs(&["/Sat/C/X"]), "/Sat/X", "", c), reading);
        let Err(e @ Error::Cycle(_)) = got else {
            panic!("{reading:?}: not a loop: {got:?}");
        };
        let m = e.render(Spelling::CommandLine);
        assert!(m.contains("ParameterRef loop"), "{m}");
        assert!(m.contains("none of them reaches a parameter"), "{m}");
        assert!(!m.contains("only by way of"), "{m}");
    }
}

/// Quotes a name as the parser's messages do.
///
/// # Arguments
///
/// * `name` - The name.
///
/// # Returns
///
/// The name between single quotes.
fn repr(name: &str) -> String {
    format!("'{name}'")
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
    // then holds by its name in A, under every reading.
    let tc = r#"<CommandMetaData><ParameterSet>
          <ParameterRef parameterRef="/Sat/B/X"/>
        </ParameterSet><MetaCommandSet><MetaCommand name="Go">
          <CommandContainer name="GoC"><EntryList>
            <ParameterRefEntry parameterRef="X"/>
          </EntryList></CommandContainer></MetaCommand></MetaCommandSet>
        </CommandMetaData>"#;
    let text = doc("", "/Sat/X", tc, "");
    assert!(text.contains("name=\"Go\""), "{text}");
    for flags in [REJECT, ALIAS] {
        let m = read(&text, &[flags]).unwrap();
        assert_eq!(field_key(&m, "Go"), "/Sat/B/X", "{flags}");
    }
}
