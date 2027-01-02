//! Checks how the parser compiles commands built on the containers of a
//! CommandContainerSet and on abstract meta-commands' containers. Ported
//! from the CommandContainerSetTests of the Python parser's
//! `python/tests/compiler/test_compile.py`.

mod xtce;

use tcsxtce_parse::model::{Encoding, Item, Lit, PathStep, Term};
use xtce::{
    assert_invalid, assert_loop, assert_rejected, assert_unsupported, compile,
    compile_skipping, fixed_values, int, local_names, mission, node,
    round_trip, runtime,
};

/// Builds commands with shared command containers: a CommandContainerSet
/// holding Head (parameter K) and Body (extending Head when K is 3, with
/// parameter T), and meta-command C with argument X whose container is 40
/// bits.
///
/// # Arguments
///
/// * `base`      - The container C's container extends; nothing for none.
/// * `entries`   - The XML of C's container's entries after X.
/// * `base_meta` - XML to put first in C, such as a BaseMetaCommand.
///
/// # Returns
///
/// The XTCE document.
fn shared_mission(base: &str, entries: &str, base_meta: &str) -> String {
    let bc = if base.is_empty() {
        String::new()
    } else {
        format!(r#"<BaseContainer containerRef="{base}"/>"#)
    };
    mission(
        "",
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="K" parameterTypeRef="U8"/>
          <Parameter name="T" parameterTypeRef="U8"/>
        </ParameterSet>
        <ArgumentTypeSet>
          <IntegerArgumentType name="A8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
        </ArgumentTypeSet>
        <MetaCommandSet>
          <MetaCommand name="B">
            <CommandContainer name="BC"><EntryList/></CommandContainer>
          </MetaCommand>
          <MetaCommand name="C">{base_meta}
            <ArgumentList><Argument name="X" argumentTypeRef="A8"/>
            </ArgumentList>
            <CommandContainer name="CC">
              <BinaryEncoding><SizeInBits><FixedValue>40</FixedValue>
              </SizeInBits></BinaryEncoding>
              <EntryList><ArgumentRefEntry argumentRef="X"/>{entries}
              </EntryList>{bc}
            </CommandContainer>
          </MetaCommand>
        </MetaCommandSet>
        <CommandContainerSet>
          <CommandContainer name="Head"><EntryList>
            <ParameterRefEntry parameterRef="K"/></EntryList>
          </CommandContainer>
          <CommandContainer name="Body"><EntryList>
            <ParameterRefEntry parameterRef="T"/></EntryList>
            <BaseContainer containerRef="Head"><RestrictionCriteria>
            <Comparison parameterRef="K" value="3"/></RestrictionCriteria>
            </BaseContainer>
          </CommandContainer>
        </CommandContainerSet>"#
        ),
    )
}

/// Builds [`shared_mission`] with abstract meta-commands: Base (argument
/// Kind) and Frag (extending it, assigning Kind 7, with argument Y).
///
/// # Arguments
///
/// * `entries` - The XML of C's container's entries after X.
///
/// # Returns
///
/// The XTCE document.
fn fragment_mission(entries: &str) -> String {
    let frag = r#"<MetaCommand name="Base" abstract="true"><ArgumentList>
        <Argument name="Kind" argumentTypeRef="U8A"/></ArgumentList>
        <CommandContainer name="BaseC"><EntryList><ArgumentRefEntry
        argumentRef="Kind"/></EntryList></CommandContainer>
        </MetaCommand><MetaCommand name="Frag" abstract="true">
        <BaseMetaCommand metaCommandRef="Base"><ArgumentAssignmentList>
        <ArgumentAssignment argumentName="Kind" argumentValue="7"/>
        </ArgumentAssignmentList></BaseMetaCommand><ArgumentList>
        <Argument name="Y" argumentTypeRef="U8A"/></ArgumentList>
        <CommandContainer name="FragC"><EntryList><ArgumentRefEntry
        argumentRef="Y"/></EntryList><BaseContainer
        containerRef="BaseC"/></CommandContainer></MetaCommand>"#;
    shared_mission("", entries, "")
        .replace("<MetaCommandSet>", &format!("<MetaCommandSet>{frag}"))
        .replace(
            "</ArgumentTypeSet>",
            r#"<IntegerArgumentType name="U8A" signed="false">
            <IntegerDataEncoding sizeInBits="8"/>
            </IntegerArgumentType></ArgumentTypeSet>"#,
        )
}

