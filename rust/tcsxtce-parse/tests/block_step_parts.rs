//! Tests a BlockMetaCommand step's ArgumentAssignments to an element or
//! member of an argument (`x.m`, `v[0]`), which the XTCE 1.3 schema's
//! ExpandedNameReferenceNoPathType allows. They follow `--resolve-open
//! block-step-values` (undefined 60) part by part: under `any-source`,
//! the parts a step doesn't give take their values from the meta-command's
//! assignments; under `step-only`, a part the step leaves is refused as a
//! whole argument it leaves is. A step's value for a part an assignment
//! fixes follows `block-step-override`, part by part too.

mod xtce;

use tcsxtce_parse::dynxtce::numbered;
use tcsxtce_parse::dynxtce::{Mission, Options};
use tcsxtce_parse::resolve::Resolutions;
use tcsxtce_parse::setting::Spelling;
use xtce::TCSXTCE_0;

/// Makes a document of SpaceSystem `Sat`: an aggregate type AG of members
/// m and n, 8-bit integers; an array type V of them whose size the
/// argument `count` gives; a meta-command `Pair`, placing an AG
/// argument `x`; an abstract `Base`, placing one too, and `Set`, derived
/// from it, assigning `x.m` 1 and `x.n` 2; and `Var`, placing `count`
/// and a V argument `v`.
///
/// # Arguments
///
/// * `block` - A BlockMetaCommand.
///
/// # Returns
///
/// The document's XML.
fn doc(block: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<SpaceSystem name="Sat" xmlns="http://www.omg.org/spec/XTCE/20250214">
  <CommandMetaData>
    <ArgumentTypeSet>
      <IntegerArgumentType name="A8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
      <AggregateArgumentType name="AG"><MemberList>
        <Member name="m" typeRef="A8"/><Member name="n" typeRef="A8"/>
        </MemberList></AggregateArgumentType>
      <ArrayArgumentType name="V" arrayTypeRef="A8"><DimensionList>
        <Dimension><StartingIndex><FixedValue>0</FixedValue>
        </StartingIndex><EndingIndex><DynamicValue>
        <ArgumentInstanceRef argumentRef="count"/>
        <LinearAdjustment intercept="-1"/></DynamicValue></EndingIndex>
        </Dimension></DimensionList></ArrayArgumentType>
    </ArgumentTypeSet>
    <MetaCommandSet>
      <MetaCommand name="Pair">
        <ArgumentList><Argument name="x" argumentTypeRef="AG"/>
        </ArgumentList>
        <CommandContainer name="PairC"><EntryList>
          <ArgumentRefEntry argumentRef="x"/>
        </EntryList></CommandContainer>
      </MetaCommand>
      <MetaCommand name="Base" abstract="true">
        <ArgumentList><Argument name="x" argumentTypeRef="AG"/>
        </ArgumentList>
        <CommandContainer name="BaseC"><EntryList>
          <ArgumentRefEntry argumentRef="x"/>
        </EntryList></CommandContainer>
      </MetaCommand>
      <MetaCommand name="Set">
        <BaseMetaCommand metaCommandRef="Base">
          <ArgumentAssignmentList>
            <ArgumentAssignment argumentName="x.m" argumentValue="1"/>
            <ArgumentAssignment argumentName="x.n" argumentValue="2"/>
          </ArgumentAssignmentList>
        </BaseMetaCommand>
        <CommandContainer name="SetC"><EntryList/>
          <BaseContainer containerRef="BaseC"/></CommandContainer>
      </MetaCommand>
      <MetaCommand name="Var">
        <ArgumentList><Argument name="count" argumentTypeRef="A8"/>
          <Argument name="v" argumentTypeRef="V"/></ArgumentList>
        <CommandContainer name="VarC"><EntryList>
          <ArgumentRefEntry argumentRef="count"/>
          <ArgumentRefEntry argumentRef="v"/>
        </EntryList></CommandContainer>
      </MetaCommand>
      {block}
    </MetaCommandSet>
  </CommandMetaData>
</SpaceSystem>
"#
    )
}

/// Makes a BlockMetaCommand `B` of one step.
///
/// # Arguments
///
/// * `command` - The meta-command the step names.
/// * `values`  - `(argumentName, argumentValue)` for each value it gives.
///
/// # Returns
///
/// The XML.
fn block(command: &str, values: &[(&str, &str)]) -> String {
    let list: String = values
        .iter()
        .map(|(n, v)| {
            format!(
                r#"<ArgumentAssignment argumentName="{n}"
                  argumentValue="{v}"/>"#
            )
        })
        .collect();
    format!(
        r#"<BlockMetaCommand name="B"><MetaCommandStepList>
          <MetaCommandStep metaCommandRef="{command}">
          <ArgumentAssignmentList>{list}</ArgumentAssignmentList>
          </MetaCommandStep></MetaCommandStepList></BlockMetaCommand>"#
    )
}

