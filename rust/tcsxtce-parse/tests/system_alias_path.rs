//! Tests of a reference path whose step is a SpaceSystem's alias rather
//! than its name (undefined 70), which the Element Description settles:
//! aliases are not visible to references, so the step names nothing and
//! the reference is unresolved, with no option, while a SpaceSystem's
//! AliasSet is otherwise ignored.

mod xtce;

use xtce::{compile, invalid, unsupported, NS};

/// Builds a mission whose root Sat holds SpaceSystem Sub, which has the
/// alias Payload in nameSpace ops and declares parameter X, and whose
/// container P holds one entry.
///
/// # Arguments
///
/// * `entry` - The parameter reference of P's entry.
///
/// # Returns
///
/// The XTCE document.
fn doc(entry: &str) -> String {
    format!(
        r#"<SpaceSystem xmlns="{NS}" name="Sat">
          <TelemetryMetaData><ContainerSet>
            <SequenceContainer name="P"><EntryList>
              <ParameterRefEntry parameterRef="{entry}"/>
            </EntryList></SequenceContainer>
          </ContainerSet></TelemetryMetaData>
          <SpaceSystem name="Sub">
            <AliasSet><Alias nameSpace="ops" alias="Payload"/></AliasSet>
            <TelemetryMetaData><ParameterTypeSet>
              <IntegerParameterType name="U8" signed="false">
                <IntegerDataEncoding sizeInBits="8"/>
              </IntegerParameterType>
            </ParameterTypeSet><ParameterSet>
              <Parameter name="X" parameterTypeRef="U8"/>
            </ParameterSet></TelemetryMetaData>
          </SpaceSystem>
        </SpaceSystem>"#
    )
}

#[test]
fn a_space_systems_alias_set_is_otherwise_ignored() {
    compile(&doc("Sub/X"));
    compile(&doc("/Sat/Sub/X"));
}

#[test]
fn an_alias_as_a_path_step_is_unresolved() {
    // The step names nothing, and the message says why: the path names
    // the SpaceSystem by its name. system-alias-path:reject, the default
    // the settling text made unneeded, refused it as unsupported.
    // No validation rule requires what it names to exist: unsupported.
    for entry in ["Payload/X", "/Sat/Payload/X"] {
        let got = unsupported(&doc(entry));
        assert!(got.contains("unresolved"), "{got}");
        assert!(got.contains("its step 'Payload'"), "{got}");
        assert!(got.contains("SpaceSystem /Sat/Sub"), "{got}");
        assert!(got.contains("(undefined 70)"), "{got}");
        assert!(got.contains("name it 'Sub'"), "{got}");
        assert!(!got.contains("--resolve-open"), "{got}");
    }
    // An alias's namespace has a ':', which the schema's pattern refuses
    // before the step is looked for.
    let got = invalid(&doc("ops:Payload/X"));
    assert!(!got.contains("alias-refs"), "{got}");
}

#[test]
fn a_step_that_is_no_alias_is_not_found_as_before() {
    let got = unsupported(&doc("Other/X"));
    assert!(got.contains("unresolved"), "{got}");
    assert!(!got.contains("undefined 70"), "{got}");
    // The alias of another SpaceSystem's child isn't looked for here.
    let got = unsupported(&doc("Sub/Payload/X"));
    assert!(got.contains("unresolved"), "{got}");
    assert!(!got.contains("undefined 70"), "{got}");
}
