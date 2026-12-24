//! Checks the readings of points XTCE leaves open about meta-commands
//! that `--resolve-open` chooses: an argument with no value
//! (`argument-no-value`), a base meta-command's argument assignments
//! (`base-assignments`), a base's initialValue against a derived
//! meta-command's assignment (`assignment-initial`), criteria on a
//! command's fields (`command-criteria`), an Interlock's progress
//! percentage at other stages (`progress-stage`) and the order of
//! inherited transmission constraints (`sending-inheritance`): each
//! default refusal, and each other reading's effect on the run-time
//! codec; and an inherited Interlock and alarm suspensions, which need no
//! reading.

mod xtce;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{Datum, Mission};
use xtce::{
    assert_rejected, assert_rejects, mission, resolved, runtime, U8_ARG,
};

/// Makes a document of commands, with the 8-bit argument type U8.
///
/// # Arguments
///
/// * `commands` - The MetaCommandSet's content.
///
/// # Returns
///
/// The XTCE document.
fn commands(commands: &str) -> String {
    mission(
        "",
        &format!("{U8_ARG}<MetaCommandSet>{commands}</MetaCommandSet>"),
    )
}

/// An abstract meta-command Base, placing arguments K and L, and D,
/// extending it.
///
/// # Arguments
///
/// * `base` - What D's BaseMetaCommand holds.
///
/// # Returns
///
/// The XTCE document.
fn derived(base: &str) -> String {
    commands(&format!(
        r#"<MetaCommand name="Base" abstract="true"><ArgumentList>
          <Argument name="K" argumentTypeRef="U8"/>
          <Argument name="L" argumentTypeRef="U8"/></ArgumentList>
          <CommandContainer name="BaseC"><EntryList>
          <ArgumentRefEntry argumentRef="K"/>
          <ArgumentRefEntry argumentRef="L"/></EntryList>
          </CommandContainer></MetaCommand>
        <MetaCommand name="D">
          <BaseMetaCommand metaCommandRef="Base">{base}</BaseMetaCommand>
          <CommandContainer name="DC"><EntryList/>
          <BaseContainer containerRef="BaseC"/></CommandContainer>
          </MetaCommand>"#
    ))
}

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

#[test]
fn base_without_assignments_follows_base_assignments() {
    // Contradictory 24: the schema lets a BaseMetaCommand leave its
    // ArgumentAssignmentList out; its annotation calls it required.
    let some = r#"<ArgumentAssignmentList><ArgumentAssignment
        argumentName="K" argumentValue="1"/></ArgumentAssignmentList>"#;
    let text = derived("");
    assert_rejects(&text, &derived(some), "base-assignments:reject");
    let got = resolved(&text, "base-assignments:reject").unwrap_err();
    assert!(got.contains("BaseMetaCommand, /Sat/Base, has no"), "{got}");
    assert!(got.contains("(contradictory 24)"), "{got}");
    // optional: D is Base with nothing assigned.
    let m = runtime(&text, "base-assignments:optional");
    assert_eq!(packed(&m, "/Sat/D", &[("K", 4), ("L", 5)]), Ok(vec![4, 5]));
}

/// Commands whose base gives something about sending them: telemetry
/// parameter P; Base, abstract, placing K and giving `base`; and D,
/// extending it, assigning K 1 and giving `own`.
///
/// # Arguments
///
/// * `base` - What Base gives after its CommandContainer.
/// * `own`  - What D gives after its CommandContainer.
///
/// # Returns
///
/// The XTCE document.
fn sending(base: &str, own: &str) -> String {
    mission(
        r#"<ParameterTypeSet><IntegerParameterType name="P8"
          signed="false"><IntegerDataEncoding sizeInBits="8"/>
          </IntegerParameterType></ParameterTypeSet><ParameterSet>
          <Parameter name="P" parameterTypeRef="P8"/></ParameterSet>"#,
        &format!(
            r#"{U8_ARG}<MetaCommandSet>
            <MetaCommand name="Base" abstract="true"><ArgumentList>
              <Argument name="K" argumentTypeRef="U8"/></ArgumentList>
              <CommandContainer name="BaseC"><EntryList>
              <ArgumentRefEntry argumentRef="K"/></EntryList>
              </CommandContainer>{base}</MetaCommand>
            <MetaCommand name="D"><BaseMetaCommand metaCommandRef="Base">
              <ArgumentAssignmentList><ArgumentAssignment argumentName="K"
              argumentValue="1"/></ArgumentAssignmentList></BaseMetaCommand>
              <CommandContainer name="DC"><EntryList/>
              <BaseContainer containerRef="BaseC"/></CommandContainer>
              {own}</MetaCommand></MetaCommandSet>"#
        ),
    )
}