/// Reads a document for the run-time codec, resolving open issues as
/// tcs-xtce 0 did and then as given.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `resolve` - `issue:resolution` entries, as `--resolve-open` takes.
///
/// # Returns
///
/// The mission.
///
/// # Errors
///
/// The error's text, if the document is refused.
fn read(text: &str, resolve: &[&str]) -> Result<Mission, String> {
    let given = std::iter::once(TCSXTCE_0).chain(resolve.iter().copied());
    let opts = Options {
        resolve: Resolutions::parse(given).unwrap(),
        ..Options::default()
    };
    Mission::read_from_opts(numbered([text.as_bytes()]), &opts)
        .map_err(|e| e.render(Spelling::CommandLine))
}

/// Packs block B.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `resolve` - As [`read`] takes them.
///
/// # Returns
///
/// The packets.
///
/// # Panics
///
/// If the document is refused or the block can't be packed.
fn packets(text: &str, resolve: &[&str]) -> Vec<Vec<u8>> {
    let m = read(text, resolve).unwrap();
    let b = m.block(m.top(), "/Sat/B").unwrap();
    let mut out = Vec::new();
    m.pack_block(b, |p| out.push(p.to_vec())).unwrap();
    out
}

#[test]
fn a_step_may_give_an_argument_by_its_parts() {
    let text = doc(&block("Pair", &[("x.n", "4"), ("x.m", "3")]));
    assert_eq!(packets(&text, &[]), [vec![3, 4]]);
    let m = read(&text, &["block-step-values:step-only"]).unwrap();
    let b = m.block(m.top(), "/Sat/B").unwrap();
    assert_eq!(
        m.block_steps(b)[0].arguments,
        [("x.n".into(), "4".into()), ("x.m".into(), "3".into())]
    );
}

#[test]
fn a_part_given_twice_in_a_step_follows_assignment_repeated() {
    // Undefined 172, for a step's list as for a BaseMetaCommand's.
    let text = doc(&block("Pair", &[("x.m", "3"), ("x.n", "4"), ("x.m", "5")]));
    let e = read(&text, &["assignment-repeated:reject"]).unwrap_err();
    assert!(e.contains("assignment-repeated:reject rejects it"), "{e}");
    assert!(e.contains("assigns 'x.m' more than once"), "{e}");
    assert_eq!(
        packets(&text, &["assignment-repeated:last-wins"]),
        [vec![5, 4]]
    );
}

#[test]
fn a_part_with_no_value_from_anywhere_is_refused() {
    let e = read(&doc(&block("Pair", &[("x.m", "3")])), &[]).unwrap_err();
    assert!(e.contains("'x' (its part 'x.n')"), "{e}");
}

#[test]
fn any_source_takes_the_parts_a_step_leaves_from_the_assignments() {
    // Set assigns x.m 1 and x.n 2; the step's x.m takes the place of the
    // assignment's under block-step-override:step, and x.n stays 2.
    let text = doc(&block("Set", &[("x.m", "3")]));
    assert_eq!(packets(&text, &["block-step-override:step"]), [vec![3, 2]]);
}

#[test]
fn a_step_value_for_an_assigned_part_is_rejected_by_default() {
    let text = doc(&block("Set", &[("x.m", "3")]));
    let e = read(&text, &["block-step-override:reject"]).unwrap_err();
    assert!(e.contains("already assigns the value '1'"), "{e}");
    assert!(e.contains("(undefined 60)"), "{e}");
}

#[test]
fn step_only_refuses_a_part_the_step_leaves() {
    let text = doc(&block("Set", &[("x.m", "3")]));
    let e = read(
        &text,
        &["block-step-override:step", "block-step-values:step-only"],
    )
    .unwrap_err();
    assert!(
        e.contains(
            "it leaves the argument 'x' (its part 'x.n') of the \
             meta-command /Sat/Set to an ArgumentAssignment"
        ),
        "{e}"
    );
}

#[test]
fn reject_refuses_a_part_the_step_leaves() {
    let text = doc(&block("Set", &[("x.m", "3")]));
    let e = read(
        &text,
        &["block-step-override:step", "block-step-values:reject"],
    )
    .unwrap_err();
    assert!(e.contains("block-step-values:reject rejects it"), "{e}");
}

#[test]
fn a_step_naming_no_part_is_refused() {
    let e = read(&doc(&block("Pair", &[("x.q", "3"), ("x.m", "1")])), &[])
        .unwrap_err();
    assert!(e.contains("it names member 'q' of"), "{e}");
}

#[test]
fn a_step_value_for_a_part_is_checked_against_its_type() {
    let e = read(&doc(&block("Pair", &[("x.m", "300"), ("x.n", "1")])), &[])
        .unwrap_err();
    assert!(e.contains("x.m"), "{e}");
}

#[test]
fn a_step_giving_an_argument_whole_and_by_a_part_is_not_yet_supported() {
    // The whole value comes second: an aggregate's whole value, first,
    // would be refused as no value of its type.
    let e = read(&doc(&block("Pair", &[("x.m", "1"), ("x", "3")])), &[])
        .unwrap_err();
    assert!(e.contains("both whole and by a part"), "{e}");
    assert!(e.contains("aren't yet supported"), "{e}");
}

#[test]
fn a_step_value_for_an_element_of_an_array_sized_when_sent_is_not_yet_supported(
) {
    let e = read(&doc(&block("Var", &[("count", "2"), ("v[0]", "1")])), &[])
        .unwrap_err();
    assert!(e.contains("an array whose size is known only when"), "{e}");
}
