//! Tests `--resolve-open assignment-parts-inherited` (undefined 174):
//! ArgumentAssignments to parts of one argument in more than one
//! meta-command of an inheritance chain. The Green Book's Table 4-20 says
//! a derived meta-command's assignment to an argument takes the place of
//! its base's (CCSDS 660.1-G-2), but no XTCE document says what one to a
//! part does to its base's assignments to other parts. `reject`, the
//! default, refuses it; `merge-parts` takes each part from the nearest
//! meta-command that assigns it; `derived-replaces-argument` takes the
//! derived meta-command's assignments to the argument alone. The same
//! part assigned at both levels takes the derived one's value under
//! every reading but `reject`, as Table 4-20 says for an argument.

mod assign;
mod xtce;

use assign::{assign, assigns, pack_d, TYPES};
use xtce::{assert_rejected, assert_unsupported, mission, runtime};

/// Makes a document of an abstract meta-command Base, with arguments `op`
/// and `x`, an aggregate AG of members m and n; an abstract Mid derived
/// from it, whose container places `op` then `x`; and D derived from Mid,
/// assigning `op` 10.
///
/// # Arguments
///
/// * `mid` - Mid's ArgumentAssignments.
/// * `d`   - D's, besides `op`'s.
///
/// # Returns
///
/// The XTCE document.
fn chain(mid: &str, d: &str) -> String {
    mission(
        "",
        &format!(
            r#"{TYPES}<MetaCommandSet>
            <MetaCommand name="Base" abstract="true"><ArgumentList>
              <Argument name="op" argumentTypeRef="U8"/>
              <Argument name="x" argumentTypeRef="AG"/></ArgumentList>
              <CommandContainer name="BaseC"><EntryList>
              <ArgumentRefEntry argumentRef="op"/></EntryList>
              </CommandContainer></MetaCommand>
            <MetaCommand name="Mid" abstract="true">
              <BaseMetaCommand metaCommandRef="Base">
              <ArgumentAssignmentList>{mid}</ArgumentAssignmentList>
              </BaseMetaCommand><CommandContainer name="MidC"><EntryList>
              <ArgumentRefEntry argumentRef="x"/></EntryList>
              <BaseContainer containerRef="BaseC"/></CommandContainer>
              </MetaCommand>
            <MetaCommand name="D"><BaseMetaCommand metaCommandRef="Mid">
              <ArgumentAssignmentList>
              <ArgumentAssignment argumentName="op" argumentValue="10"/>
              {d}</ArgumentAssignmentList></BaseMetaCommand>
              <CommandContainer name="DC"><EntryList/>
              <BaseContainer containerRef="MidC"/></CommandContainer>
              </MetaCommand></MetaCommandSet>"#
        ),
    )
}

/// Packs D under a reading of the point.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `reading` - The reading of assignment-parts-inherited.
///
/// # Returns
///
/// The packet.
///
/// # Errors
///
/// What packing says, where D can't be packed.
fn packed(text: &str, reading: &str) -> Result<Vec<u8>, String> {
    pack_d(&runtime(
        text,
        &format!("assignment-parts-inherited:{reading}"),
    ))
}

#[test]
fn parts_split_across_the_chain_are_rejected() {
    let doc = chain(&assign("x.m", "1"), &assign("x.n", "2"));
    assert_rejected(&doc, "assignment-parts-inherited:reject");
}

#[test]
fn parts_at_both_levels_are_rejected() {
    let doc = chain(
        &assigns(&[("x.m", "1"), ("x.n", "2")]),
        &assigns(&[("x.m", "3"), ("x.n", "4")]),
    );
    assert_rejected(&doc, "assignment-parts-inherited:reject");
}

#[test]
fn the_refusal_names_the_point_and_the_other_readings() {
    let doc = chain(&assign("x.m", "1"), &assign("x.n", "2"));
    assert_unsupported(&doc, "undefined 174");
    assert_unsupported(&doc, "merge-parts");
    assert_unsupported(&doc, "derived-replaces-argument");
}

#[test]
fn merge_parts_takes_each_part_from_the_nearest_assignment() {
    let doc = chain(&assign("x.m", "1"), &assign("x.n", "2"));
    assert_eq!(packed(&doc, "merge-parts"), Ok(vec![10, 1, 2]));
}

#[test]
fn merge_parts_takes_the_derived_value_of_a_part_both_assign() {
    let doc =
        chain(&assigns(&[("x.m", "1"), ("x.n", "2")]), &assign("x.m", "3"));
    assert_eq!(packed(&doc, "merge-parts"), Ok(vec![10, 3, 2]));
}

#[test]
fn derived_replaces_argument_takes_the_derived_parts_alone() {
    // The derived meta-command's parts assign all of x: the base's go.
    let doc = chain(
        &assigns(&[("x.m", "1"), ("x.n", "2")]),
        &assigns(&[("x.m", "3"), ("x.n", "4")]),
    );
    assert_eq!(
        packed(&doc, "derived-replaces-argument"),
        Ok(vec![10, 3, 4])
    );
    assert_eq!(packed(&doc, "merge-parts"), Ok(vec![10, 3, 4]));
}

#[test]
fn derived_replaces_argument_leaves_the_rest_to_the_program() {
    // The base's x.n goes with its x.m: the derived x.m alone leaves x.n
    // to the program, which isn't yet supported.
    let doc =
        chain(&assigns(&[("x.m", "1"), ("x.n", "2")]), &assign("x.m", "3"));
    let got = match xtce::try_compile_with(
        &[&doc],
        &xtce::Options::current(
            "assignment-parts-inherited:derived-replaces-argument",
        ),
    ) {
        Err(e) => e.to_string(),
        Ok(_) => panic!("compiled, but leaves x.n unassigned"),
    };
    assert!(got.contains("leave 'x.n' unassigned"), "{got}");
}

#[test]
fn merge_parts_lays_derived_parts_over_a_base_whole_value() {
    // Mid assigns x whole, which --resolve-open assignment-whole-value:json
    // reads (undefined 179); D assigns x.m.
    let whole = "{&quot;m&quot;: 1, &quot;n&quot;: 2}";
    let doc = chain(&assign("x", whole), &assign("x.m", "3"));
    let m = runtime(
        &doc,
        "assignment-parts-inherited:merge-parts,assignment-whole-value:json",
    );
    assert_eq!(pack_d(&m), Ok(vec![10, 3, 2]));
    // Without json the base's whole value is refused.
    let m = xtce::resolved(&doc, "assignment-parts-inherited:merge-parts");
    let got = m.unwrap_err();
    assert!(
        got.contains("assignment-whole-value:reject rejects it"),
        "{got}"
    );
}

#[test]
fn a_derived_whole_value_replaces_the_base_parts() {
    let whole = "{&quot;m&quot;: 5, &quot;n&quot;: 6}";
    let doc =
        chain(&assigns(&[("x.m", "1"), ("x.n", "2")]), &assign("x", whole));
    for reading in ["merge-parts", "derived-replaces-argument"] {
        let m = runtime(
            &doc,
            &format!(
                "assignment-parts-inherited:{reading},\
                 assignment-whole-value:json"
            ),
        );
        assert_eq!(pack_d(&m), Ok(vec![10, 5, 6]), "{reading}");
    }
}

#[test]
fn parts_in_one_meta_command_are_not_the_point() {
    // Mid assigns op, which D assigns again, whole: Table 4-20's case.
    let doc =
        chain(&assign("op", "9"), &assigns(&[("x.m", "1"), ("x.n", "2")]));
    xtce::compile(&doc);
}