#[test]
fn extends_shared() {
    // Body's K == 3 is an assertion, which fixes K (Element Description,
    // 4.4.5.2.4.8).
    let m = compile(&shared_mission("Body", "", ""));
    let n = node(&m, "C");
    assert_eq!(local_names(&m, n), ["T", "X"]);
    assert_eq!(fixed_values(&m, n), [("K".to_string(), int(3))]);
    assert!(n.items.iter().any(|it| matches!(it, Item::Require(_))));
    // Its own X padded up to its 40 bits, which count its own entries
    // only, after Body's K and T (the user's decision Q-dp-4,
    // 2026-12-31; 660.1-G-2, 9.3.2.5, p. 9-7).
    assert_eq!(n.max_bytes, 7);
    assert!(
        matches!(n.items.last(), Some(Item::Pad(_))),
        "{:?}",
        n.items
    );
}

#[test]
fn includes_shared() {
    let m = compile(&shared_mission(
        "",
        r#"<ContainerRefEntry containerRef="Body"/>"#,
        "",
    ));
    let n = node(&m, "C");
    assert_eq!(local_names(&m, n), ["X", "T"]);
    assert_eq!(fixed_values(&m, n), [("K".to_string(), int(3))]);
}

#[test]
fn repeats_shared_with_a_base() {
    // Each copy of Body is Head's K, then Body's T; Body's K == 3 is an
    // assertion, checked of each copy as Frag's assignment is.
    let m = compile(&shared_mission(
        "",
        r#"<ContainerRefEntry containerRef="Body">
        <RepeatEntry><Count><FixedValue>2</FixedValue></Count>
        </RepeatEntry></ContainerRefEntry>"#,
        "",
    ));
    let n = node(&m, "C");
    let vt = n.fields.last().expect("a field").1.get(&m.recs).vt();
    assert_eq!(vt.kind, "array");
    let Encoding::Aggregate(agg) = &vt.elem().enc else {
        panic!("not an array of aggregates: {:?}", vt.enc);
    };
    let idents: Vec<&str> =
        agg.members.iter().map(|m| m.ident.as_str()).collect();
    assert_eq!(idents, ["k", "t"]);
    let [check] = &agg.checks[..] else {
        panic!("not one check: {:?}", agg.checks);
    };
    assert_eq!(check.container, "/Sat/Body");
}

#[test]
fn includes_meta_command() {
    let m = compile(&fragment_mission(
        r#"<ContainerRefEntry containerRef="FragC"/>"#,
    ));
    let n = node(&m, "C");
    // Kind is fixed by Frag's assignment; Y is a field.
    assert_eq!(local_names(&m, n), ["X", "Y"]);
    let kind: Vec<Lit> = fixed_values(&m, n)
        .into_iter()
        .filter(|(name, _)| name == "Kind")
        .map(|(_, v)| v)
        .collect();
    assert_eq!(kind, [int(7)]);
}

#[test]
fn repeats_meta_command() {
    let m = compile(&fragment_mission(
        r#"<ContainerRefEntry containerRef="FragC">
        <RepeatEntry><Count><FixedValue>2</FixedValue></Count>
        </RepeatEntry></ContainerRefEntry>"#,
    ));
    let n = node(&m, "C");
    let vt = n.fields.last().expect("a field").1.get(&m.recs).vt();
    assert_eq!(vt.kind, "array");
    let Encoding::Aggregate(agg) = &vt.elem().enc else {
        panic!("not an array of aggregates: {:?}", vt.enc);
    };
    let idents: Vec<&str> =
        agg.members.iter().map(|m| m.ident.as_str()).collect();
    assert_eq!(idents, ["kind", "y"]);
    // Frag's assignment is checked on each copy.
    let [check] = &agg.checks[..] else {
        panic!("not one check: {:?}", agg.checks);
    };
    let Term::Criterion(t) = &check.criteria[0] else {
        panic!("not a criterion: {:?}", check.criteria[0]);
    };
    let t = t.get(&m.recs);
    assert_eq!(t.path, [PathStep::Field("kind".into())]);
    assert_eq!(t.value, Some(int(7)));
}

