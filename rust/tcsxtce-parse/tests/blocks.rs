//! BlockMetaCommands, reported as data by the run-time codec, and the
//! names MetaCommandRefs give meta-commands.

mod xtce;

use tcsxtce_parse::dynxtce::numbered;
use tcsxtce_parse::dynxtce::{Form, Mission, Options, RunError};
use tcsxtce_parse::resolve::Resolutions;
use tcsxtce_parse::setting::Spelling;
use tcsxtce_parse::Buffer;
use xtce::{assert_rejects, resolved, TCSXTCE_0};

/// Makes a document: SpaceSystem `Sat`, with meta-commands `Valve` (an
/// argument `State` with no value), `Noop` (no arguments), an abstract
/// `Base` (an argument `Op`) and `Set`, derived from it, which assigns
/// `Op` and has an argument `Level` with an initialValue; and
/// SpaceSystem `Sat/Sub`, which imports `Valve` with a MetaCommandRef.
///
/// # Arguments
///
/// * `sat` - More of `Sat`'s MetaCommandSet.
/// * `sub` - More of `Sat/Sub`'s MetaCommandSet.
///
/// # Returns
///
/// The document's XML.
fn doc(sat: &str, sub: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<SpaceSystem name="Sat" xmlns="http://www.omg.org/spec/XTCE/20250214">
  <CommandMetaData>
    <ArgumentTypeSet>
      <IntegerArgumentType name="A8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
    </ArgumentTypeSet>
    <MetaCommandSet>
      <MetaCommand name="Valve">
        <ArgumentList><Argument name="State" argumentTypeRef="A8"/>
        </ArgumentList>
        <CommandContainer name="ValveC"><EntryList>
          <ArgumentRefEntry argumentRef="State"/>
        </EntryList></CommandContainer>
      </MetaCommand>
      <MetaCommand name="Noop">
        <CommandContainer name="NoopC"><EntryList>
          <FixedValueEntry binaryValue="00" sizeInBits="8"/>
        </EntryList></CommandContainer>
      </MetaCommand>
      <MetaCommand name="Base" abstract="true">
        <ArgumentList><Argument name="Op" argumentTypeRef="A8"/>
        </ArgumentList>
        <CommandContainer name="BaseC"><EntryList>
          <ArgumentRefEntry argumentRef="Op"/>
        </EntryList></CommandContainer>
      </MetaCommand>
      <MetaCommand name="Set">
        <BaseMetaCommand metaCommandRef="Base">
          <ArgumentAssignmentList>
            <ArgumentAssignment argumentName="Op" argumentValue="7"/>
          </ArgumentAssignmentList>
        </BaseMetaCommand>
        <ArgumentList>
          <Argument name="Level" argumentTypeRef="A8" initialValue="3"/>
        </ArgumentList>
        <CommandContainer name="SetC"><EntryList>
          <ArgumentRefEntry argumentRef="Level"/>
        </EntryList><BaseContainer containerRef="BaseC"/></CommandContainer>
      </MetaCommand>
      {sat}
    </MetaCommandSet>
  </CommandMetaData>
  <SpaceSystem name="Sub">
    <CommandMetaData>
      <MetaCommandSet>
        <MetaCommandRef>/Sat/Valve</MetaCommandRef>
        {sub}
      </MetaCommandSet>
    </CommandMetaData>
  </SpaceSystem>
</SpaceSystem>
"#
    )
}

/// Makes a BlockMetaCommand.
///
/// # Arguments
///
/// * `name`  - Its name.
/// * `steps` - Its MetaCommandSteps.
///
/// # Returns
///
/// The XML.
fn block(name: &str, steps: &str) -> String {
    format!(
        r#"<BlockMetaCommand name="{name}">
          <MetaCommandStepList>{steps}</MetaCommandStepList>
        </BlockMetaCommand>"#
    )
}

/// Makes a MetaCommandStep.
///
/// # Arguments
///
/// * `command` - The meta-command it names.
/// * `values`  - `(argument, value)` for each value it gives.
///
/// # Returns
///
/// The XML.
fn step(command: &str, values: &[(&str, &str)]) -> String {
    if values.is_empty() {
        return format!(r#"<MetaCommandStep metaCommandRef="{command}"/>"#);
    }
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
        r#"<MetaCommandStep metaCommandRef="{command}">
          <ArgumentAssignmentList>{list}</ArgumentAssignmentList>
        </MetaCommandStep>"#
    )
}

