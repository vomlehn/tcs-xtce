//! Tests ArgumentAssignments whose argumentName names an element or
//! member of an argument (`x[0]`, `x.m`), which the XTCE 1.3 schema's
//! ExpandedNameReferenceNoPathType allows (the type of
//! ArgumentAssignmentType's argumentName, whose annotation says it is for
//! array and aggregate parts). tcs-xtce once refused every one as an
//! assignment to an unknown argument. Assignments that together give
//! every element and member of an argument fix it whole, in the run-time
//! codec and the generators alike; a reference to no part of the argument
//! is refused, and a part left to the program is refused as not yet
//! supported. What XTCE leaves undefined about them is tested in
//! assignment_repeated.rs (undefined 172), assignment_whole_and_part.rs
//! (173), assignment_parts_inherited.rs (174) and
//! assignment_variable_element.rs (175).

mod assign;
mod xtce;

use assign::{assign, assigns, derived, pack_d, packed, TYPES, WHOLE};
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::Datum;
use tcsxtce_parse::model::Lit;
use xtce::{
    assert_unsupported, compile, fixed_values, int, invalid, mission, node,
    runtime, unsupported,
};

#[test]
fn elements_assigned_together_fix_an_array_argument() {
    // As the suite's interaction-commands row 11: every element of x
    // assigned, by x[0] and x[1].
    let doc = derived(
        "AB",
        &assigns(&[("x[0]", "true"), ("x[1]", "false")]),
        WHOLE,
    );
    assert_eq!(packed(&doc), Ok(vec![10, 0x5a, 1, 0]));
    let m = compile(&doc);
    assert_eq!(
        fixed_values(&m, node(&m, "D")),
        vec![
            ("op".to_string(), int(10)),
            (
                "x".to_string(),
                Lit::Array(vec![Lit::Bool(true), Lit::Bool(false)])
            ),
        ]
    );
}

#[test]
fn members_assigned_together_fix_an_aggregate_argument() {
    // As the suite's interaction-commands row 30: every member of x
    // assigned, by x.m and x.n.
    let doc = derived("AG", &assigns(&[("x.n", "3"), ("x.m", "20")]), WHOLE);
    assert_eq!(packed(&doc), Ok(vec![10, 0x5a, 20, 3]));
}

#[test]
fn members_of_elements_and_elements_of_two_dimensions_are_assigned() {
    let doc = derived(
        "AA",
        &assigns(&[
            ("x[1].n", "4"),
            ("x[0].m", "1"),
            ("x[0].n", "2"),
            ("x[1].m", "3"),
        ]),
        WHOLE,
    );
    assert_eq!(packed(&doc), Ok(vec![10, 0x5a, 1, 2, 3, 4]));
    let mut parts = Vec::new();
    for r in 0..2 {
        for c in 0..3 {
            parts.push((format!("x[{r}][{c}]"), format!("{}", 10 * r + c)));
        }
    }
    let parts: Vec<(&str, &str)> = parts
        .iter()
        .map(|(n, v)| (n.as_str(), v.as_str()))
        .collect();
    let doc = derived("M2", &assigns(&parts), WHOLE);
    assert_eq!(packed(&doc), Ok(vec![10, 0x5a, 0, 1, 2, 10, 11, 12]));
}

#[test]
fn an_entry_placing_part_of_an_array_sends_the_elements_it_places() {
    // As row 11: the ArrayArgumentRefEntry's DimensionList places x[0]
    // alone; x[1] is assigned but not sent.
    let entry = r#"<ArrayArgumentRefEntry argumentRef="x"><DimensionList>
      <Dimension><StartingIndex><FixedValue>0</FixedValue></StartingIndex>
      <EndingIndex><FixedValue>0</FixedValue></EndingIndex></Dimension>
      </DimensionList></ArrayArgumentRefEntry>"#;
    for (first, want) in [("true", 1), ("false", 0)] {
        let doc = derived(
            "AB",
            &assigns(&[("x[0]", first), ("x[1]", "true")]),
            entry,
        );
        assert_eq!(packed(&doc), Ok(vec![10, 0x5a, want]), "{first}");
    }
}

