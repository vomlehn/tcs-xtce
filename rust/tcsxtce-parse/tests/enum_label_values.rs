//! Tests of a value of an enumerated type written in a document as
//! something that is none of the type's labels, such as a number
//! (contradictory 10). XTCE gives such a value as one of the type's
//! labels in every place, and tcs-xtce always reads it so; how it refuses
//! one that names no label follows where XTCE makes that a rule of
//! validity. An `appinfo` does so for an initialValue: a Parameter's and
//! an Argument's ("The value type must match", XTCE 1.3 schema, lines 1107
//! and 1692), an aggregate Member's (line 3681) and an enumerated type's
//! ("Label must be in the enumeration list to be valid", lines 3490 and
//! 3513), and for a ParameterToSet's NewValue (line 2268: "Value type
//! must match Parameter type", line 2256), so there it is refused as
//! invalid. Elsewhere only the schema's documentation says so: an
//! ArgumentAssignment's argumentValue (line 1364), a Comparison's value
//! (line 4697) and a ComparisonCheck's Value (line 4651); there it is
//! refused as unsupported. Each place is tried with a number that is a
//! label's value, with text that is no label, and with the label.

mod xtce;

use xtce::{command, invalid, mission, try_compile, unsupported};

/// An enumerated parameter type, E, whose labels are ON (1) and OFF (0),
/// with `attrs` on its element.
///
/// # Arguments
///
/// * `attrs` - Attributes for the type's element; nothing for none.
///
/// # Returns
///
/// The type's XML.
fn enum_ptype(attrs: &str) -> String {
    format!(
        r#"<EnumeratedParameterType name="E" {attrs}>
        <IntegerDataEncoding sizeInBits="8"/><EnumerationList>
        <Enumeration value="1" label="ON"/>
        <Enumeration value="0" label="OFF"/>
        </EnumerationList></EnumeratedParameterType>"#
    )
}

/// An enumerated argument type, AE, whose labels are ON (1) and OFF (0),
/// with `attrs` on its element.
///
/// # Arguments
///
/// * `attrs` - Attributes for the type's element; nothing for none.
///
/// # Returns
///
/// The type's XML.
fn enum_atype(attrs: &str) -> String {
    format!(
        r#"<EnumeratedArgumentType name="AE" {attrs}>
        <IntegerDataEncoding sizeInBits="8"/><EnumerationList>
        <Enumeration value="1" label="ON"/>
        <Enumeration value="0" label="OFF"/>
        </EnumerationList></EnumeratedArgumentType>"#
    )
}

/// Telemetry with the parameter P of type E, laid out by container C.
///
/// # Arguments
///
/// * `type_attrs`  - Attributes for E's element.
/// * `param_attrs` - Attributes for P's element.
/// * `more`        - What else C's SequenceContainer holds after its
///                   EntryList, such as a BaseContainer.
///
/// # Returns
///
/// The TelemetryMetaData's contents.
fn telemetry(type_attrs: &str, param_attrs: &str, more: &str) -> String {
    format!(
        r#"<ParameterTypeSet>{}</ParameterTypeSet><ParameterSet>
        <Parameter name="P" parameterTypeRef="E" {param_attrs}/>
        </ParameterSet><ContainerSet>
        <SequenceContainer name="Base"><EntryList>
        <ParameterRefEntry parameterRef="P"/></EntryList>
        </SequenceContainer>
        <SequenceContainer name="C"><EntryList/>{more}</SequenceContainer>
        </ContainerSet>"#,
        enum_ptype(type_attrs)
    )
}

/// The values each place is tried with that name no label of E or AE:
/// a number that is ON's value, one that is no value, and a misspelt
/// label.
const NOT_LABELS: [&str; 3] = ["1", "7", "On"];

/// Asserts that a message says what a refusal of a value that names no
/// label must: the value, that it names no label, the issue, and what to
/// write.
///
/// # Arguments
///
/// * `m` - The message.
/// * `v` - The value.
fn assert_says(m: &str, v: &str) {
    let m = m.replace('\n', " ");
    for want in [
        format!("value '{v}' names no label of enumerated type"),
        "(contradictory 10)".to_string(),
    ] {
        assert!(m.contains(&want), "{v}: {want}: {m}");
    }
    let fix = if v == "1" {
        "write its label 'ON'"
    } else {
        "write one of its labels, such as 'ON'"
    };
    assert!(m.contains(fix), "{v}: {fix}: {m}");
}

#[test]
fn a_parameters_initial_value_that_is_no_label_is_invalid() {
    for v in NOT_LABELS {
        let doc =
            mission(&telemetry("", &format!("initialValue=\"{v}\""), ""), "");
        assert_says(&invalid(&doc), v);
    }
}

#[test]
fn an_enumerated_types_initial_value_that_is_no_label_is_invalid() {
    for v in NOT_LABELS {
        let doc =
            mission(&telemetry(&format!("initialValue=\"{v}\""), "", ""), "");
        assert_says(&invalid(&doc), v);
    }
}

/// Commanding with the argument A of type AE, laid out by meta-command
/// Cmd, and `more` after it in the MetaCommandSet.
///
/// # Arguments
///
/// * `type_attrs` - Attributes for AE's element.
/// * `arg_attrs`  - Attributes for A's element.
/// * `more`       - More meta-commands.
///
/// # Returns
///
/// The CommandMetaData's contents.
fn commanding(type_attrs: &str, arg_attrs: &str, more: &str) -> String {
    format!(
        r#"<ArgumentTypeSet>{}</ArgumentTypeSet><MetaCommandSet>{}{more}
        </MetaCommandSet>"#,
        enum_atype(type_attrs),
        command(
            "Cmd",
            &format!(
                r#"<Argument name="A" argumentTypeRef="AE" {arg_attrs}/>"#
            ),
            r#"<ArgumentRefEntry argumentRef="A"/>"#,
        )
    )
}