#[test]
fn shared_rejected() {
    let meta = r#"<BaseMetaCommand metaCommandRef="B"/>"#;
    {
        let (text, why) = (
            shared_mission("Body", "", meta),
            "command-base-other:reject rejects it",
        );
        let m = compile_skipping(&text);
        assert!(
            !m.nodes.iter().any(|n| n.get(&m.recs).name == "C"),
            "{why}: C compiled"
        );
        assert!(
            m.skipped.iter().any(|s| s.contains(why)),
            "{why}: {:?}",
            m.skipped
        );
    }
    assert_unsupported(
        &shared_mission("", r#"<ContainerRefEntry containerRef="ZZ"/>"#, ""),
        "unresolved container reference 'ZZ'",
    );
}

#[test]
fn shared_loop() {
    let looped = r#"<ContainerRefEntry containerRef="CC"/>"#;
    assert_loop(
        &shared_mission("", looped, ""),
        "the CommandContainer of /Sat/C includes itself, a loop",
    );
}

/// Builds meta-command C, of argument X then the entry given, beside a
/// CommandContainerSet of Head, of parameter K and 32 bits, and Body,
/// of parameter T, extending Head with no size of its own, so that it
/// inherits Head's (Table 4-19).
///
/// # Arguments
///
/// * `entry` - The XML of the entry of C's container after X.
///
/// # Returns
///
/// The XTCE document.
fn inheriting_body(entry: &str) -> String {
    mission(
        "",
        &format!(
            r#"<ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="K" parameterTypeRef="U8"/>
          <Parameter name="T" parameterTypeRef="U8"/>
        </ParameterSet>
        <ArgumentTypeSet>
          <IntegerArgumentType name="A8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
        </ArgumentTypeSet>
        <MetaCommandSet>
          <MetaCommand name="C">
            <ArgumentList><Argument name="X" argumentTypeRef="A8"/>
            </ArgumentList>
            <CommandContainer name="CC"><EntryList>
              <ArgumentRefEntry argumentRef="X"/>{entry}</EntryList>
            </CommandContainer>
          </MetaCommand>
        </MetaCommandSet>
        <CommandContainerSet>
          <CommandContainer name="Head">
            <BinaryEncoding><SizeInBits><FixedValue>32</FixedValue>
            </SizeInBits></BinaryEncoding>
            <EntryList><ParameterRefEntry parameterRef="K"/></EntryList>
          </CommandContainer>
          <CommandContainer name="Body"><EntryList>
            <ParameterRefEntry parameterRef="T"/></EntryList>
            <BaseContainer containerRef="Head"/>
          </CommandContainer>
        </CommandContainerSet>"#
        ),
    )
}

#[test]
fn a_size_a_container_a_command_includes_inherits() {
    // Body, included once or repeated, inherits Head's 32 bits, read as
    // inherited-size says (ambiguous 9): refused by default, which was
    // missed when Body's base was looked for among telemetry's
    // containers; under inherit-literally they count Body's own T; under
    // not-inherited and, as tcs-xtce 0 read it, which isn't a packet,
    // under whole-packet (Q-dp-25), there is none.
    let once = r#"<ContainerRefEntry containerRef="Body"/>"#;
    let twice = r#"<ContainerRefEntry containerRef="Body"><RepeatEntry>
        <Count><FixedValue>2</FixedValue></Count></RepeatEntry>
        </ContainerRefEntry>"#;
    for entry in [once, twice] {
        assert_rejected(&inheriting_body(entry), "inherited-size:reject");
    }
    let m = runtime(&inheriting_body(once), "inherited-size:inherit-literally");
    let c = [9, 1, 2, 0, 0, 0];
    assert_eq!(round_trip(&m, "/Sat/C", true, &c).unwrap(), c);
    let m =
        runtime(&inheriting_body(twice), "inherited-size:inherit-literally");
    let c = [9, 1, 2, 0, 0, 0, 3, 4, 0, 0, 0];
    assert_eq!(round_trip(&m, "/Sat/C", true, &c).unwrap(), c);
    for flags in [
        "inherited-size:not-inherited",
        "inherited-size:whole-packet",
    ] {
        let m = runtime(&inheriting_body(once), flags);
        let c = [9, 1, 2];
        assert_eq!(round_trip(&m, "/Sat/C", true, &c).unwrap(), c, "{flags}");
        let m = runtime(&inheriting_body(twice), flags);
        let c = [9, 1, 2, 3, 4];
        assert_eq!(round_trip(&m, "/Sat/C", true, &c).unwrap(), c, "{flags}");
    }
}
