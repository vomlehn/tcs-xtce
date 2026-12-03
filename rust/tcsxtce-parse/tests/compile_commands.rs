//! Checks how the parser compiles commands built on the containers of a
//! CommandContainerSet and on abstract meta-commands' containers. Ported
//! from the CommandContainerSetTests of the Python parser's
//! `python/tests/compiler/test_compile.py`.

mod xtce;

use tcsxtce_parse::model::{walk, Encoding, Item, Lit, PathStep, Term};
use xtce::{
    assert_loop, compile, compile_skipping, fixed_values, int, local_names,
    mission, node,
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
    // Padded up to the container's 40 bits.
    assert_eq!(n.max_bytes, 5);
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
fn included_length_field() {
    // Frag's Kind measures the container it is in.
    let text = fragment_mission(r#"<ContainerRefEntry containerRef="FragC"/>"#)
        .replace(
            r#"<Argument name="Kind" argumentTypeRef="U8A"/>"#,
            r#"<Argument name="Kind" argumentTypeRef="U8A"><AncillaryDataSet>
            <AncillaryData name="tcs-xtce.length">0</AncillaryData>
            </AncillaryDataSet></Argument>"#,
        );
    let assignment = r#"<ArgumentAssignmentList>
        <ArgumentAssignment argumentName="Kind" argumentValue="7"/>
        </ArgumentAssignmentList>"#;
    assert!(text.contains(assignment));
    let m = compile(&text.replace(assignment, ""));
    let i = m
        .nodes
        .iter()
        .position(|n| n.get(&m.recs).name == "C")
        .expect("C");
    let n = m.nodes[i];
    let items = &n.get(&m.recs).items;
    let kind = walk(items, true, &m.recs)
        .into_iter()
        .find_map(|it| match it {
            Item::Value(v) if v.local.get(&m.recs).name == "Kind" => {
                Some(v.local)
            }
            _ => None,
        })
        .expect("Kind");
    assert!(kind.get(&m.recs).measures);
    assert_eq!(n.length_field(&m.recs), None);
    assert!(items
        .iter()
        .any(|it| matches!(it, Item::LengthEnd(e) if e.local == kind)));
}

#[test]
fn shared_rejected() {
    let meta = r#"<BaseMetaCommand metaCommandRef="B"/>"#;
    for (text, why) in [
        (
            shared_mission("Body", "", meta),
            "extends a container other than its BaseMetaCommand's",
        ),
        (
            shared_mission("", r#"<ContainerRefEntry containerRef="ZZ"/>"#, ""),
            "unresolved container reference 'ZZ'",
        ),
    ] {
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
}

#[test]
fn shared_loop() {
    let looped = r#"<ContainerRefEntry containerRef="CC"/>"#;
    assert_loop(
        &shared_mission("", looped, ""),
        "the CommandContainer of /Sat/C includes itself, a loop",
    );
}