/// Reads a document, resolving open issues as tcs-xtce 0 did by default,
/// which these tests were written for, and then as given.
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

/// Reads a document that must be refused.
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Returns
///
/// The error's text.
///
/// # Panics
///
/// If the document is read.
fn refused(text: &str) -> String {
    refused_under(text, &[])
}

/// Reads a document that must be refused, resolving open issues as
/// [`read`] does.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `resolve` - `issue:resolution` entries, as `--resolve-open` takes.
///
/// # Returns
///
/// The error's text.
///
/// # Panics
///
/// If the document is read.
fn refused_under(text: &str, resolve: &[&str]) -> String {
    match read(text, resolve) {
        Ok(_) => panic!("the document was read"),
        Err(e) => e,
    }
}

#[test]
fn a_blocks_steps_are_reported_in_order() {
    let steps = [
        step("/Sat/Sub/Valve", &[("State", "1")]),
        step("/Sat/Noop", &[]),
        step("/Sat/Noop", &[]),
        step("/Sat/Set", &[("Level", "9")]),
        step("/Sat/Set", &[]),
    ]
    .concat();
    let m = read(&doc("", &block("Timed", &steps)), &[]).unwrap();
    assert!(m.warnings().is_empty(), "{:?}", m.warnings());
    let b = m.block(m.top(), "/Sat/Sub/Timed").unwrap();
    assert_eq!(m.block_path(b), "/Sat/Sub/Timed");
    let got: Vec<(String, Vec<(String, String)>)> = m
        .block_steps(b)
        .iter()
        .map(|s| (s.command.join("/"), s.arguments.clone()))
        .collect();
    let v = |n: &str, x: &str| (n.to_string(), x.to_string());
    assert_eq!(
        got,
        vec![
            ("Sat/Valve".to_string(), vec![v("State", "1")]),
            ("Sat/Noop".to_string(), vec![]),
            ("Sat/Noop".to_string(), vec![]),
            ("Sat/Set".to_string(), vec![v("Level", "9")]),
            ("Sat/Set".to_string(), vec![]),
        ]
    );
    let valve = m.meta_command(m.top(), "/Sat/Valve").unwrap();
    assert_eq!(m.block_step_command(b, 0), valve);
    let noop = m.meta_command(m.top(), "/Sat/Noop").unwrap();
    assert_eq!(m.block_step_command(b, 2), noop);
}

/// Packs a block of a document read under a reading of
/// `--resolve-open block-packets`.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `path`    - The block's path.
/// * `reading` - The reading, as `block-packets:<reading>`.
///
/// # Returns
///
/// The packets, in the order they are sent.
fn block_packets(text: &str, path: &str, reading: &str) -> Vec<Vec<u8>> {
    let m = read(text, &[reading]).unwrap();
    let b = m.block(m.top(), path).unwrap();
    let mut packets = Vec::new();
    m.pack_block(b, |p| packets.push(p.to_vec())).unwrap();
    packets
}

#[test]
fn a_blocks_packets_follow_block_packets() {
    // Ambiguous 110: XTCE doesn't say whether a block is one packet or one
    // for each step. Set's Op is assigned 7, and its Level is 3 unless
    // the step gives it.
    let steps = [
        step("/Sat/Sub/Valve", &[("State", "1")]),
        step("/Sat/Noop", &[]),
        step("/Sat/Set", &[("Level", "9")]),
        step("/Sat/Set", &[]),
    ]
    .concat();
    let text = doc("", &block("Timed", &steps));
    let one = doc("", &block("One", &step("/Sat/Noop", &[])));
    assert_rejects(&text, &one, "block-packets:reject");
    let got = resolved(&text, "block-packets:reject").unwrap_err();
    assert!(got.contains("BlockMetaCommand /Sat/Sub/Timed"), "{got}");
    assert!(got.contains("it has 4 steps"), "{got}");
    assert!(got.contains("(ambiguous 110)"), "{got}");
    assert!(got.contains("per-step, joined"), "{got}");
    let path = "/Sat/Sub/Timed";
    let per_step = block_packets(&text, path, "block-packets:per-step");
    assert_eq!(per_step, [vec![1], vec![0], vec![7, 9], vec![7, 3]]);
    let joined = block_packets(&text, path, "block-packets:joined");
    assert_eq!(joined, [vec![1, 0, 7, 9, 7, 3]]);
    // A block of one step is its step's packet under each.
    for reading in ["block-packets:per-step", "block-packets:joined"] {
        let got = block_packets(&one, "/Sat/Sub/One", reading);
        assert_eq!(got, [vec![0]], "{reading}");
    }
}