#[test]
fn a_value_the_program_sets_is_checked_against_the_parts() {
    let doc = derived("AG", &assigns(&[("x.m", "20"), ("x.n", "3")]), WHOLE);
    let m = runtime(&doc, "");
    let c = m.meta_command(m.top(), "/Sat/D").unwrap();
    for (n, want) in [(3, true), (4, false)] {
        let mut store = m.store();
        store
            .set(m.argument(c, "x.m").unwrap(), Datum::Int(20))
            .unwrap();
        store
            .set(m.argument(c, "x.n").unwrap(), Datum::Int(n))
            .unwrap();
        let mut out = Buffer::with_capacity(32);
        let got = m.pack(c, &store, &mut out).map(|b| b.to_vec());
        assert_eq!(got.is_ok(), want, "x.n {n}: {got:?}");
    }
}

#[test]
fn the_one_member_of_an_aggregate_assigned_fixes_it() {
    // As the suite's interaction-commands row 30, whose aggregate has one
    // member: its one slot is checked against the member's value, not the
    // aggregate's.
    let doc = derived("A1", &assign("x.m", "20"), WHOLE);
    assert_eq!(packed(&doc), Ok(vec![10, 0x5a, 20]));
    let m = runtime(&doc, "");
    let c = m.meta_command(m.top(), "/Sat/D").unwrap();
    for (v, want) in [(20, true), (21, false)] {
        let mut store = m.store();
        store
            .set(m.argument(c, "x.m").unwrap(), Datum::Int(v))
            .unwrap();
        let mut out = Buffer::with_capacity(32);
        let got = m.pack(c, &store, &mut out).map(|b| b.to_vec());
        assert_eq!(got.is_ok(), want, "x.m {v}: {got:?}");
    }
}

#[test]
fn a_derived_command_is_chosen_by_the_parts_assigned() {
    // Decoding picks D by the value its bases encode: x, in Base's own
    // container here, compared part by part.
    let doc = mission(
        "",
        &format!(
            r#"{TYPES}<MetaCommandSet>
            <MetaCommand name="Base" abstract="true"><ArgumentList>
              <Argument name="x" argumentTypeRef="AG"/></ArgumentList>
              <CommandContainer name="BaseC"><EntryList>
              <ArgumentRefEntry argumentRef="x"/></EntryList>
              </CommandContainer></MetaCommand>
            <MetaCommand name="D"><BaseMetaCommand metaCommandRef="Base">
              <ArgumentAssignmentList>{}</ArgumentAssignmentList>
              </BaseMetaCommand><CommandContainer name="DC"><EntryList/>
              <BaseContainer containerRef="BaseC"/></CommandContainer>
              </MetaCommand>
            <MetaCommand name="E"><BaseMetaCommand metaCommandRef="Base">
              <ArgumentAssignmentList>{}</ArgumentAssignmentList>
              </BaseMetaCommand><CommandContainer name="EC"><EntryList/>
              <BaseContainer containerRef="BaseC"/></CommandContainer>
              </MetaCommand></MetaCommandSet>"#,
            assigns(&[("x.m", "1"), ("x.n", "2")]),
            assigns(&[("x.m", "1"), ("x.n", "3")]),
        ),
    );
    let m = runtime(&doc, "");
    assert_eq!(pack_d(&m), Ok(vec![1, 2]));
    let base = m.meta_command(m.top(), "/Sat/Base").unwrap();
    let mut scratch = m.scratch();
    for (data, want) in [([1u8, 2], "/Sat/D"), ([1, 3], "/Sat/E")] {
        let got = m.unpack(base, &data, &mut scratch).unwrap();
        let want = m.meta_command(m.top(), want).unwrap();
        assert_eq!(got, want, "{data:?}");
    }
    assert!(m.unpack(base, &[2, 2], &mut scratch).is_err());
}