#[test]
fn an_arguments_initial_value_that_is_no_label_is_invalid() {
    for v in NOT_LABELS {
        let tc = commanding("", &format!("initialValue=\"{v}\""), "");
        assert_says(&invalid(&mission("", &tc)), v);
    }
}

#[test]
fn an_enumerated_argument_types_initial_value_that_is_no_label_is_invalid() {
    for v in NOT_LABELS {
        let tc = commanding(&format!("initialValue=\"{v}\""), "", "");
        assert_says(&invalid(&mission("", &tc)), v);
    }
}

/// Telemetry with the aggregate parameter G, whose member M is of type
/// E, with `attrs` on M's element, laid out by container C.
///
/// # Arguments
///
/// * `attrs` - Attributes for M's element.
///
/// # Returns
///
/// The TelemetryMetaData's contents.
fn member_telemetry(attrs: &str) -> String {
    format!(
        r#"<ParameterTypeSet>{}<AggregateParameterType name="GT">
        <MemberList><Member name="M" typeRef="E" {attrs}/></MemberList>
        </AggregateParameterType></ParameterTypeSet><ParameterSet>
        <Parameter name="G" parameterTypeRef="GT"/></ParameterSet>
        <ContainerSet><SequenceContainer name="C"><EntryList>
        <ParameterRefEntry parameterRef="G"/></EntryList>
        </SequenceContainer></ContainerSet>"#,
        enum_ptype("")
    )
}

#[test]
fn a_members_initial_value_that_is_no_label_is_invalid() {
    for v in NOT_LABELS {
        let tm = member_telemetry(&format!("initialValue=\"{v}\""));
        assert_says(&invalid(&mission(&tm, "")), v);
    }
}

/// Commanding whose meta-command Sub extends Cmd, assigning `value` to
/// its argument A.
///
/// # Arguments
///
/// * `value` - The argumentValue.
///
/// # Returns
///
/// The CommandMetaData's contents.
fn assigning(value: &str) -> String {
    let sub = format!(
        r#"<MetaCommand name="Sub"><BaseMetaCommand metaCommandRef="Cmd">
        <ArgumentAssignmentList><ArgumentAssignment argumentName="A"
        argumentValue="{value}"/></ArgumentAssignmentList>
        </BaseMetaCommand></MetaCommand>"#
    );
    commanding("", "", &sub)
}

#[test]
fn an_argument_assignment_that_is_no_label_is_unsupported() {
    for v in NOT_LABELS {
        assert_says(&unsupported(&mission("", &assigning(v))), v);
    }
}

/// Commanding whose meta-command Cmd sets P to `value` once verified.
///
/// # Arguments
///
/// * `value` - The NewValue.
///
/// # Returns
///
/// The CommandMetaData's contents.
fn setting(value: &str) -> String {
    format!(
        r#"<MetaCommandSet><MetaCommand name="Cmd">
        <CommandContainer name="CmdC"><EntryList/></CommandContainer>
        <ParameterToSetList><ParameterToSet parameterRef="P">
        <NewValue>{value}</NewValue></ParameterToSet></ParameterToSetList>
        </MetaCommand></MetaCommandSet>"#
    )
}

#[test]
fn a_new_value_that_is_no_label_is_invalid() {
    for v in NOT_LABELS {
        let doc = mission(&telemetry("", "", ""), &setting(v));
        assert_says(&invalid(&doc), v);
    }
}

/// C's BaseContainer, restricted by a Comparison of P with `value`.
///
/// # Arguments
///
/// * `value` - The Comparison's value.
///
/// # Returns
///
/// The BaseContainer's XML.
fn comparing(value: &str) -> String {
    format!(
        r#"<BaseContainer containerRef="Base"><RestrictionCriteria>
        <Comparison parameterRef="P" value="{value}"/>
        </RestrictionCriteria></BaseContainer>"#
    )
}

/// C's BaseContainer, restricted by a ComparisonCheck of P with `value`.
///
/// # Arguments
///
/// * `value` - The ComparisonCheck's Value.
///
/// # Returns
///
/// The BaseContainer's XML.
fn checking(value: &str) -> String {
    format!(
        r#"<BaseContainer containerRef="Base"><RestrictionCriteria>
        <BooleanExpression><Condition>
        <ParameterInstanceRef parameterRef="P"/>
        <ComparisonOperator>==</ComparisonOperator><Value>{value}</Value>
        </Condition></BooleanExpression>
        </RestrictionCriteria></BaseContainer>"#
    )
}

#[test]
fn a_comparison_value_that_is_no_label_is_unsupported() {
    for v in NOT_LABELS {
        let doc = mission(&telemetry("", "", &comparing(v)), "");
        assert_says(&unsupported(&doc), v);
    }
}

#[test]
fn a_comparison_check_value_that_is_no_label_is_unsupported() {
    for v in NOT_LABELS {
        let doc = mission(&telemetry("", "", &checking(v)), "");
        assert_says(&unsupported(&doc), v);
    }
}

#[test]
fn a_label_is_taken_in_every_place() {
    let on = r#"initialValue="ON""#;
    let docs = [
        mission(&telemetry(on, on, &comparing("ON")), ""),
        mission(&telemetry("", "", &checking("OFF")), &setting("OFF")),
        mission("", &commanding(on, on, "")),
        mission("", &assigning("OFF")),
        mission(&member_telemetry(on), ""),
    ];
    for doc in docs {
        if let Err(e) = try_compile(&doc) {
            panic!("{}: {e}\n{doc}", e.class());
        }
    }
}