#[test]
fn a_meta_command_ref_names_the_meta_command_it_imports() {
    // Sub's own meta-command extends Valve by the name Sub imports it as.
    let sub = r#"<MetaCommand name="Open">
          <BaseMetaCommand metaCommandRef="Valve">
            <ArgumentAssignmentList>
              <ArgumentAssignment argumentName="State" argumentValue="1"/>
            </ArgumentAssignmentList>
          </BaseMetaCommand>
        </MetaCommand>"#;
    let m = read(&doc("", sub), &["name-scope:upward"]).unwrap();
    let valve = m.meta_command(m.top(), "/Sat/Valve").unwrap();
    assert_eq!(m.meta_command(m.top(), "/Sat/Sub/Valve").unwrap(), valve);
    let sub_id = m.space_system(m.top(), "/Sat/Sub").unwrap();
    assert_eq!(m.meta_command(sub_id, "Valve").unwrap(), valve);
    assert!(m.meta_command(m.top(), "/Sat/Sub/Open").is_ok());
}

#[test]
fn a_chain_of_meta_command_refs_is_followed() {
    let sub = r#"<MetaCommandRef>/Sat/Sub/Valve</MetaCommandRef>"#;
    // Far imports Sub's import of Valve.
    let text = doc("", "").replace(
        "</SpaceSystem>\n</SpaceSystem>",
        &format!(
            r#"</SpaceSystem>
  <SpaceSystem name="Far"><CommandMetaData><MetaCommandSet>
    {sub}
  </MetaCommandSet></CommandMetaData></SpaceSystem>
</SpaceSystem>"#
        ),
    );
    let m = read(&text, &[]).unwrap();
    let valve = m.meta_command(m.top(), "/Sat/Valve").unwrap();
    assert_eq!(m.meta_command(m.top(), "/Sat/Far/Valve").unwrap(), valve);
}

#[test]
fn a_loop_of_meta_command_refs_is_refused_naming_each_link() {
    let text = doc("", "<MetaCommandRef>/Sat/Far/Loop</MetaCommandRef>")
        .replace(
            "</SpaceSystem>\n</SpaceSystem>",
            r#"</SpaceSystem>
  <SpaceSystem name="Far"><CommandMetaData><MetaCommandSet>
    <MetaCommandRef>/Sat/Sub/Loop</MetaCommandRef>
  </MetaCommandSet></CommandMetaData></SpaceSystem>
</SpaceSystem>"#,
        );
    let e = refused(&text);
    assert!(e.contains("MetaCommandRef loop"), "{e}");
    assert!(e.contains("/Sat/Sub/Loop names /Sat/Far/Loop names"), "{e}");
}

#[test]
fn a_meta_command_ref_naming_itself_is_a_loop() {
    let text = doc("", "<MetaCommandRef>/Sat/Sub/Loop</MetaCommandRef>");
    let e = refused(&text);
    assert!(e.contains("MetaCommandRef loop"), "{e}");
    assert!(
        e.contains(
            "the MetaCommandRef '/Sat/Sub/Loop' in SpaceSystem /Sat/Sub \
             names /Sat/Sub/Loop, the name it gives the meta-command there \
             itself, so it refers to itself"
        ),
        "{e}"
    );
}