#[test]
fn a_reference_to_no_part_of_the_argument_is_refused() {
    // Each, and whether it is an issue: an index outside the type's, or
    // applied to what is no array, is; a member or an argument that
    // doesn't exist is a reference that names nothing, which no
    // validation rule of XTCE requires to exist, and so is unsupported.
    let cases: [(&str, &str, &str, bool); 9] = [
        (
            "AG",
            "x.q",
            "it names member 'q' of 'x', of aggregate type /Sat/AG, which \
             has no member of that name",
            false,
        ),
        ("AB", "x[2]", "index 2 of 'x' is outside its type", true),
        (
            "AB",
            "x.m",
            "whose type /Sat/AB is an array, not an aggregate",
            false,
        ),
        (
            "AG",
            "x[0]",
            "whose type /Sat/AG is an aggregate, not an array",
            true,
        ),
        (
            "AG",
            "op.m",
            "whose type /Sat/U8 is an int, not an aggregate",
            false,
        ),
        (
            "U8",
            "op[0]",
            "whose type /Sat/U8 is an int, not an array",
            true,
        ),
        (
            "M2",
            "x[0]",
            "it gives 1 index for 'x', whose type /Sat/M2 has 2",
            true,
        ),
        (
            "AA",
            "x[0]",
            "an argumentValue can give no aggregate value",
            true,
        ),
        (
            "AG",
            "y.m",
            "unresolved argument reference 'y' in meta-command",
            false,
        ),
    ];
    for (ty, name, want, issue) in cases {
        let text = derived(ty, &assign(name, "1"), WHOLE);
        let got = if issue {
            invalid(&text)
        } else {
            unsupported(&text)
        };
        assert!(got.contains(want), "{name}: {got}");
    }
    // A name not of the form the schema's pattern allows
    // (ExpandedNameReferenceNoPathType) is refused by the schema check,
    // before any part is looked for.
    let attribute = "attribute argumentName of <ArgumentAssignment> is";
    let form = "which isn't a name, which may be followed";
    for name in ["x[a]", "x[0", "x..m", "Sat/x.m", "x.m:1"] {
        let got = invalid(&derived("AG", &assign(name, "1"), WHOLE));
        assert!(
            got.contains(attribute) && got.contains(form),
            "{name}: {got}"
        );
    }
    // A value that doesn't fit the part's type.
    let got = invalid(&derived(
        "AG",
        &assigns(&[("x.m", "256"), ("x.n", "1")]),
        WHOLE,
    ));
    assert!(got.contains("'x.m'"), "{got}");
}

#[test]
fn a_part_left_to_the_program_is_not_yet_supported() {
    // Part of an argument assigned, the rest left to the program. An
    // argument assigned whole and by a part in one list is
    // assignment_whole_and_part.rs's; an element of an array whose size
    // is known only when the command is sent,
    // assignment_variable_element.rs's; parts in more than one
    // meta-command of a chain, assignment_parts_inherited.rs's.
    assert_unsupported(
        &derived("AG", &assign("x.m", "1"), WHOLE),
        "leave 'x.n' unassigned",
    );
}

#[test]
fn a_part_named_in_an_argument_restriction_is_checked() {
    // A transmission constraint's ArgumentRestrictionList, reported as
    // written, may name a part too; one naming no part is refused.
    let doc = |name: &str| {
        mission(
            r#"<ParameterTypeSet><IntegerParameterType name="P8">
              <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
              </ParameterTypeSet><ParameterSet>
              <Parameter name="T" parameterTypeRef="P8"/></ParameterSet>"#,
            &format!(
                r#"{TYPES}<MetaCommandSet><MetaCommand name="C">
                <ArgumentList><Argument name="x" argumentTypeRef="AG"/>
                </ArgumentList><CommandContainer name="CC"><EntryList>
                <ArgumentRefEntry argumentRef="x"/></EntryList>
                </CommandContainer><TransmissionConstraintList>
                <TransmissionConstraint>
                <Comparison parameterRef="/Sat/T" value="1"/>
                <ArgumentRestrictionList>{}</ArgumentRestrictionList>
                </TransmissionConstraint></TransmissionConstraintList>
                </MetaCommand></MetaCommandSet>"#,
                assign(name, "1")
            ),
        )
    };
    compile(&doc("x.m"));
    let got = unsupported(&doc("x.q"));
    assert!(got.contains("it names member 'q' of"), "{got}");
}