/// An Interlock on SpaceSystem Sat.
const INTERLOCK: &str = r#"<Interlock scopeToSpaceSystem="/Sat"/>"#;

#[test]
fn an_inherited_interlock_and_suspensions_need_no_reading() {
    // Undefined 57: the specification and schema don't say how a derived
    // meta-command inherits its base's Interlock and alarm suspensions,
    // and the Element Description's Table 4-20 settles it, so the default
    // takes them as it says, refusing nothing.
    let text = sending(INTERLOCK, "");
    let m = runtime(&text, "sending-inheritance:reject");
    let d = m.meta_command(m.top(), "/Sat/D").unwrap();
    assert_eq!(m.interlock(d).map(|i| i.by.as_str()), Some("/Sat/Base"));
    // D's own Interlock overrides its base's.
    let m =
        runtime(&sending(INTERLOCK, INTERLOCK), "sending-inheritance:reject");
    let d = m.meta_command(m.top(), "/Sat/D").unwrap();
    assert_eq!(m.interlock(d).map(|i| i.by.as_str()), Some("/Sat/D"));
    let suspend = r#"<ParametersToSuspendAlarmsOnSet>
        <ParameterToSuspendAlarmsOn parameterRef="P" suspenseTime="PT1S"/>
        </ParametersToSuspendAlarmsOnSet>"#;
    assert_eq!(
        resolved(&sending(suspend, ""), "sending-inheritance:reject"),
        Ok(())
    );
    // One TransmissionConstraintList alone, a base's, is in one order
    // under either reading.
    assert_eq!(
        resolved(
            &sending(&constraint(1), ""),
            "sending-inheritance:reject,constraint-sense:send-when-true"
        ),
        Ok(())
    );
}

/// A TransmissionConstraintList of one constraint, that P is a value.
///
/// # Arguments
///
/// * `value` - The value.
///
/// # Returns
///
/// Its XML.
fn constraint(value: u8) -> String {
    format!(
        r#"<TransmissionConstraintList><TransmissionConstraint>
          <Comparison parameterRef="P" value="{value}"/>
          </TransmissionConstraint></TransmissionConstraintList>"#
    )
}

#[test]
fn inherited_constraints_come_in_the_order_each_reading_says() {
    // Contradictory 90: the Element Description's Table 4-20 puts D's
    // own constraints before its base's; the schema appends them to its
    // base's.
    let text = sending(&constraint(1), &constraint(2));
    assert_rejects(
        &text,
        &sending("", &constraint(2)),
        "sending-inheritance:reject",
    );
    let got = resolved(&text, "sending-inheritance:reject").unwrap_err();
    assert!(got.contains("/Sat/D and /Sat/Base"), "{got}");
    assert!(
        got.contains("each give a TransmissionConstraintList"),
        "{got}"
    );
    assert!(got.contains("(contradictory 90)"), "{got}");
    for (reading, want) in [
        ("sending-inheritance:inherit", ["/Sat/D", "/Sat/Base"]),
        ("sending-inheritance:base-first", ["/Sat/Base", "/Sat/D"]),
    ] {
        let flags = format!("{reading},constraint-sense:send-when-true");
        let m = runtime(&text, &flags);
        let d = m.meta_command(m.top(), "/Sat/D").unwrap();
        let by: Vec<_> =
            m.constraints(d).iter().map(|c| c.by.as_str()).collect();
        assert_eq!(by, want, "{reading}");
    }
}