#[test]
fn a_loop_of_meta_command_refs_across_documents_names_its_place() {
    // B's reference closes the loop, so the error is placed at it: at
    // its MetaCommandSet, in document 2, line 3. A's is further down.
    let space = |name: &str, other: &str, gap: usize| {
        format!(
            r#"<SpaceSystem name="{name}"
    xmlns="http://www.omg.org/spec/XTCE/20250214">{}
  <CommandMetaData><MetaCommandSet>
    <MetaCommandRef>/{other}/X</MetaCommandRef>
  </MetaCommandSet></CommandMetaData>
</SpaceSystem>"#,
            "\n".repeat(gap)
        )
    };
    let (a, b) = (space("A", "B", 4), space("B", "A", 0));
    // Each names the other's root by an absolute path (undefined 101).
    let e = Mission::read_from_with(
        numbered([a.as_bytes(), b.as_bytes()]),
        &Resolutions::parse(["absolute-path:root-named"]).unwrap(),
    )
    .expect_err("the loop is refused")
    .render(Spelling::CommandLine);
    assert!(e.contains("MetaCommandRef loop"), "{e}");
    assert!(e.contains("document 2: 3:"), "{e}");
}

#[test]
fn a_meta_command_ref_may_not_take_a_name_in_use() {
    let e =
        refused(&doc("<MetaCommandRef>/Sat/Sub/Valve</MetaCommandRef>", ""));
    assert!(e.contains("two meta-commands are named 'Valve'"), "{e}");
}

#[test]
fn importing_a_block_is_not_implemented() {
    let sat = block("Twice", &step("Noop", &[]).repeat(2));
    let e = refused(&doc(&sat, "<MetaCommandRef>/Sat/Twice</MetaCommandRef>"));
    assert!(e.contains("importing a block is not implemented"), "{e}");
}

#[test]
fn a_step_gives_a_value_to_every_argument_left_open() {
    let e = refused(&doc(&block("B", &step("Valve", &[])), ""));
    assert!(
        e.contains(
            "BlockMetaCommand /Sat/B, step 1: the meta-command /Sat/Valve \
             has no value for its argument 'State'"
        ),
        "{e}"
    );
}

#[test]
fn a_types_initial_value_gives_a_step_its_value() {
    // The argument's type, not the argument, has the initialValue: the
    // schema has the argument's override the type's, so the type's holds.
    let text = doc(&block("B", &step("Valve", &[])), "").replace(
        r#"<IntegerArgumentType name="A8" signed="false">"#,
        r#"<IntegerArgumentType name="A8" signed="false" initialValue="5">"#,
    );
    assert!(read(&text, &["block-step-values:any-source"]).is_ok());
    let e = refused_under(&text, &["block-step-values:reject"]);
    assert!(e.contains("to its type's initialValue"), "{e}");
}

#[test]
fn a_step_value_for_an_assigned_argument_is_rejected_by_default() {
    // Undefined 60: Set assigns Op 7.
    let bad = doc(&block("B", &step("Set", &[("Op", "1")])), "");
    let fine = doc(&block("B", &step("Set", &[("Level", "1")])), "");
    assert_rejects(&bad, &fine, "block-step-override:reject");
    let got = resolved(&bad, "block-step-override:reject").unwrap_err();
    assert!(got.contains("already assigns the value '7'"), "{got}");
    assert!(got.contains("(undefined 60)"), "{got}");
}

#[test]
fn under_step_a_step_value_takes_an_assignments_place() {
    let bad = doc(&block("B", &step("Set", &[("Op", "1")])), "");
    let m = read(&bad, &["block-step-override:step"]).unwrap();
    let b = m.block(m.top(), "/Sat/B").unwrap();
    assert_eq!(m.block_steps(b)[0].arguments, [("Op".into(), "1".into())]);
    // pack_block sends the step's value, 1, in the assignment's place,
    // with Level's initialValue, 3.
    let mut packets = Vec::new();
    m.pack_block(b, |p| packets.push(p.to_vec())).unwrap();
    assert_eq!(packets, [vec![1, 3]]);
    // pack, of the meta-command alone, still writes what the assignment
    // fixes, and refuses another value set in its place.
    let node = m.block_step_command(b, 0);
    let mut store = m.store();
    m.set_field_text(&mut store, node, "Level", Form::Engineering, "2")
        .unwrap();
    let mut out = Buffer::with_capacity(64);
    assert_eq!(m.pack(node, &store, &mut out).unwrap(), [7, 2]);
    m.set_field_text(&mut store, node, "Op", Form::Engineering, "1")
        .unwrap();
    let e = m.pack(node, &store, &mut out).unwrap_err();
    assert!(matches!(e, RunError::Requires { .. }), "{e:?}");
    // The value is checked against the argument's type all the same.
    let wide = doc(&block("B", &step("Set", &[("Op", "300")])), "");
    let e = refused_under(&wide, &["block-step-override:step"]);
    assert!(e.contains("argument 'Op'"), "{e}");
}

