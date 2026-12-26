//! Tests of a reference path whose step is a SpaceSystem's alias rather
//! than its name, which XTCE doesn't say a path may use (undefined 70):
//! refused (`--resolve-open system-alias-path:reject`), or unresolved, as
//! the Green Book's note says aliases are not visible to references
//! (`not-visible`), while a SpaceSystem's AliasSet is otherwise ignored.

mod xtce;

use tcsxtce_parse::model::Error;
use tcsxtce_parse::setting::Spelling;
use xtce::{
    compile, invalid, resolved, try_compile_with, unsupported, Options, NS,
};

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
fn an_alias_as_a_path_step_is_refused() {
    // An alias's namespace has a ':', which the schema's pattern refuses,
    // naming the reading that takes it.
    let got = invalid(&doc("ops:Payload/X"));
    assert!(got.contains("alias-refs:namespace"), "{got}");
    for entry in ["Payload/X", "/Sat/Payload/X"] {
        let got = unsupported(&doc(entry));
        assert!(got.contains("system-alias-path:reject rejects it"), "{got}");
        assert!(got.contains(r#"its step "#), "{got}");
        assert!(got.contains("SpaceSystem /Sat/Sub"), "{got}");
        assert!(got.contains("undefined 70"), "{got}");
        assert!(got.contains("its other resolution, not-visible"), "{got}");
    }
}

#[test]
fn not_visible_leaves_an_alias_step_unresolved() {
    // The Green Book's note at 3.4.2.5: "Aliases are not visible to
    // NameReferences", so the step names nothing.
    for entry in ["Payload/X", "/Sat/Payload/X", "ops:Payload/X"] {
        let opts = Options::resolving("system-alias-path:not-visible");
        match try_compile_with(&[&doc(entry)], &opts) {
            Err(Error::Invalid(m)) => {
                let m = m.render(Spelling::CommandLine);
                // The schema's pattern has no ':', so an alias's
                // namespace is refused before the step is looked for,
                // naming the reading that takes it.
                let want = if entry.contains(':') {
                    "alias-refs:namespace"
                } else {
                    "unresolved"
                };
                assert!(m.contains(want), "{m}");
                assert!(!m.contains("system-alias-path"), "{m}");
            }
            Err(e) => panic!("{entry}: {}, not Invalid: {e}", e.class()),
            Ok(_) => panic!("{entry}: compiled"),
        }
    }
    let fine = resolved(&doc("Sub/X"), "system-alias-path:not-visible");
    assert_eq!(fine, Ok(()));
}

#[test]
fn a_step_that_is_no_alias_is_not_found_as_before() {
    let got = invalid(&doc("Other/X"));
    assert!(got.contains("unresolved"), "{got}");
    assert!(!got.contains("system-alias-path"), "{got}");
    // The alias of another SpaceSystem's child isn't looked for here.
    let got = invalid(&doc("Sub/Payload/X"));
    assert!(got.contains("unresolved"), "{got}");
    assert!(!got.contains("system-alias-path"), "{got}");
}