/// An Interlock that waits for a stage with a progress percentage.
///
/// # Arguments
///
/// * `stage` - The stage, as verificationToWaitFor names it.
///
/// # Returns
///
/// Its XML.
fn interlock(stage: &str) -> String {
    format!(
        r#"<Interlock scopeToSpaceSystem="/Sat"
          verificationToWaitFor="{stage}"
          verificationProgressPercentage="100"/>"#
    )
}

#[test]
fn progress_at_other_stages_follows_progress_stage() {
    // Contradictory 67: the schema says verificationProgressPercentage
    // applies only to queued or executing; the Element Description pairs
    // it with complete.
    let text = sending("", &interlock("complete"));
    let fine = sending("", &interlock("executing"));
    assert_rejects(&text, &fine, "progress-stage:reject");
    let got = resolved(&text, "progress-stage:reject").unwrap_err();
    assert!(got.contains("verificationToWaitFor complete"), "{got}");
    assert!(got.contains("(contradictory 67)"), "{got}");
    // warning: taken as given.
    let m = runtime(&text, "progress-stage:as-given");
    let d = m.meta_command(m.top(), "/Sat/D").unwrap();
    let il = m.interlock(d).unwrap();
    assert_eq!(
        (il.wait_for.as_str(), il.percent),
        ("complete", Some(100.0))
    );
}

/// A command C sending argument K of type T.
///
/// # Arguments
///
/// * `types` - The ArgumentTypeSet's content, which gives T.
/// * `attrs` - K's attributes after its type.
///
/// # Returns
///
/// The XTCE document.
fn unset(types: &str, attrs: &str) -> String {
    mission(
        "",
        &format!(
            r#"<ArgumentTypeSet>{types}</ArgumentTypeSet><MetaCommandSet>
            <MetaCommand name="C"><ArgumentList>
              <Argument name="K" argumentTypeRef="T" {attrs}/></ArgumentList>
              <CommandContainer name="CC"><EntryList>
              <ArgumentRefEntry argumentRef="K"/></EntryList>
              </CommandContainer></MetaCommand></MetaCommandSet>"#
        ),
    )
}

/// An 8-bit integer argument type T.
const T8: &str = r#"<IntegerArgumentType name="T">
    <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>"#;

/// An aggregate argument type T of members A, starting 1, and B, of
/// type U8.
///
/// # Arguments
///
/// * `b` - B's attributes after its type.
///
/// # Returns
///
/// The types' XML.
fn pair(b: &str) -> String {
    format!(
        r#"<IntegerArgumentType name="U8"><IntegerDataEncoding
          sizeInBits="8"/></IntegerArgumentType>
        <AggregateArgumentType name="T"><MemberList>
          <Member name="A" typeRef="U8" initialValue="1"/>
          <Member name="B" typeRef="U8" {b}/></MemberList>
        </AggregateArgumentType>"#
    )
}