#[test]
fn a_steps_values_are_checked() {
    let e = refused(&doc(&block("B", &step("Valve", &[("State", "300")])), ""));
    assert!(e.contains("argument 'State'"), "{e}");
    let e = refused(&doc(&block("B", &step("Valve", &[("Nope", "1")])), ""));
    assert!(e.contains("Nope"), "{e}");
}

#[test]
fn a_value_given_twice_in_a_step_is_rejected_by_default() {
    // Undefined 172, for a step's list as for a BaseMetaCommand's.
    let twice = step("Valve", &[("State", "1"), ("State", "2")]);
    let once = step("Valve", &[("State", "1")]);
    let bad = doc(&block("B", &twice), "");
    let fine = doc(&block("B", &once), "");
    assert_rejects(&bad, &fine, "assignment-repeated:reject");
    let got = resolved(&bad, "assignment-repeated:reject").unwrap_err();
    assert!(got.contains("BlockMetaCommand /Sat/B, step 1"), "{got}");
    assert!(got.contains("assigns 'State' more than once"), "{got}");
    assert!(got.contains("(undefined 172)"), "{got}");
}

#[test]
fn under_last_wins_a_steps_later_value_holds() {
    let twice = step("Valve", &[("State", "1"), ("State", "2")]);
    let m = read(
        &doc(&block("B", &twice), ""),
        &["assignment-repeated:last-wins"],
    )
    .unwrap();
    let b = m.block(m.top(), "/Sat/B").unwrap();
    assert_eq!(
        m.block_steps(b)[0].arguments,
        [("State".into(), "2".into())]
    );
    let mut packets = Vec::new();
    m.pack_block(b, |p| packets.push(p.to_vec())).unwrap();
    assert_eq!(packets, [vec![2]]);
}

#[test]
fn a_step_names_a_concrete_meta_command() {
    // Undefined 60, settled by the Element Description of MetaCommand:
    // an abstract meta-command is never sent, so a step can't name one,
    // with no option.
    let e = refused(&doc(&block("B", &step("Base", &[("Op", "1")])), ""));
    assert!(
        e.contains("names the abstract meta-command /Sat/Base"),
        "{e}"
    );
    assert!(e.contains("(undefined 60)"), "{e}");
    assert!(!e.contains("--resolve-open"), "{e}");
}

#[test]
fn a_step_naming_a_block_is_rejected_by_default() {
    // Undefined 60: a step is "a MetaCommand with associated arguments".
    let inner = block("Inner", &step("Noop", &[]));
    let bad = doc(&(inner.clone() + &block("Outer", &step("Inner", &[]))), "");
    let fine = doc(&(inner + &block("Outer", &step("Noop", &[]))), "");
    assert_rejects(&bad, &fine, "block-nesting:reject");
    let e = refused(&bad);
    assert!(e.contains("names the BlockMetaCommand /Sat/Inner"), "{e}");
}

#[test]
fn expand_puts_a_named_blocks_steps_in_its_place() {
    let sat = [
        block("Inner", &step("Valve", &[("State", "2")]).repeat(2)),
        block("Middle", &[step("Inner", &[]), step("Noop", &[])].concat()),
        block(
            "Outer",
            &[step("Noop", &[]), step("Middle", &[]), step("Inner", &[])]
                .concat(),
        ),
    ]
    .concat();
    let m = read(&doc(&sat, ""), &["block-nesting:expand"]).unwrap();
    let b = m.block(m.top(), "/Sat/Outer").unwrap();
    let got: Vec<String> = m
        .block_steps(b)
        .iter()
        .map(|s| s.command.join("/"))
        .collect();
    // Inner is reached twice, through Middle and on its own: two paths
    // to one block are no loop.
    let (noop, valve) = ("Sat/Noop", "Sat/Valve");
    assert_eq!(got, [noop, valve, valve, noop, valve, valve]);
    // A step naming a block gives no values, as a block has no arguments.
    let sat = [
        block("Inner", &step("Noop", &[])),
        block("Outer", &step("Inner", &[("State", "1")])),
    ]
    .concat();
    let e = refused_under(&doc(&sat, ""), &["block-nesting:expand"]);
    assert!(e.contains("which has no arguments"), "{e}");
}

