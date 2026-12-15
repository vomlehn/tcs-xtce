//! Checks the readings of points XTCE leaves open about meta-commands
//! that `--resolve-open` chooses: criteria on a command's fields
//! (`command-criteria`): each default refusal, and each other reading's
//! effect on the run-time codec.

mod xtce;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{Datum, Mission};
use xtce::{assert_rejects, mission, resolved, runtime};

/// Packs a meta-command with the run-time codec, some of its values set
/// first.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `path` - The meta-command's path.
/// * `args` - Each value's name, as the command's entries name it, and
///            what it is set to.
///
/// # Returns
///
/// The packet.
///
/// # Errors
///
/// What packing says, as text.
fn packed(
    m: &Mission,
    path: &str,
    args: &[(&str, i128)],
) -> Result<Vec<u8>, String> {
    let c = m.meta_command(m.top(), path).unwrap();
    let mut store = m.store();
    for (name, v) in args {
        let a = m.entry(c, name).unwrap();
        store.set(a, Datum::Int(*v)).unwrap();
    }
    let mut out = Buffer::with_capacity(64);
    m.pack(c, &store, &mut out)
        .map(|b| b.to_vec())
        .map_err(|e| e.to_string())
}

/// Commands whose criteria compare a parameter with a constant: Head, of
/// a CommandContainerSet, placing parameter K, Body, extending it when K
/// compares with 3, and C, whose container extends Body.
///
/// # Arguments
///
/// * `op` - The comparison operator, as XML writes it.
///
/// # Returns
///
/// The XTCE document.
fn criteria(op: &str) -> String {
    mission(
        r#"<ParameterTypeSet><IntegerParameterType name="P8"
          signed="false"><IntegerDataEncoding sizeInBits="8"/>
          </IntegerParameterType></ParameterTypeSet><ParameterSet>
          <Parameter name="K" parameterTypeRef="P8"/></ParameterSet>"#,
        &format!(
            r#"<MetaCommandSet><MetaCommand name="C">
              <CommandContainer name="CC"><EntryList/>
              <BaseContainer containerRef="Body"/></CommandContainer>
              </MetaCommand></MetaCommandSet>
            <CommandContainerSet>
              <CommandContainer name="Head"><EntryList>
              <ParameterRefEntry parameterRef="K"/></EntryList>
              </CommandContainer>
              <CommandContainer name="Body"><EntryList/>
              <BaseContainer containerRef="Head"><RestrictionCriteria>
              <Comparison parameterRef="K" value="3"
                comparisonOperator="{op}"/></RestrictionCriteria>
              </BaseContainer></CommandContainer>
            </CommandContainerSet>"#
        ),
    )
}

#[test]
fn command_criteria_other_than_equal_follow_command_criteria() {
    // Undefined 38: an == with a constant fixes the value; for != nothing
    // says what is sent.
    let text = criteria("!=");
    assert_rejects(&text, &criteria("=="), "command-criteria:reject");
    let got = resolved(&text, "command-criteria:reject").unwrap_err();
    assert!(got.contains("has '/Sat/K != 3'"), "{got}");
    assert!(got.contains("(undefined 38)"), "{got}");
    // checked: the value the application gives is sent, and checked.
    let m = runtime(&text, "command-criteria:checked");
    assert_eq!(packed(&m, "/Sat/C", &[("K", 4)]), Ok(vec![4]));
    assert!(packed(&m, "/Sat/C", &[("K", 3)]).is_err());
}