#[test]
fn arguments_with_no_value_follow_argument_no_value() {
    // Undefined 37: nothing says what an argument nobody sets is sent as.
    let text = unset(T8, "");
    let fine = unset(T8, r#"initialValue="2""#);
    assert_rejects(&text, &fine, "argument-no-value:reject");
    let got = resolved(&text, "argument-no-value:reject").unwrap_err();
    assert!(
        got.contains("sends argument /Sat/C#K with no value"),
        "{got}"
    );
    assert!(got.contains("(undefined 37)"), "{got}");
    // An aggregate's member with no value; all of them with one.
    assert_rejects(
        &unset(&pair(""), ""),
        &unset(&pair(r#"initialValue="3""#), ""),
        "argument-no-value:reject",
    );
    // One an assignment fixes.
    let assigned = commands(
        r#"<MetaCommand name="Base" abstract="true"><ArgumentList>
          <Argument name="K" argumentTypeRef="U8"/></ArgumentList>
          <CommandContainer name="BaseC"><EntryList>
          <ArgumentRefEntry argumentRef="K"/></EntryList>
          </CommandContainer></MetaCommand>
        <MetaCommand name="D"><BaseMetaCommand metaCommandRef="Base">
          <ArgumentAssignmentList><ArgumentAssignment argumentName="K"
          argumentValue="1"/></ArgumentAssignmentList></BaseMetaCommand>
          <CommandContainer name="DC"><EntryList/>
          <BaseContainer containerRef="BaseC"/></CommandContainer>
          </MetaCommand>"#,
    );
    assert_eq!(resolved(&assigned, "argument-no-value:reject"), Ok(()));
    // zero: taken. The run-time codec, as the generated code does, packs
    // what the application sets, and zero where it sets nothing.
    let m = runtime(&text, "argument-no-value:zero");
    assert_eq!(packed(&m, "/Sat/C", &[("K", 4)]), Ok(vec![4]));
    assert_eq!(packed(&m, "/Sat/C", &[]), Ok(vec![0]));
    // An aggregate's member with no value is zero beside one with a value.
    let m = runtime(&unset(&pair(""), ""), "argument-no-value:zero");
    assert_eq!(packed(&m, "/Sat/C", &[]), Ok(vec![1, 0]));
    // An argument a derived command assigns takes the assigned value, and
    // one it leaves is zero.
    let text = derived(
        r#"<ArgumentAssignmentList><ArgumentAssignment argumentName="K"
          argumentValue="7"/></ArgumentAssignmentList>"#,
    );
    let m = runtime(&text, "argument-no-value:zero");
    assert_eq!(packed(&m, "/Sat/D", &[]), Ok(vec![7, 0]));
    // The pin tcsxtce-0 reads it as zero, but its run-time codec refused
    // to pack an argument the application didn't set, as the pin does.
    let m = runtime(&text, "argument-no-value:tcsxtce-0");
    let got = packed(&m, "/Sat/D", &[]).unwrap_err();
    assert!(got.contains("has no value"), "{got}");
}

/// An array argument type T of three elements of type U8.
///
/// # Arguments
///
/// * `elem` - U8's attributes after its name.
///
/// # Returns
///
/// The types' XML.
fn triple(elem: &str) -> String {
    format!(
        r#"<IntegerArgumentType name="U8" {elem}><IntegerDataEncoding
          sizeInBits="8"/></IntegerArgumentType>
        <ArrayArgumentType name="T" arrayTypeRef="U8"><DimensionList>
          <Dimension><StartingIndex><FixedValue>0</FixedValue>
          </StartingIndex><EndingIndex><FixedValue>2</FixedValue>
          </EndingIndex></Dimension></DimensionList>
        </ArrayArgumentType>"#
    )
}

#[test]
fn a_fixed_size_array_with_no_values_follows_argument_no_value() {
    // Undefined 37 reaches each element of an array of a fixed size, as
    // it reaches an aggregate's members: K's elements have no value.
    let text = unset(&triple(""), "");
    let fine = unset(&triple(r#"initialValue="2""#), "");
    assert_rejects(&text, &fine, "argument-no-value:reject");
    let got = resolved(&text, "argument-no-value:reject").unwrap_err();
    for says in [
        "sends argument /Sat/C#K with no value",
        "an array's elements",
        "(undefined 37)",
        "argument-no-value its other resolution, zero",
    ] {
        assert!(got.contains(says), "{says}: {got}");
    }
    // The array's own initialValue gives every element one.
    let own = unset(&triple(""), r#"initialValue="[4, 5, 6]""#);
    assert_eq!(resolved(&own, "argument-no-value:reject"), Ok(()));
    // zero: each element the application leaves unset is sent as zero.
    let m = runtime(&text, "argument-no-value:zero");
    assert_eq!(packed(&m, "/Sat/C", &[]), Ok(vec![0, 0, 0]));
    assert_eq!(packed(&m, "/Sat/C", &[("K[1]", 9)]), Ok(vec![0, 9, 0]));
    let m = runtime(&fine, "argument-no-value:zero");
    assert_eq!(packed(&m, "/Sat/C", &[("K[2]", 9)]), Ok(vec![2, 2, 9]));
}

/// An abstract meta-command Base, placing argument K, which may start
/// with an initialValue, and D, extending it and assigning K = 7.
///
/// # Arguments
///
/// * `own`   - K's attributes after its type.
/// * `type_` - The attributes of K's type, U8, after its name.
///
/// # Returns
///
/// The XTCE document.
fn assigned_initial(own: &str, type_: &str) -> String {
    mission(
        "",
        &format!(
            r#"<ArgumentTypeSet><IntegerArgumentType name="U8" {type_}>
              <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
              </ArgumentTypeSet><MetaCommandSet>
            <MetaCommand name="Base" abstract="true"><ArgumentList>
              <Argument name="K" argumentTypeRef="U8" {own}/></ArgumentList>
              <CommandContainer name="BaseC"><EntryList>
              <ArgumentRefEntry argumentRef="K"/></EntryList>
              </CommandContainer></MetaCommand>
            <MetaCommand name="D"><BaseMetaCommand metaCommandRef="Base">
              <ArgumentAssignmentList><ArgumentAssignment argumentName="K"
              argumentValue="7"/></ArgumentAssignmentList></BaseMetaCommand>
              <CommandContainer name="DC"><EntryList/>
              <BaseContainer containerRef="BaseC"/></CommandContainer>
              </MetaCommand></MetaCommandSet>"#
        ),
    )
}

#[test]
fn an_initial_value_against_an_assignment_follows_assignment_initial() {
    // Undefined 37: nothing says whether D, which assigns K = 7, sends
    // Base's initialValue 0 or the assignment.
    let own = assigned_initial(r#"initialValue="0""#, "");
    let agrees = assigned_initial(r#"initialValue="7""#, "");
    assert_rejects(&own, &agrees, "assignment-initial:reject");
    let got = resolved(&own, "assignment-initial:reject").unwrap_err();
    assert!(
        got.contains("argument /Sat/Base#K starts with its initialValue, 0"),
        "{got}"
    );
    assert!(got.contains("(K = 7)"), "{got}");
    assert!(got.contains("(undefined 37)"), "{got}");
    // The type's initialValue, and one with none at all, which
    // argument-no-value covers.
    let typed = assigned_initial("", r#"initialValue="3""#);
    assert_rejected(&typed, "assignment-initial:reject");
    let none = assigned_initial("", "");
    assert_eq!(resolved(&none, "assignment-initial:reject"), Ok(()));
    // assignment-wins: the assignment fixes the value, the initialValue
    // being only where K starts; a value the program sets is still
    // checked against it.
    for text in [&own, &typed] {
        let m = runtime(text, "assignment-initial:assignment-wins");
        assert_eq!(packed(&m, "/Sat/D", &[]), Ok(vec![7]));
        assert_eq!(packed(&m, "/Sat/D", &[("K", 7)]), Ok(vec![7]));
        assert!(packed(&m, "/Sat/D", &[("K", 3)]).is_err());
    }
    // The pin tcsxtce-0 reads it as assignment-wins, but its run-time
    // codec refused to pack the initialValue against the assignment, as
    // the pin does, until the program set the assigned value.
    let m = runtime(&own, "assignment-initial:tcsxtce-0");
    let got = packed(&m, "/Sat/D", &[]).unwrap_err();
    assert!(got.contains("criterion"), "{got}");
    assert_eq!(packed(&m, "/Sat/D", &[("K", 7)]), Ok(vec![7]));
}