#[test]
fn a_block_that_reaches_itself_is_a_loop_under_every_reading() {
    let sat = [
        block("A", &[step("Noop", &[]), step("B", &[])].concat()),
        block("B", &step("A", &[])),
    ]
    .concat();
    for flags in ["block-nesting:reject", "block-nesting:expand"] {
        let e = refused_under(&doc(&sat, ""), &[flags]);
        assert!(e.contains("BlockMetaCommand loop"), "{flags}: {e}");
        assert!(
            e.contains(
                "step 2 of /Sat/A names /Sat/B, step 1 of /Sat/B names /Sat/A"
            ) || e.contains(
                "step 1 of /Sat/B names /Sat/A, step 2 of /Sat/A names /Sat/B"
            ),
            "{flags}: {e}"
        );
    }
    let one = doc(&block("Self", &step("Self", &[])), "");
    let e = refused_under(&one, &["block-nesting:expand"]);
    assert!(e.contains("step 1 of /Sat/Self names /Sat/Self"), "{e}");
}

#[test]
fn the_element_descriptions_step_form_is_refused_with_its_fix() {
    let steps = r#"<MetaCommandStep metaCommandRef="Valve">
          <ArgumentList><Argument value="1" name="State"/></ArgumentList>
        </MetaCommandStep>"#;
    let e = refused(&doc(&block("B", steps), ""));
    assert!(e.contains("Element Description's example"), "{e}");
    assert!(e.contains("<ArgumentAssignmentList>"), "{e}");
}

#[test]
fn a_block_and_a_meta_command_may_share_a_name() {
    // The schema gives each its own key (ambiguous 19), and the
    // annotation that may say otherwise can't make a document invalid.
    let sat = block("Noop", &step("Valve", &[("State", "1")]));
    let m = read(&doc(&sat, ""), &[]).unwrap();
    let b = m.block(m.top(), "/Sat/Noop").unwrap();
    assert_eq!(m.block_steps(b).len(), 1);
    // A step naming the shared name means the meta-command.
    let sat = [sat, block("Other", &step("Noop", &[]))].concat();
    let m = read(&doc(&sat, ""), &[]).unwrap();
    let b = m.block(m.top(), "/Sat/Other").unwrap();
    let noop = m.meta_command(m.top(), "/Sat/Noop").unwrap();
    assert_eq!(m.block_step_command(b, 0), noop);
    // The option has gone.
    let e = Resolutions::parse(["block-names:separate"]).unwrap_err();
    assert!(e.to_string().contains("no issue 'block-names'"), "{e}");
}

/// Makes a document of [`doc`]'s, with Init, a meta-command whose one
/// argument, L, has an initialValue, in `Sat`.
///
/// # Arguments
///
/// * `sat` - More of `Sat`'s MetaCommandSet.
///
/// # Returns
///
/// The document's XML.
fn with_init(sat: &str) -> String {
    let init = r#"<MetaCommand name="Init"><ArgumentList>
        <Argument name="L" argumentTypeRef="A8" initialValue="3"/>
        </ArgumentList></MetaCommand>"#;
    doc(&format!("{init}{sat}"), "")
}

#[test]
fn a_step_leaving_a_value_to_another_is_rejected_by_default() {
    // Undefined 60: Set assigns Op, and Init's L has an initialValue;
    // Valve's State, given in the step, is "fully specified" either way.
    let fine = with_init(&block("B", &step("Valve", &[("State", "1")])));
    for leaves in [step("Set", &[("Level", "1")]), step("Init", &[])] {
        let bad = with_init(&block("B", &leaves));
        assert_rejects(&bad, &fine, "block-step-values:reject");
        let got = resolved(&bad, "block-step-values:reject").unwrap_err();
        assert!(got.contains("(undefined 60)"), "{got}");
    }
}

#[test]
fn any_source_takes_a_value_from_an_assignment_or_an_initial_value() {
    let steps = [step("Set", &[("Level", "1")]), step("Init", &[])].concat();
    let m = read(&with_init(&block("B", &steps)), &[]).unwrap();
    let b = m.block(m.top(), "/Sat/B").unwrap();
    assert_eq!(m.block_steps(b).len(), 2);
}

#[test]
fn step_only_needs_every_value_in_the_step() {
    let flags = ["block-step-values:step-only"];
    let init = with_init(&block("B", &step("Init", &[])));
    let e = refused_under(&init, &flags);
    assert!(
        e.contains(
            "BlockMetaCommand /Sat/B, step 1: it leaves the argument 'L' \
             of the meta-command /Sat/Init to its initialValue"
        ),
        "{e}"
    );
    assert!(e.contains("block-step-values:any-source"), "{e}");
    let e = refused_under(
        &with_init(&block("B", &step("Set", &[("Level", "1")]))),
        &flags,
    );
    let want = "'Op' of the meta-command /Sat/Set to an ArgumentAssignment";
    assert!(e.contains(want), "{e}");
    let given = step("Init", &[("L", "4")]);
    let m = read(&with_init(&block("B", &given)), &flags).unwrap();
    let b = m.block(m.top(), "/Sat/B").unwrap();
    assert_eq!(m.block_steps(b)[0].arguments, [("L".into(), "4".into())]);
}

/// Makes a document of [`doc`]'s whose SpaceSystem `Sat/Sub` defines an
/// argument type A8 of its own, 16 bits wide, so that Valve's
/// `argumentTypeRef="A8"` names it from there.
///
/// # Returns
///
/// The document's XML.
fn sub_with_a8() -> String {
    doc("", "").replace(
        "<MetaCommandSet>\n        <MetaCommandRef>/Sat/Valve",
        r#"<ArgumentTypeSet>
        <IntegerArgumentType name="A8" signed="false">
          <IntegerDataEncoding sizeInBits="16"/></IntegerArgumentType>
      </ArgumentTypeSet>
      <MetaCommandSet>
        <MetaCommandRef>/Sat/Valve"#,
    )
}

#[test]
fn an_import_whose_references_move_is_rejected_by_default() {
    // Undefined 61: copied into Sat/Sub, Valve's State would be Sub's A8;
    // with Sub's name for Valve alone, it stays Sat's.
    let bad = sub_with_a8();
    assert!(bad.contains("sizeInBits=\"16\""));
    assert_rejects(&bad, &doc("", ""), "meta-command-ref:reject");
    let e = resolved(&bad, "meta-command-ref:reject").unwrap_err();
    assert!(
        e.contains(
            "the MetaCommandRef '/Sat/Valve' in SpaceSystem /Sat/Sub: it \
             imports the meta-command /Sat/Valve, whose Argument \
             argumentTypeRef 'A8' names /Sat/A8 from SpaceSystem /Sat, \
             where it is defined, but from SpaceSystem /Sat/Sub it names \
             /Sat/Sub/A8"
        ),
        "{e}"
    );
    assert!(e.contains("(undefined 61)"), "{e}");
    // A reference that names nothing from Sat/Sub differs too: under
    // name-scope:local, A8 isn't looked for in Sat.
    let local = "meta-command-ref:reject,name-scope:local";
    let e = resolved(&doc("", ""), local).unwrap_err();
    assert!(
        e.contains("it names nothing, or is refused, so that"),
        "{e}"
    );
}

#[test]
fn alias_names_the_meta_command_where_it_is_defined() {
    let m = read(&sub_with_a8(), &["meta-command-ref:alias"]).unwrap();
    let valve = m.meta_command(m.top(), "/Sat/Valve").unwrap();
    assert_eq!(m.meta_command(m.top(), "/Sat/Sub/Valve").unwrap(), valve);
}
